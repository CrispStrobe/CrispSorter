//! One operator-trusted local document profile per worker process. No downloads,
//! model fallback, or changes to the released desktop runtime.
use super::ocr_worker_protocol::{serve, Request};
use image::{DynamicImage, ImageDecoder, ImageFormat, Limits};
use libloading::Library;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::ffi::{c_char, c_void, CString};
use std::fs::File;
use std::io::{Cursor, IsTerminal, Read};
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
        let mut response = if request.args == ["--engine", ENGINE, "--stream-pages"] {
            stream_document(&request.path, |rgb| self.recognize_rgb(rgb))?
        } else if request.args == ["--engine", ENGINE] {
            let bytes = bounded_file(&request.path, 128 << 20)?;
            let mut response = self.recognize_rgb(decode(&bytes)?)?;
            response["source_sha256"] = json!(hex::encode(Sha256::digest(&bytes)));
            response
        } else {
            return Err(
                "Paddle profile expects --engine paddleocr-vl-1.8 and optionally --stream-pages"
                    .into(),
            );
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

// One NDJSON response per source, with an explicit array for multipage inputs.
// The producer never owns the recognizer. An error drops the channel before
// joining the producer, including when a late PDF or TIFF frame is malformed.
fn stream_document(
    path: &Path,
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
    let mut pages = Vec::new();
    let mut size = 0usize;
    let mut complete = true;
    let mut truncated = false;
    let mut expected = None;
    let mut text = Vec::new();
    let mut markdown = Vec::new();
    page_source::stream_rgb_pages(snapshot.path(), &ext, |index, total, rgb, points| {
        if index == 0 {
            expected = total;
        }
        anyhow::ensure!(
            index == pages.len() && expected == total && total.is_none_or(|n| index < n),
            "unexpected page order"
        );
        let mut page = recognize(rgb).map_err(anyhow::Error::msg)?;
        page["page_number"] = json!(index + 1);
        page["size_points"] = json!(points);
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
        text.push(raw.to_owned());
        markdown.push(md.to_owned());
        pages.push(page);
        Ok(())
    })
    .map_err(|e| format!("Paddle stream failed on page {}: {e:#}", pages.len() + 1))?;
    if pages.is_empty() || expected.is_some_and(|n| n != pages.len()) {
        return Err("incomplete page stream".into());
    }
    let mut out = json!({"ok":complete, "engine":ENGINE, "source_sha256":hex::encode(sha.finalize()),
        "page_count":pages.len(), "text":text.join(page_source::PAGE_SEPARATOR),
        "markdown":markdown.join(page_source::PAGE_SEPARATOR), "truncated":truncated,
        "finish_reason":if truncated {"length"} else if complete {"stop"} else {"error"}});
    if !complete {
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
