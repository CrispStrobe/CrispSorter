//! Durable plain-text OCR for the standalone CLI. Each committed page is its
//! own checkpoint. There is no mutable "done" cursor that can get ahead of it.
use super::{
    ocr_image_page_numbered, ocr_paddle, ocr_policy, page_source, ExtractOptions,
    ExtractedDocument, OcrRecLang, OCR_IMAGE_EXTS,
};
use crate::ocr_atomic_output;
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_PAGE_RECORD: usize = 64 * 1024 * 1024;

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn digest_file(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut File::open(path)?, &mut hash)?;
    Ok(hex::encode(hash.finalize()))
}

fn script(source: &Path, opts: &ExtractOptions) -> OcrRecLang {
    if opts.ocr_rec_lang == OcrRecLang::Auto {
        ocr_paddle::paddle_language_for_name(
            &source.file_name().unwrap_or_default().to_string_lossy(),
        )
    } else {
        opts.ocr_rec_lang
    }
}

// Use the original filename for Paddle's automatic script selection, before
// replacing it with an opaque private snapshot. Preflight and hashes must agree.
pub(crate) fn model_extras(source: &Path, opts: &ExtractOptions) -> Vec<String> {
    let cfg = &opts.ocr_pipeline;
    if cfg.engine.as_deref() == Some("paddle")
        && ocr_policy::paddle_language(cfg, script(source, opts)) == OcrRecLang::Cjk
    {
        vec!["paddle_cjk".to_owned()]
    } else {
        Vec::new()
    }
}

// Mirror the resolved model plan, including vocabulary and projector files.
// Never invoke an installer here. The CLI has already applied its model gate.
fn model_files(source: &Path, opts: &ExtractOptions) -> Result<Vec<PathBuf>> {
    let cfg = &opts.ocr_pipeline;
    ensure!(
        cfg.engine.as_deref() != Some("system_tesseract"),
        "A page journal needs fixed weights. Choose embedded tesseract or another installed model"
    );
    ensure!(!cfg.stages.iter().any(|s| s.rec_model.as_deref() == Some("auto")
        || (s.engine == "tesseract_fraktur" && s.rec_model.is_none())),
        "A page journal needs a fixed recognition model. Choose --rec-model instead of automatic LID selection");
    let mut files = Vec::new();
    let extras = model_extras(source, opts);
    for requirement in crate::ocr_models::requirements(cfg, &extras) {
        let name = &requirement.name;
        if crate::ocr_builtin_models::is_builtin(name) {
            files.extend(
                crate::ocr_builtin_models::locate(name).context("OCR model files are missing")?,
            );
            continue;
        }
        #[cfg(feature = "crispembed")]
        {
            let path = PathBuf::from(
                crate::model_provisioning::resolve_model(name, Some(false))
                    .map_err(anyhow::Error::msg)?,
            );
            if !Path::new(name).is_file() {
                let parent = path.parent().context("Missing OCR model directory")?;
                let names = crate::model_cache::registry_files(name)
                    .context("Cannot identify OCR model companions")?;
                files.extend(names.iter().skip(1).map(|file| parent.join(file)));
            }
            files.push(path);
        }
        #[cfg(not(feature = "crispembed"))]
        anyhow::bail!("Cannot identify weights for the selected OCR engine");
    }
    ensure!(
        !files.is_empty(),
        "A page journal needs identifiable OCR weights"
    );
    Ok(files)
}

pub(crate) fn extract(
    source: &Path,
    mut opts: ExtractOptions,
    dir: &Path,
    out: Option<&Path>,
) -> Result<ExtractedDocument> {
    ensure!(
        opts.try_ocr && opts.ocr_pdf_min_chars == usize::MAX,
        "Page journals require forced text OCR"
    );
    opts.ocr_rec_lang = script(source, &opts);
    ocr_policy::validate_runtime(&opts.ocr_pipeline).map_err(anyhow::Error::msg)?;
    let config = serde_json::to_vec(&(
        &opts.ocr_pipeline,
        format!("{:?}", opts.ocr_rec_lang),
        format!("{:?}", opts.ocr_tier),
    ))?;
    let profile = Profile {
        config_sha256: digest(&config),
        executable_sha256: digest_file(&std::env::current_exe()?)?,
        models: model_files(source, &opts)?,
    };
    let full_text = run(source, dir, out, &profile, |path, number| {
        Ok(ocr_image_page_numbered(path, &opts, Some(number))?.full_text)
    })?;
    Ok(ExtractedDocument {
        full_text,
        ..Default::default()
    })
}

struct Profile {
    config_sha256: String,
    executable_sha256: String,
    models: Vec<PathBuf>,
}

impl Profile {
    fn model_stamps(&self) -> Result<Vec<(u64, std::time::SystemTime)>> {
        self.models
            .iter()
            .map(|path| {
                let meta = fs::metadata(path)?;
                ensure!(meta.is_file() && meta.len() > 0, "Invalid OCR model file");
                Ok((meta.len(), meta.modified()?))
            })
            .collect()
    }
}

// Read only regular files in this private directory. Never follow a symlink
// into the source or another job. Interrupted staging files have no meaning.
fn read_record(path: &Path, bound: usize) -> Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
        Ok(meta) => ensure!(
            meta.is_file() && meta.len() <= bound as u64,
            "Invalid OCR journal record"
        ),
    }
    let mut bytes = Vec::new();
    File::open(path)?
        .take(bound as u64 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= bound, "Oversized OCR journal record");
    Ok(Some(bytes))
}

fn publish(path: &Path, bytes: &[u8]) -> Result<()> {
    ocr_atomic_output::atomic_write(path, bytes, false).map_err(anyhow::Error::msg)
}

fn lock_directory(dir: &Path) -> Result<(PathBuf, File)> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.recursive(true).create(dir)?;
    ensure!(
        fs::symlink_metadata(dir)?.is_dir(),
        "Choose a regular journal directory"
    );
    let dir = dir.canonicalize()?;
    if !dir.join("manifest.json").try_exists()? {
        for entry in fs::read_dir(&dir)? {
            let name = entry?.file_name();
            ensure!(
                name == ".ocr-lock" || name.to_string_lossy().starts_with(".tmp"),
                "Choose an empty directory or a journal with a valid manifest"
            );
        }
    }
    let lock = dir.join(".ocr-lock");
    // On Windows a second reader cannot read a locked range. Inspect only
    // metadata here and let try_lock report contention on every platform.
    match fs::symlink_metadata(&lock) {
        Ok(meta) => ensure!(
            meta.is_file() && meta.len() == 0,
            "Invalid OCR journal lock"
        ),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {}
        Err(err) => return Err(err.into()),
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(lock)?;
    file.try_lock()
        .context("Cannot lock OCR journal. Another process may be using it")?;
    Ok((dir, file))
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Page {
    job: String,
    number: usize,
    raster_sha256: String,
    text: String,
    text_sha256: String,
}

fn run(
    source: &Path,
    dir: &Path,
    output: Option<&Path>,
    profile: &Profile,
    mut recognize: impl FnMut(&Path, usize) -> Result<String>,
) -> Result<String> {
    let ext = source
        .extension()
        .and_then(|v| v.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    ensure!(
        source.is_file() && (ext == "pdf" || OCR_IMAGE_EXTS.contains(&ext.as_str())),
        "Page journals require a local image, TIFF or PDF file"
    );
    let (dir, _lock) = lock_directory(dir)?;
    let output = output
        .map(|p| std::env::current_dir().map(|cwd| cwd.join(p)))
        .transpose()?;
    if let Some(path) = &output {
        ensure!(
            !path
                .parent()
                .context("Invalid output path")?
                .canonicalize()?
                .starts_with(&dir),
            "Choose --out outside the journal"
        );
        ensure!(
            !path.try_exists()?,
            "Journaled --out already exists. Choose a new file"
        );
    }

    // Render a private snapshot. Concurrent edits cannot mix revisions across
    // pages, even if a process is killed before final source verification.
    let mut snapshot = tempfile::Builder::new()
        .prefix("ocr_job_")
        .suffix(&format!(".{ext}"))
        .tempfile()?;
    io::copy(&mut File::open(source)?, snapshot.as_file_mut())?;
    let source_hash = digest_file(snapshot.path())?;
    let stamps = profile.model_stamps()?;
    let hashes = profile
        .models
        .iter()
        .map(|p| digest_file(p))
        .collect::<Result<Vec<_>>>()?;
    let manifest = serde_json::to_vec(&serde_json::json!({
        "schema": "crispsorter.ocr.text.v1", "format": ext, "source_sha256": source_hash,
        "config_sha256": profile.config_sha256, "executable_sha256": profile.executable_sha256,
        "model_sha256": hashes
    }))?;
    let manifest_path = dir.join("manifest.json");
    if let Some(previous) = read_record(&manifest_path, 1024 * 1024)? {
        ensure!(
            manifest == previous,
            "OCR source, configuration, executable or model changed. Use a new journal"
        );
    } else {
        publish(&manifest_path, &manifest)?;
    }
    let job = digest(&manifest);
    let complete = dir.join("complete.json");
    let previous = read_record(&complete, 4096)?;
    let mut count = 0;
    let mut expected = None;
    let mut text = String::new();
    let mut records = Sha256::new();
    let stream = page_source::stream_pages(snapshot.path(), &ext, |page| {
        if count == 0 {
            expected = page.total;
        }
        ensure!(
            page.index == count && page.total == expected && expected.is_none_or(|n| count < n),
            "OCR page order or count changed"
        );
        let number = count + 1;
        let checkpoint = dir.join(format!("page-{number:08}.json"));
        let upright = page_source::normalized_page(&page.path, page.orientation)?;
        let raster = upright.as_ref().map(|f| f.path()).unwrap_or(&page.path);
        let raster_sha256 = digest_file(raster)?;
        let record = if let Some(bytes) = read_record(&checkpoint, MAX_PAGE_RECORD)? {
            let cached: Page = serde_json::from_slice(&bytes).context("Invalid OCR page record")?;
            ensure!(
                cached.job == job
                    && cached.number == number
                    && cached.raster_sha256 == raster_sha256
                    && cached.text_sha256 == digest(cached.text.as_bytes()),
                "OCR page {number} failed validation"
            );
            records.update(Sha256::digest(&bytes));
            cached
        } else {
            ensure!(
                previous.is_none(),
                "Completed journal is missing page {number}"
            );
            ensure!(
                profile.model_stamps()? == stamps,
                "OCR weights changed before page {number}"
            );
            let result = recognize(raster, number)
                .with_context(|| format!("OCR failed on page {number}"))?;
            ensure!(
                profile.model_stamps()? == stamps,
                "OCR weights changed on page {number}"
            );
            let record = Page {
                job: job.clone(),
                number,
                raster_sha256,
                text_sha256: digest(result.as_bytes()),
                text: result,
            };
            let bytes = serde_json::to_vec(&record)?;
            ensure!(
                bytes.len() <= MAX_PAGE_RECORD,
                "OCR page record exceeds 64 MiB"
            );
            publish(&checkpoint, &bytes)?;
            records.update(Sha256::digest(&bytes));
            record
        };
        if count > 0 {
            text.push_str(page_source::PAGE_SEPARATOR);
        }
        if ext == "pdf" {
            text.push_str(&record.text);
        } else {
            text.push_str(record.text.trim_end_matches('\n'));
        }
        count = number;
        Ok(())
    });
    if let Err(error) = stream {
        if previous.is_none() {
            // Fixed codes only. Avoid copying paths or recognizer diagnostics.
            let failed = dir.join(format!("failed-{}.json", uuid::Uuid::new_v4()));
            let receipt = serde_json::to_vec(&serde_json::json!({
                "job": job, "status": "stream_failed", "committed_prefix": count
            }))?;
            publish(&failed, &receipt)
                .context(format!("Could not record OCR failure ({error:#})"))?;
        }
        return Err(error);
    }
    ensure!(
        count > 0 && expected.is_none_or(|n| n == count),
        "OCR stream ended before all pages arrived"
    );
    ensure!(
        profile.model_stamps()? == stamps,
        "OCR weights changed during the job"
    );
    ensure!(
        digest_file(source)? == source_hash,
        "OCR source changed during the job. No output published"
    );
    ensure!(
        read_record(&manifest_path, 1024 * 1024)?.as_deref() == Some(manifest.as_slice()),
        "OCR journal manifest changed during the job"
    );
    let receipt = serde_json::to_vec(&serde_json::json!({
        "job": job, "pages": count, "records_sha256": hex::encode(records.finalize()), "text_sha256": digest(text.as_bytes())
    }))?;
    if let Some(previous) = previous {
        ensure!(
            previous == receipt,
            "Completed OCR journal failed validation"
        );
    } else {
        publish(&complete, &receipt)?;
    }
    if let Some(path) = output {
        publish(&path, text.as_bytes())?;
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiff::encoder::{colortype, TiffEncoder};

    fn fixture(root: &Path) -> (PathBuf, PathBuf, Profile) {
        let source = root.join("source.tiff");
        let mut writer = TiffEncoder::new(File::create(&source).unwrap()).unwrap();
        for level in [40, 80] {
            writer
                .write_image::<colortype::Gray8>(8, 8, &[level; 64])
                .unwrap();
        }
        let model = root.join("weights");
        fs::write(&model, b"weights one").unwrap();
        (
            source,
            root.join("job"),
            Profile {
                config_sha256: digest(b"resolved pipeline"),
                executable_sha256: digest(b"runtime"),
                models: vec![model],
            },
        )
    }

    fn never(_: &Path, _: usize) -> Result<String> {
        panic!("no recognition expected")
    }

    #[test]
    fn failed_second_page_resumes_from_first_gap_and_replays_in_order() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, profile) = fixture(root.path());
        let original = fs::read(&source).unwrap();
        let out = root.path().join("text.txt");
        let first = run(&source, &dir, Some(&out), &profile, |path, n| {
            assert_eq!(
                image::open(path)?.to_luma8().get_pixel(0, 0).0,
                [40 * n as u8]
            );
            if n == 2 {
                anyhow::bail!("private detail")
            }
            Ok("über\n".into())
        });
        assert!(first.unwrap_err().to_string().contains("page 2"));
        assert!(!out.exists() && !dir.join("complete.json").exists());
        assert!(!dir.join("page-00000002.json").exists());
        let failed = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .find(|f| f.file_name().to_string_lossy().starts_with("failed-"))
            .unwrap();
        let receipt = fs::read_to_string(failed.path()).unwrap();
        assert!(!receipt.contains("private detail"));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&receipt).unwrap()["committed_prefix"],
            1
        );
        let first_page = dir.join("page-00000001.json");
        let bytes = fs::read(&first_page).unwrap();
        fs::write(dir.join(".tmp-interrupted"), b"partial bytes").unwrap();
        let text = run(&source, &dir, Some(&out), &profile, |_, n| {
            assert_eq!(n, 2);
            Ok("二\n".into())
        })
        .unwrap();
        assert_eq!(text, "über\x0c二");
        assert_eq!(fs::read_to_string(&out).unwrap(), text);
        assert_eq!(run(&source, &dir, None, &profile, never).unwrap(), text);
        assert_eq!(fs::read(first_page).unwrap(), bytes);
        assert_eq!(fs::read(source).unwrap(), original);
    }

    #[test]
    fn changed_input_settings_executable_or_model_cannot_reuse_a_job() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, mut profile) = fixture(root.path());
        run(&source, &dir, None, &profile, |_, _| Ok(String::new())).unwrap();
        let manifest = fs::read(dir.join("manifest.json")).unwrap();
        let stale = |profile: &Profile| {
            assert!(run(&source, &dir, None, profile, never)
                .unwrap_err()
                .to_string()
                .contains("changed"))
        };
        profile.config_sha256 = digest(b"new language");
        stale(&profile);
        profile.config_sha256 = digest(b"resolved pipeline");
        profile.executable_sha256 = digest(b"new build");
        stale(&profile);
        profile.executable_sha256 = digest(b"runtime");
        fs::write(&profile.models[0], b"weights two").unwrap();
        stale(&profile);
        fs::write(&profile.models[0], b"weights one").unwrap();
        assert_eq!(run(&source, &dir, None, &profile, never).unwrap(), "\x0c");
        fs::write(&source, b"different book").unwrap();
        stale(&profile);
        assert_eq!(fs::read(dir.join("manifest.json")).unwrap(), manifest);
    }

    #[test]
    fn source_edit_during_ocr_withholds_completion_and_output() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, profile) = fixture(root.path());
        let original = fs::read(&source).unwrap();
        let out = root.path().join("text");
        let error = run(&source, &dir, Some(&out), &profile, |_, n| {
            if n == 1 {
                fs::write(&source, b"concurrent edit")?;
            }
            Ok(n.to_string())
        })
        .unwrap_err();
        assert!(error.to_string().contains("source changed"));
        assert!(!dir.join("complete.json").exists() && !out.exists());
        assert_eq!(fs::read(&source).unwrap(), b"concurrent edit");
        fs::write(&source, original).unwrap();
        assert_eq!(run(&source, &dir, None, &profile, never).unwrap(), "1\x0c2");
    }

    #[test]
    fn concurrent_writer_and_output_collisions_are_rejected() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, profile) = fixture(root.path());
        let original = fs::read(&source).unwrap();
        assert!(run(&source, root.path(), None, &profile, never).is_err());
        assert!(!root.path().join(".ocr-lock").exists());
        let (_, lock) = lock_directory(&dir).unwrap();
        assert!(run(&source, &dir, None, &profile, never)
            .unwrap_err()
            .to_string()
            .contains("lock"));
        drop(lock);
        for out in [&source, &dir.join("page-00000001.json")] {
            assert!(run(&source, &dir, Some(out), &profile, never).is_err());
        }
        let out = root.path().join("text");
        let conflict = run(&source, &dir, Some(&out), &profile, |_, n| {
            if n == 2 {
                fs::write(&out, b"another writer")?;
            }
            Ok(n.to_string())
        });
        assert!(conflict.is_err());
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(fs::read(out).unwrap(), b"another writer");
        assert_eq!(run(&source, &dir, None, &profile, never).unwrap(), "1\x0c2");
    }

    #[test]
    fn corrupt_swapped_or_missing_pages_and_bad_completion_fail_closed() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, profile) = fixture(root.path());
        run(&source, &dir, None, &profile, |_, n| Ok(n.to_string())).unwrap();
        let first = dir.join("page-00000001.json");
        let saved = fs::read(&first).unwrap();
        let mut damaged: Page = serde_json::from_slice(&saved).unwrap();
        damaged.text = "wrong".into();
        for invalid in [
            b"{".to_vec(),
            serde_json::to_vec(&damaged).unwrap(),
            fs::read(dir.join("page-00000002.json")).unwrap(),
        ] {
            fs::write(&first, invalid).unwrap();
            assert!(run(&source, &dir, None, &profile, never).is_err());
        }
        fs::remove_file(&first).unwrap();
        assert!(run(&source, &dir, None, &profile, never).is_err());
        fs::write(&first, saved).unwrap();
        fs::write(dir.join("complete.json"), b"{}").unwrap();
        assert!(run(&source, &dir, None, &profile, never).is_err());
    }

    #[test]
    fn changed_manifest_and_linked_checkpoints_block_publication() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, profile) = fixture(root.path());
        let out = root.path().join("text");
        let failure = run(&source, &dir, Some(&out), &profile, |_, n| {
            if n == 1 {
                fs::write(dir.join("manifest.json"), b"stale revision")?;
            }
            Ok("text".into())
        });
        assert!(failure
            .unwrap_err()
            .to_string()
            .contains("manifest changed"));
        assert!(!out.exists() && !dir.join("complete.json").exists());
        #[cfg(unix)]
        {
            let other = root.path().join("another");
            run(&source, &other, None, &profile, |_, n| Ok(n.to_string())).unwrap();
            let page = other.join("page-00000001.json");
            fs::rename(&page, root.path().join("saved")).unwrap();
            std::os::unix::fs::symlink(root.path().join("saved"), &page).unwrap();
            assert!(run(&source, &other, Some(&out), &profile, never).is_err());
            assert!(!out.exists());
        }
    }

    #[test]
    fn model_replacement_during_inference_prevents_page_commit() {
        let root = tempfile::tempdir().unwrap();
        let (source, dir, profile) = fixture(root.path());
        let error = run(&source, &dir, None, &profile, |_, _| {
            fs::write(&profile.models[0], b"replaced")?;
            Ok("stale".into())
        })
        .unwrap_err();
        assert!(error.to_string().contains("weights changed"));
        assert!(!dir.join("page-00000001.json").exists());
    }
}
