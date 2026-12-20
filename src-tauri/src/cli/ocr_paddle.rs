//! One operator-trusted local document profile per worker process. No downloads,
//! model fallback, or changes to the released desktop runtime.
use super::ocr_worker_protocol::{serve, Request};
use image::{DynamicImage, ImageDecoder, ImageFormat, Limits};
use libloading::Library;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::ffi::{c_char, c_void, CString};
use std::fs::{self, File, OpenOptions};
use std::io::{Cursor, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

const ENGINE: &str = "paddleocr-vl-1.8";
const LAYOUT: &str = "b71687e9f7a8581855e06a306c2748cf310f7e8a0e6ef8e77087c96c139ac841";
const RECOGNIZER: &str = "fc6093699582feb01ee68851e8710a5ebc29423fe781fe50011fac70e38671b3";
const SOURCE: &str = "f81de9c1db9fa5efcc0e7b330ae139303293706c071bbaeea2b0e8cd21c66b61";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Profile {
    schema: String,
    library: PathBuf,
    library_sha256: String,
    layout: PathBuf,
    recognizer: PathBuf,
    slots: i32,
    threads: i32,
    max_tokens: i32,
    #[serde(default)]
    rectify: bool,
}

fn bounded_file(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    if !path.is_absolute() || !path.is_file() {
        return Err("expected an absolute path to a local regular file".into());
    }
    let mut bytes = vec![];
    File::open(path)
        .and_then(|f| f.take(limit + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    if bytes.is_empty() || bytes.len() as u64 > limit {
        return Err("empty or oversized local file".into());
    }
    Ok(bytes)
}

fn verify(path: &Path, digest: &str, role: &str) -> Result<(), String> {
    if !path.is_absolute() || !path.is_file() {
        return Err(format!("expected an absolute local {role} file"));
    }
    let mut hash = Sha256::new();
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    let size = std::io::copy(&mut file, &mut hash).map_err(|e| e.to_string())?;
    if size == 0 || hex::encode(hash.finalize()) != digest {
        return Err(format!("{role} SHA-256 mismatch"));
    }
    Ok(())
}

impl Profile {
    fn parse(bytes: &[u8]) -> Result<Self, String> {
        let p: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        if p.schema != "crispsorter.paddle.v1"
            || !(1..=16).contains(&p.slots)
            || !(1..=256).contains(&p.threads)
            || !(1..=8192).contains(&p.max_tokens)
            || p.library_sha256.len() != 64
            || !p
                .library_sha256
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        {
            return Err("invalid Paddle profile, digest or resource limits".into());
        }
        Ok(p)
    }
}

// Matches CrispEmbed src/paddle_document_api.h, ABI 1. Resolve symbols from
// this library only, even when the older desktop runtime is statically linked.
type Abi = unsafe extern "C" fn() -> i32;
type Init =
    unsafe extern "C" fn(*const c_char, *const c_char, i32, i32, i32, f32, i32, i32) -> *mut c_void;
type InitEx = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    i32,
    i32,
    i32,
    f32,
    i32,
    i32,
    i32,
) -> *mut c_void;
type Parse =
    unsafe extern "C" fn(*mut c_void, *const u8, usize, i32, i32, *mut usize) -> *const c_char;
type FreeJson = unsafe extern "C" fn(*const c_char);
type Free = unsafe extern "C" fn(*mut c_void);

struct Worker {
    _library: Library,
    profile: Profile,
    digest: String,
    context: *mut c_void,
    parse: Parse,
    free_json: FreeJson,
    free: Free,
}

impl Drop for Worker {
    fn drop(&mut self) {
        // SAFETY: sole owner, no outstanding calls, library outlives context.
        unsafe { (self.free)(self.context) }
    }
}

impl Worker {
    fn open(path: &Path) -> Result<Self, String> {
        let bytes = bounded_file(path, 65536)?;
        let profile = Profile::parse(&bytes)?;
        let digest = hex::encode(Sha256::digest(&bytes));
        verify(&profile.library, &profile.library_sha256, "native library")?;
        verify(&profile.layout, LAYOUT, "PP-DocLayoutV4 F32")?;
        verify(&profile.recognizer, RECOGNIZER, "PaddleOCR-VL-1.8 F16")?;
        let c_path = |p: &Path| {
            CString::new(p.to_str().ok_or("model path requires UTF-8")?)
                .map_err(|_| "invalid model path")
        };
        let layout = c_path(&profile.layout)?;
        let recognizer = c_path(&profile.recognizer)?;
        let missing = |_: libloading::Error| "missing Paddle document API v1";
        // SAFETY: explicit operator-trusted, immutable library and files. Resolve
        // all symbols before allocating. Never let a document choose this path.
        unsafe {
            let library = Library::new(&profile.library).map_err(|e| e.to_string())?;
            let abi = *library
                .get::<Abi>(b"crispembed_paddle_document_abi")
                .map_err(missing)?;
            if abi() != 1 {
                return Err("unsupported Paddle document API".into());
            }
            let parse = *library
                .get::<Parse>(b"crispembed_paddle_document_parse")
                .map_err(missing)?;
            let free_json = *library
                .get::<FreeJson>(b"crispembed_paddle_document_json_free")
                .map_err(missing)?;
            let free = *library
                .get::<Free>(b"crispembed_paddle_document_free")
                .map_err(missing)?;
            let (layout_ptr, rec) = (layout.as_ptr(), recognizer.as_ptr());
            let (threads, slots, cap) = (profile.threads, profile.slots, profile.max_tokens);
            let context = if profile.rectify {
                let init = *library
                    .get::<InitEx>(b"crispembed_paddle_document_init_ex")
                    .map_err(|_| "library lacks the page correction initializer")?;
                init(layout_ptr, rec, threads, slots, cap, 0.5, 0, 0, 1)
            } else {
                let init = *library
                    .get::<Init>(b"crispembed_paddle_document_init")
                    .map_err(missing)?;
                init(layout_ptr, rec, threads, slots, cap, 0.5, 0, 0)
            };
            if context.is_null() {
                return Err("Paddle initialization failed. Check CRISPEMBED_PADDLE_BATCH=1, CRISPEMBED_PP_DOCLAYOUT_V4=1 and, for page correction, CRISPEMBED_PADDLE_RECTIFY=1".into());
            }
            Ok(Self {
                _library: library,
                profile,
                digest,
                context,
                parse,
                free_json,
                free,
            })
        }
    }

    fn recognize(&mut self, request: &Request) -> Result<Value, String> {
        let (stream, journal_dir) = parse_paddle_args(&request.args)?;
        let mut response = if stream {
            let profile = self.digest.clone();
            let context = journal_dir.as_deref().map(|dir| JournalContext {
                dir,
                profile_sha256: &profile,
            });
            stream_document_with_journal(&request.path, context, |rgb| self.recognize_rgb(rgb))?
        } else {
            let bytes = bounded_file(&request.path, 128 << 20)?;
            let mut response = self.recognize_rgb(decode(&bytes)?)?;
            response["source_sha256"] = json!(hex::encode(Sha256::digest(&bytes)));
            response
        };
        response["profile_sha256"] = json!(self.digest);
        Ok(response)
    }

    fn recognize_rgb(&mut self, rgb: image::RgbImage) -> Result<Value, String> {
        let (w, h) = rgb.dimensions();
        let mut size = 0usize;
        // SAFETY: exact RGB8 buffer, and &mut self excludes concurrent calls.
        // Deserialize before freeing the independent native result.
        let doc = unsafe {
            let ptr = (self.parse)(
                self.context,
                rgb.as_ptr(),
                rgb.len(),
                w as i32,
                h as i32,
                &mut size,
            );
            if ptr.is_null() {
                return Err("native document parse failed".into());
            }
            let parsed = if size == 0 || size > 16 << 20 {
                Err("invalid native document size".into())
            } else {
                serde_json::from_slice::<Value>(std::slice::from_raw_parts(ptr.cast::<u8>(), size))
                    .map_err(|e| format!("invalid native JSON: {e}"))
            };
            (self.free_json)(ptr);
            parsed?
        };
        if doc["width"] != w
            || doc["height"] != h
            || doc["rgb_sha256"] != hex::encode(Sha256::digest(rgb.as_raw()))
        {
            return Err("native result does not match the input RGB page".into());
        }
        project(doc, &self.profile)
    }
}

const JOURNAL_SCHEMA: &str = "crispsorter.paddle_journal.v1";
const JOURNAL_COMPLETE_SCHEMA: &str = "crispsorter.paddle_journal_complete.v1";
const MAX_JOURNAL_FILE: u64 = 64 * 1024 * 1024;

fn digest_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn digest_file(path: &Path) -> Result<String, String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut File::open(path).map_err(|e| e.to_string())?, &mut hash)
        .map_err(|e| e.to_string())?;
    Ok(hex::encode(hash.finalize()))
}

fn read_journal_file(dir: &Path, name: &str) -> Result<Vec<u8>, String> {
    let path = dir.join(name);
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("journal file {name}: {e}"))?;
    if !meta.file_type().is_file()
        || meta.file_type().is_symlink()
        || meta.len() == 0
        || meta.len() > MAX_JOURNAL_FILE
    {
        return Err(format!("journal file {name} is not a bounded regular file"));
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    File::open(&path)
        .and_then(|f| f.take(MAX_JOURNAL_FILE + 1).read_to_end(&mut bytes))
        .map_err(|e| format!("read journal file {name}: {e}"))?;
    if bytes.len() as u64 > MAX_JOURNAL_FILE {
        return Err(format!("journal file {name} exceeds its size limit"));
    }
    Ok(bytes)
}

fn sync_journal_dir(dir: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        File::open(dir)
            .and_then(|f| f.sync_all())
            .map_err(|e| format!("sync journal directory: {e}"))?;
    }
    #[cfg(not(unix))]
    let _ = dir;
    Ok(())
}

fn write_journal_file(dir: &Path, name: &str, bytes: &[u8]) -> Result<(), String> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_JOURNAL_FILE {
        return Err(format!("journal file {name} would be empty or oversized"));
    }
    let target = dir.join(name);
    let mut tmp = tempfile::NamedTempFile::new_in(dir)
        .map_err(|e| format!("create journal temporary file: {e}"))?;
    tmp.write_all(bytes)
        .and_then(|_| tmp.as_file().sync_all())
        .map_err(|e| format!("write journal file {name}: {e}"))?;
    tmp.persist_noclobber(&target).map_err(|e| {
        format!(
            "journal file {name} already exists or cannot be committed: {}",
            e.error
        )
    })?;
    sync_journal_dir(dir)
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct JournalPage {
    schema: String,
    page_number: usize,
    source_sha256: String,
    profile_sha256: String,
    rgb_sha256: String,
    page: Value,
    page_sha256: String,
}

struct JournalContext<'a> {
    dir: &'a Path,
    profile_sha256: &'a str,
}

// One immutable manifest binds the source, model profile and worker executable.
// Every committed page is a separately complete record; complete.json is
// written only after every streamed page has been processed and ordered.
#[derive(Debug)]
struct PaddleJournal {
    dir: PathBuf,
    _lock: File,
    source_sha256: String,
    profile_sha256: String,
    pages: BTreeMap<usize, JournalPage>,
    complete: Option<Value>,
}

fn page_sha256(page: &Value) -> Result<String, String> {
    Ok(digest_hex(
        &serde_json::to_vec(page).map_err(|e| e.to_string())?,
    ))
}

impl PaddleJournal {
    fn open(
        dir: &Path,
        source_sha256: &str,
        profile_sha256: &str,
        format: &str,
    ) -> Result<Self, String> {
        if !dir.is_absolute() {
            return Err("Paddle page journal requires an absolute directory path".into());
        }
        match fs::symlink_metadata(dir) {
            Ok(meta) if meta.is_dir() && !meta.file_type().is_symlink() => {}
            Ok(_) => return Err("Paddle page journal path must be a real directory".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                fs::create_dir_all(dir).map_err(|e| format!("create Paddle page journal: {e}"))?;
            }
            Err(e) => return Err(format!("inspect Paddle page journal: {e}")),
        }
        let lock = OpenOptions::new()
            .create(true)
            .write(true)
            .open(dir.join(".lock"))
            .map_err(|e| format!("open Paddle page journal lock: {e}"))?;
        lock.try_lock()
            .map_err(|_| "Paddle page journal is already in use by another worker".to_string())?;
        let worker_sha256 = digest_file(&std::env::current_exe().map_err(|e| e.to_string())?)?;
        let expected = json!({
            "schema": JOURNAL_SCHEMA,
            "engine": ENGINE,
            "format": format,
            "source_sha256": source_sha256,
            "profile_sha256": profile_sha256,
            "worker_sha256": worker_sha256,
            "layout_sha256": LAYOUT,
            "recognizer_sha256": RECOGNIZER,
            "source_model_sha256": SOURCE,
        });
        let manifest_path = dir.join("manifest.json");
        match fs::symlink_metadata(&manifest_path) {
            Ok(_) => {
                let bytes = read_journal_file(dir, "manifest.json")?;
                let actual: Value = serde_json::from_slice(&bytes)
                    .map_err(|e| format!("invalid journal manifest: {e}"))?;
                if actual != expected {
                    return Err(
                        "Paddle page journal manifest does not match this source, profile, engine or worker"
                            .into(),
                    );
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let entries = fs::read_dir(dir)
                    .map_err(|e| format!("list Paddle page journal: {e}"))?
                    .filter_map(|entry| entry.ok())
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect::<Vec<_>>();
                if entries.iter().any(|name| {
                    name == "complete.json"
                        || (name.starts_with("page-") && name.ends_with(".json"))
                }) {
                    return Err("Paddle page journal has page records but no manifest".into());
                }
                write_journal_file(
                    dir,
                    "manifest.json",
                    &serde_json::to_vec(&expected).map_err(|e| e.to_string())?,
                )?;
            }
            Err(e) => return Err(format!("inspect Paddle page journal manifest: {e}")),
        }

        let mut pages = BTreeMap::new();
        let entries = fs::read_dir(dir).map_err(|e| format!("list Paddle page journal: {e}"))?;
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("page-") || !name.ends_with(".json") {
                continue;
            }
            let digits = &name["page-".len()..name.len() - ".json".len()];
            if digits.len() != 8 || !digits.bytes().all(|b| b.is_ascii_digit()) {
                return Err("invalid Paddle page journal record name".into());
            }
            let number: usize = digits
                .parse()
                .map_err(|_| "invalid page number".to_string())?;
            if number == 0 || name != format!("page-{number:08}.json") {
                return Err("invalid Paddle page journal record name".into());
            }
            let bytes = read_journal_file(dir, &name)?;
            let record: JournalPage = serde_json::from_slice(&bytes)
                .map_err(|e| format!("invalid journal page {number}: {e}"))?;
            if record.schema != JOURNAL_SCHEMA
                || record.page_number != number
                || record.source_sha256 != source_sha256
                || record.profile_sha256 != profile_sha256
                || record.rgb_sha256.len() != 64
                || !record.rgb_sha256.bytes().all(|b| b.is_ascii_hexdigit())
                || record.page["page_number"] != json!(number)
                || record.page["ok"] != true
                || page_sha256(&record.page)? != record.page_sha256
            {
                return Err(format!(
                    "journal page {number} is corrupt or from another job"
                ));
            }
            if pages.insert(number, record).is_some() {
                return Err("duplicate Paddle page journal record".into());
            }
        }
        let contiguous = pages.keys().enumerate().all(|(i, n)| *n == i + 1);
        if !contiguous {
            return Err("Paddle page journal records are not contiguous from page 1".into());
        }
        let mut complete = None;
        if let Ok(meta) = fs::symlink_metadata(dir.join("complete.json")) {
            if !meta.is_file() {
                return Err("Paddle page journal complete marker is not a file".into());
            }
            let bytes = read_journal_file(dir, "complete.json")?;
            let marker: Value = serde_json::from_slice(&bytes)
                .map_err(|e| format!("invalid journal complete marker: {e}"))?;
            let count = marker["page_count"]
                .as_u64()
                .filter(|n| *n > 0)
                .ok_or("Paddle page journal complete marker has no page count")?
                as usize;
            let text = pages
                .values()
                .map(|p| p.page["text"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(crate::extractors::page_source::PAGE_SEPARATOR);
            let markdown = pages
                .values()
                .map(|p| p.page["markdown"].as_str().unwrap_or_default())
                .collect::<Vec<_>>()
                .join(crate::extractors::page_source::PAGE_SEPARATOR);
            if marker["schema"] != JOURNAL_COMPLETE_SCHEMA
                || marker["source_sha256"] != source_sha256
                || marker["profile_sha256"] != profile_sha256
                || marker["text_sha256"] != digest_hex(text.as_bytes())
                || marker["markdown_sha256"] != digest_hex(markdown.as_bytes())
                || pages.len() != count
                || marker["page_sha256"]
                    .as_array()
                    .filter(|a| a.len() == count)
                    .is_none_or(|a| {
                        a.iter().enumerate().any(|(i, sha)| {
                            pages.get(&(i + 1)).map(|p| p.page_sha256.as_str()) != sha.as_str()
                        })
                    })
            {
                return Err(
                    "Paddle page journal complete marker does not match its page records".into(),
                );
            }
            complete = Some(marker);
        }
        Ok(Self {
            dir: dir.to_path_buf(),
            _lock: lock,
            source_sha256: source_sha256.to_owned(),
            profile_sha256: profile_sha256.to_owned(),
            pages,
            complete,
        })
    }

    fn committed(&self, number: usize) -> Option<&JournalPage> {
        self.pages.get(&number)
    }

    fn next_page(&self) -> usize {
        self.pages.len() + 1
    }

    fn write_page(&mut self, number: usize, rgb_sha256: &str, page: &Value) -> Result<(), String> {
        if self.pages.contains_key(&number) {
            return Err("refusing to replace a committed Paddle page".into());
        }
        if number != self.next_page() {
            return Err("Paddle page journal records must be committed in source order".into());
        }
        let record = JournalPage {
            schema: JOURNAL_SCHEMA.into(),
            page_number: number,
            source_sha256: self.source_sha256.clone(),
            profile_sha256: self.profile_sha256.clone(),
            rgb_sha256: rgb_sha256.to_owned(),
            page: page.clone(),
            page_sha256: page_sha256(page)?,
        };
        let bytes = serde_json::to_vec(&record).map_err(|e| e.to_string())?;
        write_journal_file(&self.dir, &format!("page-{number:08}.json"), &bytes)?;
        self.pages.insert(number, record);
        Ok(())
    }

    fn finish(&self, pages: &[Value], text: &str, markdown: &str) -> Result<(), String> {
        if pages.len() != self.pages.len() {
            return Err("Paddle page journal has records beyond the completed source".into());
        }
        let mut digests = Vec::with_capacity(pages.len());
        for (i, page) in pages.iter().enumerate() {
            let sha = page_sha256(page)?;
            if self.pages.get(&(i + 1)).map(|r| &r.page_sha256) != Some(&sha) {
                return Err("Paddle page journal record does not match its output page".into());
            }
            digests.push(sha);
        }
        let marker = json!({
            "schema": JOURNAL_COMPLETE_SCHEMA,
            "source_sha256": self.source_sha256,
            "profile_sha256": self.profile_sha256,
            "page_count": pages.len(),
            "page_sha256": digests,
            "text_sha256": digest_hex(text.as_bytes()),
            "markdown_sha256": digest_hex(markdown.as_bytes()),
        });
        if let Some(existing) = &self.complete {
            if existing != &marker {
                return Err(
                    "Paddle page journal complete marker does not match the replayed output".into(),
                );
            }
            return Ok(());
        }
        write_journal_file(
            &self.dir,
            "complete.json",
            &serde_json::to_vec(&marker).map_err(|e| e.to_string())?,
        )
    }
}

fn parse_paddle_args(args: &[String]) -> Result<(bool, Option<PathBuf>), String> {
    match args {
        [flag, engine] if flag == "--engine" && engine == ENGINE => Ok((false, None)),
        [flag, engine, stream] if flag == "--engine" && engine == ENGINE && stream == "--stream-pages" => {
            Ok((true, None))
        }
        [flag, engine, stream, journal, dir]
            if flag == "--engine"
                && engine == ENGINE
                && stream == "--stream-pages"
                && journal == "--page-journal" =>
        {
            let dir = PathBuf::from(dir);
            if dir.as_os_str().is_empty() || !dir.is_absolute() {
                return Err("--page-journal requires an absolute directory path".into());
            }
            Ok((true, Some(dir)))
        }
        _ => Err(
            "Paddle profile expects --engine paddleocr-vl-1.8 and optionally --stream-pages [--page-journal ABSOLUTE_DIR]"
                .into(),
        ),
    }
}

// One NDJSON response per source, with an explicit array for multipage inputs.
// The producer never owns the recognizer. An error drops the channel before
// joining the producer, including when a late PDF or TIFF frame is malformed.
#[cfg_attr(not(test), allow(dead_code))]
fn stream_document(
    path: &Path,
    recognize: impl FnMut(image::RgbImage) -> Result<Value, String>,
) -> Result<Value, String> {
    stream_document_with_journal(path, None, recognize)
}

fn stream_document_with_journal(
    path: &Path,
    journal: Option<JournalContext<'_>>,
    mut recognize: impl FnMut(image::RgbImage) -> Result<Value, String>,
) -> Result<Value, String> {
    use crate::extractors::page_source;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !path.is_absolute() || !path.is_file() || !matches!(ext.as_str(), "pdf" | "tif" | "tiff") {
        return Err("--stream-pages expects an absolute local TIFF or PDF path".into());
    }
    // Snapshot once. The ID, digest and pixels always refer to the same revision.
    let mut snapshot = tempfile::Builder::new()
        .suffix(&format!(".{ext}"))
        .tempfile()
        .map_err(|e| e.to_string())?;
    let mut file = File::open(path).map_err(|e| e.to_string())?;
    std::io::copy(&mut file, snapshot.as_file_mut()).map_err(|e| e.to_string())?;
    let mut sha = Sha256::new();
    std::io::copy(
        &mut File::open(snapshot.path()).map_err(|e| e.to_string())?,
        &mut sha,
    )
    .map_err(|e| e.to_string())?;
    let source_sha256 = hex::encode(sha.finalize());
    let mut journal = match journal {
        Some(ctx) => Some(PaddleJournal::open(
            ctx.dir,
            &source_sha256,
            ctx.profile_sha256,
            &ext,
        )?),
        None => None,
    };
    let mut pages = Vec::new();
    let mut size = 0usize;
    let mut complete = true;
    let mut truncated = false;
    let mut paused_on_page = false;
    let mut expected = None;
    let mut text = Vec::new();
    let mut markdown = Vec::new();
    let stream = page_source::stream_rgb_pages(snapshot.path(), &ext, |index, total, rgb, points| {
        if index == 0 {
            expected = total;
        }
        anyhow::ensure!(
            index == pages.len() && expected == total && total.is_none_or(|n| index < n),
            "unexpected page order"
        );
        let rgb_sha256 = digest_hex(rgb.as_raw());
        let committed = journal.as_ref().and_then(|j| j.committed(index + 1));
        let page = if let Some(record) = committed {
            anyhow::ensure!(
                record.rgb_sha256 == rgb_sha256,
                "Paddle page journal committed pixels changed"
            );
            anyhow::ensure!(
                record.page["page_number"] == json!(index + 1)
                    && record.page["size_points"] == json!(points),
                "Paddle page journal page geometry changed"
            );
            record.page.clone()
        } else {
            let mut page = recognize(rgb).map_err(anyhow::Error::msg)?;
            page["page_number"] = json!(index + 1);
            page["size_points"] = json!(points);
            page
        };
        complete &= page["ok"] == true;
        truncated |= page["truncated"] == true;
        // Bound retained evidence independently of the raster queue. Reserve
        // space for the duplicate plain-text and Markdown views and envelope.
        let raw = page["text"].as_str().unwrap_or_default();
        let md = page["markdown"].as_str().unwrap_or_default();
        size += serde_json::to_vec(&page)?.len()
            + serde_json::to_vec(raw)?.len()
            + serde_json::to_vec(md)?.len()
            + 16;
        anyhow::ensure!(
            size <= 15 << 20,
            "structured document exceeds the response limit; split the source into smaller groups"
        );
        if let Some(j) = journal.as_mut() {
            if page["ok"] != true {
                paused_on_page = true;
            } else if j.committed(index + 1).is_none() {
                j.write_page(index + 1, &rgb_sha256, &page)
                    .map_err(anyhow::Error::msg)?;
            }
        }
        text.push(raw.to_owned());
        markdown.push(md.to_owned());
        pages.push(page);
        anyhow::ensure!(!paused_on_page, "incomplete journal page");
        Ok(())
    });
    match stream {
        Err(e) if !paused_on_page => {
            return Err(format!("Paddle stream failed on page {}: {e:#}", pages.len() + 1));
        }
        Ok(()) if pages.is_empty() || expected.is_some_and(|n| n != pages.len()) => {
            return Err("incomplete page stream".into());
        }
        _ => {}
    }
    let text_joined = text.join(page_source::PAGE_SEPARATOR);
    let markdown_joined = markdown.join(page_source::PAGE_SEPARATOR);
    if let Some(j) = journal.as_ref().filter(|_| !paused_on_page) {
        j.finish(&pages, &text_joined, &markdown_joined)?;
    }
    let mut out = json!({"ok":complete, "engine":ENGINE, "source_sha256":source_sha256,
        "page_count":pages.len(), "text":text_joined,
        "markdown":markdown_joined, "truncated":truncated,
        "finish_reason":if truncated {"length"} else if complete {"stop"} else {"error"}});
    if paused_on_page {
        out["error"] = json!(format!(
            "incomplete recognition on page {}; journal saved through page {}",
            pages.len(),
            pages.len() - 1
        ));
    } else if !complete {
        out["error"] = json!("incomplete recognition in page stream");
    }
    out["pages"] = Value::Array(pages);
    Ok(out)
}

fn decode(bytes: &[u8]) -> Result<image::RgbImage, String> {
    fn decode_one(
        mut decoder: impl ImageDecoder,
        limits: Limits,
    ) -> Result<image::RgbImage, String> {
        let (w, h) = decoder.dimensions();
        if !(2..=32768).contains(&w)
            || !(2..=32768).contains(&h)
            || u64::from(w) * u64::from(h) > 64_000_000
        {
            return Err("invalid or oversized RGB page".into());
        }
        decoder.set_limits(limits).map_err(|e| e.to_string())?;
        let orientation = decoder.orientation().map_err(|e| e.to_string())?;
        let mut image = DynamicImage::from_decoder(decoder).map_err(|e| e.to_string())?;
        image.apply_orientation(orientation);
        Ok(image.into_rgb8())
    }
    crate::extractors::image_input::validate(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(32768);
    limits.max_image_height = Some(32768);
    limits.max_alloc = Some(512 << 20);
    match image::guess_format(bytes) {
        Ok(ImageFormat::Png) => {
            let decoder =
                image::codecs::png::PngDecoder::with_limits(Cursor::new(bytes), limits.clone())
                    .map_err(|e| e.to_string())?;
            if decoder.is_apng().map_err(|e| e.to_string())? {
                return Err("animated PNG is not a single page".into());
            }
            decode_one(decoder, limits)
        }
        Ok(ImageFormat::Jpeg) => decode_one(
            image::codecs::jpeg::JpegDecoder::new(Cursor::new(bytes)).map_err(|e| e.to_string())?,
            limits,
        ),
        _ => Err("Paddle profile expects a single PNG or JPEG page".into()),
    }
}

fn verified_eos(block: &Value, max: i32) -> bool {
    let Some(ids) = block["token_ids"].as_array() else {
        return false;
    };
    let Some((terminal, tokens)) = ids.split_last() else {
        return false;
    };
    block["status"] == "eos"
        && block["terminal_token"].as_u64() == Some(2)
        && ids.len() <= max as usize
        && terminal.as_u64() == Some(2)
        && tokens.iter().all(|v| {
            v.as_u64()
                .is_some_and(|id| id != 2 && id <= i32::MAX as u64)
        })
        && block["mean_confidence"]
            .as_f64()
            .is_some_and(|c| (0.0..=1.0).contains(&c))
}

fn matches_correction(doc: &Value, rectify: bool) -> bool {
    if !rectify {
        return doc["crop_method"] == "clipped_projective_quad"
            && doc.get("page_correction").is_none()
            && doc.get("page_homography").is_none();
    }
    if doc["crop_method"] != "paddlex_page" {
        return false;
    }
    let turns = doc["clockwise_quarter_turns"].as_u64();
    match (
        doc["page_correction"].as_str(),
        turns,
        doc.get("page_homography"),
    ) {
        (Some("plain"), Some(0), Some(Value::Null))
        | (Some("quarter_turn"), Some(1..=3), Some(Value::Null)) => true,
        (Some("homography"), Some(0), Some(Value::Array(m))) => {
            m.len() == 9 && m.iter().all(Value::is_number)
        }
        _ => false,
    }
}

fn project(doc: Value, profile: &Profile) -> Result<Value, String> {
    if doc["schema"] != "crispembed.paddle_document.v1"
        || doc["layout"] != "PP-DocLayoutV4"
        || doc["recognizer"] != "PaddleOCR-VL-1.8"
        || doc["source_safetensors_sha256"] != SOURCE
        || doc["coordinates"] != "original_page_pixels"
        || !matches_correction(&doc, profile.rectify)
        || doc["slots"] != profile.slots
        || doc["max_tokens"] != profile.max_tokens
    {
        return Err("document schema, configuration or model mismatch".into());
    }
    let blocks = doc["blocks"]
        .as_array()
        .filter(|b| b.len() <= 300)
        .ok_or("invalid block array")?;
    let mut complete = doc["complete"] == true && doc["incomplete_blocks"] == 0;
    let mut truncated = doc["truncated_blocks"]
        .as_u64()
        .ok_or("missing truncation count")?
        != 0;
    let mut ranks = std::collections::HashMap::new();
    let mut labels = std::collections::HashSet::new();
    let mut text = vec![];
    let mut md = vec![];
    let mut images = 0;
    for (i, b) in blocks.iter().enumerate() {
        let query = b["query"]
            .as_u64()
            .filter(|q| *q < 300)
            .ok_or("missing query")?;
        let label = b["label_id"]
            .as_u64()
            .filter(|l| *l < 25)
            .ok_or("missing label")?;
        let next = ranks.len();
        let rank = *ranks.entry(query).or_insert(next);
        if b["block_id"] != i
            || !labels.insert((query, label))
            || b["rank"] != rank
            || rank + 1 != ranks.len()
            || !b["quad"]
                .as_array()
                .is_some_and(|q| q.len() == 8 && q.iter().all(Value::is_number))
        {
            return Err("invalid native reading order or geometry".into());
        }
        complete &= b["complete"] == true && b["warnings"].as_array().is_some_and(Vec::is_empty);
        if b["task"] == "image" {
            images += 1;
            complete &= b["status"] == "layout_only" && b.get("text").is_none();
            continue;
        }
        truncated |= b["status"] == "length";
        let raw = b["text"].as_str().unwrap_or_default();
        complete &= verified_eos(b, profile.max_tokens) && !raw.trim().is_empty();
        text.push(raw);
        let escaped = raw
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        md.push(match b["task"].as_str() {
            Some("table") => match b["table_html"].as_str().filter(|s| !s.trim().is_empty()) {
                Some(table) => table.to_owned(),
                None => {
                    complete = false;
                    escaped
                }
            },
            Some("formula") if b["label"] == "inline_formula" => format!("${escaped}$"),
            Some("formula") => format!("$$\n{escaped}\n$$"),
            Some("ocr") if b["label"] == "doc_title" => format!("# {escaped}"),
            Some("ocr") if b["label"] == "paragraph_title" => format!("## {escaped}"),
            Some("ocr") => escaped,
            _ => return Err("unknown native document task".into()),
        });
    }
    complete &= !text.is_empty() && !truncated && doc["layout_only_blocks"] == images;
    let mut result = json!({"engine":ENGINE, "ok":complete, "text":text.join("\n"), "markdown":md.join("\n\n"),
        "truncated":truncated, "finish_reason":if truncated {"length"} else if complete {"stop"} else {"error"}});
    if !complete {
        result["error"] = json!("incomplete page or missing native recognition evidence");
    }
    result["document"] = doc;
    Ok(result)
}

pub(super) fn run(profile: &Path) -> Result<(), String> {
    let stdin = std::io::stdin();
    if stdin.is_terminal() {
        return Err("Paddle worker expects redirected NDJSON stdin".into());
    }
    let mut worker = Worker::open(profile)?;
    serve(stdin.lock(), std::io::stdout().lock(), |request| {
        worker.recognize(request)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn profile() -> Value {
        json!({"schema":"crispsorter.paddle.v1", "slots":2,"threads":3,"max_tokens":3,
            "library":"test","layout":"test","recognizer":"test","library_sha256":LAYOUT})
    }
    fn page() -> Value {
        let blocks:Vec<_> = ["ocr","table","formula"].into_iter().enumerate().map(|(i,task)| {
            json!({"block_id":i, "query":i, "label_id":([6,21,5][i]),"rank":i, "task":task,"label":(["doc_title","table","display_formula"][i]),
                "quad":[0,0,1,0,1,1,0,1], "complete":true, "warnings":[], "status":"eos","token_ids":[4,5,2],
                "terminal_token":2, "text":(["Title","<fcel>1<nl>","x=5"][i]),"mean_confidence":0.95,
                "table_html":"<table><tr><td>1</td></tr></table>"})
        }).collect();
        json!({"schema":"crispembed.paddle_document.v1","layout":"PP-DocLayoutV4","recognizer":"PaddleOCR-VL-1.8",
            "source_safetensors_sha256":SOURCE,"slots":2,"max_tokens":3,"coordinates":"original_page_pixels","crop_method":"clipped_projective_quad",
            "complete":true,"incomplete_blocks":0,"truncated_blocks":0,"layout_only_blocks":0,"blocks":blocks})
    }
    fn settings() -> Profile {
        Profile::parse(&serde_json::to_vec(&profile()).unwrap()).unwrap()
    }
    #[test]
    fn profile_is_strict_and_limits_are_bounded() {
        for (k, v) in [
            ("slots", json!(17)),
            ("max_tokens", json!(0)),
            ("threads", json!(257)),
            ("library_sha256", json!("invalid")),
            ("download", json!(true)),
            ("rectify", json!(1)),
        ] {
            let mut p = profile();
            p[k] = v;
            assert!(Profile::parse(&serde_json::to_vec(&p).unwrap()).is_err());
        }
        let exe = std::env::current_exe().unwrap();
        assert!(verify(&exe, LAYOUT, "library")
            .unwrap_err()
            .contains("SHA-256"));
        assert!(verify(Path::new("local.so"), LAYOUT, "library").is_err());
    }
    #[test]
    fn correction_requires_explicit_profile_and_matching_page_evidence() {
        let mut p = settings();
        assert!(!p.rectify);
        p.rectify = true;
        let mut d = page();
        assert!(project(d.clone(), &p).is_err());
        d["crop_method"] = json!("paddlex_page");
        d["page_correction"] = json!("quarter_turn");
        d["clockwise_quarter_turns"] = json!(1);
        d["page_homography"] = Value::Null;
        assert!(project(d.clone(), &settings()).is_err());
        assert!(project(d.clone(), &p).is_ok());
        d["page_correction"] = json!("homography");
        assert!(project(d.clone(), &p).is_err());
        d["page_homography"] = json!([1, 0, 0, 0, 1, 0, 0, 0, 1]);
        assert!(project(d.clone(), &p).is_err());
        d["clockwise_quarter_turns"] = json!(0);
        assert!(project(d, &p).is_ok());
    }
    #[test]
    fn raw_and_readable_views_preserve_terminal_at_cap() {
        let result = project(page(), &settings()).unwrap();
        assert_eq!(result["text"], "Title\n<fcel>1<nl>\nx=5");
        assert_eq!(
            result["markdown"],
            "# Title\n\n<table><tr><td>1</td></tr></table>\n\n$$\nx=5\n$$"
        );
        assert_eq!(result["document"], page());
        assert_eq!(result["ok"], true);
        assert_eq!(result["finish_reason"], "stop");
    }
    #[test]
    fn unverified_or_missing_results_are_not_successes() {
        for (key, value) in [
            ("token_ids", json!([])),
            ("token_ids", json!([2, 4, 2])),
            ("token_ids", json!([4, 5, 6, 2])),
            ("status", json!("cancelled")),
            ("terminal_token", json!(-1)),
            ("warnings", json!(["bad"])),
            ("mean_confidence", json!(null)),
            ("table_html", json!("")),
        ] {
            let mut d = page();
            d["blocks"][1][key] = value;
            let r = project(d.clone(), &settings()).unwrap();
            assert_eq!(r["ok"], false);
            assert_eq!(r["document"], d);
        }
        let mut d = page();
        d["blocks"][1]["status"] = json!("length");
        let out = project(d, &settings()).unwrap();
        assert_eq!(out["finish_reason"], "length");
        assert_eq!(out["truncated"], true);
    }
    #[test]
    fn reject_layout_only_or_inconsistent_provenance() {
        let mut d = page();
        d["blocks"] = json!([{"task":"image","label_id":14,"query":1,"rank":0,"warnings":[],
            "complete":true,"status":"layout_only","quad":[0,0,1,0,1,1,0,1],"block_id":0}]);
        d["layout_only_blocks"] = json!(1);
        assert_eq!(project(d, &settings()).unwrap()["ok"], false);
        for key in ["rank", "query", "block_id", "quad"] {
            let mut d = page();
            d["blocks"][1][key] = json!(null);
            assert!(project(d, &settings()).is_err());
        }
        let mut d = page();
        d["source_safetensors_sha256"] = json!(LAYOUT);
        assert!(project(d, &settings()).is_err());
    }
    #[test]
    fn decode_only_single_complete_page() {
        assert!(decode(b"%PDF-1.7").is_err());
        let img = image::RgbImage::from_pixel(8, 8, image::Rgb([8, 20, 19]));
        for format in [ImageFormat::Png, ImageFormat::Jpeg] {
            let mut bytes = Cursor::new(Vec::new());
            img.write_to(&mut bytes, format).unwrap();
            let bytes = bytes.into_inner();
            assert_eq!(decode(&bytes).unwrap().dimensions(), (8, 8));
            if format == ImageFormat::Jpeg {
                assert!(decode(&bytes[..bytes.len() - 2]).is_err());
            }
        }
    }

    #[test]
    fn normalize_exif_before_binding_the_rgb_page() {
        use image::ImageEncoder;
        let mut bytes = vec![];
        let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut bytes);
        // Little-endian TIFF, one orientation entry (6 = clockwise 90°).
        encoder
            .set_exif_metadata(vec![
                73, 73, 42, 0, 8, 0, 0, 0, 1, 0, 18, 1, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0,
            ])
            .unwrap();
        encoder
            .write_image(&[80; 8 * 12 * 3], 8, 12, image::ExtendedColorType::Rgb8)
            .unwrap();
        assert_eq!(decode(&bytes).unwrap().dimensions(), (12, 8));
    }

    fn tiff_pages(levels: &[u8]) -> (tempfile::NamedTempFile, PathBuf) {
        use tiff::encoder::{colortype, TiffEncoder};
        let temp = tempfile::Builder::new().suffix(".tiff").tempfile().unwrap();
        {
            let mut enc = TiffEncoder::new(File::create(temp.path()).unwrap()).unwrap();
            for level in levels {
                enc.write_image::<colortype::Gray8>(8, 8, &[*level; 64])
                    .unwrap();
            }
        }
        let source = temp.path().canonicalize().unwrap();
        (temp, source)
    }

    #[test]
    fn structured_journal_resumes_commits_and_rejects_tampering() {
        let (_first, source) = tiff_pages(&[32, 98]);
        let (_second, other_source) = tiff_pages(&[33, 98]);
        let root = tempfile::tempdir().unwrap();
        let job = root.path().join("job");
        let profile = "a".repeat(64);
        let source_sha = digest_file(&source).unwrap();
        let text_of = |rgb: image::RgbImage| {
            let mut d = page();
            d["blocks"][0]["text"] = json!(rgb.as_raw()[0].to_string());
            project(d, &settings())
        };
        let baseline = stream_document(&source, |rgb| text_of(rgb)).unwrap();
        let mut calls = Vec::new();
        let err = stream_document_with_journal(
            &source,
            Some(JournalContext {
                dir: &job,
                profile_sha256: &profile,
            }),
            |rgb| {
                let level = rgb.as_raw()[0];
                calls.push(level);
                if level == 98 {
                    return Err("interrupted page".into());
                }
                text_of(rgb)
            },
        )
        .unwrap_err();
        assert!(err.contains("page 2"), "{err}");
        assert_eq!(calls, [32, 98]);
        assert!(job.join("manifest.json").is_file());
        assert!(job.join("page-00000001.json").is_file());
        assert!(!job.join("page-00000002.json").exists());
        assert!(!job.join("complete.json").exists());

        calls.clear();
        let resumed = stream_document_with_journal(
            &source,
            Some(JournalContext {
                dir: &job,
                profile_sha256: &profile,
            }),
            |rgb| {
                calls.push(rgb.as_raw()[0]);
                text_of(rgb)
            },
        )
        .unwrap();
        assert_eq!(calls, [98]);
        assert_eq!(resumed, baseline);
        assert!(job.join("page-00000002.json").is_file());
        assert!(job.join("complete.json").is_file());

        calls.clear();
        let replayed = stream_document_with_journal(
            &source,
            Some(JournalContext {
                dir: &job,
                profile_sha256: &profile,
            }),
            |rgb| {
                calls.push(rgb.as_raw()[0]);
                text_of(rgb)
            },
        )
        .unwrap();
        assert!(calls.is_empty());
        assert_eq!(replayed, baseline);

        // A job directory is exclusive while one worker holds its lock.
        let first = PaddleJournal::open(&job, &source_sha, &profile, "tiff").unwrap();
        let err = PaddleJournal::open(&job, &source_sha, &profile, "tiff").unwrap_err();
        assert!(err.contains("already in use"), "{err}");
        drop(first);
        drop(PaddleJournal::open(&job, &source_sha, &profile, "tiff").unwrap());

        // Source, profile and worker identity are bound by the manifest.
        let err = stream_document_with_journal(
            &other_source,
            Some(JournalContext {
                dir: &job,
                profile_sha256: &profile,
            }),
            |rgb| text_of(rgb),
        )
        .unwrap_err();
        assert!(err.contains("manifest does not match"), "{err}");
        let other_profile = "b".repeat(64);
        let err = stream_document_with_journal(
            &source,
            Some(JournalContext {
                dir: &job,
                profile_sha256: &other_profile,
            }),
            |rgb| text_of(rgb),
        )
        .unwrap_err();
        assert!(err.contains("manifest does not match"), "{err}");

        // A swapped or damaged committed page is refused, not silently rebuilt.
        let page_path = job.join("page-00000001.json");
        let good_page = fs::read(&page_path).unwrap();
        let mut record: Value = serde_json::from_slice(&good_page).unwrap();
        record["page"]["document"]["blocks"][0]["text"] = json!("tampered");
        fs::write(&page_path, serde_json::to_vec(&record).unwrap()).unwrap();
        let err = PaddleJournal::open(&job, &source_sha, &profile, "tiff").unwrap_err();
        assert!(err.contains("corrupt") || err.contains("complete"), "{err}");
        fs::write(&page_path, &good_page).unwrap();

        let complete_path = job.join("complete.json");
        let good_complete = fs::read(&complete_path).unwrap();
        let mut marker: Value = serde_json::from_slice(&good_complete).unwrap();
        marker["text_sha256"] = json!("0".repeat(64));
        fs::write(&complete_path, serde_json::to_vec(&marker).unwrap()).unwrap();
        let err = PaddleJournal::open(&job, &source_sha, &profile, "tiff").unwrap_err();
        assert!(err.contains("complete marker"), "{err}");
        fs::write(&complete_path, &good_complete).unwrap();
        assert!(PaddleJournal::open(&job, &source_sha, &profile, "tiff").is_ok());

        let ok = |args: &[&str]| {
            parse_paddle_args(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>())
        };
        assert!(ok(&["--engine", ENGINE]).unwrap() == (false, None));
        assert!(ok(&["--engine", ENGINE, "--stream-pages"]).unwrap() == (true, None));
        assert!(
            ok(&[
                "--engine",
                ENGINE,
                "--stream-pages",
                "--page-journal",
                "/tmp/j"
            ])
            .unwrap()
                == (true, Some(PathBuf::from("/tmp/j")))
        );
        assert!(ok(&[
            "--engine",
            ENGINE,
            "--stream-pages",
            "--page-journal",
            "relative"
        ])
        .is_err());
        assert!(ok(&["--engine", ENGINE, "--page-journal", "/tmp/j"]).is_err());
        assert!(ok(&[
            "--engine",
            ENGINE,
            "--stream-pages",
            "--page-journal",
            "/tmp/j",
            "extra"
        ])
        .is_err());
    }

    #[test]
    fn structured_journal_retries_incomplete_recognition() {
        let (_temp, source) = tiff_pages(&[32, 98, 120]);
        let root = tempfile::tempdir().unwrap();
        let job = root.path().join("job");
        let profile = "a".repeat(64);
        let context = || JournalContext {
            dir: &job,
            profile_sha256: &profile,
        };
        let mut calls = Vec::new();
        let incomplete = stream_document_with_journal(&source, Some(context()), |rgb| {
            let level = rgb.as_raw()[0];
            calls.push(level);
            let mut d = page();
            d["blocks"][0]["text"] = json!(level.to_string());
            if level == 98 {
                d["blocks"][0]["status"] = json!("length");
            }
            project(d, &settings())
        })
        .unwrap();
        assert_eq!(calls, [32, 98]);
        assert_eq!(incomplete["ok"], false);
        assert_eq!(incomplete["finish_reason"], "length");
        assert_eq!(
            incomplete["pages"][1]["document"]["blocks"][0]["text"],
            "98"
        );
        assert!(job.join("page-00000001.json").is_file());
        assert!(!job.join("page-00000002.json").exists());
        assert!(!job.join("complete.json").exists());

        calls.clear();
        let resumed = stream_document_with_journal(&source, Some(context()), |rgb| {
            let level = rgb.as_raw()[0];
            calls.push(level);
            let mut d = page();
            d["blocks"][0]["text"] = json!(level.to_string());
            project(d, &settings())
        })
        .unwrap();
        assert_eq!(calls, [98, 120]);
        assert_eq!(resumed["ok"], true);
        assert_eq!(resumed["page_count"], 3);
        assert!(job.join("complete.json").is_file());
    }

    #[test]
    fn in_memory_tiff_retains_order_and_partial_block_evidence() {
        use tiff::encoder::{colortype, TiffEncoder};
        let temp = tempfile::Builder::new().suffix(".tiff").tempfile().unwrap();
        {
            let mut enc = TiffEncoder::new(File::create(temp.path()).unwrap()).unwrap();
            for level in [32, 98] {
                enc.write_image::<colortype::Gray8>(8, 8, &[level; 64])
                    .unwrap();
            }
        }
        let source = temp.path().canonicalize().unwrap();
        let response = stream_document(&source, |rgb| {
            let mut d = page();
            let b = &mut d["blocks"][0];
            b["text"] = json!(rgb.as_raw()[0].to_string());
            if rgb.as_raw()[0] == 98 {
                b["status"] = json!("length");
            }
            project(d, &settings())
        })
        .unwrap();
        assert_eq!(response["page_count"], 2);
        assert_eq!(response["finish_reason"], "length");
        assert_eq!(response["ok"], false);
        assert_eq!(response["pages"][0]["ok"], true);
        assert_eq!(response["pages"][1]["document"]["blocks"][0]["text"], "98");
        assert_eq!(
            response["source_sha256"],
            hex::encode(Sha256::digest(std::fs::read(&source).unwrap()))
        );
        assert_eq!(
            response["text"],
            "32\n<fcel>1<nl>\nx=5\x0c98\n<fcel>1<nl>\nx=5"
        );
        assert!(stream_document(&source, |_| Err("stop".into()))
            .unwrap_err()
            .contains("page 1"));
    }
}
