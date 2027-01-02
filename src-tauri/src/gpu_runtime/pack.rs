//! Install, verify and remove a runtime pack under the per-user runtime dir.
//!
//! Layout (`<root>` = [`super::root_dir`]):
//!
//! ```text
//! <root>/cuda/                 installed pack: the pinned files + pack.json
//! <root>/cuda/.remove-pending  removal requested while the pack was loaded
//! <root>/downloads/<asset>.part  resumable download
//! <root>/.staging-<kind>-<n>/  extraction in progress (never loaded)
//! <root>/.trash-<kind>-<n>/    a replaced/removed pack awaiting deletion
//! ```
//!
//! Every file is verified against the lock before the staging directory is
//! renamed into place, so a pack directory either holds exactly the pinned
//! bytes or does not exist.

use super::lock::{is_plain_file_name, PackEntry, PackFile};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "pack.json";
pub const REMOVE_MARKER: &str = ".remove-pending";
const MANIFEST_SCHEMA: &str = "crispsorter-runtime-pack-v1";

/// What an installed pack records about itself.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct InstalledPack {
    pub schema: String,
    pub kind: String,
    pub platform: String,
    pub asset: String,
    pub release: String,
    pub archive_sha256: String,
    pub ggml_commit: String,
    pub cuda: String,
    pub min_driver: String,
    pub module: String,
    pub preload: Vec<String>,
    pub files: BTreeMap<String, PackFile>,
    pub installed_unix: u64,
}

pub fn pack_dir(root: &Path, kind: &str) -> PathBuf {
    root.join(kind)
}

fn unique_suffix() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    format!("{}-{nanos}", std::process::id())
}

pub fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 20];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        total += n as u64;
    }
    Ok((hex(&hasher.finalize()), total))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Verify an archive against its lock entry (size first: it is free).
pub fn verify_archive(archive: &Path, entry: &PackEntry) -> Result<(), String> {
    let size = std::fs::metadata(archive).map_err(|e| format!("{}: {e}", archive.display()))?.len();
    if size != entry.bytes {
        return Err(format!("{}: {size} bytes, the lock pins {}", entry.asset, entry.bytes));
    }
    let (digest, _) = sha256_file(archive).map_err(|e| e.to_string())?;
    if digest != entry.sha256 {
        return Err(format!("{}: SHA-256 {digest} does not match the pinned {}", entry.asset, entry.sha256));
    }
    Ok(())
}

/// Member name → flat file name, or `None` for anything that is not a plain
/// file at the archive root (directories, `./`, nested paths).
fn flat_member_name(raw: &str) -> Option<String> {
    let name = raw.strip_prefix("./").unwrap_or(raw);
    is_plain_file_name(name).then(|| name.to_owned())
}

/// Extract the pinned files of `archive` into `dest`. Members that are not
/// pinned (READMEs a later release may add) are skipped; a pinned file that
/// is missing or differs fails the whole install.
fn extract_pinned(archive: &Path, entry: &PackEntry, dest: &Path) -> Result<(), String> {
    let mut written = BTreeMap::new();
    let mut take = |name: String, reader: &mut dyn Read| -> Result<(), String> {
        let Some(pin) = entry.files.get(&name) else { return Ok(()) };
        if written.contains_key(&name) {
            return Err(format!("{name} appears twice in {}", entry.asset));
        }
        let path = dest.join(&name);
        let mut out = std::fs::File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut hasher = Sha256::new();
        let mut buffer = vec![0u8; 1 << 20];
        let mut total = 0u64;
        loop {
            let n = reader.read(&mut buffer).map_err(|e| format!("{name}: {e}"))?;
            if n == 0 {
                break;
            }
            total += n as u64;
            if total > pin.bytes {
                return Err(format!("{name} is larger than the pinned {} bytes", pin.bytes));
            }
            hasher.update(&buffer[..n]);
            out.write_all(&buffer[..n]).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        out.sync_all().map_err(|e| e.to_string())?;
        let digest = hex(&hasher.finalize());
        if total != pin.bytes || digest != pin.sha256 {
            return Err(format!("{name} does not match its pinned SHA-256"));
        }
        written.insert(name, ());
        Ok(())
    };
    if entry.asset.ends_with(".zip") {
        let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("{}: {e}", entry.asset))?;
        for i in 0..zip.len() {
            let mut member = zip.by_index(i).map_err(|e| e.to_string())?;
            if !member.is_file() {
                continue;
            }
            if let Some(name) = flat_member_name(member.name()) {
                take(name, &mut member)?;
            }
        }
    } else {
        let file = std::fs::File::open(archive).map_err(|e| e.to_string())?;
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        for member in tar.entries().map_err(|e| format!("{}: {e}", entry.asset))? {
            let mut member = member.map_err(|e| e.to_string())?;
            if !member.header().entry_type().is_file() {
                continue;
            }
            let raw = member.path().map_err(|e| e.to_string())?.to_string_lossy().into_owned();
            if let Some(name) = flat_member_name(&raw) {
                take(name, &mut member)?;
            }
        }
    }
    let missing: Vec<&String> = entry.files.keys().filter(|n| !written.contains_key(*n)).collect();
    if !missing.is_empty() {
        return Err(format!("{} lacks pinned files: {missing:?}", entry.asset));
    }
    #[cfg(unix)]
    for name in entry.files.keys() {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(dest.join(name), std::fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

/// Move a directory out of the way so it can be deleted now or later.
/// Windows refuses to delete DLLs mapped into a running process, but renaming
/// the directory that holds them still works.
fn retire(root: &Path, dir: &Path, kind: &str) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    let trash = root.join(format!(".trash-{kind}-{}", unique_suffix()));
    std::fs::rename(dir, &trash).map_err(|e| format!("{}: {e}", dir.display()))?;
    let _ = std::fs::remove_dir_all(&trash);
    Ok(())
}

/// Verify `archive` and install it as `kind`. Replaces an existing pack.
pub fn install_from_archive(root: &Path, kind: &str, platform: &str, entry: &PackEntry, archive: &Path) -> Result<InstalledPack, String> {
    verify_archive(archive, entry)?;
    std::fs::create_dir_all(root).map_err(|e| format!("{}: {e}", root.display()))?;
    let staging = root.join(format!(".staging-{kind}-{}", unique_suffix()));
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let result = (|| {
        extract_pinned(archive, entry, &staging)?;
        let manifest = InstalledPack {
            schema: MANIFEST_SCHEMA.to_owned(),
            kind: kind.to_owned(),
            platform: platform.to_owned(),
            asset: entry.asset.clone(),
            release: entry.release.clone(),
            archive_sha256: entry.sha256.clone(),
            ggml_commit: entry.ggml_commit.clone(),
            cuda: entry.cuda.clone(),
            min_driver: entry.min_driver.clone(),
            module: entry.module.clone(),
            preload: entry.preload.clone(),
            files: entry.files.clone(),
            installed_unix: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default(),
        };
        let json = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
        std::fs::write(staging.join(MANIFEST), json).map_err(|e| e.to_string())?;
        let target = pack_dir(root, kind);
        retire(root, &target, kind)?;
        std::fs::rename(&staging, &target).map_err(|e| format!("{}: {e}", target.display()))?;
        Ok(manifest)
    })();
    if result.is_err() {
        let _ = std::fs::remove_dir_all(&staging);
    }
    result
}

/// Read the manifest and check it is complete and built for `ggml_commit`.
/// `deep` re-hashes every file; otherwise sizes are compared (startup path).
pub fn check_installed(root: &Path, kind: &str, ggml_commit: &str, deep: bool) -> Result<InstalledPack, String> {
    let dir = pack_dir(root, kind);
    let bytes = std::fs::read(dir.join(MANIFEST)).map_err(|e| format!("{}: {e}", dir.join(MANIFEST).display()))?;
    let manifest: InstalledPack = serde_json::from_slice(&bytes).map_err(|e| format!("{MANIFEST}: {e}"))?;
    if manifest.schema != MANIFEST_SCHEMA || manifest.kind != kind {
        return Err(format!("{MANIFEST} describes {:?}/{:?}", manifest.schema, manifest.kind));
    }
    if manifest.ggml_commit != ggml_commit {
        return Err(format!(
            "installed pack was built for ggml {}; this build needs {ggml_commit} — reinstall it",
            manifest.ggml_commit
        ));
    }
    if !manifest.files.contains_key(&manifest.module) {
        return Err(format!("{MANIFEST} does not pin its module"));
    }
    for (name, pin) in &manifest.files {
        if !is_plain_file_name(name) {
            return Err(format!("{MANIFEST} names an invalid file {name:?}"));
        }
        let path = dir.join(name);
        if deep {
            let (digest, size) = sha256_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            if size != pin.bytes || digest != pin.sha256 {
                return Err(format!("{name} was modified after installation"));
            }
        } else {
            let size = std::fs::metadata(&path).map_err(|e| format!("{}: {e}", path.display()))?.len();
            if size != pin.bytes {
                return Err(format!("{name} has {size} bytes, expected {}", pin.bytes));
            }
        }
    }
    Ok(manifest)
}

pub fn removal_pending(root: &Path, kind: &str) -> bool {
    pack_dir(root, kind).join(REMOVE_MARKER).exists()
}

/// Remove a pack. `Ok(true)` = gone now; `Ok(false)` = files are in use, the
/// pack is marked and disappears at the next start (before it is loaded).
pub fn remove(root: &Path, kind: &str) -> Result<bool, String> {
    let dir = pack_dir(root, kind);
    if !dir.exists() {
        return Ok(true);
    }
    if retire(root, &dir, kind).is_ok() {
        return Ok(true);
    }
    std::fs::write(dir.join(REMOVE_MARKER), b"").map_err(|e| format!("{}: {e}", dir.display()))?;
    Ok(false)
}

/// Start-of-process housekeeping, before any pack is loaded: finish pending
/// removals and delete retired directories and abandoned staging.
pub fn housekeeping(root: &Path, kind: &str) {
    if removal_pending(root, kind) {
        let _ = std::fs::remove_dir_all(pack_dir(root, kind));
    }
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(".trash-") || name.starts_with(&format!(".staging-{kind}-")) {
                let _ = std::fs::remove_dir_all(entry.path());
            }
        }
    }
}

/// Resumable HTTP download into `<root>/downloads/<asset>.part`, verified and
/// renamed to `<asset>` on success. `progress(done, total)` is called as bytes
/// arrive. A complete, already verified file is reused without a request.
pub fn download(
    root: &Path,
    url: &str,
    entry: &PackEntry,
    mut progress: impl FnMut(u64, u64),
) -> Result<PathBuf, String> {
    let dir = root.join("downloads");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let done = dir.join(&entry.asset);
    if done.exists() && verify_archive(&done, entry).is_ok() {
        progress(entry.bytes, entry.bytes);
        return Ok(done);
    }
    let part = dir.join(format!("{}.part", entry.asset));
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("CrispSorter/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(std::time::Duration::from_secs(30))
        .timeout(None)
        .build()
        .map_err(|e| e.to_string())?;
    let mut attempts = 0;
    loop {
        attempts += 1;
        let have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
        if have > entry.bytes {
            let _ = std::fs::remove_file(&part);
            continue;
        }
        if have == entry.bytes {
            break;
        }
        let mut request = client.get(url);
        if have > 0 {
            request = request.header(reqwest::header::RANGE, format!("bytes={have}-"));
        }
        let outcome = (|| -> Result<(), String> {
            let mut response = request.send().map_err(|e| e.to_string())?;
            let status = response.status();
            let append = match status.as_u16() {
                206 => true,
                200 => false, // server ignored the range: start over
                416 => return Ok(()), // nothing left to send; verified below
                _ => return Err(format!("HTTP {status} for {url}")),
            };
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(append)
                .truncate(!append)
                .open(&part)
                .map_err(|e| format!("{}: {e}", part.display()))?;
            let mut written = if append { have } else { 0 };
            let mut buffer = vec![0u8; 1 << 16];
            loop {
                let n = response.read(&mut buffer).map_err(|e| e.to_string())?;
                if n == 0 {
                    break;
                }
                written += n as u64;
                if written > entry.bytes {
                    return Err(format!("server sent more than the pinned {} bytes", entry.bytes));
                }
                file.write_all(&buffer[..n]).map_err(|e| e.to_string())?;
                progress(written, entry.bytes);
            }
            file.sync_all().map_err(|e| e.to_string())
        })();
        match outcome {
            Ok(()) => {
                let size = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
                if size == entry.bytes || attempts >= 5 {
                    break;
                }
            }
            Err(e) if attempts >= 5 => return Err(format!("download failed after {attempts} attempts: {e}")),
            Err(_) => std::thread::sleep(std::time::Duration::from_secs(2 * attempts as u64)),
        }
    }
    if let Err(e) = verify_archive(&part, entry) {
        let _ = std::fs::remove_file(&part);
        return Err(e);
    }
    std::fs::rename(&part, &done).map_err(|e| e.to_string())?;
    Ok(done)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::gpu_runtime::lock::tests::GGML;

    pub fn sha(bytes: &[u8]) -> String {
        hex(&Sha256::digest(bytes))
    }

    /// A zip with the given members and a lock entry pinning `pinned` of them.
    pub fn fixture(dir: &Path, members: &[(&str, &[u8])], pinned: &[&str]) -> (PathBuf, PackEntry) {
        let archive = dir.join("crispembed-cuda-backend-windows-x86_64.zip");
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
        for (name, body) in members {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(body).unwrap();
        }
        zip.finish().unwrap();
        let files = members
            .iter()
            .filter(|(n, _)| pinned.contains(n))
            .map(|(n, b)| (n.trim_start_matches("./").to_string(), PackFile { sha256: sha(b), bytes: b.len() as u64 }))
            .collect();
        let (sha256, bytes) = sha256_file(&archive).unwrap();
        let entry = PackEntry {
            asset: "crispembed-cuda-backend-windows-x86_64.zip".into(),
            release: "v0.17.22".into(),
            sha256,
            bytes,
            ggml_commit: GGML.into(),
            cuda: "13.0".into(),
            min_driver: "580.65".into(),
            module: "ggml-cuda.dll".into(),
            preload: vec!["cudart64_13.dll".into()],
            files,
        };
        (archive, entry)
    }

    fn standard(dir: &Path) -> (PathBuf, PackEntry) {
        fixture(
            dir,
            &[("ggml-cuda.dll", b"module"), ("cudart64_13.dll", b"runtime"), ("README.txt", b"unpinned")],
            &["ggml-cuda.dll", "cudart64_13.dll"],
        )
    }

    #[test]
    fn install_check_and_remove_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("runtime");
        let (archive, entry) = standard(tmp.path());
        let installed = install_from_archive(&root, "cuda", "windows-x86_64", &entry, &archive).unwrap();
        assert_eq!(installed.module, "ggml-cuda.dll");
        let dir = pack_dir(&root, "cuda");
        assert_eq!(std::fs::read(dir.join("ggml-cuda.dll")).unwrap(), b"module");
        assert!(!dir.join("README.txt").exists(), "unpinned members are not installed");
        check_installed(&root, "cuda", GGML, true).unwrap();
        assert!(check_installed(&root, "cuda", "ffff", false).unwrap_err().contains("reinstall"));
        assert!(remove(&root, "cuda").unwrap());
        assert!(!dir.exists());
        assert!(check_installed(&root, "cuda", GGML, false).is_err());
    }

    #[test]
    fn tampered_archive_or_member_is_rejected_without_leaving_a_pack() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("runtime");
        let (archive, mut entry) = standard(tmp.path());
        let mut wrong = entry.clone();
        wrong.sha256 = sha(b"other");
        assert!(install_from_archive(&root, "cuda", "windows-x86_64", &wrong, &archive).unwrap_err().contains("SHA-256"));
        // Archive hash fine, but a pinned member's hash is not.
        entry.files.get_mut("cudart64_13.dll").unwrap().sha256 = sha(b"different runtime");
        let err = install_from_archive(&root, "cuda", "windows-x86_64", &entry, &archive).unwrap_err();
        assert!(err.contains("cudart64_13.dll"), "{err}");
        assert!(!pack_dir(&root, "cuda").exists());
        assert!(std::fs::read_dir(&root).unwrap().next().is_none(), "staging cleaned up");
    }

    #[test]
    fn missing_pinned_file_and_nested_members_fail() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("runtime");
        let (archive, mut entry) = fixture(tmp.path(), &[("sub/ggml-cuda.dll", b"module"), ("cudart64_13.dll", b"x")], &["cudart64_13.dll"]);
        entry.files.insert("ggml-cuda.dll".into(), PackFile { sha256: sha(b"module"), bytes: 6 });
        let err = install_from_archive(&root, "cuda", "windows-x86_64", &entry, &archive).unwrap_err();
        assert!(err.contains("lacks pinned files"), "nested path must not satisfy a pin: {err}");
    }

    #[test]
    fn modified_installed_file_is_detected() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("runtime");
        let (archive, entry) = standard(tmp.path());
        install_from_archive(&root, "cuda", "windows-x86_64", &entry, &archive).unwrap();
        std::fs::write(pack_dir(&root, "cuda").join("cudart64_13.dll"), b"RUNTIME").unwrap();
        assert!(check_installed(&root, "cuda", GGML, false).is_ok(), "same size passes the cheap check");
        assert!(check_installed(&root, "cuda", GGML, true).unwrap_err().contains("modified"));
        std::fs::write(pack_dir(&root, "cuda").join("cudart64_13.dll"), b"rt").unwrap();
        assert!(check_installed(&root, "cuda", GGML, false).is_err());
    }

    #[test]
    fn reinstall_replaces_and_housekeeping_finishes_pending_removal() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("runtime");
        let (archive, entry) = standard(tmp.path());
        install_from_archive(&root, "cuda", "windows-x86_64", &entry, &archive).unwrap();
        install_from_archive(&root, "cuda", "windows-x86_64", &entry, &archive).unwrap();
        check_installed(&root, "cuda", GGML, true).unwrap();
        std::fs::write(pack_dir(&root, "cuda").join(REMOVE_MARKER), b"").unwrap();
        std::fs::create_dir_all(root.join(".trash-cuda-1")).unwrap();
        assert!(removal_pending(&root, "cuda"));
        housekeeping(&root, "cuda");
        assert!(!pack_dir(&root, "cuda").exists());
        assert!(!root.join(".trash-cuda-1").exists());
    }

    #[test]
    fn tar_gz_archives_are_supported() {
        let tmp = tempfile::tempdir().unwrap();
        let archive = tmp.path().join("crispembed-cuda-backend-linux-x86_64.tar.gz");
        {
            let gz = flate2::write::GzEncoder::new(std::fs::File::create(&archive).unwrap(), flate2::Compression::fast());
            let mut tar = tar::Builder::new(gz);
            for (name, body) in [("./libggml-cuda.so", &b"module"[..]), ("./libcudart.so.13", &b"rt"[..])] {
                let mut header = tar::Header::new_gnu();
                header.set_size(body.len() as u64);
                header.set_mode(0o644);
                header.set_cksum();
                tar.append_data(&mut header, name, body).unwrap();
            }
            tar.into_inner().unwrap().finish().unwrap();
        }
        let (sha256, bytes) = sha256_file(&archive).unwrap();
        let entry = PackEntry {
            asset: "crispembed-cuda-backend-linux-x86_64.tar.gz".into(),
            release: "v0.17.22".into(),
            sha256,
            bytes,
            ggml_commit: GGML.into(),
            cuda: "13.0".into(),
            min_driver: "580.65".into(),
            module: "libggml-cuda.so".into(),
            preload: vec![],
            files: [("libggml-cuda.so", &b"module"[..]), ("libcudart.so.13", &b"rt"[..])]
                .into_iter()
                .map(|(n, b)| (n.to_string(), PackFile { sha256: sha(b), bytes: b.len() as u64 }))
                .collect(),
        };
        let root = tmp.path().join("runtime");
        install_from_archive(&root, "cuda", "linux-x86_64", &entry, &archive).unwrap();
        assert_eq!(std::fs::read(pack_dir(&root, "cuda").join("libggml-cuda.so")).unwrap(), b"module");
    }

    #[test]
    fn verified_download_is_reused_without_network() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("runtime");
        let (archive, entry) = standard(tmp.path());
        std::fs::create_dir_all(root.join("downloads")).unwrap();
        std::fs::copy(&archive, root.join("downloads").join(&entry.asset)).unwrap();
        let mut seen = (0, 0);
        // An unroutable URL proves no request is made.
        let path = download(&root, "http://127.0.0.1:9/none", &entry, |d, t| seen = (d, t)).unwrap();
        assert_eq!(seen, (entry.bytes, entry.bytes));
        assert!(path.ends_with(&entry.asset));
    }
}
