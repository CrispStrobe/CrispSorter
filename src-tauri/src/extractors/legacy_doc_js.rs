//! Legacy word-processing text through the vendored `legacy-doc-parser.js`.
//!
//! The bundle is the `dart compile js` build of the MPL-2.0 Dart package
//! [legacy-doc-parser](https://github.com/CrispStrobe/legacy-doc-parser),
//! released by that repository's CI and vendored under
//! `resources/legacy-doc-parser/` with its SHA-256 in `lock.json`. It reads
//! Word 97–2003 (`.doc`/`.dot`, all stories, lenient on damaged non-text
//! parts), Word 6/95 main text, Word for DOS, Windows Write, Word for Windows
//! 1.x/2.x and WordPerfect 5.x, and reports encrypted files as such.
//!
//! It runs in-process in QuickJS (`rquickjs`): no subprocess, no files, no
//! network. The bundle is embedded with `include_bytes!` rather than loaded
//! from the app's resource directory: it is about 0.5 MB, the CLI, tests and
//! every bundle layout then find it without path resolution, and the bytes
//! that were checksum-verified at build time are the bytes that run.
//!
//! Each QuickJS runtime is owned by one of a few dedicated worker threads
//! (one runtime per thread, compiled once and reused) whose native stack size
//! is known, so the engine's stack limit is enforced below it. Every call has
//! a memory limit, an input size cap and a deadline enforced by the engine's
//! interrupt handler. A runtime that timed out or ran out of memory is
//! discarded and rebuilt for the next file.
//!
//! Dispatch ([`extract`]): the leading bytes decide the reader, not the
//! extension, so a WordPerfect or Word for DOS file named `.doc` is read
//! correctly. When the parser cannot read a `.doc`/`.dot` (other than an
//! encrypted one), anydoc is tried as a fallback where it is compiled in.

use crate::extractors::{anydoc_conv, AnydocMode, ExtractedDocument};
use std::fmt;
use std::path::Path;
use std::time::Duration;

/// The vendored bundle and its host prelude, as released.
#[cfg(any(feature = "legacy-doc-js", test))]
pub(crate) const BUNDLE_JS: &[u8] =
    include_bytes!("../../resources/legacy-doc-parser/legacy-doc-parser.js");
#[cfg(any(feature = "legacy-doc-js", test))]
pub(crate) const PRELUDE_JS: &[u8] =
    include_bytes!("../../resources/legacy-doc-parser/legacy-doc-parser.prelude.js");

/// Largest input handed to the parser (its own compound-file limit).
pub const MAX_INPUT_BYTES: u64 = 64 * 1024 * 1024;
/// Wall-clock budget of one extraction.
pub const TIMEOUT: Duration = Duration::from_secs(30);
/// JavaScript heap limit of one runtime (bundle, input and working copies).
pub const MEMORY_LIMIT_BYTES: usize = 1024 * 1024 * 1024;

/// Extensions routed to this reader when the feature is compiled in.
pub const EXTS: &[&str] = &["doc", "dot", "wpd", "wp", "wp5", "wri"];

/// Whether the `legacy-doc-js` feature was compiled in.
pub fn is_available() -> bool {
    cfg!(feature = "legacy-doc-js")
}

/// Whether `ext` (lowercase or not) is read by this module in this build.
pub fn handles_ext(ext: &str) -> bool {
    is_available() && EXTS.contains(&ext.to_ascii_lowercase().as_str())
}

/// The container a file actually is, from its first bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacySignature {
    /// OLE compound file: Word 97–2003, Word 6/95 (and other Office files).
    Compound,
    /// WordPerfect (`FF 57 50 43`).
    WordPerfect,
    /// Word for DOS, Windows Write, Word for Windows 1.x/2.x.
    EarlyWord,
    /// Anything else (RTF, HTML, ZIP, text …).
    Other,
}

/// Classifies `bytes` by signature, matching the parser's own sniffing.
pub fn sniff(bytes: &[u8]) -> LegacySignature {
    const OLE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
    const EARLY: [[u8; 4]; 5] = [
        [0x31, 0xBE, 0x00, 0x00], // Word for DOS / Write
        [0x32, 0xBE, 0x00, 0x00], // Write with OLE objects
        [0x9B, 0xA5, 0x21, 0x00], // Word for Windows 1.x
        [0x9C, 0xA5, 0x21, 0x00], // Word for Windows 1.x
        [0xDB, 0xA5, 0x2D, 0x00], // Word for Windows 2.x
    ];
    if bytes.starts_with(&OLE) {
        LegacySignature::Compound
    } else if bytes.starts_with(&[0xFF, 0x57, 0x50, 0x43]) {
        LegacySignature::WordPerfect
    } else if EARLY.iter().any(|magic| bytes.starts_with(magic)) {
        LegacySignature::EarlyWord
    } else {
        LegacySignature::Other
    }
}

/// Text read by the parser and how it was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacyDocText {
    pub text: String,
    /// Parser file kind: `compound`, `wordForDos`, `wordPerfect`.
    pub kind: String,
    /// Reader used: `structured`, `pieceTable`, `damagedContainer`,
    /// `earlyWord`, `wordPerfect`.
    pub source: String,
    pub warnings: Vec<String>,
    pub limitations: Vec<String>,
}

/// Why the parser produced no text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegacyDocError {
    /// Encrypted or password-protected; no reader decrypts.
    Encrypted(String),
    /// A recognised legacy variant the parser cannot read (fast-saved
    /// Word 2, WordPerfect 6+ …).
    Unsupported(String),
    /// Not a legacy word-processing file; `kind` is the parser's detection.
    NotLegacy { kind: String, message: String },
    /// Damaged beyond reading.
    Invalid(String),
    /// The parser failed unexpectedly (including running out of memory).
    Internal(String),
    /// The deadline passed.
    Timeout,
    /// The input exceeds [`MAX_INPUT_BYTES`].
    TooLarge(u64),
    /// The engine could not be set up or the reader is not compiled in.
    Engine(String),
}

impl fmt::Display for LegacyDocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Encrypted(message) => write!(f, "encrypted document: {message}"),
            Self::Unsupported(message) => write!(f, "unsupported legacy format: {message}"),
            Self::NotLegacy { kind, message } => write!(f, "not a legacy word-processing file ({kind}): {message}"),
            Self::Invalid(message) => write!(f, "unreadable document: {message}"),
            Self::Internal(message) => write!(f, "legacy document parser failed: {message}"),
            Self::Timeout => write!(f, "legacy document parser exceeded {} s", TIMEOUT.as_secs()),
            Self::TooLarge(bytes) => write!(f, "{bytes} bytes exceeds the {MAX_INPUT_BYTES}-byte limit"),
            Self::Engine(message) => write!(f, "legacy document engine unavailable: {message}"),
        }
    }
}

impl std::error::Error for LegacyDocError {}

/// Parses the bundle's JSON result.
fn parse_result(json: &str) -> Result<LegacyDocText, LegacyDocError> {
    #[derive(serde::Deserialize)]
    struct Failure {
        #[serde(rename = "type")]
        kind: String,
        #[serde(default)]
        message: String,
        #[serde(rename = "kind", default)]
        file_kind: Option<String>,
    }
    #[derive(serde::Deserialize)]
    struct Reply {
        ok: bool,
        #[serde(default)]
        kind: String,
        #[serde(default)]
        source: String,
        #[serde(default)]
        text: String,
        #[serde(default)]
        warnings: Vec<String>,
        #[serde(default)]
        limitations: Vec<String>,
        error: Option<Failure>,
    }
    let reply: Reply = serde_json::from_str(json)
        .map_err(|e| LegacyDocError::Internal(format!("malformed parser result: {e}")))?;
    if reply.ok {
        return Ok(LegacyDocText {
            text: reply.text,
            kind: reply.kind,
            source: reply.source,
            warnings: reply.warnings,
            limitations: reply.limitations,
        });
    }
    let failure = reply.error.unwrap_or(Failure {
        kind: "internal".into(),
        message: "parser reported failure without details".into(),
        file_kind: None,
    });
    Err(match failure.kind.as_str() {
        "encrypted" => LegacyDocError::Encrypted(failure.message),
        "unsupported" => LegacyDocError::Unsupported(failure.message),
        "notLegacyWord" => LegacyDocError::NotLegacy {
            kind: failure.file_kind.unwrap_or_else(|| "unknown".into()),
            message: failure.message,
        },
        "invalid" => LegacyDocError::Invalid(failure.message),
        _ => LegacyDocError::Internal(failure.message),
    })
}

/// Extracts text from `bytes` with the embedded parser.
pub fn extract_bytes(bytes: Vec<u8>, include_hidden_text: bool) -> Result<LegacyDocText, LegacyDocError> {
    if bytes.len() as u64 > MAX_INPUT_BYTES {
        return Err(LegacyDocError::TooLarge(bytes.len() as u64));
    }
    engine::run(bytes, include_hidden_text)
}

/// Whether anydoc may read this file after the parser declined it.
fn anydoc_fallback_allowed(ext: &str, mode: AnydocMode) -> bool {
    mode != AnydocMode::Never
        && anydoc_conv::is_available()
        && anydoc_conv::ANYDOC_ONLY_EXTS.contains(&ext)
}

fn document(text: LegacyDocText, ext: &str) -> ExtractedDocument {
    ExtractedDocument { full_text: text.text, ext: ext.to_string(), ..Default::default() }
}

/// The registry entry for [`EXTS`]: the embedded parser first, then anydoc
/// for `.doc`/`.dot` it could not read (never for encrypted files, which no
/// reader decrypts, so the typed error reaches the caller).
pub fn extract(path: &Path, ext: &str, mode: AnydocMode) -> anyhow::Result<ExtractedDocument> {
    let ext = ext.to_ascii_lowercase();
    let size = std::fs::metadata(path)?.len();
    let parsed = if size > MAX_INPUT_BYTES {
        Err(LegacyDocError::TooLarge(size))
    } else {
        let bytes = std::fs::read(path)?;
        match sniff(&bytes) {
            LegacySignature::Other => Err(LegacyDocError::NotLegacy {
                kind: "other".into(),
                message: "no Word, Word for DOS or WordPerfect signature".into(),
            }),
            _ => extract_bytes(bytes, true),
        }
    };
    let error = match parsed {
        Ok(text) if !text.text.trim().is_empty() || !anydoc_fallback_allowed(&ext, mode) => {
            if !text.limitations.is_empty() {
                eprintln!("[legacy-doc] {}: read with limitations {:?}", path.display(), text.limitations);
            }
            return Ok(document(text, &ext));
        }
        Ok(_) => LegacyDocError::Invalid("no text".into()),
        Err(error) => error,
    };
    if matches!(error, LegacyDocError::Encrypted(_)) || !anydoc_fallback_allowed(&ext, mode) {
        return Err(anyhow::Error::new(error).context(format!("could not read {}", path.display())));
    }
    eprintln!("[legacy-doc] {}: {error}; trying anydoc", path.display());
    anydoc_conv::extract(path, &ext)
        .map_err(|fallback| fallback.context(format!("legacy document parser: {error}")))
}

#[cfg(feature = "legacy-doc-js")]
mod engine {
    //! Worker threads, each owning one QuickJS runtime with the bundle loaded.
    use super::*;
    use rquickjs::{context::EvalOptions, Context, Ctx, Function, Runtime, TypedArray, Value};
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::sync::{Arc, Mutex, OnceLock};
    use std::time::Instant;

    /// Native stack of a worker; the engine's own limit stays well below.
    const THREAD_STACK_BYTES: usize = 32 * 1024 * 1024;
    const JS_STACK_BYTES: usize = 16 * 1024 * 1024;
    /// Workers started on first use; each holds one compiled bundle.
    const MAX_WORKERS: usize = 4;

    struct Job {
        bytes: Vec<u8>,
        include_hidden_text: bool,
        reply: Sender<Result<LegacyDocText, LegacyDocError>>,
    }

    fn queue() -> &'static Mutex<Sender<Job>> {
        static QUEUE: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
        QUEUE.get_or_init(|| {
            let (sender, receiver) = channel::<Job>();
            let receiver = Arc::new(Mutex::new(receiver));
            let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).clamp(1, MAX_WORKERS);
            for index in 0..workers {
                let receiver = Arc::clone(&receiver);
                let spawned = std::thread::Builder::new()
                    .name(format!("legacy-doc-js-{index}"))
                    .stack_size(THREAD_STACK_BYTES)
                    .spawn(move || worker(receiver));
                if let Err(error) = spawned {
                    eprintln!("[legacy-doc] could not start worker {index}: {error}");
                }
            }
            Mutex::new(sender)
        })
    }

    pub(super) fn run(bytes: Vec<u8>, include_hidden_text: bool) -> Result<LegacyDocText, LegacyDocError> {
        let (reply, result) = channel();
        let job = Job { bytes, include_hidden_text, reply };
        queue()
            .lock()
            .map_err(|_| LegacyDocError::Engine("worker queue poisoned".into()))?
            .send(job)
            .map_err(|_| LegacyDocError::Engine("no worker is running".into()))?;
        result.recv().map_err(|_| LegacyDocError::Engine("worker stopped".into()))?
    }

    fn worker(receiver: Arc<Mutex<Receiver<Job>>>) {
        let mut engine: Option<Engine> = None;
        loop {
            let job = match receiver.lock() {
                Ok(guard) => match guard.recv() {
                    Ok(job) => job,
                    Err(_) => return,
                },
                Err(_) => return,
            };
            let ready = match engine.take() {
                Some(existing) => Ok(existing),
                None => Engine::new(),
            };
            let result = ready.and_then(|ready| {
                let result = ready.extract(job.bytes, job.include_hidden_text);
                engine = Some(ready);
                result
            });
            // A runtime interrupted or out of memory mid-call may hold
            // half-built state; start the next file from a clean one.
            if matches!(result, Err(LegacyDocError::Timeout | LegacyDocError::Internal(_) | LegacyDocError::Engine(_))) {
                engine = None;
            }
            let _ = job.reply.send(result);
        }
    }

    pub(super) struct Engine {
        // Field order: the context must be dropped before its runtime.
        context: Context,
        runtime: Runtime,
        deadline: Arc<Mutex<Option<Instant>>>,
    }

    impl Engine {
        pub(super) fn new() -> Result<Self, LegacyDocError> {
            let engine_error = |e: rquickjs::Error| LegacyDocError::Engine(e.to_string());
            let runtime = Runtime::new().map_err(engine_error)?;
            runtime.set_memory_limit(MEMORY_LIMIT_BYTES);
            runtime.set_max_stack_size(JS_STACK_BYTES);
            let deadline = Arc::new(Mutex::new(None::<Instant>));
            let watched = Arc::clone(&deadline);
            runtime.set_interrupt_handler(Some(Box::new(move || {
                watched.lock().ok().and_then(|d| *d).is_some_and(|d| Instant::now() >= d)
            })));
            let context = Context::full(&runtime).map_err(engine_error)?;
            let engine = Self { context, runtime, deadline };
            engine.with_deadline(Duration::from_secs(120), |ctx| {
                // Classic, sloppy-mode scripts, as dart2js output expects.
                for source in [PRELUDE_JS, BUNDLE_JS] {
                    let mut options = EvalOptions::default();
                    options.strict = false;
                    options.global = true;
                    ctx.eval_with_options::<(), _>(source.to_vec(), options)?;
                }
                let version: i32 = ctx.globals().get("legacyDocParserApiVersion")?;
                Ok(version)
            })
            .and_then(|version| match version {
                1 => Ok(()),
                other => Err(LegacyDocError::Engine(format!("bundle API version {other}, expected 1"))),
            })?;
            Ok(engine)
        }

        fn with_deadline<T>(
            &self,
            budget: Duration,
            body: impl for<'js> FnOnce(&Ctx<'js>) -> rquickjs::Result<T>,
        ) -> Result<T, LegacyDocError> {
            let started = Instant::now();
            if let Ok(mut deadline) = self.deadline.lock() {
                *deadline = Some(started + budget);
            }
            let result = self.context.with(|ctx| {
                body(&ctx).map_err(|error| match error {
                    rquickjs::Error::Exception => {
                        let thrown: Value = ctx.catch();
                        let text = thrown
                            .as_exception()
                            .and_then(|e| e.message())
                            .or_else(|| thrown.as_string().and_then(|s| s.to_string().ok()))
                            .unwrap_or_else(|| "JavaScript exception".into());
                        if text.contains("interrupted") && started.elapsed() >= budget {
                            LegacyDocError::Timeout
                        } else {
                            LegacyDocError::Internal(text)
                        }
                    }
                    rquickjs::Error::Allocation => LegacyDocError::Internal("out of memory".into()),
                    other => LegacyDocError::Internal(other.to_string()),
                })
            });
            if let Ok(mut deadline) = self.deadline.lock() {
                *deadline = None;
            }
            self.runtime.run_gc();
            result
        }

        pub(super) fn extract(&self, bytes: Vec<u8>, include_hidden_text: bool) -> Result<LegacyDocText, LegacyDocError> {
            let options = if include_hidden_text { "{\"includeHiddenText\":true}" } else { "{\"includeHiddenText\":false}" };
            let json = self.with_deadline(TIMEOUT, |ctx| {
                let function: Function = ctx.globals().get("legacyDocExtractText")?;
                let input = TypedArray::<u8>::new(ctx.clone(), bytes)?;
                function.call::<_, String>((input, options))
            })?;
            parse_result(&json)
        }

        #[cfg(test)]
        pub(super) fn limit_memory(&self, bytes: usize) {
            self.runtime.set_memory_limit(bytes);
        }

        /// Runs arbitrary script under the extraction limits (tests only).
        #[cfg(test)]
        pub(super) fn eval_limited(&self, source: &str, budget: Duration) -> Result<(), LegacyDocError> {
            let source = source.to_string();
            self.with_deadline(budget, move |ctx| ctx.eval::<(), _>(source))
        }
    }
}

#[cfg(not(feature = "legacy-doc-js"))]
mod engine {
    use super::*;

    pub(super) fn run(_bytes: Vec<u8>, _include_hidden_text: bool) -> Result<LegacyDocText, LegacyDocError> {
        Err(LegacyDocError::Engine("this build lacks the `legacy-doc-js` feature".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn lock() -> serde_json::Value {
        serde_json::from_str(include_str!("../../resources/legacy-doc-parser/lock.json")).unwrap()
    }

    #[test]
    fn vendored_files_match_the_lock() {
        let lock = lock();
        let files = lock["files"].as_object().expect("lock.json lists files");
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/legacy-doc-parser");
        for (name, entry) in files {
            let bytes = std::fs::read(dir.join(name)).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(hex::encode(Sha256::digest(&bytes)), entry["sha256"].as_str().unwrap(), "{name}");
            assert_eq!(bytes.len() as u64, entry["bytes"].as_u64().unwrap(), "{name}");
        }
        // The embedded copies are the locked ones.
        assert_eq!(hex::encode(Sha256::digest(BUNDLE_JS)), files["legacy-doc-parser.js"]["sha256"].as_str().unwrap());
        assert_eq!(hex::encode(Sha256::digest(PRELUDE_JS)), files["legacy-doc-parser.prelude.js"]["sha256"].as_str().unwrap());
        for required in ["LICENSE", "THIRD_PARTY_NOTICES.txt"] {
            assert!(files.contains_key(required), "{required} must ship with the bundle");
        }
        assert!(lock["release_url"].as_str().unwrap().starts_with("https://github.com/CrispStrobe/legacy-doc-parser/releases/tag/js-v"));
    }

    #[test]
    fn signatures_route_misnamed_files() {
        assert_eq!(sniff(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1, 0]), LegacySignature::Compound);
        assert_eq!(sniff(b"\xFFWPC\x10\0\0\0"), LegacySignature::WordPerfect);
        assert_eq!(sniff(&[0x31, 0xBE, 0, 0, 0]), LegacySignature::EarlyWord);
        assert_eq!(sniff(&[0xDB, 0xA5, 0x2D, 0x00]), LegacySignature::EarlyWord);
        assert_eq!(sniff(b"{\\rtf1 x}"), LegacySignature::Other);
        assert_eq!(sniff(b""), LegacySignature::Other);
    }

    #[test]
    fn result_json_maps_to_typed_errors() {
        let ok = parse_result(r#"{"ok":true,"kind":"wordPerfect","source":"wordPerfect","text":"A","warnings":[],"limitations":["unmappedCharacters"]}"#).unwrap();
        assert_eq!((ok.text.as_str(), ok.kind.as_str()), ("A", "wordPerfect"));
        assert_eq!(ok.limitations, vec!["unmappedCharacters"]);
        assert!(matches!(parse_result(r#"{"ok":false,"error":{"type":"encrypted","message":"m"}}"#), Err(LegacyDocError::Encrypted(_))));
        assert!(matches!(parse_result(r#"{"ok":false,"error":{"type":"unsupported","message":"m","kind":"wordForDos"}}"#), Err(LegacyDocError::Unsupported(_))));
        assert_eq!(
            parse_result(r#"{"ok":false,"error":{"type":"notLegacyWord","message":"m","kind":"rtf"}}"#),
            Err(LegacyDocError::NotLegacy { kind: "rtf".into(), message: "m".into() })
        );
        assert!(matches!(parse_result("not json"), Err(LegacyDocError::Internal(_))));
    }

    #[test]
    fn extensions_follow_the_feature() {
        for ext in ["doc", "DOT", "wpd", "wp", "wp5", "wri"] {
            assert_eq!(handles_ext(ext), is_available(), "{ext}");
        }
        assert!(!handles_ext("docx"));
    }

    /// Synthetic documents, built byte by byte the way the parser's own test
    /// generators build them (never taken from real files).
    pub(super) mod fixtures {
        fn u16le(value: u16) -> [u8; 2] { value.to_le_bytes() }
        fn u32le(value: u32) -> [u8; 4] { value.to_le_bytes() }

        /// Word for Windows 2.x: FIB header, text, then formatting pages.
        pub fn word2(text: &[u8], flags: u16) -> Vec<u8> {
            let mut header = vec![0u8; 0x180];
            header[0..2].copy_from_slice(&u16le(0xA5DB));
            header[2..4].copy_from_slice(&u16le(0x2D));
            header[10..12].copy_from_slice(&u16le(flags));
            header[0x18..0x1C].copy_from_slice(&u32le(0x180));
            header[0x1C..0x20].copy_from_slice(&u32le(0x180 + text.len() as u32));
            header[0x34..0x38].copy_from_slice(&u32le(text.len() as u32));
            [header, text.to_vec(), vec![7u8; 128]].concat()
        }

        /// Word for DOS (`0xBE31`) or Windows Write (`0xBE32`).
        pub fn dos(text: &[u8], ident: u16) -> Vec<u8> {
            let mut header = vec![0u8; 128];
            header[0..2].copy_from_slice(&u16le(ident));
            header[4..6].copy_from_slice(&u16le(0xAB00));
            header[0x0E..0x12].copy_from_slice(&u32le(128 + text.len() as u32));
            let padding = (128 - text.len() % 128) % 128;
            [header, text.to_vec(), vec![0u8; padding], vec![0x55u8; 128]].concat()
        }

        /// WordPerfect 5.x prefix (document area at 32) and document bytes.
        pub fn wordperfect(document: &[u8], key: u16) -> Vec<u8> {
            let mut prefix = vec![0xFF, 0x57, 0x50, 0x43];
            prefix.extend_from_slice(&u32le(32));
            prefix.extend_from_slice(&[1, 0x0A, 0, 1]);
            prefix.extend_from_slice(&u16le(key));
            prefix.extend_from_slice(&[0, 0]);
            prefix.extend_from_slice(&[0u8; 16]);
            [prefix, document.to_vec()].concat()
        }

        /// WordPerfect extended character (set, character).
        pub fn wp_char(set: u8, character: u8) -> [u8; 4] { [0xC0, character, set, 0xC0] }
    }

    #[cfg(feature = "legacy-doc-js")]
    mod engine_tests {
        use super::fixtures::*;
        use super::*;
        use std::time::Instant;

        #[test]
        fn reads_early_word_write_and_wordperfect() {
            let word2 = extract_bytes(word2(b"Gr\xfc\xdfe \x93Text\x94\r\nZweite Zeile\r\n", 0), true).unwrap();
            assert_eq!((word2.kind.as_str(), word2.source.as_str()), ("wordForDos", "earlyWord"));
            assert_eq!(word2.text, "Grüße “Text”\nZweite Zeile");

            let word_dos = extract_bytes(dos(&[b'G', b'r', 0x81, 0xE1, b'e', 13, 10, 0x8E, b'p'], 0xBE31), true).unwrap();
            assert_eq!(word_dos.text, "Grüße\nÄp");

            let write = extract_bytes(dos(b"Windows Write\r\nText", 0xBE32), true).unwrap();
            assert_eq!(write.text, "Windows Write\nText");

            let mut document = b"Gr".to_vec();
            document.extend_from_slice(&wp_char(1, 71));
            document.extend_from_slice(b"n WordPerfect\x0AZweite Zeile\x0A");
            let wp = extract_bytes(wordperfect(&document, 0), true).unwrap();
            assert_eq!(wp.kind, "wordPerfect");
            assert_eq!(wp.text, "Grün WordPerfect\nZweite Zeile");
        }

        #[test]
        fn typed_errors_for_encrypted_unsupported_and_foreign_input() {
            assert!(matches!(extract_bytes(word2(b"x\r\n", 0x100), true), Err(LegacyDocError::Encrypted(_))));
            assert!(matches!(extract_bytes(wordperfect(b"A", 0x1234), true), Err(LegacyDocError::Encrypted(_))));
            assert!(matches!(extract_bytes(word2(b"x\r\n", 4), true), Err(LegacyDocError::Unsupported(_))));
            assert!(matches!(
                extract_bytes(b"{\\rtf1 Hello}".to_vec(), true),
                Err(LegacyDocError::NotLegacy { ref kind, .. }) if kind == "rtf"
            ));
            assert!(matches!(extract_bytes(vec![0u8; 0], true), Err(LegacyDocError::NotLegacy { .. })));
            // An OLE signature with nothing behind it is refused, not guessed.
            let mut truncated = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
            truncated.extend_from_slice(&[0u8; 504]);
            assert!(extract_bytes(truncated, true).is_err());
        }

        #[test]
        fn misnamed_wordperfect_doc_is_read_by_signature() {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("actually-wordperfect.doc");
            std::fs::write(&path, wordperfect(b"Hallo Welt\x0A", 0)).unwrap();
            let document = extract(&path, "doc", AnydocMode::Never).unwrap();
            assert_eq!(document.full_text, "Hallo Welt");
            assert_eq!(document.ext, "doc");
            // Encrypted input is reported, never handed to a fallback.
            let locked = dir.path().join("locked.doc");
            std::fs::write(&locked, word2(b"x\r\n", 0x100)).unwrap();
            let error = extract(&locked, "doc", AnydocMode::Auto).unwrap_err();
            assert!(error.chain().any(|cause| cause.downcast_ref::<LegacyDocError>().is_some_and(|e| matches!(e, LegacyDocError::Encrypted(_)))), "{error:#}");
        }

        #[test]
        fn registry_routes_wordperfect_and_write_here() {
            assert!(crate::extractors::supported("wpd") && crate::extractors::office_native_ext("WRI"));
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("brief.wpd");
            std::fs::write(&path, wordperfect(b"Sehr geehrte Damen und Herren\x0A", 0)).unwrap();
            let document = crate::extractors::extract_text_from_path(&path).unwrap();
            assert_eq!(document.full_text, "Sehr geehrte Damen und Herren");
            assert_eq!(document.ext, "wpd");
        }

        #[test]
        fn input_cap_and_deadline_are_enforced() {
            assert!(matches!(
                extract_bytes(vec![0u8; MAX_INPUT_BYTES as usize + 1], true),
                Err(LegacyDocError::TooLarge(_))
            ));
            let engine = engine::Engine::new().unwrap();
            let started = Instant::now();
            assert_eq!(engine.eval_limited("for(;;){}", Duration::from_millis(200)), Err(LegacyDocError::Timeout));
            assert!(started.elapsed() < Duration::from_secs(5));
            // Memory exhaustion is an error, not an abort.
            engine.limit_memory(64 * 1024 * 1024);
            assert!(engine.eval_limited("let a=[]; for(;;) a.push(new Array(1e6).fill(1));", Duration::from_secs(60)).is_err());
        }

        #[test]
        fn concurrent_calls_share_the_worker_pool() {
            let handles: Vec<_> = (0..8)
                .map(|i| std::thread::spawn(move || extract_bytes(dos(format!("Datei {i}").as_bytes(), 0xBE32), true)))
                .collect();
            for (i, handle) in handles.into_iter().enumerate() {
                assert_eq!(handle.join().unwrap().unwrap().text, format!("Datei {i}"));
            }
        }

        /// Per-file latency after warm-up (run with `--nocapture`).
        #[test]
        fn latency_report() {
            let started = Instant::now();
            let engine = engine::Engine::new().unwrap();
            let load = started.elapsed();
            let input = word2(&b"Lorem ipsum dolor sit amet.\r\n".repeat(2000), 0);
            let started = Instant::now();
            for _ in 0..20 {
                engine.extract(input.clone(), true).unwrap();
            }
            eprintln!("[legacy-doc] bundle load {load:?}; 58 KB Word 2 file {:?} per call", started.elapsed() / 20);
        }
    }
}
