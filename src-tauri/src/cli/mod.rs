//! CrispSorter CLI mode (PLAN P8.2).
//!
//! Single-binary, mode-detected on launch — `main.rs` peeks at
//! `argv[1]` and, if it matches a known subcommand, routes through
//! [`run`] instead of bootstrapping the Tauri GUI. Otherwise the
//! GUI launches as today.
//!
//! The CLI exposes the same backend commands the Tauri frontend
//! invokes — anything that can run without the live Tauri runtime
//! (most of the catalog module + the OCR / extractor dispatchers).
//! Indexed-data subcommands (`index search`, `index ingest`, the
//! `batch` family) need an initialised SearchEngine + IngestPipeline;
//! they're stubbed for now and land in a follow-up that wires the
//! same lazy-init the GUI does at startup.
//!
//! ## Output format
//!
//! Defaults to JSON Lines so `crispsorter catalog browse foo.caf | jq`
//! works without flags. `--text` switches to a human-readable column
//! view. Errors go to stderr with exit code 1.
//!
//! ## Subcommand surface (first cut)
//!
//! ```text
//! crispsorter version              — print version JSON
//! crispsorter doctor               — environment check (tesseract, ocrs models, …)
//! crispsorter catalog scan <DIR>   — walk a folder, write a .caf
//!     [--out PATH]
//!     [--hash md5|sha1|sha256]
//! crispsorter catalog info <CAF>   — header-only metadata
//! crispsorter catalog browse <CAF> — list entries
//!     [--filter SUBSTR] [--limit N]
//! crispsorter catalog find-dupes <SRC> <DST>...
//!     [--strategy name-and-size|hash:md5|hash:sha1|hash:sha256]
//!     [--out json|text]
//! ```

mod smb_options;

use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod ocr_options;
mod ocr_batch_worker;
mod ocr_worker_protocol;
mod ocr_paddle_process;
mod pdf_options;

/// Subcommand names our CLI knows about. main.rs uses this for the
/// argv sniff so we can fall through to the GUI for anything
/// unrecognised (including no args at all, the typical GUI launch).
///
/// **A verb missing from this list does not error — it launches the GUI**,
/// which looks like the binary ignoring the command line. `docx`, `zone`
/// and `search` were all unreachable this way, each having shipped with a
/// working implementation and a `--help` that renders correctly.
/// `cli_mode_detection_tests` derives the real set from the clap tree and
/// fails on any name that is in one and not the other, so the list cannot
/// drift again.
/// Note the trailing flags: clap answers `--help` and `--version` itself and
/// exits, so they never reach a subcommand and the sniff below has to
/// recognise them on their own. `--version` / `-V` were missing here while
/// `--help` / `-h` were present, so `crispsorter --version` opened the GUI —
/// the same failure as the missing verbs, just via a flag instead of a verb.
/// `clap_self_handled_flags_are_detected_as_cli_mode` now derives that set
/// from the clap tree so it cannot drift again.
pub const SUBCOMMANDS: &[&str] = &[
    "version", "doctor", "catalog", "index", "batch", "chat", "images",
    "sync", "ocr", "ocr-batch-worker", "kie", "table", "math-ocr", "zone", "pdf", "docx", "convert",
    "search", "watch", "drives", "secrets", "intended-purpose", "models", "runtime", "manpage", "completion", "help", "--help", "-h",
    "--version", "-V",
];

#[derive(Parser, Debug)]
#[command(
    name = "crispsorter",
    about = "CrispSorter — desktop document organiser + search (CLI mode)",
    version
)]
struct Cli {
    /// Output format. JSON is the default for scripting; `text` switches
    /// to a human-readable view. Field renamed to `format` (was `out`)
    /// because clap's downcast machinery hits the global flag's *field
    /// name* when resolving subcommand args, and the original `out`
    /// collided with `catalog scan --out PATH`.
    #[arg(long = "format", short = 'f', value_enum, default_value_t = OutFormat::Json, global = true)]
    format: OutFormat,
    /// Diagnostic verbosity; structured results always remain on stdout.
    #[arg(long, global = true, default_value = "info", value_parser = ["silent", "error", "info", "debug"])]
    log_verbosity: String,
    /// Accept the licenses of non-commercial (CC-BY-NC) and use-restricted
    /// (Gemma) models for downloads/use this run. Required to fetch e.g.
    /// jina-v3 / jina-v5 / jina-reranker-v2 / embeddinggemma.
    #[arg(long = "accept-license", global = true, default_value_t = false)]
    accept_license: bool,
    /// Download OCR models a command needs without asking (for scripts).
    /// Without it, a terminal asks [y/N] and a non-terminal run fails,
    /// listing the missing models.
    #[arg(long = "yes", visible_alias = "download-models", short = 'y', global = true, default_value_t = false)]
    yes: bool,
    /// Never download models; fail when a needed model is not installed.
    #[arg(long, global = true, default_value_t = false)]
    offline: bool,
    /// Acknowledge what this software is intended for, and the uses it is not
    /// intended for, so that output-producing commands run. One-time: the
    /// acknowledgement is recorded in the data dir with the statement version
    /// and a timestamp. `CRISPSORTER_ACCEPT_INTENDED_PURPOSE=1` does the same
    /// without writing a record, for ephemeral/CI runs. See docs/ai-act.md.
    #[arg(long = "accept-intended-purpose", global = true, default_value_t = false)]
    accept_intended_purpose: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum RuntimeCmd {
    /// Devices this process registered, the chosen device and the CUDA pack state.
    Status {
        /// Also query device memory (creates a CUDA context).
        #[arg(long)]
        memory: bool,
    },
    /// Download, verify (SHA-256 against the pinned lock) and install a pack.
    Install {
        #[arg(value_parser = ["cuda"])]
        pack: String,
        /// Install from a local archive instead of downloading (still verified).
        #[arg(long)]
        from: Option<PathBuf>,
    },
    /// Remove an installed pack (takes effect at the next start if it is loaded).
    Remove {
        #[arg(value_parser = ["cuda"])]
        pack: String,
    },
    /// Re-hash every installed file against the install manifest.
    Verify {
        #[arg(value_parser = ["cuda"])]
        pack: String,
    },
    /// Device preference: auto (CUDA > discrete Vulkan > CPU), cuda, vulkan or cpu.
    Prefer {
        #[arg(value_parser = ["auto", "cuda", "vulkan", "cpu"])]
        device: String,
    },
}

#[derive(Subcommand, Debug)]
enum ModelsCmd {
    /// Download (with progress on stderr) every model an OCR engine needs.
    Pull {
        /// OCR engine, e.g. tesseract, dbnet_trocr, qwen2vl.
        #[arg(value_parser = clap::builder::PossibleValuesParser::new(
            crate::extractors::ocr_policy::EMBEDDED_ENGINES.iter().copied()
                .chain(crate::extractors::ocr_policy::LEGACY_ENGINES.iter().copied())))]
        engine: String,
        /// Document language (selects e.g. the Tesseract language model).
        #[arg(long)]
        language: Option<String>,
        /// Also install specialist models: kie, math, layout, documents.
        #[arg(long = "with", value_parser = ["kie", "math", "layout", "documents"])]
        extras: Vec<String>,
    },
    /// Show the models an OCR engine needs and whether they are installed.
    Plan {
        #[arg(value_parser = clap::builder::PossibleValuesParser::new(
            crate::extractors::ocr_policy::EMBEDDED_ENGINES.iter().copied()
                .chain(crate::extractors::ocr_policy::LEGACY_ENGINES.iter().copied())))]
        engine: String,
        #[arg(long)]
        language: Option<String>,
        #[arg(long = "with", value_parser = ["kie", "math", "layout", "documents"])]
        extras: Vec<String>,
    },
}

#[derive(clap::ValueEnum, Clone, Debug, Copy, PartialEq, Eq)]
enum OutFormat {
    Json,
    Text,
}

/// Per-subcommand format selector for `chat transcribe`.  Independent
/// from the global `-f json|text` because subtitle formats only make
/// sense for transcribe; cluttering the global enum (96 match arms
/// across the CLI surface) with `Srt`/`Vtt` variants would force
/// fallback arms in unrelated commands.
///
/// `None` (default at the arg level) means "fall back to the global
/// -f mapping": `OutFormat::Json` → `Json`, `OutFormat::Text` → `Txt`.
/// SRT/VTT require this flag explicitly.
#[derive(clap::ValueEnum, Clone, Debug, Copy, PartialEq, Eq)]
enum TranscriptFormat {
    /// Plain text — joined segments without timestamps.  Equivalent
    /// to `-f text`.
    Txt,
    /// JSON envelope with the existing `-f json` shape plus a
    /// `segments` array (each segment carries `text` + `start` +
    /// `end` in seconds).
    Json,
    /// SubRip subtitle format (`HH:MM:SS,mmm --> HH:MM:SS,mmm`).
    /// One block per ASR segment, numbered from 1.
    Srt,
    /// WebVTT format (`HH:MM:SS.mmm --> HH:MM:SS.mmm` with a `WEBVTT`
    /// header).  Same one-block-per-segment shape as SRT.
    Vtt,
}

/// LID-driven routing policy choice for `chat transcribe --policy`.
/// Mirrors `crate::asr::lang::BackendFallback` variants minus the
/// runtime data (fallback / target are supplied via separate flags
/// so each variant stays a single clap word).
#[derive(clap::ValueEnum, Clone, Debug, Copy, PartialEq, Eq)]
enum LidPolicy {
    /// No LID, no routing — use `--backend` exactly as given.
    AsConfigured,
    /// Fail if `--backend` doesn't speak the detected language.
    Strict,
    /// Switch to `--fallback` when `--backend` doesn't speak the
    /// detected language; otherwise stay on `--backend`.
    Auto,
}

/// LID model method choice for `chat transcribe --lid-method`.
/// Whisper and Silero auto-resolve their model via the CrispASR registry when
/// `--lid-model` is not given. Ecapa and Firered also auto-resolve but require
/// Phase 6 session wiring (`Session::detect_language`) to actually run.
#[derive(clap::ValueEnum, Clone, Debug, Copy, PartialEq, Eq)]
enum LidMethodChoice {
    Whisper,
    Silero,
    Ecapa,
    Firered,
}

impl LidMethodChoice {
    fn into_lib(self) -> crate::asr::LidMethod {
        match self {
            LidMethodChoice::Whisper => crate::asr::LidMethod::Whisper,
            LidMethodChoice::Silero => crate::asr::LidMethod::Silero,
            LidMethodChoice::Ecapa => crate::asr::LidMethod::Ecapa,
            LidMethodChoice::Firered => crate::asr::LidMethod::Firered,
        }
    }
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Print version + build info.
    Version,
    /// Check the environment — model paths, optional system tools, etc.
    Doctor,
    /// GPU runtime: ggml devices, device preference and the optional CUDA pack.
    Runtime {
        #[command(subcommand)]
        cmd: RuntimeCmd,
    },
    /// Catalog (Cathy/Catfish .caf) operations.
    Catalog {
        #[command(subcommand)]
        cmd: CatalogCmd,
    },
    /// Search index operations (LanceDB + Tantivy).
    Index {
        /// Override the app data directory. Default: OS-standard location.
        #[arg(long, global = true)]
        data_dir: Option<PathBuf>,
        #[command(subcommand)]
        cmd: IndexCmd,
    },
    /// Ad-hoc OCR — run the configurable OCR pipeline on a single image or
    /// PDF and print the recognized text. Picks a primary engine + optional
    /// pre-processors (cleanup / NAFNet denoise / layout reading-order) +
    /// optional post-processor (punctuation/spacing/truecasing restore).
    /// Uses the shared OCR engine policy. Unavailable explicit engines fail
    /// with an actionable error instead of substituting another recognizer.
    Ocr {
        /// Image (png/jpg/tiff/…) or PDF to OCR.
        file: PathBuf,
        /// Complete OCR pipeline JSON snapshot; uses saved app settings when omitted.
        #[arg(long, value_name = "FILE")]
        ocr_config: Option<PathBuf>,
        /// Override the app profile containing saved OCR settings.
        #[arg(long)]
        data_dir: Option<PathBuf>,
        /// Primary OCR engine.
        #[arg(long, default_value = "auto", value_parser = clap::builder::PossibleValuesParser::new(
            std::iter::once("auto")
                .chain(crate::extractors::ocr_policy::EMBEDDED_ENGINES.iter().copied())
                .chain(crate::extractors::ocr_policy::LEGACY_ENGINES.iter().copied())))]
        engine: String,
        /// Document language/model hint; System Tesseract also accepts eng+deu.
        #[arg(long)]
        language: Option<String>,
        /// Use the isolated Qwen2 VL CPU worker with its bounded vision input.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        cpu_pixel_budget: bool,
        /// Enable source classification for a configured Automatic OCR chain.
        /// Fixed source pins are unsupported; use --ocr-config for stage routing.
        #[arg(long, default_value = "auto",
              value_parser = ["auto", "screenshot", "scanned_doc", "photo"])]
        source_type: String,
        /// Detection model, or the single model used by a vision recognizer.
        /// Accepts a registry name or compatible local model file.
        #[arg(long, visible_alias = "model")]
        det_model: Option<String>,
        /// Recognition model registry name (dbnet_trocr / surya / tesseract).
        /// Default per engine (`trocr-printed`, or `tesseract-eng` for tesseract).
        #[arg(long)]
        rec_model: Option<String>,
        /// Pre-processor: classical scan cleanup (deskew / crop / whiten).
        #[arg(long, default_value_t = cfg!(feature = "crispembed"), action = clap::ArgAction::Set)]
        cleanup: bool,
        /// Pre-processor: learned NAFNet denoise (downloads ~30 MB on first use).
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        denoise: bool,
        /// NAFNet model registry name (`None` → `nafnet-denoise`).
        #[arg(long)]
        nafnet_model: Option<String>,
        /// Pre-processor: layout-aware reading order (RT-DETRv2 regions →
        /// column-aware order → per-region OCR; formulas → math OCR).
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        layout: bool,
        /// Layout region source: `rtdetr` (RT-DETRv2 semantic, default) or `cc`
        /// (model-free connected-components text-line detector, zero-download).
        #[arg(long, default_value = "rtdetr", value_parser = ["rtdetr", "cc"])]
        layout_engine: String,
        /// Layout region confidence threshold (0–1).
        #[arg(long, default_value_t = 0.25)]
        layout_threshold: f32,
        /// Drop running headers/footers in the layout pass.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        drop_headers_footers: bool,
        /// Post-processor: punctuation/spacing/truecasing restore model
        /// (FireRedPunc / PCS / fullstop-punc). Empty = off.
        #[arg(long)]
        punct_model: Option<String>,
        /// Accept-gate: minimum recognized chars before chain escalation.
        #[arg(long, default_value_t = 8)]
        min_chars: i32,
        /// Accept-gate: minimum mean region confidence (0 = ignore).
        #[arg(long, default_value_t = 0.5)]
        min_confidence: f32,
        /// Output format. `text` (default) prints plain text. `hocr` / `alto` /
        /// `pdf` produce structured / searchable output via CrispEmbed's
        /// `ocr_render` (region boxes + invisible text layer). Named `--render`
        /// to avoid the global `-f/--format` (json/text) envelope flag.
        #[arg(long = "render", default_value = "text",
              value_parser = ["text", "hocr", "alto", "pdf"])]
        render: String,
        /// Opt into headless bounded raster prefetch for multi-page PDF/TIFF.
        /// Plain-text output only; the working set is current + next raster.
        #[arg(long)]
        stream_pages: bool,
        /// Resume a streamed text job in a private directory. Keeps page text
        /// locally. --out must be a new file outside the journal.
        #[arg(long, value_name = "DIR", requires = "stream_pages")]
        page_journal: Option<PathBuf>,
        /// Write the rendered output to this file instead of stdout. Required
        /// for `--render pdf` (binary). Defaults to a sensible extension.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
        /// Emit a PDF/A-2b archival PDF (XMP conformance metadata + sRGB
        /// OutputIntent). Only affects `--render pdf`; ignored otherwise.
        #[arg(long)]
        pdfa: bool,
        /// Stamp text to overlay on each page of the exported PDF. Only affects
        /// `--render pdf`; ignored otherwise. Example: `--stamp "CONFIDENTIAL"`.
        #[arg(long)]
        stamp: Option<String>,
        /// Pre-processor: super-resolve low-resolution pages (PAN 4×) before
        /// OCR — helps small scans / screenshots / faxes. Needs `crispembed`.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        sr: bool,
        /// Super-resolution model registry name (default `pan-x4`).
        #[arg(long)]
        sr_model: Option<String>,
        /// Only super-resolve pages whose short side is ≤ this many pixels.
        #[arg(long, default_value_t = 1200)]
        sr_max_px: i32,
        /// Super-resolution engine: `pan` (4×, default), `esrgan` (real-world
        /// blur/noise), `safmn` (lightweight).
        #[arg(long, default_value = "pan", value_parser = ["pan", "esrgan", "safmn", "hat", "tbsrn", "dat", "swinir"])]
        sr_engine: String,
        /// Pre-processor: restore (denoise + deblur) the page via Restormer
        /// before OCR — helps noisy / blurred scans. Needs `crispembed`.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        restore: bool,
        /// Restoration model registry name (default `restormer-denoise`).
        #[arg(long)]
        restore_model: Option<String>,
        /// Pre-processor: dewarp (straighten curved/warped text) the page
        /// before OCR — helps photos of pages / book spines.
        #[arg(long, num_args = 0..=1, require_equals = true, default_missing_value = "true", default_value_t = false, action = clap::ArgAction::Set)]
        dewarp: bool,
        /// Restoration engine: `restormer` (denoise+deblur, default), `scunet`
        /// (Swin-Conv-UNet denoise), or `instructir` (all-in-one, see
        /// --restore-task).
        #[arg(long, default_value = "restormer", value_parser = ["restormer", "scunet", "instructir"])]
        restore_engine: String,
        /// InstructIR task (only when --restore-engine instructir).
        #[arg(long, default_value = "denoise",
              value_parser = ["denoise", "deblur", "dehaze", "derain", "super_resolution", "low_light", "enhance"])]
        restore_task: String,
        /// Dewarp engine: `basic` (cubic-baseline, default) or `tps` (thin-plate
        /// spline spatial transformer).
        #[arg(long, default_value = "basic", value_parser = ["basic", "tps"])]
        dewarp_engine: String,
        /// VLM escalation model for simple mode (e.g. `german-ocr-3.1` for German
        /// invoices/forms/receipts). Falls back to this VLM when the accept-gate fails.
        #[arg(long)]
        vlm_ocr_model: Option<String>,
        /// VLM escalation engine for --vlm-ocr-model.
        #[arg(long, default_value = "qwen2vl", value_parser = ["qwen2vl", "glm", "got", "internvl2", "qwen3vl"])]
        vlm_ocr_engine: String,
        /// Post-OCR truecaser model (fixes ALL-CAPS / lowercased output).
        #[arg(long)]
        truecase_model: Option<String>,
        /// Text-LID model run on OCR output for language detection.
        #[arg(long)]
        lid_model: Option<String>,
        /// Directory of tesseract-{lang} GGUFs for LID-based model auto-select.
        #[arg(long)]
        tess_model_dir: Option<String>,
    },
    /// Persistent OCR worker (text by default): request/response NDJSON on stdin/stdout.
    /// Keep model contexts resident across pages. Use a controller for timeouts,
    /// durable result storage, resume, and multi-GPU scheduling.
    OcrBatchWorker {
        /// Opt into a trusted local PP-DocLayoutV4 + PaddleOCR-VL-1.8 profile.
        /// Needs the crispsorter-paddle-worker executable beside this CLI. Never use a profile from an untrusted source.
        #[arg(long)]
        paddle_profile: Option<PathBuf>,
    },
    /// Key-information extraction — pull structured fields from a document.
    /// OCRs the file, then runs zero-shot NER for the given field labels →
    /// `(label, value, score)`. GLiNER-backed (flat text); the same labels,
    /// configured under `Settings → NER`, also tag documents at ingest time so
    /// the fields become searchable. LiLT also uses page layout information.
    Kie {
        /// Image or PDF to extract fields from.
        file: PathBuf,
        /// Field labels to extract (comma-separated), e.g.
        /// `--labels "total,date,vendor,invoice number"`.
        #[arg(long, value_delimiter = ',', required = true)]
        labels: Vec<String>,
        /// NER confidence threshold (0–1).
        #[arg(long, default_value_t = 0.5)]
        threshold: f32,
        /// Use **layout-aware** LiLT extraction (OCR + LiLT token classification,
        /// better on dense forms) instead of flat-text GLiNER NER.
        #[arg(long)]
        lilt: bool,
        /// LiLT model registry name (default `lilt-funsd`). Implies --lilt.
        #[arg(long)]
        lilt_model: Option<String>,
        /// Override the app data directory (for the model cache + config).
        #[arg(long)]
        data_dir: Option<PathBuf>,
        /// Complete OCR pipeline JSON snapshot (same options as the app).
        #[arg(long, value_name = "FILE")]
        ocr_config: Option<PathBuf>,
    },
    /// OCR model management: show (`plan`) or install (`pull`) the models an
    /// engine needs. OCR commands never download during recognition: they
    /// print the missing models first, ask [y/N] on a terminal, and need
    /// `--yes` in scripts (`--offline` never downloads). Models are SHA-256
    /// verified, resumable, and shared with the app (CRISPEMBED_CACHE_DIR,
    /// default ~/.cache/crispembed).
    Models {
        #[command(subcommand)]
        cmd: ModelsCmd,
    },
    /// Recognize a mathematical formula in an image and output LaTeX.
    MathOcr {
        /// Image file containing a formula (PNG/JPG/…).
        file: PathBuf,
        /// Model registry name (default: ppformulanet-l).
        #[arg(long)]
        model: Option<String>,
    },
    /// Table structure recognition — parse a table image into HTML (rule-based
    /// line detection + per-cell OCR), or just report its grid dimensions.
    Table {
        /// Table image to parse (PNG/JPG/…).
        file: PathBuf,
        /// Recognition model for cell text (default: the pipeline recogniser).
        #[arg(long)]
        ocr_model: Option<String>,
        /// Only detect the grid (rows × cols) — no OCR.
        #[arg(long)]
        grid: bool,
        /// Write the HTML to this file instead of stdout.
        #[arg(long, value_name = "FILE")]
        out: Option<PathBuf>,
        /// Override the app data directory (for saved OCR settings).
        #[arg(long)]
        data_dir: Option<PathBuf>,
        /// Complete OCR pipeline JSON snapshot (same options as the app).
        #[arg(long, value_name = "FILE")]
        ocr_config: Option<PathBuf>,
    },
    /// Apply a zoned OCR template to an image — crop + OCR each named zone.
    Zone {
        /// Image file to process (PNG/JPG/TIFF/…).
        file: PathBuf,
        /// Template name (as created via the GUI or `template_create` command).
        #[arg(long)]
        template: String,
        /// App data directory (to locate templates.db).
        #[arg(long)]
        data_dir: Option<PathBuf>,
        /// Complete OCR pipeline JSON snapshot (same options as the app).
        #[arg(long, value_name = "FILE")]
        ocr_config: Option<PathBuf>,
    },
    /// Emit shell-completion scripts to stdout.
    Completion {
        /// Target shell.
        #[arg(value_enum)]
        shell: clap_complete::Shell,
    },
    /// Generate man page(s) and write them to a directory (or stdout).
    Manpage {
        /// Output directory. Defaults to the current directory.
        /// One `crispsorter.1` file is written per top-level command.
        #[arg(long, default_value = ".")]
        out: PathBuf,
    },
    /// Durable sort-job queue operations.
    Batch {
        /// Override the app data directory.
        #[arg(long, global = true)]
        data_dir: Option<PathBuf>,
        #[command(subcommand)]
        cmd: BatchCmd,
    },
    /// Query an LLM or transcribe audio / synthesise speech (headless).
    Chat {
        #[command(subcommand)]
        cmd: ChatCmd,
    },
    /// P13 images vertical — image-row views over the local index.
    /// Tier 1 (local-only) for slice A1; Tier 2 (CrispLens) lands in B1+.
    Images {
        /// Override the app data directory. Default: OS-standard location.
        #[arg(long, global = true)]
        data_dir: Option<PathBuf>,
        #[command(subcommand)]
        cmd: ImagesCmd,
    },
    /// P13.7 Step 5 — bidirectional sync against the cloud-backup
    /// HTTP API (`../../cloud-backup/api/app.py`).  Talks to the
    /// FastAPI module running on the VPS alongside vps_worker.py.
    Sync {
        /// Override the app data directory.
        #[arg(long, global = true)]
        data_dir: Option<PathBuf>,
        #[command(subcommand)]
        cmd: SyncCmd,
    },
    /// PDF page-level manipulation — merge, split, extract, remove,
    /// reorder, rotate, crop, add page numbers, watermark, metadata.
    Pdf {
        #[command(subcommand)]
        cmd: PdfCmd,
    },
    /// DOCX surgery — validate, analyze, headings, restyle, notes.
    Docx {
        #[command(subcommand)]
        cmd: DocxCmd,
    },
    /// Convert an office or e-book document to Markdown.
    ///
    /// Covers Word (.doc/.docx/.docm), PowerPoint (.ppt/.pptx/…), Excel
    /// (.xls/.xlsx/…), OpenDocument (.odt/.ods/.odp), .rtf, .epub, .csv and
    /// text-layer PDFs. Pure local conversion — no model, no network.
    ///
    /// Requires the `anydoc` feature; without it this command explains how to
    /// rebuild rather than failing silently. Scanned documents need OCR
    /// instead: use `crispsorter ocr`.
    Convert {
        /// Document to convert.
        file: PathBuf,
        /// Write to this file instead of stdout.
        #[arg(long, short)]
        out: Option<PathBuf>,
        /// What to emit. `md` is the converted Markdown; `text` strips the
        /// ATX heading markers; `headings` lists only the document outline;
        /// `docx` and `rtf` write Word / Rich Text (both require `--out`).
        ///
        /// Named `--emit`, not `--format`: `--format` is a *global* flag
        /// (json/text) and a subcommand field of the same name panics at
        /// runtime when clap resolves it. `ocr --render` dodges the same
        /// collision the same way.
        #[arg(long, default_value = "md",
              value_parser = ["md", "text", "headings", "docx", "rtf"])]
        emit: String,
        /// Wrap body paragraphs at this width. 0 (default) leaves them
        /// as authored.
        #[arg(long, default_value_t = 0, value_name = "WIDTH")]
        wrap_text: usize,
        /// PPTX only: leave slide comments out of the output.
        #[arg(long)]
        no_comments: bool,
        /// PPTX only: leave speaker notes out of the output.
        #[arg(long)]
        no_notes: bool,
        /// PPTX only: emit shapes in raw XML order instead of sorting them
        /// by position on the slide. Use when a deck's geometry is
        /// misleading and the authoring order was the intended one.
        #[arg(long)]
        xml_order: bool,
        /// Which converter to use. `auto` (default) picks the native reader
        /// for `.pptx` and anydoc for everything else. `anydoc` forces the
        /// generic converter — useful to compare the two, or when the
        /// native reader trips on an unusual deck. `native` forces the
        /// dedicated reader and fails if the format has none.
        ///
        /// The PPTX-only flags above (`--no-comments`, `--xml-order`, …)
        /// have no effect under `--engine anydoc`; it does not model any
        /// of them.
        #[arg(long, default_value = "auto", value_parser = ["auto", "native", "anydoc"])]
        engine: String,
    },
    /// Watch a folder for new files and print detected paths to stdout.
    /// Headless equivalent of the GUI folder-watcher. Runs until interrupted
    /// (Ctrl-C). Combine with `batch add` to auto-queue detected files.
    Watch {
        /// Directory to watch recursively.
        folder: PathBuf,
        /// Also include image/audio/video extensions (not just documents).
        #[arg(long)]
        all_exts: bool,
    },
    /// Unified search — one verb over the local index AND the configured
    /// cloud-backup (cb-api) corpus, RRF-merged and badged by source.
    ///
    /// By default the federated leg is ON whenever a cloud-backup URL is
    /// configured, pull is enabled, and a token is stored; otherwise it
    /// degrades to a local-only search.  `--local-only` / `--cloud-only`
    /// force one leg.  Filters that exist on both backends (`--ext`,
    /// `--lang`, `--folder-prefix`, `--year-min/max`, `--url-domain`,
    /// `--tag`) are applied to whichever legs run.
    Search {
        /// Query text.
        query: String,
        /// Override the app data directory.
        #[arg(long)]
        data_dir: Option<PathBuf>,
        /// Maximum hits to return (after RRF merge).
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Search only the local index (skip cb-api even if configured).
        #[arg(long, conflicts_with = "cloud_only")]
        local_only: bool,
        /// Search only the cb-api corpus (skip the local index).
        #[arg(long)]
        cloud_only: bool,
        /// Restrict to one or more file extensions (comma-separated).
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Source-language filter (ISO 639-1, e.g. `en` / `de`).
        #[arg(long)]
        lang: Option<String>,
        /// Folder-prefix match against `parent_dir`.
        #[arg(long, value_name = "PATH")]
        folder_prefix: Option<String>,
        /// Author substring match (cb-api leg only).
        #[arg(long)]
        author: Option<String>,
        /// Year range filters.
        #[arg(long)]
        year_min: Option<i32>,
        #[arg(long)]
        year_max: Option<i32>,
        /// v106 — substring match against the source `url` column.
        #[arg(long, value_name = "DOMAIN")]
        url_domain: Option<String>,
        /// v107 — element-of match on the `tags` list.
        #[arg(long, value_name = "TAG")]
        tag: Option<String>,
        /// Collection-id filter (cb-api leg only); repeatable / comma-list.
        #[arg(long, value_delimiter = ',')]
        collection_ids: Vec<String>,
        /// Run server-side embedding on the cb-api leg so the hybrid search
        /// adds a vector ranking signal alongside FTS.
        #[arg(long)]
        embed_text: bool,
    },
    /// Show or clear this install's intended-purpose acknowledgement.
    ///
    /// A legal notice you cannot inspect or withdraw is a poor notice. `show`
    /// reports the recorded statement version and when it was accepted; `reset`
    /// forgets it so the next output-producing command prompts again. Clearing
    /// it does not un-produce anything already produced.
    IntendedPurpose {
        #[command(subcommand)]
        cmd: IntendedPurposeCmd,
    },
    /// Inspect the registered cloud drives.
    ///
    /// The registry is created from the GUI (Index → drives), which owns the
    /// login flows; this is the read side, so a `--drive <id>` argument
    /// elsewhere can be resolved without guessing. Two error messages pointed
    /// at `crispsorter drives list` before it existed.
    Drives {
        /// Override the data directory holding `drives.json`. Same flag as
        /// `index` / `catalog`, so a non-default profile works here too.
        #[arg(long, global = true)]
        data_dir: Option<PathBuf>,
        #[command(subcommand)]
        cmd: DrivesCmd,
    },
    /// Choose where API keys, tokens and session cookies are stored.
    ///
    /// The default is the OS credential store, which on macOS means the
    /// login keychain — and that keychain asks for a password CrispSorter
    /// cannot supply, once per secret, whenever the app is rebuilt or
    /// re-signed. These commands move the secrets somewhere that does not.
    Secrets {
        /// Override the data directory holding the vault + its config.
        #[arg(long, global = true)]
        data_dir: Option<PathBuf>,
        #[command(subcommand)]
        cmd: SecretsCmd,
    },
}

/// Which store to keep secrets in.
#[derive(clap::ValueEnum, Clone, Debug, Copy, PartialEq, Eq)]
enum SecretStoreKind {
    /// The platform default: macOS login keychain, Windows Credential
    /// Manager, Linux Secret Service. What CrispSorter has always used.
    Os,
    /// A named macOS keychain — one CrispSorter creates, or one you
    /// already own and know the password of. macOS only.
    Keychain,
    /// An AES-256-GCM file under the data dir, unlocked by a key file.
    /// Never prompts.
    File,
    /// The same file, unlocked by a passphrase you type. Nothing on disk
    /// opens it.
    FilePassphrase,
    /// Memory only — secrets last as long as the process.
    Session,
}

#[derive(Subcommand, Debug)]
enum SecretsCmd {
    /// Show which store is in use, and whether it is usable.
    Status,
    /// List the macOS keychains this account has. Empty elsewhere.
    Keychains,
    /// Switch stores. Takes effect for every later run.
    Use {
        #[arg(value_enum)]
        store: SecretStoreKind,
        /// For `keychain`: which one. Defaults to CrispSorter's own.
        #[arg(long)]
        keychain: Option<PathBuf>,
        /// For `keychain`: let macOS ask for the password instead of
        /// CrispSorter holding it. Use this for a keychain of your own.
        #[arg(long, default_value_t = false)]
        prompt: bool,
    },
    /// Create a keychain for CrispSorter and print its password once.
    CreateKeychain {
        /// Where to put it. Defaults to
        /// `~/Library/Keychains/CrispSorter.keychain-db`.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Set the password yourself instead of having one generated.
        /// Read from `CRISPSORTER_NEW_KEYCHAIN_PASSWORD` if set, so it
        /// never lands in shell history.
        #[arg(long, default_value_t = false)]
        password_from_env: bool,
    },
    /// Copy secrets out of another store into the current one.
    Migrate {
        /// The store to copy *from*.
        #[arg(long, value_enum, default_value = "os")]
        from: SecretStoreKind,
        /// `service=account` pairs to copy. Repeatable. Without any, the
        /// known LLM provider accounts are tried.
        #[arg(long = "account")]
        accounts: Vec<String>,
    },
}

#[derive(Subcommand, Debug)]
enum IntendedPurposeCmd {
    /// Print the statement, and whether/when it was acknowledged.
    Show {
        #[arg(long)]
        json: bool,
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
    /// Forget the acknowledgement for this install.
    Reset {
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
enum DrivesCmd {
    /// Add or change SMB settings (same registry and secret store as the GUI).
    Smb(smb_options::SmbOptions),
    /// List registered drives: id, kind, label, and whether this build reaches
    /// the provider natively or through the Python CLI.
    List {
        /// Emit JSON instead of a table.
        #[arg(long)]
        json: bool,
    },
    /// List a directory on a drive, the way the GUI browser does.
    Ls {
        /// Drive id from `drives list`.
        #[arg(long = "drive")]
        drive_id: String,
        /// Path within the drive; defaults to the root.
        #[arg(default_value = "/")]
        path: String,
        /// Emit JSON instead of a table.
        #[arg(long)]
        json: bool,
    },
    /// Restore an item from a provider's recoverable trash.
    RestoreDeleted {
        /// Drive id from `drives list`.
        #[arg(long = "drive")]
        drive_id: String,
        /// Provider-relative trash item path or name.
        trash_path: String,
        /// Optional destination folder for providers that support choosing it.
        #[arg(long)]
        destination: Option<String>,
    },
    /// Recursively search provider-visible filenames (not remote file content).
    Search {
        /// Drive id from `drives list`.
        #[arg(long = "drive")]
        drive_id: String,
        /// Case-insensitive filename substring.
        query: String,
        /// Path within the drive; defaults to the root.
        #[arg(long, default_value = "/")]
        path: String,
        /// Maximum recursion depth from the search root.
        #[arg(long, default_value_t = 8)]
        max_depth: usize,
        /// Maximum number of results.
        #[arg(long, default_value_t = 100)]
        max_results: usize,
        /// Also inspect provider-readable files up to 256 KiB for text matches.
        #[arg(long)]
        content: bool,
        /// Emit JSON instead of a table.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Debug)]
enum SyncCmd {
    /// Manage persisted local-folder ↔ cloud-drive sync pairs.
    Pair {
        #[command(subcommand)]
        cmd: SyncPairCmd,
    },
    /// Cloud-backup HTTP target.
    CloudBackup {
        #[command(subcommand)]
        cmd: CloudBackupCmd,
    },
    /// Persist and inspect local/cloud backup-job definitions.
    BackupJob {
        #[command(subcommand)]
        cmd: BackupJobCmd,
    },
}

#[derive(Subcommand, Debug)]
enum BackupJobCmd {
    /// List configured jobs, including schedule and last-run status.
    List,
    /// Create or update a job. Schedule is manual, interval:<minutes>, or daily:HH:MM.
    Upsert {
        id: String,
        #[arg(long)]
        source_root: String,
        #[arg(long)]
        drive_id: String,
        #[arg(long)]
        remote_root: String,
        #[arg(long, default_value = "manual")]
        schedule: String,
        #[arg(long, default_value_t = 7)]
        retention_count: u32,
        #[arg(long)]
        no_verify: bool,
        #[arg(long)]
        disabled: bool,
    },
    /// Remove a job definition without deleting any backup data.
    Delete { id: String },
    /// Show recent durable execution history for a job.
    Runs {
        job_id: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Execute one job now; this is explicit and never scheduled implicitly.
    Run {
        job_id: String,
        #[arg(long)]
        dry_run: bool,
    },
    /// Preview or apply retention to date-named snapshot directories.
    Prune {
        job_id: String,
        #[arg(long)]
        apply: bool,
    },
    /// List files available in a dated backup snapshot.
    SnapshotList { job_id: String, snapshot: String },
    /// Restore one selected file from a dated snapshot.
    Restore {
        job_id: String,
        snapshot: String,
        remote_path: String,
        destination: PathBuf,
    },
    /// List enabled jobs whose interval/daily schedule is due now.
    Due,
    /// Execute all currently due jobs; suitable for an external scheduler.
    RunDue {
        #[arg(long)]
        dry_run: bool,
    },
    /// Opt-in scheduler loop; never starts unless explicitly invoked.
    Watch {
        #[arg(long)]
        once: bool,
        #[arg(long)]
        dry_run: bool,
        #[arg(long, default_value_t = 0)]
        max_cycles: u32,
    },
}

#[derive(Subcommand, Debug)]
enum SyncPairCmd {
    /// List configured sync pairs.
    List,
    /// Preview matching local files without contacting a provider.
    Plan { id: String },
    /// Inventory filtered remote files without downloading them.
    RemotePlan { id: String },
    /// Compare local and remote metadata under a conflict policy.
    Compare {
        id: String,
        #[arg(long, default_value = "newest-wins")]
        policy: String,
    },
    /// Show recent pair run audit records.
    Runs {
        id: String,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Upload newer matching local files through the shared transfer queue.
    Push {
        id: String,
        #[arg(long)]
        dry_run: bool,
        /// Conflict policy for this overwrite-capable push. Until remote
        /// metadata comparison lands, only local-wins is safe here.
        #[arg(long, default_value = "local-wins")]
        conflict_policy: String,
    },
    /// Download newer matching remote files through the shared transfer queue.
    Pull {
        id: String,
        #[arg(long)]
        dry_run: bool,
        /// Remote-wins is required because this writes local files.
        #[arg(long, default_value = "remote-wins")]
        conflict_policy: String,
    },
}

#[derive(Subcommand, Debug)]
enum CloudBackupCmd {
    /// Print the current cloud-backup sync status: URL, whether a
    /// token is stored in the OS keychain, the last push/pull
    /// watermarks, and (if the server is reachable) its health
    /// payload.  Read-only; doesn't touch state.
    Status,
    /// Walk the local index for rows newer than the
    /// `cb_last_manifest_push_ts` watermark and push them to
    /// `/api/manifest/push`.  Advances the watermark on success.
    PushManifest {
        /// Cap rows-per-invocation.  Callers can re-run until the
        /// printed `more_available` flag flips to false.
        #[arg(long, default_value_t = 200)]
        limit: usize,
        /// Also stage changed file blocks through the cloud-backup delta API.
        /// The manifest remains authoritative; this flag adds content transfer.
        #[arg(long)]
        delta: bool,
    },
    /// Push embeddings for chunks already in the local index whose
    /// embedding vector + sparse json are populated.  Bandwidth-
    /// heavy; off by default in `IndexConfig`.
    PushEmbeddings {
        #[arg(long, default_value_t = 200)]
        limit: usize,
    },
    /// `GET /api/manifest/pull?since=last_pull_ts&limit=N`, apply
    /// returned rows as L1 metadata in the local LanceDB,
    /// advance the watermark.
    Pull {
        #[arg(long, default_value_t = 200)]
        limit: usize,
        /// Pull body text alongside metadata.  Overrides the Settings
        /// checkbox for this one invocation.  Default: follow the
        /// `cloud_backup_pull_full_text_enabled` IndexConfig flag.
        #[arg(long)]
        include_full_text: bool,
        /// One-shot conflict policy override.  Does not rewrite Settings.
        #[arg(long, value_name = "POLICY")]
        conflict_policy: Option<String>,
    },
    /// Store an API key in the OS keychain for the configured URL.
    /// Reads the raw key from `--token` or, if absent, from the
    /// `CB_SYNC_API_KEY` env var.  Never from positional args
    /// (would leak in shell history).
    Login {
        #[arg(long)]
        token: Option<String>,
    },
    /// Wipe the stored token without touching the URL.  Idempotent.
    Logout,
    /// `GET /api/search?q=…` — full-text search over the cloud-
    /// backup VPS's index of pushed `full_text` bodies.  FTS5
    /// grammar: `-` is NOT; quote tokens with hyphens as `"foo-bar"`.
    /// Returns rows in the same payload shape as Pull.
    Search {
        /// Query string (FTS5 grammar).
        query: String,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// `POST /api/files/by-hash/<sha>` — upload bytes for a previously-
    /// pushed manifest row.  Server verifies the hash; idempotent on
    /// re-upload.  Owner-scope: requires a manifest reference to the
    /// hash to already exist (push-manifest first).
    UploadFile {
        /// Local file to upload.
        path: PathBuf,
        /// SHA-256 to upload under.  When omitted, computed from
        /// `path` (so the typical case is `crispsorter sync
        /// cloud-backup upload-file /path/to/file`).
        #[arg(long)]
        sha256: Option<String>,
    },
    /// `GET /api/files/by-hash/<sha>` — stream bytes from the VPS
    /// to `--out`.  Verifies the sha as bytes arrive; if integrity
    /// fails, the dest file is removed.
    DownloadFile {
        /// 64-char lowercase hex SHA-256.
        sha256: String,
        /// Output path on the local filesystem.
        #[arg(long, short = 'o')]
        out: PathBuf,
    },
    /// Stage F — drain the durable-retry outbox.  POSTs queued
    /// `cb_manifest_push` entries to /api/manifest/push.  bg_ingest
    /// enqueues automatically when `cloud_backup_push_manifests_enabled`
    /// is true; this subcommand lets headless / CI flows trigger
    /// the drain on demand.
    Drain {
        #[arg(long, default_value_t = 64)]
        batch_size: usize,
    },
    /// Stage H — compute the embedding vector for `text` on the
    /// cloud-backup VPS (CPU-only, fastembed-backed).  Useful for
    /// headless / phone clients that don't have the embedder
    /// model loaded locally.  The first call to a never-used
    /// model triggers a ~500MB ONNX weight download (up to 60s).
    EmbedQuery {
        /// Text to embed.
        text: String,
        /// Model name (run `embed-models` for the catalog).
        /// Default: bge-m3 (1024-d multilingual).
        #[arg(long)]
        model: Option<String>,
    },
    /// Stage H — list the embedder model names this server's
    /// /api/index/embed-query route accepts + whether fastembed is
    /// installed at all.
    EmbedModels,
    /// Stage N — recompute the volume-proportional partition map
    /// for the given watched root.  Walks the local LanceDB for
    /// L1 rows under the root, sums per-subfolder bytes, allocates
    /// ≤ `--max-shards` partitions weighted by volume, persists
    /// the (file → collection_id) map at
    /// `<data-dir>/partition_map.db`.  Subsequent cb-api pushes
    /// auto-tag rows from the map so related files land on the
    /// same VPS shard.
    Partition {
        /// Watched root to partition under (e.g. `/home/u/Documents`).
        #[arg(long)]
        root: PathBuf,
        /// Maximum shards to allocate across this root.  Default 64.
        #[arg(long = "max-shards", default_value_t = 64)]
        max_shards: usize,
        /// Path-depth at which subfolders become "groups".  `1`
        /// (default) groups by the first segment under the root
        /// (e.g. `/root/Authors/...` → group `Authors`).  Bump
        /// to `2` for finer locality.
        #[arg(long = "group-depth", default_value_t = 1)]
        group_depth: usize,
    },
    /// Stage I — hybrid LanceDB search.  Combines metadata filters
    /// + FTS over `full_text` + vector k-NN (optionally server-
    /// side inference).  Single-shot escalation when local search
    /// missed.
    HybridSearch {
        /// Full-text query (LanceDB FTS over body + filename +
        /// title + author).  Optional — pair with `--filter-*`
        /// for a pure-metadata search.
        #[arg(long)]
        q: Option<String>,
        /// Server-side embedding: server computes the vector via
        /// fastembed (CPU) and uses it for the k-NN arm.  Saves
        /// a round-trip to /api/index/embed-query.
        #[arg(long = "embed-text")]
        embed_text: Option<String>,
        /// Embedder model name (default: bge-m3).  Run
        /// `embed-models` for the catalog.
        #[arg(long = "embed-model")]
        embed_model: Option<String>,
        /// Restrict to one or more file extensions.
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Restrict to one or more ISO 639-1 source languages.
        #[arg(long, value_delimiter = ',')]
        lang: Vec<String>,
        /// Folder-prefix match against `parent_dir`.
        #[arg(long = "folder-prefix")]
        folder_prefix: Option<String>,
        /// Substring match against the `author` column.
        #[arg(long)]
        author: Option<String>,
        /// Restrict to one or more `collection_id` values
        /// ("research-task-X").  Repeatable / comma-separated.
        #[arg(long = "collection", value_delimiter = ',')]
        collection_ids: Vec<String>,
        #[arg(long = "year-min")]
        year_min: Option<i32>,
        #[arg(long = "year-max")]
        year_max: Option<i32>,
        /// Show only rows whose bytes are downloadable from this
        /// VPS via `download-file`.
        #[arg(long = "bytes-local")]
        bytes_local: bool,
        /// v106 — substring match against the `url` column.  Mirrors
        /// the local `index search --url-domain` flag.
        #[arg(long = "url-domain", value_name = "DOMAIN")]
        url_domain: Option<String>,
        /// v107 — element-of match on the `tags` list.
        #[arg(long = "tag", value_name = "TAG")]
        tag: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Stage Q — back up VPS shards to a configured cloud drive.
    /// Downloads each shard as a gzip tarball from cb-api, uploads
    /// to `cb-backups/<YYYY-MM-DD>/<prefix>.tar.gz` on the drive,
    /// records watermarks for incremental re-runs.  Only shards whose
    /// `max_indexed_at` watermark advanced since the last backup are
    /// re-uploaded; unchanged shards are skipped.
    BackupShards {
        /// Drive ID (as returned by `crispsorter drives list`).
        #[arg(long = "drive")]
        drive_id: String,
        /// Limit to one shard prefix (e.g. `aa`).  When omitted all
        /// shards are backed up.
        #[arg(long)]
        shard: Option<String>,
        /// Upload even if the VPS watermark hasn't changed.
        #[arg(long, default_value_t = false)]
        force: bool,
        /// Keep at most N daily backup directories on the drive.
        /// Oldest directories are deleted first.  0 = keep all.
        #[arg(long = "keep-daily", default_value_t = 7)]
        keep_daily: usize,
    },
    /// Stage Q — restore a shard from a cloud-drive backup.
    /// Downloads the tarball from `cb-backups/<date>/<prefix>.tar.gz`
    /// and POSTs it to `POST /api/shard/import/{prefix}` on the VPS.
    RestoreShard {
        /// Two-char shard prefix to restore (e.g. `aa`).
        prefix: String,
        /// Drive ID to restore from.
        #[arg(long = "from-drive")]
        drive_id: String,
        /// Specific backup date directory (YYYY-MM-DD).  When omitted,
        /// the most-recent backup directory on the drive is used.
        #[arg(long)]
        date: Option<String>,
    },
    /// Stage R — one-shot import from a controller.py manifest SQLite.
    /// Reads `source_files` (with `archived_in`) from the given DB,
    /// POSTs every row through `/api/manifest/push` in batches.
    /// Resumable: re-running skips rows already imported via a
    /// `source_id` watermark stored in `<data-dir>/manifest_import_state.db`.
    ImportFromManifestDb {
        /// Path to the controller.py `index_manifest.db` (or any SQLite
        /// with a compatible `source_files` schema).
        manifest_db: PathBuf,
        /// Owner ID to stamp on all imported rows.  Leave blank to let
        /// the server use the calling API key's owner_id.
        #[arg(long, default_value = "")]
        owner_id: String,
        /// Rows per HTTP push request.
        #[arg(long = "batch-size", default_value_t = 200)]
        batch_size: usize,
        /// Report what would be imported without actually pushing.
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },
    /// Stage S — fan out a query across all enabled backends
    /// (local LanceDB + cloud-backup VPS + CrispLens), RRF-merge
    /// results, and print the union.  Any backend that isn't
    /// configured is silently skipped; errors are reported per-
    /// backend without suppressing results from healthy backends.
    FederatedSearch {
        /// Query text.
        query: String,
        /// Comma-separated subset of backends to query.
        /// Valid values: `local`, `cloud_backup`, `crisplens`.
        /// Default: all three.
        #[arg(long, default_value = "")]
        backends: String,
        /// Maximum hits to return (after RRF merge).
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Stage U — query the VPS extraction-worker queue depths.
    /// Requires the cloud-backup URL + bearer token to be configured.
    /// Returns `{pending, in_progress, done, failed, worker_db_found}`.
    ExtractStatus,
    /// Stage T — manage API keys via the VPS admin surface.
    /// Requires the `CB_API_ADMIN_TOKEN` (or `--admin-token`) set on
    /// the VPS in `/etc/cb-api.env`.  Never sent over HTTP as a
    /// regular bearer key — uses the `X-Admin-Token` header instead.
    Admin {
        #[command(subcommand)]
        sub: AdminSubCmd,
    },
}

#[derive(Subcommand, Debug)]
enum AdminSubCmd {
    /// Mint a new bearer key.  Prints the raw key exactly once;
    /// store it immediately (it cannot be retrieved later).
    Mint {
        /// Human-readable name for this key (unique across active keys).
        name: String,
        /// Owner UUID — defaults to the nil UUID (shared / single-user
        /// setup).  Used for per-owner scoping in shared-catalog mode.
        #[arg(long)]
        owner_id: Option<String>,
        /// Admin token.  Falls back to the `CB_API_ADMIN_TOKEN` env var.
        #[arg(long = "admin-token", env = "CB_API_ADMIN_TOKEN")]
        admin_token: String,
    },
    /// Soft-revoke a key by name.  Keeps the audit row; subsequent
    /// auth attempts with the old key return 401.
    Revoke {
        /// Name of the key to revoke.
        name: String,
        #[arg(long = "admin-token", env = "CB_API_ADMIN_TOKEN")]
        admin_token: String,
    },
    /// List all API keys (names + metadata, never raw values).
    List {
        #[arg(long = "admin-token", env = "CB_API_ADMIN_TOKEN")]
        admin_token: String,
        /// Emit compact JSON instead of a text table.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Debug)]
enum ImagesCmd {
    /// Prepare images and combine them into one PDF without OCR or model downloads.
    Pdf(crate::image_pdf::ImagePdfArgs),
    /// Print the canonical image-extension list (jpg, jpeg, png, webp,
    /// heic, heif, tiff, bmp).  Same list `images list` filters on by
    /// default; mirrors the `images_default_extensions` Tauri command.
    Extensions,
    /// Print the count of image rows in the local index, plus a
    /// per-extension breakdown.  Cheap (server-side `count_rows`).
    Count {
        /// Override the canonical IMAGE_EXTS list (comma-separated,
        /// lower-case, no leading dot).  Empty = use the default.
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Optional parent-folder prefix to scope the count.
        /// Matches `LocalImages::list`'s `parent_dir_prefix` filter.
        #[arg(long)]
        folder: Option<PathBuf>,
    },
    /// List image rows from the local index.  Output respects the
    /// global `--format` flag (`json` default, `text` for humans).
    List {
        /// Maximum rows to print.
        #[arg(long, default_value_t = 100)]
        limit: usize,
        /// Override the canonical IMAGE_EXTS list (comma-separated,
        /// lower-case, no leading dot).  Empty = use the default.
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Optional parent-folder prefix to scope the listing.
        #[arg(long)]
        folder: Option<PathBuf>,
    },
    /// Generate a PNG thumbnail of `path` and write the bytes to
    /// stdout (or `--out`).  No data dir / no index lookup — operates
    /// directly on a file, so it doubles as a smoke test of the
    /// thumbnail pipeline.
    Thumbnail {
        /// Input image path.
        path: PathBuf,
        /// Longest-edge size in pixels.  Default 256, max 4096.
        #[arg(long, default_value_t = 256)]
        size: u32,
        /// Write to this path instead of stdout (recommended in
        /// terminal sessions — raw PNG bytes corrupt scroll-back).
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Read EXIF metadata from `path` and print the curated subset.
    /// Same caveat as `thumbnail`: takes a path, not a doc-id, so it
    /// works on any image file regardless of index state.
    Exif {
        /// Input image path.
        path: PathBuf,
    },
    /// Group image rows by SHA-256 `source_hash` and print clusters
    /// of byte-identical files (size >= 2).  Largest groups first.
    /// Output respects the global `--format` flag.
    Duplicates {
        /// Override the canonical IMAGE_EXTS list (comma-separated,
        /// lower-case, no leading dot).
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Optional parent-folder prefix to scope the dup-detection.
        #[arg(long)]
        folder: Option<PathBuf>,
    },
    /// Group image rows by perceptual-hash similarity (Hamming
    /// distance ≤ threshold).  Catches visually-identical files that
    /// the SHA-256 view misses (resizes, recompressions).  Slow on
    /// big indexes — every row decoded + hashed on demand.
    NearDuplicates {
        /// Hamming-distance threshold (0..=64).  Default 8 — proven
        /// safe for JPEG resizes per the spec.
        #[arg(long, default_value_t = 8)]
        threshold: u32,
        /// Override the canonical IMAGE_EXTS list (comma-separated,
        /// lower-case, no leading dot).
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Optional parent-folder prefix to scope the near-dup pass.
        #[arg(long)]
        folder: Option<PathBuf>,
    },
    /// P13/B1 — CrispLens (Tier 2) settings + auth.  Nested
    /// subcommands so future B2-B5 routes stack here cleanly.
    #[cfg(feature = "images-crisplens")]
    Crisplens {
        #[command(subcommand)]
        cmd: CrispLensCmd,
    },
}

#[derive(Subcommand, Debug)]
#[cfg(feature = "images-crisplens")]
enum CrispLensCmd {
    /// Print current non-secret CrispLens settings (backend + URL +
    /// UI tunables).  Does NOT touch the keychain.
    Settings,
    /// Update non-secret CrispLens settings.  Persists to the
    /// `crisplens.settings.json` file under the app data dir.
    SetUrl {
        /// CrispLens base URL (no trailing slash needed).
        url: String,
        /// Also switch the active backend to `crisplens`.
        /// When omitted the backend stays on whatever it was.
        #[arg(long)]
        enable: bool,
    },
    /// Disable Tier 2; keeps the URL on file but switches the
    /// active backend back to `local`.
    Disable,
    /// Report whether a session cookie is stored for the configured
    /// URL.  Boolean only — never leaks the cookie value.
    SessionStatus,
    /// POST `/api/auth/login` to the configured URL and store the
    /// returned session cookie in the OS keychain.  Reads the
    /// password from `--password` or, if absent, from the
    /// `CRISPLENS_PASSWORD` env var.  Never read from positional
    /// args (would leak in shell history).
    Login {
        /// Username to authenticate as.
        #[arg(long)]
        user: String,
        /// Password.  If omitted, falls back to `CRISPLENS_PASSWORD`.
        #[arg(long)]
        password: Option<String>,
    },
    /// POST `/api/auth/logout` (best-effort) and wipe the keychain
    /// entry.  Idempotent.
    Logout,
    /// Live status probe — hits `/api/health` (unauthenticated) and
    /// `/api/auth/me` (with the stored cookie when present).  One
    /// payload covers all four states the UI banner cares about:
    /// not-configured / online-authenticated / online-unauth /
    /// offline.  Useful for headless health checks (cron + jq).
    Status,
    /// List CrispLens's watchfolders.  Used in the GUI for the
    /// "this folder is also watched by CrispLens" hint in the
    /// Bilder preview pane (slice B5).
    Watchfolders,
    /// List person clusters from `GET /api/people` — the Faces
    /// subtab feed (slice B3).
    // 1:N identification — research only; see Cargo.toml + docs/ai-act.md.
    #[cfg(feature = "images-crisplens-identify")]
    People,
    /// List face crops detected in a single image
    /// (`GET /api/images/{image_id}/faces`).
    // 1:N identification — research only; see Cargo.toml + docs/ai-act.md.
    #[cfg(feature = "images-crisplens-identify")]
    ImageFaces {
        image_id: i64,
    },
    /// Run a semantic search on CrispLens via
    /// `/api/search/semantic` (embedding-based over the
    /// `ai_description` text column).  Falls back to a 404 against
    /// older CrispLens builds that pre-date the endpoint —
    /// upgrade the server or query `/api/search` directly with
    /// curl as a workaround.
    Search {
        /// Query string.
        q: String,
        #[arg(long, default_value_t = 50)]
        limit: i64,
    },
    /// Resolve a SHA-256 file hash to a CrispLens `Image` row via
    /// `/api/images/by-hash/{sha256}`.  Used by the GUI to bridge
    /// a CrispSorter-local image to its server-side image_id so
    /// the preview pane can overlay face bounding boxes from
    /// CrispLens's face-recognition data.
    ImageByHash {
        /// 64-char lowercase hex SHA-256.  Pass `--from-file PATH`
        /// to hash a local file instead.
        #[arg(required_unless_present = "from_file")]
        sha256: Option<String>,
        /// Path to a local file — its SHA-256 is computed and used
        /// as the lookup key.
        #[arg(long, conflicts_with = "sha256")]
        from_file: Option<PathBuf>,
    },
    /// P13.7 Step 8b — push a single image file to CrispLens via
    /// `POST /api/ingest/upload-local`.  Two-phase: by-hash dedup
    /// precheck → multipart upload.  Wraps the
    /// `images_crisplens_image_push` Tauri command for headless use.
    Push {
        /// Local file path to upload.
        path: PathBuf,
        /// Visibility scope on the server — `"shared"` (default) or
        /// `"private"`.  The server accepts either; this flag is a
        /// thin pass-through.
        #[arg(long, default_value = "shared")]
        visibility: String,
    },
    /// P13.7 Step 8c — list every image attached to a CrispLens
    /// person cluster.  Hits `/api/people/{id}` for the cluster
    /// metadata + image list.
    // 1:N identification — research only; see Cargo.toml + docs/ai-act.md.
    #[cfg(feature = "images-crisplens-identify")]
    Person {
        /// CrispLens person id (server-side primary key, integer).
        id: i64,
    },
}

#[derive(Subcommand, Debug)]
enum ChatCmd {
    /// Send a chat prompt to an LLM and print the response.
    Query {
        /// The user prompt. Wrap in quotes.
        prompt: String,
        /// OpenAI-compatible base URL. Default: http://localhost:11434/v1
        #[arg(long, default_value = "http://localhost:11434/v1")]
        llm_url: String,
        /// Model name.
        #[arg(long, default_value = "llama3")]
        llm_model: String,
        /// API key for the endpoint.
        #[arg(long, default_value = "")]
        api_key: String,
        /// Optional system prompt.
        #[arg(long)]
        system: Option<String>,
        /// Files whose text content is appended as context.
        #[arg(long)]
        context_files: Vec<PathBuf>,
        /// App data directory used to load persisted network settings.
        /// Defaults to the platform app-data directory.
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
    /// Transcribe an audio / video file to text via CrispASR (P13.5 slice A).
    ///
    /// Decodes the input through the shared `audio` module (symphonia
    /// tier 1, ffmpeg fallback tier 2) to 16 kHz mono Float32 PCM, then
    /// runs the configured CrispASR backend.  Output goes to stdout
    /// (or `--output PATH`) as plain text (`-f text`, default) or as a
    /// JSON envelope with decode metadata (`-f json`).
    Transcribe {
        /// Input audio / video path (.wav / .mp3 / .m4a / .flac /
        /// .ogg / .opus / .aac / .mp4 / .mov / .mkv / .webm / .m4v
        /// natively; .avi / .wmv / .flv / .ts / .amr via ffmpeg).
        path: PathBuf,
        /// CrispASR backend name. Default `whisper` (99 languages,
        /// auto-download). Run `crispasr --list-backends` for the
        /// full set — also `parakeet` (25 EU, fast), `distil-whisper`
        /// (English-only, ~6× faster), `omniasr` (1600+ langs), etc.
        #[arg(long, default_value = "whisper")]
        backend: String,
        /// Explicit model file path. Skips the registry auto-download
        /// (no `cache_ensure_file` round-trip).  Useful for testing
        /// custom checkpoints or running offline against a known file.
        #[arg(long)]
        model: Option<PathBuf>,
        /// ISO 639-1 source-language hint (`en`, `de`, `ja`, …) or
        /// the literal `auto` to run audio LID (P13.5 Phase 6) and
        /// route per `--policy`.  Optional — backends with native LID
        /// auto-detect; others fall back to their internal default.
        #[arg(long)]
        language: Option<String>,
        /// Output path; `-` (default) writes to stdout.
        #[arg(long, short = 'o', default_value = "-")]
        output: String,
        /// Override the app data dir (default: OS app-data dir; the
        /// model cache lives under `<data-dir>/models/`).
        #[arg(long)]
        data_dir: Option<PathBuf>,
        /// Refuse the ffmpeg shell-out fallback for unsupported
        /// containers.  Errors on `.avi` / `.wmv` / … instead of
        /// shelling out — useful in sandboxes that disallow
        /// subprocess spawning.
        #[arg(long)]
        pure_rust: bool,
        /// Stream partial transcripts to stderr as the model
        /// commits them, instead of buffering the whole transcript
        /// and printing at the end (P13.5 follow-up).  Final result
        /// still goes to `--output` (or stdout when output is `-`).
        /// Whisper-only at the C-ABI level today; other backends
        /// will return a clear error.  Stream parameters use the
        /// Whisper-reference defaults (step=3000 ms / length=10000 ms
        /// / keep=200 ms); tune in code if you need tighter latency.
        #[arg(long)]
        stream: bool,
        /// Output format for the transcript: `txt` (plain text,
        /// joined segments), `json` (envelope with metadata + a
        /// `segments` array), `srt` (SubRip subtitle file with
        /// `HH:MM:SS,mmm` timestamps), `vtt` (WebVTT with `WEBVTT`
        /// header + `HH:MM:SS.mmm` timestamps).  Default: falls
        /// back to the global `-f` mapping (`json` / `text` →
        /// `Json` / `Txt`).  SRT and VTT require this flag
        /// explicitly + an `--output PATH.srt` / `.vtt` is the
        /// usual idiom (stdout works too).  Mutually exclusive
        /// with `--stream` for SRT/VTT (segments only arrive
        /// at the end of the buffered transcribe path).
        #[arg(long = "transcript-format", value_enum)]
        transcript_format: Option<TranscriptFormat>,
        /// LID-driven routing policy (P13.5 Phase 6).
        ///   * `as-configured` (default) — no LID, use --backend as-is.
        ///   * `strict` — fail if --backend doesn't speak the detected
        ///     language; never silently produce gibberish.
        ///   * `auto` — switch to --fallback when --backend doesn't
        ///     speak the detected language; transcribe with the
        ///     fallback otherwise.
        #[arg(long = "policy", value_enum, default_value_t = LidPolicy::AsConfigured)]
        policy: LidPolicy,
        /// Fallback backend for `--policy auto`.  Default `whisper`
        /// (99 languages, the broadest-coverage option).  Ignored
        /// when policy is `as-configured` or `strict`.
        #[arg(long = "fallback", default_value = "whisper")]
        fallback_backend: String,
        /// LID model path (required when `--language auto` and the
        /// policy is non-as-configured).  Whisper-method LID reuses
        /// the regular `ggml-*.bin` you already downloaded for
        /// transcription; Silero (16 MB) needs its own GGUF.
        #[arg(long)]
        lid_model: Option<PathBuf>,
        /// LID method.  `whisper` (default, 99 langs, reuses ASR
        /// model file) or `silero` (95 langs, smaller dedicated
        /// model).  `ecapa` / `firered` are reserved for Phase 6.5
        /// — they only work through the session-level surface and
        /// would need session pre-load here.
        #[arg(long = "lid-method", value_enum, default_value_t = LidMethodChoice::Whisper)]
        lid_method: LidMethodChoice,
        /// Target ISO 639-1 language for transcript translation
        /// (P13.5 Phase 5).  When set, the transcribed text gets a
        /// follow-up translation pass via `--translate-backend`
        /// (default m2m100, any-to-any 100 langs) and the output
        /// carries the translated text in place of the original.
        /// Source language must be known — either explicit via
        /// `--language ISO`, or detected via `--language auto`
        /// (which requires --policy != as-configured and --lid-model).
        #[arg(long = "translate-to")]
        translate_to: Option<String>,
        /// MT backend used for the `--translate-to` post-processing
        /// pass.  Default `m2m100` (100 langs, any-to-any).  Other
        /// options: `m2m100-wmt21` (higher quality on EN↔{zh,de,
        /// fr,ja,ru,is,ha}), `madlad` (419-lang long tail),
        /// `gemma4-e2b` (dual ASR+MT).
        #[arg(long = "translate-backend", default_value = "m2m100")]
        translate_backend: String,
        /// Explicit MT model path; skips the registry auto-download.
        #[arg(long = "translate-model")]
        translate_model: Option<PathBuf>,
        /// Max decoder tokens for the translate pass.  0 = upstream
        /// default (200 for m2m100).  Larger values cost more wall-
        /// clock but matter for long transcripts.
        #[arg(long = "translate-max-tokens", default_value_t = 0)]
        translate_max_tokens: i32,
    },
    /// Synthesise text to a WAV via a CrispASR TTS backend (P13.5 slice A).
    ///
    /// Backends today: kokoro (default, English + multi-lingual presets),
    /// qwen3-tts (zero-shot voice cloning from .wav references),
    /// vibevoice-tts (50+ languages), orpheus (preset-speaker), chatterbox.
    /// Output is always 24 kHz mono Float32 WAV (the native rate of
    /// every supported backend).
    Tts {
        /// Text to speak. Wrap in quotes.
        text: String,
        /// TTS backend name. Default `kokoro`.
        #[arg(long, default_value = "kokoro")]
        backend: String,
        /// Explicit model file path. Skips the registry auto-download.
        #[arg(long)]
        model: Option<PathBuf>,
        /// Voice prompt path — a baked GGUF voice pack for most
        /// backends, or a .wav reference clip for qwen3-tts (the
        /// latter also needs `--voice-ref-text`).  Cannot be combined
        /// with `--speaker`.
        #[arg(long, conflicts_with = "speaker")]
        voice: Option<PathBuf>,
        /// Reference text for `.wav` voice prompts (qwen3-tts only —
        /// CrispASR needs to know what the reference says to
        /// disentangle voice from content).
        #[arg(long, requires = "voice")]
        voice_ref_text: Option<String>,
        /// Preset speaker name for backends that bake names into the
        /// GGUF (orpheus: `tara` / `leo` / `Anton` / `Sophie` / …).
        /// Mutually exclusive with `--voice`.
        #[arg(long, conflicts_with = "voice")]
        speaker: Option<String>,
        /// Output WAV path. Required.
        #[arg(long, short = 'o')]
        output: PathBuf,
        /// Override the app data dir (default: OS app-data dir).
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
}

#[derive(Subcommand, Debug)]
enum PdfCmd {
    /// Show PDF info — page count, dimensions, metadata.
    Info { file: PathBuf },
    /// Export the PDF text layer using the same exporter as the PDF editor.
    /// Scanned pages need `ocr`; this command does not recognize images.
    Export {
        file: PathBuf,
        #[arg(long, default_value = "text", value_parser = ["text", "markdown", "docx"])]
        to: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Apply an ordered JSON array of the PDF editor's EditOp operations.
    /// All recipe page indices are zero-based, as in the editor API.
    Apply {
        file: PathBuf,
        /// JSON recipe, at most 1 MiB and 1,024 operations.
        #[arg(long)]
        operations: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Merge multiple PDFs into one.
    Merge {
        /// Input PDF files (2+).
        files: Vec<PathBuf>,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
    /// Split a PDF by page ranges.
    Split {
        file: PathBuf,
        /// Comma-separated ranges, e.g. "1-5,6-10" (1-based).
        #[arg(long, required_unless_present = "documents")]
        pages: Option<String>,
        /// Find where each document starts and write one file per document.
        #[arg(long, conflicts_with = "pages")]
        documents: bool,
        /// With --documents: score from 0 to 1 above which a page starts a
        /// document (default: the model's own; lower finds more documents).
        #[arg(long, conflicts_with = "pages")]
        cut: Option<f64>,
        /// Output directory (default: same as input).
        #[arg(long)]
        out_dir: Option<PathBuf>,
    },
    /// Show where each document starts in a PDF, as ranges for `split --pages`.
    /// Uses the PDF text layer; recognize scanned pages first. Writes no files.
    Documents {
        file: PathBuf,
        /// Score from 0 to 1 above which a page starts a document.
        #[arg(long)]
        cut: Option<f64>,
    },
    /// Extract selected pages into a new PDF.
    Extract {
        file: PathBuf,
        /// Comma-separated page numbers (1-based), e.g. "1,3,5-7".
        #[arg(long)]
        pages: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Remove selected pages.
    Remove {
        file: PathBuf,
        /// Comma-separated page numbers to remove (1-based).
        #[arg(long)]
        pages: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Reorder pages.
    Reorder {
        file: PathBuf,
        /// New page order (1-based), e.g. "3,1,2,4".
        #[arg(long)]
        order: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Rotate selected pages.
    Rotate {
        file: PathBuf,
        /// Pages to rotate (1-based, comma-separated). Default: all.
        #[arg(long)]
        pages: Option<String>,
        /// Rotation in degrees (90, 180, 270).
        #[arg(long)]
        degrees: i64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Crop pages to a rectangle.
    Crop {
        file: PathBuf,
        /// Pages to crop (1-based). Default: all.
        #[arg(long)]
        pages: Option<String>,
        /// Crop box as "x,y,width,height" in points (origin = bottom-left).
        #[arg(long)]
        rect: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Add page numbers.
    Number {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Position: bottom-center (default), bottom-left, bottom-right,
        /// top-center, top-left, top-right.
        #[arg(long, default_value = "bottom-center")]
        position: String,
        /// Font size in points.
        #[arg(long, default_value_t = 10.0)]
        font_size: f64,
        /// Numbering style: arabic (default), roman, page-of.
        ///
        /// Named `--style`, not `--format`: `--format` is a global flag,
        /// and clap panics at *runtime* when a subcommand redefines a
        /// global's field name.
        #[arg(long, default_value = "arabic")]
        style: String,
        /// Start numbering from this value.
        #[arg(long, default_value_t = 1)]
        start: usize,
        /// Skip first N pages (e.g., cover page).
        #[arg(long, default_value_t = 0)]
        skip_first: usize,
    },
    /// Add a text watermark / stamp.
    Watermark {
        file: PathBuf,
        /// Watermark text.
        #[arg(long)]
        text: String,
        #[arg(long)]
        out: PathBuf,
        /// Font size (default 48).
        #[arg(long, default_value_t = 48.0)]
        font_size: f64,
        /// Rotation angle in degrees (default 45).
        #[arg(long, default_value_t = 45.0)]
        angle: f64,
        /// Opacity 0.0–1.0 (default 0.15).
        #[arg(long, default_value_t = 0.15)]
        opacity: f64,
    },
    /// Insert a blank page.
    InsertBlank {
        file: PathBuf,
        /// Position (1-based: insert before this page number).
        #[arg(long)]
        at: usize,
        #[arg(long)]
        out: PathBuf,
    },
    /// Edit PDF metadata (title, author, subject, keywords).
    Metadata {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        author: Option<String>,
        #[arg(long)]
        subject: Option<String>,
        #[arg(long)]
        keywords: Option<String>,
    },
    /// Decrypt a password-protected PDF.
    Decrypt {
        file: PathBuf,
        /// Password to unlock the PDF.
        #[arg(long)]
        password: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Encrypt a PDF with password protection and permissions.
    Encrypt {
        file: PathBuf,
        /// Owner password (full access).
        #[arg(long)]
        owner_password: String,
        /// User password (restricted access). Empty = no user password needed to view.
        #[arg(long, default_value = "")]
        user_password: String,
        #[arg(long)]
        out: PathBuf,
        /// Disable printing.
        #[arg(long)]
        no_print: bool,
        /// Disable text/image copying.
        #[arg(long)]
        no_copy: bool,
        /// Disable content modification.
        #[arg(long)]
        no_modify: bool,
        /// Use the legacy RC4-128 handler instead of AES-256.
        ///
        /// RC4 is broken; only for readers too old to understand AESV3.
        #[arg(long)]
        legacy_rc4: bool,
    },
    /// Strip all hidden metadata, JavaScript, thumbnails, annotations.
    Sanitise {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Check if a PDF is encrypted.
    IsEncrypted {
        file: PathBuf,
    },
    /// Detect digital signatures in a PDF.
    Signatures {
        file: PathBuf,
    },
    /// Black out text patterns. VISUAL ONLY — page text is not removed.
    ///
    /// Strips matches from the /Info dictionary and draws boxes over
    /// approximate positions on the page. The page's own text objects
    /// survive and remain extractable. For real removal use
    /// `pdf redact-regions`.
    Redact {
        file: PathBuf,
        /// Comma-separated text patterns to black out.
        #[arg(long)]
        patterns: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Redact rectangles for real: remove the text, then cover the area.
    ///
    /// Each --rect is `page,x,y,w,h` with a 1-based page and points from
    /// the bottom-left. Repeatable.
    RedactRegions {
        file: PathBuf,
        #[arg(long = "rect", required = true)]
        rects: Vec<String>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Replace text in place, keeping the original font (P32.8 tier 2).
    SubstituteText {
        file: PathBuf,
        /// Text to find.
        #[arg(long)]
        find: String,
        /// Replacement. Empty deletes the match.
        #[arg(long, default_value = "")]
        replace: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// List a PDF's own annotations.
    Annotations { file: PathBuf },
    /// Export annotations to markdown / csv / json.
    ExportAnnotations {
        file: PathBuf,
        /// Named `--to` rather than `--format`: `--format` is a global
        /// option on this CLI, and clap panics on the id collision.
        #[arg(long, default_value = "markdown", value_parser = ["markdown", "csv", "json"])]
        to: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// List AcroForm fields.
    FormFields { file: PathBuf },
    /// Flatten an AcroForm: draw the values, remove the fields.
    FlattenForm {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Fill AcroForm fields. Repeat --set for each field.
    FillForm {
        file: PathBuf,
        /// `name=value`, repeatable. Names are fully qualified (`a.b`).
        #[arg(long = "set", required = true)]
        set: Vec<String>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Cover a region and draw replacement text over it (P32.8 tier 1).
    Overprint {
        file: PathBuf,
        /// `page,x,y,w,h` with a 1-based page, points from bottom-left.
        #[arg(long)]
        rect: String,
        #[arg(long, default_value = "")]
        text: String,
        #[arg(long, default_value_t = 11.0)]
        font_size: f64,
        #[arg(long)]
        out: PathBuf,
    },
    /// Read a PDF's /Annots into the annotation store (FTS-searchable).
    ImportAnnotations {
        file: PathBuf,
        /// Identifier the annotations are stored under. Defaults to the path.
        #[arg(long)]
        doc_id: Option<String>,
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
    /// Write the store's annotations for a document into a PDF.
    StampAnnotations {
        file: PathBuf,
        #[arg(long)]
        doc_id: Option<String>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
    /// List the books in a Kindle `My Clippings.txt`.
    KindleBooks { file: PathBuf },
    /// Import Kindle clippings into the annotation store.
    KindleImport {
        /// Path to `My Clippings.txt`.
        file: PathBuf,
        /// Identifier the highlights are stored under.
        #[arg(long)]
        doc_id: String,
        /// Only import clippings whose book title contains this.
        #[arg(long)]
        title: Option<String>,
        /// Document to anchor the passages in. Without it they import
        /// unpositioned rather than not at all.
        #[arg(long)]
        document: Option<PathBuf>,
        #[arg(long)]
        data_dir: Option<PathBuf>,
    },
    /// Sign a PDF with a PKCS#12 certificate.
    Sign {
        file: PathBuf,
        /// Path to PFX/P12 certificate file.
        #[arg(long)]
        cert: PathBuf,
        /// Password for the certificate.
        #[arg(long)]
        password: String,
        #[arg(long)]
        out: PathBuf,
        /// Reason for signing.
        #[arg(long)]
        reason: Option<String>,
        /// Location.
        #[arg(long)]
        location: Option<String>,
    },
    /// Add PDF/A-2b conformance metadata to an existing PDF.
    Pdfa {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Reduce file size: deflate streams, pack objects into /ObjStm (P32.6).
    ///
    /// Images are left alone — recompressing them is either
    /// lossless-and-pointless or lossy-and-surprising.
    Compress {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
        /// Write one `obj`/`endobj` pair per object, as PDF 1.4 did.
        ///
        /// Object streams need a PDF 1.5 reader. Every mainstream viewer
        /// since ~2003 qualifies, so they are on by default; this opts out.
        #[arg(long)]
        no_object_streams: bool,
        /// Leave unfiltered streams uncompressed.
        #[arg(long)]
        no_stream_compression: bool,
        /// Objects per object stream (lopdf's default when unset).
        #[arg(long)]
        max_objects_per_stream: Option<usize>,
    },
    /// Fill a rectangle with wrapped, formatted text (P32.9).
    ///
    /// Unlike `pdf overprint`, lines are broken to fit the box. Text that
    /// does not fit is reported and not drawn.
    TextRegion {
        file: PathBuf,
        /// `page,x,y,w,h` with a 1-based page, points from bottom-left.
        #[arg(long)]
        rect: String,
        /// Text to lay out. A newline starts a new paragraph.
        #[arg(long)]
        text: String,
        /// Base-14 face. Only these have width tables, so only these wrap
        /// correctly.
        #[arg(long, default_value = "helvetica",
              value_parser = clap::builder::PossibleValuesParser::new(
                  crate::pdf_base14::Base14::NAMES))]
        font: String,
        /// Font size in points.
        #[arg(long, default_value_t = 11.0)]
        size: f64,
        /// Horizontal alignment.
        #[arg(long, default_value = "left",
              value_parser = ["left", "center", "right", "justify"])]
        align: String,
        /// Vertical alignment of the text block within the box.
        #[arg(long = "valign", default_value = "top",
              value_parser = ["top", "middle", "bottom"])]
        vertical_align: String,
        /// Baseline-to-baseline distance as a multiple of the font size
        /// (default 1.2).
        #[arg(long)]
        line_height: Option<f64>,
        /// Inset from the box edges, in points (default 2).
        #[arg(long)]
        padding: Option<f64>,
        /// Text colour as `r,g,b`, each 0.0–1.0.
        #[arg(long, default_value = "0,0,0")]
        color: String,
        /// Stroke the rectangle — useful while positioning it.
        #[arg(long)]
        border: bool,
        #[arg(long)]
        out: PathBuf,
    },
    /// Extract a document's text layer.
    ///
    /// Reads the text that is already in the file. Use `crispsorter ocr`
    /// instead when there is no text layer to read.
    Text {
        file: PathBuf,
        /// Write the text here instead of to stdout.
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Rewrite a PDF for fast web view (linearized).
    ///
    /// Needs `--features pdf-zpdf`; without it the command says so rather
    /// than pretending to have done something.
    Linearize {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Recover a PDF with damaged cross-reference data.
    ///
    /// Handles a `startxref` pointing nowhere, a truncated tail with no xref
    /// or trailer, and wrong object offsets — by scanning for objects and
    /// rebuilding. Needs `--features pdf-zpdf`.
    Repair {
        file: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand, Debug)]
enum DocxCmd {
    /// Validate DOCX internal structure (7 checks).
    Check { file: PathBuf },
    /// Show document properties — page geometry, fonts, styles.
    Info { file: PathBuf },
    /// Infer heading levels from direct formatting.
    Headings { file: PathBuf },
    /// Restyle: graft source body into blueprint template.
    Restyle {
        /// Source document with the content.
        #[arg(long)]
        source: PathBuf,
        /// Blueprint document with styles/headers/footers.
        #[arg(long)]
        blueprint: PathBuf,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
    /// Convert footnotes ↔ endnotes.
    ConvertNotes {
        file: PathBuf,
        /// Target kind: "footnotes" or "endnotes".
        #[arg(long)]
        to: String,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
    /// Strip revision tracking attributes (rsids, paraIds, textIds).
    StripRsids {
        file: PathBuf,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
    /// Normalize quote marks to a specific style.
    NormalizeQuotes {
        file: PathBuf,
        /// Quote style: german, english, french, swiss, german_guillemets.
        #[arg(long, default_value = "english")]
        style: String,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
    /// Turn inline `[N]` markers into real Word footnotes.
    ///
    /// Useful after an LLM or OCR pass that wrote bracketed references into
    /// the text. Markers with no matching --note are left alone.
    InjectFootnotes {
        file: PathBuf,
        /// `N=text`, repeatable — e.g. `--note '1=See Barth, KD II/2'`.
        #[arg(long = "note", required = true)]
        notes: Vec<String>,
        /// Output path.
        #[arg(long)]
        out: PathBuf,
    },
}

// Same eager-selection bound and syntax as the PDF editor's types.ts helpers.
const MAX_PDF_SELECTION_PAGES: usize = 100_000;

fn parse_pdf_page_range(part: &str, max_pages: usize) -> Result<(usize, usize), String> {
    let number = |token: &str| -> Result<usize, String> {
        let token = token.trim();
        if token.is_empty() || !token.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("bad page number: {token}"));
        }
        token.parse().map_err(|_| format!("bad page number: {token}"))
    };
    let (start, end) = match part.trim().split_once('-') {
        Some((a, b)) => (number(a)?, number(b)?),
        None => { let page = number(part)?; (page, page) },
    };
    if start < 1 || end < start || end > max_pages {
        return Err(format!("range {start}-{end} out of bounds (1..{max_pages})"));
    }
    Ok((start - 1, end))
}

/// Parse a page-range string like "1,3,5-7" into 0-based indices.
fn parse_page_spec(spec: &str, max_pages: usize) -> Result<Vec<usize>, String> {
    let mut out = Vec::new();
    for part in spec.split(',') {
        let (start, end) = parse_pdf_page_range(part, max_pages)?;
        if end - start > MAX_PDF_SELECTION_PAGES - out.len() {
            return Err("PDF page selection exceeds the 100,000-page limit.".into());
        }
        out.extend(start..end);
    }
    Ok(out)
}

/// Find the documents in a PDF; asks for the boundary model like other tools.
fn cli_find_documents(file: &std::path::Path, cut: Option<f64>) -> Result<crate::doc_split::FoundDocuments, String> {
    crate::doc_split::check_cut(cut)?;
    crate::ocr_models::cli_ensure_extras(&[crate::doc_split::EXTRA.to_owned()])?;
    let found = crate::doc_split::find_in_pdf(file, cut)?;
    if found.pages_without_text > 0 {
        eprintln!("{} of {} page(s) have no text layer; their boundaries are less reliable. Recognize the PDF first for better results.",
            found.pages_without_text, found.page_count);
    }
    Ok(found)
}

/// Parse split ranges or single pages into 0-based, half-open pairs.
fn parse_split_ranges(spec: &str, max_pages: usize) -> Result<Vec<(usize, usize)>, String> {
    let mut out = Vec::new();
    for part in spec.split(',') {
        if out.len() >= MAX_PDF_SELECTION_PAGES {
            return Err("PDF split selection exceeds the 100,000-range limit.".into());
        }
        out.push(parse_pdf_page_range(part, max_pages)?);
    }
    Ok(out)
}

#[derive(Subcommand, Debug)]
enum CatalogCmd {
    /// Walk a folder and write a .caf catalog.
    Scan {
        /// Folder to scan.
        folder: PathBuf,
        /// Output .caf path. Default: <folder-name>.caf in the current dir.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Hash algorithm to compute per file. Default: none (filenames + sizes only).
        #[arg(long)]
        hash: Option<String>,
        /// Skip files larger than this many bytes.
        #[arg(long)]
        max_size: Option<u64>,
        /// Save successfully observed files despite scan errors; retain the JSON report.
        #[arg(long)]
        allow_partial: bool,
        /// Follow symbolic links and junctions inside folders (off by default).
        #[arg(long)]
        follow_symlinks: bool,
    },
    /// Read a .caf file's header-only metadata.
    Info {
        /// .caf file to inspect.
        path: PathBuf,
    },
    /// List entries inside a .caf file.
    Browse {
        /// .caf file to browse.
        path: PathBuf,
        /// Substring filter on entry path.
        #[arg(long)]
        filter: Option<String>,
        /// Cap the number of entries printed.
        #[arg(long, default_value_t = 1000)]
        limit: usize,
    },
    /// Find duplicates between a source and one or more destinations.
    /// Each path can be a folder OR a .caf file (auto-detected).
    FindDupes {
        /// Source folder or .caf file.
        source: String,
        /// Destination folder or .caf file. Repeatable.
        #[arg(required = true)]
        destinations: Vec<String>,
        /// Match strategy. `name-and-size` (default) or `hash:md5|sha1|sha256`.
        #[arg(long, default_value = "name-and-size")]
        strategy: String,
    },
}

/// Run the CLI to completion. Caller (main.rs) returns this exit code
/// directly. Stdout is reserved for the structured payload; progress
/// and diagnostics go to stderr.
/// Stack the CLI actually runs on.
///
/// Constructing this clap tree costs more stack than a Windows main thread
/// has. MSVC links a 1 MiB stack by default; Linux gives 8 MiB. The tree is
/// deep enough to blow the former, so on Windows **every** verb — `version`,
/// `doctor`, `index stats`, even `--help` — died with
///
///     thread 'main' has overflowed its stack
///
/// before parsing a single argument. The binary was unusable there.
///
/// The project already knew this structure is stack-hungry and had worked
/// around it twice without fixing it at the source: `ci.yml` sets
/// `RUST_MIN_STACK: 16777216` for the Rust job, and the parser tests spawn
/// their threads with `.stack_size(16 * 1024 * 1024)`. Both protect *tests*.
/// Neither protects the shipped binary, and CI only ever exercises the CLI on
/// Ubuntu, where the default stack is generous enough to hide it.
///
/// So: give the CLI a stack we control instead of inheriting whatever the
/// platform hands `main`. 32 MiB is double what the tests found sufficient,
/// costs nothing (thread stacks are lazily committed), and makes the debug
/// build — which is what the verification harnesses run — behave the same on
/// every platform.
const CLI_STACK_SIZE: usize = 32 * 1024 * 1024;

pub fn run() -> ExitCode {
    // Everything, including the clap parse, happens on the sized thread.
    match std::thread::Builder::new()
        .name("crispsorter-cli".into())
        .stack_size(CLI_STACK_SIZE)
        .spawn(run_on_current_stack)
    {
        Ok(handle) => handle.join().unwrap_or_else(|_| {
            // The panic itself has already been reported by the default hook.
            // 101 is what a panicking Rust binary exits with.
            ExitCode::from(101)
        }),
        // If the thread cannot be spawned we are no worse off running here:
        // on Linux/macOS the inherited stack is ample anyway.
        Err(e) => {
            eprintln!("[cli] could not spawn the CLI thread ({e}); running on main");
            run_on_current_stack()
        }
    }
}

fn run_on_current_stack() -> ExitCode {
    use clap::{CommandFactory, FromArgMatches};
    let matches = match Cli::command().try_get_matches() {
        Ok(matches) => matches,
        Err(e) => {
            // clap prints help / errors to stderr already; exit code
            // matches clap's convention.
            e.print().ok();
            return if e.use_stderr() { ExitCode::from(2) } else { ExitCode::SUCCESS };
        }
    };
    let explicit_ocr = matches.subcommand_matches("ocr").map(ocr_options::explicit_options).unwrap_or_default();
    let mut command_names = Vec::new();
    let mut nested = &matches;
    while let Some((name, child)) = nested.subcommand() {
        command_names.push(name); nested = child;
    }
    let command_mode = command_names.join(".");
    let cli = match Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(error) => { error.print().ok(); return ExitCode::from(2); }
    };
    if let Err(error) = crate::operation_log::set_verbosity(&cli.log_verbosity) {
        eprintln!("error: {error}"); return ExitCode::from(2);
    }
    let operation = crate::operation_log::OperationLog::start("cli.command",
        serde_json::json!({"surface":"cli","mode":command_mode}));

    // Global `--accept-license`: accept all restrictive model licenses for
    // this process so downloads/use don't hard-error on the consent gate.
    if cli.accept_license {
        crate::index::license_consent::accept_all();
    }
    // OCR model downloads are explicit: --yes / a terminal prompt / --offline.
    crate::ocr_models::set_cli_assume_yes(cli.yes);
    crate::model_cache::set_offline(cli.offline);

    // Global `--accept-intended-purpose`: record the acknowledgement so the
    // output-producing commands stop refusing. Written to the resolved data dir
    // rather than held in memory, because the point of the record is that it
    // outlives the process and can be produced later.
    if cli.accept_intended_purpose {
        match resolve_data_dir(None) {
            Ok(dir) => match crate::intended_purpose::acknowledge(&dir, "cli") {
                Ok(rec) => eprintln!(
                    "[intended-purpose] acknowledged statement v{} at {} ({})",
                    rec.version,
                    rec.accepted_at_unix,
                    dir.display()
                ),
                Err(e) => eprintln!("[intended-purpose] could not record: {e}"),
            },
            Err(e) => eprintln!("[intended-purpose] could not resolve data dir: {e}"),
        }
    }

    let result: Result<(), String> = match cli.command {
        Command::Version => cmd_version(cli.format),
        Command::Doctor => cmd_doctor(cli.format),
        Command::Runtime { cmd } => cmd_runtime(cli.format, cmd),
        Command::Catalog { cmd } => match cmd {
            CatalogCmd::Scan { folder, out, hash, max_size, allow_partial, follow_symlinks } => {
                cmd_catalog_scan(cli.format, folder, out, hash, max_size, allow_partial, follow_symlinks)
            }
            CatalogCmd::Info { path } => cmd_catalog_info(cli.format, path),
            CatalogCmd::Browse { path, filter, limit } => {
                cmd_catalog_browse(cli.format, path, filter, limit)
            }
            CatalogCmd::FindDupes { source, destinations, strategy } => {
                cmd_catalog_find_dupes(cli.format, source, destinations, strategy)
            }
        },
        Command::Index { data_dir, cmd } => cmd_index(cli.format, data_dir, cmd),
        Command::Batch { data_dir, cmd } => cmd_batch(cli.format, data_dir, cmd),
        Command::Chat { cmd } => cmd_chat(cli.format, cmd),
        Command::Images { data_dir, cmd } => cmd_images(cli.format, data_dir, cmd),
        Command::Sync { data_dir, cmd } => cmd_sync(cli.format, data_dir, cmd),
        Command::Pdf { cmd } => cmd_pdf(cli.format, cmd),
        Command::Docx { cmd } => cmd_docx(cli.format, cmd),
        Command::Convert {
            file,
            out,
            emit,
            wrap_text,
            no_comments,
            no_notes,
            xml_order,
            engine,
        } => cmd_convert(
            cli.format,
            file,
            out,
            emit,
            ConvertTuning { wrap_text, no_comments, no_notes, xml_order, engine },
        ),
        Command::Watch { folder, all_exts } => cmd_watch(folder, all_exts),
        Command::IntendedPurpose { cmd } => cmd_intended_purpose(cli.format, cmd),
        Command::Drives { data_dir, cmd } => cmd_drives(cli.format, data_dir, cmd),
        Command::Secrets { data_dir, cmd } => cmd_secrets(cli.format, data_dir, cmd),
        Command::Search {
            query, data_dir, limit, local_only, cloud_only, ext, lang,
            folder_prefix, author, year_min, year_max, url_domain, tag,
            collection_ids, embed_text,
        } => cmd_search(
            cli.format, data_dir, query, limit, local_only, cloud_only, ext, lang,
            folder_prefix, author, year_min, year_max, url_domain, tag,
            collection_ids, embed_text,
        ),
        Command::Completion { shell } => {
            use clap::CommandFactory;
            use clap_complete::generate;
            let mut cmd = Cli::command();
            let name = cmd.get_name().to_owned();
            generate(shell, &mut cmd, name, &mut std::io::stdout());
            Ok(())
        }
        Command::Manpage { out } => cmd_manpage(out),
        command @ Command::Ocr { .. } => dispatch_ocr(command, cli.format, explicit_ocr, None),
        Command::OcrBatchWorker { paddle_profile } => match paddle_profile {
            Some(profile) => ocr_paddle_process::run(&profile),
            None => ocr_batch_worker::run(),
        },
        Command::Kie { file, labels, threshold, lilt, lilt_model, data_dir, ocr_config } => {
            cmd_kie(cli.format, file, labels, threshold, lilt, lilt_model, data_dir, ocr_config)
        }
        Command::MathOcr { file, model } => cmd_math_ocr(file, model),
        Command::Models { cmd } => cmd_models(cli.format, cmd),
        Command::Table { file, ocr_model, grid, out, data_dir, ocr_config } => {
            cmd_table(cli.format, file, ocr_model, grid, out, data_dir, ocr_config)
        }
        Command::Zone { file, template, data_dir, ocr_config } => {
            cmd_zone(cli.format, file, template, data_dir, ocr_config)
        }
    };

    match result {
        Ok(()) => { operation.succeed(serde_json::json!({})); ExitCode::SUCCESS },
        Err(msg) => {
            operation.fail("command_failed");
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        }
    }
}

// ── ad-hoc OCR ───────────────────────────────────────────────────────────────

/// Reuse exactly the single-file CLI options in the persistent protocol.
fn dispatch_ocr(
    command: Command,
    format: OutFormat,
    explicit_ocr: std::collections::HashSet<String>,
    batch_response: Option<&mut Option<serde_json::Value>>,
) -> Result<(), String> {
    match command {
        Command::Ocr {
            file, ocr_config, data_dir, engine, language, cpu_pixel_budget, source_type, det_model, rec_model, cleanup, denoise,
            nafnet_model, layout, layout_engine, layout_threshold, drop_headers_footers,
            punct_model, min_chars, min_confidence, render, stream_pages, page_journal, out, pdfa, stamp,
            sr, sr_model, sr_max_px, sr_engine, restore, restore_model, dewarp,
            restore_engine, restore_task, dewarp_engine,
            vlm_ocr_model, vlm_ocr_engine, truecase_model, lid_model, tess_model_dir,
        } => cmd_ocr(
            format, file, engine, language, cpu_pixel_budget, source_type, det_model, rec_model, cleanup,
            denoise, nafnet_model, layout, layout_engine, layout_threshold, drop_headers_footers,
            punct_model, min_chars, min_confidence, render, stream_pages, page_journal, out, pdfa, stamp,
            sr, sr_model, sr_max_px, sr_engine, restore, restore_model, dewarp,
            restore_engine, restore_task, dewarp_engine,
            vlm_ocr_model, vlm_ocr_engine, truecase_model, lid_model, tess_model_dir,
            ocr_config, data_dir, explicit_ocr, batch_response,
        ),
        _ => Err("expected OCR command".into()),
    }
}

/// Run the configurable OCR pipeline on a single file and print/write the
/// result in the chosen render format (text / hOCR / ALTO / searchable PDF).
#[allow(clippy::too_many_arguments)]
fn cmd_ocr(
    global_fmt: OutFormat,
    file: PathBuf,
    engine: String,
    language: Option<String>,
    cpu_pixel_budget: bool,
    source_type: String,
    det_model: Option<String>,
    rec_model: Option<String>,
    cleanup: bool,
    denoise: bool,
    nafnet_model: Option<String>,
    layout: bool,
    layout_engine: String,
    layout_threshold: f32,
    drop_headers_footers: bool,
    punct_model: Option<String>,
    min_chars: i32,
    min_confidence: f32,
    render: String,
    stream_pages: bool,
    page_journal: Option<PathBuf>,
    out_path: Option<PathBuf>,
    pdfa: bool,
    stamp: Option<String>,
    sr: bool,
    sr_model: Option<String>,
    sr_max_px: i32,
    sr_engine: String,
    restore: bool,
    restore_model: Option<String>,
    dewarp: bool,
    restore_engine: String,
    restore_task: String,
    dewarp_engine: String,
    vlm_ocr_model: Option<String>,
    vlm_ocr_engine: String,
    truecase_model: Option<String>,
    lid_model: Option<String>,
    tess_model_dir: Option<String>,
    ocr_config: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    explicit: std::collections::HashSet<String>,
    batch_response: Option<&mut Option<serde_json::Value>>,
) -> Result<(), String> {
    use crate::extractors::ocr_render::OcrOutputFormat;
    use crate::extractors::{OcrCleanupSpec, OcrPipelineConfig, OcrStageSpec};

    if stream_pages && render != "text" {
        return Err("--stream-pages supports only plain-text OCR; structured renders retain their reviewed page images".into());
    }
    if batch_response.is_some() && (render != "text" || out_path.is_some() || pdfa || stamp.is_some()) {
        return Err("OCR batch worker accepts only text output, without --out, --pdfa or --stamp".into());
    }
    if !file.exists() {
        return Err(format!("file not found: {}", file.display()));
    }

    if crate::extractors::ocr_policy::LEGACY_ENGINES.contains(&engine.as_str())
        && [det_model.as_deref(), rec_model.as_deref(), vlm_ocr_model.as_deref()]
            .iter().any(|model| model.is_some_and(|m| !m.trim().is_empty())) {
        return Err("Custom detection, recognition and vision model flags require an embedded OCR engine; the selected legacy adapter cannot apply these weights.".into());
    }
    // Automatic and DBNet/TrOCR can use flat settings; other embedded engines
    // need an explicit stage so their models and engine parameters take effect.
    let stages = if engine == "auto" || engine == "dbnet_trocr"
        || crate::extractors::ocr_policy::LEGACY_ENGINES.contains(&engine.as_str()) {
        Vec::new()
    } else {
        vec![OcrStageSpec {
            source_type: source_type.clone(),
            engine: engine.clone(),
            det_model: det_model.clone(),
            rec_model: rec_model.clone(),
            cleanup: OcrCleanupSpec { enabled: cleanup, denoise, ..Default::default() },
            det_prob_threshold: 0.3,
            det_box_threshold: 0.5,
            det_target_short: 736,
            vlm_max_tokens: 0,
            vlm_prompt: String::new(),
            min_chars,
            min_confidence,
        }]
    };

    let advanced_requested = cleanup || denoise || layout || restore || sr || dewarp
        || [&det_model, &rec_model, &nafnet_model, &punct_model, &sr_model,
            &restore_model, &vlm_ocr_model, &truecase_model, &lid_model, &tess_model_dir]
            .iter().any(|model| model.as_deref().is_some_and(|m| !m.trim().is_empty()));
    let cfg = OcrPipelineConfig {
        enabled: cfg!(feature = "crispembed") || advanced_requested,
        engine: Some(engine.clone()),
        language,
        cpu_pixel_budget,
        // Pin the requested source type (no reclassification) unless `auto`.
        router: source_type == "auto",
        cleanup_enabled: cleanup,
        denoise,
        min_chars,
        min_confidence,
        det_model,
        rec_model,
        nafnet_model,
        punct_model: punct_model.filter(|s| !s.trim().is_empty()),
        stages,
        layout,
        layout_model: None,
        layout_engine,
        experimental_cc_column_crops: false,
        layout_threshold,
        drop_headers_footers,
        sr,
        sr_model,
        sr_max_short_side: sr_max_px,
        sr_engine,
        restore,
        restore_model,
        restore_engine,
        restore_task,
        dewarp,
        dewarp_engine,
        vlm_ocr_model: vlm_ocr_model.filter(|s| !s.trim().is_empty()),
        vlm_ocr_engine,
        truecase_model: truecase_model.filter(|s| !s.trim().is_empty()),
        lid_model: lid_model.filter(|s| !s.trim().is_empty()),
        tess_model_dir: tess_model_dir.filter(|s| !s.trim().is_empty()),
    };

    let data_dir = resolve_data_dir(data_dir)?;
    let saved = ocr_options::load(&data_dir, ocr_config.as_deref())?;
    let mut options = ocr_options::overlay_options(saved, cfg, &explicit, &source_type)?;
    let (cfg, warnings) = crate::extractors::ocr_policy::resolve_extraction_config(&options)?;
    for warning in warnings { crate::app_log("warn", warning); }
    let engine = cfg.engine.clone().unwrap_or_else(|| "auto".into());
    options.ocr_pipeline = cfg.clone();
    // Recognition never downloads implicitly: show what is missing first.
    let extras = if page_journal.is_some() {
        crate::extractors::ocr_journal::model_extras(&file, &options)
    } else { Vec::new() };
    crate::ocr_models::cli_ensure(&cfg, &extras)?;

    let fmt = OcrOutputFormat::from_name(&render)
        .ok_or_else(|| format!("unknown --render format: {render}"))?;
    if fmt.is_binary() && out_path.is_none() {
        return Err(format!("--render {render} produces binary output; pass --out <FILE>"));
    }

    // Structured / searchable formats (hOCR / ALTO / PDF) go through
    // CrispEmbed's `ocr_render`. Fail fast (before running OCR) when that
    // binding isn't wired yet — the renderer returns the actionable message.
    if fmt.needs_render_binding() && !crate::extractors::ocr_render::structured_render_available() {
        crate::extractors::ocr_render::render(&[], fmt, false)
            .map(|_| ())
            .map_err(|e| format!("{e:#}"))?;
        return Ok(()); // unreachable: render(&[], structured) always errors here
    }

    // Plain text: the existing whole-file path (multi-page aware, punct applied).
    if fmt == OcrOutputFormat::Text {
        let doc = if let Some(dir) = page_journal.as_deref() {
            crate::extractors::ocr_journal::extract(&file, options, dir, out_path.as_deref())
        } else if stream_pages {
            crate::extractors::extract_text_from_path_streaming_pages(&file, options)
        } else {
            crate::extractors::extract_text_from_path_with_opts(&file, options)
        }.map_err(|e| format!("OCR failed: {e:#}"))?;
        if let Some(response) = batch_response {
            *response = Some(serde_json::json!({
                "engine": engine,
                "chars": doc.full_text.chars().count(),
                "text": doc.full_text,
            }));
            return Ok(());
        }
        if let Some(p) = &out_path {
            // The journal publishes with no-clobber while holding its lock.
            if page_journal.is_none() { write_ocr_output(p, doc.full_text.as_bytes())?; }
            return Ok(());
        }
        return match global_fmt {
            OutFormat::Json => {
                let payload = serde_json::json!({
                    "file": file.display().to_string(),
                    "engine": engine,
                    "render": render,
                    "chars": doc.full_text.chars().count(),
                    "text": doc.full_text,
                });
                println!("{}", serde_json::to_string_pretty(&payload).unwrap());
                Ok(())
            }
            OutFormat::Text => {
                print!("{}", doc.full_text);
                if !doc.full_text.ends_with('\n') {
                    println!();
                }
                Ok(())
            }
        };
    }

    // Structured / searchable: per-page region OCR → ocr_render. Multi-page
    // aware (PDF/TIFF → one RenderPage per page); reachable once
    // `structured_render_available()` is true. The data path is complete now.
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let pages = crate::extractors::ocr_render::render_pages_from_file(&file, &ext, &cfg)?;
    let mut bytes = crate::extractors::ocr_render::render(&pages, fmt, pdfa)
        .map_err(|e| format!("render failed: {e:#}"))?;
    // Stamp a private temporary document before publication. A failed stamp
    // must not replace the user's previous complete output with an intermediate.
    if let Some(text) = stamp.as_ref().filter(|text| !text.is_empty() && fmt == OcrOutputFormat::Pdf) {
        let staging = tempfile::tempdir().map_err(|e| format!("Stage PDF stamp: {e}"))?;
        let staged = staging.path().join("stamped.pdf");
        std::fs::write(&staged, &bytes).map_err(|e| format!("Stage rendered PDF: {e}"))?;
        let config = crate::pdf_ops::WatermarkConfig {
            text: text.clone(), font_size: 10.0, angle: 0.0, opacity: 0.5, color: [0.3, 0.3, 0.3],
        };
        crate::pdf_ops::add_watermark(&staged, &config, None, &staged)?;
        bytes = std::fs::read(&staged).map_err(|e| format!("Read stamped PDF: {e}"))?;
        crate::app_log("info", "OCR PDF stamp applied before publication.".into());
    }
    match &out_path {
        Some(p) => write_ocr_output(p, &bytes)?,
        None if fmt.is_binary() => {
            return Err(format!(
                "--render {render} produces binary output; pass --out <FILE>"
            ))
        }
        None => {
            print!("{}", String::from_utf8_lossy(&bytes));
        }
    }
    Ok(())
}

fn write_ocr_output(path: &std::path::Path, bytes: &[u8]) -> Result<(), String> {
    let operation = crate::operation_log::OperationLog::start("ocr.publish", serde_json::json!({"surface":"cli","bytes":bytes.len()}));
    let result = (|| {
        let target = if path.is_absolute() { path.to_owned() }
            else { std::env::current_dir().map_err(|e| e.to_string())?.join(path) };
        operation.step("staging", serde_json::json!({"bytes":bytes.len()}));
        crate::ocr_atomic_output::atomic_write(&target, bytes, true)
    })();
    match &result {
        Ok(()) => operation.succeed(serde_json::json!({"bytes":bytes.len()})),
        Err(_) => operation.fail("publication_failed"),
    }
    result
}

/// Key-information extraction: OCR a document, then run zero-shot NER for the
/// requested field labels → `(label, value, score)`. Reuses the persisted NER
/// model + the OCR pipeline; the same labels under Settings → NER also tag docs
/// at ingest so fields are searchable.
fn cmd_kie(
    out: OutFormat,
    file: PathBuf,
    labels: Vec<String>,
    threshold: f32,
    lilt: bool,
    lilt_model: Option<String>,
    data_dir: Option<PathBuf>,
    ocr_config: Option<PathBuf>,
) -> Result<(), String> {
    if !file.exists() {
        return Err(format!("file not found: {}", file.display()));
    }

    let data_dir = resolve_data_dir(data_dir)?;
    let options = ocr_options::load(&data_dir, ocr_config.as_deref())?;
    // Layout-aware path: its native OCR contract is validated explicitly.
    let fields: Vec<(String, String, f32)> = if lilt || lilt_model.is_some() {
        let (ocr_config, warnings) = crate::extractors::ocr_policy::resolve_lilt_config(&options)?;
        for warning in warnings { crate::app_log("warn", warning); }
        let mut extras = Vec::new();
        if lilt_model.is_none() { extras.push("kie".to_owned()); }
        crate::ocr_models::cli_ensure(&ocr_config, &extras)?;
        crate::extractors::ocr_crispembed::kie_extract_lilt_with_config(
            &file,
            &labels,
            threshold,
            lilt_model.as_deref(),
            &ocr_config,
        )
        .map_err(|e| format!("LiLT KIE failed: {e:#}"))?
    } else {
        // Flat-text GLiNER path: OCR → NER over the extracted text.
        let cfg = crate::index::config_persist::load(&data_dir);
        let cache_dir = crate::index::resolve_model_cache_dir(&cfg, &data_dir);
        let model = cfg.ner_model.unwrap_or_default();
        let (ocr_cfg, _) = crate::extractors::ocr_policy::resolve_extraction_config(&options)?;
        crate::ocr_models::cli_ensure(&ocr_cfg, &[])?;
        let doc = crate::extractors::extract_text_from_path_with_opts(&file, options)
            .map_err(|e| format!("extract failed: {e:#}"))?;
        if doc.full_text.trim().is_empty() {
            return Err("no text extracted from document".into());
        }
        let handle = crate::index::ner::NerHandle::new(
            model, labels, threshold, 0, 200_000, cache_dir,
        );
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|e| format!("tokio runtime: {e}"))?;
        rt.block_on(handle.extract_fields(&doc.full_text))
    };

    match out {
        OutFormat::Json => {
            let arr: Vec<_> = fields
                .iter()
                .map(|(l, v, s)| serde_json::json!({"label": l, "value": v, "score": s}))
                .collect();
            let payload = serde_json::json!({
                "file": file.display().to_string(),
                "n_fields": fields.len(),
                "fields": arr,
            });
            println!("{}", serde_json::to_string_pretty(&payload).unwrap());
        }
        OutFormat::Text => {
            for (l, v, s) in &fields {
                println!("{l}\t{v}\t{s:.3}");
            }
        }
    }
    Ok(())
}

/// `crispsorter models pull|plan <engine>`: progress on stderr, the final
/// plan on stdout (JSON by default).
fn cmd_models(out: OutFormat, cmd: ModelsCmd) -> Result<(), String> {
    let plan = match cmd {
        ModelsCmd::Pull { engine, language, extras } => crate::ocr_models::cli_pull(&engine, language.as_deref(), &extras)?,
        ModelsCmd::Plan { engine, language, extras } => {
            let (config, _) = crate::extractors::ocr_policy::recognition_config(
                crate::extractors::OcrPipelineConfig { enabled: true, ..Default::default() }, Some(engine.as_str()), language.as_deref())?;
            crate::ocr_models::plan(&config, &extras)
        }
    };
    match out {
        OutFormat::Json => println!("{}", serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())?),
        OutFormat::Text => print!("{}", crate::ocr_models::describe_plan(&plan)),
    }
    Ok(())
}

/// Recognize a mathematical formula in an image and print LaTeX.
fn cmd_math_ocr(file: PathBuf, model: Option<String>) -> Result<(), String> {
    if !file.exists() {
        return Err(format!("file not found: {}", file.display()));
    }
    if model.is_none() {
        crate::ocr_models::cli_ensure_extras(&["math".to_owned()])?;
    }
    let result = if let Some(ref m) = model {
        crate::extractors::math_ocr::recognize_formula_with_model(&file, m)
    } else {
        crate::extractors::math_ocr::recognize_formula(&file)
    };
    match result {
        Ok(Some(latex)) => {
            println!("{}", latex);
            Ok(())
        }
        Ok(None) => {
            eprintln!("no formula recognized");
            Ok(())
        }
        Err(e) => Err(format!("math OCR failed: {e:#}")),
    }
}

/// Parse a table image into HTML (or report its grid dimensions).
fn cmd_table(
    out: OutFormat,
    file: PathBuf,
    ocr_model: Option<String>,
    grid: bool,
    out_path: Option<PathBuf>,
    data_dir: Option<PathBuf>,
    ocr_config: Option<PathBuf>,
) -> Result<(), String> {
    if !file.exists() {
        return Err(format!("file not found: {}", file.display()));
    }
    let data_dir = resolve_data_dir(data_dir)?;
    let options = ocr_options::load(&data_dir, ocr_config.as_deref())?;
    let (config, warnings) = if grid { crate::extractors::ocr_policy::resolve_extraction_config(&options)? }
        else { crate::extractors::ocr_policy::resolve_table_config(&options)? };
    for warning in warnings { crate::app_log("warn", warning); }
    if !grid { crate::ocr_models::cli_ensure(&config, &[])?; }
    if grid {
        let (rows, cols) = crate::extractors::ocr_crispembed::table_grid_with_config(&file, &config)
            .map_err(|e| format!("grid detection failed: {e:#}"))?;
        match out {
            OutFormat::Json => println!(
                "{}",
                serde_json::json!({"file": file.display().to_string(), "rows": rows, "cols": cols})
            ),
            OutFormat::Text => println!("{rows}x{cols}"),
        }
        return Ok(());
    }
    let (_, _, html) = crate::extractors::ocr_crispembed::table_extract_with_config(
        &file, ocr_model.as_deref(), &config,
    )
        .map_err(|e| format!("table parse failed: {e:#}"))?;
    if let Some(p) = &out_path {
        write_ocr_output(p, html.as_bytes())?;
    } else {
        match out {
            OutFormat::Json => println!(
                "{}",
                serde_json::json!({"file": file.display().to_string(), "html": html})
            ),
            OutFormat::Text => println!("{html}"),
        }
    }
    Ok(())
}


fn cmd_zone(
    out: OutFormat,
    file: PathBuf,
    template_name: String,
    data_dir: Option<PathBuf>,
    ocr_config: Option<PathBuf>,
) -> Result<(), String> {
    if !file.exists() {
        return Err(format!("file not found: {}", file.display()));
    }
    let data_dir = resolve_data_dir(data_dir)?;
    let store = crate::index::templates::TemplateStore::open_or_create(&data_dir)
        .map_err(|e| format!("opening template store: {e}"))?;
    let template = store.get_template_by_name(&template_name)
        .map_err(|e| format!("looking up template: {e}"))?
        .ok_or_else(|| format!("template '{}' not found", template_name))?;

    let options = ocr_options::load(&data_dir, ocr_config.as_deref())?;
    let (zone_cfg, _) = crate::extractors::ocr_policy::resolve_extraction_config(&options)?;
    crate::ocr_models::cli_ensure(&zone_cfg, &[])?;
    let results = crate::index::zone_ocr::extract_zones_with_opts(&file, &template, &options)
        .map_err(|e| format!("zone extraction: {e:#}"))?;

    match out {
        OutFormat::Json => println!("{}", serde_json::to_string_pretty(&results).unwrap_or_default()),
        OutFormat::Text => {
            if results.is_empty() {
                println!("No zones in template '{}'.", template_name);
            } else {
                for r in &results {
                    let text = r.text.trim();
                    if text.is_empty() {
                        println!("  {}: (empty)", r.label);
                    } else {
                        println!("  {}: {}", r.label, text);
                    }
                }
            }
        }
    }
    Ok(())
}

// ── version + doctor ────────────────────────────────────────────────────────

fn cmd_version(out: OutFormat) -> Result<(), String> {
    let v = env!("CARGO_PKG_VERSION");
    match out {
        OutFormat::Json => {
            let payload = serde_json::json!({
                "name": "crispsorter",
                "version": v,
                "target": std::env::consts::OS,
                "arch": std::env::consts::ARCH,
            });
            println!("{}", payload);
        }
        OutFormat::Text => {
            println!("crispsorter {v} ({}/{})", std::env::consts::OS, std::env::consts::ARCH);
        }
    }
    Ok(())
}

fn cmd_doctor(out: OutFormat) -> Result<(), String> {
    let tesseract = crate::extractors::ocr::is_tesseract_installed();
    let ocrs_models = crate::extractors::ocr_ocrs::is_ocrs_available();
    let paddle_ocr = crate::extractors::ocr_paddle::is_paddle_ocr_available();
    let pdf_extract_ok = true;
    let fuse_compiled = cfg!(feature = "fuse");
    let fuse_runtime_available = fuse_compiled && fuse_runtime_available();
    // Check if the default embedder model (BGE-M3) is already cached.
    let model_cache = std::env::var_os("HOME")
        .map(|h| std::path::PathBuf::from(h).join("Library/Application Support/com.crispstrobe.crispsorter/models"))
        .unwrap_or_default();
    let embedder_cached = model_cache.exists() &&
        std::fs::read_dir(&model_cache).map(|d| d.count() > 0).unwrap_or(false);
    let lance_dir = std::env::var_os("HOME").map(|h| {
        std::path::PathBuf::from(h)
            .join("Library/Application Support/com.crispstrobe.crispsorter/lance")
    });
    match out {
        OutFormat::Json => {
            let payload = serde_json::json!({
                "tesseract_installed": tesseract,
                "ocrs_models_available": ocrs_models,
                "paddle_ocr_available": paddle_ocr,
                "pdf_extract_compiled_in": pdf_extract_ok,
                "fuse_compiled": fuse_compiled,
                "fuse_runtime_available": fuse_runtime_available,
                "embedder_model_cached": embedder_cached,
                "lance_dir_exists": lance_dir
                    .as_ref()
                    .map(|p| p.exists())
                    .unwrap_or(false),
                "lance_dir": lance_dir.as_ref().map(|p| p.display().to_string()),
                "gpu_runtime": crate::gpu_runtime::report(),
            });
            println!("{}", payload);
        }
        OutFormat::Text => {
            println!("OCR Tesseract installed:          {}", yn(tesseract));
            println!("OCR ocrs models present:          {}", yn(ocrs_models));
            println!("OCR PaddleOCR compiled:           {}", yn(paddle_ocr));
            println!("PDF extractor (pdf-extract):      {}", yn(pdf_extract_ok));
            println!("FUSE support compiled:            {}", yn(fuse_compiled));
            println!("FUSE runtime available:           {}", yn(fuse_runtime_available));
            println!("Embedder model cached:            {}", yn(embedder_cached));
            if let Some(p) = lance_dir {
                println!("Lance dir: {} ({})", p.display(), if p.exists() { "exists" } else { "absent" });
            }
        }
    }
    Ok(())
}

fn yn(b: bool) -> &'static str { if b { "✓" } else { "✗" } }

fn cmd_runtime(out: OutFormat, cmd: RuntimeCmd) -> Result<(), String> {
    use crate::gpu_runtime as rt;
    let print = |value: serde_json::Value, text: &dyn Fn(&serde_json::Value)| match out {
        OutFormat::Json => println!("{value}"),
        OutFormat::Text => text(&value),
    };
    match cmd {
        RuntimeCmd::Status { memory } => {
            let status = rt::status_json(memory);
            print(status, &|v| {
                if let Some(report) = rt::report() {
                    println!("{}", report.summary());
                }
                let pack = &v["cuda_pack"];
                println!("CUDA pack available for {}: {}", v["platform"].as_str().unwrap_or("?"), yn(pack["available"].as_bool() == Some(true)));
                println!("CUDA pack installed:              {}", yn(pack["installed"].as_bool() == Some(true)));
                if let Some(e) = pack["installed_error"].as_str() { println!("  problem: {e}"); }
                for gpu in v["nvidia"]["gpus"].as_array().into_iter().flatten() {
                    println!("NVIDIA: {} (driver {})", gpu["name"].as_str().unwrap_or("?"), gpu["driver_version"].as_str().unwrap_or("?"));
                }
                if v["restart_required"].as_bool() == Some(true) { println!("Restart required for changes to take effect."); }
            });
        }
        RuntimeCmd::Install { pack: _, from } => {
            let mut last = 0u64;
            let installed = rt::install_cuda(from.as_deref(), |done, total| {
                if done == total || done.saturating_sub(last) >= 16 << 20 {
                    last = done;
                    eprintln!("[runtime] {:.1}/{:.1} MB", done as f64 / 1e6, total as f64 / 1e6);
                }
            })?;
            print(serde_json::json!({"installed": installed, "restart_required": true}), &|_| {
                println!("CUDA pack {} installed in {}; restart CrispSorter to use it.", installed.release, rt::root_dir().display());
            });
        }
        RuntimeCmd::Remove { pack: _ } => {
            let now = rt::pack::remove(&rt::root_dir(), rt::CUDA)?;
            print(serde_json::json!({"removed": true, "immediate": now}), &|_| {
                println!("{}", if now { "CUDA pack removed." } else { "CUDA pack is in use; it will be removed at the next start." });
            });
        }
        RuntimeCmd::Verify { pack: _ } => {
            let manifest = rt::pack::check_installed(&rt::root_dir(), rt::CUDA, rt::lock::runtime_ggml_commit(), true)?;
            print(serde_json::json!({"verified": true, "pack": manifest}), &|_| println!("CUDA pack verified: every file matches its pinned SHA-256."));
        }
        RuntimeCmd::Prefer { device } => {
            let pref = rt::DevicePreference::parse(&device).ok_or("unknown device preference")?;
            rt::save_preference(pref)?;
            print(serde_json::json!({"preference": pref}), &|_| println!("Device preference set to {} (next start).", pref.as_str()));
        }
    }
    Ok(())
}

/// Check the host-side prerequisites for a FUSE mount without trying to
/// mount anything.  This keeps `doctor` useful in packaged builds where the
/// optional Rust feature may be present but macFUSE/fuse3 is not installed.
fn fuse_runtime_available() -> bool {
    #[cfg(all(feature = "sidecars", target_os = "linux"))]
    {
        return std::path::Path::new("/dev/fuse").exists()
            && std::process::Command::new("fusermount3").arg("--version").output().is_ok();
    }
    // Without `sidecars` the answer is false even where /dev/fuse exists:
    // mounting needs `fusermount3`, and a build that cannot run it cannot
    // mount. Reporting "available" would send `doctor` readers down a path
    // that always fails at the last step.
    #[cfg(all(not(feature = "sidecars"), target_os = "linux"))]
    {
        return false;
    }
    #[cfg(target_os = "macos")]
    {
        return std::path::Path::new("/Library/Filesystems/macfuse.fs").exists()
            || std::path::Path::new("/Library/Filesystems/fuse-t.fs").exists();
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        false
    }
}

// ── catalog ────────────────────────────────────────────────────────────────

fn cmd_catalog_scan(
    out: OutFormat,
    folder: PathBuf,
    out_path: Option<PathBuf>,
    hash: Option<String>,
    max_size: Option<u64>,
    allow_partial: bool,
    follow_symlinks: bool,
) -> Result<(), String> {
    let opts = crate::catalog::scan::ScanOptions {
        hash: hash.as_deref().map(str::parse::<crate::catalog::scan::HashAlgo>).transpose()?,
        max_size_bytes: max_size,
        follow_symlinks,
    };
    eprintln!("scanning {}…", folder.display());
    let report = crate::catalog::scan::scan_dir_with_report(&folder, opts).map_err(|e| e.to_string())?;
    if let Err(error) = report.require_complete() {
        if !allow_partial { return Err(error.to_string()); }
        eprintln!("warning: {error}; CAF does not store these diagnostics; retain the JSON report");
    }
    let idx = &report.index;
    let out_caf = out_path.unwrap_or_else(|| {
        let leaf = folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "catalog".into());
        PathBuf::from(format!("{leaf}.caf"))
    });
    crate::catalog::caf::write_file(&out_caf, idx, crate::catalog::caf::unix_now())
        .map_err(|e| e.to_string())?;
    match out {
        OutFormat::Json => {
            let payload = serde_json::json!({
                "scanned_folder": folder.display().to_string(),
                "out": out_caf.display().to_string(),
                "files": idx.len(),
                "total_size_bytes": idx.total_size(),
                "complete": report.is_complete(),
                "issue_count": report.issue_count(),
                "issues": report.issues,
                "suppressed_issues": report.suppressed_issues,
                "skipped_symlinks": report.skipped_symlinks,
                "skipped_special_entries": report.skipped_special_entries,
                "excluded_by_size": report.excluded_by_size,
            });
            println!("{}", payload);
        }
        OutFormat::Text => {
            println!("scanned {} files ({} bytes total) → {}",
                     idx.len(), idx.total_size(), out_caf.display());
        }
    }
    Ok(())
}

fn cmd_catalog_info(out: OutFormat, path: PathBuf) -> Result<(), String> {
    let meta = crate::catalog::caf::read_metadata(&path).map_err(|e| e.to_string())?;
    match out {
        OutFormat::Json => {
            let payload = serde_json::json!({
                "path": path.display().to_string(),
                "version": meta.version,
                "device": meta.device,
                "volume": meta.volume,
                "alias": meta.alias,
                "serial": meta.serial,
                "comment": meta.comment,
                "date_unix": meta.date,
                "file_count": meta.file_count,
                "total_size_bytes": meta.total_size,
                "archive_flag": meta.archive,
                "freesize": meta.freesize,
            });
            println!("{}", payload);
        }
        OutFormat::Text => {
            println!("path:        {}", path.display());
            println!("version:     v{}", meta.version);
            println!("device:      {}", meta.device);
            println!("volume:      {}", meta.volume);
            println!("alias:       {}", meta.alias);
            println!("comment:     {}", meta.comment);
            println!("file_count:  {}", meta.file_count);
            println!("total_size:  {} bytes", meta.total_size);
            let date = chrono_like(meta.date);
            println!("created:     {date}");
        }
    }
    Ok(())
}

fn cmd_catalog_browse(
    out: OutFormat,
    path: PathBuf,
    filter: Option<String>,
    limit: usize,
) -> Result<(), String> {
    let idx = crate::catalog::caf::read_file(&path).map_err(|e| e.to_string())?;
    let q = filter.as_deref().map(|s| s.to_lowercase());
    let mut shown = 0usize;
    for entry in &idx.all_files {
        if shown >= limit {
            break;
        }
        if let Some(q) = &q {
            if !entry.path.to_string_lossy().to_lowercase().contains(q) {
                continue;
            }
        }
        match out {
            OutFormat::Json => {
                let payload = serde_json::json!({
                    "path": entry.path.display().to_string(),
                    "size": entry.size,
                    "mtime_unix": entry.mtime,
                    "hash": entry.hash,
                });
                println!("{}", payload);
            }
            OutFormat::Text => {
                println!(
                    "{:>10}  {}  {}",
                    entry.size,
                    chrono_like(entry.mtime),
                    entry.path.display()
                );
            }
        }
        shown += 1;
    }
    eprintln!(
        "{} entries total, {} shown{}",
        idx.len(),
        shown,
        if filter.is_some() { " (after filter)" } else { "" }
    );
    Ok(())
}

fn cmd_catalog_find_dupes(
    out: OutFormat,
    source: String,
    destinations: Vec<String>,
    strategy: String,
) -> Result<(), String> {
    use crate::catalog::dedup::{find_duplicates, DedupOptions, MatchStrategy};
    use crate::catalog::scan::HashAlgo;
    let strat = match strategy.to_ascii_lowercase().as_str() {
        "" | "name-and-size" => MatchStrategy::NameAndSize,
        "hash:md5" | "md5" => MatchStrategy::Hash(HashAlgo::Md5),
        "hash:sha1" | "sha1" => MatchStrategy::Hash(HashAlgo::Sha1),
        "hash:sha256" | "sha256" => MatchStrategy::Hash(HashAlgo::Sha256),
        other => return Err(format!("unknown strategy `{other}`")),
    };
    let src_idx = load_or_scan(&source)?;
    let mut total_matches = 0usize;
    for dest in destinations {
        let dst_idx = load_or_scan(&dest)?;
        let opts = DedupOptions { strategy: strat };
        let matches = find_duplicates(&src_idx, &dst_idx, &opts);
        for m in &matches {
            match out {
                OutFormat::Json => {
                    let payload = serde_json::json!({
                        "source": m.source.path.display().to_string(),
                        "destinations": m.destinations.iter()
                            .map(|d| d.path.display().to_string())
                            .collect::<Vec<_>>(),
                        "size": m.source.size,
                    });
                    println!("{}", payload);
                }
                OutFormat::Text => {
                    println!("{} ({} bytes)", m.source.path.display(), m.source.size);
                    for d in &m.destinations {
                        println!("    ↳ {}", d.path.display());
                    }
                }
            }
        }
        total_matches += matches.len();
    }
    eprintln!("found {total_matches} match(es)");
    Ok(())
}

// ── index ──────────────────────────────────────────────────────────────────

#[derive(Subcommand, Debug)]
enum IndexCmd {
    /// Show document and chunk counts.
    Stats,
    /// List indexed documents.
    List {
        /// Maximum rows to print.
        #[arg(long, default_value_t = 100)]
        limit: usize,
    },
    /// Full-text search with optional filters — BM25 over Tantivy
    /// without loading the embedder, then post-filtered against
    /// the LanceDB scalar columns.  Mirrors the cloud-backup
    /// `search.py` filter set (size range, date range, hash
    /// prefix, ext, …) plus CrispSorter-specific knobs (audio
    /// duration range, image camera make/model, source language,
    /// preferred-translation language).
    Search {
        /// Query string.  Empty/`*` lists rows matching only the
        /// filters (the BM25 stage is short-circuited).  Optional
        /// when `--image` is provided.
        #[arg(default_value = "")]
        query: String,
        /// Interpret prose literally, or use exact Boolean/phrase/proximity syntax.
        #[arg(long, default_value = "advanced", value_parser = ["advanced", "natural"])]
        query_intent: String,
        /// Maximum results.
        #[arg(long, default_value_t = 20)]
        limit: usize,
        /// Restrict to one or more file extensions.  Comma-separated;
        /// leading dots stripped, case-insensitive.  Multi-select
        /// via repeated flag or single-flag comma list.
        /// Example: `--ext pdf,docx,mp3`
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// SHA-256 prefix match against `source_hash`.  Cloud-backup
        /// parity: `--hash a1b2c3` finds rows whose hash starts
        /// with that hex.  Case-sensitive (SHA-256 hex is lowercase).
        #[arg(long)]
        hash: Option<String>,
        /// Folder-prefix match against `parent_dir` — scalar-indexed
        /// in LanceDB so it stays fast on large catalogs.
        #[arg(long, value_name = "PATH")]
        folder_prefix: Option<String>,
        /// Owner UUID filter.  Default `None` matches every owner.
        #[arg(long, value_name = "UUID")]
        owner: Option<String>,
        /// Source-language filter (ISO 639-1, e.g. `en` / `de`).
        #[arg(long)]
        lang: Option<String>,
        /// Show rows whose pre-translated `text_translated` column
        /// matches this language.  Independent of `--lang` (which
        /// targets the source language).  ISO 639-1.
        #[arg(long, value_name = "LANG")]
        translated_to: Option<String>,
        /// Year range filters (`year` column).
        #[arg(long)]
        year_min: Option<i32>,
        #[arg(long)]
        year_max: Option<i32>,
        /// File-size range — human-readable strings ("100MB", "1.5GB").
        /// Applied post-hoc against the `fs_size` field in each row's
        /// `metadata_json` (not a scalar column today; see PLAN.md
        /// for the promote-to-column follow-up).
        #[arg(long, value_name = "SIZE")]
        min_size: Option<String>,
        #[arg(long, value_name = "SIZE")]
        max_size: Option<String>,
        /// ISO-date range against the row's `fs_mtime` metadata blob.
        /// `--after 2024-01-01`, `--before 2025-06-01` — inclusive.
        /// Like size, post-hoc filter — fast enough at CLI scale
        /// (10⁴ rows) but a future scalar column lift would help.
        #[arg(long, value_name = "YYYY-MM-DD")]
        after: Option<String>,
        #[arg(long, value_name = "YYYY-MM-DD")]
        before: Option<String>,
        /// Audio duration range (seconds).  Scalar-indexed via the
        /// `audio_duration_seconds` column added by migration v101.
        #[arg(long)]
        audio_duration_min: Option<f64>,
        #[arg(long)]
        audio_duration_max: Option<f64>,
        /// Image camera filters — substring match against the EXIF
        /// columns added by migration v102.
        #[arg(long, value_name = "MAKE")]
        image_camera_make: Option<String>,
        #[arg(long, value_name = "MODEL")]
        image_camera_model: Option<String>,
        /// v106 — substring match against the `url` column.  Catches
        /// rows whose source URL contains this fragment (typically a
        /// domain, e.g. `--url-domain spiegel.de`).  Pre-v106 rows
        /// have NULL url and are excluded when this filter is active.
        #[arg(long, value_name = "DOMAIN")]
        url_domain: Option<String>,
        /// v107 — element-of match on the `tags` list (Arrow
        /// List<Utf8>).  `--tag pocket-import` returns only rows
        /// where the tag appears in the list.  Pre-v107 rows with
        /// no tags drop out.
        #[arg(long, value_name = "TAG")]
        tag: Option<String>,
        /// Stage AE — run ColBERT MaxSim re-ranking on the top-K
        /// candidates before any cross-encoder reranker fires.
        /// Only fires when the loaded embedder has a ColBERT head
        /// (BGE-M3 GGUF) and rows carry `multivec_packed` data
        /// (schema v105+).  Graceful no-op otherwise.
        #[arg(long)]
        colbert: bool,
        /// Search by image similarity instead of text.  Encodes the
        /// image via ViT + omni embeddings and ANN-searches the
        /// `embedding_vit` / `embedding_omni` columns.  Conflicts
        /// with the positional `query` argument — use one or the
        /// other.
        #[arg(long, value_name = "IMAGE")]
        image: Option<PathBuf>,
        /// Ranking mode.
        ///
        /// `keyword` (default) is BM25 over Tantivy and loads no model.
        /// `semantic` embeds the query and ANN-searches the vectors that
        /// ingest already wrote. `hybrid` runs both and merges them with
        /// RRF — the same ranking the GUI uses, and the one to reach for
        /// when a query's wording won't match the document's.
        ///
        /// The two model-backed modes load the embedder, so they need
        /// `--model` to match whatever `index ingest` used.
        #[arg(long, default_value = "keyword", value_parser = ["keyword", "semantic", "hybrid"])]
        mode: String,
        /// Embedder model for `--mode semantic|hybrid`. Must match the
        /// model the index was ingested with — a different one produces
        /// vectors in a different space (and, if it is a different width,
        /// is rejected outright).
        #[arg(long, default_value = "bge-m3")]
        model: String,
        /// Device for `--mode semantic|hybrid` inference.
        #[arg(long, default_value = "cpu")]
        device: String,
        /// Embedder backend for `--mode semantic|hybrid`. Must match how the
        /// index was ingested.
        #[arg(long, default_value = "auto")]
        backend: String,
        /// GGUF quantisation for `--mode semantic|hybrid`. Implies
        /// `--backend gguf`. Should match the ingest run: querying a Q8_0
        /// index with F32 vectors still works, but the two are not the same
        /// point in space, so recall suffers.
        #[arg(long, value_name = "QUANT")]
        quant: Option<String>,
    },
    /// Download the embedder model weights to the local cache.
    /// Run this once on a fresh install before the first `index ingest`.
    Init {
        /// Model to download. Default: bge-m3.
        #[arg(long, default_value = "bge-m3")]
        model: String,
        /// Device hint: cpu (default), cuda, mps, coreml.
        #[arg(long, default_value = "cpu")]
        device: String,
        /// Embedder backend: `onnx` (fastembed), `gguf` (CrispEmbed), or
        /// `auto` — which means gguf when `--quant` is given, else onnx.
        #[arg(long, default_value = "auto")]
        backend: String,
        /// GGUF quantisation to fetch: `q8_0` (recommended), `q4_k`, `f32`.
        /// Implies `--backend gguf`. Pre-fetching the same quant you will
        /// ingest with is the point of this verb.
        #[arg(long, value_name = "QUANT")]
        quant: Option<String>,
    },
    /// Extract and index files or folders. `--text-only` needs no model;
    /// otherwise the embedding model is loaded or downloaded on first use.
    Ingest {
        /// Files or directories to ingest (directories are walked recursively).
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Owner UUID. Default: nil (single-user install).
        #[arg(long)]
        owner_id: Option<String>,
        /// Follow symbolic links and junctions inside folders. Off by default:
        /// links can loop, leave the folder or index a file twice.
        #[arg(long)]
        follow_symlinks: bool,
        /// Extract and index full text without loading an embedding model.
        #[arg(long)]
        text_only: bool,
        /// Maximum documents per verified commit with --text-only.
        #[arg(long, default_value_t = 128, value_parser = clap::value_parser!(u16).range(1..=256))]
        text_batch_size: u16,
        /// Concurrent file preparation jobs for text-only indexing without OCR.
        #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u8).range(1..=8))]
        prepare_jobs: u8,
        /// Concurrent SHA-256 reads under the writer lease. Use 1 for serial verification.
        #[arg(long, default_value_t = crate::index::ingest::IngestConfig::default().source_verify_jobs, value_parser = clap::value_parser!(u8).range(1..=4))]
        source_verify_jobs: u8,
        /// How the writer proves each file unchanged before committing it.
        /// `identity` compares the size, timestamps and file ID recorded
        /// while reading and re-hashes only on a difference; `full`
        /// re-hashes every file under the writer lease.
        #[arg(long, default_value = "identity", value_parser = ["identity", "full"])]
        source_verify: String,
        /// Embedder model. Default: bge-m3.
        #[arg(long, default_value = "bge-m3")]
        model: String,
        /// Device for inference. Default: cpu.
        #[arg(long, default_value = "cpu")]
        device: String,
        /// OCR pages whose text layer is empty or near-empty, and image
        /// files. Off by default because OCR is CPU-heavy — but without it
        /// a folder of scanned PDFs ingests as empty documents that no
        /// query can ever match.
        #[arg(long)]
        ocr: bool,
        /// With `--ocr`: a PDF with fewer than this many extracted
        /// characters is treated as a scan and sent to OCR.
        #[arg(long, default_value_t = 50, value_name = "N")]
        ocr_min_chars: usize,
        /// How far the office/e-book converter reaches. `auto` (default)
        /// gives it only the formats no other extractor covers —
        /// PowerPoint, spreadsheets, OpenDocument, RTF, legacy
        /// `.doc`. `prefer` also puts it ahead of the native PDF, DOCX and
        /// CSV extractors, trading their OCR ladder and heading inference
        /// for Markdown structure. `never` pins the pre-anydoc behaviour.
        /// Requires the `anydoc` feature; inert without it.
        #[arg(long, default_value = "auto", value_parser = ["auto", "prefer", "never"])]
        anydoc: String,
        /// Skip files larger than this (human-readable, e.g. "200MB").
        /// Whole-file reads happen before extraction, so one huge file
        /// can otherwise stall a folder walk. Default: no limit.
        #[arg(long, value_name = "SIZE")]
        max_file_size: Option<String>,
        /// Ingest only these extensions (comma-separated, leading dots
        /// optional). Default: every file the walk finds.
        #[arg(long, value_delimiter = ',')]
        ext: Vec<String>,
        /// Per-file extraction timeout in seconds. Matches the background
        /// ingest worker's default. 0 disables it. Without a bound, one
        /// pathological PDF stalls the whole folder walk indefinitely.
        #[arg(long, default_value_t = 300, value_name = "SECS")]
        timeout: u64,
        /// Embedder backend: `onnx` (fastembed), `gguf` (CrispEmbed), or
        /// `auto` — which means gguf when `--quant` is given, else onnx.
        #[arg(long, default_value = "auto")]
        backend: String,
        /// GGUF quantisation: `q8_0` (recommended), `q4_k`, or `f32`.
        /// Implies `--backend gguf`.
        #[arg(long, value_name = "QUANT")]
        quant: Option<String>,
    },
    /// Delete a document by doc_id.
    Delete {
        /// Document ID (UUID).
        doc_id: String,
    },
    /// List documents whose extraction failed (have an extraction_failure blob).
    ListFailed {
        /// Show only retryable failures (timeout / other).
        #[arg(long)]
        retryable_only: bool,
    },
    /// Clear extraction_failure for all retryable rows (timeout / other) so the
    /// background ingest worker re-attempts them on the next run.
    RetryFailed {
        /// Print what would be retried without making changes.
        #[arg(long)]
        dry_run: bool,
    },
    /// Permanently mark all timeout/other failure rows as "other-permanent" so
    /// the background worker skips them in future runs without retrying.
    /// Use when you want to suppress noisy retries (e.g. very large files
    /// that always time out) without deleting the L2 metadata row.
    SkipFailed {
        /// Print which rows would be marked without making changes.
        #[arg(long)]
        dry_run: bool,
    },
    /// Export a volume (or full index snapshot) to a portable .cidx archive.
    ExportCidx {
        /// Output directory (created if absent). Conventionally ends in `.cidx`.
        dest: PathBuf,
        /// Export only rows for this volume_id. Omit for a full snapshot.
        #[arg(long)]
        volume_id: Option<String>,
        /// Include embedding vectors (large — disabled by default).
        #[arg(long)]
        include_embeddings: bool,
        /// Build a Tantivy FTS index at dest/fts/ for offline full-text search.
        /// Implies exporting full_text + headings_text columns.
        #[arg(long)]
        include_fts: bool,
    },
    /// Show stats for a .cidx archive (docs, chunks).
    InspectCidx {
        /// Path to the .cidx directory.
        path: PathBuf,
    },
    /// Import file metadata from a cloud-backup manifest SQLite as L1 rows.
    /// Reads source_files table: original paths, sizes, mtimes, hashes.
    IngestCbManifest {
        /// Path to the cloud-backup manifest SQLite database.
        manifest_db: PathBuf,
        /// Owner UUID (defaults to nil UUID for single-user installs).
        #[arg(long)]
        owner_id: Option<String>,
    },
    /// P13.7 Step 8a — promote a single L1/L2 row to L3 (re-extract).
    /// Auto-routes by extension: audio/video → `index_audio_promote_l3`,
    /// images → `index_image_promote_l3`.  Mirrors the "Transcribe" /
    /// "Re-OCR" actions in the GUI search-result view.
    PromoteL3 {
        /// Document ID (UUID or sha256) — printed by `index list`
        /// or `index search`.
        doc_id: String,
    },
    /// P13.7 Stage P — strip heavy columns from old rows, then evict
    /// the oldest rows entirely until the lance dir is ≤ max_size.
    /// Reports bytes reclaimed.
    Purge {
        /// Target on-disk cap in bytes.  Supports SI suffixes:
        /// `5G` = 5 × 10^9, `500M` = 500 × 10^6.
        #[arg(long = "max-size", value_name = "BYTES")]
        max_size: String,
        /// Dry-run: print what would be stripped/deleted without
        /// actually modifying the index.
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },
    /// Stage U — walk a directory, hash every file, write L1-only rows
    /// (no extraction), and enqueue each file for upload to the VPS
    /// if cloud-backup push is configured.  Equivalent to setting
    /// `local_extraction_enabled = false` in Settings for one scan.
    L1Only {
        /// Root path to scan (recursively).
        path: PathBuf,
        /// Follow symbolic links and junctions inside folders (off by default).
        #[arg(long)]
        follow_symlinks: bool,
        /// Owner UUID to stamp on every row.
        #[arg(long, default_value = "")]
        owner_id: String,
    },
    /// Find documents sharing the same source URL (cross-corpus dedup).
    /// Detects when the same article was ingested from multiple sources
    /// (e.g. wallabag import + manual folder).
    UrlDuplicates {
        /// Maximum duplicate groups to show.
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Cluster documents by embedding similarity (K-means).
    Cluster {
        /// Number of clusters.
        #[arg(long, default_value_t = 5)]
        k: usize,
    },
    /// List the most common tags in the index as a faceted count.
    TagFacets {
        /// Maximum tags to return.
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// Mount a .cidx offline archive and print its stats.
    MountCidx {
        /// Path to the .cidx directory.
        path: PathBuf,
    },
    /// Search a .cidx archive (mounts, searches, unmounts).
    SearchCidx {
        /// Path to the .cidx directory.
        path: PathBuf,
        /// Query text.
        query: String,
        /// Maximum results.
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// List available embedder models from the CrispEmbed registry.
    ListModels,
    /// Show version history for a document.
    Versions {
        /// Document ID or file path.
        #[arg(long)]
        doc_id: Option<String>,
        #[arg(long)]
        path: Option<String>,
    },
    /// Query the audit trail.
    AuditLog {
        /// Filter by action type (search, open, delete, ingest, export).
        #[arg(long)]
        action: Option<String>,
        /// Filter by document ID.
        #[arg(long)]
        doc_id: Option<String>,
        #[arg(long, default_value_t = 50)]
        limit: usize,
    },
    /// List retention policy rules.
    RetentionRules,
    /// Add a retention policy rule.
    RetentionAdd {
        #[arg(long)]
        name: String,
        /// "folder" or "tag"
        #[arg(long, default_value = "folder")]
        match_type: String,
        #[arg(long)]
        match_value: String,
        #[arg(long)]
        archive_after_days: Option<i64>,
        #[arg(long)]
        delete_after_days: Option<i64>,
    },
    /// Compare two documents by their doc_ids.
    Compare {
        #[arg(long)]
        doc_id_a: String,
        #[arg(long)]
        doc_id_b: String,
    },
    /// Build the entity co-occurrence knowledge graph.
    EntityGraph {
        #[arg(long, default_value_t = 2)]
        min_cooccurrence: usize,
        #[arg(long, default_value_t = 100)]
        max_nodes: usize,
    },
    /// Fetch and parse an RSS/Atom feed.
    Feed {
        /// Feed URL to fetch and parse.
        url: String,
    },
    /// Export a document's text to DOCX or HTML.
    Export {
        /// Document ID to export.
        doc_id: String,
        /// Output kind: docx or html.
        ///
        /// Named `--to` for the same reason as `number --style`.
        #[arg(long, default_value = "html")]
        to: String,
        #[arg(long)]
        out: std::path::PathBuf,
    },
}

impl IndexCmd {
    /// Whether this verb is allowed to bring the data dir into existence.
    ///
    /// `init` downloads the embedder into `<data_dir>/models`, and the two
    /// ingest verbs build the LanceDB table and the Tantivy index. All three
    /// are documented as the first thing a CLI-only install runs, so none of
    /// them can require the directory to already be there.
    fn creates_data_dir(&self) -> bool {
        matches!(
            self,
            IndexCmd::Init { .. } | IndexCmd::Ingest { .. } | IndexCmd::IngestCbManifest { .. }
        )
    }
}

/// Resolve an `--model` string to an [`EmbedderModel`].
///
/// Strict on purpose. `index ingest` used to fall back to BGE-M3 on an
/// unrecognised name, which meant a typo built a 1024-wide index that
/// silently disagreed with the model the user believed they had asked for
/// — and the mismatch only surfaced much later as bad search results.
fn parse_embedder_model(
    model: &str,
) -> Result<crate::index::embedder::EmbedderModel, String> {
    use crate::index::embedder::EmbedderModel;
    Ok(match model.to_ascii_lowercase().replace('-', "_").as_str() {
        "bge_m3" | "bgem3" => EmbedderModel::BgeM3,
        "multilingual_e5_small" => EmbedderModel::MultilingualE5Small,
        "multilingual_e5_base" => EmbedderModel::MultilingualE5Base,
        "multilingual_e5_large" => EmbedderModel::MultilingualE5Large,
        "bge_small_en_v1.5" | "bge_small_en" => EmbedderModel::BgeSmallEnV15,
        "bge_base_en_v1.5" | "bge_base_en" => EmbedderModel::BgeBaseEnV15,
        "bge_large_en_v1.5" | "bge_large_en" => EmbedderModel::BgeLargeEnV15,
        "nomic_embed_text_v1.5" | "nomic" => EmbedderModel::NomicEmbedTextV15,
        "all_minilm_l6_v2" | "minilm" => EmbedderModel::AllMiniLmL6V2,
        _ => {
            return Err(format!(
                "unknown model '{model}'. Try: bge-m3, multilingual-e5-small, \
                 multilingual-e5-base, multilingual-e5-large, bge-small-en-v1.5, \
                 bge-base-en-v1.5, bge-large-en-v1.5, nomic, minilm"
            ))
        }
    })
}

/// Walk `paths` into the list of files to ingest, applying the cheap filters.
///
/// Returns `(files, skipped)`. Split out of the ingest handler so it can run
/// *before* the embedder is constructed: loading that downloads the model on
/// first use, and none of the reasons this can refuse need a single vector.
///
/// The two refusals are deliberate. A path that does not exist is an error,
/// not a no-op — printing "skip (not found)" and exiting 0 is how a
/// disconnected network share reads as a successful index of nothing. And an
/// empty result after filtering is an error too, since it otherwise hides a
/// mistyped `--ext` or a `--max-file-size` that excluded the whole corpus.
/// Filtered-out files are *skips*, though: counting them as errors would make
/// a run that did exactly what was asked look broken.
fn collect_ingest_files(
    paths: &[PathBuf],
    ext_filter: &[String],
    max_bytes: Option<u64>,
    follow_symlinks: bool,
) -> Result<(Vec<PathBuf>, usize), String> {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut missing: Vec<&PathBuf> = Vec::new();
    for path in paths {
        if path.is_dir() {
            let walk = crate::fs_walk::collect_files(path, follow_symlinks);
            if walk.skipped_links > 0 {
                eprintln!("{} symbolic link(s) not followed in {} (use --follow-symlinks)", walk.skipped_links, path.display());
            }
            if walk.unreadable > 0 {
                eprintln!("warning: {} entr(ies) in {} could not be read", walk.unreadable, path.display());
            }
            files.extend(walk.files);
        } else if path.exists() {
            files.push(path.clone());
        } else {
            eprintln!("skip (not found): {}", path.display());
            missing.push(path);
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "not found: {} — nothing was indexed. \
             If this is a network share, check it is still connected.",
            missing
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }

    let mut skipped = 0usize;
    files.retain(|p| {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // Office lock files (`~$foo.docx`) are 162-byte owner stubs, not
        // documents. They sit next to any file open in Word.
        if name.starts_with("~$") {
            skipped += 1;
            return false;
        }
        if !ext_filter.is_empty() {
            let e = p
                .extension()
                .and_then(|e| e.to_str())
                .map(|s| s.to_ascii_lowercase())
                .unwrap_or_default();
            if !ext_filter.contains(&e) {
                skipped += 1;
                return false;
            }
        }
        if let Some(max) = max_bytes {
            if let Ok(m) = p.metadata() {
                if m.len() > max {
                    eprintln!(
                        "skip (larger than --max-file-size): {} ({} bytes)",
                        p.display(),
                        m.len()
                    );
                    skipped += 1;
                    return false;
                }
            }
        }
        true
    });
    if skipped > 0 {
        eprintln!("{skipped} file(s) skipped by filters");
    }

    if files.is_empty() {
        return Err(format!(
            "no files to ingest under {} — {}",
            paths
                .iter()
                .map(|p| p.display().to_string())
                .collect::<Vec<_>>()
                .join(", "),
            if skipped > 0 {
                format!("all {skipped} candidate(s) were excluded by --ext / --max-file-size")
            } else {
                "the path holds no files".to_string()
            }
        ));
    }
    Ok((files, skipped))
}

/// Resolve `--backend` + `--quant` onto an [`EmbedderConfig`].
///
/// `--quant` only means anything on the GGUF backend (the ONNX weights are
/// not quantised), so asking for one implies `--backend gguf` rather than
/// being silently ignored — a silently-ignored quant is how you end up
/// believing you embedded with a 126 MiB Q8_0 when you actually pulled the
/// 455 MiB F32.
fn apply_embedder_backend(
    cfg: crate::index::embedder::EmbedderConfig,
    backend: &str,
    quant: Option<&str>,
) -> Result<crate::index::embedder::EmbedderConfig, String> {
    use crate::index::embedder::{EmbedderBackend, GgufQuant};

    let quant = match quant {
        Some(q) => Some(GgufQuant::parse(q).ok_or_else(|| {
            format!("unknown --quant '{q}'. Try: f32, q8_0, q4_k")
        })?),
        None => None,
    };
    let backend = match backend.trim().to_ascii_lowercase().as_str() {
        "onnx" | "fastembed" => EmbedderBackend::Onnx,
        "gguf" | "crispembed" => EmbedderBackend::Gguf,
        "auto" => {
            if quant.is_some() {
                EmbedderBackend::Gguf
            } else {
                EmbedderBackend::Onnx
            }
        }
        other => return Err(format!("unknown --backend '{other}'. Try: auto, onnx, gguf")),
    };
    if quant.is_some() && backend != EmbedderBackend::Gguf {
        return Err(
            "--quant applies to the GGUF backend only; drop it or pass --backend gguf".into(),
        );
    }
    if backend == EmbedderBackend::Gguf && !cfg!(feature = "crispembed") {
        return Err(
            "--backend gguf needs this binary built with `--features crispembed`; \
             this one was not, so it can only use the ONNX weights"
                .into(),
        );
    }
    let mut cfg = cfg.with_gguf_quant(quant);
    cfg.backend = backend;
    Ok(cfg)
}

/// Resolve a `--device` string to an [`EmbedderDevice`].
///
/// Unlike the model, an unrecognised device falls back to CPU: every device
/// produces the same vectors, so the worst case is "slower than asked for",
/// not "wrong data".
fn parse_embedder_device(device: &str) -> crate::index::embedder::EmbedderDevice {
    use crate::index::embedder::EmbedderDevice;
    match device.to_ascii_lowercase().as_str() {
        "cuda" => EmbedderDevice::Cuda,
        "metal" | "mps" => EmbedderDevice::Metal,
        "auto" => EmbedderDevice::Auto,
        _ => EmbedderDevice::Cpu,
    }
}

/// Return the OS-default app data dir for CrispSorter, or the override.
///
/// `crate::secrets::vault::default_app_data_dir` computes the same path
/// for the vault, which has to resolve it without an `AppHandle`. Kept
/// as two functions only because this one carries the `--data-dir`
/// override and a `Result`; the per-OS rules below are the same.
fn resolve_data_dir(override_: Option<PathBuf>) -> Result<PathBuf, String> {
    if let Some(p) = override_ {
        // Bind the secret vault to the same profile. First call wins, and
        // every command resolves its data dir before touching a secret, so
        // `--data-dir` reaches the vault without threading it through each
        // command signature.
        crate::secrets::vault::set_data_dir(p.clone());
        return Ok(p);
    }
    // Mirror what tauri::path::app_data_dir() returns per OS.
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| "$HOME not set".to_string())?;
        return Ok(home
            .join("Library/Application Support")
            .join("com.crispstrobe.crispsorter"));
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .ok_or_else(|| "%APPDATA% not set".to_string())?;
        return Ok(appdata.join("com.crispstrobe.crispsorter"));
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        // XDG: $XDG_DATA_HOME or ~/.local/share
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
                    .join(".local/share")
            });
        return Ok(base.join("com.crispstrobe.crispsorter"));
    }
}

fn cmd_index(out: OutFormat, data_dir: Option<PathBuf>, cmd: IndexCmd) -> Result<(), String> {
    let data_dir = resolve_data_dir(data_dir)?;
    if !data_dir.exists() {
        // The verbs that *create* index state have to be able to run on a
        // machine where the GUI has never started — that is the whole point
        // of `index init` ("Run this once on a fresh install"), and it was
        // unreachable: this guard rejected it before it could create
        // anything, so the documented CLI-only bootstrap could not be
        // followed. Read-only verbs keep the friendly error, since for them
        // a missing data dir really does mean "there is nothing to read".
        if cmd.creates_data_dir() {
            std::fs::create_dir_all(&data_dir).map_err(|e| {
                format!("could not create data dir {}: {e}", data_dir.display())
            })?;
        } else {
            return Err(format!(
                "data dir not found: {} — run `crispsorter index init` (or the GUI) \
                 once to initialise the index",
                data_dir.display()
            ));
        }
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio runtime: {e}"))?;
    rt.block_on(cmd_index_async(out, data_dir, cmd))
}

const TEXT_INGEST_BATCH_BYTES: usize = 16 * 1024 * 1024;

#[derive(Default)]
struct IndexIngestReport {
    indexed: usize,
    errors: usize,
    empty_docs: Vec<PathBuf>,
}

impl IndexIngestReport {
    fn record(&mut self, out: OutFormat, path: &Path, result: anyhow::Result<usize>) {
        let chunks = match result {
            Ok(chunks) => chunks,
            Err(error) => {
                eprintln!("error {}: {error}", path.display());
                self.errors += 1;
                return;
            }
        };
        let empty = chunks == 0;
        if empty {
            self.empty_docs.push(path.to_path_buf());
        }
        match out {
            OutFormat::Json => println!("{}", serde_json::json!({
                "path": path.display().to_string(),
                "chunks": chunks,
                "empty": empty,
            })),
            OutFormat::Text if empty => println!("∅ {} (no text extracted)", path.display()),
            OutFormat::Text => println!("✓ {} ({chunks} chunks)", path.display()),
        }
        self.indexed += 1;
    }

    /// Hand a text batch to the writer and return, so the next batches are
    /// prepared while it commits. At most `TEXT_COMMITS_IN_FLIGHT` batches
    /// wait for the writer; the oldest is reported first, which keeps the
    /// output in input order.
    async fn submit_text_batch(
        &mut self,
        out: OutFormat,
        pipeline: &std::sync::Arc<crate::index::IngestPipeline>,
        batch: &mut Vec<PreparedSource>,
        in_flight: &mut std::collections::VecDeque<TextCommit>,
    ) {
        if batch.is_empty() {
            return;
        }
        while in_flight.len() >= TEXT_COMMITS_IN_FLIGHT {
            self.finish_oldest_text_commit(out, pipeline, in_flight).await;
        }
        let items = std::mem::take(batch);
        let raws = items.iter().map(|(_, raw, _)| raw.clone()).collect();
        let receipts = items.iter().map(|(_, _, receipt)| receipt.clone()).collect();
        let writer = pipeline.clone();
        let commit = tokio::spawn(async move { writer.ingest_documents_batch_read(raws, receipts).await });
        in_flight.push_back(TextCommit { items, commit });
    }

    /// Wait for every submitted batch and report them in order.
    async fn finish_text_commits(
        &mut self,
        out: OutFormat,
        pipeline: &crate::index::IngestPipeline,
        in_flight: &mut std::collections::VecDeque<TextCommit>,
    ) {
        while !in_flight.is_empty() {
            self.finish_oldest_text_commit(out, pipeline, in_flight).await;
        }
    }

    /// Wait for the oldest submitted batch and report it. A failed batch is
    /// retried file by file.
    async fn finish_oldest_text_commit(
        &mut self,
        out: OutFormat,
        pipeline: &crate::index::IngestPipeline,
        in_flight: &mut std::collections::VecDeque<TextCommit>,
    ) {
        let Some(TextCommit { items, commit }) = in_flight.pop_front() else {
            return;
        };
        let result = match commit.await {
            Ok(result) => result,
            Err(error) => Err(anyhow::anyhow!("index writer task: {error}")),
        };
        match result {
            Ok(stats) if items.len() == 1 => self.record(out, &items[0].0, Ok(stats.chunk_count)),
            Ok(_) => {
                // Each plain text-only document contributes one searchable row.
                for (path, _, _) in &items {
                    self.record(out, path, Ok(1));
                }
            }
            Err(error) if items.len() == 1 => self.record(out, &items[0].0, Err(error)),
            Err(error) => {
                eprintln!("[ingest] batch write failed; retrying each file: {error:#}");
                for (path, raw, receipt) in items {
                    let result = pipeline.ingest_read_document(raw, receipt).await;
                    self.record(out, &path, result.map(|stats| stats.chunk_count));
                }
            }
        }
    }
}

/// A prepared file: its path, document and single-read receipt.
type PreparedSource = (PathBuf, crate::index::RawDocument, crate::index::ingest::SourceReceipt);

/// Batches submitted to the writer at once: while one commits, the next can
/// already be queued, so the writer continues its lease session with it.
const TEXT_COMMITS_IN_FLIGHT: usize = 2;

/// A text batch the writer task is committing.
struct TextCommit {
    items: Vec<PreparedSource>,
    commit: tokio::task::JoinHandle<anyhow::Result<crate::index::IngestStats>>,
}

/// Read the file once: fingerprint it, record its identity for the writer's
/// unchanged-source check, and extract from the same bytes when the format
/// allows it and the file is at most `SHARED_READ_BYTES`.
fn prepare_index_document(
    p: &Path,
    owner: &str,
    options: crate::extractors::ExtractOptions,
) -> anyhow::Result<(crate::index::RawDocument, crate::index::ingest::SourceReceipt)> {
    use anyhow::Context;

    let log = crate::operation_log::enabled("debug").then(|| {
        crate::operation_log::OperationLog::start("index.prepare_source", serde_json::json!({"surface":"cli"}))
    });
    let keep = if crate::extractors::extracts_from_source_bytes(p, &options) {
        crate::index::source_read::SHARED_READ_BYTES
    } else {
        0
    };
    let mut read = crate::index::source_read::read_source(p, keep).context("reading source")?;
    if let Some(log) = &log {
        log.step("source_hashed", serde_json::json!({"reused": read.bytes.is_some()}));
    }
    let extracted = match read.bytes.take() {
        Some(bytes) => crate::extractors::extract_from_source_bytes(p, options, &bytes),
        None => crate::extractors::extract_text_from_path_with_opts(p, options),
    }?;
    if let Some(log) = &log {
        log.step("text_extracted", serde_json::Value::Null);
    }
    let receipt = crate::index::ingest::SourceReceipt::from_read(p.to_path_buf(), &read);
    let source_hash = read.sha256.clone();
    let container = crate::index::container_extract::from_extraction(&extracted)?;
    let indexed_text = crate::index::container_extract::indexed_text(&extracted).to_owned();
    let loc = crate::index::location::FileLocation::Local {
        user_id: uuid::Uuid::parse_str(owner).unwrap_or_else(|_| uuid::Uuid::nil()),
        machine_id: uuid::Uuid::nil(),
        path: p.to_path_buf(),
    };
    let raw = crate::index::RawDocument {
        full_text: indexed_text, full_text_md: String::new(),
        headings: extracted.headings, title: None, author: None, year: None,
        filename: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        ext: extracted.ext, language: String::new(),
        source_hash, location_uri: loc.to_uri(), owner_id: owner.to_owned(), tags: extracted.tags,
        mtime_unix: read.modified
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        images_indexed: false,
        file_size: Some(read.len as i64),
        volume_id: crate::volume::volume_id_for_path(p),
        parent_dir: p.parent().and_then(|d| d.to_str()).map(|s| s.to_owned()),
        translated_text: extracted.translated_text,
        translated_to_lang: extracted.translated_to_lang,
        // P13.6 Step 7 — audio L2 from the symphonia probe.
        audio_duration_seconds: extracted.audio.as_ref().and_then(|a| a.duration_seconds),
        audio_codec: extracted.audio.as_ref().and_then(|a| a.codec.clone()),
        audio_sample_rate_hz: extracted.audio.as_ref().and_then(|a| a.sample_rate_hz.map(|s| s as i32)),
        audio_channels: extracted.audio.as_ref().and_then(|a| a.channels.map(|c| c as i32)),
        audio_bitrate_kbps: extracted.audio.as_ref().and_then(|a| a.bitrate_kbps.map(|b| b as i32)),
        // P13.6 Step 9 — image L2 (EXIF) curated subset.
        image_camera_make:  extracted.image_exif.as_ref().and_then(|e| e.camera_make.clone()),
        image_camera_model: extracted.image_exif.as_ref().and_then(|e| e.camera_model.clone()),
        image_lens_model:   extracted.image_exif.as_ref().and_then(|e| e.lens_model.clone()),
        image_taken_at_unix: extracted.image_exif.as_ref().and_then(|e| e.taken_at_unix),
        image_iso:          extracted.image_exif.as_ref().and_then(|e| e.iso.map(|i| i as i32)),
        multivec_packed: None,
        multivec_n_tokens: None,
        url: extracted.source_url,
        embedding_omni: None,
        embedding_vit: None,
        container,
    };
    if let Some(log) = &log {
        log.succeed(serde_json::Value::Null);
    }
    Ok((raw, receipt))
}

async fn cmd_index_async(
    out: OutFormat,
    data_dir: PathBuf,
    cmd: IndexCmd,
) -> Result<(), String> {
    match cmd {
        IndexCmd::Stats => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let fts_dir = data_dir.join("fts");
            let fts = if fts_dir.exists() {
                Some(crate::index::FtsIndex::open_or_create(&fts_dir)
                    .map_err(|e| e.to_string())?)
            } else {
                None
            };
            let _guard = match fts.as_ref() {
                Some(fts) => Some(local.read_guard(fts).await
                    .map_err(|e| format!("preparing consistent index statistics: {e:#}"))?),
                None => None,
            };
            let chunks = local.count().await.map_err(|e| e.to_string())?;
            let docs = local.count_docs().await.map_err(|e| e.to_string())?;
            let fts_docs = fts.as_ref().map_or(0, |fts| fts.doc_count());
            match out {
                OutFormat::Json => {
                    println!(
                        "{}",
                        serde_json::json!({
                            "docs": docs,
                            "chunks": chunks,
                            "fts_docs": fts_docs,
                            "data_dir": data_dir.display().to_string(),
                        })
                    );
                }
                OutFormat::Text => {
                    println!("Documents : {docs}");
                    println!("Chunks    : {chunks}");
                    println!("FTS docs  : {fts_docs}");
                    println!("Data dir  : {}", data_dir.display());
                }
            }
        }

        IndexCmd::List { limit } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let rows = local
                .list_documents(limit)
                .await
                .map_err(|e| e.to_string())?;
            for r in &rows {
                match out {
                    OutFormat::Json => {
                        let payload = serde_json::json!({
                            "doc_id": r.doc_id,
                            "filename": r.filename,
                            "title": r.title,
                            "author": r.author,
                            "year": r.year,
                            "ext": r.ext,
                            "location_uri": r.location_uri,
                        });
                        println!("{payload}");
                    }
                    OutFormat::Text => {
                        let title = r.title.as_deref().unwrap_or(
                            r.filename.as_deref().unwrap_or("(unknown)"),
                        );
                        let author = r.author.as_deref().unwrap_or("");
                        let year = r.year.map(|y| y.to_string()).unwrap_or_default();
                        let ext = r.ext.as_deref().unwrap_or("");
                        println!("{:<50} {:>4}  {:<8}  {}", title, year, ext, author);
                    }
                }
            }
            eprintln!("{} document(s) shown (limit {})", rows.len(), limit);
        }

        IndexCmd::Search {
            query,
            query_intent,
            limit,
            ext,
            hash,
            folder_prefix,
            owner,
            lang,
            translated_to,
            year_min,
            year_max,
            min_size,
            max_size,
            after,
            before,
            audio_duration_min,
            audio_duration_max,
            image_camera_make,
            image_camera_model,
            url_domain,
            tag,
            colbert,
            image,
            mode,
            model,
            device,
            backend,
            quant,
        } => {
            let fts_dir = data_dir.join("fts");
            if !fts_dir.exists() {
                return Err("FTS index not found — run the app and ingest some files first".into());
            }
            let fts = crate::index::FtsIndex::open_or_create(&fts_dir)
                .map_err(|e| e.to_string())?;

            // Parse the post-hoc filters (size + date) BEFORE running
            // the search so a bad value bails fast.  Both human-byte
            // and ISO-date parsing live as local helpers below.
            let min_size_bytes = match min_size.as_deref() {
                Some(s) => Some(parse_human_size(s)
                    .map_err(|e| format!("--min-size {s}: {e}"))?),
                None => None,
            };
            let max_size_bytes = match max_size.as_deref() {
                Some(s) => Some(parse_human_size(s)
                    .map_err(|e| format!("--max-size {s}: {e}"))?),
                None => None,
            };
            let after_unix = match after.as_deref() {
                Some(s) => Some(parse_iso_date_to_unix(s)
                    .map_err(|e| format!("--after {s}: {e}"))?),
                None => None,
            };
            let before_unix = match before.as_deref() {
                Some(s) => Some(parse_iso_date_to_unix(s)
                    .map_err(|e| format!("--before {s}: {e}"))?),
                None => None,
            };

            // Build the SearchFilters from the SQL-pushable flags.
            let normalised_ext: Vec<String> = ext
                .into_iter()
                .map(|e| e.trim().trim_start_matches('.').to_lowercase())
                .filter(|e| !e.is_empty())
                .collect();
            let filters = crate::index::SearchFilters {
                query_intent: Some(query_intent),
                owner_id: owner,
                language: lang,
                year_min,
                year_max,
                tags: vec![],
                prefer_translated_lang: translated_to,
                ext: normalised_ext,
                source_hash_prefix: hash,
                parent_dir_prefix: folder_prefix,
                audio_duration_min_seconds: audio_duration_min,
                audio_duration_max_seconds: audio_duration_max,
                image_camera_make,
                image_camera_model,
                colbert_rerank: colbert,
                url_domain,
                tag,
                ..Default::default()
            };

            // ── Image search path ──────────────────────────────────────
            if let Some(ref img_path) = image {
                if !img_path.exists() {
                    return Err(format!(
                        "image file not found: {}",
                        img_path.display()
                    ));
                }
                let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                    .await
                    .map_err(|e| e.to_string())?;
                let fts = crate::index::FtsIndex::open_or_create(&fts_dir)
                    .map_err(|e| e.to_string())?;
                let engine = crate::index::SearchEngine::new(
                    std::sync::Arc::new(fts),
                    std::sync::Arc::new(local),
                    None,
                );
                let rows = engine
                    .search_by_image(img_path, &filters, limit)
                    .await
                    .map_err(|e| e.to_string())?;
                match out {
                    OutFormat::Json => {
                        for r in &rows {
                            let payload = serde_json::json!({
                                "doc_id": r.doc_id,
                                "filename": r.filename,
                                "title": r.title,
                                "ext": r.ext,
                                "location_uri": r.location_uri,
                                "score": r.score,
                            });
                            println!("{payload}");
                        }
                    }
                    OutFormat::Text => {
                        println!(
                            "{:<40}  {:<6}  {:>8}  {}",
                            "TITLE", "EXT", "SCORE", "FILENAME"
                        );
                        for r in &rows {
                            let title = r
                                .title
                                .as_deref()
                                .or(r.filename.as_deref())
                                .unwrap_or(&r.doc_id);
                            let title_short: String = title.chars().take(40).collect();
                            let ext = r.ext.as_deref().unwrap_or("");
                            let filename = r.filename.as_deref().unwrap_or("");
                            println!(
                                "{:<40}  {:<6}  {:>8.4}  {}",
                                title_short, ext, r.score, filename
                            );
                        }
                    }
                }
                eprintln!("{} result(s)", rows.len());
                return Ok(());
            }

            // FTS pass.  An empty query is rejected to keep the
            // search-CLI shape predictable — wildcard syntax (`*foo`)
            // already lets the user widen the match; a totally
            // empty input would skip BM25 entirely and that's a
            // separate command (`index list`).
            let q_trimmed = query.trim();
            if q_trimmed.is_empty() {
                return Err(
                    "search query is empty — use `index list` to enumerate \
                     without BM25, or pass a wildcard like `*` to match all"
                        .into(),
                );
            }
            // ── Model-backed modes ─────────────────────────────────────
            // `semantic` / `hybrid` go through SearchEngine, which owns
            // the embedder and (for hybrid) the RRF merge. The vectors
            // they read were written by `index ingest`; before this the
            // CLI computed them at ingest time and then had no way to
            // query them.
            let mut rows: Vec<crate::index::SearchResult> = if mode != "keyword" {
                let cache_dir = data_dir.join("models");
                let embedder_config = apply_embedder_backend(
                    crate::index::embedder::EmbedderConfig::new(
                        parse_embedder_model(&model)?,
                        parse_embedder_device(&device),
                        cache_dir,
                    ),
                    &backend,
                    quant.as_deref(),
                )?;
                eprintln!("loading embedder model ({model}, backend={:?})…", embedder_config.backend);
                let embedder = crate::index::embedder::Embedder::new(embedder_config)
                    .await
                    .map_err(|e| e.to_string())?;
                let dims = embedder.dims();
                let local = crate::index::LocalIndex::open_or_create(&data_dir, dims)
                    .await
                    .map_err(|e| e.to_string())?;
                // A narrower/wider model cannot search this table: the ANN
                // would compare vectors of different lengths. Say so here
                // rather than let Arrow fail somewhere further in.
                if local.dims != dims {
                    return Err(format!(
                        "this index stores {}-dim embeddings but --model {model} produces \
                         {dims}. Search it with the model it was ingested with.",
                        local.dims
                    ));
                }
                let engine = crate::index::SearchEngine::new(
                    std::sync::Arc::new(fts),
                    std::sync::Arc::new(local),
                    Some(std::sync::Arc::new(tokio::sync::Mutex::new(embedder))),
                );
                let res = if mode == "hybrid" {
                    engine.search_hybrid(q_trimmed, &filters, limit).await
                } else {
                    engine.search_vector(q_trimmed, &filters, limit).await
                };
                res.map_err(|e| e.to_string())?
            } else {
                // Resolve doc metadata from LanceDB.  The Lance side
                // applies the SearchFilters scalar-SQL clauses; the
                // post-hoc filters (size + date) run in Rust against
                // each row's `metadata_json` blob.
                let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                    .await
                    .map_err(|e| e.to_string())?;
                // The shared engine pages metadata eligibility before limits,
                // retains exact owner/document identities, and owns the paired
                // read lease through best-passage hydration. Keep extra rows
                // for the CLI-only size/date constraints below.
                let engine = crate::index::SearchEngine::new(
                    std::sync::Arc::new(fts), std::sync::Arc::new(local), None,
                );
                engine.search_text(q_trimmed, &filters, limit.saturating_mul(4))
                    .await.map_err(|e| format!("loading indexed search results: {e:#}"))?
            };

            // Post-hoc filter: size + date.  metadata_json shape:
            // `{"fs_size": int, "fs_mtime": unix_seconds, ...}`.
            // Parse cheaply (per-row JSON) — at CLI scale (10⁴ rows)
            // this is microseconds.
            if min_size_bytes.is_some() || max_size_bytes.is_some()
                || after_unix.is_some() || before_unix.is_some()
            {
                rows.retain(|r| {
                    let blob: serde_json::Value = r
                        .metadata_json
                        .as_deref()
                        .and_then(|s| serde_json::from_str(s).ok())
                        .unwrap_or(serde_json::Value::Null);
                    let fs_size = blob.get("fs_size").and_then(|v| v.as_i64());
                    let fs_mtime = blob.get("fs_mtime").and_then(|v| v.as_i64());
                    if let Some(min) = min_size_bytes {
                        if fs_size.map_or(true, |s| s < min) {
                            return false;
                        }
                    }
                    if let Some(max) = max_size_bytes {
                        if fs_size.map_or(true, |s| s > max) {
                            return false;
                        }
                    }
                    if let Some(after) = after_unix {
                        if fs_mtime.map_or(true, |m| m < after) {
                            return false;
                        }
                    }
                    if let Some(before) = before_unix {
                        if fs_mtime.map_or(true, |m| m > before) {
                            return false;
                        }
                    }
                    true
                });
            }
            rows.truncate(limit);

            // Render.
            match out {
                OutFormat::Json => {
                    for r in &rows {
                        let payload = serde_json::json!({
                            "doc_id": r.doc_id,
                            "filename": r.filename,
                            "title": r.title,
                            "author": r.author,
                            "year": r.year,
                            "ext": r.ext,
                            "language": r.language,
                            "location_uri": r.location_uri,
                            "url": r.url,
                            "tags": r.tags,
                            "snippet": r.snippet,
                            "score": r.score,
                        });
                        println!("{payload}");
                    }
                }
                OutFormat::Text => {
                    // Compact table — title (40) / year (4) / ext (8) /
                    // size human-readable / lang / filename.
                    println!(
                        "{:<40}  {:>4}  {:<6}  {:>10}  {:<4}  {}",
                        "TITLE", "YEAR", "EXT", "SIZE", "LANG", "FILENAME"
                    );
                    for r in &rows {
                        let blob: serde_json::Value = r
                            .metadata_json
                            .as_deref()
                            .and_then(|s| serde_json::from_str(s).ok())
                            .unwrap_or(serde_json::Value::Null);
                        let fs_size = blob.get("fs_size").and_then(|v| v.as_i64());
                        let title = r
                            .title
                            .as_deref()
                            .or(r.filename.as_deref())
                            .unwrap_or(&r.doc_id);
                        let title_short: String = title.chars().take(40).collect();
                        let year = r.year.map(|y| y.to_string()).unwrap_or_default();
                        let ext = r.ext.as_deref().unwrap_or("");
                        let size_h = fs_size.map(format_size_human).unwrap_or_default();
                        let lang = r.language.as_deref().unwrap_or("");
                        let filename = r.filename.as_deref().unwrap_or("");
                        println!(
                            "{:<40}  {:>4}  {:<6}  {:>10}  {:<4}  {}",
                            title_short, year, ext, size_h, lang, filename
                        );
                    }
                }
            }
            eprintln!("{} result(s)", rows.len());
        }

        IndexCmd::Ingest {
            paths,
            owner_id,
            follow_symlinks,
            text_only,
            text_batch_size,
            prepare_jobs,
            source_verify_jobs,
            source_verify,
            model,
            device,
            ocr,
            ocr_min_chars,
            anydoc,
            max_file_size,
            ext: ext_filter,
            timeout,
            backend,
            quant,
        } => {
            use crate::index::embedder::EmbedderConfig;
            use crate::index::ingest::{IngestConfig, IngestPipeline};

            let max_bytes = match max_file_size.as_deref() {
                Some(s) => Some(parse_size_str(s)?),
                None => None,
            };
            // Normalise once: lowercase, leading dot stripped, so
            // `--ext .PDF,docx` matches what `Path::extension` yields.
            let ext_filter: Vec<String> = ext_filter
                .iter()
                .map(|e| e.trim().trim_start_matches('.').to_ascii_lowercase())
                .filter(|e| !e.is_empty())
                .collect();

            let owner = owner_id.clone().unwrap_or_else(|| uuid::Uuid::nil().to_string());

            // clap's value_parser already rejects anything else, so the
            // fallback is unreachable — spelled out rather than unwrapped
            // so a future value_parser edit degrades to the safe default.
            let anydoc_mode = crate::extractors::AnydocMode::from_name(&anydoc)
                .unwrap_or_default();
            if anydoc_mode != crate::extractors::AnydocMode::Never
                && !crate::extractors::anydoc_conv::is_available()
            {
                eprintln!(
                    "[ingest] --anydoc {anydoc} ignored: this build lacks the \
                     `anydoc` feature, so additional office formats may be \
                     skipped (rebuild with `--features anydoc`)"
                );
            }

            // Resolve the work-list *before* touching the embedder. Loading it
            // downloads the model on first use — 2.3 GB for the bge-m3 default
            // — and every reason this command can refuse (a path that is not
            // there, a filter that excluded everything) is knowable without a
            // single vector. Ordering it the other way meant `ingest
            // /typo/path` spent the download first and only then reported that
            // the path does not exist.
            // The count is reported inside the helper; the handler only needs
            // the work-list.
            let (files, _skipped) = collect_ingest_files(&paths, &ext_filter, max_bytes, follow_symlinks)?;
            eprintln!(
                "ingesting {} file(s)… (ocr: {})",
                files.len(),
                if ocr { "on" } else { "off" }
            );

            let embedder_arc = if text_only {
                None
            } else {
                let m = parse_embedder_model(&model)?;
                let d = parse_embedder_device(&device);
                let cache_dir = data_dir.join("models");
                std::fs::create_dir_all(&cache_dir).map_err(|e| e.to_string())?;
                let embedder_config = apply_embedder_backend(
                    EmbedderConfig::new(m, d, cache_dir), &backend, quant.as_deref(),
                )?;
                eprintln!("loading embedder model ({model})…");
                let embedder = crate::index::embedder::Embedder::new(embedder_config)
                    .await.map_err(|e| e.to_string())?;
                Some(std::sync::Arc::new(tokio::sync::Mutex::new(embedder)))
            };
            let dims = match &embedder_arc {
                Some(embedder) => embedder.lock().await.dims(),
                // Choose the schema width without loading a model, so a
                // later vector ingest can use the selected model.
                None => parse_embedder_model(&model)?.dims(),
            };
            let local = crate::index::LocalIndex::open_or_create(&data_dir, dims)
                .await.map_err(|e| e.to_string())?;
            if embedder_arc.is_some() && local.dims != dims {
                return Err(format!(
                    "this index stores {}-dim embeddings but --model {model} produces {dims}.",
                    local.dims
                ));
            }
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| e.to_string())?;
            // P19 — honour the persisted NER config (off by default).
            let ner = crate::index::ner::handle_from_config(
                &crate::index::config_persist::load(&data_dir),
                data_dir.join("models"),
            );
            let source_verify = crate::index::source_read::SourceVerifyMode::from_name(&source_verify)
                .unwrap_or_default();
            let pipeline = std::sync::Arc::new(IngestPipeline::new(
                std::sync::Arc::new(fts),
                std::sync::Arc::new(local),
                embedder_arc,
                IngestConfig { text_only, source_verify_jobs, source_verify, ..Default::default() },
            )
            .with_ner(ner));
            let mut in_flight = std::collections::VecDeque::new();

            let mut report = IndexIngestReport::default();
            let mut batch = Vec::new();
            let mut batch_bytes = 0;
            let native_text_only = text_only && !ocr;
            let jobs = if native_text_only { usize::from(prepare_jobs) } else { 1 };
            let slots = std::sync::Arc::new(tokio::sync::Semaphore::new(jobs));
            let options = crate::extractors::ExtractOptions {
                try_ocr: ocr,
                ocr_pdf_min_chars: if ocr { ocr_min_chars } else { 0 },
                anydoc: anydoc_mode,
                ..Default::default()
            };

            // Keep the input order for CLI output and the single index writer.
            // Blocking work already in flight continues while a batch commits.
            use futures::StreamExt;
            let prepared = futures::stream::iter(files.into_iter().map(move |path| {
                let source = path.clone();
                let owner = owner.clone();
                let options = options.clone();
                let slots = slots.clone();
                async move {
                    let prepare = async move {
                        let slot = slots.acquire_owned().await?;
                        tokio::task::spawn_blocking(move || {
                            // Hold the permit until the blocking work exits, even
                            // if its caller has already reported a timeout.
                            let _slot = slot;
                            prepare_index_document(&source, &owner, options)
                        })
                        .await?
                    };
                    let result = if timeout == 0 {
                        prepare.await
                    } else {
                        match tokio::time::timeout(std::time::Duration::from_secs(timeout), prepare).await {
                            Ok(result) => result,
                            Err(_) => Err(anyhow::anyhow!("source preparation timed out after {timeout}s")),
                        }
                    };
                    (path, result)
                }
            })).buffered(jobs);
            // Room for a whole commit batch, so preparation keeps running
            // while the previous batch commits instead of stalling after a
            // few files. The batch byte cap still bounds memory.
            let (ready_tx, mut ready_rx) = tokio::sync::mpsc::channel(jobs.max(usize::from(text_batch_size)));
            let preparation = tokio::spawn(async move {
                futures::pin_mut!(prepared);
                while let Some(item) = prepared.next().await {
                    if ready_tx.send(item).await.is_err() {
                        break;
                    }
                }
            });
            while let Some((path, result)) = ready_rx.recv().await {
                let p = &path;
                let (raw, receipt) = match result {
                    Ok(prepared) => prepared,
                    Err(error) => {
                        eprintln!("skip {}: {error:#}", p.display());
                        report.errors += 1;
                        continue;
                    }
                };
                if text_only {
                    if let Err(error) = raw.ensure_searchable_content() {
                        report.record(out, p, Err(error));
                        continue;
                    }
                }
                let text_bytes = raw.full_text.len();
                if text_only
                    && raw.container.is_none()
                    && !raw.full_text.trim().is_empty()
                    && text_bytes <= TEXT_INGEST_BATCH_BYTES
                {
                    if batch.len() == usize::from(text_batch_size)
                        || batch_bytes > TEXT_INGEST_BATCH_BYTES - text_bytes
                    {
                        report.submit_text_batch(out, &pipeline, &mut batch, &mut in_flight).await;
                        batch_bytes = 0;
                    }
                    batch_bytes += text_bytes;
                    batch.push((p.clone(), raw, receipt));
                    continue;
                }

                report.submit_text_batch(out, &pipeline, &mut batch, &mut in_flight).await;
                report.finish_text_commits(out, &pipeline, &mut in_flight).await;
                batch_bytes = 0;
                let result = pipeline.ingest_read_document(raw, receipt).await;
                report.record(out, p, result.map(|stats| stats.chunk_count));
            }
            preparation.await.map_err(|error| format!("source preparation task: {error}"))?;
            report.submit_text_batch(out, &pipeline, &mut batch, &mut in_flight).await;
            report.finish_text_commits(out, &pipeline, &mut in_flight).await;
            let IndexIngestReport { indexed: ok, errors: errs, empty_docs } = report;
            eprintln!(
                "{ok} ingested ({} searchable, {} with no text), {errs} errors",
                ok - empty_docs.len(),
                empty_docs.len()
            );
            // Name them, and say what to do about it. Without this the only
            // symptom is a document count that quietly disagrees with the
            // file count — `index stats` reports the FTS total, which counts
            // these, while `index list` reads LanceDB, which does not.
            if !empty_docs.is_empty() {
                eprintln!(
                    "\n{} file(s) yielded no text and are therefore in no search result:",
                    empty_docs.len()
                );
                for p in empty_docs.iter().take(20) {
                    eprintln!("  ∅ {}", p.display());
                }
                if empty_docs.len() > 20 {
                    eprintln!("  … and {} more", empty_docs.len() - 20);
                }
                if !ocr {
                    eprintln!(
                        "These are typically scans with no text layer. \
                         Re-run with --ocr to read them."
                    );
                }
            }
            // Exit status has to reflect the outcome: this printed
            // "0 ingested, 4 errors" and returned success, so a script (and
            // this project's own live harness) read a total failure as a pass.
            if ok == 0 && errs > 0 {
                return Err(format!(
                    "nothing was ingested ({errs} file(s) failed) — see the errors above"
                ));
            }
            if errs > 0 {
                eprintln!("WARNING: {errs} file(s) failed; the index holds the other {ok}.");
            }
        }

        IndexCmd::Init { model, device, backend, quant } => {
            use crate::index::embedder::EmbedderConfig;

            let m = parse_embedder_model(&model)?;
            let d = parse_embedder_device(&device);

            let cache = data_dir.join("models");
            std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
            let config = apply_embedder_backend(
                EmbedderConfig::new(m, d, cache.clone()),
                &backend,
                quant.as_deref(),
            )?;
            eprintln!(
                "downloading {model} (device={d:?}, backend={:?}, quant={}) → {}",
                config.backend,
                quant.as_deref().unwrap_or("<model default>"),
                cache.display()
            );
            // Embedder::new is async and downloads the model on first call.
            let _embedder = crate::index::embedder::Embedder::new(config)
                .await
                .map_err(|e| e.to_string())?;

            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "model": model, "cache": cache.display().to_string(), "status": "ready"
                })),
                OutFormat::Text => println!("model '{}' ready in {}", model, cache.display()),
            }
        }

        IndexCmd::ListFailed { retryable_only } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let rows = local
                .list_failed_extractions(retryable_only)
                .await
                .map_err(|e| e.to_string())?;
            for r in &rows {
                match out {
                    OutFormat::Json => {
                        println!("{}", serde_json::json!({
                            "doc_id":       r.doc_id,
                            "reason":       r.reason,
                            "retryable":    r.retryable,
                            "filename":     r.filename,
                            "location_uri": r.location_uri,
                        }));
                    }
                    OutFormat::Text => {
                        let label = if r.retryable { "(retryable)" } else { "          " };
                        let name = r.filename.as_deref().unwrap_or(&r.location_uri);
                        println!("{:<12} {} {}", r.reason, label, name);
                    }
                }
            }
            eprintln!("{} failed extraction(s){}",
                rows.len(),
                if retryable_only { " (retryable only)" } else { "" });
        }

        IndexCmd::RetryFailed { dry_run } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            if dry_run {
                let rows = local.list_failed_extractions(true).await.map_err(|e| e.to_string())?;
                for r in &rows {
                    println!("would retry: {} ({})", r.filename.as_deref().unwrap_or(&r.doc_id), r.reason);
                }
                eprintln!("{} row(s) would be retried (dry-run)", rows.len());
            } else {
                let n = local.retry_all_failed_extractions().await.map_err(|e| e.to_string())?;
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({ "retried": n })),
                    OutFormat::Text => println!("cleared {n} failed extraction(s) — bg_ingest will re-attempt on next run"),
                }
            }
        }

        IndexCmd::SkipFailed { dry_run } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let rows = local.list_failed_extractions(false).await.map_err(|e| e.to_string())?;
            if dry_run {
                for r in &rows {
                    println!("would mark permanent: {} ({})", r.filename.as_deref().unwrap_or(&r.doc_id), r.reason);
                }
                eprintln!("{} row(s) would be permanently skipped (dry-run)", rows.len());
            } else {
                let n = local.skip_failed_extractions().await.map_err(|e| e.to_string())?;
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({ "marked_permanent": n })),
                    OutFormat::Text => println!("marked {n} row(s) as permanently skipped"),
                }
            }
        }

        IndexCmd::ExportCidx { dest, volume_id, include_embeddings, include_fts } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| e.to_string())?;
            let _guard = local.read_guard(&fts).await
                .map_err(|e| format!("preparing consistent index export: {e:#}"))?;
            let rows = local
                .export_cidx(&dest, volume_id.as_deref(), include_embeddings, include_fts)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::json!({
                        "dest": dest.display().to_string(),
                        "rows_exported": rows,
                        "volume_id": volume_id,
                        "embeddings": include_embeddings,
                        "fts": include_fts,
                    }));
                }
                OutFormat::Text => {
                    println!("exported {rows} row(s) → {}{}",
                        dest.display(),
                        if include_fts { " (+ FTS index)" } else { "" });
                }
            }
        }

        IndexCmd::IngestCbManifest { manifest_db, owner_id } => {
            use rusqlite::{Connection, OpenFlags};
            if !manifest_db.exists() {
                return Err(format!("not found: {}", manifest_db.display()));
            }
            let owner = owner_id.clone().unwrap_or_else(|| uuid::Uuid::nil().to_string());
            eprintln!("opening manifest: {}", manifest_db.display());
            let conn = Connection::open_with_flags(&manifest_db, OpenFlags::SQLITE_OPEN_READ_ONLY)
                .map_err(|e| format!("open sqlite: {e}"))?;
            let mut stmt = conn.prepare(
                "SELECT file_path, file_size_bytes, modified_time, file_hash, archived_in
                 FROM source_files WHERE status NOT IN ('deleted','error') ORDER BY file_path"
            ).map_err(|e| e.to_string())?;
            let rows: Vec<(String,i64,f64,Option<String>,Option<i64>)> = stmt
                .query_map([], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))
                .map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();
            eprintln!("found {} rows", rows.len());
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| e.to_string())?;
            let pipe = crate::index::IngestPipeline::new(
                std::sync::Arc::new(fts),
                std::sync::Arc::new(local),
                None,
                crate::index::ingest::IngestConfig::default(),
            );
            let mut ingested = 0usize;
            const BATCH: usize = 64;
            for chunk in rows.chunks(BATCH) {
                let entries: Vec<crate::index::ingest::L1FileEntry> = chunk.iter().map(|(path,size,mtime,hash,archived_in)| {
                    let hash_str = hash.clone().unwrap_or_default();
                    let doc_id = if hash_str.is_empty() { uuid::Uuid::new_v4().to_string() } else { hash_str.clone() };
                    let location_uri = if let Some(aid) = archived_in {
                        crate::index::location::FileLocation::CbArchive { archive_id: *aid, file_hash: hash_str.clone(), original_path: path.clone() }.to_uri()
                    } else {
                        crate::index::location::FileLocation::Local { user_id: uuid::Uuid::parse_str(&owner).unwrap_or_else(|_| uuid::Uuid::nil()), machine_id: uuid::Uuid::nil(), path: std::path::PathBuf::from(path) }.to_uri()
                    };
                    let p = std::path::Path::new(path);
                    crate::index::ingest::L1FileEntry {
                        doc_id, location_uri, owner_id: owner.clone(),
                        filename: p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                        ext: p.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).unwrap_or_default(),
                        source_hash: hash_str,
                        mtime_ms: (*mtime * 1000.0) as i64, ctime_ms: 0, size: *size,
                        parent_dir: p.parent().and_then(|d| d.to_str()).unwrap_or("").to_owned(),
                        volume_id: None,
                    }
                }).collect();
                let stats = pipe.ingest_l1(&entries).await
                    .map_err(|e| format!("indexing manifest batch: {e:#}"))?;
                ingested += stats.chunk_count;
            }
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({ "ingested": ingested, "total": rows.len() })),
                OutFormat::Text => println!("ingested {ingested} / {} rows from manifest", rows.len()),
            }
        }

        IndexCmd::InspectCidx { path } => {
            let idx = crate::index::LocalIndex::open_cidx(&path)
                .await
                .map_err(|e| e.to_string())?;
            let chunks = idx.count().await.map_err(|e| e.to_string())?;
            let docs = idx.count_docs().await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::json!({
                        "path": path.display().to_string(),
                        "docs": docs,
                        "chunks": chunks,
                    }));
                }
                OutFormat::Text => {
                    println!("Documents : {docs}");
                    println!("Chunks    : {chunks}");
                    println!("Path      : {}", path.display());
                }
            }
        }

        IndexCmd::Delete { doc_id } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| e.to_string())?;
            local.delete_document_with_fts(&doc_id, &fts).await
                .map_err(|e| format!("deleting indexed document: {e:#}"))?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::json!({ "deleted": doc_id }));
                }
                OutFormat::Text => {
                    println!("deleted {doc_id}");
                }
            }
        }

        // P13.7 Step 8a — promote one L1/L2 row to L3.  Looks the doc
        // up in LocalIndex by id, resolves its URI to a local path,
        // re-runs the standard `extract_text_from_path` (always full-
        // pipeline regardless of IndexConfig.ingest_*_level — the
        // gate is in bg_ingest, not the extractor), then re-ingests
        // through the pipeline.  Mirrors index_audio_promote_l3 /
        // index_image_promote_l3 from the GUI.
        IndexCmd::PromoteL3 { doc_id } => {
            use crate::index::embedder::{EmbedderConfig, EmbedderDevice as ED};
            use crate::index::ingest::{IngestConfig, IngestPipeline, RawDocument};

            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await.map_err(|e| e.to_string())?;

            // Fetch the row for its location_uri + ext.
            let batches = local.fetch_by_doc_ids(&[doc_id.clone()])
                .await.map_err(|e| e.to_string())?;
            // Empty score map = every row scores 0.0; we don't care
            // about ranking here, just lifting the row metadata.
            let empty_scores = std::collections::HashMap::<String, f32>::new();
            let rows = crate::index::local_index::batches_to_search_results_with_scores(&batches, &empty_scores)
                .map_err(|e| e.to_string())?;
            let occurrences = rows.iter().map(|row| (&row.owner_id, &row.location_uri)).collect::<std::collections::HashSet<_>>();
            if occurrences.len() > 1 {
                return Err("This legacy document ID identifies multiple source occurrences; select an unambiguous source before promoting it.".into());
            }
            let row = rows.into_iter().next()
                .ok_or_else(|| format!("no row found for doc_id {doc_id}"))?;

            // URI → local path via the canonical helper.
            let path = crate::images::tauri_commands::location_uri_to_local_path(&row.location_uri)
                .ok_or_else(|| format!("non-local URI {}: CLI promote needs the file on disk", row.location_uri))?;
            if !path.exists() {
                return Err(format!("file not present on disk: {}", path.display()));
            }
            let source_hash = {
                let path = path.clone();
                tokio::task::spawn_blocking(move || crate::index::ingest::hash_local_source(&path))
                    .await.map_err(|error| format!("Source fingerprint task: {error}"))?
                    .map_err(|error| format!("Reading source fingerprint: {error}"))?
            };

            // Always-L3 extraction — the L1/L2 gates live in bg_ingest,
            // not in extract_text_from_path, so a direct call re-runs
            // the full pipeline regardless of the user's default level.
            let extracted = {
                let p = path.clone();
                tokio::task::spawn_blocking(move || crate::extractors::extract_text_from_path(&p))
                    .await
                    .map_err(|e| format!("extract join: {e}"))?
                    .map_err(|e| format!("extract: {e:#}"))?
            };
            let container = crate::index::container_extract::from_extraction(&extracted)
                .map_err(|error| format!("Container extraction: {error:#}"))?;
            let indexed_text = crate::index::container_extract::indexed_text(&extracted).to_owned();
            let extracted_hash = {
                let path = path.clone();
                tokio::task::spawn_blocking(move || crate::index::ingest::hash_local_source(&path))
                    .await.map_err(|error| format!("Source verification task: {error}"))?
                    .map_err(|error| format!("Verifying source fingerprint: {error}"))?
            };
            if extracted_hash != source_hash {
                return Err("The source changed during extraction; retry promotion with the current file.".into());
            }

            // Construct a one-shot pipeline using the persisted
            // IndexConfig (so embedder + model_cache_dir match GUI).
            let cfg = crate::index::config_persist::load(&data_dir);
            let cache_dir = crate::index::resolve_model_cache_dir(&cfg, &data_dir);
            let device = match cfg.embedder_device {
                crate::index::embedder::EmbedderDevice::Auto  => ED::Auto,
                crate::index::embedder::EmbedderDevice::Cpu   => ED::Cpu,
                crate::index::embedder::EmbedderDevice::Cuda  => ED::Cuda,
                crate::index::embedder::EmbedderDevice::Metal => ED::Metal,
            };
            // P19 — NER honours the same persisted config as the embedder.
            let ner = crate::index::ner::handle_from_config(&cfg, cache_dir.clone());
            let embedder_config = EmbedderConfig::new(cfg.embedder_model, device, cache_dir);
            eprintln!("loading embedder for L3 reingest…");
            let embedder = crate::index::embedder::Embedder::new(embedder_config)
                .await.map_err(|e| e.to_string())?;
            let embedder_arc = std::sync::Arc::new(tokio::sync::Mutex::new(embedder));
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| e.to_string())?;
            let pipeline = IngestPipeline::new(
                std::sync::Arc::new(fts),
                std::sync::Arc::new(local),
                Some(embedder_arc),
                IngestConfig::default(),
            )
            .with_ner(ner);

            // Build the RawDocument from the extraction.  Mirrors
            // index_audio_promote_l3's shape so audio_*/image_* L2
            // columns get repopulated.
            let p_meta = std::fs::metadata(&path).ok();
            let raw = RawDocument {
                full_text:    indexed_text.clone(),
                full_text_md: indexed_text,
                headings:     extracted.headings.clone(),
                title:        path.file_stem().map(|s| s.to_string_lossy().into_owned()),
                author:       None,
                year:         None,
                filename:     path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
                ext:          extracted.ext.clone(),
                language:     extracted.language.clone().unwrap_or_default(),
                source_hash,
                location_uri: row.location_uri.clone(),
                owner_id:     row.owner_id.clone(),
                tags:         vec![],
                mtime_unix:   p_meta.as_ref().and_then(|m| m.modified().ok())
                                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                                    .map(|d| d.as_secs() as i64),
                images_indexed: false,
                file_size:    p_meta.as_ref().map(|m| m.len() as i64),
                volume_id:    crate::volume::volume_id_for_path(&path),
                parent_dir:   path.parent().and_then(|d| d.to_str()).map(|s| s.to_owned()),
                translated_text:        extracted.translated_text.clone(),
                translated_to_lang:     extracted.translated_to_lang.clone(),
                audio_duration_seconds: extracted.audio.as_ref().and_then(|a| a.duration_seconds),
                audio_codec:            extracted.audio.as_ref().and_then(|a| a.codec.clone()),
                audio_sample_rate_hz:   extracted.audio.as_ref().and_then(|a| a.sample_rate_hz.map(|s| s as i32)),
                audio_channels:         extracted.audio.as_ref().and_then(|a| a.channels.map(|c| c as i32)),
                audio_bitrate_kbps:     extracted.audio.as_ref().and_then(|a| a.bitrate_kbps.map(|b| b as i32)),
                image_camera_make:      extracted.image_exif.as_ref().and_then(|e| e.camera_make.clone()),
                image_camera_model:     extracted.image_exif.as_ref().and_then(|e| e.camera_model.clone()),
                image_lens_model:       extracted.image_exif.as_ref().and_then(|e| e.lens_model.clone()),
                image_taken_at_unix:    extracted.image_exif.as_ref().and_then(|e| e.taken_at_unix),
                image_iso:              extracted.image_exif.as_ref().and_then(|e| e.iso.map(|i| i as i32)),
                multivec_packed: None,
                multivec_n_tokens: None,
                url: None,
                embedding_omni: None,
                embedding_vit: None,
                container,
            };
            let stats = pipeline.ingest_verified_document_for_occurrence(raw, path.clone(), doc_id.clone())
                .await.map_err(|e| format!("reingest: {e:#}"))?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "promoted": doc_id,
                        "location_uri": row.location_uri,
                        "ext": row.ext,
                        "chunks": stats.chunk_count,
                    })
                ),
                OutFormat::Text => {
                    println!(
                        "promoted to L3: {doc_id} ({} chunks, ext={})",
                        stats.chunk_count,
                        row.ext.as_deref().unwrap_or("?"),
                    );
                }
            }
        }
        IndexCmd::Purge { max_size, dry_run } => {
            let max_bytes = parse_size_str(&max_size)
                .map_err(|e| format!("--max-size: {e}"))?;
            let lance_dir = data_dir.join("lance");
            let current = crate::index::local_index::dir_size_bytes(&lance_dir);
            if current <= max_bytes {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({
                        "status": "already_within_cap",
                        "current_bytes": current,
                        "max_bytes": max_bytes,
                    })),
                    OutFormat::Text => println!(
                        "index is already within cap ({} ≤ {} bytes); nothing to do",
                        current, max_bytes
                    ),
                }
                return Ok(());
            }
            if dry_run {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({
                        "dry_run": true,
                        "current_bytes": current,
                        "max_bytes": max_bytes,
                        "excess_bytes": current.saturating_sub(max_bytes),
                    })),
                    OutFormat::Text => println!(
                        "dry-run: would purge up to {} bytes (current {}, cap {})",
                        current.saturating_sub(max_bytes), current, max_bytes
                    ),
                }
                return Ok(());
            }
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let (stripped, deleted, reclaimed) = local
                .purge_to_size(&lance_dir, max_bytes)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "stripped_rows": stripped,
                    "deleted_rows":  deleted,
                    "bytes_reclaimed": reclaimed,
                    "final_bytes": crate::index::local_index::dir_size_bytes(&lance_dir),
                })),
                OutFormat::Text => println!(
                    "purge done — stripped {stripped} rows, deleted {deleted} rows, reclaimed {reclaimed} bytes"
                ),
            }
        }

        IndexCmd::L1Only { path, owner_id, follow_symlinks } => {
            // Walk `path` recursively; for each file: compute sha256 + L1
            // metadata and write a thin manifest row.  If cloud-backup push
            // is configured, also enqueue `cb_manifest_push` +
            // `cb_file_upload` outbox entries so the VPS can extract
            // full_text from the bytes.
            use sha2::{Digest, Sha256};

            let cfg = crate::index::config_persist::load(&data_dir);
            let cb_push_enabled = cfg.cloud_backup_push_manifests_enabled
                && cfg.cloud_backup_url.as_deref().map(|s| !s.is_empty()).unwrap_or(false);

            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| e.to_string())?;
            let pipeline = crate::index::ingest::IngestPipeline::new(
                std::sync::Arc::new(fts),
                std::sync::Arc::new(local),
                None, // L1-only: no embedder needed
                crate::index::ingest::IngestConfig::default(),
            );
            let mgr_opt = if cb_push_enabled {
                crate::sync::SyncManager::open(&data_dir).ok()
            } else { None };

            let owner = if owner_id.is_empty() {
                uuid::Uuid::nil().to_string()
            } else { owner_id.clone() };

            let mut total_scanned = 0usize;
            let mut total_written = 0usize;
            let mut total_enqueued = 0usize;

            for fp in crate::fs_walk::collect_files(&path, follow_symlinks).files {
                total_scanned += 1;

                let meta = match std::fs::metadata(&fp) {
                    Ok(m) => m,
                    Err(_) => continue,
                };
                let mtime_unix = meta.modified().ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs() as i64);
                let file_size = meta.len() as i64;
                let filename = fp.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let ext = fp.extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let parent_dir = fp.parent()
                    .and_then(|d| d.to_str())
                    .map(|s| s.to_owned());

                let bytes = match std::fs::read(&fp) {
                    Ok(b) => b,
                    Err(_) => continue,
                };
                let mut h = Sha256::new();
                h.update(&bytes);
                let sha256 = hex::encode(h.finalize());

                let loc = crate::index::location::FileLocation::Local {
                    user_id: uuid::Uuid::parse_str(&owner).unwrap_or(uuid::Uuid::nil()),
                    machine_id: uuid::Uuid::nil(),
                    path: fp.to_path_buf(),
                };

                let raw = crate::index::ingest::RawDocument {
                    full_text: String::new(),
                    full_text_md: String::new(),
                    headings: Vec::new(),
                    title: None,
                    author: None,
                    year: None,
                    filename: filename.clone(),
                    ext: ext.clone(),
                    language: String::new(),
                    source_hash: sha256.clone(),
                    location_uri: loc.to_uri(),
                    owner_id: owner.clone(),
                    tags: Vec::new(),
                    mtime_unix,
                    images_indexed: false,
                    file_size: Some(file_size),
                    volume_id: crate::volume::volume_id_for_path(fp.as_path()),
                    parent_dir: parent_dir.clone(),
                    translated_text: None,
                    translated_to_lang: None,
                    audio_duration_seconds: None,
                    audio_codec: None,
                    audio_sample_rate_hz: None,
                    audio_channels: None,
                    audio_bitrate_kbps: None,
                    image_camera_make: None,
                    image_camera_model: None,
                    image_lens_model: None,
                    image_taken_at_unix: None,
                    image_iso: None,
                    multivec_packed: None,
                    multivec_n_tokens: None,
                    url: None,
                    embedding_omni: None,
                    embedding_vit: None,
                    container: None,
                };

                if pipeline.ingest_document(raw.clone()).await.is_ok() {
                    total_written += 1;
                }

                if let Some(ref mgr) = mgr_opt {
                    let row = crate::sync::cloud_backup::ManifestRow::from_raw_document(&raw);
                    if let Ok(payload) = serde_json::to_string(&row) {
                        let _ = mgr.enqueue("cb_manifest_push", &payload);
                        let upload = serde_json::json!({
                            "sha256": sha256,
                            "path":   fp.to_string_lossy(),
                        });
                        if let Ok(s) = serde_json::to_string(&upload) {
                            let _ = mgr.enqueue("cb_file_upload", &s);
                        }
                        total_enqueued += 1;
                    }
                }
            }

            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "scanned":  total_scanned,
                    "written":  total_written,
                    "enqueued": total_enqueued,
                })),
                OutFormat::Text => println!(
                    "l1-only scan done — scanned {total_scanned}, written {total_written}, enqueued {total_enqueued}"
                ),
            }
        }
        IndexCmd::UrlDuplicates { limit } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let groups = local.url_duplicates(limit).await.map_err(|e| e.to_string())?;
            if groups.is_empty() {
                match out {
                    OutFormat::Json => println!("[]"),
                    OutFormat::Text => println!("No URL duplicates found."),
                }
            } else {
                match out {
                    OutFormat::Json => {
                        println!("{}", serde_json::to_string_pretty(&groups).unwrap_or_default());
                    }
                    OutFormat::Text => {
                        println!("{} duplicate groups:\n", groups.len());
                        for g in &groups {
                            println!("  {} ({} copies)", g.url, g.count);
                            for item in &g.items {
                                println!("    - {} ({})", item.title.as_deref().unwrap_or("untitled"), item.location_uri);
                            }
                            println!();
                        }
                    }
                }
            }
        }
        IndexCmd::Cluster { k } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let clusters = local.cluster_documents(k)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&clusters).unwrap_or_default());
                }
                OutFormat::Text => {
                    if clusters.is_empty() {
                        println!("No documents with embeddings to cluster.");
                    } else {
                        for c in &clusters {
                            println!("Cluster {} — {} ({} docs)", c.id + 1, c.name, c.doc_count);
                            for t in &c.sample_titles {
                                println!("  · {}", t);
                            }
                        }
                    }
                }
            }
        }
        IndexCmd::TagFacets { limit } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await
                .map_err(|e| e.to_string())?;
            let facets = local.tag_facets(&Default::default(), limit)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&facets).unwrap_or_default());
                }
                OutFormat::Text => {
                    if facets.is_empty() {
                        println!("No tags found.");
                    } else {
                        for f in &facets {
                            println!("  {:>6}  {}", f.count, f.tag);
                        }
                    }
                }
            }
        }
        IndexCmd::MountCidx { path } => {
            let idx = crate::index::LocalIndex::open_cidx(&path)
                .await.map_err(|e| e.to_string())?;
            let docs = idx.count_docs().await.map_err(|e| e.to_string())?;
            let chunks = idx.count().await.map_err(|e| e.to_string())?;
            let fts_dir = path.join("fts");
            let has_fts = fts_dir.exists();
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "path": path.display().to_string(),
                    "docs": docs,
                    "chunks": chunks,
                    "has_fts": has_fts,
                })),
                OutFormat::Text => println!(
                    "mounted {}: {} docs, {} chunks{}",
                    path.display(), docs, chunks,
                    if has_fts { ", FTS available" } else { "" }
                ),
            }
        }
        IndexCmd::SearchCidx { path, query, limit } => {
            let idx = crate::index::LocalIndex::open_cidx(&path)
                .await.map_err(|e| e.to_string())?;
            let fts_dir = path.join("fts");
            let fts = if fts_dir.exists() {
                crate::index::FtsIndex::open_or_create(&fts_dir).ok()
            } else {
                None
            };
            if let Some(fts) = fts {
                let hits = fts.search(&query, &Default::default(), limit)
                    .map_err(|e| e.to_string())?;
                let doc_ids: Vec<String> = hits.iter().map(|h| h.doc_id.clone()).collect();
                let batches = idx.fetch_by_doc_ids(&doc_ids).await.map_err(|e| e.to_string())?;
                let empty = std::collections::HashMap::<String, f32>::new();
                let rows = crate::index::local_index::batches_to_search_results_with_scores(&batches, &empty)
                    .map_err(|e| e.to_string())?;
                match out {
                    OutFormat::Json => println!("{}", serde_json::to_string_pretty(&rows).unwrap_or_default()),
                    OutFormat::Text => {
                        println!("{} results from .cidx:", rows.len());
                        for r in &rows {
                            println!("  {} — {}", r.filename.as_deref().unwrap_or("?"), r.location_uri);
                        }
                    }
                }
            } else {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({"error": "no FTS index in cidx"})),
                    OutFormat::Text => println!("No FTS index found in {}; use --include-fts when exporting.", path.display()),
                }
            }
        }
        IndexCmd::ListModels => {
            #[cfg(feature = "crispembed")]
            {
                let models = crispembed::CrispEmbed::list_models();
                match out {
                    OutFormat::Json => {
                        let entries: Vec<serde_json::Value> = models.iter().map(|m| {
                            serde_json::json!({
                                "name": m.name,
                                "desc": m.desc,
                                "filename": m.filename,
                                "size": m.size,
                            })
                        }).collect();
                        println!("{}", serde_json::to_string_pretty(&entries).unwrap_or_default());
                    }
                    OutFormat::Text => {
                        if models.is_empty() {
                            println!("No models in registry.");
                        } else {
                            for m in &models {
                                println!("  {:<30} {} ({})", m.name, m.desc, m.size);
                            }
                        }
                    }
                }
            }
            #[cfg(not(feature = "crispembed"))]
            {
                match out {
                    OutFormat::Json => println!("[]"),
                    OutFormat::Text => println!("CrispEmbed not compiled in; no model registry available."),
                }
            }
        }
        IndexCmd::Versions { doc_id, path } => {
            let store = crate::index::versioning::VersionStore::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;
            let versions = store.get_versions(doc_id.as_deref(), path.as_deref())
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&versions).unwrap_or_default()),
                OutFormat::Text => {
                    if versions.is_empty() { println!("No version history found."); }
                    else {
                        for v in &versions {
                            println!("v{} — {} ({})", v.version_seq, v.doc_id,
                                v.title.as_deref().unwrap_or("untitled"));
                        }
                    }
                }
            }
        }
        IndexCmd::AuditLog { action, doc_id, limit } => {
            let log = crate::audit::AuditLog::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;
            let entries = log.query(None, action.as_deref(), doc_id.as_deref(), limit, 0)
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&entries).unwrap_or_default()),
                OutFormat::Text => {
                    if entries.is_empty() { println!("No audit entries."); }
                    else {
                        for e in &entries {
                            println!("[{}] {} {} — {}",
                                e.user_agent, e.action,
                                e.doc_id.as_deref().unwrap_or(""),
                                e.detail);
                        }
                    }
                }
            }
        }
        IndexCmd::RetentionRules => {
            let store = crate::index::retention::RetentionStore::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;
            let rules = store.list_rules().map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&rules).unwrap_or_default()),
                OutFormat::Text => {
                    if rules.is_empty() { println!("No retention rules."); }
                    else {
                        for r in &rules {
                            println!("{}: {} match={} archive={}d delete={}d {}",
                                r.id, r.name, r.match_value,
                                r.archive_after_days.unwrap_or(-1),
                                r.delete_after_days.unwrap_or(-1),
                                if r.enabled { "ON" } else { "OFF" });
                        }
                    }
                }
            }
        }
        IndexCmd::RetentionAdd { name, match_type, match_value, archive_after_days, delete_after_days } => {
            let store = crate::index::retention::RetentionStore::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;
            let id = store.add_rule(&name, &match_type, &match_value, archive_after_days, delete_after_days)
                .map_err(|e| e.to_string())?;
            eprintln!("Added retention rule #{id}: {name}");
        }
        IndexCmd::Compare { doc_id_a, doc_id_b } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            let text_a = local.fetch_full_text(&doc_id_a).await.map_err(|e| e.to_string())?;
            let text_b = local.fetch_full_text(&doc_id_b).await.map_err(|e| e.to_string())?;
            let result = crate::index::comparison::compare_texts(&text_a, &text_b);
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&result).unwrap_or_default()),
                OutFormat::Text => {
                    println!("Words A: {} | Words B: {} | Added: {} | Removed: {} | Changed: {:.1}%",
                        result.total_words_a, result.total_words_b,
                        result.added_words, result.removed_words,
                        result.changed_ratio * 100.0);
                }
            }
        }
        IndexCmd::EntityGraph { min_cooccurrence: _, max_nodes } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            let facets = local.tag_facets(&Default::default(), 500)
                .await.map_err(|e| e.to_string())?;
            // Filter to entity tags
            let entity_tags: Vec<_> = facets.into_iter()
                .filter(|f| f.tag.contains(':') && matches!(f.tag.split(':').next().unwrap_or(""), "person" | "org" | "loc" | "date"))
                .take(max_nodes)
                .collect();
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&entity_tags).unwrap_or_default()),
                OutFormat::Text => {
                    if entity_tags.is_empty() { println!("No entity tags found (run NER at ingest)."); }
                    else {
                        for t in &entity_tags { println!("  {} ({})", t.tag, t.count); }
                    }
                }
            }
        }
        #[cfg(feature = "desktop")]
        IndexCmd::Feed { url } => {
            let config = crate::index::config_persist::load(&data_dir);
            let proxy = cli_proxy_config(&config)?;
            let feed = crate::extractors::feed::fetch_and_parse_with_proxy(&url, &proxy).await
                .map_err(|e| format!("feed: {e}"))?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&feed).unwrap_or_default()),
                OutFormat::Text => {
                    println!("Feed: {}", feed.feed_title.as_deref().unwrap_or("(untitled)"));
                    println!("{} entries", feed.entries.len());
                    for e in feed.entries.iter().take(10) {
                        println!("  · {} — {}", e.title, e.url.as_deref().unwrap_or(""));
                    }
                }
            }
        }
        #[cfg(not(feature = "desktop"))]
        IndexCmd::Feed { .. } => {
            return Err("feed command requires --features desktop".into());
        }
        IndexCmd::Export { doc_id, to, out: out_path } => {
            let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            let text = local.fetch_full_text(&doc_id).await.map_err(|e| e.to_string())?;
            let title = doc_id.clone(); // Use doc_id as fallback title
            match to.as_str() {
                #[cfg(feature = "desktop")]
                "docx" => {
                    crate::extractors::export::export_to_docx(&title, &text, &out_path)
                        .map_err(|e| format!("docx export: {e}"))?;
                }
                #[cfg(feature = "desktop")]
                "html" => {
                    crate::extractors::export::export_to_html(&title, &text, &out_path)
                        .map_err(|e| format!("html export: {e}"))?;
                }
                _ => return Err(format!("Unknown export format: {to}. Use docx or html.")),
            }
            eprintln!("Exported → {}", out_path.display());
        }
    }
    Ok(())
}

/// Public wrapper for `parse_size_str` so Tauri commands can reuse it.
pub fn parse_size_str_pub(s: &str) -> Result<u64, String> {
    parse_size_str(s)
}

/// Parse a byte-count string with optional SI suffix (G / M / K).
fn parse_size_str(s: &str) -> Result<u64, String> {
    let s = s.trim();
    let (digits, suffix) = s.split_at(
        s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())
    );
    let base: u64 = digits.parse().map_err(|_| format!("not a number: {digits}"))?;
    let multiplier = match suffix.to_uppercase().as_str() {
        ""  | "B" => 1u64,
        "K" | "KB" => 1_000,
        "M" | "MB" => 1_000_000,
        "G" | "GB" => 1_000_000_000,
        "T" | "TB" => 1_000_000_000_000,
        other => return Err(format!("unknown suffix '{other}'; use K/M/G/T")),
    };
    Ok(base * multiplier)
}

// ── convert — office / e-book → Markdown ─────────────────────────────────

/// `crispsorter convert <FILE> [--out F] [--format md|text|headings]`.
///
/// The user-facing half of the anydoc integration: the ingest path converts
/// to feed the index, this converts to hand you the file. Same converter,
/// same output, so what you read here is what the index sees.
/// The PPTX-specific knobs, bundled so `cmd_convert` keeps a sane arity.
struct ConvertTuning {
    wrap_text: usize,
    no_comments: bool,
    no_notes: bool,
    xml_order: bool,
    /// `auto` | `native` | `anydoc` — see the `--engine` flag.
    engine: String,
}

fn cmd_convert(
    global_fmt: OutFormat,
    file: PathBuf,
    out: Option<PathBuf>,
    emit: String,
    tuning: ConvertTuning,
) -> Result<(), String> {
    use crate::extractors::convert::{self, ConvertOptions, Emit, Engine};

    let emit_kind = Emit::from_name(&emit).ok_or_else(|| format!("unknown --emit {emit}"))?;
    let engine = Engine::from_name(&tuning.engine)
        .ok_or_else(|| format!("unknown --engine {}", tuning.engine))?;

    // The slide knobs describe a model only the native reader has. Saying so
    // beats silently dropping them.
    if engine == Engine::Anydoc
        && (tuning.no_comments || tuning.no_notes || tuning.xml_order)
    {
        eprintln!(
            "[convert] --engine anydoc ignores --no-comments/--no-notes/--xml-order: \
             the generic converter models neither comments nor shape geometry"
        );
    }

    let opts = ConvertOptions {
        emit: emit_kind,
        engine,
        wrap_width: tuning.wrap_text,
        include_notes: !tuning.no_notes,
        include_comments: !tuning.no_comments,
        visual_order: !tuning.xml_order,
    };

    let result = convert::convert(&file, &opts, out.as_deref()).map_err(|e| format!("{e:#}"))?;

    if let Some(p) = &result.written_path {
        eprintln!(
            "[convert] wrote {p}{}",
            match result.slides {
                Some(n) => format!(" ({n} slides)"),
                None => String::new(),
            }
        );
        return Ok(());
    }

    let body = result.body.unwrap_or_default();
    match global_fmt {
        OutFormat::Json => {
            let payload = serde_json::json!({
                "file": file.display().to_string(),
                "ext": result.ext,
                "emit": emit,
                "engine": result.engine_used,
                "slides": result.slides,
                "headings": result.headings,
                "chars": body.chars().count(),
                "content": body,
            });
            println!("{}", serde_json::to_string_pretty(&payload).unwrap());
        }
        _ => println!("{body}"),
    }
    Ok(())
}


// ── watch (CLI↔GUI parity) ────────────────────────────────────────────────

#[cfg(feature = "desktop")]
fn cmd_watch(folder: PathBuf, _all_exts: bool) -> Result<(), String> {
    use notify::{RecommendedWatcher, RecursiveMode, Watcher, event::{EventKind, CreateKind, ModifyKind, RenameMode}};
    use std::sync::mpsc;

    let folder = folder.canonicalize().map_err(|e| format!("cannot resolve path: {e}"))?;
    if !folder.is_dir() {
        return Err(format!("not a directory: {}", folder.display()));
    }
    eprintln!("[watch] watching {} (Ctrl-C to stop)", folder.display());

    let (tx, rx) = mpsc::channel();
    let mut watcher = RecommendedWatcher::new(
        move |res: notify::Result<notify::Event>| {
            if let Ok(event) = res {
                let _ = tx.send(event);
            }
        },
        notify::Config::default(),
    ).map_err(|e| format!("watcher init failed: {e}"))?;

    watcher.watch(&folder, RecursiveMode::Recursive)
        .map_err(|e| format!("watch failed: {e}"))?;

    for event in rx {
        let dominated = matches!(
            event.kind,
            EventKind::Create(CreateKind::File)
                | EventKind::Create(CreateKind::Any)
                | EventKind::Modify(ModifyKind::Name(RenameMode::To))
                | EventKind::Modify(ModifyKind::Name(RenameMode::Both))
        );
        if !dominated { continue; }
        for path in &event.paths {
            let name = match path.file_name().and_then(|n| n.to_str()) {
                Some(n) => n,
                None => continue,
            };
            if name.starts_with('.') || name.ends_with('~') { continue; }
            let ext = match path.extension().and_then(|e| e.to_str()) {
                Some(e) => e.to_ascii_lowercase(),
                None => continue,
            };
            if matches!(ext.as_str(), "tmp" | "swp" | "swx" | "part" | "crdownload") {
                continue;
            }
            // Check it's a real file with size > 0
            if let Ok(m) = std::fs::metadata(path) {
                if m.is_file() && m.len() > 0 {
                    println!("{}", path.display());
                }
            }
        }
    }
    Ok(())
}

#[cfg(not(feature = "desktop"))]
fn cmd_watch(_folder: PathBuf, _all_exts: bool) -> Result<(), String> {
    Err("watch command requires --features desktop (notify crate)".to_string())
}

// ── pdf — page-level PDF manipulation ────────────────────────────────────

/// Parse a `page,x,y,w,h` rectangle spec into a **0-based** page index plus
/// the geometry in points from the page's bottom-left corner.
///
/// Shared by every `--rect`-taking pdf subcommand so they agree on what a
/// rectangle is and reject the same mistakes.
fn parse_page_rect(spec: &str) -> Result<(usize, f64, f64, f64, f64), String> {
    let parts: Vec<&str> = spec.split(',').map(|s| s.trim()).collect();
    if parts.len() != 5 {
        return Err(format!("--rect expects page,x,y,w,h (got {spec:?})"));
    }
    let num = |s: &str| -> Result<f64, String> {
        s.parse::<f64>().map_err(|_| format!("not a number: {s:?}"))
    };
    let page: usize = parts[0]
        .parse::<usize>()
        .map_err(|_| format!("not a page number: {:?}", parts[0]))?;
    if page == 0 {
        return Err("pages are 1-based".into());
    }
    Ok((page - 1, num(parts[1])?, num(parts[2])?, num(parts[3])?, num(parts[4])?))
}

/// Parse `r,g,b` with each component in 0.0–1.0.
fn parse_rgb(spec: &str) -> Result<[f64; 3], String> {
    let parts: Vec<&str> = spec.split(',').map(|s| s.trim()).collect();
    if parts.len() != 3 {
        return Err(format!("--color expects r,g,b (got {spec:?})"));
    }
    let mut rgb = [0.0f64; 3];
    for (i, p) in parts.iter().enumerate() {
        let v: f64 = p.parse().map_err(|_| format!("not a number: {p:?}"))?;
        if !(0.0..=1.0).contains(&v) {
            return Err(format!("colour components run 0.0–1.0 (got {v})"));
        }
        rgb[i] = v;
    }
    Ok(rgb)
}

fn cmd_pdf(out: OutFormat, cmd: PdfCmd) -> Result<(), String> {
    use crate::pdf_ops;
    match cmd {
        PdfCmd::Export { file, to, out: out_path } => {
            let pages = match to.as_str() {
                "docx" => crate::pdf_export::export_docx(&file, &out_path)?,
                _ => crate::pdf_export::export_text(&file, &to, &out_path)?,
            };
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "pages": pages, "format": to, "output": out_path,
                    "source": "text_layer",
                })),
                OutFormat::Text => println!("Exported {pages} text-layer page(s) to {}", out_path.display()),
            }
            Ok(())
        }
        PdfCmd::Apply { file, operations, out: out_path } => {
            let report = pdf_options::apply_recipe(&file, &operations, &out_path)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string(&report).map_err(|e| e.to_string())?),
                OutFormat::Text => println!("Applied {} edit(s); {} page(s) saved to {}", report.operations, report.pages, report.output),
            }
            Ok(())
        }
        PdfCmd::Info { file } => {
            let info = pdf_ops::pdf_info(&file)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&info).unwrap()),
                OutFormat::Text => {
                    println!("{} pages", info.page_count);
                    if let Some(ref t) = info.title { println!("Title:    {t}"); }
                    if let Some(ref a) = info.author { println!("Author:   {a}"); }
                    if let Some(ref s) = info.subject { println!("Subject:  {s}"); }
                    if let Some(ref k) = info.keywords { println!("Keywords: {k}"); }
                    if let Some(ref p) = info.producer { println!("Producer: {p}"); }
                    if let Some(ref c) = info.creator { println!("Creator:  {c}"); }
                    for p in &info.pages {
                        println!("  Page {}: {:.0} x {:.0} pt, rot {}°", p.page_number, p.width_pt, p.height_pt, p.rotation);
                    }
                }
            }
            Ok(())
        }
        PdfCmd::Merge { files, out: out_path } => {
            let paths: Vec<&std::path::Path> = files.iter().map(|f| f.as_path()).collect();
            let total = pdf_ops::merge_pdfs(&paths, &out_path)?;
            eprintln!("Merged {} files → {} ({total} pages)", files.len(), out_path.display());
            Ok(())
        }
        PdfCmd::Documents { file, cut } => {
            let found = cli_find_documents(&file, cut)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&found).map_err(|e| e.to_string())?),
                _ => println!("{}", found.ranges()),
            }
            Ok(())
        }
        PdfCmd::Split { file, pages, documents, cut, out_dir } => {
            let ranges = match pages {
                Some(pages) if !documents => parse_split_ranges(&pages, pdf_ops::pdf_info(&file)?.page_count)?,
                _ => {
                    let found = cli_find_documents(&file, cut)?;
                    eprintln!("Found {} document(s): {}", found.documents.len(), found.ranges());
                    found.zero_based()
                }
            };
            let dir = out_dir.unwrap_or_else(|| file.parent().unwrap_or(std::path::Path::new(".")).to_path_buf());
            let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "doc".into());
            let outputs = pdf_ops::split_pdf(&file, &ranges, &dir, &stem)?;
            for o in &outputs { eprintln!("  → {o}"); }
            Ok(())
        }
        PdfCmd::Extract { file, pages, out: out_path } => {
            let info = pdf_ops::pdf_info(&file)?;
            let indices = parse_page_spec(&pages, info.page_count)?;
            pdf_ops::extract_pages(&file, &indices, &out_path)?;
            eprintln!("Extracted {} pages → {}", indices.len(), out_path.display());
            Ok(())
        }
        PdfCmd::Remove { file, pages, out: out_path } => {
            let info = pdf_ops::pdf_info(&file)?;
            let indices = parse_page_spec(&pages, info.page_count)?;
            pdf_ops::remove_pages(&file, &indices, &out_path)?;
            eprintln!("Removed {} pages → {}", indices.len(), out_path.display());
            Ok(())
        }
        PdfCmd::Reorder { file, order, out: out_path } => {
            let info = pdf_ops::pdf_info(&file)?;
            let new_order = parse_page_spec(&order, info.page_count)?;
            pdf_ops::reorder_pages(&file, &new_order, &out_path)?;
            eprintln!("Reordered → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Rotate { file, pages, degrees, out: out_path } => {
            let info = pdf_ops::pdf_info(&file)?;
            let indices = match pages {
                Some(spec) => parse_page_spec(&spec, info.page_count)?,
                None => (0..info.page_count).collect(),
            };
            pdf_ops::rotate_pages(&file, &indices, degrees, &out_path)?;
            eprintln!("Rotated {} pages by {degrees}° → {}", indices.len(), out_path.display());
            Ok(())
        }
        PdfCmd::Crop { file, pages, rect, out: out_path } => {
            let info = pdf_ops::pdf_info(&file)?;
            let indices = match pages {
                Some(spec) => parse_page_spec(&spec, info.page_count)?,
                None => (0..info.page_count).collect(),
            };
            let parts: Vec<f64> = rect.split(',').map(|s| s.trim().parse::<f64>().map_err(|_| format!("bad rect: {rect}"))).collect::<Result<_, _>>()?;
            if parts.len() != 4 { return Err("rect must be x,y,w,h".into()); }
            pdf_ops::crop_pages(&file, &indices, parts[0], parts[1], parts[2], parts[3], &out_path)?;
            eprintln!("Cropped {} pages → {}", indices.len(), out_path.display());
            Ok(())
        }
        PdfCmd::Number { file, out: out_path, position, font_size, style, start, skip_first } => {
            let config = pdf_ops::PageNumberConfig { position, font_size, format: style, start_number: start, skip_first };
            pdf_ops::add_page_numbers(&file, &config, &out_path)?;
            eprintln!("Added page numbers → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Watermark { file, text, out: out_path, font_size, angle, opacity } => {
            let config = pdf_ops::WatermarkConfig { text, font_size, angle, opacity, color: [0.5, 0.5, 0.5] };
            pdf_ops::add_watermark(&file, &config, None, &out_path)?;
            eprintln!("Added watermark → {}", out_path.display());
            Ok(())
        }
        PdfCmd::InsertBlank { file, at, out: out_path } => {
            if at < 1 { return Err("--at must be >= 1".into()); }
            pdf_ops::insert_blank_page(&file, at - 1, 612.0, 792.0, &out_path)?;
            eprintln!("Inserted blank page at position {at} → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Metadata { file, out: out_path, title, author, subject, keywords } => {
            let edits = pdf_ops::MetadataEdit { title, author, subject, keywords };
            pdf_ops::edit_metadata(&file, &edits, &out_path)?;
            eprintln!("Updated metadata → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Decrypt { file, password, out: out_path } => {
            pdf_ops::decrypt_pdf(&file, &password, &out_path)?;
            eprintln!("Decrypted → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Encrypt { file, owner_password, user_password, out: out_path, no_print, no_copy, no_modify, legacy_rc4 } => {
            let config = pdf_ops::EncryptConfig {
                owner_password,
                user_password,
                allow_print: !no_print,
                allow_copy: !no_copy,
                allow_modify: !no_modify,
                allow_annotate: !no_modify,
                allow_fill_forms: true,
                allow_assemble: !no_modify,
                allow_high_quality_print: !no_print,
                // AES-256 unless the caller asks for the legacy handler.
                algorithm: if legacy_rc4 {
                    pdf_ops::EncryptionAlgorithm::Rc4_128
                } else {
                    pdf_ops::EncryptionAlgorithm::Aes256
                },
            };
            pdf_ops::encrypt_pdf(&file, &config, &out_path)?;
            eprintln!("Encrypted → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Sanitise { file, out: out_path } => {
            let stripped = pdf_ops::sanitise_pdf(&file, &out_path)?;
            if stripped.is_empty() {
                eprintln!("No hidden metadata found → {}", out_path.display());
            } else {
                eprintln!("Stripped: {} → {}", stripped.join(", "), out_path.display());
            }
            Ok(())
        }
        PdfCmd::IsEncrypted { file } => {
            let enc = pdf_ops::is_encrypted(&file)?;
            println!("{}", if enc { "encrypted" } else { "not encrypted" });
            Ok(())
        }
        PdfCmd::Redact { file, patterns, out: out_path } => {
            let pats: Vec<String> = patterns.split(',').map(|s| s.trim().to_string()).collect();
            let count = pdf_ops::redact_text_patterns(&file, &pats, &out_path)?;
            eprintln!("Blacked out {count} pattern(s) → {}", out_path.display());
            eprintln!(
                "WARNING: visual only. The page text was NOT removed and is still \
                 extractable. Use `pdf redact-regions` to remove it."
            );
            Ok(())
        }
        PdfCmd::RedactRegions { file, rects, out: out_path } => {
            let mut specs = Vec::with_capacity(rects.len());
            for r in &rects {
                let (page, x, y, w, h) = parse_page_rect(r)?;
                specs.push(pdf_ops::RedactionSpec { page, x, y, w, h });
            }
            let report = crate::pdf_redact::redact_regions_hard(&file, &specs, &out_path)?;
            eprintln!(
                "Removed {} glyph(s) across {} page(s) → {}",
                report.glyphs_removed,
                report.pages_changed,
                out_path.display()
            );
            if report.runs_dropped > 0 {
                eprintln!("{} composite-font run(s) removed whole.", report.runs_dropped);
            }
            for w in &report.warnings {
                eprintln!("WARNING: {w}");
            }
            Ok(())
        }
        PdfCmd::SubstituteText { file, find, replace, out: out_path } => {
            let subs = vec![crate::pdf_text_edit::Substitution { find, replace }];
            let report = crate::pdf_text_edit::substitute_text(&file, &subs, &out_path)?;
            eprintln!(
                "Replaced {} occurrence(s) across {} page(s) → {}",
                report.replacements, report.pages_changed, out_path.display()
            );
            if report.skipped > 0 {
                eprintln!("{} occurrence(s) left alone.", report.skipped);
            }
            for w in &report.warnings {
                eprintln!("WARNING: {w}");
            }
            Ok(())
        }
        PdfCmd::Annotations { file } => {
            let annots = crate::pdf_annots::read_annotations_from_path(&file)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&annots).unwrap()),
                OutFormat::Text => {
                    println!("{} annotation(s)", annots.len());
                    for a in &annots {
                        println!(
                            "  p{} {:<10} {:>7.1},{:<7.1} {}",
                            a.page + 1, a.ann_type, a.x, a.y,
                            a.text.lines().next().unwrap_or("")
                        );
                    }
                }
            }
            Ok(())
        }
        PdfCmd::ExportAnnotations { file, to, out: out_path } => {
            let count = crate::pdf_annots::export_annotations(&file, &to, &out_path)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({"annotations":count, "format":to, "output":out_path})),
                OutFormat::Text => println!("Exported {count} annotation(s) to {}", out_path.display()),
            }
            Ok(())
        }
        PdfCmd::FormFields { file } => {
            let fields = crate::pdf_forms::read_fields_from_path(&file)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&fields).unwrap()),
                OutFormat::Text => {
                    println!("{} field(s)", fields.len());
                    for f in &fields {
                        println!(
                            "  {:<28} {:<9} {}",
                            f.name,
                            format!("{:?}", f.kind).to_lowercase(),
                            f.value.as_deref().unwrap_or("")
                        );
                    }
                }
            }
            Ok(())
        }
        PdfCmd::FlattenForm { file, out: out_path } => {
            let n = crate::pdf_forms::flatten_form(&file, &out_path)?;
            eprintln!("Flattened {n} field(s) → {}", out_path.display());
            Ok(())
        }
        PdfCmd::FillForm { file, set, out: out_path } => {
            let mut values = std::collections::HashMap::new();
            for pair in &set {
                let (k, v) = pair.split_once('=').ok_or_else(|| {
                    format!("--set expects name=value (got {pair:?})")
                })?;
                values.insert(k.trim().to_string(), v.to_string());
            }
            let n = crate::pdf_forms::fill_fields(&file, &values, &out_path)?;
            eprintln!("Filled {n} field(s) → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Overprint { file, rect, text, font_size, out: out_path } => {
            let (page, x, y, w, h) = parse_page_rect(&rect)?;
            let spec = crate::pdf_text_edit::OverprintSpec {
                page, x, y, w, h,
                text, font_size,
                ..Default::default()
            };
            let n = crate::pdf_text_edit::overprint(&file, &[spec], &out_path)?;
            eprintln!("Overprinted {n} region(s) → {}", out_path.display());
            eprintln!("NOTE: this covers the old text; it is still in the file. \
Use `pdf redact-regions` first if it must be removed.");
            Ok(())
        }
        PdfCmd::ImportAnnotations { file, doc_id, data_dir } => {
            let dir = resolve_data_dir(data_dir)?;
            let store = crate::index::annotations::AnnotationStore::open_or_create(&dir)
                .map_err(|e| e.to_string())?;
            let id = doc_id.unwrap_or_else(|| file.to_string_lossy().to_string());
            let annots = crate::pdf_annots::read_annotations_from_path(&file)?;
            let n = crate::pdf_annots::import_into_store(&store, &id, &annots)?;
            eprintln!("Imported {n} of {} annotation(s) under {id}", annots.len());
            Ok(())
        }
        PdfCmd::StampAnnotations { file, doc_id, out: out_path, data_dir } => {
            let dir = resolve_data_dir(data_dir)?;
            let store = crate::index::annotations::AnnotationStore::open_or_create(&dir)
                .map_err(|e| e.to_string())?;
            let id = doc_id.unwrap_or_else(|| file.to_string_lossy().to_string());
            let n = crate::pdf_annots::export_from_store(&store, &id, &file, &out_path)?;
            eprintln!("Wrote {n} annotation(s) → {}", out_path.display());
            Ok(())
        }
        PdfCmd::KindleBooks { file } => {
            let titles = crate::kindle_import::tauri_commands::kindle_list_books_sync(&file)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&titles).unwrap()),
                OutFormat::Text => {
                    println!("{} book(s)", titles.len());
                    for t in &titles { println!("  {t}"); }
                }
            }
            Ok(())
        }
        PdfCmd::KindleImport { file, doc_id, title, document, data_dir } => {
            let dir = resolve_data_dir(data_dir)?;
            let store = crate::index::annotations::AnnotationStore::open_or_create(&dir)
                .map_err(|e| e.to_string())?;
            let text = std::fs::read_to_string(&file)
                .map_err(|e| format!("read {}: {e}", file.display()))?;
            let doc_text = match &document {
                Some(p) => Some(crate::kindle_import::document_text_for(p)?),
                None => None,
            };
            let summary = crate::kindle_import::import_clippings(
                &store, &text, &doc_id, title.as_deref(), doc_text.as_deref(),
                crate::kindle_import::DEFAULT_MIN_SCORE,
            )?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&summary).unwrap()),
                OutFormat::Text => {
                    eprintln!(
                        "Parsed {} → {} after dedupe → imported {} ({} matched, {} fuzzy, {} already present)",
                        summary.parsed, summary.deduped, summary.imported,
                        summary.matched, summary.fuzzy_matched, summary.duplicates_skipped
                    );
                    if document.is_none() {
                        eprintln!("NOTE: no --document given, so highlights import unpositioned.");
                    }
                }
            }
            Ok(())
        }
        PdfCmd::Sign { file, cert, password, out: out_path, reason, location } => {
            let config = pdf_ops::SignConfig {
                cert_path: cert.to_string_lossy().into_owned(),
                cert_password: password,
                reason,
                location,
                contact: None,
            };
            pdf_ops::sign_pdf(&file, &config, &out_path)?;
            eprintln!("Signed → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Pdfa { file, out: out_path } => {
            pdf_ops::convert_to_pdfa(&file, &out_path)?;
            eprintln!("PDF/A-2b metadata added → {}", out_path.display());
            Ok(())
        }
        PdfCmd::Compress {
            file, out: out_path, no_object_streams, no_stream_compression,
            max_objects_per_stream,
        } => {
            let options = crate::pdf_compress::CompressOptions {
                compress_streams: !no_stream_compression,
                use_object_streams: !no_object_streams,
                max_objects_per_stream,
            };
            let report = crate::pdf_compress::compress_pdf(&file, &options, &out_path)?;
            match out {
                OutFormat::Json => {
                    let payload = serde_json::json!({
                        "bytes_before": report.bytes_before,
                        "bytes_after": report.bytes_after,
                        "streams_compressed": report.streams_compressed,
                        "used_object_streams": report.used_object_streams,
                        "savings_ratio": report.savings_ratio(),
                        "out": out_path.display().to_string(),
                    });
                    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
                }
                OutFormat::Text => {
                    eprintln!(
                        "{} → {} bytes ({:.1}% smaller), {} stream(s) deflated{} → {}",
                        report.bytes_before,
                        report.bytes_after,
                        report.savings_ratio() * 100.0,
                        report.streams_compressed,
                        if report.used_object_streams { ", object streams used" } else { "" },
                        out_path.display()
                    );
                    if report.bytes_after >= report.bytes_before {
                        eprintln!(
                            "NOTE: the file did not shrink — its streams were already \
                             compressed. The original is unchanged."
                        );
                    }
                }
            }
            Ok(())
        }
        PdfCmd::TextRegion {
            file, rect, text, font, size, align, vertical_align, line_height,
            padding, color, border, out: out_path,
        } => {
            use crate::pdf_text_region::{Align, TextRegion, VerticalAlign};
            let (page, x, y, w, h) = parse_page_rect(&rect)?;
            let region = TextRegion {
                page, x, y, w, h,
                text,
                font: crate::pdf_base14::Base14::from_name(&font).ok_or_else(|| {
                    format!(
                        "unknown --font {font:?} — one of: {}",
                        crate::pdf_base14::Base14::NAMES.join(", ")
                    )
                })?,
                font_size: size,
                color: parse_rgb(&color)?,
                align: match align.as_str() {
                    "left" => Align::Left,
                    "center" => Align::Center,
                    "right" => Align::Right,
                    "justify" => Align::Justify,
                    other => return Err(format!("unknown --align {other:?}")),
                },
                vertical_align: match vertical_align.as_str() {
                    "top" => VerticalAlign::Top,
                    "middle" => VerticalAlign::Middle,
                    "bottom" => VerticalAlign::Bottom,
                    other => return Err(format!("unknown --valign {other:?}")),
                },
                line_height,
                padding,
                draw_border: border,
            };
            let reports =
                crate::pdf_text_region::draw_region(&file, &[region], &out_path)?;
            let report = reports.into_iter().next().unwrap_or_default();
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&report).unwrap());
                }
                OutFormat::Text => {
                    eprintln!(
                        "Drew {} line(s) → {}",
                        report.lines,
                        out_path.display()
                    );
                    if report.overflow {
                        eprintln!(
                            "WARNING: {} line(s) did not fit and were NOT drawn — \
                             enlarge the box or reduce --size.",
                            report.lines_dropped
                        );
                    }
                    if !report.unsupported_chars.is_empty() {
                        let chars: String = report.unsupported_chars.iter().collect();
                        eprintln!(
                            "WARNING: {font} has no glyph for: {chars} — those \
                             characters were not drawn."
                        );
                    }
                }
            }
            Ok(())
        }
        PdfCmd::Linearize { file, out: out_path } => {
            #[cfg(feature = "pdf-zpdf")]
            {
                let before = std::fs::metadata(&file).map(|m| m.len()).unwrap_or(0);
                pdf_ops::linearize_pdf(&file, &out_path)?;
                let after = std::fs::metadata(&out_path).map(|m| m.len()).unwrap_or(0);
                eprintln!(
                    "Linearized {before} → {after} bytes → {}",
                    out_path.display()
                );
                eprintln!(
                    "NOTE: the hint stream carries valid offsets but no per-page detail; \
                     readers treat hints as advisory."
                );
                Ok(())
            }
            #[cfg(not(feature = "pdf-zpdf"))]
            {
                let _ = out_path;
                Err(format!(
                    "linearizing {} needs a build with `--features pdf-zpdf`. \
                     Nothing was written.",
                    file.display()
                ))
            }
        }
        PdfCmd::Repair { file, out: out_path } => {
            #[cfg(feature = "pdf-zpdf")]
            {
                let pages = pdf_ops::repair_pdf(&file, &out_path)?;
                eprintln!(
                    "Recovered {pages} page(s) → {}",
                    out_path.display()
                );
                eprintln!(
                    "NOTE: recovery is best-effort. Compare the page count and the text \
                     against what you expect before discarding the original."
                );
                Ok(())
            }
            #[cfg(not(feature = "pdf-zpdf"))]
            {
                let _ = out_path;
                Err(format!(
                    "repairing {} needs a build with `--features pdf-zpdf`. \
                     Nothing was written.",
                    file.display()
                ))
            }
        }
        PdfCmd::Text { file, out: out_path } => {
            let doc = crate::extractors::extract_text_from_path(&file)
                .map_err(|e| format!("extract {}: {e:#}", file.display()))?;
            // An empty result from a scan is the normal case, not an error —
            // but silently printing nothing looks like a failure, so say
            // which command does read pixels.
            if doc.full_text.trim().is_empty() {
                eprintln!(
                    "NOTE: no text layer found. If this is a scan, run \
                     `crispsorter ocr {}` instead.",
                    file.display()
                );
            }
            if let Some(p) = out_path {
                crate::pdf_ops::publish_bytes(&p, doc.full_text.as_bytes())?;
                eprintln!(
                    "{} char(s) → {}",
                    doc.full_text.chars().count(),
                    p.display()
                );
                return Ok(());
            }
            match out {
                OutFormat::Json => {
                    let payload = serde_json::json!({
                        "file": file.display().to_string(),
                        "ext": doc.ext,
                        "language": doc.language,
                        "chars": doc.full_text.chars().count(),
                        "headings": doc.headings,
                        "text": doc.full_text,
                    });
                    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
                }
                OutFormat::Text => {
                    print!("{}", doc.full_text);
                    if !doc.full_text.ends_with('\n') {
                        println!();
                    }
                }
            }
            Ok(())
        }
        PdfCmd::Signatures { file } => {
            let sigs = pdf_ops::detect_signatures(&file)?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&sigs).unwrap_or_default()),
                OutFormat::Text => {
                    if sigs.is_empty() {
                        println!("No digital signatures found.");
                    } else {
                        for (i, s) in sigs.iter().enumerate() {
                            println!("Signature {}:", i + 1);
                            if let Some(ref n) = s.name { println!("  Signer:     {n}"); }
                            if let Some(ref r) = s.reason { println!("  Reason:     {r}"); }
                            if let Some(ref l) = s.location { println!("  Location:   {l}"); }
                            if let Some(ref d) = s.date { println!("  Date:       {d}"); }
                            if let Some(ref f) = s.filter { println!("  Filter:     {f}"); }
                            if let Some(ref sf) = s.sub_filter { println!("  Sub-filter: {sf}"); }
                            if let Some(p) = s.page { println!("  Page:       {p}"); }
                            println!("  ByteRange:  {}", if s.has_byte_range { "yes" } else { "no" });
                        }
                    }
                }
            }
            Ok(())
        }
    }
}

// ── sync (P13.7 Step 5 — cloud-backup HTTP target) ────────────────────────

fn cmd_sync(out: OutFormat, data_dir: Option<PathBuf>, cmd: SyncCmd) -> Result<(), String> {
    let data_dir = resolve_data_dir(data_dir)?;
    if !data_dir.exists() {
        return Err(format!(
            "data dir not found: {} — run the GUI once to initialise the index",
            data_dir.display()
        ));
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio runtime: {e}"))?;
    rt.block_on(cmd_sync_async(out, &data_dir, cmd))
}

async fn cmd_sync_async(
    out: OutFormat,
    data_dir: &std::path::Path,
    cmd: SyncCmd,
) -> Result<(), String> {
    match cmd {
        SyncCmd::Pair { cmd } => cmd_sync_pair(out, data_dir, cmd).await,
        SyncCmd::CloudBackup { cmd } => cmd_sync_cloud_backup(out, data_dir, cmd).await,
        SyncCmd::BackupJob { cmd } => cmd_sync_backup_job(out, data_dir, cmd).await,
    }
}

fn parse_backup_schedule(raw: &str) -> Result<crate::sync::backup_state::BackupSchedule, String> {
    use crate::sync::backup_state::BackupSchedule;
    if raw == "manual" {
        return Ok(BackupSchedule::Manual);
    }
    if let Some(minutes) = raw.strip_prefix("interval:") {
        return minutes.parse::<u64>()
            .map(|minutes| BackupSchedule::IntervalMinutes { minutes })
            .map_err(|_| "schedule must be manual, interval:<minutes>, or daily:HH:MM".into());
    }
    if let Some(time) = raw.strip_prefix("daily:") {
        let (hour, minute) = time.split_once(':')
            .ok_or("schedule must be manual, interval:<minutes>, or daily:HH:MM")?;
        let hour = hour.parse::<u8>().map_err(|_| "invalid daily hour")?;
        let minute = minute.parse::<u8>().map_err(|_| "invalid daily minute")?;
        return Ok(BackupSchedule::Daily { hour, minute });
    }
    Err("schedule must be manual, interval:<minutes>, or daily:HH:MM".into())
}

async fn cmd_sync_backup_job(
    out: OutFormat,
    data_dir: &std::path::Path,
    cmd: BackupJobCmd,
) -> Result<(), String> {
    let store = crate::sync::backup_state::BackupState::open(data_dir)
        .map_err(|e| e.to_string())?;
    match cmd {
        BackupJobCmd::List => {
            let jobs = store.list_jobs().map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&jobs).unwrap()),
                OutFormat::Text => for job in jobs {
                    println!("{}  {} → {}  {:?}  {}",
                        job.id, job.source_root, job.remote_root, job.schedule,
                        if job.enabled { "enabled" } else { "disabled" });
                },
            }
        }
        BackupJobCmd::Upsert { id, source_root, drive_id, remote_root, schedule,
            retention_count, no_verify, disabled } => {
            let job = crate::sync::backup_state::BackupJob {
                id, source_root, drive_id, remote_root,
                schedule: parse_backup_schedule(&schedule)?, retention_count,
                verify_integrity: !no_verify, enabled: !disabled,
                last_run_at: None, last_status: None, updated_at: 0,
            };
            let saved = store.upsert_job(job).map_err(|e| e.to_string())?;
            if matches!(out, OutFormat::Json) {
                println!("{}", serde_json::to_string_pretty(&saved).unwrap());
            } else {
                println!("saved backup job {}", saved.id);
            }
        }
        BackupJobCmd::Delete { id } => {
            let deleted = store.delete_job(&id).map_err(|e| e.to_string())?;
            if matches!(out, OutFormat::Json) {
                println!("{}", serde_json::json!({"id": id, "deleted": deleted}));
            } else {
                println!("{} {}", if deleted { "deleted" } else { "not found" }, id);
            }
        }
        BackupJobCmd::Runs { job_id, limit } => {
            let runs = store.list_runs(&job_id, limit.min(100)).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&runs).unwrap()),
                OutFormat::Text => for run in runs {
                    println!("{}  {:?}  {}/{} completed  {} bytes{}",
                        run.id, run.status, run.completed, run.planned, run.bytes,
                        run.error.as_deref().map(|e| format!("  error: {e}")).unwrap_or_default());
                },
            }
        }
        BackupJobCmd::Run { job_id, dry_run } => {
            use crate::drives::DriveRegistry;
            use crate::sync::transfer_queue::TransferQueue;
            use sha2::{Digest, Sha256};
            use std::sync::Arc;

            let job = store.job(&job_id).map_err(|e| e.to_string())?
                .ok_or_else(|| format!("backup job '{job_id}' not found"))?;
            let source = std::path::PathBuf::from(&job.source_root);
            if !source.is_dir() {
                return Err(format!("backup source is not a directory: {}", source.display()));
            }
            let mut files = Vec::new();
            collect_backup_files(&source, &source, &mut files).map_err(|e| e.to_string())?;
            let snapshot = std::path::Path::new(&job.remote_root).join(backup_snapshot_date());
            if dry_run {
                emit_backup_run_plan(out, &job, &snapshot, files.len(), files.iter().map(|(_, s)| *s).sum());
                return Ok(());
            }

            let registry = DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == job.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", job.drive_id))?.clone();
            let drive: Arc<dyn crate::drives::CloudDrive> =
                Arc::from(cli_instantiate_drive(data_dir, &config)?);
            let capabilities = drive.probed_capabilities();
            if !capabilities.write || (job.verify_integrity && !capabilities.stat) {
                return Err(format!("drive '{}' lacks required write/stat capability", job.drive_id));
            }
            let run = store.start_run(&job.id, files.len() as u64).map_err(|e| e.to_string())?;
            let queue = TransferQueue::shared();
            let mut completed = 0u64;
            let mut bytes = 0u64;
            let mut failed = 0u64;
            for (relative, size) in files {
                let local = source.join(&relative);
                let data = match std::fs::read(&local) {
                    Ok(data) => data,
                    Err(error) => { failed += 1; let _ = store.fail_run(&run.id, &error.to_string()); break; }
                };
                let local_hash = format!("{:x}", Sha256::digest(&data));
                let remote = snapshot.join(&relative);
                let transfer = queue.submit_drive_upload(
                    job.drive_id.clone(), Arc::clone(&drive), remote.clone(), data,
                );
                match transfer.handle.await {
                    Ok(Ok(_)) if !job.verify_integrity => { completed += 1; bytes += size; }
                    Ok(Ok(_)) => match drive.stat(&remote) {
                        Ok(stat) if stat.size == size => match drive.read_file(&remote) {
                            Ok(remote_data) if format!("{:x}", Sha256::digest(&remote_data)) == local_hash => {
                                completed += 1; bytes += size;
                            }
                            Ok(_) => { failed += 1; let _ = store.fail_run(&run.id, &format!("verification hash mismatch for {}", relative)); break; }
                            Err(error) => { failed += 1; let _ = store.fail_run(&run.id, &error.to_string()); break; }
                        },
                        Ok(stat) => { failed += 1; let _ = store.fail_run(&run.id, &format!("verification size mismatch for {}: expected {}, got {}", relative, size, stat.size)); break; }
                        Err(error) => { failed += 1; let _ = store.fail_run(&run.id, &error.to_string()); break; }
                    },
                    Ok(Err(error)) => { failed += 1; let _ = store.fail_run(&run.id, &error.to_string()); break; }
                    Err(error) => { failed += 1; let _ = store.fail_run(&run.id, &error.to_string()); break; }
                }
            }
            if failed > 0 {
                return Err(format!("backup job '{}' failed after {completed}/{} files", job.id, run.planned));
            }
            let finished = store.finish_run(&run.id, completed, 0, job.verify_integrity, bytes)
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&finished).unwrap()),
                OutFormat::Text => println!("backup job {} completed: {} file(s), {} bytes", job.id, completed, bytes),
            }
        }
        BackupJobCmd::Prune { job_id, apply } => {
            use crate::drives::DriveRegistry;
            let job = store.job(&job_id).map_err(|e| e.to_string())?
                .ok_or_else(|| format!("backup job '{job_id}' not found"))?;
            let registry = DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == job.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", job.drive_id))?.clone();
            let drive = cli_instantiate_drive(data_dir, &config)?;
            let entries = drive.list_dir(std::path::Path::new(&job.remote_root)).map_err(|e| e.to_string())?;
            let mut snapshots: Vec<_> = entries.into_iter()
                .filter(|entry| entry.is_dir && is_backup_snapshot(&entry.name))
                .map(|entry| entry.name).collect();
            snapshots.sort();
            let remove_count = snapshots.len().saturating_sub(job.retention_count as usize);
            let remove = &snapshots[..remove_count];
            if apply {
                for name in remove {
                    delete_remote_tree(drive.as_ref(), &std::path::Path::new(&job.remote_root).join(name))
                        .map_err(|e| e.to_string())?;
                }
            }
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "job_id": job.id, "apply": apply, "kept": snapshots.len().saturating_sub(remove_count),
                    "removed": remove, "retention_count": job.retention_count,
                })),
                OutFormat::Text => println!("backup job {} retention: {} snapshot(s) {}{}",
                    job.id, remove.len(), if apply { "deleted " } else { "would delete " }, remove.join(", ")),
            }
        }
        BackupJobCmd::SnapshotList { job_id, snapshot } => {
            use crate::drives::{self, DriveRegistry};
            let job = store.job(&job_id).map_err(|e| e.to_string())?
                .ok_or_else(|| format!("backup job '{job_id}' not found"))?;
            if !is_backup_snapshot(&snapshot) {
                return Err("snapshot must be a YYYY-MM-DD directory name".into());
            }
            let registry = DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == job.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", job.drive_id))?.clone();
            let drive = cli_instantiate_drive(data_dir, &config)?;
            let root = std::path::Path::new(&job.remote_root).join(&snapshot);
            let mut errors = Vec::new();
            let entries = drives::walk(drive.as_ref(), &root, None, &mut |path, error| {
                errors.push(format!("{}: {error}", path.display()));
            });
            if !errors.is_empty() { return Err(errors.join("; ")); }
            let files: Vec<_> = entries.into_iter().map(|entry| serde_json::json!({
                "path": entry.path.strip_prefix(&root).unwrap_or(&entry.path).to_string_lossy(),
                "size": entry.size,
                "mtime_unix": entry.mtime_unix,
            })).collect();
            if matches!(out, OutFormat::Json) {
                println!("{}", serde_json::to_string_pretty(&files).unwrap());
            } else {
                for entry in files { println!("{}  {}", entry["size"], entry["path"]); }
            }
        }
        BackupJobCmd::Restore { job_id, snapshot, remote_path, destination } => {
            use crate::drives::DriveRegistry;
            use crate::sync::transfer_queue::TransferQueue;
            use std::sync::Arc;
            let job = store.job(&job_id).map_err(|e| e.to_string())?
                .ok_or_else(|| format!("backup job '{job_id}' not found"))?;
            if !is_backup_snapshot(&snapshot) {
                return Err("snapshot must be a YYYY-MM-DD directory name".into());
            }
            let relative = safe_backup_relative(&remote_path)?;
            let registry = DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == job.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", job.drive_id))?.clone();
            let drive: Arc<dyn crate::drives::CloudDrive> = Arc::from(cli_instantiate_drive(data_dir, &config)?);
            if !drive.probed_capabilities().read { return Err("drive lacks read capability".into()); }
            let remote = std::path::Path::new(&job.remote_root).join(&snapshot).join(&relative);
            let expected = drive.stat(&remote).map_err(|e| format!("stat remote file: {e}"))?.size;
            let transfer = TransferQueue::shared().submit_drive_download_to_file(
                job.drive_id.clone(), Arc::clone(&drive), remote, destination.clone(), Some(expected),
            );
            let bytes = transfer.handle.await.map_err(|e| e.to_string())?
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({"restored": relative, "snapshot": snapshot, "destination": destination, "bytes": bytes})),
                OutFormat::Text => println!("restored {} ({} bytes) → {}", relative.display(), bytes, destination.display()),
            }
        }
        BackupJobCmd::Due => {
            let jobs = store.due_jobs(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0))
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&jobs).unwrap()),
                OutFormat::Text => for job in jobs {
                    println!("{}  {:?}  {} → {}", job.id, job.schedule, job.source_root, job.remote_root);
                },
            }
        }
        BackupJobCmd::RunDue { dry_run } => {
            let jobs = store.due_jobs(std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0))
                .map_err(|e| e.to_string())?;
            if jobs.is_empty() {
                if matches!(out, OutFormat::Text) { println!("no backup jobs are due"); }
                else { println!("[]"); }
            } else {
                let ids: Vec<_> = jobs.iter().map(|job| job.id.clone()).collect();
                for id in ids {
                    // `Box::pin` because this is a recursive `async fn` — `Due`
                    // dispatches each due job through `Run`, which would make the
                    // future infinitely sized without the indirection.
                    Box::pin(cmd_sync_backup_job(
                        out,
                        data_dir,
                        BackupJobCmd::Run { job_id: id, dry_run },
                    )).await?;
                }
            }
        }
        BackupJobCmd::Watch { once, dry_run, max_cycles } => {
            let mut cycles = 0u32;
            loop {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_millis() as i64).unwrap_or(0);
                let snapshot = crate::sync::backup_scheduler::BackupScheduler::snapshot(&store, now)
                    .map_err(|e| e.to_string())?;
                if !snapshot.due_job_ids.is_empty() {
                    // Boxed for the same reason as the `Due` arm above: `Watch`
                    // re-enters this fn once per cycle.
                    Box::pin(cmd_sync_backup_job(
                        out,
                        data_dir,
                        BackupJobCmd::RunDue { dry_run },
                    )).await?;
                }
                cycles = cycles.saturating_add(1);
                if once || (max_cycles > 0 && cycles >= max_cycles) { break; }
                let wait_ms = snapshot.next_wake_at.map(|at| at.saturating_sub(now)).unwrap_or(60_000).clamp(1_000, 60_000);
                tokio::time::sleep(std::time::Duration::from_millis(wait_ms as u64)).await;
            }
        }
    }
    Ok(())
}

fn collect_backup_files(
    root: &std::path::Path,
    directory: &std::path::Path,
    out: &mut Vec<(String, u64)>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let metadata = std::fs::symlink_metadata(&path)?;
        if metadata.is_dir() {
            collect_backup_files(root, &path, out)?;
        } else if metadata.is_file() {
            out.push((path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/"), metadata.len()));
        }
    }
    Ok(())
}

fn backup_snapshot_date() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs()).unwrap_or(0);
    let days = secs / 86_400;
    let z = days as i64 + 719_468;
    let era = (if z >= 0 { z } else { z - 146_096 }) / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

fn is_backup_snapshot(name: &str) -> bool {
    name.len() == 10 && name.as_bytes()[4] == b'-' && name.as_bytes()[7] == b'-'
        && name.chars().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

fn safe_backup_relative(raw: &str) -> Result<std::path::PathBuf, String> {
    use std::path::Component;
    let path = std::path::Path::new(raw);
    if path.is_absolute() { return Err("remote path must be relative".into()); }
    if path.components().any(|component| !matches!(component, Component::Normal(_))) {
        return Err("remote path may not contain '.', '..', or root components".into());
    }
    Ok(path.to_owned())
}

fn delete_remote_tree(drive: &dyn crate::drives::CloudDrive, path: &std::path::Path) -> anyhow::Result<()> {
    for entry in drive.list_dir(path)? {
        let child = path.join(&entry.name);
        if entry.is_dir { delete_remote_tree(drive, &child)?; } else { drive.delete(&child)?; }
    }
    drive.delete(path)
}

fn emit_backup_run_plan(
    out: OutFormat,
    job: &crate::sync::backup_state::BackupJob,
    snapshot: &std::path::Path,
    files: usize,
    bytes: u64,
) {
    match out {
        OutFormat::Json => println!("{}", serde_json::json!({"job_id": job.id, "dry_run": true, "snapshot": snapshot, "files": files, "bytes": bytes})),
        OutFormat::Text => println!("backup job {} dry-run: {} file(s), {} bytes → {}", job.id, files, bytes, snapshot.display()),
    }
}

async fn cmd_sync_pair(
    out: OutFormat,
    data_dir: &std::path::Path,
    cmd: SyncPairCmd,
) -> Result<(), String> {
    let store = crate::sync::pairs::SyncPairStore::open(data_dir).map_err(|e| e.to_string())?;
    match cmd {
        SyncPairCmd::List => {
            let pairs = store.list().map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&pairs).unwrap()),
                OutFormat::Text => {
                    for pair in pairs {
                        println!("{}: {} ↔ {} ({:?}, watermark={})", pair.id, pair.local_root, pair.remote_root, pair.mode, pair.watermark);
                    }
                }
            }
        }
        SyncPairCmd::Plan { id } => {
            let pair = store
                .list()
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|pair| pair.id == id)
                .ok_or_else(|| format!("sync pair '{id}' not found"))?;
            let plan = crate::sync::pairs::plan_local(&pair).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&plan).unwrap()),
                OutFormat::Text => {
                    for entry in plan {
                        println!("{}  {} bytes  mtime={}", entry.relative_path, entry.size, entry.mtime_unix);
                    }
                }
            }
        }
        SyncPairCmd::RemotePlan { id } => {
            let pair = store.list().map_err(|e| e.to_string())?.into_iter()
                .find(|pair| pair.id == id)
                .ok_or_else(|| format!("sync pair '{id}' not found"))?;
            let registry = crate::drives::DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == pair.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", pair.drive_id))?;
            let drive = cli_instantiate_drive(data_dir, config)?;
            if !drive.capabilities().list || !drive.capabilities().stat {
                return Err(format!("{} does not support remote inventory", drive.drive_type().label()));
            }
            let mut remote = Vec::new();
            crate::sync::tauri_commands::inventory_remote(
                &*drive, std::path::Path::new(&pair.remote_root), "",
                &pair.include_globs, &pair.exclude_globs, &mut remote,
            ).map_err(|e| e.to_string())?;
            remote.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&remote).unwrap()),
                OutFormat::Text => { for entry in remote { println!("{}  {} bytes  mtime={:?}", entry.relative_path, entry.size, entry.mtime_unix); } },
            }
        }
        SyncPairCmd::Compare { id, policy } => {
            let pair = store.list().map_err(|e| e.to_string())?.into_iter()
                .find(|pair| pair.id == id)
                .ok_or_else(|| format!("sync pair '{id}' not found"))?;
            let policy = parse_conflict_policy(&policy)?;
            let local = crate::sync::pairs::plan_local(&pair).map_err(|e| e.to_string())?;
            let registry = crate::drives::DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == pair.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", pair.drive_id))?;
            let drive = cli_instantiate_drive(data_dir, config)?;
            if !drive.capabilities().list || !drive.capabilities().stat {
                return Err(format!("{} does not support remote inventory", drive.drive_type().label()));
            }
            let mut remote = Vec::new();
            crate::sync::tauri_commands::inventory_remote(
                &*drive, std::path::Path::new(&pair.remote_root), "",
                &pair.include_globs, &pair.exclude_globs, &mut remote,
            ).map_err(|e| e.to_string())?;
            let rows = crate::sync::pairs::compare_plans(&local, &remote, policy);
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&rows).unwrap()),
                OutFormat::Text => { for row in rows { println!("{}: {:?}", row.relative_path, row.action); } },
            }
        }
        SyncPairCmd::Runs { id, limit } => {
            let runs = store.list_runs(&id, limit).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::to_string_pretty(&runs).unwrap()),
                OutFormat::Text => {
                    for run in runs {
                        println!("#{} {} planned={} uploaded={} watermark={}{}", run.id, run.status, run.planned, run.uploaded, run.watermark, run.error.map(|e| format!(" error={e}")).unwrap_or_default());
                    }
                }
            }
        }
        SyncPairCmd::Push { id, dry_run, conflict_policy } => {
            use crate::drives::DriveRegistry;
            use crate::sync::transfer_queue::TransferQueue;
            use std::sync::Arc;

            let mut pair = store
                .list()
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|pair| pair.id == id)
                .ok_or_else(|| format!("sync pair '{id}' not found"))?;
            if matches!(pair.mode, crate::sync::pairs::SyncPairMode::ToLocal) {
                return Err("sync pair is configured for remote-to-local direction".into());
            }
            let policy = parse_conflict_policy(&conflict_policy)?;
            if policy != crate::sync::conflict::ConflictPolicy::LocalWins {
                return Err("sync pair push cannot apply this conflict policy without remote metadata; use --conflict-policy local-wins".into());
            }
            let plan = crate::sync::pairs::plan_local_since(&pair).map_err(|e| e.to_string())?;
            let started_at = sync_pair_cli_now_ms();
            if dry_run || plan.is_empty() {
                let _ = store.record_run(&crate::sync::pairs::SyncPairRun {
                    id: 0,
                    pair_id: pair.id.clone(),
                    status: if dry_run { "dry_run" } else { "no_changes" }.into(),
                    planned: plan.len(), uploaded: 0, downloaded: 0, watermark: pair.watermark,
                    error: None, started_at, finished_at: sync_pair_cli_now_ms(),
                });
                print_sync_pair_push(out, &id, dry_run, plan.len(), 0, pair.watermark);
                return Ok(());
            }
            let registry = DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == pair.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", pair.drive_id))?;
            let drive: Arc<dyn crate::drives::CloudDrive> =
                Arc::from(cli_instantiate_drive(data_dir, config)?);
            if !drive.capabilities().write {
                return Err(format!("{} does not support uploads", drive.drive_type().label()));
            }
            let queue = TransferQueue::shared();
            let mut uploaded = 0usize;
            let mut watermark = pair.watermark;
            for entry in &plan {
                let local = std::path::Path::new(&pair.local_root).join(&entry.relative_path);
                let bytes = std::fs::read(&local).map_err(|e| format!("reading {}: {e}", local.display()))?;
                let remote = std::path::PathBuf::from(format!("{}/{}", pair.remote_root.trim_end_matches('/'), entry.relative_path));
                let transfer = queue.submit_drive_upload(
                    pair.drive_id.clone(), drive.clone(), remote, bytes,
                );
                match transfer.handle.await {
                    Ok(Ok(_)) => { uploaded += 1; watermark = watermark.max(entry.mtime_unix); }
                    Ok(Err(error)) => return Err(error.to_string()),
                    Err(error) => return Err(format!("sync transfer task failed: {error}")),
                }
            }
            pair.watermark = watermark;
            store.upsert(pair).map_err(|e| e.to_string())?;
            let _ = store.record_run(&crate::sync::pairs::SyncPairRun {
                id: 0, pair_id: id.clone(), status: "completed".into(), planned: plan.len(),
                uploaded, downloaded: 0, watermark, error: None, started_at, finished_at: sync_pair_cli_now_ms(),
            });
            print_sync_pair_push(out, &id, false, plan.len(), uploaded, watermark);
        }
        SyncPairCmd::Pull { id, dry_run, conflict_policy } => {
            use crate::drives::DriveRegistry;
            use crate::sync::transfer_queue::TransferQueue;
            use std::sync::Arc;

            let mut pair = store.list().map_err(|e| e.to_string())?.into_iter()
                .find(|pair| pair.id == id)
                .ok_or_else(|| format!("sync pair '{id}' not found"))?;
            if matches!(pair.mode, crate::sync::pairs::SyncPairMode::ToCloud) {
                return Err("sync pair is configured for local-to-remote direction".into());
            }
            if parse_conflict_policy(&conflict_policy)? != crate::sync::conflict::ConflictPolicy::RemoteWins {
                return Err("sync pair pull writes local files; use --conflict-policy remote-wins".into());
            }
            let registry = DriveRegistry::open(data_dir).map_err(|e| e.to_string())?;
            let config = registry.drives.iter().find(|drive| drive.id == pair.drive_id)
                .ok_or_else(|| format!("drive '{}' not found", pair.drive_id))?;
            let drive: Arc<dyn crate::drives::CloudDrive> = Arc::from(cli_instantiate_drive(data_dir, config)?);
            if !drive.capabilities().read || !drive.capabilities().list || !drive.capabilities().stat {
                return Err(format!("{} does not support remote pull", drive.drive_type().label()));
            }
            let mut remote = Vec::new();
            crate::sync::tauri_commands::inventory_remote(&*drive, std::path::Path::new(&pair.remote_root), "", &pair.include_globs, &pair.exclude_globs, &mut remote)
                .map_err(|e| e.to_string())?;
            remote.retain(|entry| entry.mtime_unix.map(|mtime| mtime >= pair.watermark).unwrap_or(true));
            remote.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
            let started_at = sync_pair_cli_now_ms();
            if dry_run || remote.is_empty() {
                let _ = store.record_run(&crate::sync::pairs::SyncPairRun {
                    id: 0, pair_id: pair.id.clone(),
                    status: if dry_run { "dry_run_pull" } else { "no_changes_pull" }.into(),
                    planned: remote.len(), uploaded: 0, downloaded: 0, watermark: pair.watermark,
                    error: None, started_at, finished_at: sync_pair_cli_now_ms(),
                });
                print_sync_pair_pull(out, &id, dry_run, remote.len(), 0, pair.watermark);
                return Ok(());
            }
            let queue = TransferQueue::shared();
            let mut downloaded = 0usize;
            let mut watermark = pair.watermark;
            for entry in &remote {
                let remote_path = std::path::PathBuf::from(format!("{}/{}", pair.remote_root.trim_end_matches('/'), entry.relative_path));
                let local = crate::sync::paths::local_pull_destination(std::path::Path::new(&pair.local_root), &entry.relative_path)
                    .map_err(|error| error.to_string())?;
                let transfer = queue.submit_drive_download_to_file(
                    pair.drive_id.clone(), drive.clone(), remote_path, local, Some(entry.size),
                );
                match transfer.handle.await {
                    Ok(Ok(bytes)) => bytes,
                    Ok(Err(error)) => return Err(error.to_string()),
                    Err(error) => return Err(format!("sync transfer task failed: {error}")),
                };
                downloaded += 1;
                if let Some(mtime) = entry.mtime_unix { watermark = watermark.max(mtime); }
            }
            pair.watermark = watermark;
            store.upsert(pair).map_err(|e| e.to_string())?;
            let _ = store.record_run(&crate::sync::pairs::SyncPairRun {
                id: 0, pair_id: id.clone(), status: "completed_pull".into(), planned: remote.len(),
                uploaded: 0, downloaded, watermark, error: None, started_at, finished_at: sync_pair_cli_now_ms(),
            });
            print_sync_pair_pull(out, &id, false, remote.len(), downloaded, watermark);
        }
    }
    Ok(())
}

fn print_sync_pair_push(out: OutFormat, id: &str, dry_run: bool, planned: usize, uploaded: usize, watermark: i64) {
    match out {
        OutFormat::Json => println!("{}", serde_json::json!({"pair_id": id, "dry_run": dry_run, "planned": planned, "uploaded": uploaded, "watermark": watermark})),
        OutFormat::Text => println!("pair {id}: planned={planned} uploaded={uploaded} watermark={watermark}{}", if dry_run { " (dry-run)" } else { "" }),
    }
}

fn print_sync_pair_pull(out: OutFormat, id: &str, dry_run: bool, planned: usize, downloaded: usize, watermark: i64) {
    match out {
        OutFormat::Json => println!("{}", serde_json::json!({"pair_id": id, "dry_run": dry_run, "planned": planned, "downloaded": downloaded, "watermark": watermark})),
        OutFormat::Text => println!("pair {id}: planned={planned} downloaded={downloaded} watermark={watermark}{}", if dry_run { " (dry-run)" } else { "" }),
    }
}

fn sync_pair_cli_now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64
}

/// Resolve the bearer token from (in priority order): CB_SYNC_API_KEY
/// env var → OS keychain → None.  The env path is useful for CI /
/// headless containers where the keychain isn't usable.
fn cb_resolve_token(url: &str) -> Result<Option<String>, String> {
    if let Ok(env_token) = std::env::var("CB_SYNC_API_KEY") {
        let env_token = env_token.trim().to_owned();
        if !env_token.is_empty() {
            return Ok(Some(env_token));
        }
    }
    crate::sync::secret::get_token_for_url(url).map_err(|e| format!("keychain: {e}"))
}

fn cli_proxy_config(
    config: &crate::index::IndexConfig,
) -> Result<crate::sync::proxy::ProxyConfig, String> {
    Ok(crate::sync::proxy::ProxyConfig {
        url: config.proxy_url.clone(),
        username: config.proxy_username.clone(),
        password: crate::sync::proxy_secret::get().map_err(|e| e.to_string())?,
    })
}

fn parse_conflict_policy(value: &str) -> Result<crate::sync::conflict::ConflictPolicy, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "newest" | "newest-wins" | "newest_wins" =>
            Ok(crate::sync::conflict::ConflictPolicy::NewestWins),
        "local" | "local-wins" | "local_wins" =>
            Ok(crate::sync::conflict::ConflictPolicy::LocalWins),
        "remote" | "remote-wins" | "remote_wins" =>
            Ok(crate::sync::conflict::ConflictPolicy::RemoteWins),
        "keep-both" | "keep_both" | "both" =>
            Ok(crate::sync::conflict::ConflictPolicy::KeepBoth),
        "manual" | "review" =>
            Ok(crate::sync::conflict::ConflictPolicy::Manual),
        other => Err(format!(
            "unknown conflict policy `{other}`; use newest|local|remote|keep-both|manual"
        )),
    }
}

/// Upload only changed blocks for one indexed file.  The cloud-backup
/// staging API uses the source hash as a stable file-level shard id; this is
/// intentionally an adapter until directory-level shard orchestration lands.
async fn push_delta_file(
    client: &crate::sync::cloud_backup::CloudBackupClient,
    path: &std::path::Path,
    shard_id: &str,
) -> Result<usize, String> {
    use std::io::{Read, Seek, SeekFrom};
    use crate::sync::delta::{compute_blockmap, diff_blockmaps, Blockmap, DEFAULT_BLOCK_SIZE};

    if !path.is_file() || shard_id.is_empty() || shard_id.len() > 128
        || !shard_id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
    {
        return Err("delta source path or shard id is not uploadable".into());
    }
    let local = compute_blockmap(path, DEFAULT_BLOCK_SIZE).map_err(|e| e.to_string())?;
    let remote = client.delta_blockmap(shard_id).await.map_err(|e| e.to_string())?;
    let (changed, declare_map) = match remote {
        None => ((0..local.blocks.len()).collect::<Vec<_>>(), true),
        Some(value) => match serde_json::from_value::<Blockmap>(value) {
            Ok(remote) => {
                let changed = diff_blockmaps(&local, &remote).map_err(|e| e.to_string())?;
                (changed.into_iter().map(|b| b.block_index).collect(), true)
            }
            Err(_) => ((0..local.blocks.len()).collect::<Vec<_>>(), true),
        },
    };
    if changed.is_empty() && !declare_map {
        return Ok(0);
    }
    // Declaring every generation seeds the server's partial payload from the
    // previous finalized payload, so only `changed` needs to cross the wire.
    client.delta_put_blockmap(shard_id, &serde_json::to_value(&local).map_err(|e| e.to_string())?)
        .await.map_err(|e| e.to_string())?;
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let changed_count = changed.len();
    for index in changed {
        let block = local.blocks.get(index).ok_or_else(|| "delta block index out of range".to_string())?;
        let mut data = vec![0u8; block.size as usize];
        file.seek(SeekFrom::Start(block.offset)).map_err(|e| e.to_string())?;
        file.read_exact(&mut data).map_err(|e| e.to_string())?;
        client.delta_put_block(shard_id, block.offset, data).await.map_err(|e| e.to_string())?;
    }
    client.delta_finalize(shard_id).await.map_err(|e| e.to_string())?;
    Ok(changed_count)
}

async fn cmd_sync_cloud_backup(
    out: OutFormat,
    data_dir: &std::path::Path,
    cmd: CloudBackupCmd,
) -> Result<(), String> {
    use crate::sync::cloud_backup::CloudBackupClient;

    let cfg = crate::index::config_persist::load(data_dir);
    let url = cfg.cloud_backup_url.clone().unwrap_or_default();

    // The Login / Logout subcommands operate on the keychain only;
    // they don't need a live HTTP client.  Route those first.
    if let CloudBackupCmd::Login { token } = &cmd {
        if url.is_empty() {
            return Err("cloud_backup_url not configured — set it in the GUI Settings first".into());
        }
        let raw = token.clone()
            .or_else(|| std::env::var("CB_SYNC_API_KEY").ok())
            .ok_or_else(|| "no token supplied — pass --token or set CB_SYNC_API_KEY".to_string())?;
        let raw = raw.trim().to_owned();
        if raw.is_empty() {
            return Err("token is empty".into());
        }
        crate::sync::secret::set_token_for_url(&url, &raw)
            .map_err(|e| format!("keychain: {e}"))?;
        match out {
            OutFormat::Json => println!("{}", serde_json::json!({"ok": true, "url": url})),
            OutFormat::Text => println!("ok — stored API key for {url}"),
        }
        return Ok(());
    }
    if matches!(cmd, CloudBackupCmd::Logout) {
        if url.is_empty() {
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({"ok": true, "noop": "no URL configured"})),
                OutFormat::Text => println!("ok (no URL configured — nothing to log out from)"),
            }
            return Ok(());
        }
        crate::sync::secret::clear_token_for_url(&url)
            .map_err(|e| format!("keychain: {e}"))?;
        match out {
            OutFormat::Json => println!("{}", serde_json::json!({"ok": true})),
            OutFormat::Text => println!("ok — cleared API key from keychain"),
        }
        return Ok(());
    }

    // FederatedSearch may run even when cb-api isn't configured — it simply
    // marks cloud_backup as errored and still queries the other backends.
    if let CloudBackupCmd::FederatedSearch { .. } = &cmd {
        return cmd_cloud_backup_federated(out, data_dir, cfg, cmd).await;
    }

    // Admin subcommands only need the URL + admin token — not a bearer key.
    if let CloudBackupCmd::Admin { .. } = &cmd {
        return cmd_cloud_backup_admin(out, &url, &cfg, cmd).await;
    }

    if url.is_empty() {
        return Err("cloud_backup_url not configured — set it in the GUI Settings first".into());
    }
    let token = cb_resolve_token(&url)?
        .ok_or_else(|| "no API key — `crispsorter sync cloud-backup login --token cbk_...` first \
                        (or set CB_SYNC_API_KEY)".to_string())?;
    let proxy = cli_proxy_config(&cfg)?;
    let client = CloudBackupClient::new_with_proxy(&url, &token, &proxy)
        .map_err(|e| e.to_string())?;
    let mgr = crate::sync::SyncManager::open(data_dir).map_err(|e| e.to_string())?;

    match cmd {
        CloudBackupCmd::Status => {
            let health = client.health().await.ok();
            let push_ts = mgr.get_state("cb_last_manifest_push_ts").ok().flatten()
                .and_then(|s| s.parse::<i64>().ok());
            let pull_ts = mgr.get_state("cb_last_manifest_pull_ts").ok().flatten()
                .and_then(|s| s.parse::<i64>().ok());
            let emb_ts = mgr.get_state("cb_last_embeddings_push_ts").ok().flatten()
                .and_then(|s| s.parse::<i64>().ok());
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "url": url,
                        "health": health,
                        "last_manifest_push_ts": push_ts,
                        "last_manifest_pull_ts": pull_ts,
                        "last_embeddings_push_ts": emb_ts,
                    })
                ),
                OutFormat::Text => {
                    println!("Cloud-backup URL : {url}");
                    if let Some(h) = &health {
                        println!("  health          : ok={} version={} shared_catalog={}",
                                 h.ok, h.version, h.shared_catalog);
                    } else {
                        println!("  health          : unreachable");
                    }
                    println!("  last push (ms)  : {}", push_ts.map(|n| n.to_string()).unwrap_or_else(|| "—".into()));
                    println!("  last pull (ms)  : {}", pull_ts.map(|n| n.to_string()).unwrap_or_else(|| "—".into()));
                    println!("  last emb (ms)   : {}", emb_ts.map(|n| n.to_string()).unwrap_or_else(|| "—".into()));
                }
            }
        }

        CloudBackupCmd::PushManifest { limit, delta } => {
            use crate::sync::cloud_backup::ManifestRow;
            let limit = limit.clamp(1, 2000);
            let local = crate::index::LocalIndex::open_or_create(data_dir, 1024)
                .await.map_err(|e| e.to_string())?;

            let last_ts: i64 = mgr.get_state("cb_last_manifest_push_ts").ok().flatten()
                .and_then(|s| s.parse().ok()).unwrap_or(0);
            // Stage A — use the new push-candidate projection so
            // full_text flows along with the metadata.
            let candidates = local.list_documents_for_push(last_ts, limit)
                .await.map_err(|e| e.to_string())?;

            let mut rows: Vec<ManifestRow> = Vec::new();
            let mut delta_files = 0usize;
            let mut delta_blocks = 0usize;
            let mut max_ts = last_ts;
            for c in &candidates {
                let meta = c.metadata_json.as_deref()
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                    .unwrap_or(serde_json::Value::Null);
                let fs_size = meta.get("fs_size").and_then(|v| v.as_i64()).unwrap_or(0);
                let fs_mtime = meta.get("mtime_unix").and_then(|v| v.as_f64())
                    .or_else(|| meta.get("fs_mtime").and_then(|v| v.as_f64()).map(|m| m / 1000.0))
                    .unwrap_or(0.0);
                let local_path = meta.get("fs_path").and_then(|v| v.as_str()).map(str::to_owned)
                    .or_else(|| match crate::index::FileLocation::from_uri(&c.location_uri) {
                        Ok(crate::index::FileLocation::Local { path, .. }) => Some(path.to_string_lossy().into_owned()),
                        _ => None,
                    });
                let path = local_path.clone().unwrap_or_else(|| c.location_uri.clone());
                max_ts = max_ts.max(c.indexed_at);
                rows.push(ManifestRow {
                    path,
                    size_bytes: fs_size,
                    sha256: c.source_hash.clone(),
                    mtime_unix: fs_mtime,
                    owner_id: c.owner_id.clone(),
                    filename: c.filename.clone().unwrap_or_default(),
                    ext: c.ext.clone().unwrap_or_default(),
                    parent_dir: c.parent_dir.clone().unwrap_or_default(),
                    language: c.language.clone(),
                    title: c.title.clone(),
                    author: c.author.clone(),
                    year: c.year,
                    full_text: c.full_text.clone(),
                    collection_id: c.collection_id.clone(),
                    archived_in: None,
                    url: None,
                    tags: vec![],
                });
                if delta {
                    if let Some(path) = local_path.as_deref() {
                        if let Ok(uploaded) = push_delta_file(&client, std::path::Path::new(path), &c.source_hash).await {
                            delta_files += 1;
                            delta_blocks += uploaded;
                        }
                    }
                }
                if rows.len() >= limit { break; }
            }
            let pushed = rows.len();
            if pushed == 0 {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({"pushed": 0, "watermark": last_ts})),
                    OutFormat::Text => println!("nothing newer than watermark {last_ts}"),
                }
                return Ok(());
            }
            let resp = client.manifest_push(&rows).await.map_err(|e| e.to_string())?;
            mgr.set_state("cb_last_manifest_push_ts", &max_ts.to_string())
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "pushed": pushed,
                        "accepted": resp.accepted,
                        "delta_files": delta_files,
                        "delta_blocks": delta_blocks,
                        "watermark": max_ts,
                        "more_available": pushed == limit,
                    })
                ),
                OutFormat::Text => println!(
                    "pushed {pushed} row(s) (server accepted {}, delta files={}, blocks={}, watermark={max_ts}){}",
                    resp.accepted,
                    delta_files,
                    delta_blocks,
                    if pushed == limit { " — more available, re-run to drain" } else { "" }
                ),
            }
        }

        CloudBackupCmd::PushEmbeddings { limit } => {
            use crate::sync::cloud_backup::EmbeddingRow;
            let limit = limit.clamp(1, 2000);
            let local = crate::index::LocalIndex::open_or_create(data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            let last_ts: i64 = mgr.get_state("cb_last_embeddings_push_ts").ok().flatten()
                .and_then(|s| s.parse().ok()).unwrap_or(0);
            let candidates = local.list_chunks_with_embeddings(last_ts, limit)
                .await.map_err(|e| e.to_string())?;
            if candidates.is_empty() {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({
                        "pushed": 0, "watermark": last_ts,
                    })),
                    OutFormat::Text => println!("nothing newer than watermark {last_ts}"),
                }
                return Ok(());
            }

            let mut max_ts = last_ts;
            let rows: Vec<EmbeddingRow> = candidates.iter().map(|c| {
                max_ts = max_ts.max(c.indexed_at);
                EmbeddingRow {
                    doc_id:      c.doc_id.clone(),
                    chunk_index: c.chunk_index,
                    // model_id is required server-side; default to
                    // a sentinel when LocalIndex didn't record one
                    // (legacy rows from before embedding_model was
                    // wired).
                    model_id:    c.model_id.clone()
                        .unwrap_or_else(|| "unknown".to_string()),
                    embedding:   c.embedding.clone(),
                    sparse_json: c.sparse_json.clone(),
                }
            }).collect();

            let pushed = rows.len();
            let resp = client.embeddings_push(&rows).await
                .map_err(|e| e.to_string())?;
            mgr.set_state("cb_last_embeddings_push_ts", &max_ts.to_string())
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "pushed": pushed,
                        "accepted": resp.accepted,
                        "rejected": resp.rejected,
                        "errors":   resp.errors,
                        "watermark": max_ts,
                        "more_available": pushed == limit,
                    })
                ),
                OutFormat::Text => println!(
                    "pushed {pushed} embedding(s) (accepted {}, rejected {}{} watermark={max_ts}){}",
                    resp.accepted,
                    resp.rejected,
                    if resp.errors.is_empty() { "" } else { " — see --format json for per-row errors;" },
                    if pushed == limit { " — more available, re-run to drain" } else { "" }
                ),
            }
        }

        CloudBackupCmd::Pull { limit, include_full_text, conflict_policy } => {
            let limit = limit.clamp(1, 2000);
            let local = crate::index::LocalIndex::open_or_create(data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            let conflict_policy = conflict_policy.as_deref()
                .map(parse_conflict_policy).transpose()?
                .unwrap_or(cfg.conflict_policy);
            let last_ts: i64 = mgr.get_state("cb_last_manifest_pull_ts").ok().flatten()
                .and_then(|s| s.parse().ok()).unwrap_or(0);
            // CLI flag overrides the Settings checkbox for one-shot headless use.
            let pull_full_text =
                include_full_text || cfg.cloud_backup_pull_full_text_enabled;
            let resp = client.manifest_pull_with_options(last_ts, limit, pull_full_text)
                .await.map_err(|e| e.to_string())?;
            if resp.rows.is_empty() {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({
                        "pulled": 0, "applied": 0, "watermark": last_ts, "has_more": resp.has_more,
                    })),
                    OutFormat::Text => println!("nothing newer than watermark {last_ts}"),
                }
                return Ok(());
            }

            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap_or_default()
                .as_millis() as i64;
            let mut selected: Vec<(&crate::sync::cloud_backup::PullRow, String)> = Vec::with_capacity(resp.rows.len());
            let mut replace_doc_ids = Vec::new();
            let mut skipped_local = 0usize;
            let mut queued_manual = 0usize;
            let mut replaced_remote = 0usize;
            let mut kept_both = 0usize;
            for r in &resp.rows {
                if r.sha256.trim().is_empty() {
                    return Err(format!("Remote manifest row is missing a document identity: {}", r.path));
                }
                let base_doc_id = r.sha256.clone();
                let local_rows = local.conflict_rows_for_location(&r.path)
                    .await.map_err(|e| e.to_string())?;
                let matching = local_rows.iter().any(|row| row.source_hash == r.sha256);
                let mut doc_id = base_doc_id;
                if !matching {
                    if let Some(local_row) = local_rows.first() {
                        let resolution = crate::sync::conflict::resolve_conflict(
                            &crate::sync::conflict::ConflictSide {
                                doc_id: local_row.doc_id.clone(), source_hash: local_row.source_hash.clone(),
                                updated_at: local_row.indexed_at, title: local_row.title.clone(),
                            },
                            &crate::sync::conflict::ConflictSide {
                                doc_id: doc_id.clone(), source_hash: r.sha256.clone(),
                                updated_at: Some(r.indexed_at), title: r.title.clone(),
                            }, conflict_policy);
                        match resolution {
                            crate::sync::conflict::Resolution::UseLocal => {
                                skipped_local += 1;
                                continue;
                            }
                            crate::sync::conflict::Resolution::UseRemote => {
                                replace_doc_ids.extend(local_rows.iter().map(|row| row.doc_id.clone()));
                                replaced_remote += 1;
                            }
                            crate::sync::conflict::Resolution::KeepBoth { remote_doc_id } => {
                                doc_id = remote_doc_id;
                                kept_both += 1;
                            }
                            crate::sync::conflict::Resolution::NeedsManualReview => {
                                mgr.enqueue_conflict(&r.path, &local_row.doc_id, &local_row.source_hash,
                                    &r.sha256, local_row.title.as_deref(), r.title.as_deref(), r.indexed_at)
                                    .map_err(|e| e.to_string())?;
                                queued_manual += 1;
                                continue;
                            }
                        }
                    }
                }
                selected.push((r, doc_id));
            }
            let chunks: Vec<crate::index::schema::DocumentChunk> = selected.iter().map(|(r, doc_id)| {
                let has_body = r.full_text.as_deref().is_some_and(|text| !text.trim().is_empty());
                let chunk_index = if has_body { 0 } else { -1 };
                crate::index::schema::DocumentChunk {
                    id: crate::index::ingest::chunk_row_id(doc_id, chunk_index),
                    doc_id: doc_id.clone(),
                    location_uri: r.path.clone(),
                    owner_id: r.owner_id.clone(),
                    filename: Some(r.filename.clone()),
                    title: r.title.clone(),
                    author: r.author.clone(),
                    year: r.year,
                    ext: Some(r.ext.clone()),
                    language: r.language.clone(),
                    page_count: None,
                    headings_text: None,
                    // Stage A — carry server-side full_text into the
                    // local L1 row so subsequent `crispsorter index
                    // search` finds remote rows by body text.
                    full_text: r.full_text.clone(),
                    full_text_md: r.full_text.clone(),
                    embedding: None,
                    embedding_sparse: None,
                    embedding_model: None,
                    // Hydrated bodies are representative text rows. A
                    // metadata-only response remains a catalog row.
                    chunk_index,
                    chunk_total: if has_body { 1 } else { 0 },
                    chunk_start_char: None,
                    chunk_end_char: None,
                    indexed_at: now_ms,
                    source_hash: r.sha256.clone(),
                    // v107 — carry tags from the pulled row into the
                    // local DocumentChunk.tags column (already a
                    // List<Utf8> in the LanceDB schema).
                    tags: r.tags.clone(),
                    metadata_json: Some(serde_json::json!({
                        "level": if has_body { 3 } else { 1 }, "source": "cb_sync_pull",
                        "cb_indexed_at": r.indexed_at,
                    }).to_string()),
                    parent_dir: if r.parent_dir.is_empty() { None } else { Some(r.parent_dir.clone()) },
                    volume_id: None,
                    text_translated: None,
                    text_translated_lang: None,
                    audio_duration_seconds: None,
                    audio_codec: None,
                    audio_sample_rate_hz: None,
                    audio_channels: None,
                    audio_bitrate_kbps: None,
                    image_camera_make: None,
                    image_camera_model: None,
                    image_lens_model: None,
                    image_taken_at_unix: None,
                    image_iso: None,
                    multivec_packed: None,
                    multivec_n_tokens: None,
                    // v106 — Carry url from the pulled row into the
                    // local L1 chunk so `crispsorter index search`
                    // can filter by source URL.
                    url: r.url.clone(),
                    embedding_omni: None,
                    embedding_vit: None,
                    summary: None,
                    doc_status: None,
                }
            }).collect();
            let applied = chunks.len();
            let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
                .map_err(|e| format!("opening local full-text index: {e:#}"))?;
            local.ingest_batch_with_fts(&chunks, &replace_doc_ids, &fts).await
                .map_err(|e| format!("indexing pulled documents: {e:#}"))?;

            mgr.set_state("cb_last_manifest_pull_ts", &resp.max_indexed_at.to_string())
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "pulled": resp.rows.len(),
                    "applied": applied,
                    "skipped_local": skipped_local,
                    "queued_manual": queued_manual,
                    "replaced_remote": replaced_remote,
                    "kept_both": kept_both,
                    "watermark": resp.max_indexed_at,
                    "has_more": resp.has_more,
                })),
                OutFormat::Text => println!(
                    "pulled {} row(s), applied {applied}, skipped_local={skipped_local}, queued_manual={queued_manual}, replaced_remote={replaced_remote}, kept_both={kept_both} (watermark={}){}",
                    resp.rows.len(), resp.max_indexed_at,
                    if resp.has_more { " — more available, re-run to drain" } else { "" }
                ),
            }
        }

        CloudBackupCmd::Search { query, limit } => {
            // Display command — request the lean payload (snippet, no body).
            let resp = client.search(&query, limit.clamp(1, 500), false)
                .await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "rows":  resp.rows,
                        "total": resp.total,
                    })
                ),
                OutFormat::Text => {
                    if resp.rows.is_empty() {
                        println!("(no matches for {query:?})");
                    } else {
                        println!("{} match(es) for {query:?}:", resp.rows.len());
                        for h in &resp.rows {
                            let title = h.title.as_deref()
                                .unwrap_or(h.filename.as_str());
                            println!(
                                "  [{:>6.3}] {:<60.60}  {}",
                                h.score, title, h.url.as_deref().unwrap_or(&h.path)
                            );
                            // Strip the server's <mark> tags for plain-text
                            // terminal output.
                            if let Some(snip) = h.snippet.as_deref() {
                                let plain = snip.replace("<mark>", "").replace("</mark>", "");
                                println!("           {}", plain.trim());
                            }
                        }
                    }
                }
            }
        }

        CloudBackupCmd::UploadFile { path, sha256 } => {
            if !path.exists() {
                return Err(format!("file not found: {}", path.display()));
            }
            // Either use the user-supplied sha or compute it.  This
            // mirrors what `images crisplens push` does: the file's
            // SHA-256 is the natural key for content addressing, and
            // pre-computing it lets the server reject mismatches.
            let sha = if let Some(s) = sha256 {
                let s = s.trim().to_ascii_lowercase();
                if s.len() != 64 || !s.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err("--sha256 must be 64-char lowercase hex".into());
                }
                s
            } else {
                use sha2::{Digest, Sha256};
                use std::io::Read;
                let p = path.clone();
                tokio::task::spawn_blocking(move || -> Result<String, String> {
                    let mut f = std::fs::File::open(&p)
                        .map_err(|e| format!("open {}: {e}", p.display()))?;
                    let mut h = Sha256::new();
                    let mut buf = vec![0u8; 1 << 20];
                    loop {
                        let n = f.read(&mut buf).map_err(|e| format!("read: {e}"))?;
                        if n == 0 { break; }
                        h.update(&buf[..n]);
                    }
                    Ok(format!("{:x}", h.finalize()))
                })
                .await
                .map_err(|e| format!("hash join: {e}"))??
            };
            let resp = client.upload_file_by_hash(&sha, &path)
                .await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "sha256":          resp.sha256,
                        "size_bytes":      resp.size_bytes,
                        "stored":          resp.stored,
                        "local_blob_path": resp.local_blob_path,
                    })
                ),
                OutFormat::Text => println!(
                    "{} {} ({} bytes) → {}",
                    if resp.stored { "uploaded" } else { "already-present" },
                    resp.sha256,
                    resp.size_bytes,
                    resp.local_blob_path,
                ),
            }
        }

        CloudBackupCmd::Partition { root, max_shards, group_depth } => {
            use crate::sync::partition::{
                partition_assignments, FileSize, PartitionMap, PartitionOptions,
            };
            let local = crate::index::LocalIndex::open_or_create(data_dir, 1024)
                .await.map_err(|e| e.to_string())?;
            // Full-scan: partition is a periodic re-compute, not
            // incremental.  At catalog scale (≤ 10M rows) this is
            // one Lance query.
            let candidates = local.list_documents_for_push(0, 10_000_000)
                .await.map_err(|e| e.to_string())?;
            let mut files: Vec<FileSize> = Vec::new();
            for c in &candidates {
                let meta = c.metadata_json.as_deref()
                    .and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok())
                    .unwrap_or(serde_json::Value::Null);
                let fs_size = meta.get("fs_size").and_then(|v| v.as_i64()).unwrap_or(0) as u64;
                let raw_path = meta.get("fs_path").and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| c.location_uri.clone());
                let file_path = std::path::PathBuf::from(&raw_path);
                if file_path.starts_with(&root) {
                    files.push(FileSize { path: file_path, size: fs_size });
                }
            }
            let opts = PartitionOptions {
                max_shards: max_shards.max(1),
                group_depth: group_depth.max(1),
                min_fraction: 0.25,
            };
            let assignments = partition_assignments(&root, &files, &opts);
            let num_files = assignments.len();
            let num_shards = assignments.iter()
                .map(|a| a.collection_id.as_str())
                .collect::<std::collections::HashSet<_>>()
                .len();
            let map = PartitionMap::open(data_dir).map_err(|e| e.to_string())?;
            map.write_batch(&assignments).map_err(|e| e.to_string())?;
            map.record_run(&root, num_files, num_shards, &opts)
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "root":          root.display().to_string(),
                        "num_files":     num_files,
                        "num_shards":    num_shards,
                        "max_shards":    opts.max_shards,
                        "group_depth":   opts.group_depth,
                        "sample":        assignments.iter().take(8)
                            .map(|a| a.collection_id.clone()).collect::<Vec<_>>(),
                    })
                ),
                OutFormat::Text => {
                    println!("partitioned {num_files} file(s) under {}", root.display());
                    println!("  shards allocated : {num_shards} (of max {})", opts.max_shards);
                    println!("  group depth      : {}", opts.group_depth);
                    println!("  sample collections:");
                    let mut seen = std::collections::HashSet::new();
                    for a in &assignments {
                        if seen.insert(a.collection_id.clone()) {
                            println!("    {}", a.collection_id);
                            if seen.len() >= 12 { break; }
                        }
                    }
                }
            }
        }

        CloudBackupCmd::EmbedQuery { text, model } => {
            let resp = client.embed_query(&text, model.as_deref())
                .await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "model":     resp.model,
                        "dim":       resp.dim,
                        "embedding": resp.embedding,
                    })
                ),
                OutFormat::Text => {
                    println!("model: {}", resp.model);
                    println!("dim:   {}", resp.dim);
                    let preview: Vec<String> = resp.embedding.iter()
                        .take(8)
                        .map(|f| format!("{f:.4}"))
                        .collect();
                    println!("vec:   [{}, …] (showing first 8 of {})",
                             preview.join(", "), resp.embedding.len());
                }
            }
        }

        CloudBackupCmd::HybridSearch {
            q, embed_text, embed_model, ext, lang, folder_prefix,
            author, collection_ids, year_min, year_max,
            bytes_local, url_domain, tag, limit,
        } => {
            use crate::sync::cloud_backup::{HybridSearchFilters, HybridSearchRequest};
            let filters = HybridSearchFilters {
                ext: ext.iter().map(|e| e.to_lowercase().trim_start_matches('.').to_string()).collect(),
                owner_ids: vec![],
                languages: lang.clone(),
                parent_dir_prefix: folder_prefix.clone(),
                author: author.clone(),
                year_min,
                year_max,
                indexed_after_ms: None,
                collection_ids: collection_ids.clone(),
                require_bytes_local: bytes_local,
                url_domain: url_domain.clone(),
                tag: tag.clone(),
            };
            let req = HybridSearchRequest {
                q: q.as_deref(),
                vec: None,
                embed_text: embed_text.as_deref(),
                embed_model: embed_model.as_deref(),
                filters,
                limit: limit.clamp(1, 500),
                rrf_k: 60,
            };
            let resp = client.v2_search(&req).await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::to_string(&serde_json::json!({
                        "rows":           resp.rows,
                        "total":          resp.total,
                        "used_text":      resp.used_text,
                        "used_vector":    resp.used_vector,
                        "shards_queried": resp.shards_queried,
                    })).map_err(|e| e.to_string())?
                ),
                OutFormat::Text => {
                    if resp.rows.is_empty() {
                        println!("(no hits)");
                    } else {
                        println!(
                            "{} hit(s) (text={} vector={} shards={}):",
                            resp.total, resp.used_text, resp.used_vector,
                            resp.shards_queried,
                        );
                        for h in &resp.rows {
                            let title = h.title.as_deref().unwrap_or_else(
                                || h.filename.as_deref().unwrap_or("(no title)")
                            );
                            println!(
                                "  [{:>6.3}] {:<60.60}  {}",
                                h.score, title,
                                h.path.as_deref().unwrap_or(""),
                            );
                        }
                    }
                }
            }
        }

        CloudBackupCmd::EmbedModels => {
            let resp = client.embed_models().await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "models":    resp.models,
                        "default":   resp.default,
                        "available": resp.available,
                    })
                ),
                OutFormat::Text => {
                    println!("fastembed available: {}", resp.available);
                    println!("default model:       {}", resp.default);
                    println!("models:");
                    for m in &resp.models {
                        println!("  - {m}");
                    }
                }
            }
        }

        CloudBackupCmd::Drain { batch_size } => {
            let n = batch_size.clamp(1, 1024);
            let (pushed, failed) = mgr.drain_cb_outbox(&client, n)
                .await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({ "pushed": pushed, "failed": failed })
                ),
                OutFormat::Text => println!(
                    "drained outbox: pushed={pushed} failed={failed}"
                ),
            }
        }

        CloudBackupCmd::DownloadFile { sha256, out: dest } => {
            // Pre-clamp shape to fail fast — server would 400 anyway.
            let sha = sha256.trim().to_ascii_lowercase();
            if sha.len() != 64 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err("sha256 must be 64-char lowercase hex".into());
            }
            if let Some(parent) = dest.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
                }
            }
            let bytes = client.download_file_by_hash(&sha, &dest)
                .await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "sha256":    sha,
                        "bytes":     bytes,
                        "dest_path": dest.display().to_string(),
                    })
                ),
                OutFormat::Text => println!(
                    "downloaded {} bytes → {}",
                    bytes, dest.display()
                ),
            }
        }

        // Login/Logout already handled above.
        CloudBackupCmd::Login { .. } | CloudBackupCmd::Logout => unreachable!(),

        CloudBackupCmd::BackupShards { drive_id, shard, force, keep_daily } => {
            use crate::drives::{DriveRegistry, DriveConfig};
            use crate::sync::transfer_queue::TransferQueue;
            use std::sync::Arc;

            // Resolve drive.
            let registry = DriveRegistry::open(&data_dir).map_err(|e| e.to_string())?;
            let drive_cfg: DriveConfig = registry.drives.iter()
                .find(|d| d.id == drive_id)
                .ok_or_else(|| format!("drive '{}' not found; run `crispsorter drives list`", drive_id))?
                .clone();
            let drive: Arc<dyn crate::drives::CloudDrive> =
                Arc::from(cli_instantiate_drive(data_dir, &drive_cfg)?);
            let transfer_queue = TransferQueue::shared();

            let bs = crate::sync::backup_state::BackupState::open(&data_dir)
                .map_err(|e| e.to_string())?;

            // List shards from VPS.
            let shard_list = client.shard_list().await.map_err(|e| e.to_string())?;
            let shards_to_backup: Vec<_> = shard_list.shards.iter()
                .filter(|s| {
                    // Scope to requested prefix if given.
                    if let Some(ref requested) = shard {
                        if &s.prefix != requested { return false; }
                    }
                    // Skip unchanged shards unless --force.
                    if !force {
                        if let Ok(Some(rec)) = bs.last_backup(&s.prefix) {
                            if rec.last_watermark >= s.max_indexed_at {
                                return false; // no change
                            }
                        }
                    }
                    true
                })
                .collect();

            if shards_to_backup.is_empty() {
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({"backed_up": 0, "skipped": shard_list.shards.len()})),
                    OutFormat::Text => println!("all shards up-to-date; nothing to back up"),
                }
                return Ok(());
            }

            // Date-stamped directory on the drive.
            let today = {
                let now = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                // Simple YYYY-MM-DD from epoch seconds.
                let secs = now;
                let days = secs / 86400;
                // Rata Die → Gregorian (days since 1970-01-01 + offset to 0001-01-01).
                let z = days as i64 + 719468;
                let era = if z >= 0 { z } else { z - 146096 } / 146097;
                let doe = z - era * 146097;
                let yoe = (doe - doe/1460 + doe/36524 - doe/146096) / 365;
                let y   = yoe + era * 400;
                let doy = doe - (365*yoe + yoe/4 - yoe/100);
                let mp  = (5*doy + 2)/153;
                let d   = doy - (153*mp+2)/5 + 1;
                let m   = if mp < 10 { mp + 3 } else { mp - 9 };
                let y   = if m <= 2 { y + 1 } else { y };
                format!("{:04}-{:02}-{:02}", y, m, d)
            };
            let backup_dir = std::path::Path::new("cb-backups").join(&today);

            let mut backed_up = 0usize;
            let mut errors = Vec::<String>::new();
            for shard_info in &shards_to_backup {
                let tar_name = format!("{}.tar.gz", shard_info.prefix);
                let drive_path = backup_dir.join(&tar_name);
                match client.shard_export(&shard_info.prefix).await {
                    Ok(data) => {
                        let retry_data = data.clone();
                        let retry_path = drive_path.clone();
                        let transfer = transfer_queue.submit_drive_upload(
                            drive_id.clone(), Arc::clone(&drive), drive_path.clone(), data,
                        );
                        match transfer.handle.await {
                            Ok(Ok(_)) => {
                                let _ = bs.record_backup(
                                    &shard_info.prefix,
                                    shard_info.max_indexed_at,
                                    &drive_id,
                                    &drive_path.to_string_lossy(),
                                );
                                backed_up += 1;
                            }
                            Ok(Err(e)) => {
                                let queued = crate::sync::tauri_commands::queue_failed_drive_upload(
                                    &data_dir,
                                    &drive_id,
                                    &retry_path,
                                    &retry_data,
                                    &e,
                                );
                                errors.push(match queued {
                                    Ok(id) => format!(
                                        "write {} to drive: {e} (queued offline operation {id})",
                                        shard_info.prefix
                                    ),
                                    Err(queue_error) => format!(
                                        "write {} to drive: {e} (offline queue failed: {queue_error})",
                                        shard_info.prefix
                                    ),
                                });
                            }
                            Err(e) => {
                                let transfer_error = anyhow::anyhow!(
                                    "write {} queue task: {e}",
                                    shard_info.prefix
                                );
                                let queued = crate::sync::tauri_commands::queue_failed_drive_upload(
                                    &data_dir,
                                    &drive_id,
                                    &retry_path,
                                    &retry_data,
                                    &transfer_error,
                                );
                                errors.push(match queued {
                                    Ok(id) => format!(
                                        "{transfer_error} (queued offline operation {id})"
                                    ),
                                    Err(queue_error) => format!(
                                        "{transfer_error} (offline queue failed: {queue_error})"
                                    ),
                                });
                            }
                        }
                    }
                    Err(e) => errors.push(format!("export {}: {e}", shard_info.prefix)),
                }
            }

            // Retention: prune oldest backup dirs on the drive.
            if keep_daily > 0 {
                let cb_root = std::path::Path::new("cb-backups");
                if let Ok(entries) = drive.list_dir(cb_root) {
                    let mut dirs: Vec<String> = entries.iter()
                        .filter(|e| e.is_dir)
                        .map(|e| e.name.clone())
                        .collect();
                    dirs.sort(); // YYYY-MM-DD sorts chronologically
                    let to_delete = dirs.len().saturating_sub(keep_daily);
                    for old_dir in dirs.iter().take(to_delete) {
                        let old_path = cb_root.join(old_dir);
                        if let Ok(files) = drive.list_dir(&old_path) {
                            for f in files {
                                let _ = drive.delete(&old_path.join(&f.name));
                            }
                        }
                        let _ = drive.delete(&old_path);
                    }
                }
            }

            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "backed_up": backed_up,
                    "errors":    errors,
                    "date_dir":  today,
                })),
                OutFormat::Text => {
                    println!("backed up {backed_up} shard(s) → cb-backups/{today}/");
                    for e in &errors { eprintln!("error: {e}"); }
                }
            }
        }

        CloudBackupCmd::RestoreShard { prefix, drive_id, date } => {
            use crate::drives::DriveRegistry;
            use crate::sync::transfer_queue::TransferQueue;
            use std::sync::Arc;

            let registry = DriveRegistry::open(&data_dir).map_err(|e| e.to_string())?;
            let drive_cfg = registry.drives.iter()
                .find(|d| d.id == drive_id)
                .ok_or_else(|| format!("drive '{}' not found", drive_id))?
                .clone();
            let drive: Arc<dyn crate::drives::CloudDrive> =
                Arc::from(cli_instantiate_drive(data_dir, &drive_cfg)?);

            // Resolve the date dir: explicit or most-recent.
            let cb_root = std::path::Path::new("cb-backups");
            let date_dir = if let Some(d) = date {
                d
            } else {
                // Pick the lexicographically latest backup directory.
                let mut dirs: Vec<String> = drive.list_dir(cb_root)
                    .map_err(|e| format!("list cb-backups: {e}"))?
                    .into_iter()
                    .filter(|e| e.is_dir)
                    .map(|e| e.name)
                    .collect();
                dirs.sort();
                dirs.pop().ok_or("no backup directories found on drive")?
            };

            let tar_path = cb_root.join(&date_dir).join(format!("{prefix}.tar.gz"));
            let transfer = TransferQueue::shared().submit_drive_download(
                drive_id.clone(), Arc::clone(&drive), tar_path.clone(), None,
            );
            let data = match transfer.handle.await {
                Ok(Ok(data)) => data,
                Ok(Err(e)) => return Err(format!("read {} from drive: {e}", tar_path.display())),
                Err(e) => return Err(format!("read {} queue task: {e}", tar_path.display())),
            };

            client.shard_import(&prefix, data).await.map_err(|e| e.to_string())?;

            // Update backup state so next incremental backup knows about this.
            if let Ok(bs) = crate::sync::backup_state::BackupState::open(&data_dir) {
                let drive_path_str = tar_path.to_string_lossy().into_owned();
                let _ = bs.record_backup(&prefix, 0, &drive_id, &drive_path_str);
            }

            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "restored": prefix,
                    "from_drive": drive_id,
                    "date": date_dir,
                })),
                OutFormat::Text => println!("restored shard {prefix} from {drive_id}:{date_dir}"),
            }
        }

        CloudBackupCmd::ImportFromManifestDb { manifest_db, owner_id, batch_size, dry_run } => {
            use rusqlite::{Connection as RConn, OpenFlags};
            use crate::sync::cloud_backup::ManifestRow;
            use std::path::Path as StdPath;

            if !manifest_db.exists() {
                return Err(format!("manifest_db not found: {}", manifest_db.display()));
            }

            // ── watermark state ──────────────────────────────────────
            let state_path = data_dir.join("manifest_import_state.db");
            let state_conn = RConn::open(&state_path).map_err(|e| e.to_string())?;
            state_conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS manifest_imports \
                 (db_path TEXT PRIMARY KEY, last_source_id INTEGER NOT NULL DEFAULT 0)"
            ).map_err(|e| e.to_string())?;
            let db_key = manifest_db.canonicalize()
                .unwrap_or_else(|_| manifest_db.clone())
                .to_string_lossy()
                .into_owned();
            let mut watermark: i64 = state_conn.query_row(
                "SELECT last_source_id FROM manifest_imports WHERE db_path = ?",
                rusqlite::params![&db_key],
                |r| r.get(0),
            ).unwrap_or(0i64);

            // ── read source_files ────────────────────────────────────
            let src = RConn::open_with_flags(
                &manifest_db, OpenFlags::SQLITE_OPEN_READ_ONLY,
            ).map_err(|e| e.to_string())?;

            let owner = if owner_id.is_empty() {
                // Server will rewrite to authenticated key's owner_id.
                "".to_string()
            } else {
                owner_id.clone()
            };

            let mut total_imported = 0usize;
            let mut total_skipped  = 0usize;
            let mut max_source_id  = watermark;

            loop {
                let mut stmt = src.prepare(
                    "SELECT source_id, file_path, file_hash, file_size_bytes, \
                            modified_time, archived_in \
                     FROM source_files \
                     WHERE source_id > ? AND file_hash IS NOT NULL \
                     ORDER BY source_id \
                     LIMIT ?"
                ).map_err(|e| e.to_string())?;

                struct SrcRow {
                    source_id:  i64,
                    file_path:  String,
                    file_hash:  String,
                    size_bytes: i64,
                    mtime:      f64,
                    archived_in: Option<i64>,
                }
                let rows: Vec<SrcRow> = stmt.query_map(
                    rusqlite::params![watermark, batch_size as i64],
                    |r| Ok(SrcRow {
                        source_id:   r.get(0)?,
                        file_path:   r.get(1)?,
                        file_hash:   r.get(2)?,
                        size_bytes:  r.get(3)?,
                        mtime:       r.get::<_, f64>(4).unwrap_or(0.0),
                        archived_in: r.get(5)?,
                    }),
                ).map_err(|e| e.to_string())?
                .filter_map(|r| r.ok())
                .collect();

                if rows.is_empty() { break; }

                let manifest_rows: Vec<ManifestRow> = rows.iter()
                    .map(|r| {
                        let p = StdPath::new(&r.file_path);
                        let filename  = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                        let ext       = p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                        let parent_dir = p.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default();
                        ManifestRow {
                            path:        r.file_path.clone(),
                            size_bytes:  r.size_bytes,
                            sha256:      r.file_hash.clone(),
                            mtime_unix:  r.mtime,
                            owner_id:    owner.clone(),
                            filename,
                            ext,
                            parent_dir,
                            language:    None,
                            title:       None,
                            author:      None,
                            year:        None,
                            full_text:   None,
                            collection_id: None,
                            archived_in: r.archived_in,
                            url:         None,
                            tags: vec![],
                        }
                    })
                    .collect();

                let new_max = rows.iter().map(|r| r.source_id).max().unwrap_or(watermark);

                if dry_run {
                    total_skipped += manifest_rows.len();
                } else {
                    let resp = client.manifest_push(&manifest_rows)
                        .await
                        .map_err(|e| e.to_string())?;
                    total_imported += resp.accepted;
                    // Advance watermark only on success.
                    max_source_id = new_max;
                    state_conn.execute(
                        "INSERT INTO manifest_imports (db_path, last_source_id) \
                         VALUES (?1, ?2) \
                         ON CONFLICT(db_path) DO UPDATE SET last_source_id = excluded.last_source_id",
                        rusqlite::params![&db_key, max_source_id],
                    ).ok();
                }

                watermark = new_max;
                if rows.len() < batch_size { break; }
            }

            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "imported":   total_imported,
                    "skipped":    total_skipped,
                    "watermark":  max_source_id,
                    "dry_run":    dry_run,
                })),
                OutFormat::Text => {
                    if dry_run {
                        println!("dry-run: would import {total_skipped} rows");
                    } else {
                        println!("imported {total_imported} rows (watermark → {max_source_id})");
                    }
                }
            }
        }

        CloudBackupCmd::ExtractStatus => {
            let resp = client.extract_status().await.map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "pending":         resp.pending,
                    "in_progress":     resp.in_progress,
                    "done":            resp.done,
                    "failed":          resp.failed,
                    "worker_db_found": resp.worker_db_found,
                })),
                OutFormat::Text => {
                    if !resp.worker_db_found {
                        println!("VPS worker-state DB not found (worker never ran?)");
                    } else {
                        println!(
                            "pending={} in-progress={} done={} failed={}",
                            resp.pending, resp.in_progress, resp.done, resp.failed
                        );
                    }
                }
            }
        }

        // Routed before the client is built (see above).
        CloudBackupCmd::FederatedSearch { .. } => unreachable!(),
        CloudBackupCmd::Admin { .. } => unreachable!(),
    }
    Ok(())
}

async fn cmd_cloud_backup_admin(
    out: OutFormat,
    url: &str,
    config: &crate::index::IndexConfig,
    cmd: CloudBackupCmd,
) -> Result<(), String> {
    use crate::sync::cloud_backup::CloudBackupClient;

    if url.is_empty() {
        return Err("cloud_backup_url not configured — set it in Settings first".into());
    }
    // Admin routes only need _any_ valid bearer token to build the client;
    // the actual admin check is the X-Admin-Token header.  Use whatever
    // bearer token is stored (may be a service account key or even a
    // placeholder — the server validates the admin token, not the bearer key
    // for these routes).  If no token stored, pass a dummy to keep the
    // client happy (admin routes don't enforce bearer auth server-side).
    let token = crate::sync::secret::get_token_for_url(url)
        .ok().flatten().unwrap_or_else(|| "placeholder".to_string());
    let proxy = cli_proxy_config(config)?;
    let client = CloudBackupClient::new_with_proxy(url, &token, &proxy)
        .map_err(|e| e.to_string())?;

    let CloudBackupCmd::Admin { sub } = cmd else { unreachable!() };

    match sub {
        AdminSubCmd::Mint { name, owner_id, admin_token } => {
            let resp = client
                .admin_mint(&admin_token, &name, owner_id.as_deref())
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "raw_key":  resp.raw_key,
                    "name":     resp.name,
                    "owner_id": resp.owner_id,
                })),
                OutFormat::Text => {
                    println!("API key minted.  Copy now — this is the only time it's shown:");
                    println!();
                    println!("  {}", resp.raw_key);
                    println!();
                    println!("Set it on a client as:");
                    println!("  crispsorter sync cloud-backup login --token {}", resp.raw_key);
                }
            }
        }
        AdminSubCmd::Revoke { name, admin_token } => {
            let resp = client
                .admin_revoke(&admin_token, &name)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "revoked": resp.revoked,
                    "name":    resp.name,
                })),
                OutFormat::Text => {
                    if resp.revoked {
                        println!("revoked: {}", resp.name);
                    } else {
                        eprintln!("no active key named {:?}", resp.name);
                    }
                }
            }
        }
        AdminSubCmd::List { admin_token, json } => {
            let keys = client
                .admin_list_keys(&admin_token)
                .await
                .map_err(|e| e.to_string())?;
            if json || matches!(out, OutFormat::Json) {
                println!("{}", serde_json::json!({ "keys": keys }));
            } else {
                if keys.is_empty() {
                    println!("no keys");
                } else {
                    println!("{:<24}  {:<8}  created_at", "name", "status");
                    for k in &keys {
                        let status = if k.revoked_at.is_some() { "revoked" } else { "active" };
                        let ts = {
                            let secs = k.created_at / 1000;
                            let dt = std::time::UNIX_EPOCH
                                + std::time::Duration::from_secs(secs as u64);
                            let elapsed = dt.elapsed().unwrap_or_default();
                            if elapsed.as_secs() < 86400 {
                                format!("{} sec ago", elapsed.as_secs())
                            } else {
                                format!("{} days ago", elapsed.as_secs() / 86400)
                            }
                        };
                        println!("{:<24}  {:<8}  {ts}", &k.name[..k.name.len().min(24)], status);
                    }
                }
            }
        }
    }
    Ok(())
}

// ── Unified `search` verb ────────────────────────────────────────────────

/// Map a local `SearchResult` (rank `i`, 0-based) to a `FederatedHit`,
/// highlighting the snippet around the query.  Pure — unit-tested below.
fn local_result_to_federated(
    i: usize,
    r: crate::index::SearchResult,
    q: &str,
) -> crate::sync::cloud_backup::FederatedHit {
    use crate::index::{highlight_snippet, SNIPPET_WINDOW};
    crate::sync::cloud_backup::FederatedHit {
        id: format!("local:{}", crate::index::fts_index::document_key(&r.owner_id, &r.doc_id)),
        source: "local".into(),
        score: r.score,
        rrf_rank: i + 1,
        filename: r.filename.clone(),
        path: Some(r.location_uri.clone()),
        ext: r.ext.clone(),
        title: r.title.clone(),
        author: r.author.clone(),
        year: r.year,
        language: r.language.clone(),
        sha256: if r.source_hash.is_empty() { None } else { Some(r.source_hash.clone()) },
        size_bytes: None,
        snippet: highlight_snippet(&r.snippet, q, SNIPPET_WINDOW),
        location_uri: Some(r.location_uri),
        url: r.url,
        tags: if r.tags.is_empty() { None } else { Some(r.tags) },
    }
}

/// Map a cb-api v2 `HybridSearchHit` (rank `i`, 0-based) to a `FederatedHit`,
/// building a highlighted snippet from the row's `full_text`.  Pure.
fn hybrid_hit_to_federated(
    i: usize,
    h: crate::sync::cloud_backup::HybridSearchHit,
    q: &str,
) -> crate::sync::cloud_backup::FederatedHit {
    use crate::index::{highlight_snippet, SNIPPET_WINDOW};
    crate::sync::cloud_backup::FederatedHit {
        id: format!("cloud_backup:{}", h.sha256),
        source: "cloud_backup".into(),
        score: h.score,
        rrf_rank: i + 1,
        filename: h.filename,
        path: h.path,
        ext: h.ext,
        title: h.title,
        author: h.author,
        year: h.year,
        language: h.language,
        sha256: Some(h.sha256),
        size_bytes: h.size_bytes,
        snippet: h
            .full_text
            .as_deref()
            .and_then(|t| highlight_snippet(t, q, SNIPPET_WINDOW)),
        location_uri: None,
        url: h.url,
        tags: h.tags,
    }
}

#[allow(clippy::too_many_arguments)]
fn cmd_search(
    out: OutFormat,
    data_dir: Option<PathBuf>,
    query: String,
    limit: usize,
    local_only: bool,
    cloud_only: bool,
    ext: Vec<String>,
    lang: Option<String>,
    folder_prefix: Option<String>,
    author: Option<String>,
    year_min: Option<i32>,
    year_max: Option<i32>,
    url_domain: Option<String>,
    tag: Option<String>,
    collection_ids: Vec<String>,
    embed_text: bool,
) -> Result<(), String> {
    let data_dir = resolve_data_dir(data_dir)?;
    if !data_dir.exists() {
        return Err(format!(
            "data dir not found: {} — run the GUI once to initialise the index",
            data_dir.display()
        ));
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio runtime: {e}"))?;
    rt.block_on(cmd_search_async(
        out, &data_dir, query, limit, local_only, cloud_only, ext, lang,
        folder_prefix, author, year_min, year_max, url_domain, tag,
        collection_ids, embed_text,
    ))
}

#[allow(clippy::too_many_arguments)]
async fn cmd_search_async(
    out: OutFormat,
    data_dir: &std::path::Path,
    query: String,
    limit: usize,
    local_only: bool,
    cloud_only: bool,
    ext: Vec<String>,
    lang: Option<String>,
    folder_prefix: Option<String>,
    author: Option<String>,
    year_min: Option<i32>,
    year_max: Option<i32>,
    url_domain: Option<String>,
    tag: Option<String>,
    collection_ids: Vec<String>,
    embed_text: bool,
) -> Result<(), String> {
    use crate::sync::cloud_backup::FederatedHit;
    use crate::sync::tauri_commands::rrf_merge;

    let q = query.trim().to_owned();
    if q.is_empty() {
        return Err("search query is empty".into());
    }
    let limit = limit.clamp(1, 500);

    let cfg = crate::index::config_persist::load(data_dir);

    // Normalise the extension list once; shared by both legs.
    let normalised_ext: Vec<String> = ext
        .iter()
        .map(|e| e.trim().trim_start_matches('.').to_lowercase())
        .filter(|e| !e.is_empty())
        .collect();

    // Decide which legs run.  Default: local always on; cloud on when the
    // backend is configured + pull-enabled + a token is stored.
    let cb_url = cfg.cloud_backup_url.clone().unwrap_or_default();
    let cb_token = if cb_url.is_empty() {
        String::new()
    } else {
        crate::sync::secret::get_token_for_url(&cb_url)
            .ok()
            .flatten()
            .unwrap_or_default()
    };
    let cloud_configured =
        !cb_url.is_empty() && !cb_token.is_empty() && cfg.cloud_backup_pull_manifests_enabled;
    let want_local = !cloud_only;
    let want_cloud = if local_only {
        false
    } else if cloud_only {
        true
    } else {
        cloud_configured
    };

    let mut lists: Vec<Vec<FederatedHit>> = Vec::new();
    let mut errors: std::collections::HashMap<&str, String> = std::collections::HashMap::new();

    // ── Local leg ────────────────────────────────────────────────────────
    if want_local {
        let fts_dir = data_dir.join("fts");
        if !fts_dir.exists() {
            errors.insert("local", "FTS index not found — ingest some files first".into());
        } else {
            let filters = crate::index::SearchFilters {
                language: lang.clone(),
                year_min,
                year_max,
                ext: normalised_ext.clone(),
                parent_dir_prefix: folder_prefix.clone(),
                url_domain: url_domain.clone(),
                tag: tag.clone(),
                ..Default::default()
            };
            let leg: Result<Vec<FederatedHit>, String> = async {
                let fts = crate::index::FtsIndex::open_or_create(&fts_dir)
                    .map_err(|e| e.to_string())?;
                let li = crate::index::LocalIndex::open_or_create(data_dir, 1024)
                    .await
                    .map_err(|e| e.to_string())?;
                let engine = crate::index::SearchEngine::new(
                    std::sync::Arc::new(fts), std::sync::Arc::new(li), None,
                );
                let rows = engine.search_text(&q, &filters, limit).await
                    .map_err(|e| format!("loading indexed search results: {e:#}"))?;
                Ok(rows
                    .into_iter()
                    .enumerate()
                    .map(|(i, r)| local_result_to_federated(i, r, &q))
                    .collect())
            }
            .await;
            match leg {
                Ok(fed) => lists.push(fed),
                Err(e) => { errors.insert("local", e); }
            }
        }
    }

    // ── Cloud-backup leg (v2 hybrid: supports --tag / --url-domain and
    //    echoes url + tags back) ──────────────────────────────────────────
    if want_cloud {
        if cb_url.is_empty() {
            errors.insert("cloud_backup", "not configured".into());
        } else if cb_token.is_empty() {
            errors.insert("cloud_backup", "no API token stored".into());
        } else {
            use crate::sync::cloud_backup::{HybridSearchFilters, HybridSearchRequest};
            let leg: Result<Vec<FederatedHit>, String> = async {
                let proxy = cli_proxy_config(&cfg)?;
                let client = crate::sync::cloud_backup::CloudBackupClient::new_with_proxy(
                    &cb_url,
                    &cb_token,
                    &proxy,
                )
                    .map_err(|e| e.to_string())?;
                let filters = HybridSearchFilters {
                    ext: normalised_ext.clone(),
                    owner_ids: vec![],
                    languages: lang.iter().cloned().collect(),
                    parent_dir_prefix: folder_prefix.clone(),
                    author: author.clone(),
                    year_min,
                    year_max,
                    indexed_after_ms: None,
                    collection_ids: collection_ids.clone(),
                    require_bytes_local: false,
                    url_domain: url_domain.clone(),
                    tag: tag.clone(),
                };
                let req = HybridSearchRequest {
                    q: Some(q.as_str()),
                    vec: None,
                    embed_text: if embed_text { Some(q.as_str()) } else { None },
                    embed_model: None,
                    filters,
                    limit,
                    rrf_k: 60,
                };
                let resp = client.v2_search(&req).await.map_err(|e| e.to_string())?;
                Ok(resp
                    .rows
                    .into_iter()
                    .enumerate()
                    .map(|(i, h)| hybrid_hit_to_federated(i, h, &q))
                    .collect())
            }
            .await;
            match leg {
                Ok(fed) => lists.push(fed),
                Err(e) => { errors.insert("cloud_backup", e); }
            }
        }
    }

    let merged = rrf_merge(lists, limit);

    match out {
        OutFormat::Json => {
            let errs: serde_json::Map<String, serde_json::Value> = errors
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.into()))
                .collect();
            println!("{}", serde_json::json!({
                "rows":   merged,
                "errors": errs,
            }));
        }
        OutFormat::Text => {
            for (k, v) in &errors {
                eprintln!("[{k}] error: {v}");
            }
            if merged.is_empty() {
                println!("no results");
            } else {
                for h in &merged {
                    let name = h.title.as_deref()
                        .or(h.filename.as_deref())
                        .unwrap_or("?");
                    println!("[{}] {name}  (score {:.4})", h.source, h.score);
                    if let Some(ref u) = h.url {
                        println!("   url:   {u}");
                    }
                    if let Some(ref t) = h.tags {
                        if !t.is_empty() {
                            println!("   tags:  [{}]", t.join(", "));
                        }
                    }
                    if let Some(ref s) = h.snippet {
                        println!("   {s}");
                    }
                }
                eprintln!("{} result(s)", merged.len());
            }
        }
    }
    Ok(())
}

async fn cmd_cloud_backup_federated(
    out: OutFormat,
    data_dir: &std::path::Path,
    cfg: crate::index::IndexConfig,
    cmd: CloudBackupCmd,
) -> Result<(), String> {
    use crate::sync::tauri_commands::rrf_merge;
    use crate::sync::cloud_backup::FederatedHit;
    #[cfg(feature = "images-crisplens")]
    use crate::images::crisplens::tauri_commands::get_json;

    let CloudBackupCmd::FederatedSearch { query, backends, limit } = cmd else {
        unreachable!()
    };

    let q = query.trim().to_owned();
    if q.is_empty() {
        return Err("query is empty".into());
    }

    let enabled: std::collections::HashSet<&str> = {
        if backends.is_empty() {
            ["local", "cloud_backup", "crisplens"].into()
        } else {
            backends.split(',').map(str::trim).collect()
        }
    };
    let want_local = enabled.contains("local");
    let want_cb    = enabled.contains("cloud_backup");
    #[cfg(feature = "images-crisplens")]
    let want_cl    = enabled.contains("crisplens");

    let mut lists: Vec<Vec<FederatedHit>> = Vec::new();
    let mut errors: std::collections::HashMap<&str, String> = std::collections::HashMap::new();

    // ── Local ────────────────────────────────────────────────────────────
    if want_local {
        let fts_dir = data_dir.join("fts");
        if !fts_dir.exists() {
            errors.insert("local", "FTS index not found".into());
        } else {
            match crate::index::FtsIndex::open_or_create(&fts_dir) {
                Err(e) => { errors.insert("local", e.to_string()); }
                Ok(fts) => {
                    let local_res: Result<Vec<_>, String> = async {
                        let li = crate::index::LocalIndex::open_or_create(data_dir, 1024)
                            .await.map_err(|e| e.to_string())?;
                        let engine = crate::index::SearchEngine::new(
                            std::sync::Arc::new(fts), std::sync::Arc::new(li), None,
                        );
                        engine.search_text(&q, &Default::default(), limit.saturating_mul(4))
                            .await.map_err(|e| format!("loading indexed search results: {e:#}"))
                    }.await;
                    match local_res {
                        Err(e) => { errors.insert("local", e); }
                        Ok(rows) => {
                            let fed: Vec<FederatedHit> = rows.into_iter()
                                .enumerate()
                                .map(|(i, r)| FederatedHit {
                                    id: format!("local:{}", crate::index::fts_index::document_key(&r.owner_id, &r.doc_id)),
                                    source: "local".into(),
                                    score: r.score,
                                    rrf_rank: i + 1,
                                    filename: r.filename,
                                    path: Some(r.location_uri.clone()),
                                    ext: r.ext,
                                    title: r.title,
                                    author: r.author,
                                    year: r.year,
                                    language: r.language,
                                    sha256: if r.source_hash.is_empty() { None }
                                            else { Some(r.source_hash) },
                                    size_bytes: None,
                                    snippet: if r.snippet.is_empty() { None }
                                             else { Some(r.snippet) },
                                    location_uri: Some(r.location_uri),
                                    url: r.url.clone(),
                                    tags: if r.tags.is_empty() { None }
                                          else { Some(r.tags.clone()) },
                                })
                                .collect();
                            lists.push(fed);
                        }
                    }
                }
            }
        }
    }

    // ── Cloud-backup ─────────────────────────────────────────────────────
    if want_cb {
        let url = cfg.cloud_backup_url.clone().unwrap_or_default();
        let token = if url.is_empty() { String::new() }
            else {
                crate::sync::secret::get_token_for_url(&url)
                    .ok().flatten().unwrap_or_default()
            };
        if url.is_empty() {
            errors.insert("cloud_backup", "not configured".into());
        } else if token.is_empty() {
            errors.insert("cloud_backup", "no API token stored".into());
        } else {
            let proxy = cli_proxy_config(&cfg)?;
            match crate::sync::cloud_backup::CloudBackupClient::new_with_proxy(
                &url,
                &token,
                &proxy,
            ) {
                Err(e) => { errors.insert("cloud_backup", e.to_string()); }
                Ok(cli) => {
                    // Display-only federated leg — lean payload + server snippet
                    // (fall back to truncating full_text for older servers).
                    match cli.search(&q, limit, false).await {
                        Err(e) => { errors.insert("cloud_backup", e.to_string()); }
                        Ok(resp) => {
                            let fed: Vec<FederatedHit> = resp.rows.into_iter()
                                .enumerate()
                                .map(|(i, h)| {
                                    let snippet = h.snippet.clone().or_else(|| {
                                        h.full_text.as_ref().map(|t| t.chars().take(300).collect())
                                    });
                                    FederatedHit {
                                    id: format!("cloud_backup:{}", h.sha256),
                                    source: "cloud_backup".into(),
                                    score: h.score,
                                    rrf_rank: i + 1,
                                    filename: Some(h.filename),
                                    path: Some(h.path.clone()),
                                    ext: Some(h.ext),
                                    title: h.title,
                                    author: h.author,
                                    year: h.year,
                                    language: h.language,
                                    sha256: Some(h.sha256),
                                    size_bytes: Some(h.size_bytes),
                                    snippet,
                                    location_uri: None,
                                    url: h.url,
                                    tags: if h.tags.is_empty() { None } else { Some(h.tags) },
                                }})
                                .collect();
                            lists.push(fed);
                        }
                    }
                }
            }
        }
    }

    // ── CrispLens ────────────────────────────────────────────────────────
    #[cfg(feature = "images-crisplens")]
    if want_cl {
        let encoded: String = q.chars().flat_map(|c| {
            if c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '~') {
                vec![c]
            } else {
                format!("%{:02X}", c as u32).chars().collect::<Vec<_>>()
            }
        }).collect();
        let path = format!("/api/search/semantic?q={encoded}&limit={limit}");
        match get_json::<Vec<crisplens_protocol::SearchHit>>(data_dir, &path) {
            Err(e) => { errors.insert("crisplens", e); }
            Ok(hits) => {
                let fed: Vec<FederatedHit> = hits.into_iter()
                    .enumerate()
                    .map(|(i, h)| FederatedHit {
                        id: format!("crisplens:{}", h.id),
                        source: "crisplens".into(),
                        score: h.score.unwrap_or(0.0),
                        rrf_rank: i + 1,
                        filename: Some(h.filename),
                        path: Some(h.filepath.clone()),
                        ext: h.filepath.rsplit('.').next().map(|e| e.to_lowercase()),
                        title: h.description.clone(),
                        author: None,
                        year: None,
                        language: None,
                        sha256: None,
                        size_bytes: None,
                        snippet: h.description,
                        location_uri: None,
                        url: None,
                        tags: None,
                    })
                    .collect();
                lists.push(fed);
            }
        }
    }

    let merged = rrf_merge(lists, limit);

    match out {
        OutFormat::Json => {
            let errs: serde_json::Map<String, serde_json::Value> = errors
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.into()))
                .collect();
            println!("{}", serde_json::json!({
                "hits":   merged,
                "errors": errs,
            }));
        }
        OutFormat::Text => {
            for (k, v) in &errors {
                eprintln!("[{k}] error: {v}");
            }
            if merged.is_empty() {
                println!("no results");
            } else {
                for h in &merged {
                    let name  = h.filename.as_deref().unwrap_or("?");
                    let src   = &h.source;
                    let score = h.score;
                    println!("[{src}] {name}  (score {score:.4})");
                    if let Some(ref p) = h.path {
                        println!("   path: {p}");
                    }
                    if let Some(ref s) = h.snippet {
                        let preview: String = s.chars().take(120).collect();
                        println!("   {preview}");
                    }
                }
            }
        }
    }
    Ok(())
}

// ── images (P13) ──────────────────────────────────────────────────────────

fn cmd_images(
    out: OutFormat,
    data_dir: Option<PathBuf>,
    cmd: ImagesCmd,
) -> Result<(), String> {
    if let ImagesCmd::Pdf(options) = &cmd {
        let report = crate::image_pdf::run(options, |done, total| eprintln!("Preparing images: {done}/{total}"))?;
        match out {
            OutFormat::Json => println!("{}", serde_json::to_string(&report).map_err(|e| e.to_string())?),
            OutFormat::Text => println!("Saved {} pages to {} ({} bytes) in {:.3}s", report.pages, report.saved_path,
                report.bytes, report.timings.total_ms / 1000.0),
        }
        return Ok(());
    }
    // Subcommands that don't need the index: extensions / thumbnail / exif.
    // They get short-circuited here so a missing data dir is never an
    // obstacle for the file-mode operations.  Borrow patterns so `cmd`
    // stays available for the index-backed path below.
    if matches!(cmd, ImagesCmd::Extensions) {
        let exts = crate::images::IMAGE_EXTS;
        match out {
            OutFormat::Json => {
                println!("{}", serde_json::json!({ "extensions": exts }));
            }
            OutFormat::Text => {
                for e in exts {
                    println!("{e}");
                }
            }
        }
        return Ok(());
    }
    if let ImagesCmd::Thumbnail { path, size, out: out_path } = &cmd {
        return cmd_images_thumbnail_file(path, *size, out_path.as_deref());
    }
    if let ImagesCmd::Exif { path } = &cmd {
        return cmd_images_exif_file(out, path);
    }

    let data_dir = resolve_data_dir(data_dir)?;
    if !data_dir.exists() {
        return Err(format!(
            "data dir not found: {} — run the GUI once to initialise the index",
            data_dir.display()
        ));
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio runtime: {e}"))?;
    rt.block_on(cmd_images_async(out, data_dir, cmd))
}

async fn cmd_images_async(
    out: OutFormat,
    data_dir: PathBuf,
    cmd: ImagesCmd,
) -> Result<(), String> {
    use std::sync::Arc;
    let local = Arc::new(
        crate::index::LocalIndex::open_or_create(&data_dir, 1024)
            .await
            .map_err(|e| e.to_string())?,
    );
    let backend = crate::images::local::LocalImages::new(local);
    use crate::images::{types::ListFilters, ImagesBackend};

    let folder_to_prefix = |p: Option<PathBuf>| p.map(|f| f.to_string_lossy().into_owned());

    match cmd {
        ImagesCmd::Pdf(_)
        | ImagesCmd::Extensions
        | ImagesCmd::Thumbnail { .. }
        | ImagesCmd::Exif { .. } => {
            unreachable!("file-mode subcommand handled in cmd_images before runtime")
        }

        #[cfg(feature = "images-crisplens")]
        ImagesCmd::Crisplens { cmd } => {
            return cmd_images_crisplens(out, &data_dir, cmd).await;
        }

        ImagesCmd::NearDuplicates { threshold, ext, folder } => {
            let filters = ListFilters {
                parent_dir_prefix: folder_to_prefix(folder),
                ext: if ext.is_empty() { None } else { Some(ext) },
                ..Default::default()
            };
            let groups = backend
                .near_duplicates(threshold, filters)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    let payload = serde_json::json!({
                        "group_count": groups.len(),
                        "threshold":   threshold,
                        "groups":      groups,
                    });
                    println!("{payload}");
                }
                OutFormat::Text => {
                    if groups.is_empty() {
                        println!("no near-duplicate clusters at threshold {threshold}");
                    } else {
                        println!("{} near-dup clusters (threshold {threshold}):", groups.len());
                        for g in &groups {
                            println!();
                            println!("  rep phash: 0x{}  ({} members)",
                                g.representative_phash_hex, g.items.len());
                            for it in &g.items {
                                let name = it.image.filename.as_deref().unwrap_or(&it.image.doc_id);
                                let ext = it.image.ext.as_deref().unwrap_or("?");
                                println!("    .{ext:<6} d={:<3} {name}\t{}",
                                    it.distance_from_rep, it.image.location_uri);
                            }
                        }
                    }
                }
            }
        }

        ImagesCmd::Duplicates { ext, folder } => {
            let filters = ListFilters {
                parent_dir_prefix: folder_to_prefix(folder),
                ext: if ext.is_empty() { None } else { Some(ext) },
                ..Default::default()
            };
            let groups = backend
                .duplicates(filters)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    let payload = serde_json::json!({
                        "group_count": groups.len(),
                        "groups":       groups,
                    });
                    println!("{payload}");
                }
                OutFormat::Text => {
                    if groups.is_empty() {
                        println!("no duplicate image rows found");
                    } else {
                        println!("{} duplicate groups:", groups.len());
                        for g in &groups {
                            println!();
                            println!("  hash: {}  ({} copies)", g.source_hash, g.items.len());
                            for img in &g.items {
                                let name = img.filename.as_deref().unwrap_or(&img.doc_id);
                                let ext = img.ext.as_deref().unwrap_or("?");
                                println!("    .{ext:<6} {name}\t{}", img.location_uri);
                            }
                        }
                    }
                }
            }
        }

        ImagesCmd::Count { ext, folder } => {
            // Pull a tiny page just to read `total`; LanceDB's
            // count_rows backs `total` so the per-row cost is zero
            // regardless of `page_size`.  We still set page_size = 1
            // to avoid materialising rows we throw away.
            let filters = ListFilters {
                parent_dir_prefix: folder_to_prefix(folder),
                ext: if ext.is_empty() { None } else { Some(ext) },
                ..Default::default()
            };
            let page = backend
                .list(1, None, filters)
                .await
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    println!(
                        "{}",
                        serde_json::json!({
                            "total": page.total,
                            "extensions": crate::images::IMAGE_EXTS,
                        })
                    );
                }
                OutFormat::Text => {
                    println!("{} image rows", page.total);
                }
            }
        }

        ImagesCmd::List { limit, ext, folder } => {
            // Walk pages until we've printed `limit` rows or hit the
            // end of the result set.  Each page is bounded at 200 rows
            // server-side; this lets the user ask for `--limit 5` or
            // `--limit 50000` with the same code path.
            let page_size = limit.min(200).max(1) as i32;
            let filters = ListFilters {
                parent_dir_prefix: folder_to_prefix(folder),
                ext: if ext.is_empty() { None } else { Some(ext) },
                ..Default::default()
            };

            let mut printed = 0usize;
            let mut cursor: Option<String> = None;
            loop {
                let page = backend
                    .list(page_size, cursor.clone(), filters.clone())
                    .await
                    .map_err(|e| e.to_string())?;
                if page.items.is_empty() {
                    break;
                }
                for img in &page.items {
                    if printed >= limit {
                        break;
                    }
                    match out {
                        OutFormat::Json => {
                            println!(
                                "{}",
                                serde_json::json!({
                                    "doc_id":      img.doc_id,
                                    "filename":    img.filename,
                                    "ext":         img.ext,
                                    "size":        img.size,
                                    "indexed_at":  img.indexed_at,
                                    "location_uri": img.location_uri,
                                })
                            );
                        }
                        OutFormat::Text => {
                            let name = img.filename.as_deref().unwrap_or(&img.doc_id);
                            let ext = img.ext.as_deref().unwrap_or("?");
                            let size = img
                                .size
                                .map(|s| format!("{} B", s))
                                .unwrap_or_else(|| "?".to_owned());
                            println!("{name}\t.{ext}\t{size}\t{}", img.location_uri);
                        }
                    }
                    printed += 1;
                }
                if printed >= limit || page.next_cursor.is_none() {
                    break;
                }
                cursor = page.next_cursor;
            }
        }
    }
    Ok(())
}

/// Synchronously run the thumbnail pipeline on a single file.  Writes
/// raw PNG bytes to `out_path` if supplied, else to stdout (the user's
/// terminal will redraw badly — see the doc-comment on the subcommand).
fn cmd_images_thumbnail_file(
    path: &std::path::Path,
    size: u32,
    out_path: Option<&std::path::Path>,
) -> Result<(), String> {
    use std::io::Write;
    let bytes = crate::images::thumbnail::generate_thumbnail(path, size)
        .map_err(|e| e.to_string())?;
    match out_path {
        Some(p) => std::fs::write(p, &bytes).map_err(|e| format!("write {}: {e}", p.display())),
        None => std::io::stdout()
            .write_all(&bytes)
            .map_err(|e| format!("stdout write: {e}")),
    }
}

/// Synchronously read EXIF from a file and print the curated subset.
fn cmd_images_exif_file(out: OutFormat, path: &std::path::Path) -> Result<(), String> {
    let summary = crate::images::exif::read_exif(path).map_err(|e| e.to_string())?;
    match out {
        OutFormat::Json => {
            let json = serde_json::to_string(&summary)
                .map_err(|e| format!("serialize exif: {e}"))?;
            println!("{json}");
        }
        OutFormat::Text => {
            if summary.is_empty() {
                println!("(no EXIF block)");
                return Ok(());
            }
            macro_rules! row {
                ($label:expr, $val:expr) => {
                    if let Some(v) = $val {
                        println!("{:<18} {}", $label, v);
                    }
                };
            }
            row!("Camera make:",  summary.camera_make.as_ref());
            row!("Camera model:", summary.camera_model.as_ref());
            row!("Lens:",         summary.lens_model.as_ref());
            row!("Taken at:",     summary.taken_at.as_ref());
            row!("Taken (unix):", summary.taken_at_unix.map(|v| v.to_string()).as_ref());
            row!("Dimensions:",   summary.width.zip(summary.height).map(|(w, h)| format!("{w} × {h}")).as_ref());
            row!("Aperture:",     summary.f_number.map(|v| format!("f/{v:.1}")).as_ref());
            row!("Exposure:",     summary.exposure_time.as_ref());
            row!("ISO:",          summary.iso.map(|v| v.to_string()).as_ref());
            row!("Focal length:", summary.focal_length_mm.map(|v| format!("{v:.1} mm")).as_ref());
            row!("GPS lat:",      summary.gps_lat.map(|v| format!("{v:.6}")).as_ref());
            row!("GPS lon:",      summary.gps_lon.map(|v| format!("{v:.6}")).as_ref());
            row!("Orientation:",  summary.orientation.map(|v| v.to_string()).as_ref());
        }
    }
    Ok(())
}

// ── images crisplens (P13/B1) ─────────────────────────────────────────────

#[cfg(feature = "images-crisplens")]
async fn cmd_images_crisplens(
    out: OutFormat,
    data_dir: &std::path::Path,
    cmd: CrispLensCmd,
) -> Result<(), String> {
    use crate::images::crisplens::{
        secret,
        settings::{self, ImagesBackend},
        tauri_commands::{login_blocking, logout_blocking},
    };

    match cmd {
        CrispLensCmd::Settings => {
            let s = settings::load(data_dir);
            // Augment the displayed payload with the session-status
            // boolean so the user gets the whole picture in one
            // command.  Cookie value itself never leaks.
            let url = s.normalised_url().to_owned();
            let authenticated = if url.is_empty() {
                false
            } else {
                matches!(secret::get_session_for_url(&url), Ok(Some(_)))
            };
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::json!({
                        "settings":      s,
                        "authenticated": authenticated,
                    }));
                }
                OutFormat::Text => {
                    println!("backend            : {:?}", s.backend);
                    println!("url                : {}", s.url);
                    println!("thumbnail_size_px  : {}", s.thumbnail_size_px);
                    println!("phash_threshold    : {}", s.phash_threshold);
                    println!("authenticated      : {}", authenticated);
                }
            }
        }

        CrispLensCmd::SetUrl { url, enable } => {
            let mut s = settings::load(data_dir);
            s.url = url;
            if enable {
                s.backend = ImagesBackend::CrispLens;
            }
            settings::save(data_dir, &s).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&s).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    println!("ok — URL set; backend = {:?}", s.backend);
                }
            }
        }

        CrispLensCmd::Disable => {
            let mut s = settings::load(data_dir);
            s.backend = ImagesBackend::Local;
            settings::save(data_dir, &s).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({"backend": "local"})),
                OutFormat::Text => println!("ok — backend switched to local"),
            }
        }

        CrispLensCmd::SessionStatus => {
            let s = settings::load(data_dir);
            let url = s.normalised_url().to_owned();
            let authenticated = !url.is_empty()
                && matches!(secret::get_session_for_url(&url), Ok(Some(_)));
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "url":           url,
                    "authenticated": authenticated,
                })),
                OutFormat::Text => {
                    if url.is_empty() {
                        println!("(no CrispLens URL configured)");
                    } else {
                        println!("{url}: {}", if authenticated { "authenticated" } else { "no stored session" });
                    }
                }
            }
        }

        CrispLensCmd::Login { user, password } => {
            let s = settings::load(data_dir);
            let url = s.normalised_url().to_owned();
            if url.is_empty() {
                return Err(
                    "no CrispLens URL configured — run \
                     `crispsorter images crisplens set-url <URL> --enable` first".to_string(),
                );
            }
            // Password resolution order: --password flag, then
            // CRISPLENS_PASSWORD env var.  Never read from a
            // positional arg (would leak in `ps`/shell history).
            let pw = password
                .or_else(|| std::env::var("CRISPLENS_PASSWORD").ok())
                .ok_or_else(|| {
                    "no password provided (use --password or set $CRISPLENS_PASSWORD)".to_string()
                })?;
            let url_for_blocking = url.clone();
            let user_for_blocking = user.clone();
            let outcome = tokio::task::spawn_blocking(move || {
                login_blocking(&url_for_blocking, &user_for_blocking, &pw)
            })
            .await
            .map_err(|e| format!("login join: {e}"))??;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&outcome).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    println!("logged in as {} ({})", outcome.username, outcome.role);
                }
            }
        }

        CrispLensCmd::Status => {
            use crate::images::crisplens::tauri_commands::status_blocking;
            let dd = data_dir.to_path_buf();
            let status = tokio::task::spawn_blocking(move || status_blocking(&dd))
                .await
                .map_err(|e| format!("status join: {e}"))?;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&status).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    if !status.tier2_configured {
                        println!("tier 2 not configured (run `crisplens set-url <URL> --enable`)");
                        return Ok(());
                    }
                    let health = match status.health_ok {
                        Some(true) => "ok",
                        Some(false) => "FAILED",
                        None => "(unknown)",
                    };
                    println!("health         : {health}");
                    if let Some(v) = &status.health_version {
                        let backend = status.health_backend.as_deref().unwrap_or("(unknown)");
                        println!("server         : {v} ({backend})");
                    }
                    if let Some(ready) = status.health_model_ready {
                        println!("model_ready    : {ready}");
                    }
                    println!("authenticated  : {}", status.authenticated);
                    if let Some(u) = &status.username {
                        println!("user           : {u} ({})", status.role.as_deref().unwrap_or(""));
                    }
                    if !status.error.is_empty() {
                        println!("note           : {}", status.error);
                    }
                }
            }
        }

        CrispLensCmd::Watchfolders => {
            use crate::images::crisplens::tauri_commands::watchfolders_blocking;
            let dd = data_dir.to_path_buf();
            let folders = tokio::task::spawn_blocking(move || watchfolders_blocking(&dd))
                .await
                .map_err(|e| format!("watchfolders join: {e}"))??;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&folders).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    if folders.is_empty() {
                        println!("(no watchfolders configured on the CrispLens server)");
                    } else {
                        println!("{} watchfolder(s):", folders.len());
                        for f in &folders {
                            let rec  = f.recursive_bool().map(|b| if b { "rec" } else { "flat" }).unwrap_or("?");
                            let auto = f.auto_scan_bool().map(|b| if b { "auto" } else { "manual" }).unwrap_or("?");
                            let en   = f.enabled_bool().map(|b| if b { "on" } else { "off" }).unwrap_or("?");
                            println!("  [{:>3}] {:4} {:6} {:3}  {}",
                                f.id.map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
                                rec, auto, en, f.path);
                        }
                    }
                }
            }
        }

        // 1:N identification — research only; see Cargo.toml + docs/ai-act.md.
        #[cfg(feature = "images-crisplens-identify")]
        CrispLensCmd::People => {
            use crate::images::crisplens::tauri_commands::get_json;
            use crisplens_protocol::Person;
            let dd = data_dir.to_path_buf();
            let people: Vec<Person> = tokio::task::spawn_blocking(move || {
                get_json::<Vec<Person>>(&dd, "/api/people")
            })
            .await
            .map_err(|e| format!("people join: {e}"))??;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&people).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    if people.is_empty() {
                        println!("(no people on the CrispLens server, or not authenticated)");
                    } else {
                        println!("{} person cluster(s):", people.len());
                        for p in &people {
                            let app = p.appearances.map(|n| n.to_string()).unwrap_or_else(|| "?".into());
                            println!("  [{:>3}] {:>4}×  {}", p.id, app, p.name);
                        }
                    }
                }
            }
        }

        // 1:N identification — research only; see Cargo.toml + docs/ai-act.md.
        #[cfg(feature = "images-crisplens-identify")]
        CrispLensCmd::ImageFaces { image_id } => {
            use crate::images::crisplens::tauri_commands::get_json;
            use crisplens_protocol::Face;
            let dd = data_dir.to_path_buf();
            let path = format!("/api/images/{image_id}/faces");
            let faces: Vec<Face> = tokio::task::spawn_blocking(move || {
                get_json::<Vec<Face>>(&dd, &path)
            })
            .await
            .map_err(|e| format!("faces join: {e}"))??;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&faces).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    if faces.is_empty() {
                        println!("(no faces detected in image {image_id})");
                    } else {
                        println!("{} face(s) in image {image_id}:", faces.len());
                        for f in &faces {
                            let person = f.person_name.as_deref().unwrap_or("(unknown)");
                            let conf   = f.detection_confidence.map(|c| format!("{c:.2}")).unwrap_or_else(|| "?".into());
                            let verif  = f.verified_bool().map(|b| if b { "✓" } else { "·" }).unwrap_or("·");
                            println!("  [{:>3}] {verif} det={conf}  bbox=t{:.2},r{:.2},b{:.2},l{:.2}  {}",
                                f.face_id, f.bbox.top, f.bbox.right, f.bbox.bottom, f.bbox.left, person);
                        }
                    }
                }
            }
        }

        CrispLensCmd::ImageByHash { sha256, from_file } => {
            use crate::images::crisplens::tauri_commands::{
                get_json_inner, is_lowercase_sha256_hex, sha256_file,
            };
            use crisplens_protocol::Image as CrispLensImage;

            // Resolve which hash we're actually looking up:
            // explicit arg wins; otherwise hash --from-file.
            let dd = data_dir.to_path_buf();
            let sha = match (sha256, from_file) {
                (Some(s), _) => {
                    if !is_lowercase_sha256_hex(&s) {
                        return Err("not a 64-char lowercase hex SHA-256".into());
                    }
                    s
                }
                (None, Some(path)) => {
                    let p = path.to_string_lossy().into_owned();
                    tokio::task::spawn_blocking(move || sha256_file(&p))
                        .await
                        .map_err(|e| format!("sha join: {e}"))??
                }
                (None, None) => unreachable!("clap rejects when both are absent"),
            };
            let url_path = format!("/api/images/by-hash/{sha}");

            let resolved = tokio::task::spawn_blocking(move || {
                match get_json_inner::<CrispLensImage>(&dd, &url_path) {
                    Ok(opt) => Ok::<_, String>(opt),
                    Err(e) if e.contains("HTTP 404") || e.to_lowercase().contains("not found")
                        => Ok::<_, String>(None),
                    Err(e) => Err(e),
                }
            })
            .await
            .map_err(|e| format!("by-hash join: {e}"))??;

            match (out, &resolved) {
                (OutFormat::Json, _) => {
                    println!("{}", serde_json::to_string(&resolved).map_err(|e| e.to_string())?);
                }
                (OutFormat::Text, None) => {
                    println!("(no CrispLens image with that hash)");
                }
                (OutFormat::Text, Some(img)) => {
                    println!("CrispLens image #{} — {}", img.id, img.filename);
                    println!("  path     : {}", img.filepath);
                    if let Some(s) = img.file_size { println!("  size     : {s} B"); }
                    if let (Some(w), Some(h)) = (img.width, img.height) {
                        println!("  dims     : {w} × {h}");
                    }
                    if let Some(t) = &img.taken_at { println!("  taken_at : {t}"); }
                    if let Some(fc) = img.face_count { println!("  faces    : {fc}"); }
                }
            }
        }

        CrispLensCmd::Search { q, limit } => {
            use crate::images::crisplens::tauri_commands::get_json;
            use crisplens_protocol::SearchHit;
            let dd = data_dir.to_path_buf();
            let encoded_q: String = q
                .chars()
                .flat_map(|c| {
                    if c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '~') {
                        vec![c]
                    } else {
                        format!("%{:02X}", c as u32).chars().collect()
                    }
                })
                .collect();
            let path = format!("/api/search?q={encoded_q}&limit={limit}");
            let hits: Vec<SearchHit> = tokio::task::spawn_blocking(move || {
                get_json::<Vec<SearchHit>>(&dd, &path)
            })
            .await
            .map_err(|e| format!("search join: {e}"))??;
            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::to_string(&hits).map_err(|e| e.to_string())?);
                }
                OutFormat::Text => {
                    if hits.is_empty() {
                        println!("(no matches for {q:?})");
                    } else {
                        println!("{} semantic match(es) for {q:?}:", hits.len());
                        for h in &hits {
                            let faces = h.face_count.map(|n| format!("{n}f")).unwrap_or_default();
                            let score = h.score.map(|s| format!("s={s:.3}")).unwrap_or_else(|| "      ".into());
                            println!("  [{:>4}] {score} {:6}  {}", h.id, faces, h.filename);
                        }
                    }
                }
            }
        }

        CrispLensCmd::Logout => {
            let s = settings::load(data_dir);
            let url = s.normalised_url().to_owned();
            if url.is_empty() {
                // Same convention as the Tauri command — empty URL
                // is no-op success.
                match out {
                    OutFormat::Json => println!("{}", serde_json::json!({"ok": true, "noop": "no URL configured"})),
                    OutFormat::Text => println!("ok (no URL configured — nothing to log out from)"),
                }
                return Ok(());
            }
            tokio::task::spawn_blocking(move || logout_blocking(&url))
                .await
                .map_err(|e| format!("logout join: {e}"))??;
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({"ok": true})),
                OutFormat::Text => println!("ok — session cleared"),
            }
        }

        // P13.7 Step 8b — single-image push.  Wraps the Tauri command
        // `images_crisplens_image_push` so headless / scripted pushes
        // share the same dedup + auth path the GUI uses.
        CrispLensCmd::Push { path, visibility } => {
            use crate::images::crisplens::tauri_commands::{
                get_json_inner, sha256_file,
            };
            use crisplens_protocol::Image as CrispLensImage;

            let s = settings::load(data_dir);
            if !s.tier2_enabled() {
                return Err("CrispLens Tier 2 not configured — set URL + login first".into());
            }
            let url = s.normalised_url().to_owned();
            let cookie = secret::get_session_for_url(&url)
                .map_err(|e| format!("keychain: {e}"))?
                .ok_or_else(|| "no CrispLens session — `crispsorter images crisplens login` first".to_string())?;

            // Hash + dedup precheck.
            let abs_path = std::fs::canonicalize(&path)
                .map_err(|e| format!("canonicalize {}: {e}", path.display()))?;
            let p_for_hash = abs_path.to_string_lossy().into_owned();
            let dd_for_dedup = data_dir.to_path_buf();
            let (sha, dedup) = tokio::task::spawn_blocking(move || {
                let sha = sha256_file(&p_for_hash)?;
                let dedup_path = format!("/api/images/by-hash/{sha}");
                let dedup = get_json_inner::<CrispLensImage>(&dd_for_dedup, &dedup_path)
                    .unwrap_or(None);
                Ok::<_, String>((sha, dedup))
            })
            .await
            .map_err(|e| format!("hash join: {e}"))??;

            if let Some(hit) = dedup {
                match out {
                    OutFormat::Json => println!(
                        "{}",
                        serde_json::json!({
                            "action": "already_indexed",
                            "server_image_id": hit.id,
                            "face_count": hit.face_count,
                            "sha256": sha,
                        })
                    ),
                    OutFormat::Text => println!(
                        "already indexed: server_image_id={} faces={} sha256={sha}",
                        hit.id,
                        hit.face_count.map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
                    ),
                }
                return Ok(());
            }

            // Multipart upload — mirrors images_crisplens_image_push.
            let p_for_upload = abs_path.clone();
            let url_for_upload = url.clone();
            let visibility_for_upload = visibility.clone();
            let upload_result: serde_json::Value = tokio::task::spawn_blocking(move || -> Result<serde_json::Value, String> {
                let bytes = std::fs::read(&p_for_upload)
                    .map_err(|e| format!("read {}: {e}", p_for_upload.display()))?;
                let filename = p_for_upload
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| "upload.bin".to_string());
                let mime = match p_for_upload.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
                    "jpg" | "jpeg" => "image/jpeg",
                    "png" => "image/png",
                    "gif" => "image/gif",
                    "webp" => "image/webp",
                    "tif" | "tiff" => "image/tiff",
                    "bmp" => "image/bmp",
                    "heic" => "image/heic",
                    "heif" => "image/heif",
                    _ => "application/octet-stream",
                };
                let form = reqwest::blocking::multipart::Form::new()
                    .text("local_path", p_for_upload.to_string_lossy().into_owned())
                    .text("visibility", visibility_for_upload)
                    .part(
                        "file",
                        reqwest::blocking::multipart::Part::bytes(bytes)
                            .file_name(filename)
                            .mime_str(mime)
                            .map_err(|e| format!("mime: {e}"))?,
                    );
                let client = reqwest::blocking::Client::builder()
                    .cookie_store(true)
                    .timeout(std::time::Duration::from_secs(120))
                    .build()
                    .map_err(|e| format!("http client init: {e}"))?;
                let resp = client
                    .post(format!("{url_for_upload}/api/ingest/upload-local"))
                    .header("Cookie", format!("session={cookie}"))
                    .multipart(form)
                    .send()
                    .map_err(|e| format!("POST upload-local: {e}"))?;
                let status = resp.status();
                if !status.is_success() {
                    let body = resp.text().unwrap_or_default();
                    return Err(format!("HTTP {status}: {body}"));
                }
                resp.json::<serde_json::Value>()
                    .map_err(|e| format!("upload-local body not JSON: {e}"))
            })
            .await
            .map_err(|e| format!("upload join: {e}"))??;

            match out {
                OutFormat::Json => {
                    let mut envelope = serde_json::json!({
                        "action": "uploaded",
                        "sha256": sha,
                    });
                    if let serde_json::Value::Object(ref mut map) = envelope {
                        if let serde_json::Value::Object(server_map) = upload_result {
                            for (k, v) in server_map { map.insert(k, v); }
                        }
                    }
                    println!("{envelope}");
                }
                OutFormat::Text => {
                    let image_id = upload_result.get("image_id")
                        .and_then(|v| v.as_i64())
                        .map(|i| i.to_string())
                        .unwrap_or_else(|| "?".into());
                    let face_count = upload_result.get("face_count")
                        .and_then(|v| v.as_i64())
                        .map(|i| i.to_string())
                        .unwrap_or_else(|| "?".into());
                    println!("uploaded: server_image_id={image_id} faces={face_count} sha256={sha}");
                }
            }
        }

        // P13.7 Step 8c — list every image attached to a person cluster.
        // Calls /api/people/{id} (already proxied through get_json_inner
        // for cookie + URL plumbing).
        // 1:N identification — research only; see Cargo.toml + docs/ai-act.md.
        #[cfg(feature = "images-crisplens-identify")]
        CrispLensCmd::Person { id } => {
            use crate::images::crisplens::tauri_commands::get_json_inner;
            let dd = data_dir.to_path_buf();
            let path = format!("/api/people/{id}");
            let person_data: Option<serde_json::Value> = tokio::task::spawn_blocking(move || {
                get_json_inner::<serde_json::Value>(&dd, &path)
            })
            .await
            .map_err(|e| format!("person join: {e}"))??;

            match (out, person_data) {
                (_, None) => {
                    return Err("CrispLens Tier 2 not configured / unauthenticated".into());
                }
                (OutFormat::Json, Some(v)) => {
                    println!("{}", serde_json::to_string(&v).map_err(|e| e.to_string())?);
                }
                (OutFormat::Text, Some(v)) => {
                    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("(unnamed)");
                    let count = v.get("face_count").and_then(|x| x.as_i64()).unwrap_or(0);
                    println!("Person #{id} — {name} ({count} faces)");
                    if let Some(images) = v.get("images").and_then(|x| x.as_array()) {
                        for img in images {
                            let img_id = img.get("id").and_then(|x| x.as_i64()).unwrap_or(0);
                            let filename = img.get("filename").and_then(|x| x.as_str()).unwrap_or("");
                            println!("  [{img_id:>4}]  {filename}");
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

// ── chat ──────────────────────────────────────────────────────────────────

/// The intended-purpose gate for CLI commands that produce AI output.
///
/// The GUI reaches the gate through `ensure_intended_purpose` on the Tauri
/// commands, but the CLI is a *fifth* output path that used to bypass it
/// entirely — `chat query` printed a completion to stdout with no
/// acknowledgement on record (2026-08-01 audit). The escape hatches the gate
/// documents (`--accept-intended-purpose`, `CRISPSORTER_ACCEPT_INTENDED_PURPOSE=1`)
/// already exist and are handled before dispatch, so unattended runs stay
/// scriptable; the error text names both.
///
/// `resolve_data_dir(None)` deliberately ignores a subcommand's `--data-dir`:
/// it has to read the acknowledgement from wherever `--accept-intended-purpose`
/// *wrote* it, and that writer resolves the same way. Reading a per-command dir
/// would refuse a machine that had acknowledged.
fn ensure_intended_purpose_cli(operation: &str) -> Result<(), String> {
    let dir = resolve_data_dir(None)?;
    crate::intended_purpose::ensure(&dir, operation)
}

fn cmd_chat(out: OutFormat, cmd: ChatCmd) -> Result<(), String> {
    match cmd {
        ChatCmd::Query { prompt, llm_url, llm_model, api_key, system, context_files, data_dir } => {
            ensure_intended_purpose_cli("chat query")?;
            // Build context from optional files.
            let mut context = String::new();
            for path in &context_files {
                match crate::extractors::extract_text_from_path(path) {
                    Ok(doc) if !doc.full_text.is_empty() => {
                        context.push_str(&format!("\n--- {} ---\n{}\n", path.display(), doc.full_text));
                    }
                    _ => eprintln!("warning: could not extract text from {}", path.display()),
                }
            }

            let user_content = if context.is_empty() {
                prompt.clone()
            } else {
                format!("{prompt}\n\nContext:{context}")
            };

            let mut messages = Vec::new();
            if let Some(sys) = system {
                messages.push(serde_json::json!({"role": "system", "content": sys}));
            }
            messages.push(serde_json::json!({"role": "user", "content": user_content}));

            let data_dir = resolve_data_dir(data_dir)?;
            let config = crate::index::config_persist::load(&data_dir);
            let proxy = cli_proxy_config(&config)?;
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all().build().map_err(|e| e.to_string())?;

            let reply = rt.block_on(async {
                let client = crate::sync::proxy::build_async_client_with_timeout(
                    &proxy,
                    std::time::Duration::from_secs(120),
                )
                .map_err(|e| e.to_string())?;
                let body = serde_json::json!({
                    "model": llm_model,
                    "messages": messages,
                    "stream": false,
                });
                let mut req = client
                    .post(format!("{}/chat/completions", llm_url.trim_end_matches('/')))
                    .json(&body);
                if !api_key.is_empty() {
                    req = req.bearer_auth(&api_key);
                }
                let resp = req.send().await.map_err(|e| e.to_string())?;
                if !resp.status().is_success() {
                    return Err(format!("LLM returned {}", resp.status()));
                }
                let json: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
                json["choices"][0]["message"]["content"]
                    .as_str()
                    .map(|s| s.to_owned())
                    .ok_or_else(|| "unexpected response shape".to_string())
            })?;

            match out {
                OutFormat::Json => println!("{}", serde_json::json!({
                    "prompt": prompt, "reply": reply
                })),
                OutFormat::Text => println!("{reply}"),
            }
        }
        ChatCmd::Transcribe {
            path, backend, model, language, output, data_dir, pure_rust, stream,
            transcript_format,
            policy, fallback_backend, lid_model, lid_method,
            translate_to, translate_backend, translate_model, translate_max_tokens,
        } => {
            // Transcription itself renders real audio and is not gated. Asking
            // for `--translate-to` bolts machine translation onto the end, and
            // that *is* generated content.
            if translate_to.is_some() {
                ensure_intended_purpose_cli("chat transcribe --translate-to")?;
            }
            cmd_chat_transcribe(
                out, path, backend, model, language, output, data_dir, pure_rust, stream,
                transcript_format,
                policy, fallback_backend, lid_model, lid_method,
                translate_to, translate_backend, translate_model, translate_max_tokens,
            )?;
        }
        ChatCmd::Tts {
            text, backend, model, voice, voice_ref_text, speaker, output, data_dir,
        } => {
            ensure_intended_purpose_cli("chat tts")?;
            cmd_chat_tts(out, text, backend, model, voice, voice_ref_text, speaker, output, data_dir)?;
        }
    }
    Ok(())
}

// ── chat transcribe / tts (P13.5 slice A) ──────────────────────────────────

/// Resolve the model cache dir for the CLI's CrispASR session.  We
/// mirror the GUI's path (`<app-data>/models/`) so the same downloaded
/// GGUFs are shared between the two invocations — running the GUI
/// once seeds `whisper-base` for the CLI's first transcribe, etc.
fn asr_cache_dir(data_dir: Option<PathBuf>) -> Result<PathBuf, String> {
    let dd = resolve_data_dir(data_dir)?;
    let cache = dd.join("models");
    std::fs::create_dir_all(&cache)
        .map_err(|e| format!("creating cache dir {}: {e}", cache.display()))?;
    Ok(cache)
}

/// True for the multilingual whisper variants whose ggml file is a
/// valid Whisper-method LID model.  distil-whisper is intentionally
/// EXCLUDED because its model is English-only (won't classify
/// anything else, defeats the point of auto-resolve).
///
/// Tracks the upstream `crispasr` registry — entries that come back
/// as multilingual ggmls live here; ones that don't get listed in
/// `Self::is_whisper_family` are filed under "use --lid-model PATH".
#[cfg_attr(not(any(feature = "crispasr", test)), allow(dead_code))]
fn is_multilingual_whisper_backend(backend: &str) -> bool {
    matches!(
        backend,
        "whisper" | "whisper-base" | "whisper-small" | "whisper-medium" | "whisper-large-v3"
    )
}

/// Resolve a Whisper-method LID model path without the user supplying
/// `--lid-model PATH`.  Two strategies, tried in order:
///
///   1. **Reuse the loaded ASR model** when the user passed an
///      explicit `--model PATH` AND the configured ASR backend is a
///      multilingual whisper variant.  Whisper's LID surface
///      (`crispasr::detect_language_pcm` with `LidMethod::Whisper`)
///      accepts the same `ggml-*.bin` file the ASR side uses, so we
///      skip the redundant download.
///   2. **Auto-download `whisper-base`** via the CrispASR registry.
///      A small (≈150 MB) multilingual variant; cached after first
///      use so subsequent transcribes don't redownload.
///
/// Returns the on-disk path.  Errors propagate through the standard
/// anyhow chain so callers can wrap them with `format!("{e:#}")` to
/// surface the underlying registry / cache failure.
///
/// Stub for non-`crispasr` builds errors with the standard --features
/// hint — same pattern the other asr/extractor helpers use.
#[cfg(feature = "crispasr")]
async fn resolve_whisper_lid_model_path(
    asr_backend: &str,
    explicit_asr_model_path: &Option<PathBuf>,
    cache_dir: &std::path::Path,
) -> anyhow::Result<PathBuf> {
    use anyhow::Context;

    // Path 1 — reuse the user's explicit ASR model when whisper-family.
    if let Some(p) = explicit_asr_model_path {
        if is_multilingual_whisper_backend(asr_backend) {
            // Trust-but-verify: the file should exist now, since
            // `Asr::load` would have errored already if not.
            if p.exists() {
                return Ok(p.clone());
            }
        }
    }

    // Path 2 — registry-lookup + cache_ensure_file on `whisper`.
    // The crispasr registry is sync; wrap in spawn_blocking so we
    // don't stall the async runtime.
    let cache_str = cache_dir.to_string_lossy().into_owned();
    let path = tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
        let name = "whisper";
        let entry = crispasr::registry_lookup(name)
            .map_err(|e| anyhow::anyhow!("registry_lookup {name}: {e}"))?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "LID auto-resolve: `{name}` not in CrispASR registry — \
                     this is a build-time bug if the upstream registry \
                     doesn't list it"
                )
            })?;
        let path = crispasr::cache_ensure_file(
            &entry.filename,
            &entry.url,
            false,
            Some(&cache_str),
        )
        .map_err(|e| anyhow::anyhow!("cache_ensure_file for {}: {e}", entry.filename))?
        .ok_or_else(|| anyhow::anyhow!("cache returned no path for {}", entry.filename))?;
        Ok(path)
    })
    .await
    .context("spawn_blocking joined unexpectedly")??;
    Ok(PathBuf::from(path))
}

#[cfg(not(feature = "crispasr"))]
#[allow(dead_code)]
async fn resolve_whisper_lid_model_path(
    _asr_backend: &str,
    _explicit_asr_model_path: &Option<PathBuf>,
    _cache_dir: &std::path::Path,
) -> anyhow::Result<PathBuf> {
    anyhow::bail!(
        "Whisper LID auto-resolve needs the `crispasr` cargo feature \
         (build with --features crispasr-metal / -cuda / -vulkan)"
    )
}

/// Generic audio-LID auto-resolver for non-Whisper methods (Silero, Ecapa, Firered).
/// Looks up `registry_name` in the CrispASR registry and downloads the GGUF if absent.
#[cfg(feature = "crispasr")]
async fn resolve_audio_lid_model_path(
    registry_name: &str,
    cache_dir: &std::path::Path,
) -> anyhow::Result<PathBuf> {
    use anyhow::Context;
    let registry_name = registry_name.to_owned();
    let cache_str = cache_dir.to_string_lossy().into_owned();
    let path = tokio::task::spawn_blocking(move || -> anyhow::Result<String> {
        let entry = crispasr::registry_lookup(&registry_name)
            .map_err(|e| anyhow::anyhow!("registry_lookup {registry_name}: {e}"))?
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "LID auto-resolve: `{registry_name}` not in CrispASR registry — \
                     add an entry in crispasr_model_registry.cpp"
                )
            })?;
        let path = crispasr::cache_ensure_file(
            &entry.filename,
            &entry.url,
            false,
            Some(&cache_str),
        )
        .map_err(|e| anyhow::anyhow!("cache_ensure_file for {}: {e}", entry.filename))?
        .ok_or_else(|| anyhow::anyhow!("cache returned no path for {}", entry.filename))?;
        Ok(path)
    })
    .await
    .context("spawn_blocking joined unexpectedly")??;
    Ok(PathBuf::from(path))
}

#[cfg(not(feature = "crispasr"))]
#[allow(dead_code)]
async fn resolve_audio_lid_model_path(
    _registry_name: &str,
    _cache_dir: &std::path::Path,
) -> anyhow::Result<PathBuf> {
    anyhow::bail!(
        "Audio LID auto-resolve needs the `crispasr` cargo feature \
         (build with --features crispasr-metal / -cuda / -vulkan)"
    )
}

#[allow(clippy::too_many_arguments)]
fn cmd_chat_transcribe(
    out: OutFormat,
    path: PathBuf,
    backend: String,
    model: Option<PathBuf>,
    language: Option<String>,
    output: String,
    data_dir: Option<PathBuf>,
    pure_rust: bool,
    stream: bool,
    transcript_format: Option<TranscriptFormat>,
    policy: LidPolicy,
    fallback_backend: String,
    lid_model: Option<PathBuf>,
    lid_method: LidMethodChoice,
    translate_to: Option<String>,
    translate_backend: String,
    translate_model: Option<PathBuf>,
    translate_max_tokens: i32,
) -> Result<(), String> {
    // Resolve which transcript format the user actually wants.  Per-
    // subcommand --transcript-format wins; falls back to the global
    // -f mapping (json → Json, text → Txt).  SRT/VTT require the
    // explicit flag — they're never the inferred default.
    let effective_fmt = transcript_format.unwrap_or_else(|| match out {
        OutFormat::Json => TranscriptFormat::Json,
        OutFormat::Text => TranscriptFormat::Txt,
    });
    // Stream mode + SRT/VTT is incoherent: segments only arrive at
    // the end of the buffered transcribe path.  Refuse early rather
    // than producing a single-segment subtitle file with the whole
    // transcript on one line.
    if stream && matches!(effective_fmt, TranscriptFormat::Srt | TranscriptFormat::Vtt) {
        return Err(
            "--stream is incompatible with --transcript-format srt|vtt — \
             SRT/VTT need per-segment timestamps that aren't available until \
             the buffered transcribe path completes.  Drop --stream OR use \
             --transcript-format txt|json."
                .to_string(),
        );
    }
    // ── Step 1: decode to 16 kHz mono Float32 ────────────────────────
    let decode_policy = if pure_rust {
        crate::audio::FallbackPolicy::PureRust
    } else {
        crate::audio::FallbackPolicy::AllowFfmpeg
    };
    eprintln!("decoding {}…", path.display());
    let decoded = crate::audio::decode_to_16khz_mono(&path, decode_policy)
        .map_err(|e| format!("audio decode: {e:#}"))?;
    eprintln!(
        "  → {} samples ({:.2} s) via {}",
        decoded.pcm.len(),
        decoded.duration_seconds,
        decoded.tier.as_str()
    );

    // ── Step 2: configure primary ASR handle ─────────────────────────
    let primary_config = match &model {
        Some(p) => crate::asr::AsrConfig::with_model_path(&backend, p.to_string_lossy()),
        None => crate::asr::AsrConfig::new(&backend),
    };
    let cache_dir = asr_cache_dir(data_dir.clone())?;
    let primary_handle = crate::asr::AsrHandle::new(primary_config.clone(), cache_dir);

    // ── Step 3: map CLI flags → orchestrator inputs ──────────────────
    //
    // `--language auto` is the magic word for "run LID"; any other
    // string is passed through as an ISO hint.  The orchestrator's
    // fast path handles `policy=AsConfigured` without LID either way,
    // so `--language auto --policy as-configured` is a no-op (LID
    // never runs); use `--policy auto|strict` to actually invoke it.
    let language_for_orchestrator = match language.as_deref() {
        Some("auto") => None,
        other => other.map(|s| s.to_string()),
    };

    let backend_policy = match policy {
        LidPolicy::AsConfigured => crate::asr::BackendFallback::AsConfigured,
        LidPolicy::Strict => crate::asr::BackendFallback::Strict,
        LidPolicy::Auto => crate::asr::BackendFallback::Auto {
            fallback: crate::asr::AsrConfig::new(&fallback_backend),
        },
    };

    // Runtime constructed early — we need it for the optional async
    // LID-model resolution below (text-LID auto-download via the
    // CrispASR registry), AND for the orchestrator's block_on.  Cheap
    // to construct, reuses across both calls so we don't pay the
    // setup twice.
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio runtime: {e}"))?;

    // Stage AC — audio-LID auto-resolution (Whisper + Silero + Ecapa + Firered).
    //   1. User passed `--lid-model PATH` → use it verbatim.
    //   2. No --lid-model AND --lid-method whisper AND LID fires →
    //      reuse user's `--model` when whisper-family; else download
    //      whisper-base via the CrispASR registry.
    //   3. No --lid-model AND --lid-method silero AND LID fires →
    //      auto-resolve `lid-silero` via the CrispASR registry.
    //   4. No --lid-model AND --lid-method ecapa|firered AND LID fires →
    //      auto-resolve the GGUF; Ecapa/Firered still need Phase 6
    //      session wiring, so detect_language_from_pcm will surface a
    //      clear "use whisper or silero" error at runtime.
    let needs_lid =
        language_for_orchestrator.is_none() && !matches!(policy, LidPolicy::AsConfigured);
    let lid_options = match (lid_model, lid_method, needs_lid) {
        (Some(p), method, _) => Some(crate::asr::LidOptions {
            method: method.into_lib(),
            model_path: p,
            n_threads: 2,
        }),
        (None, LidMethodChoice::Whisper, true) => {
            let lid_cache = asr_cache_dir(data_dir.clone())?;
            let resolved = rt
                .block_on(resolve_whisper_lid_model_path(&backend, &model, &lid_cache))
                .map_err(|e| format!("Whisper LID auto-resolve: {e:#}"))?;
            eprintln!(
                "[lid] auto-resolved Whisper LID model → {}",
                resolved.display()
            );
            Some(crate::asr::LidOptions {
                method: crate::asr::LidMethod::Whisper,
                model_path: resolved,
                n_threads: 2,
            })
        }
        (None, LidMethodChoice::Silero, true) => {
            let lid_cache = asr_cache_dir(data_dir.clone())?;
            let resolved = rt
                .block_on(resolve_audio_lid_model_path("lid-silero", &lid_cache))
                .map_err(|e| format!("Silero LID auto-resolve: {e:#}"))?;
            eprintln!(
                "[lid] auto-resolved Silero LID model → {}",
                resolved.display()
            );
            Some(crate::asr::LidOptions {
                method: crate::asr::LidMethod::Silero,
                model_path: resolved,
                n_threads: 2,
            })
        }
        (None, LidMethodChoice::Ecapa, true) => {
            let lid_cache = asr_cache_dir(data_dir.clone())?;
            let resolved = rt
                .block_on(resolve_audio_lid_model_path("lid-ecapa", &lid_cache))
                .map_err(|e| format!("Ecapa LID auto-resolve: {e:#}"))?;
            eprintln!(
                "[lid] auto-resolved Ecapa LID model → {}",
                resolved.display()
            );
            Some(crate::asr::LidOptions {
                method: crate::asr::LidMethod::Ecapa,
                model_path: resolved,
                n_threads: 2,
            })
        }
        (None, LidMethodChoice::Firered, true) => {
            let lid_cache = asr_cache_dir(data_dir.clone())?;
            let resolved = rt
                .block_on(resolve_audio_lid_model_path("lid-firered", &lid_cache))
                .map_err(|e| format!("FireRed LID auto-resolve: {e:#}"))?;
            eprintln!(
                "[lid] auto-resolved FireRed LID model → {}",
                resolved.display()
            );
            Some(crate::asr::LidOptions {
                method: crate::asr::LidMethod::Firered,
                model_path: resolved,
                n_threads: 2,
            })
        }
        _ => None,
    };

    // ── Step 4: orchestrate (transcribe + optional LID + routing) ────

    // P13.5 follow-up — when --stream is set, skip the LID-routing
    // orchestrator and feed PCM directly to AsrHandle::transcribe_streaming.
    // Reasons:
    //   * Routing needs LID over the first ~10 s before deciding which
    //     backend to load, which defeats the "partials as soon as
    //     possible" UX --stream is for.
    //   * Streaming is whisper-only at the C-ABI level today; the
    //     auto-routing's Switch decision would have nothing to switch
    //     TO that also supports streaming, so the orchestrator's
    //     value-add is moot.
    //   * Translate post-processing happens AFTER the full transcript
    //     is in hand, which is incompatible with streaming-as-it-arrives.
    // If the user asks for both --stream and --policy != as-configured,
    // we emit a warning and ignore the policy (rather than refusing
    // both — streaming wins, since it's the more visible intent).
    if stream {
        if !matches!(policy, LidPolicy::AsConfigured) {
            eprintln!(
                "[chat transcribe] --stream and --policy {policy:?} both set; \
                 --stream wins (LID routing requires the full PCM before \
                 deciding).  Ignoring policy."
            );
        }
        if translate_to.is_some() {
            eprintln!(
                "[chat transcribe] --stream and --translate-to both set; \
                 translation happens AFTER the stream finishes, so partials \
                 will be in the source language."
            );
        }
        eprintln!(
            "transcribing (streaming) via {} …",
            primary_config.display_name()
        );
        let final_text = rt
            .block_on(primary_handle.transcribe_streaming(
                decoded.pcm,
                language.clone(),
                false, // translate-to-EN on whisper is opt-in via the
                       // --policy translate path; not exposed on --stream
                       // for the same reason translate_to is deferred above.
                |partial| {
                    eprint!("{partial}");
                    let _ = std::io::Write::flush(&mut std::io::stderr());
                },
            ))
            .map_err(|e| format!("ASR streaming: {e:#}"))?;
        eprintln!(); // newline after the last partial

        // Optional translate post-processing on the final text.  Same
        // shape as the non-streaming branch below, just collapsed since
        // we don't have a TranscribeResult to thread through.
        let (final_emit, translation_meta) = if let Some(tgt) = translate_to.as_deref() {
            let src = language.clone().ok_or_else(|| {
                "--translate-to with --stream needs --language <ISO> (LID \
                 routing is bypassed when streaming)"
                    .to_string()
            })?;
            let translate_config = match &translate_model {
                Some(p) => crate::asr::AsrConfig::with_model_path(&translate_backend, p.to_string_lossy()),
                None => crate::asr::AsrConfig::new(&translate_backend),
            };
            let translate_cache_dir = asr_cache_dir(data_dir.clone())?;
            let translate_handle =
                crate::asr::AsrHandle::new(translate_config.clone(), translate_cache_dir);
            eprintln!(
                "translating {} → {} via {}…",
                src,
                tgt,
                translate_config.display_name()
            );
            let translated = rt
                .block_on(translate_handle.translate_text(
                    final_text.clone(),
                    src.clone(),
                    tgt.to_string(),
                    translate_max_tokens,
                ))
                .map_err(|e| format!("translate: {e:#}"))?;
            (
                translated,
                Some(serde_json::json!({
                    // Art 50(2): an explicit machine-readable marking, using the
                    // same field names the AIToolkit backend ships, so a consumer
                    // does not have to infer "translated ⟹ generated" from the
                    // presence of this block.
                    "ai_generated": true,
                    "digital_source_type": "trainedAlgorithmicMedia",
                    "from": src,
                    "to": tgt,
                    "backend": translate_backend,
                    "max_tokens": translate_max_tokens,
                    "original_text": final_text,
                })),
            )
        } else {
            (final_text.clone(), None)
        };

        // Streaming path: effective_fmt is guaranteed to be Txt or
        // Json (Srt/Vtt error'd above).  Match the same shape as the
        // buffered path's JSON envelope minus the segments (the
        // streaming wrapper concatenates partials without timing
        // breakdown).
        let payload = match effective_fmt {
            TranscriptFormat::Json => serde_json::json!({
                "text": final_emit,
                "backend": backend,
                "streaming": true,
                "language_hint": language,
                "translation": translation_meta,
                "source_path": path.display().to_string(),
                "source_sample_rate": decoded.source_sample_rate,
                "source_channels": decoded.source_channels,
                "duration_seconds": decoded.duration_seconds,
                "decode_tier": decoded.tier.as_str(),
            })
            .to_string(),
            TranscriptFormat::Txt => final_emit.clone(),
            // Unreachable: guarded above.
            TranscriptFormat::Srt | TranscriptFormat::Vtt => unreachable!(
                "--stream + srt/vtt was supposed to error before this point"
            ),
        };
        write_chat_output(&output, &payload)?;
        mark_synthetic_text_output(&output, effective_fmt, &translation_meta);
        return Ok(());
    }

    eprintln!("transcribing via {} (policy={:?})…", primary_config.display_name(), policy);
    let result = rt
        .block_on(crate::asr::transcribe_with_lid_routing(
            decoded.pcm,
            &primary_handle,
            backend_policy,
            lid_options,
            language_for_orchestrator,
        ))
        .map_err(|e| format!("ASR: {e:#}"))?;

    // ── Step 5: optional translate post-processing (P13.5 Phase 5) ──
    //
    // When --translate-to is set, the transcribed text gets a follow-
    // up MT pass via --translate-backend (default m2m100, any-to-any
    // 100 langs).  Needs to know the source language: either the
    // user passed --language ISO, or LID detected it (Phase 6) and
    // stashed it in result.language.  AsConfigured + no --language
    // hint means no source lang is known → hard error here so the
    // user knows to pick one rather than getting silent wrong output.
    let (final_text, translation_meta) = if let Some(tgt) = translate_to.as_deref() {
        let src = result
            .language
            .as_ref()
            .map(|l| l.as_str().to_owned())
            .ok_or_else(|| {
                "--translate-to needs a known source language: pass either \
                 --language <ISO> or --language auto with --policy != as-configured \
                 + --lid-model so LID can detect it"
                    .to_string()
            })?;

        let translate_config = match &translate_model {
            Some(p) => crate::asr::AsrConfig::with_model_path(&translate_backend, p.to_string_lossy()),
            None => crate::asr::AsrConfig::new(&translate_backend),
        };
        let translate_cache_dir = asr_cache_dir(data_dir.clone())?;
        let translate_handle =
            crate::asr::AsrHandle::new(translate_config.clone(), translate_cache_dir);
        eprintln!(
            "translating {} → {} via {}…",
            src,
            tgt,
            translate_config.display_name()
        );
        let translated = rt
            .block_on(translate_handle.translate_text(
                result.text.clone(),
                src.clone(),
                tgt.to_string(),
                translate_max_tokens,
            ))
            .map_err(|e| format!("translate: {e:#}"))?;
        (
            translated,
            Some(serde_json::json!({
                // Art 50(2) — see the streaming path above.
                "ai_generated": true,
                "digital_source_type": "trainedAlgorithmicMedia",
                "from": src,
                "to": tgt,
                "backend": translate_backend,
                "max_tokens": translate_max_tokens,
                "original_text": result.text,
            })),
        )
    } else {
        (result.text.clone(), None)
    };

    // ── Step 6: write out ────────────────────────────────────────────
    let decision_str = format!("{:?}", result.decision);
    let payload = match effective_fmt {
        TranscriptFormat::Json => serde_json::json!({
            "text": final_text,
            "backend": backend,
            "used_backend": result.used_config.backend,
            "language_hint": language,
            "detected_language": result.language.as_ref().map(|l| l.as_str()),
            "confidence": result.confidence,
            "decision": decision_str,
            "translation": translation_meta,
            "segments": result.segments.iter().map(|s| serde_json::json!({
                "text": s.text,
                "start": s.start_seconds,
                "end": s.end_seconds,
            })).collect::<Vec<_>>(),
            "source_path": path.display().to_string(),
            "source_sample_rate": decoded.source_sample_rate,
            "source_channels": decoded.source_channels,
            "duration_seconds": decoded.duration_seconds,
            "decode_tier": decoded.tier.as_str(),
        })
        .to_string(),
        TranscriptFormat::Txt => final_text.clone(),
        TranscriptFormat::Srt => {
            if result.segments.is_empty() {
                return Err(
                    "SRT requested but the backend returned no segments — \
                     check that the model supports timestamped output \
                     (Whisper does; some others don't)."
                        .to_string(),
                );
            }
            format_segments_srt(&result.segments)
        }
        TranscriptFormat::Vtt => {
            if result.segments.is_empty() {
                return Err(
                    "VTT requested but the backend returned no segments — \
                     check that the model supports timestamped output \
                     (Whisper does; some others don't)."
                        .to_string(),
                );
            }
            // Art 50(2): WebVTT can hold the marking in-band, so it does.
            mark_vtt(format_segments_vtt(&result.segments), &translation_meta)
        }
    };
    write_chat_output(&output, &payload)?;
    mark_synthetic_text_output(&output, effective_fmt, &translation_meta);
    Ok(())
}

// ── P13.7 Step 6 — search-CLI filter parsers ──────────────────────

/// Parse a human-readable byte size into raw bytes.  Cloud-backup
/// parity: accepts `"100"` (bytes), `"100KB"`, `"100MB"`, `"1.5GB"`,
/// `"2TB"`.  Case-insensitive, optional decimal, optional `B` /
/// `KB`/`MB`/`GB`/`TB` suffix.
fn parse_human_size(s: &str) -> Result<i64, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty size string".into());
    }
    // Find the boundary between the numeric prefix and the unit.
    let split = s
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(s.len());
    let (num_str, unit_str) = s.split_at(split);
    let num: f64 = num_str
        .trim()
        .parse()
        .map_err(|e| format!("not a number: {e}"))?;
    if num < 0.0 {
        return Err("size must be non-negative".into());
    }
    let mul: f64 = match unit_str.trim().to_uppercase().as_str() {
        "" | "B" => 1.0,
        "K" | "KB" => 1024.0,
        "M" | "MB" => 1024.0 * 1024.0,
        "G" | "GB" => 1024.0 * 1024.0 * 1024.0,
        "T" | "TB" => 1024.0_f64.powi(4),
        other => return Err(format!("unknown size unit `{other}`")),
    };
    let bytes = (num * mul).round();
    if !bytes.is_finite() || bytes > i64::MAX as f64 {
        return Err("size overflows i64".into());
    }
    Ok(bytes as i64)
}

/// Parse `YYYY-MM-DD` (or `YYYY-MM-DD HH:MM:SS` / `YYYY-MM-DDTHH:MM:SS`)
/// into Unix seconds (UTC).  Hand-written so we don't pull `chrono`
/// or `time` into src-tauri's direct deps — both are present
/// transitively but adding either as a direct dep grows the
/// surface unnecessarily for one parser.
///
/// Uses Howard Hinnant's days-from-civil algorithm for the
/// date → Unix-seconds conversion: handles years 1970..= without
/// special-casing leap years.
fn parse_iso_date_to_unix(s: &str) -> Result<i64, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty date string".into());
    }

    // Three shapes accepted: `YYYY-MM-DD`, `YYYY-MM-DD HH:MM:SS`,
    // and `YYYY-MM-DDTHH:MM:SS` (with optional trailing `Z`).
    let (date_part, time_part) = if s.len() == 10 {
        (s, "00:00:00")
    } else if let Some(t_idx) = s.find(['T', ' ']) {
        let (d, t) = s.split_at(t_idx);
        let t = t.trim_start_matches(['T', ' ']).trim_end_matches('Z');
        (d, t)
    } else {
        return Err("expected YYYY-MM-DD[ THH:MM:SS]".into());
    };

    // Date components.
    let date_components: Vec<&str> = date_part.split('-').collect();
    if date_components.len() != 3 {
        return Err(format!("malformed date `{date_part}` (need YYYY-MM-DD)"));
    }
    let y: i32 = date_components[0]
        .parse()
        .map_err(|e| format!("year parse: {e}"))?;
    let m: u32 = date_components[1]
        .parse()
        .map_err(|e| format!("month parse: {e}"))?;
    let d: u32 = date_components[2]
        .parse()
        .map_err(|e| format!("day parse: {e}"))?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(format!("date out of range: {y}-{m}-{d}"));
    }

    // Time components.
    let (hh, mm, ss) = if time_part.is_empty() {
        (0u32, 0u32, 0u32)
    } else {
        let tc: Vec<&str> = time_part.split(':').collect();
        if tc.len() != 3 {
            return Err(format!("malformed time `{time_part}` (need HH:MM:SS)"));
        }
        let hh: u32 = tc[0].parse().map_err(|e| format!("hour parse: {e}"))?;
        let mm: u32 = tc[1].parse().map_err(|e| format!("minute parse: {e}"))?;
        let ss: u32 = tc[2].parse().map_err(|e| format!("second parse: {e}"))?;
        if hh > 23 || mm > 59 || ss > 60 {
            return Err(format!("time out of range: {time_part}"));
        }
        (hh, mm, ss)
    };

    // Howard Hinnant — days_from_civil.
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = y_adj.div_euclid(400);
    let yoe = (y_adj - era * 400) as u32; // [0, 399]
    let doy = (153 * if m > 2 { m - 3 } else { m + 9 } + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    let days = era as i64 * 146097 + doe as i64 - 719468; // since 1970-01-01

    Ok(days * 86400 + hh as i64 * 3600 + mm as i64 * 60 + ss as i64)
}

/// Compact human-readable byte size — `"1.4 MB"`, `"950 KB"`, etc.
/// Mirrors cloud-backup's `format_bytes` output.
fn format_size_human(bytes: i64) -> String {
    if bytes < 0 {
        return String::new();
    }
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut idx = 0;
    while size >= 1024.0 && idx < UNITS.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    if idx == 0 {
        format!("{} {}", bytes, UNITS[idx])
    } else {
        format!("{:.1} {}", size, UNITS[idx])
    }
}

// ── Subtitle formatters (P13.5 follow-up — SRT / VTT) ─────────────

/// Render seconds as `HH:MM:SS,mmm` (SRT idiom — comma as decimal
/// separator).  Caps the hour field at `99` because SRT players
/// expect a 2-digit hour and an 8-hour audio file is well past
/// anyone's tolerance for waiting on the model anyway.
fn format_srt_time(seconds: f64) -> String {
    let total_ms = (seconds * 1000.0).round().max(0.0) as i64;
    let h = (total_ms / 3_600_000).min(99);
    let m = (total_ms / 60_000) % 60;
    let s = (total_ms / 1000) % 60;
    let ms = total_ms % 1000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

/// Render seconds as `HH:MM:SS.mmm` (WebVTT idiom — period as
/// decimal separator).  Same time-range cap as SRT.
fn format_vtt_time(seconds: f64) -> String {
    let total_ms = (seconds * 1000.0).round().max(0.0) as i64;
    let h = (total_ms / 3_600_000).min(99);
    let m = (total_ms / 60_000) % 60;
    let s = (total_ms / 1000) % 60;
    let ms = total_ms % 1000;
    format!("{h:02}:{m:02}:{s:02}.{ms:03}")
}

/// Render a [`crate::asr::AsrSegment`] slice as a SubRip (`.srt`)
/// subtitle file.  Numbering starts at 1 (SRT convention); empty
/// segments are skipped so the cue numbering stays contiguous.
fn format_segments_srt(segments: &[crate::asr::AsrSegment]) -> String {
    let mut out = String::new();
    let mut cue_idx = 1;
    for seg in segments {
        if seg.text.trim().is_empty() {
            continue;
        }
        out.push_str(&format!("{cue_idx}\n"));
        out.push_str(&format!(
            "{} --> {}\n",
            format_srt_time(seg.start_seconds),
            format_srt_time(seg.end_seconds)
        ));
        out.push_str(seg.text.trim());
        out.push_str("\n\n");
        cue_idx += 1;
    }
    out
}

/// Render a [`crate::asr::AsrSegment`] slice as a WebVTT (`.vtt`)
/// subtitle file.  Starts with the required `WEBVTT` header.
/// Cue identifiers are omitted (WebVTT allows it); empty segments
/// are skipped.
fn format_segments_vtt(segments: &[crate::asr::AsrSegment]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for seg in segments {
        if seg.text.trim().is_empty() {
            continue;
        }
        out.push_str(&format!(
            "{} --> {}\n",
            format_vtt_time(seg.start_seconds),
            format_vtt_time(seg.end_seconds)
        ));
        out.push_str(seg.text.trim());
        out.push_str("\n\n");
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn cmd_chat_tts(
    out: OutFormat,
    text: String,
    backend: String,
    model: Option<PathBuf>,
    voice: Option<PathBuf>,
    voice_ref_text: Option<String>,
    speaker: Option<String>,
    output: PathBuf,
    data_dir: Option<PathBuf>,
) -> Result<(), String> {
    if text.is_empty() {
        return Err("TTS input text is empty".to_string());
    }

    // ── Step 1: configure the session ────────────────────────────────
    let config = match &model {
        Some(p) => crate::asr::AsrConfig::with_model_path(&backend, p.to_string_lossy()),
        None => crate::asr::AsrConfig::new(&backend),
    };
    let cache_dir = asr_cache_dir(data_dir)?;
    let handle = crate::asr::AsrHandle::new(config.clone(), cache_dir);

    // ── Step 2: synthesise (async + atomic voice/speaker apply) ──────
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("tokio runtime: {e}"))?;
    let voice_opt = voice.clone().map(|p| (p, voice_ref_text.clone()));
    eprintln!("synthesising via {}…", config.display_name());
    let pcm = rt
        .block_on(handle.synthesize_with_options(text.clone(), voice_opt, speaker.clone()))
        .map_err(|e| format!("TTS: {e:#}"))?;

    // ── Step 3: write WAV ────────────────────────────────────────────
    // CrispASR TTS emits 24 kHz mono Float32 across every supported
    // backend (per Session::synthesize docstring).  Preserve that —
    // resampling to 16 kHz here would degrade the audio for no gain.
    const TTS_SAMPLE_RATE: u32 = 24_000;
    crate::audio::writer::write_wav_mono(&output, &pcm, TTS_SAMPLE_RATE)
        .map_err(|e| format!("WAV write: {e:#}"))?;
    eprintln!(
        "wrote {} samples ({:.2} s @ {} Hz) → {}",
        pcm.len(),
        pcm.len() as f64 / TTS_SAMPLE_RATE as f64,
        TTS_SAMPLE_RATE,
        output.display()
    );

    // ── Step 4: report metadata on stdout ────────────────────────────
    match out {
        OutFormat::Json => println!(
            "{}",
            serde_json::json!({
                "backend": backend,
                "text": text,
                "output": output.display().to_string(),
                "samples": pcm.len(),
                "sample_rate": TTS_SAMPLE_RATE,
                "duration_seconds": pcm.len() as f64 / TTS_SAMPLE_RATE as f64,
            })
        ),
        OutFormat::Text => println!(
            "synthesised {} samples ({:.2}s) → {}",
            pcm.len(),
            pcm.len() as f64 / TTS_SAMPLE_RATE as f64,
            output.display()
        ),
    }
    Ok(())
}

/// Write `payload` to `output`, with `-` routing to stdout.  Used by
/// `chat transcribe` only (TTS writes binary WAV via the audio writer,
/// not text via this helper).  Adds a single trailing newline to
/// match the convention of every other CLI subcommand (so output is
/// safe to pipe into `read`, `xargs -I`, etc.).
/// The provenance detail for a marking, minus the bulk.
///
/// `translation_meta` carries `original_text` so the JSON envelope can show the
/// pre-translation source. That is right for the envelope and wrong everywhere
/// else: a whole transcript inside a one-line WebVTT `NOTE` is unreadable, and
/// duplicating it into a sidecar doubles the bytes for nothing.
fn provenance_detail(meta: &serde_json::Value) -> serde_json::Value {
    let mut out = meta.clone();
    if let Some(map) = out.as_object_mut() {
        map.remove("original_text");
    }
    out
}

/// Insert the Art 50(2) marking into a WebVTT payload, after the header.
///
/// `NOTE` is in the WebVTT spec, so this is a real in-file marking rather than
/// a sidecar — the strongest carrier this format allows. Leaves the payload
/// alone if it does not start with the header it is supposed to, because
/// guessing at a malformed file risks producing a subtitle that says
/// "AI-generated" on screen.
fn mark_vtt(vtt: String, meta: &Option<serde_json::Value>) -> String {
    let Some(meta) = meta else { return vtt };
    match vtt.strip_prefix("WEBVTT\n\n") {
        Some(rest) => format!(
            "WEBVTT\n\n{}{rest}",
            crate::ai_provenance::vtt_note(provenance_detail(meta))
        ),
        None => vtt,
    }
}

/// Art 50(2) for a transcript that leaves as a file: mark it, in the strongest
/// carrier the format allows, and say which one that was.
///
/// JSON and WebVTT are already marked in-band by the time this runs. Plain text
/// and SRT have nowhere to put a marking that a reader would not mistake for
/// content — a banner line in a `.txt` is indistinguishable from the transcript,
/// and in an `.srt` it renders as a subtitle — so those get a `.ai.json`
/// sidecar and the operator is told it exists, since a sidecar nobody knows
/// about is one that gets left behind on the next copy.
///
/// Writing to stdout can carry nothing at all; that case is stated rather than
/// silently skipped. Added 2026-08-02.
fn mark_synthetic_text_output(
    output: &str,
    fmt: TranscriptFormat,
    meta: &Option<serde_json::Value>,
) {
    let Some(meta) = meta else { return };
    match fmt {
        // Marked in-band already: the envelope's `translation.ai_generated`,
        // and the NOTE block `mark_vtt` inserted.
        TranscriptFormat::Json | TranscriptFormat::Vtt => {}
        TranscriptFormat::Txt | TranscriptFormat::Srt => {
            if output == "-" {
                eprintln!(
                    "note: this transcript is machine-translated (AI-generated). \
                     stdout cannot carry a marking — write to a file, or use \
                     --transcript-format json, if you need one that travels."
                );
                return;
            }
            match crate::ai_provenance::write_sidecar(
                std::path::Path::new(output),
                provenance_detail(meta),
            ) {
                Ok(side) => eprintln!(
                    "note: this transcript is machine-translated (AI-generated). \
                     {:?} cannot carry an embedded marking, so one was written to \
                     {} — keep it alongside the transcript.",
                    fmt,
                    side.display()
                ),
                // Never fail the run over the sidecar: the transcript the user
                // waited for must not be discarded. But be loud, because a
                // quietly unmarked artifact is the outcome to avoid.
                Err(e) => eprintln!(
                    "warning: could not write the AI marking sidecar ({e}). This \
                     transcript is machine-translated and now carries no marking \
                     at all — label it yourself if you pass it on."
                ),
            }
        }
    }
}

fn write_chat_output(output: &str, payload: &str) -> Result<(), String> {
    if output == "-" {
        println!("{payload}");
        Ok(())
    } else {
        let path = PathBuf::from(output);
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("creating parent {}: {e}", parent.display()))?;
            }
        }
        let mut content = payload.to_string();
        if !content.ends_with('\n') {
            content.push('\n');
        }
        std::fs::write(&path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
        eprintln!("wrote → {}", path.display());
        Ok(())
    }
}

// ── manpage ────────────────────────────────────────────────────────────────

fn cmd_manpage(out: PathBuf) -> Result<(), String> {
    use clap::CommandFactory;
    std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
    let cmd = Cli::command();
    let man = clap_mangen::Man::new(cmd);
    let mut buf = Vec::new();
    man.render(&mut buf).map_err(|e| e.to_string())?;
    let dest = out.join("crispsorter.1");
    std::fs::write(&dest, &buf).map_err(|e| e.to_string())?;
    eprintln!("wrote {}", dest.display());
    Ok(())
}

// ── batch ──────────────────────────────────────────────────────────────────

#[derive(Subcommand, Debug)]
enum BatchCmd {
    /// Add files to the durable ingest queue (visible in the GUI on next launch).
    Add {
        /// Files or folders to enqueue for ingest.
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Target ingest level. 1=filesystem metadata only, 3=full extraction (default).
        #[arg(long, default_value_t = 3)]
        level: u8,
        /// Append to an existing job instead of creating a new one.
        #[arg(long)]
        job_id: Option<String>,
        /// Follow symbolic links and junctions inside folders (off by default).
        #[arg(long)]
        follow_symlinks: bool,
    },
    /// List ingest jobs and their file counts.
    List {
        /// Show all files for a specific job.
        #[arg(long)]
        job_id: Option<String>,
        /// Filter files by status (pending / done / error / skipped).
        #[arg(long)]
        status: Option<String>,
    },
    /// Extract text + call an LLM to infer title/author/year, then emit a sort plan.
    ///
    /// Requires an OpenAI-compatible chat endpoint (Ollama, llamacpp, OpenAI).
    /// Output: JSON sort plan `{ mode, items: [{src, dst}] }` written to --out-plan
    /// (or stdout when --out-plan is omitted). Pipe to `batch apply` to execute.
    Process {
        /// Job ID to process. Omit to process the most-recent pending job.
        #[arg(long)]
        job_id: Option<String>,
        /// Max files to process in one run. Default: all pending.
        #[arg(long)]
        limit: Option<usize>,
        /// OpenAI-compatible chat base URL. Default: http://localhost:11434/v1
        #[arg(long, default_value = "http://localhost:11434/v1")]
        llm_url: String,
        /// Model name to pass to the chat endpoint. Default: llama3
        #[arg(long, default_value = "llama3")]
        llm_model: String,
        /// API key for the endpoint. Leave empty for Ollama.
        #[arg(long, default_value = "")]
        api_key: String,
        /// Sort destination root. Default: sibling folder named "Sorted".
        #[arg(long)]
        export_path: Option<PathBuf>,
        /// Path template. Default: {Author}/{Year}/{Title}
        #[arg(long, default_value = "{Author}/{Year}/{Title}")]
        path_template: String,
        /// Write the sort plan to this file. Default: stdout.
        #[arg(long)]
        out_plan: Option<PathBuf>,
        /// Dry-run: compute plan without marking files as done.
        #[arg(long)]
        dry_run: bool,
    },
    /// Execute a JSON sort plan — move or copy files as described in the plan.
    ///
    /// Plan format:
    ///   { "mode": "move"|"copy", "items": [{ "src": "...", "dst": "..." }, ...] }
    Apply {
        /// Path to the plan JSON file. Use `-` to read from stdin.
        plan: String,
        /// Override mode from plan (move / copy).
        #[arg(long)]
        mode: Option<String>,
        /// Dry-run: print what would happen without actually moving/copying.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(serde::Deserialize)]
struct SortPlan {
    #[serde(default = "default_move")]
    mode: String,
    items: Vec<SortPlanItem>,
}
#[derive(serde::Deserialize)]
struct SortPlanItem {
    src: String,
    dst: String,
}
fn default_move() -> String { "move".to_owned() }

fn cmd_batch(out: OutFormat, data_dir: Option<PathBuf>, cmd: BatchCmd) -> Result<(), String> {
    let data_dir = resolve_data_dir(data_dir)?;
    match cmd {
        BatchCmd::Add { paths, level, job_id, follow_symlinks } => {
            let queue = crate::jobs::JobQueue::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;

            // Expand folders to individual files.
            let mut files: Vec<crate::jobs::FileEntry> = Vec::new();
            for p in &paths {
                if p.is_dir() {
                    for path in crate::fs_walk::collect_files(p, follow_symlinks).files {
                        files.push(crate::jobs::FileEntry {
                            file_path: path.to_string_lossy().into_owned(),
                            doc_id: None,
                            target_level: level,
                        });
                    }
                } else if p.exists() {
                    files.push(crate::jobs::FileEntry {
                        file_path: p.to_string_lossy().into_owned(),
                        doc_id: None,
                        target_level: level,
                    });
                } else {
                    eprintln!("warning: path does not exist: {}", p.display());
                }
            }

            let jid = if let Some(id) = job_id {
                id
            } else {
                let source_paths: Vec<String> = paths
                    .iter()
                    .map(|p| p.to_string_lossy().into_owned())
                    .collect();
                queue
                    .create_job("cli_add", &source_paths, level, None)
                    .map_err(|e| e.to_string())?
            };

            let added = queue
                .add_files(&jid, &files)
                .map_err(|e| e.to_string())?;

            match out {
                OutFormat::Json => {
                    println!("{}", serde_json::json!({
                        "job_id": jid,
                        "files_added": added,
                        "total_queued": files.len(),
                    }));
                }
                OutFormat::Text => {
                    println!("job {jid}: queued {added} file(s)");
                    println!("Open the GUI to process them (Hinzufügen → Resume).");
                }
            }
        }

        BatchCmd::List { job_id, status } => {
            let queue = crate::jobs::JobQueue::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;
            if let Some(jid) = job_id {
                let files = queue
                    .list_files(&jid, status.as_deref(), 10_000, 0)
                    .map_err(|e| e.to_string())?;
                for f in &files {
                    match out {
                        OutFormat::Json => println!("{}", serde_json::to_string(f).unwrap_or_default()),
                        OutFormat::Text => {
                            println!("[{}] {}", f.status, f.file_path);
                            if let Some(ref e) = f.error_text {
                                println!("    error: {e}");
                            }
                        }
                    }
                }
                eprintln!("{} file(s)", files.len());
            } else {
                let jobs = queue.list_jobs().map_err(|e| e.to_string())?;
                for j in &jobs {
                    match out {
                        OutFormat::Json => println!("{}", serde_json::to_string(j).unwrap_or_default()),
                        OutFormat::Text => {
                            println!(
                                "[{}] {} — {}/{} done  {} err  type={}",
                                j.status, j.id,
                                j.done_files, j.total_files,
                                j.error_files, j.job_type
                            );
                        }
                    }
                }
                eprintln!("{} job(s)", jobs.len());
            }
        }

        BatchCmd::Process { job_id, limit, llm_url, llm_model, api_key, export_path, path_template, out_plan, dry_run } => {
            // Calls an LLM to infer title/author/year — the CLI twin of the
            // gated `execute_batch`. Missed by the 2026-08-01 pass, which
            // gated `ChatCmd` and stopped there; found in the 2026-08-02 audit.
            ensure_intended_purpose_cli("batch process")?;
            let queue = crate::jobs::JobQueue::open_or_create(&data_dir)
                .map_err(|e| e.to_string())?;

            // Find job.
            let effective_job_id = if let Some(jid) = job_id {
                jid
            } else {
                let jobs = queue.list_jobs().map_err(|e| e.to_string())?;
                jobs.into_iter()
                    .filter(|j| j.status == "pending" || j.status == "running")
                    .max_by_key(|j| j.created_at)
                    .map(|j| j.id)
                    .ok_or_else(|| "No pending job found — run `batch add` first".to_string())?
            };

            let files = queue
                .list_files(&effective_job_id, Some("pending"), limit.unwrap_or(10_000) as i64, 0)
                .map_err(|e| e.to_string())?;

            if files.is_empty() {
                eprintln!("no pending files in job {effective_job_id}");
                return Ok(());
            }
            eprintln!("processing {} file(s) from job {effective_job_id}…", files.len());

            // Build tokio runtime for async HTTP + extraction.
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all().build().map_err(|e| e.to_string())?;

            let mut plan_items: Vec<serde_json::Value> = Vec::new();
            let sanitize = |s: &str| s.replace(['\\', '/', ':', '*', '?', '"', '<', '>', '|'], "_")
                .chars().take(100).collect::<String>();

            for file in &files {
                let p = std::path::PathBuf::from(&file.file_path);
                if !p.exists() {
                    eprintln!("skip (not found): {}", p.display());
                    continue;
                }

                // Extract text.
                let extracted = rt.block_on(tokio::task::spawn_blocking({
                    let pp = p.clone();
                    move || crate::extractors::extract_text_from_path(&pp)
                }))
                    .map_err(|e| e.to_string())?.ok();

                let text_sample = extracted.as_ref()
                    .map(|e| e.full_text.chars().take(4000).collect::<String>())
                    .unwrap_or_default();

                // Call LLM.
                let filename = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let prompt = format!(
                    "Extract bibliographic metadata from the text and filename.\n\
                     Output ONLY in this XML format:\n\
                     <METADATA>\n  <TITLE>...</TITLE>\n  <AUTHOR>Lastname, Firstname</AUTHOR>\n  <YEAR>YYYY</YEAR>\n</METADATA>\n\
                     Use \"Unknown\" when unavailable.\n\nFilename: \"{filename}\"\n\nText:\n{text_sample}"
                );

                let (title, author, year) = rt.block_on(async {
                    let client = reqwest::Client::new();
                    let body = serde_json::json!({
                        "model": llm_model,
                        "messages": [{"role": "user", "content": prompt}],
                        "stream": false
                    });
                    let mut req = client.post(format!("{}/chat/completions", llm_url.trim_end_matches('/')))
                        .json(&body);
                    if !api_key.is_empty() {
                        req = req.bearer_auth(&api_key);
                    }
                    let resp = req.send().await.ok()?.json::<serde_json::Value>().await.ok()?;
                    let text = resp["choices"][0]["message"]["content"].as_str()?.to_owned();
                    let title  = regex_capture(&text, r"<TITLE>(.*?)</TITLE>");
                    let author = regex_capture(&text, r"<AUTHOR>(.*?)</AUTHOR>");
                    let year   = regex_capture(&text, r"<YEAR>(\d{4})</YEAR>");
                    Some((title, author, year))
                }).unwrap_or_default();

                let title_s  = title.as_deref().unwrap_or("Unknown Title");
                let author_s = author.as_deref().unwrap_or("Unknown Author");
                let year_s   = year.as_deref().unwrap_or("0000");
                let ext      = p.extension().and_then(|e| e.to_str()).unwrap_or("");

                // Compute destination path.
                let relative = path_template
                    .replace("{Title}",    &sanitize(title_s))
                    .replace("{Author}",   &sanitize(author_s))
                    .replace("{Year}",     &sanitize(year_s))
                    .replace("{Filename}", &sanitize(&filename))
                    .replace("{Ext}",      ext);
                let base = export_path.clone().unwrap_or_else(|| {
                    p.parent().map(|d| d.join("Sorted")).unwrap_or_else(|| std::path::PathBuf::from("Sorted"))
                });
                let has_ext_token = path_template.contains("{Ext}");
                let dst = if has_ext_token {
                    base.join(&relative)
                } else {
                    base.join(format!("{relative}.{ext}"))
                };

                plan_items.push(serde_json::json!({
                    "src": file.file_path,
                    "dst": dst.display().to_string(),
                    "title": title_s,
                    "author": author_s,
                    "year": year_s,
                }));

                if !dry_run {
                    queue.mark_done(&effective_job_id, &[file.row_id])
                        .map_err(|e| e.to_string())?;
                }

                match out {
                    OutFormat::Text => eprintln!("  ✓ {} → {}", filename, dst.display()),
                    OutFormat::Json => {}
                }
            }

            let plan_json = serde_json::json!({ "mode": "move", "items": plan_items });
            let plan_str = serde_json::to_string_pretty(&plan_json).unwrap_or_default();

            if let Some(ref plan_path) = out_plan {
                std::fs::write(plan_path, &plan_str).map_err(|e| e.to_string())?;
                eprintln!("plan written to {}", plan_path.display());
            } else {
                println!("{plan_str}");
            }
            eprintln!("{} items in plan{}", plan_items.len(), if dry_run { " (dry-run)" } else { "" });
        }

        BatchCmd::Apply { plan, mode, dry_run } => {
            // Acts on AI-inferred metadata by moving the user's files, which is
            // the operation `execute_batch` is gated for. A plan can also be
            // hand-written, but gating on the applying end is what makes the
            // pipeline covered end to end however the plan was produced.
            ensure_intended_purpose_cli("batch apply")?;
            let json = if plan == "-" {
                use std::io::Read;
                let mut s = String::new();
                std::io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
                s
            } else {
                std::fs::read_to_string(&plan)
                    .map_err(|e| format!("reading {plan}: {e}"))?
            };
            let mut p: SortPlan = serde_json::from_str(&json)
                .map_err(|e| format!("parsing plan: {e}"))?;
            if let Some(m) = mode { p.mode = m; }

            let is_move = p.mode == "move";
            let mut done = 0usize;
            let mut errs = 0usize;
            for item in &p.items {
                let src = std::path::Path::new(&item.src);
                let dst = std::path::Path::new(&item.dst);
                if !src.exists() {
                    eprintln!("skip (not found): {}", item.src);
                    errs += 1;
                    continue;
                }
                if dry_run {
                    println!("{} {} -> {}", if is_move { "mv" } else { "cp" }, item.src, item.dst);
                    done += 1;
                    continue;
                }
                if let Some(parent) = dst.parent() {
                    if let Err(e) = std::fs::create_dir_all(parent) {
                        eprintln!("mkdir {}: {e}", parent.display());
                        errs += 1;
                        continue;
                    }
                }
                let result = if is_move {
                    std::fs::rename(src, dst).or_else(|_| {
                        std::fs::copy(src, dst).and_then(|_| std::fs::remove_file(src))
                    })
                } else {
                    std::fs::copy(src, dst).map(|_| ())
                };
                match result {
                    Ok(()) => {
                        match out {
                            OutFormat::Json => println!("{}", serde_json::json!({"ok": true, "src": item.src, "dst": item.dst})),
                            OutFormat::Text => println!("ok  {}", item.dst),
                        }
                        done += 1;
                    }
                    Err(e) => {
                        match out {
                            OutFormat::Json => println!("{}", serde_json::json!({"ok": false, "src": item.src, "error": e.to_string()})),
                            OutFormat::Text => eprintln!("err {} -> {}: {e}", item.src, item.dst),
                        }
                        errs += 1;
                    }
                }
            }
            eprintln!("{done} ok, {errs} errors{}",
                if dry_run { " (dry-run)" } else { "" });
        }
    }
    Ok(())
}

/// Cheap XML-tag capture without a regex crate — finds the first match of
/// `<TAG>content</TAG>` and returns `content`. Case-sensitive.
fn regex_capture(text: &str, pattern: &str) -> Option<String> {
    // Pattern is like r"<TITLE>(.*?)</TITLE>" — extract tag name and reconstruct.
    let open_end = pattern.find('>')?;
    let open_tag = &pattern[..=open_end]; // "<TITLE>"
    let close_tag_start = pattern.rfind('<')?;
    let close_tag = &pattern[close_tag_start..]; // "</TITLE>"
    let tag_name = &open_tag[1..open_tag.len() - 1]; // "TITLE"
    let _ = close_tag; let _ = tag_name;

    let start = text.find(open_tag)? + open_tag.len();
    let end_tag = format!("</{}>", &open_tag[1..open_tag.len()-1]);
    let end = text[start..].find(&end_tag)?;
    let content = text[start..start + end].trim().to_owned();
    if content.is_empty() { None } else { Some(content) }
}

fn load_or_scan(path: &str) -> Result<crate::catalog::index::FileIndex, String> {
    let p = std::path::PathBuf::from(path);
    if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("caf") {
        crate::catalog::caf::read_file(&p).map_err(|e| format!("loading {}: {e}", p.display()))
    } else if p.is_dir() {
        crate::catalog::scan::scan_dir(&p, crate::catalog::scan::ScanOptions::default())
            .map_err(|e| format!("scanning {}: {e}", p.display()))
    } else {
        Err(format!("{} is neither a .caf file nor a directory", p.display()))
    }
}

/// Cheap epoch-seconds → ISO-8601 date formatting without pulling in
/// `chrono` (already-too-many-deps-this-session). UTC, day-precision.
fn chrono_like(epoch_secs: u32) -> String {
    if epoch_secs == 0 {
        return "(unset)".to_string();
    }
    let secs = epoch_secs as i64;
    // Days since unix epoch.
    let days = secs / 86400;
    // Approximate Y-M-D — Howard Hinnant's date algorithm. We could
    // grab `chrono` but a hand-rolled formatter keeps the CLI module
    // dependency-free.
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

// ── P30 — DOCX surgery CLI ──────────────────────────────────────────────

fn cmd_docx(out: OutFormat, cmd: DocxCmd) -> Result<(), String> {
    match cmd {
        DocxCmd::Check { file } => {
            let pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            let report = crisp_docx_core::check_package(&pkg).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    let result = crate::docx_tools::DocxCheckResult {
                        valid: report.issues.is_empty(),
                        ok: report.ok.clone(),
                        // Cloned rather than moved: the exit status below
                        // still needs to inspect the issue list.
                        issues: report.issues.clone(),
                    };
                    println!("{}", serde_json::to_string_pretty(&result).unwrap());
                }
                OutFormat::Text => {
                    for item in &report.ok {
                        println!("  ✓ {item}");
                    }
                    for item in &report.issues {
                        println!("  ✗ {item}");
                    }
                    if report.issues.is_empty() {
                        println!("Valid.");
                    } else {
                        println!("{} issue(s) found.", report.issues.len());
                    }
                }
            }
            if report.issues.is_empty() { Ok(()) } else {
                Err(format!("{} issue(s)", report.issues.len()))
            }
        }
        DocxCmd::Info { file } => {
            let pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            let schema = crisp_docx_core::analyze_blueprint(&pkg).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    let bp = crate::docx_tools::DocxBlueprint {
                        // Passed through as Option: a `w:sectPr` that states
                        // no page size must serialise as null, not as 0.
                        // (Third site of the same merge resolution — git
                        // reported no conflict here because our side had not
                        // touched these lines, and the Android build is what
                        // caught it.)
                        sections: schema.sections.iter().map(|s| crate::docx_tools::DocxSection {
                            page_width_pt: s.page_width_pt,
                            page_height_pt: s.page_height_pt,
                            left_margin_pt: s.left_margin_pt,
                            right_margin_pt: s.right_margin_pt,
                            top_margin_pt: s.top_margin_pt,
                            bottom_margin_pt: s.bottom_margin_pt,
                            orientation: s.orientation.clone(),
                        }).collect(),
                        default_font: schema.default_font.clone(),
                        default_font_size_pt: schema.default_font_size_pt,
                        style_count: schema.styles.styles.len(),
                    };
                    println!("{}", serde_json::to_string_pretty(&bp).unwrap());
                }
                OutFormat::Text => {
                    println!("Font:     {} {:.0}pt", schema.default_font, schema.default_font_size_pt);
                    println!("Styles:   {}", schema.styles.styles.len());
                    println!("Sections: {}", schema.sections.len());
                    // Section geometry is optional: a `w:sectPr` may omit
                    // `w:pgSz` / `w:pgMar` entirely.  Print an em dash for
                    // what the document does not state rather than a
                    // plausible-looking default.
                    let pt = |v: Option<f64>| {
                        v.map(|x| format!("{x:.0}")).unwrap_or_else(|| "—".to_string())
                    };
                    for (i, s) in schema.sections.iter().enumerate() {
                        let orient = s.orientation.as_deref().unwrap_or("portrait");
                        println!(
                            "  §{}: {}×{} pt ({orient}), margins L{} R{} T{} B{}",
                            i + 1, pt(s.page_width_pt), pt(s.page_height_pt),
                            pt(s.left_margin_pt), pt(s.right_margin_pt),
                            pt(s.top_margin_pt), pt(s.bottom_margin_pt),
                        );
                    }
                }
            }
            Ok(())
        }
        DocxCmd::Headings { file } => {
            let pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            let inferences = crisp_docx_core::infer_heading_levels(&pkg, None)
                .map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => {
                    let items: Vec<crate::docx_tools::InferredHeading> = inferences.iter().map(|h| {
                        crate::docx_tools::InferredHeading { level: h.heading_level, text: h.preview.clone() }
                    }).collect();
                    println!("{}", serde_json::to_string_pretty(&items).unwrap());
                }
                OutFormat::Text => {
                    if inferences.is_empty() {
                        println!("No headings inferred (document may already have explicit heading styles).");
                    } else {
                        for h in &inferences {
                            let indent = "  ".repeat(h.heading_level.saturating_sub(1) as usize);
                            println!("{indent}H{} {}", h.heading_level, h.preview);
                        }
                    }
                }
            }
            Ok(())
        }
        DocxCmd::Restyle { source, blueprint, out: out_path } => {
            let source_pkg = crisp_docx_core::open(&source).map_err(|e| e.to_string())?;
            let mut blueprint_pkg = crisp_docx_core::open(&blueprint).map_err(|e| e.to_string())?;
            crisp_docx_core::transplant_body(&mut blueprint_pkg, &source_pkg)
                .map_err(|e| format!("transplant: {e}"))?;
            crisp_docx_core::save(&blueprint_pkg, &out_path).map_err(|e| e.to_string())?;
            eprintln!("Restyled → {}", out_path.display());
            Ok(())
        }
        DocxCmd::ConvertNotes { file, to, out: out_path } => {
            let target = match to.to_ascii_lowercase().as_str() {
                "footnotes" | "footnote" => crisp_docx_core::NotesKind::Footnotes,
                "endnotes" | "endnote" => crisp_docx_core::NotesKind::Endnotes,
                other => return Err(format!("unknown target '{other}', expected 'footnotes' or 'endnotes'")),
            };
            let mut pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            crisp_docx_core::convert_notes_kind(&mut pkg, target).map_err(|e| e.to_string())?;
            crisp_docx_core::save(&pkg, &out_path).map_err(|e| e.to_string())?;
            eprintln!("Converted notes → {}", out_path.display());
            Ok(())
        }
        DocxCmd::StripRsids { file, out: out_path } => {
            let mut pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            let count = crisp_docx_core::strip_rsids(&mut pkg).map_err(|e| e.to_string())?;
            crisp_docx_core::save(&pkg, &out_path).map_err(|e| e.to_string())?;
            eprintln!("Stripped {count} rsid attributes → {}", out_path.display());
            Ok(())
        }
        DocxCmd::NormalizeQuotes { file, style, out: out_path } => {
            let qs = crate::docx_tools::parse_quote_style(&style)?;
            let mut pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            crisp_docx_core::normalize_quotes_in_package(
                &mut pkg, qs, crisp_docx_core::QuoteOptions::default(),
            ).map_err(|e| e.to_string())?;
            crisp_docx_core::save(&pkg, &out_path).map_err(|e| e.to_string())?;
            eprintln!("Normalized quotes → {}", out_path.display());
            Ok(())
        }
        DocxCmd::InjectFootnotes { file, notes, out: out_path } => {
            let mut map: std::collections::BTreeMap<u32, String> = Default::default();
            for pair in &notes {
                let (n, text) = pair.split_once('=').ok_or_else(|| {
                    format!("--note expects N=text (got {pair:?})")
                })?;
                let n: u32 = n.trim().parse().map_err(|_| {
                    format!("not a marker number: {:?}", n.trim())
                })?;
                if map.insert(n, text.to_string()).is_some() {
                    // Two texts for one marker means one of them was going
                    // to be dropped; say which rather than picking.
                    return Err(format!("--note {n} given twice"));
                }
            }
            let mut pkg = crisp_docx_core::open(&file).map_err(|e| e.to_string())?;
            let refs: std::collections::BTreeMap<u32, &str> =
                map.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let report = crisp_docx_core::inject_footnotes(&mut pkg, &refs)
                .map_err(|e| e.to_string())?;
            crisp_docx_core::save(&pkg, &out_path).map_err(|e| e.to_string())?;
            eprintln!(
                "Injected {} of {} note(s) → {}",
                report.inserted,
                map.len(),
                out_path.display()
            );
            if report.inserted < map.len() {
                eprintln!(
                    "NOTE: {} marker(s) were not found in the text and were left out.",
                    map.len() - report.inserted
                );
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::{Matcher, Server};

    // ── `convert` verb ───────────────────────────────────────────────

    fn plain_tuning() -> ConvertTuning {
        ConvertTuning {
            wrap_text: 0,
            no_comments: false,
            no_notes: false,
            xml_order: false,
            engine: "auto".to_string(),
        }
    }

    /// Drives `cmd_convert` itself rather than the library call beneath
    /// it, so the argument plumbing, the `--emit` shapes and the
    /// file-writing branch are all covered.
    #[cfg(feature = "anydoc")]
    #[test]
    fn convert_writes_the_conversion_to_the_out_file() {
        let tmp = tempfile::TempDir::new().unwrap();
        let src = tmp.path().join("kapitel.rtf");
        std::fs::write(
            &src,
            br"{\rtf1\ansi\deff0 {\b Kapitel Eins}\par Der Fliesstext.\par}",
        )
        .unwrap();

        let out = tmp.path().join("kapitel.md");
        cmd_convert(OutFormat::Json, src.clone(), Some(out.clone()), "md".into(), plain_tuning())
            .expect("convert should succeed");
        let md = std::fs::read_to_string(&out).unwrap();
        assert!(md.contains("Kapitel Eins"), "got: {md}");
        assert!(md.contains("Der Fliesstext."), "got: {md}");

        // `text` drops the ATX markers; the words must survive.
        let plain = tmp.path().join("kapitel.txt");
        cmd_convert(OutFormat::Json, src, Some(plain.clone()), "text".into(), plain_tuning())
            .unwrap();
        let txt = std::fs::read_to_string(&plain).unwrap();
        assert!(txt.contains("Der Fliesstext."), "got: {txt}");
        assert!(!txt.lines().any(|l| l.starts_with('#')), "got: {txt}");
    }

    #[test]
    fn convert_rejects_a_file_it_cannot_convert() {
        let tmp = tempfile::TempDir::new().unwrap();
        let p = tmp.path().join("notes.txt");
        std::fs::write(&p, b"already plain text").unwrap();
        let err = cmd_convert(OutFormat::Json, p, None, "md".into(), plain_tuning()).unwrap_err();
        // Two legitimate reasons, each with its own fix.
        assert!(
            err.contains("not a convertible document format")
                || err.contains("--features anydoc"),
            "got: {err}"
        );
    }

    /// `--engine` must actually reroute, not just be accepted. Both engines
    /// are run over the same deck and their output compared: the native
    /// reader adds a slide heading and a Notes section that anydoc has no
    /// concept of, so identical output would mean the flag did nothing.
    #[cfg(feature = "anydoc")]
    #[test]
    fn convert_engine_flag_reroutes_pptx_to_anydoc() {
        let tmp = tempfile::TempDir::new().unwrap();
        let deck = crate::extractors::pptx::tests_support::write_sample_deck(tmp.path());

        let native_out = tmp.path().join("native.md");
        cmd_convert(
            OutFormat::Json,
            deck.clone(),
            Some(native_out.clone()),
            "md".into(),
            ConvertTuning { engine: "native".into(), ..plain_tuning() },
        )
        .expect("native engine should convert");
        let native = std::fs::read_to_string(&native_out).unwrap();

        let anydoc_out = tmp.path().join("anydoc.md");
        cmd_convert(
            OutFormat::Json,
            deck,
            Some(anydoc_out.clone()),
            "md".into(),
            ConvertTuning { engine: "anydoc".into(), ..plain_tuning() },
        )
        .expect("anydoc engine should convert the same deck");
        let generic = std::fs::read_to_string(&anydoc_out).unwrap();

        assert_ne!(native, generic, "--engine did not change the converter");
        assert!(native.contains("## Slide 1:"), "native: {native}");
        assert!(!generic.contains("## Slide 1:"), "anydoc: {generic}");
        // Both must still find the actual words on the slide.
        assert!(native.contains("Erste Folie"), "native: {native}");
        assert!(generic.contains("Erste Folie"), "anydoc: {generic}");
    }

    #[test]
    fn convert_engine_native_is_rejected_for_formats_without_one() {
        let tmp = tempfile::TempDir::new().unwrap();
        let p = tmp.path().join("book.epub");
        std::fs::write(&p, b"stub").unwrap();
        let err = cmd_convert(
            OutFormat::Json,
            p,
            None,
            "md".into(),
            ConvertTuning { engine: "native".into(), ..plain_tuning() },
        )
        .unwrap_err();
        assert!(err.contains("no dedicated reader"), "got: {err}");
    }

    #[test]
    fn convert_rejects_a_missing_file() {
        let err = cmd_convert(
            OutFormat::Json,
            PathBuf::from("/nonexistent/deck.pptx"),
            None,
            "md".into(),
            plain_tuning(),
        )
        .unwrap_err();
        assert!(err.contains("not a file"), "got: {err}");
    }

    // ── Unified `search` verb — FederatedHit mapping ─────────────────

    fn mk_local_result() -> crate::index::SearchResult {
        crate::index::SearchResult {
            doc_id: "doc-1".into(),
            location_uri: "file:///x/schimmel.md".into(),
            owner_id: String::new(),
            title: Some("Schimmelpilzgifte".into()),
            author: None,
            year: Some(2021),
            filename: Some("schimmel.md".into()),
            ext: Some("md".into()),
            language: Some("de".into()),
            snippet: "Stiftung Warentest hat Schimmelpilz-Gifte gefunden.".into(),
            score: 0.42,
            chunk_index: 0,
            metadata_json: None,
            catalog_source: None,
            volume_id: None,
            indexed_at: 0,
            source_hash: "abc123".into(),
            text_translated: None,
            text_translated_lang: None,
            url: Some("https://www.spiegel.de/wirtschaft/x".into()),
            tags: vec!["pocket-import".into()],
            summary: None,
            doc_status: None,
        }
    }

    // PLAN P36.16 — drives a real `CloudBackupClient` against a mock
    // server, so it needs the feature that lets one be constructed.
    #[cfg(feature = "cloud-backup")]
    #[tokio::test]
    async fn delta_cli_uploads_only_changed_block() {
        use crate::sync::cloud_backup::CloudBackupClient;
        use crate::sync::delta::{compute_blockmap_from_bytes, DEFAULT_BLOCK_SIZE};

        let mut server = Server::new_async().await;
        let first = vec![b'a'; DEFAULT_BLOCK_SIZE];
        let second = vec![b'b'; DEFAULT_BLOCK_SIZE];
        let old_second = vec![b'c'; DEFAULT_BLOCK_SIZE];
        let local = compute_blockmap_from_bytes(
            &[first.as_slice(), second.as_slice()].concat(),
            DEFAULT_BLOCK_SIZE,
        ).unwrap();
        let remote = compute_blockmap_from_bytes(
            &[first.as_slice(), old_second.as_slice()].concat(),
            DEFAULT_BLOCK_SIZE,
        ).unwrap();
        let get = server.mock("GET", "/api/v2/shards/file-hash/blockmap")
            .with_status(200)
            .with_body(serde_json::to_string(&remote).unwrap())
            .create_async().await;
        let put_map = server.mock("PUT", "/api/v2/shards/file-hash/blockmap")
            .with_status(200)
            .with_body(serde_json::to_string(&local).unwrap())
            .create_async().await;
        let put_changed = server.mock("PUT", "/api/v2/shards/file-hash/blocks")
            .match_query(Matcher::Regex(format!("offset={}&size={}", DEFAULT_BLOCK_SIZE, DEFAULT_BLOCK_SIZE)))
            .match_body(Matcher::Exact(String::from_utf8(second.clone()).unwrap()))
            .with_status(200).with_body(r#"{"accepted":true}"#)
            .create_async().await;
        let finalize = server.mock("POST", "/api/v2/shards/file-hash/finalize")
            .with_status(200).with_body(r#"{"finalized":true}"#)
            .create_async().await;
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), &[first.as_slice(), second.as_slice()].concat()).unwrap();
        let client = CloudBackupClient::new(server.url(), "cbk_test_key").unwrap();

        let uploaded = push_delta_file(&client, file.path(), "file-hash").await.unwrap();
        assert_eq!(uploaded, 1);
        get.assert_async().await;
        put_map.assert_async().await;
        put_changed.assert_async().await;
        finalize.assert_async().await;
    }

    #[test]
    fn local_result_maps_to_federated_with_url_tags_and_highlight() {
        let fed = local_result_to_federated(0, mk_local_result(), "schimmelpilz");
        assert_eq!(fed.source, "local");
        assert_eq!(fed.id, "local:0:doc-1");
        assert_eq!(fed.rrf_rank, 1);
        assert_eq!(fed.url.as_deref(), Some("https://www.spiegel.de/wirtschaft/x"));
        assert_eq!(fed.tags.as_deref(), Some(&["pocket-import".to_string()][..]));
        assert_eq!(fed.sha256.as_deref(), Some("abc123"));
        let snip = fed.snippet.expect("snippet");
        assert!(snip.contains("<mark>Schimmelpilz</mark>"), "got: {snip}");
    }

    #[test]
    fn federated_local_identity_retains_owner_when_source_hash_is_absent() {
        let mut first = mk_local_result();
        first.owner_id = "first".into(); first.source_hash.clear();
        let mut second = first.clone(); second.owner_id = "second".into();
        let first = local_result_to_federated(0, first, "text");
        let second = local_result_to_federated(1, second, "text");
        assert_ne!(first.id, second.id);
        assert!(first.sha256.is_none() && second.sha256.is_none());
    }

    #[test]
    fn hybrid_hit_maps_to_federated_with_url_tags_and_highlight() {
        let h = crate::sync::cloud_backup::HybridSearchHit {
            doc_id: "d".into(),
            sha256: "deadbeef".into(),
            owner_id: "o".into(),
            path: Some("/a/b.md".into()),
            filename: Some("b.md".into()),
            ext: Some("md".into()),
            parent_dir: Some("/a".into()),
            language: Some("de".into()),
            title: Some("T".into()),
            author: None,
            year: Some(2020),
            size_bytes: Some(123),
            mtime_unix: None,
            indexed_at: 0,
            full_text: Some("a long body mentioning schimmelpilz somewhere".into()),
            score: 0.9,
            score_text: None,
            score_vector: None,
            collection_id: Some("wallabag".into()),
            url: Some("https://example.com/x".into()),
            tags: Some(vec!["pocket-import".into()]),
        };
        let fed = hybrid_hit_to_federated(2, h, "schimmelpilz");
        assert_eq!(fed.source, "cloud_backup");
        assert_eq!(fed.id, "cloud_backup:deadbeef");
        assert_eq!(fed.rrf_rank, 3);
        assert_eq!(fed.url.as_deref(), Some("https://example.com/x"));
        assert_eq!(fed.tags.as_deref(), Some(&["pocket-import".to_string()][..]));
        let snip = fed.snippet.expect("snippet");
        assert!(snip.contains("<mark>schimmelpilz</mark>"), "got: {snip}");
    }

    #[test]
    fn hybrid_hit_without_body_has_no_snippet() {
        let h = crate::sync::cloud_backup::HybridSearchHit {
            doc_id: "d".into(), sha256: "s".into(), owner_id: "o".into(),
            path: None, filename: None, ext: None, parent_dir: None,
            language: None, title: None, author: None, year: None,
            size_bytes: None, mtime_unix: None, indexed_at: 0,
            full_text: None, score: 0.1, score_text: None, score_vector: None,
            collection_id: None, url: None, tags: None,
        };
        let fed = hybrid_hit_to_federated(0, h, "q");
        assert!(fed.snippet.is_none());
        assert!(fed.url.is_none());
        assert!(fed.tags.is_none());
    }

    // ── P13.7 Step 6 — search CLI filter helpers ─────────────────────

    #[test]
    fn parse_human_size_handles_known_units() {
        assert_eq!(parse_human_size("100").unwrap(), 100);
        assert_eq!(parse_human_size("100B").unwrap(), 100);
        assert_eq!(parse_human_size("100KB").unwrap(), 100 * 1024);
        assert_eq!(parse_human_size("100MB").unwrap(), 100 * 1024 * 1024);
        assert_eq!(parse_human_size("1.5GB").unwrap(),
                   (1.5_f64 * 1024.0 * 1024.0 * 1024.0).round() as i64);
        assert_eq!(parse_human_size("2TB").unwrap(),
                   2_i64 * 1024_i64.pow(4));
    }

    #[test]
    fn parse_human_size_case_insensitive_and_whitespace_tolerant() {
        assert_eq!(parse_human_size(" 100 mb ").unwrap(), 100 * 1024 * 1024);
        assert_eq!(parse_human_size("100Mb").unwrap(), 100 * 1024 * 1024);
        // Single-letter shorthand.
        assert_eq!(parse_human_size("1G").unwrap(), 1024 * 1024 * 1024);
    }

    #[test]
    fn parse_human_size_rejects_invalid() {
        assert!(parse_human_size("").is_err());
        assert!(parse_human_size("abc").is_err());
        assert!(parse_human_size("-100MB").is_err());
        assert!(parse_human_size("100XB").is_err());
    }

    #[test]
    fn parse_iso_date_to_unix_known_dates() {
        // 1970-01-01 → 0.
        assert_eq!(parse_iso_date_to_unix("1970-01-01").unwrap(), 0);
        // 2020-01-01 00:00:00 UTC → 1_577_836_800 (well-known epoch).
        assert_eq!(parse_iso_date_to_unix("2020-01-01").unwrap(), 1_577_836_800);
        // Same date with explicit time.
        assert_eq!(
            parse_iso_date_to_unix("2020-01-01T00:00:00Z").unwrap(),
            1_577_836_800
        );
        assert_eq!(
            parse_iso_date_to_unix("2020-01-01 00:00:00").unwrap(),
            1_577_836_800
        );
    }

    #[test]
    fn parse_iso_date_to_unix_leap_year() {
        // 2024-02-29 must work (leap year).  Days_from_civil handles
        // leap years implicitly — this pin catches a future
        // refactor that gets the algorithm wrong.
        let d = parse_iso_date_to_unix("2024-02-29").unwrap();
        let d_next = parse_iso_date_to_unix("2024-03-01").unwrap();
        assert_eq!(d_next - d, 86400, "Feb 29 → Mar 1 must be exactly 1 day");
    }

    #[test]
    fn parse_iso_date_to_unix_rejects_garbage() {
        assert!(parse_iso_date_to_unix("").is_err());
        assert!(parse_iso_date_to_unix("not-a-date").is_err());
        assert!(parse_iso_date_to_unix("2024-13-01").is_err());
        assert!(parse_iso_date_to_unix("2024-02-30T25:00:00").is_err());
    }

    #[test]
    fn format_size_human_known_thresholds() {
        assert_eq!(format_size_human(0), "0 B");
        assert_eq!(format_size_human(512), "512 B");
        assert_eq!(format_size_human(1024), "1.0 KB");
        assert_eq!(format_size_human(1536), "1.5 KB");
        assert_eq!(format_size_human(1024 * 1024), "1.0 MB");
        assert_eq!(format_size_human(1024_i64 * 1024 * 1024), "1.0 GB");
    }

    #[test]
    fn date_formatter_handles_known_epochs() {
        assert_eq!(chrono_like(0), "(unset)");
        // 2020-01-01 00:00:00 UTC
        assert_eq!(chrono_like(1577836800), "2020-01-01");
        // A recent known timestamp should parse without "(unset)".
        // Use std::time to derive what the current year-month is so
        // this doesn't need updating every month.
        let now_secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .min(u32::MAX as u64) as u32;
        let today = chrono_like(now_secs);
        assert_ne!(today, "(unset)");
        assert!(today.len() == 10, "expected YYYY-MM-DD, got {today:?}");
    }

    #[test]
    fn subcommands_cover_the_router() {
        // Sanity that every value clap routes is in our argv[1] sniff
        // list. If a new subcommand lands in `Command` without an
        // entry here, main.rs would silently fall through to the GUI.
        for s in ["version", "doctor", "catalog", "index", "images"] {
            assert!(SUBCOMMANDS.contains(&s), "SUBCOMMANDS missing {s}");
        }
    }

    #[test]
    fn secrets_use_parses_every_store() {
        for (argv, want) in [
            (vec!["crispsorter", "secrets", "use", "os"], SecretStoreKind::Os),
            (vec!["crispsorter", "secrets", "use", "file"], SecretStoreKind::File),
            (
                vec!["crispsorter", "secrets", "use", "file-passphrase"],
                SecretStoreKind::FilePassphrase,
            ),
            (vec!["crispsorter", "secrets", "use", "session"], SecretStoreKind::Session),
        ] {
            let cli = Cli::try_parse_from(argv.clone())
                .unwrap_or_else(|e| panic!("{argv:?} did not parse: {e}"));
            match cli.command {
                Command::Secrets {
                    cmd: SecretsCmd::Use { store, .. },
                    ..
                } => assert_eq!(store, want, "for {argv:?}"),
                other => panic!("{argv:?} routed to {other:?}"),
            }
        }
    }

    #[test]
    fn secrets_use_keychain_takes_a_path_and_a_prompt_flag() {
        // The two ways off the login keychain that still use *a* keychain:
        // one CrispSorter owns the password of, and one the user does.
        let cli = Cli::try_parse_from([
            "crispsorter",
            "secrets",
            "use",
            "keychain",
            "--keychain",
            "/tmp/x.keychain-db",
            "--prompt",
        ])
        .unwrap();
        match cli.command {
            Command::Secrets {
                cmd:
                    SecretsCmd::Use {
                        store,
                        keychain,
                        prompt,
                    },
                ..
            } => {
                assert_eq!(store, SecretStoreKind::Keychain);
                assert_eq!(keychain.as_deref(), Some(std::path::Path::new("/tmp/x.keychain-db")));
                assert!(prompt);
            }
            other => panic!("routed to {other:?}"),
        }
    }

    #[test]
    fn secrets_data_dir_is_global_across_the_subtree() {
        // `--data-dir` after the verb has to reach the vault, or a
        // non-default profile silently configures the default one.
        let cli =
            Cli::try_parse_from(["crispsorter", "secrets", "status", "--data-dir", "/tmp/prof"])
                .unwrap();
        match cli.command {
            Command::Secrets { data_dir, .. } => {
                assert_eq!(data_dir.as_deref(), Some(std::path::Path::new("/tmp/prof")));
            }
            other => panic!("routed to {other:?}"),
        }
    }

    #[test]
    fn drives_search_parses_bounded_content_options() {
        let cli = Cli::try_parse_from([
            "crispsorter", "drives", "search", "--drive", "drive-1", "invoice",
            "--path", "/docs", "--max-depth", "4", "--max-results", "7", "--content", "--json",
        ]).unwrap();
        match cli.command {
            Command::Drives { cmd: DrivesCmd::Search { drive_id, query, path, max_depth, max_results, content, json }, .. } => {
                assert_eq!(drive_id, "drive-1");
                assert_eq!(query, "invoice");
                assert_eq!(path, "/docs");
                assert_eq!(max_depth, 4);
                assert_eq!(max_results, 7);
                assert!(content && json);
            }
            other => panic!("expected Drives Search, got {other:?}"),
        }
    }

    #[test]
    fn drives_restore_deleted_parses_provider_paths() {
        let cli = Cli::try_parse_from([
            "crispsorter",
            "drives",
            "restore-deleted",
            "--drive",
            "drive-1",
            "report.pdf",
            "--destination",
            "/archive",
        ])
        .unwrap();
        match cli.command {
            Command::Drives {
                cmd:
                    DrivesCmd::RestoreDeleted {
                        drive_id,
                        trash_path,
                        destination,
                    },
                ..
            } => {
                assert_eq!(drive_id, "drive-1");
                assert_eq!(trash_path, "report.pdf");
                assert_eq!(destination.as_deref(), Some("/archive"));
            }
            other => panic!("expected Drives RestoreDeleted, got {other:?}"),
        }
    }

    /// P13 — `images extensions` is the cheapest reachable subcommand
    /// (no data dir touched), so it's the canary for "the Images
    /// surface parses at all".  Failure here means a clap derive macro
    /// rejected a field rename or a missing trait derive.
    #[test]
    fn images_extensions_parses() {
        let cli = Cli::try_parse_from(["crispsorter", "images", "extensions"]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Extensions, .. } => (),
            other => panic!("expected Images Extensions, got {other:?}"),
        }
    }

    #[test]
    fn images_list_accepts_limit_and_ext() {
        // value_delimiter = ',' should split jpg,png into two strings.
        let cli = Cli::try_parse_from([
            "crispsorter", "images", "list", "--limit", "5", "--ext", "jpg,png",
        ]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::List { limit, ext, folder }, .. } => {
                assert_eq!(limit, 5);
                assert_eq!(ext, vec!["jpg".to_owned(), "png".to_owned()]);
                assert!(folder.is_none());
            }
            other => panic!("expected Images List, got {other:?}"),
        }
    }

    #[test]
    fn images_count_accepts_folder_and_ext_overrides() {
        let cli = Cli::try_parse_from([
            "crispsorter", "images", "count",
            "--folder", "/tmp/photos",
            "--ext", "heic",
        ]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Count { ext, folder }, .. } => {
                assert_eq!(ext, vec!["heic".to_owned()]);
                assert_eq!(folder.as_deref(), Some(std::path::Path::new("/tmp/photos")));
            }
            other => panic!("expected Images Count, got {other:?}"),
        }
    }

    #[test]
    fn images_thumbnail_accepts_size_and_out() {
        let cli = Cli::try_parse_from([
            "crispsorter", "images", "thumbnail", "/tmp/x.jpg",
            "--size", "512", "--out", "/tmp/x.png",
        ]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Thumbnail { path, size, out }, .. } => {
                assert_eq!(path, std::path::PathBuf::from("/tmp/x.jpg"));
                assert_eq!(size, 512);
                assert_eq!(out.as_deref(), Some(std::path::Path::new("/tmp/x.png")));
            }
            other => panic!("expected Images Thumbnail, got {other:?}"),
        }
    }

    #[test]
    fn images_thumbnail_defaults_size_to_256_and_out_to_stdout() {
        let cli = Cli::try_parse_from(["crispsorter", "images", "thumbnail", "/tmp/x.jpg"]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Thumbnail { size, out, .. }, .. } => {
                assert_eq!(size, 256);
                assert!(out.is_none(), "default --out should be None (= stdout)");
            }
            other => panic!("expected Images Thumbnail, got {other:?}"),
        }
    }

    #[test]
    fn images_exif_parses_with_path_only() {
        let cli = Cli::try_parse_from(["crispsorter", "images", "exif", "/tmp/x.jpg"]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Exif { path }, .. } => {
                assert_eq!(path, std::path::PathBuf::from("/tmp/x.jpg"));
            }
            other => panic!("expected Images Exif, got {other:?}"),
        }
    }

    #[test]
    fn images_duplicates_accepts_ext_and_folder_overrides() {
        let cli = Cli::try_parse_from([
            "crispsorter", "images", "duplicates",
            "--ext", "jpg,heic",
            "--folder", "/Users/me/Photos",
        ]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Duplicates { ext, folder }, .. } => {
                assert_eq!(ext, vec!["jpg".to_owned(), "heic".to_owned()]);
                assert_eq!(folder.as_deref(), Some(std::path::Path::new("/Users/me/Photos")));
            }
            other => panic!("expected Images Duplicates, got {other:?}"),
        }
    }

    #[test]
    fn images_duplicates_parses_with_defaults() {
        let cli = Cli::try_parse_from(["crispsorter", "images", "duplicates"]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::Duplicates { ext, folder }, .. } => {
                assert!(ext.is_empty());
                assert!(folder.is_none());
            }
            other => panic!("expected Images Duplicates, got {other:?}"),
        }
    }

    #[test]
    fn images_near_duplicates_uses_default_threshold() {
        let cli = Cli::try_parse_from(["crispsorter", "images", "near-duplicates"]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::NearDuplicates { threshold, ext, folder }, .. } => {
                // Spec calls for default = 8.
                assert_eq!(threshold, 8);
                assert!(ext.is_empty());
                assert!(folder.is_none());
            }
            other => panic!("expected Images NearDuplicates, got {other:?}"),
        }
    }

    #[test]
    fn images_near_duplicates_accepts_threshold_override() {
        let cli = Cli::try_parse_from([
            "crispsorter", "images", "near-duplicates", "--threshold", "12",
        ]).unwrap();
        match cli.command {
            Command::Images { cmd: ImagesCmd::NearDuplicates { threshold, .. }, .. } => {
                assert_eq!(threshold, 12);
            }
            other => panic!("expected Images NearDuplicates, got {other:?}"),
        }
    }

    #[test]
    fn images_data_dir_is_global_under_subcommand() {
        // --data-dir is `global = true` on the Images variant, so it
        // can be supplied either before or after the subcommand name.
        for argv in [
            vec!["crispsorter", "images", "--data-dir", "/tmp/x", "extensions"],
            vec!["crispsorter", "images", "extensions", "--data-dir", "/tmp/x"],
        ] {
            let cli = Cli::try_parse_from(argv.clone())
                .unwrap_or_else(|e| panic!("failed parsing {argv:?}: {e}"));
            match cli.command {
                Command::Images { data_dir, cmd: ImagesCmd::Extensions } => {
                    assert_eq!(data_dir.as_deref(), Some(std::path::Path::new("/tmp/x")));
                }
                other => panic!("expected Images Extensions, got {other:?}"),
            }
        }
    }

    // ── P13.5 slice A — chat transcribe / tts clap parsing + helpers ──

    #[test]
    fn chat_transcribe_minimal_args_parse() {
        // The cheapest positive case: just a path. Backend defaults to
        // whisper, output to stdout, everything else None.  Phase 6
        // adds --policy/--fallback/--lid-model/--lid-method to this
        // variant — they all have defaults so the bare command still
        // parses; this test pins those defaults.
        let cli = Cli::try_parse_from([
            "crispsorter", "chat", "transcribe", "/tmp/foo.wav",
        ])
        .expect("transcribe with just a path should parse");
        match cli.command {
            Command::Chat { cmd: ChatCmd::Transcribe {
                path, backend, model, language, output, pure_rust, stream,
                policy, fallback_backend, lid_model, lid_method,
                translate_to, translate_backend, translate_model, translate_max_tokens, ..
            } } => {
                assert_eq!(path, PathBuf::from("/tmp/foo.wav"));
                assert_eq!(backend, "whisper", "default backend must be whisper");
                assert!(model.is_none());
                assert!(language.is_none());
                assert_eq!(output, "-", "default output is stdout");
                assert!(!pure_rust);
                assert!(!stream, "--stream is off by default");
                // Phase 6 defaults: AsConfigured (no LID), whisper fallback,
                // whisper LID method, no LID model.
                assert_eq!(policy, LidPolicy::AsConfigured);
                assert_eq!(fallback_backend, "whisper");
                assert!(lid_model.is_none());
                assert_eq!(lid_method, LidMethodChoice::Whisper);
                // Phase 5 defaults: no translate-to (translation skipped),
                // m2m100 fallback for when --translate-to IS set, no
                // explicit model, 0 = upstream default max_tokens.
                assert!(translate_to.is_none());
                assert_eq!(translate_backend, "m2m100");
                assert!(translate_model.is_none());
                assert_eq!(translate_max_tokens, 0);
            }
            other => panic!("expected Chat Transcribe, got {other:?}"),
        }
    }

    #[test]
    fn chat_transcribe_transcript_format_parses() {
        // --transcript-format flag accepts all four values + None
        // default.  Pinning the round-trip catches a clap rename
        // (e.g. `value_enum` → string list) silently breaking the
        // SRT/VTT path.
        for (cli_arg, expect) in [
            ("txt",  Some(TranscriptFormat::Txt)),
            ("json", Some(TranscriptFormat::Json)),
            ("srt",  Some(TranscriptFormat::Srt)),
            ("vtt",  Some(TranscriptFormat::Vtt)),
        ] {
            let cli = Cli::try_parse_from([
                "crispsorter", "chat", "transcribe", "/tmp/foo.wav",
                "--transcript-format", cli_arg,
            ])
            .unwrap_or_else(|e| panic!("--transcript-format {cli_arg} should parse: {e}"));
            match cli.command {
                Command::Chat { cmd: ChatCmd::Transcribe { transcript_format, .. } } => {
                    assert_eq!(transcript_format, expect);
                }
                other => panic!("expected Chat Transcribe, got {other:?}"),
            }
        }
    }

    // ── SRT / VTT formatter unit tests ───────────────────────────────

    fn sample_segments() -> Vec<crate::asr::AsrSegment> {
        vec![
            crate::asr::AsrSegment {
                text: "Hello world.".to_string(),
                start_seconds: 0.0,
                end_seconds: 1.5,
            },
            crate::asr::AsrSegment {
                text: "This is a test.".to_string(),
                start_seconds: 1.5,
                end_seconds: 3.25,
            },
            // Empty segment — must be skipped (cue numbering stays
            // contiguous on the SRT side).
            crate::asr::AsrSegment {
                text: "   ".to_string(),
                start_seconds: 3.25,
                end_seconds: 3.5,
            },
        ]
    }

    #[test]
    fn format_srt_time_round_trips_known_offsets() {
        // Pin a handful of well-known timestamps so a future
        // formatter regression (off-by-one ms, hour cap) shows up.
        assert_eq!(format_srt_time(0.0), "00:00:00,000");
        assert_eq!(format_srt_time(1.5), "00:00:01,500");
        assert_eq!(format_srt_time(59.999), "00:00:59,999");
        assert_eq!(format_srt_time(60.0), "00:01:00,000");
        assert_eq!(format_srt_time(3600.0), "01:00:00,000");
        // SRT uses a comma decimal separator (different from VTT's
        // period); this is the spec, not a typo.
        assert!(format_srt_time(1.5).contains(','));
        assert!(!format_srt_time(1.5).contains('.'));
    }

    #[test]
    fn format_vtt_time_uses_period_separator() {
        // WebVTT spec uses period as the millisecond separator.
        // Drift here would silently break any consumer that
        // distinguishes the two formats (e.g. HTML5 <track>
        // strict parsing).
        assert_eq!(format_vtt_time(0.0), "00:00:00.000");
        assert_eq!(format_vtt_time(1.5), "00:00:01.500");
        assert_eq!(format_vtt_time(3600.5), "01:00:00.500");
        assert!(format_vtt_time(1.5).contains('.'));
        assert!(!format_vtt_time(1.5).contains(','));
    }

    #[test]
    fn format_srt_renders_numbered_cues_skipping_empty() {
        let out = format_segments_srt(&sample_segments());
        assert!(out.contains("1\n00:00:00,000 --> 00:00:01,500\nHello world.\n"));
        assert!(out.contains("2\n00:00:01,500 --> 00:00:03,250\nThis is a test.\n"));
        // The whitespace-only segment must NOT produce a cue 3.
        assert!(!out.contains("3\n"), "empty segments must be skipped");
        // Cues separated by a blank line (SRT idiom).
        assert!(out.ends_with("\n\n"), "SRT must end with a blank line: {out:?}");
    }

    #[test]
    fn format_vtt_starts_with_required_header_and_no_cue_ids() {
        let out = format_segments_vtt(&sample_segments());
        // WebVTT requires the literal "WEBVTT" header followed by a
        // blank line.  Players that don't see this will reject the
        // file.
        assert!(out.starts_with("WEBVTT\n\n"), "got: {out:?}");
        // Period decimal separator
        assert!(out.contains("00:00:00.000 --> 00:00:01.500\nHello world.\n"));
        // No numbered cue identifiers in our output (WebVTT allows
        // them but we don't emit them — the timestamp line is the
        // first non-blank line of each cue).
        assert!(!out.contains("\n1\n"), "should NOT emit numbered cue ids");
    }

    #[test]
    fn is_multilingual_whisper_backend_covers_known_variants() {
        // Pin the membership list — distil-whisper deliberately EXCLUDED
        // because its model is English-only (auto-resolving it as a
        // Whisper-method LID model would always misclassify).  Drift
        // here would either silently degrade LID quality (false-positive
        // matches) OR force users back to passing --lid-model PATH
        // (false-negative matches).
        let multilingual = [
            "whisper",
            "whisper-base",
            "whisper-small",
            "whisper-medium",
            "whisper-large-v3",
        ];
        for b in multilingual {
            assert!(
                is_multilingual_whisper_backend(b),
                "{b:?} should be classified as multilingual whisper",
            );
        }
        let non_multilingual = [
            "distil-whisper",       // EN-only by training
            "parakeet",             // FastConformer-TDT, not whisper
            "qwen3",                // LLM-based, not whisper
            "",                     // empty / unknown
            "Whisper",              // case-sensitive — caller passes the
                                    // registry-canonical name
        ];
        for b in non_multilingual {
            assert!(
                !is_multilingual_whisper_backend(b),
                "{b:?} should NOT be classified as multilingual whisper",
            );
        }
    }

    #[test]
    fn format_segments_empty_input_returns_minimal_output() {
        // Edge case: a backend that returns zero segments shouldn't
        // produce a crash.  SRT gives empty string; VTT gives
        // just the WEBVTT header.
        let empty: Vec<crate::asr::AsrSegment> = vec![];
        assert_eq!(format_segments_srt(&empty), "");
        assert_eq!(format_segments_vtt(&empty), "WEBVTT\n\n");
    }

    #[test]
    fn chat_transcribe_stream_flag_parses() {
        // --stream is the P13.5 follow-up that opts into a rolling-
        // window Whisper streaming decode instead of the buffered
        // transcribe path.  Pin that the flag flips a bool field
        // through clap correctly.
        let cli = Cli::try_parse_from([
            "crispsorter", "chat", "transcribe", "/tmp/foo.wav", "--stream",
        ])
        .expect("--stream should parse");
        match cli.command {
            Command::Chat { cmd: ChatCmd::Transcribe { stream, .. } } => {
                assert!(stream);
            }
            other => panic!("expected Chat Transcribe, got {other:?}"),
        }
    }

    #[test]
    fn chat_transcribe_full_args_parse() {
        // The complete Clap tree is deep enough to overflow libtest's
        // small worker stack on Ubuntu. Keep the parser assertions intact,
        // but run them on the same explicitly sized stack as the command
        // tree tests below.
        std::thread::Builder::new()
            .name("chat-transcribe-full-args-test".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(|| {
                // All optional flags set — language hint, explicit model
                // path, output redirect, pure-rust policy, custom data dir,
                // Phase 6 routing knobs (policy/fallback/lid-model/lid-method).
                let cli = Cli::try_parse_from([
                    "crispsorter", "chat", "transcribe",
                    "/tmp/de.mp3",
                    "--backend", "parakeet",
                    "--model", "/models/parakeet.gguf",
                    "--language", "auto",
                    "--output", "/tmp/out.txt",
                    "--data-dir", "/tmp/xdg",
                    "--pure-rust",
                    "--policy", "auto",
                    "--fallback", "whisper",
                    "--lid-model", "/models/ggml-tiny.bin",
                    "--lid-method", "silero",
                    "--translate-to", "en",
                    "--translate-backend", "m2m100-wmt21",
                    "--translate-model", "/models/wmt21-de-en.gguf",
                    "--translate-max-tokens", "512",
                ])
                .expect("full-flag transcribe should parse");
                match cli.command {
                    Command::Chat { cmd: ChatCmd::Transcribe {
                        path, backend, model, language, output, data_dir, pure_rust, stream,
                        transcript_format,
                        policy, fallback_backend, lid_model, lid_method,
                        translate_to, translate_backend, translate_model, translate_max_tokens,
                    } } => {
                        assert!(!stream, "--stream not set in full-args test (covered separately)");
                        assert!(transcript_format.is_none(), "--transcript-format not set in full-args test (covered separately)");
                        assert_eq!(path, PathBuf::from("/tmp/de.mp3"));
                        assert_eq!(backend, "parakeet");
                        assert_eq!(model, Some(PathBuf::from("/models/parakeet.gguf")));
                        assert_eq!(language.as_deref(), Some("auto"));
                        assert_eq!(output, "/tmp/out.txt");
                        assert_eq!(data_dir, Some(PathBuf::from("/tmp/xdg")));
                        assert!(pure_rust);
                        assert_eq!(policy, LidPolicy::Auto);
                        assert_eq!(fallback_backend, "whisper");
                        assert_eq!(lid_model, Some(PathBuf::from("/models/ggml-tiny.bin")));
                        assert_eq!(lid_method, LidMethodChoice::Silero);
                        assert_eq!(translate_to.as_deref(), Some("en"));
                        assert_eq!(translate_backend, "m2m100-wmt21");
                        assert_eq!(translate_model, Some(PathBuf::from("/models/wmt21-de-en.gguf")));
                        assert_eq!(translate_max_tokens, 512);
                    }
                    other => panic!("expected Chat Transcribe, got {other:?}"),
                }
            })
            .expect("spawn chat transcribe parser test thread")
            .join()
            .expect("chat transcribe parser test thread should not panic");
    }

    // ── index ingest / search: the CLI-only indexing path ─────────────

    #[test]
    fn index_ingest_defaults_are_the_safe_ones() {
        // Nothing in this list may drift silently: `ocr` off keeps the
        // default run cheap, and the 300 s timeout is what stops one
        // pathological file from stalling a folder walk. The timeout
        // deliberately matches bg_ingest's EXTRACTION_TIMEOUT_SECS.
        let cli = Cli::try_parse_from(["crispsorter", "index", "ingest", "/tmp/docs"])
            .expect("bare ingest with one path should parse");
        match cli.command {
            Command::Index {
                cmd: IndexCmd::Ingest {
                    paths, ocr, ocr_min_chars, timeout, max_file_size, ext, model, ..
                },
                ..
            } => {
                assert_eq!(paths, vec![std::path::PathBuf::from("/tmp/docs")]);
                assert!(!ocr, "OCR must stay opt-in");
                assert_eq!(ocr_min_chars, 50);
                assert_eq!(timeout, 300);
                assert_eq!(max_file_size, None);
                assert!(ext.is_empty());
                assert_eq!(model, "bge-m3");
            }
            other => panic!("expected Index Ingest, got {other:?}"),
        }
    }

    #[test]
    fn index_ingest_accepts_ocr_and_filter_flags() {
        let cli = Cli::try_parse_from([
            "crispsorter", "index", "ingest", "/tmp/docs",
            "--ocr", "--ocr-min-chars", "10",
            "--max-file-size", "200MB",
            "--ext", ".PDF,docx",
            "--timeout", "0",
        ])
        .expect("ingest with the new flags should parse");
        match cli.command {
            Command::Index {
                cmd: IndexCmd::Ingest {
                    ocr, ocr_min_chars, max_file_size, ext, timeout, ..
                },
                ..
            } => {
                assert!(ocr);
                assert_eq!(ocr_min_chars, 10);
                assert_eq!(max_file_size.as_deref(), Some("200MB"));
                // Case + leading dots are normalised at use, not at parse.
                assert_eq!(ext, vec![".PDF".to_string(), "docx".to_string()]);
                assert_eq!(timeout, 0, "0 must be accepted as 'no timeout'");
            }
            other => panic!("expected Index Ingest, got {other:?}"),
        }
    }

    #[test]
    fn index_ingest_accepts_text_only() {
        let cli = Cli::try_parse_from(["crispsorter", "index", "ingest", "--text-only", "/tmp/docs"]).unwrap();
        assert!(matches!(cli.command, Command::Index { cmd: IndexCmd::Ingest { text_only: true, .. }, .. }));
    }

    #[test]
    fn index_search_defaults_to_keyword_mode() {
        // Keyword is the only mode that loads no model. It has to stay
        // the default or every `index search` pays a model load.
        let cli = Cli::try_parse_from(["crispsorter", "index", "search", "haushalt"])
            .expect("bare search should parse");
        match cli.command {
            Command::Index { cmd: IndexCmd::Search { mode, model, query, .. }, .. } => {
                assert_eq!(mode, "keyword");
                assert_eq!(model, "bge-m3");
                assert_eq!(query, "haushalt");
            }
            other => panic!("expected Index Search, got {other:?}"),
        }
    }

    #[test]
    fn index_search_accepts_semantic_and_hybrid_modes() {
        for want in ["semantic", "hybrid", "keyword"] {
            let cli = Cli::try_parse_from([
                "crispsorter", "index", "search", "q", "--mode", want,
            ])
            .unwrap_or_else(|e| panic!("--mode {want} should parse: {e}"));
            match cli.command {
                Command::Index { cmd: IndexCmd::Search { mode, .. }, .. } => {
                    assert_eq!(mode, want);
                }
                other => panic!("expected Index Search, got {other:?}"),
            }
        }
    }

    #[test]
    fn index_search_query_intent_is_explicit_and_legacy_default_is_advanced() {
        for intent in ["advanced", "natural"] {
            let cli = Cli::try_parse_from(["crispsorter", "index", "search", "alpha: AND beta?", "--query-intent", intent]).unwrap();
            match cli.command {
                Command::Index { cmd: IndexCmd::Search { query_intent, .. }, .. } => assert_eq!(query_intent, intent),
                other => panic!("expected Index Search, got {other:?}"),
            }
        }
        assert!(Cli::try_parse_from(["crispsorter", "index", "search", "query", "--query-intent", "guess"]).is_err());
        let cli = Cli::try_parse_from(["crispsorter", "index", "search", "query"]).unwrap();
        match cli.command {
            Command::Index { cmd: IndexCmd::Search { query_intent, .. }, .. } => assert_eq!(query_intent, "advanced"),
            other => panic!("expected Index Search, got {other:?}"),
        }
    }

    #[test]
    fn index_search_rejects_unknown_mode() {
        // A typo'd mode must not silently fall back to keyword — that
        // would answer a semantic question with a BM25 result set and
        // give no hint the requested ranking never ran.
        let err = Cli::try_parse_from([
            "crispsorter", "index", "search", "q", "--mode", "vector",
        ])
        .expect_err("an unknown --mode must be rejected");
        assert!(
            err.to_string().contains("vector"),
            "error should name the bad value, got: {err}"
        );
    }

    #[test]
    fn gguf_quant_parses_the_spellings_people_type() {
        use crate::index::embedder::GgufQuant;
        for (input, want) in [
            ("q8_0", GgufQuant::Q8_0),
            ("Q8_0", GgufQuant::Q8_0),
            ("q8", GgufQuant::Q8_0),
            ("q4_k", GgufQuant::Q4K),
            ("q4k", GgufQuant::Q4K),
            ("f32", GgufQuant::F32),
        ] {
            assert_eq!(GgufQuant::parse(input), Some(want), "input {input:?}");
        }
        assert_eq!(GgufQuant::parse("q6_k"), None, "unknown quant must not parse");
    }

    #[test]
    fn gguf_quant_suffixes_match_the_repo_naming_convention() {
        use crate::index::embedder::GgufQuant;
        // These strings are the filenames in cstr/<name>-GGUF; getting them
        // wrong is a 404 at download time, not a compile error.
        assert_eq!(GgufQuant::F32.suffix(), "");
        assert_eq!(GgufQuant::Q8_0.suffix(), "-q8_0");
        assert_eq!(GgufQuant::Q4K.suffix(), "-q4_k");
    }

    #[test]
    fn quant_implies_the_gguf_backend() {
        use crate::index::embedder::{EmbedderBackend, EmbedderConfig, EmbedderDevice, GgufQuant};
        let base = || {
            EmbedderConfig::new(
                crate::index::embedder::EmbedderModel::MultilingualE5Small,
                EmbedderDevice::Cpu,
                std::path::PathBuf::from("/tmp/cache"),
            )
        };
        // Without crispembed linked in, asking for GGUF must fail loudly
        // rather than quietly handing back ONNX weights.
        let got = super::apply_embedder_backend(base(), "auto", Some("q8_0"));
        if cfg!(feature = "crispembed") {
            let cfg = got.expect("auto + --quant should select gguf");
            assert_eq!(cfg.backend, EmbedderBackend::Gguf);
            assert_eq!(cfg.gguf_quant, Some(GgufQuant::Q8_0));
        } else {
            let err = got.expect_err("gguf without the feature must error");
            assert!(err.contains("crispembed"), "error should name the feature: {err}");
        }

        // No quant → ONNX, unchanged behaviour for every existing caller.
        let cfg = super::apply_embedder_backend(base(), "auto", None)
            .expect("auto without quant should stay on onnx");
        assert_eq!(cfg.backend, EmbedderBackend::Onnx);
        assert_eq!(cfg.gguf_quant, None);

        // A typo'd quant is rejected, not silently ignored.
        let err = super::apply_embedder_backend(base(), "auto", Some("q6_k"))
            .expect_err("unknown quant must error");
        assert!(err.contains("q6_k"), "error should quote the input: {err}");

        // Explicitly asking for onnx *and* a quant is contradictory.
        let err = super::apply_embedder_backend(base(), "onnx", Some("q8_0"))
            .expect_err("onnx + quant is contradictory");
        assert!(err.contains("--quant"), "error should name the flag: {err}");
    }

    #[test]
    fn index_ingest_defaults_to_the_onnx_backend() {
        let cli = Cli::try_parse_from(["crispsorter", "index", "ingest", "/tmp/d"]).unwrap();
        match cli.command {
            Command::Index { cmd: IndexCmd::Ingest { backend, quant, .. }, .. } => {
                assert_eq!(backend, "auto");
                assert_eq!(quant, None, "no quant unless asked — ONNX stays the default path");
            }
            other => panic!("expected Index Ingest, got {other:?}"),
        }
    }

    #[test]
    fn collect_ingest_files_refuses_a_missing_path() {
        // The whole point of running this before the embedder is built: a bad
        // path must cost nothing. It used to be discovered only after the
        // model download.
        let missing = std::env::temp_dir().join("crispsorter-does-not-exist-xyzzy");
        let err = super::collect_ingest_files(&[missing.clone()], &[], None, false)
            .expect_err("a path that does not exist must be an error");
        assert!(err.contains("not found"), "error should say so: {err}");
        assert!(
            err.contains("network share"),
            "error should hint at the common cause: {err}"
        );
    }

    #[test]
    fn collect_ingest_files_applies_filters_and_refuses_an_empty_result() {
        let dir = std::env::temp_dir().join(format!(
            "crispsorter-collect-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        std::fs::write(dir.join("a.pdf"), b"x").unwrap();
        std::fs::write(dir.join("b.docx"), b"x").unwrap();
        // Word's lock file: a 162-byte owner stub sitting next to any open doc.
        std::fs::write(dir.join("~$b.docx"), b"x").unwrap();

        // No filter: both real files, lock file dropped.
        let (files, skipped) = super::collect_ingest_files(&[dir.clone()], &[], None, false).unwrap();
        assert_eq!(files.len(), 2, "got {files:?}");
        assert_eq!(skipped, 1, "the ~$ lock file should be skipped");
        assert!(
            !files.iter().any(|p| p.file_name().unwrap().to_string_lossy().starts_with("~$")),
            "lock file leaked into the work-list"
        );

        // Extension filter narrows it.
        let (files, _) =
            super::collect_ingest_files(&[dir.clone()], &["pdf".to_string()], None, false).unwrap();
        assert_eq!(files.len(), 1);

        // A filter that excludes everything is an error, not a silent success
        // — otherwise a typo'd --ext looks like an empty corpus.
        let err = super::collect_ingest_files(&[dir.clone()], &["xyz".to_string()], None, false)
            .expect_err("excluding everything must error");
        assert!(err.contains("excluded"), "error should explain why: {err}");

        // Same for a size cap that excludes everything.
        let err = super::collect_ingest_files(&[dir.clone()], &[], Some(0), false)
            .expect_err("a 0-byte cap excludes everything");
        assert!(err.contains("no files to ingest"), "{err}");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parse_embedder_model_is_strict_about_unknown_names() {
        // The whole point of the shared helper: `index ingest --model
        // typo` used to build a 1024-wide BGE-M3 index without a word
        // of complaint.
        assert!(super::parse_embedder_model("bge-m3").is_ok());
        assert!(super::parse_embedder_model("BGE_M3").is_ok());
        assert!(super::parse_embedder_model("minilm").is_ok());
        let err = super::parse_embedder_model("bge-m4").expect_err("typo must error");
        assert!(err.contains("bge-m4"), "error should quote the input: {err}");
    }

    #[test]
    fn index_verbs_that_create_state_may_create_the_data_dir() {
        // `index init` is documented as the first command a CLI-only
        // install runs, so it cannot require the dir to exist already.
        // Read-only verbs must keep the friendly "nothing to read" error.
        let creating = IndexCmd::Init {
            model: "bge-m3".into(),
            device: "cpu".into(),
            backend: "auto".into(),
            quant: None,
        };
        assert!(creating.creates_data_dir());
        let reading = IndexCmd::Stats;
        assert!(!reading.creates_data_dir());
    }

    #[test]
    fn chat_tts_requires_output_path() {
        // `--output` is the only mandatory flag beyond the text
        // positional — clap should reject if it's missing.
        let err = Cli::try_parse_from([
            "crispsorter", "chat", "tts", "Hello world",
        ])
        .expect_err("tts without --output must error");
        let msg = err.to_string();
        assert!(
            msg.contains("--output") || msg.contains("output"),
            "error must name the missing arg: {msg}"
        );
    }

    #[test]
    fn chat_tts_voice_and_speaker_are_mutually_exclusive() {
        // CrispASR's TTS picks voice EITHER by path (set_voice) OR by
        // name (set_speaker_name) — never both.  clap's
        // `conflicts_with` catches misuse at parse time, before any
        // session load.  Drift here would let the runtime panic on
        // surprising upstream state.
        let err = Cli::try_parse_from([
            "crispsorter", "chat", "tts", "hi",
            "--output", "/tmp/out.wav",
            "--voice", "/voices/sophia.gguf",
            "--speaker", "tara",
        ])
        .expect_err("voice + speaker should conflict");
        assert!(
            err.to_string().contains("cannot be used with"),
            "expected conflict error, got: {err}"
        );
    }

    #[test]
    fn chat_tts_voice_ref_text_requires_voice() {
        // `--voice-ref-text` is meaningless without `--voice` (it
        // describes what the voice reference clip says).  clap's
        // `requires` should error if `--voice-ref-text` is used
        // standalone.  clap's phrasing is "the following required
        // arguments were not provided: --voice <VOICE>" — anchor
        // on the missing-arg name, not the literal verb.
        let err = Cli::try_parse_from([
            "crispsorter", "chat", "tts", "hi",
            "--output", "/tmp/out.wav",
            "--voice-ref-text", "reading test",
        ])
        .expect_err("voice-ref-text without voice should error");
        let msg = err.to_string();
        assert!(
            msg.contains("--voice"),
            "expected error to name the missing --voice arg, got: {msg}"
        );
    }

    #[test]
    fn write_chat_output_writes_file_and_adds_newline() {
        // Round-trip: write a payload, read it back, confirm it ends
        // in a newline (so downstream `read $(...)` etc. behave) and
        // the parent dir was created.
        let mut base = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        base.push(format!("crispsorter_chat_out_{nanos}"));
        let path = base.join("sub").join("transcript.txt");

        write_chat_output(&path.to_string_lossy(), "hello world")
            .expect("write_chat_output");
        assert!(path.exists(), "output file must exist");

        let body = std::fs::read_to_string(&path).unwrap();
        assert_eq!(body, "hello world\n", "must add a trailing newline");

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn write_chat_output_preserves_existing_newline() {
        // Don't double-append: payloads that already terminate in '\n'
        // round-trip byte-exact.
        let mut base = std::env::temp_dir();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        base.push(format!("crispsorter_chat_out_{nanos}.txt"));

        write_chat_output(&base.to_string_lossy(), "hi\n").unwrap();
        let body = std::fs::read_to_string(&base).unwrap();
        assert_eq!(body, "hi\n");

        let _ = std::fs::remove_file(&base);
    }

    // ── parse_page_rect / parse_rgb (pdf --rect, --color) ─────────────
    #[test]
    fn page_rect_is_parsed_one_based_into_zero_based() {
        let (page, x, y, w, h) = super::parse_page_rect("3,72,100.5,200,50").unwrap();
        assert_eq!(page, 2);
        assert_eq!((x, y, w, h), (72.0, 100.5, 200.0, 50.0));
        // Whitespace around the components is normal from a shell.
        assert_eq!(super::parse_page_rect(" 1 , 0 , 0 , 10 , 10 ").unwrap().0, 0);
    }

    #[test]
    fn page_rect_rejects_page_zero_and_malformed_specs() {
        // Page 0 would silently mean "page 1" if we let it through.
        assert!(super::parse_page_rect("0,0,0,10,10").is_err());
        assert!(super::parse_page_rect("1,0,0,10").is_err(), "too few fields");
        assert!(super::parse_page_rect("1,0,0,10,10,10").is_err(), "too many fields");
        assert!(super::parse_page_rect("1,x,0,10,10").is_err(), "non-numeric");
        assert!(super::parse_page_rect("").is_err());
    }

    #[test]
    fn rgb_is_parsed_and_range_checked() {
        assert_eq!(super::parse_rgb("0,0,0").unwrap(), [0.0, 0.0, 0.0]);
        assert_eq!(super::parse_rgb("1, 0.5,0").unwrap(), [1.0, 0.5, 0.0]);
        // 0–255 is the other common convention; taking it would draw the
        // wrong colour silently, so it must be rejected.
        assert!(super::parse_rgb("255,0,0").is_err());
        assert!(super::parse_rgb("0,0").is_err());
        assert!(super::parse_rgb("a,b,c").is_err());
    }

    // ── the new pdf surfaces parse (P32.6 / P32.9 / text) ─────────────
    #[test]
    fn pdf_editor_exports_and_recipes_are_cli_commands() {
        use clap::Parser;
        for format in ["text", "markdown", "docx"] {
            let cli = super::Cli::try_parse_from([
                "crispsorter", "--format", "json", "pdf", "export", "in.pdf",
                "--to", format, "--out", "output.file",
            ]).expect("PDF editor export should parse with the global output format");
            match cli.command {
                super::Command::Pdf { cmd: super::PdfCmd::Export { to, out, .. } } => {
                    assert_eq!(to, format);
                    assert_eq!(out, std::path::Path::new("output.file"));
                }
                other => panic!("wrong subcommand: {other:?}"),
            }
        }
        assert!(super::Cli::try_parse_from([
            "crispsorter", "pdf", "export", "in.pdf", "--to", "invalid", "--out", "out",
        ]).is_err());
        let cli = super::Cli::try_parse_from([
            "crispsorter", "pdf", "apply", "in.pdf", "--operations", "edits.json", "--out", "out.pdf",
        ]).unwrap();
        match cli.command {
            super::Command::Pdf { cmd: super::PdfCmd::Apply { operations, out, .. } } => {
                assert_eq!(operations, std::path::Path::new("edits.json"));
                assert_eq!(out, std::path::Path::new("out.pdf"));
            }
            other => panic!("wrong subcommand: {other:?}"),
        }
        assert!(super::Cli::try_parse_from([
            "crispsorter", "pdf", "apply", "in.pdf", "--out", "out.pdf",
        ]).is_err());
    }

    #[test]
    fn pdf_compress_parses_with_its_opt_outs() {
        use clap::Parser;
        let cli = super::Cli::try_parse_from([
            "crispsorter", "pdf", "compress", "in.pdf", "--out", "out.pdf",
            "--no-object-streams", "--max-objects-per-stream", "50",
        ])
        .expect("compress should parse");
        match cli.command {
            super::Command::Pdf { cmd: super::PdfCmd::Compress {
                no_object_streams, no_stream_compression, max_objects_per_stream, ..
            } } => {
                assert!(no_object_streams);
                assert!(!no_stream_compression);
                assert_eq!(max_objects_per_stream, Some(50));
            }
            other => panic!("wrong subcommand: {other:?}"),
        }
    }

    #[test]
    fn pdf_text_region_parses_and_validates_its_enums() {
        use clap::Parser;
        let cli = super::Cli::try_parse_from([
            "crispsorter", "pdf", "text-region", "in.pdf",
            "--rect", "1,72,600,300,120", "--text", "hello",
            "--font", "times-italic", "--size", "9", "--align", "justify",
            "--valign", "middle", "--out", "out.pdf",
        ])
        .expect("text-region should parse");
        match cli.command {
            super::Command::Pdf { cmd: super::PdfCmd::TextRegion {
                font, align, vertical_align, size, ..
            } } => {
                assert_eq!(font, "times-italic");
                assert_eq!(align, "justify");
                assert_eq!(vertical_align, "middle");
                assert_eq!(size, 9.0);
            }
            other => panic!("wrong subcommand: {other:?}"),
        }
        // A face with no width table would wrap wrongly, so clap must
        // refuse it rather than let it reach the layout code.
        assert!(super::Cli::try_parse_from([
            "crispsorter", "pdf", "text-region", "in.pdf",
            "--rect", "1,0,0,10,10", "--text", "x", "--font", "comic-sans",
            "--out", "o.pdf",
        ]).is_err(), "unknown --font must be rejected");
        assert!(super::Cli::try_parse_from([
            "crispsorter", "pdf", "text-region", "in.pdf",
            "--rect", "1,0,0,10,10", "--text", "x", "--align", "middle",
            "--out", "o.pdf",
        ]).is_err(), "--align does not take a vertical alignment");
    }

    #[test]
    fn every_text_region_font_name_the_cli_accepts_is_a_known_face() {
        use clap::Parser;
        for name in crate::pdf_base14::Base14::NAMES {
            let cli = super::Cli::try_parse_from([
                "crispsorter", "pdf", "text-region", "in.pdf",
                "--rect", "1,0,0,100,100", "--text", "x", "--font", name,
                "--out", "o.pdf",
            ])
            .unwrap_or_else(|e| panic!("clap rejected {name}: {e}"));
            match cli.command {
                super::Command::Pdf { cmd: super::PdfCmd::TextRegion { font, .. } } => {
                    assert!(
                        crate::pdf_base14::Base14::from_name(&font).is_some(),
                        "clap accepts {font} but from_name does not"
                    );
                }
                other => panic!("wrong subcommand: {other:?}"),
            }
        }
    }

    #[test]
    fn pdf_text_parses_with_and_without_an_output_file() {
        use clap::Parser;
        let to_stdout = super::Cli::try_parse_from(
            ["crispsorter", "pdf", "text", "in.pdf"],
        ).expect("pdf text should parse");
        match to_stdout.command {
            super::Command::Pdf { cmd: super::PdfCmd::Text { out, .. } } => {
                assert!(out.is_none());
            }
            other => panic!("wrong subcommand: {other:?}"),
        }
        let to_file = super::Cli::try_parse_from(
            ["crispsorter", "pdf", "text", "in.pdf", "--out", "t.txt"],
        ).expect("pdf text --out should parse");
        match to_file.command {
            super::Command::Pdf { cmd: super::PdfCmd::Text { out, .. } } => {
                assert_eq!(out.as_deref(), Some(std::path::Path::new("t.txt")));
            }
            other => panic!("wrong subcommand: {other:?}"),
        }
    }

    #[test]
    fn docx_inject_footnotes_parses_repeated_notes() {
        use clap::Parser;
        let cli = super::Cli::try_parse_from([
            "crispsorter", "docx", "inject-footnotes", "in.docx",
            "--note", "1=See Barth, KD II/2", "--note", "2=ibid.",
            "--out", "out.docx",
        ])
        .expect("inject-footnotes should parse");
        match cli.command {
            super::Command::Docx { cmd: super::DocxCmd::InjectFootnotes { notes, .. } } => {
                assert_eq!(notes.len(), 2);
                assert_eq!(notes[0], "1=See Barth, KD II/2");
            }
            other => panic!("wrong subcommand: {other:?}"),
        }
        // A note without any text to insert is a mistake worth catching.
        assert!(super::Cli::try_parse_from([
            "crispsorter", "docx", "inject-footnotes", "in.docx", "--out", "o.docx",
        ]).is_err(), "--note is required");
    }

    // ── parse_page_spec tests ─────────────────────────────────────────
    #[test]
    fn parse_page_spec_single() {
        assert_eq!(super::parse_page_spec("3", 10).unwrap(), vec![2]);
    }
    #[test]
    fn parse_page_spec_multiple() {
        assert_eq!(super::parse_page_spec("1,3,5", 10).unwrap(), vec![0, 2, 4]);
    }
    #[test]
    fn parse_page_spec_range() {
        assert_eq!(super::parse_page_spec("2-4", 10).unwrap(), vec![1, 2, 3]);
    }
    #[test]
    fn parse_page_spec_mixed() {
        assert_eq!(super::parse_page_spec("1,3-5,7", 10).unwrap(), vec![0, 2, 3, 4, 6]);
    }
    #[test]
    fn parse_page_spec_out_of_range() {
        assert!(super::parse_page_spec("11", 10).is_err());
    }
    #[test]
    fn parse_page_spec_zero() {
        assert!(super::parse_page_spec("0", 10).is_err());
    }
    #[test]
    fn parse_page_spec_bad_input() {
        assert!(super::parse_page_spec("abc", 10).is_err());
    }
    #[test]
    fn parse_page_spec_reversed_range() {
        assert!(super::parse_page_spec("5-3", 10).is_err());
    }
    #[test]
    fn parse_page_spec_whitespace() {
        assert_eq!(super::parse_page_spec(" 1 , 3 ", 10).unwrap(), vec![0, 2]);
    }

    #[test]
    fn pdf_split_takes_either_ranges_or_found_documents() {
        use clap::Parser;
        let parse = |args: &[&str]| super::Cli::try_parse_from([&["crispsorter", "pdf"], args].concat()).is_ok();
        assert!(parse(&["split", "a.pdf", "--pages", "1-3"]));
        assert!(parse(&["split", "a.pdf", "--documents", "--cut", "0.3"]));
        assert!(!parse(&["split", "a.pdf"]), "one of the two is required");
        assert!(!parse(&["split", "a.pdf", "--pages", "1-3", "--documents"]));
        assert!(!parse(&["split", "a.pdf", "--pages", "1-3", "--cut", "0.3"]));
        assert!(parse(&["documents", "a.pdf"]));
    }

    // ── parse_split_ranges tests ──────────────────────────────────────
    #[test]
    fn parse_split_ranges_single() {
        assert_eq!(super::parse_split_ranges("1-5", 10).unwrap(), vec![(0, 5)]);
    }
    #[test]
    fn parse_split_ranges_multiple() {
        assert_eq!(super::parse_split_ranges("1-5,6-10", 10).unwrap(), vec![(0, 5), (5, 10)]);
    }
    #[test]
    fn parse_split_ranges_out_of_range() {
        assert!(super::parse_split_ranges("1-15", 10).is_err());
    }
    #[test]
    fn parse_split_ranges_accepts_single_pages_like_the_editor() {
        assert_eq!(super::parse_split_ranges("1-3,5,7-10", 10).unwrap(), vec![(0, 3), (4, 5), (6, 10)]);
        assert!(super::parse_split_ranges("5-", 10).is_err());
    }
    #[test]
    fn parse_split_ranges_bad_input() {
        assert!(super::parse_split_ranges("a-b", 10).is_err());
    }

    #[test]
    fn pdf_page_parsers_agree_on_malformed_ranges_and_bound_expansion() {
        for spec in ["", "1junk", "+1", "1,", "1,,2", "0", "-1", "5-3", "1.5", "1e3", "1-2-3"] {
            assert!(super::parse_page_spec(spec, 10).is_err(), "page spec {spec}");
            assert!(super::parse_split_ranges(spec, 10).is_err(), "split spec {spec}");
        }
        assert!(super::parse_page_spec("1-100001", 100001).is_err());
        assert!(super::parse_page_spec("1-100000,1", 100000).is_err());
    }
}

/// Guards against a clap failure mode that only shows up at runtime.
///
/// A global argument is matched against a subcommand's argument map by
/// its *field name*, not its long flag. When a subcommand defines an
/// argument with the same field name and a different type, clap panics
/// the first time that subcommand is invoked:
///
/// ```text
/// Mismatch between definition and access of `format`. Could not
/// downcast to OutFormat, need to downcast to alloc::string::String
/// ```
///
/// Nothing catches this at build time, and the subcommand's own `--help`
/// works fine, so it survives review easily. This crate has now hit it
/// twice: once when the global was named `out` (colliding with
/// `catalog scan --out`), and again after renaming it to `format`, which
/// silently broke `pdf number --format` and `index export --format`.
/// Both were found by running the binary, not by the test suite.
#[cfg(test)]
mod global_arg_collision_tests {
    use clap::CommandFactory;

    fn collect(cmd: &clap::Command, globals: &[String], path: &str, out: &mut Vec<String>) {
        for sub in cmd.get_subcommands() {
            let sub_path = format!("{path} {}", sub.get_name());
            for arg in sub.get_arguments() {
                let id = arg.get_id().to_string();
                if globals.iter().any(|g| g == &id) {
                    out.push(format!("`{sub_path}` defines `{id}`"));
                }
            }
            collect(sub, globals, &sub_path, out);
        }
    }

    #[test]
    fn no_subcommand_shadows_a_global_argument() {
        let clashes = std::thread::Builder::new()
            .name("cli-global-collision-test".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(|| {
                let cmd = super::Cli::command();
                let globals: Vec<String> = cmd
                    .get_arguments()
                    .filter(|a| a.is_global_set())
                    .map(|a| a.get_id().to_string())
                    .collect();
                assert!(!globals.is_empty(), "expected at least one global argument");

                let mut clashes = Vec::new();
                collect(&cmd, &globals, "crispsorter", &mut clashes);
                (globals, clashes)
            })
            .expect("spawn CLI global-collision test thread")
            .join()
            .expect("CLI global-collision test thread should not panic");
        let (globals, clashes) = clashes;
        assert!(
            clashes.is_empty(),
            "these subcommand arguments shadow a global argument ({globals:?}) and will \
             panic at runtime when the subcommand is invoked — rename the field:\n  {}",
            clashes.join("\n  ")
        );
    }

    /// Every subcommand should at least be constructible; this walks the
    /// whole tree so a malformed definition surfaces in CI.
    #[test]
    fn the_command_tree_builds() {
        std::thread::Builder::new()
            .name("cli-command-tree-assert".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(|| super::Cli::command().debug_assert())
            .expect("spawn CLI command-tree assertion thread")
            .join()
            .expect("CLI command-tree assertion thread should not panic");
    }
}

/// `SUBCOMMANDS` is what decides CLI-vs-GUI in `main.rs`, and it is written
/// by hand. A verb absent from it does not produce an error the author
/// would notice — the binary opens the GUI and ignores the command line,
/// while the subcommand's own `--help` keeps working. That is how `docx`,
/// `zone` and `search` all ended up unreachable.
#[cfg(test)]
mod cli_mode_detection_tests {
    use clap::CommandFactory;

    /// Every name clap will accept at the top level, aliases included.
    fn real_names() -> Vec<String> {
        // The generated clap tree is deep enough that constructing it on
        // libtest's small worker stack can overflow on Linux. Keep this
        // test about the command tree rather than the runner's stack size.
        std::thread::Builder::new()
            .name("cli-command-tree".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(|| {
                let cmd = super::Cli::command();
                let mut names = Vec::new();
                for sub in cmd.get_subcommands() {
                    names.push(sub.get_name().to_string());
                    for alias in sub.get_all_aliases() {
                        names.push(alias.to_string());
                    }
                }
                names
            })
            .expect("spawn CLI command-tree test thread")
            .join()
            .expect("CLI command-tree test thread should not panic")
    }

    #[test]
    fn every_verb_is_detected_as_cli_mode() {
        let missing: Vec<String> = real_names()
            .into_iter()
            .filter(|n| !super::SUBCOMMANDS.contains(&n.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "these verbs exist in the clap tree but are NOT in cli::SUBCOMMANDS, so \
             `crispsorter <verb> …` will silently launch the GUI instead of running \
             them — add them to the list:\n  {}",
            missing.join("\n  ")
        );
    }

    /// The flags clap answers *itself* and then exits on — `--help` and
    /// `--version`. They never reach a subcommand, so `real_names()` (which
    /// only walks `get_subcommands()`) cannot see them, which is exactly why
    /// `--version` went missing from `SUBCOMMANDS` while `--help` was there.
    /// Derived from the clap tree rather than hardcoded, so enabling a short
    /// alias or renaming one keeps this honest.
    fn clap_self_handled_flags() -> Vec<String> {
        std::thread::Builder::new()
            .name("cli-self-flags".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(|| {
                // `build()` is what materialises clap's auto-generated
                // `help` / `version` args. Before it, `get_arguments()`
                // yields only the ones we declared, so this probe silently
                // found nothing and the assertion below was vacuous.
                let mut cmd = super::Cli::command();
                cmd.build();
                let mut out = Vec::new();
                for arg in cmd.get_arguments() {
                    // Only the two clap generates and acts on by itself.
                    // Ordinary global flags (`--format`, …) must NOT be here:
                    // they precede a verb rather than replacing one.
                    if !matches!(arg.get_id().as_str(), "help" | "version") {
                        continue;
                    }
                    if let Some(l) = arg.get_long() {
                        out.push(format!("--{l}"));
                    }
                    if let Some(s) = arg.get_short() {
                        out.push(format!("-{s}"));
                    }
                }
                out
            })
            .expect("spawn CLI self-flag test thread")
            .join()
            .expect("CLI self-flag test thread should not panic")
    }

    #[test]
    fn the_cli_stack_is_big_enough_to_build_the_command_tree() {
        // Two-sided. First: the constant must not drift below what the rest
        // of the project already established is needed (CI's RUST_MIN_STACK
        // and the 16 MiB test threads both sit at 16 MiB).
        assert!(
            super::CLI_STACK_SIZE >= 16 * 1024 * 1024,
            "CLI_STACK_SIZE fell below the 16 MiB the parser tests need"
        );

        // Second, and the part that actually matters: building *and parsing*
        // on a thread of exactly that size must not overflow. A plain
        // `Cli::command()` on the test runner's thread would not catch a
        // regression here, because libtest's stack is not the CLI's.
        std::thread::Builder::new()
            .name("cli-stack-probe".into())
            .stack_size(super::CLI_STACK_SIZE)
            .spawn(|| {
                use clap::Parser as _;
                let cli = super::Cli::try_parse_from(["crispsorter", "index", "stats"])
                    .expect("`index stats` should parse");
                assert!(matches!(
                    cli.command,
                    super::Command::Index { cmd: super::IndexCmd::Stats, .. }
                ));
            })
            .expect("spawn cli-stack-probe thread")
            .join()
            .expect(
                "building the clap tree overflowed CLI_STACK_SIZE — raise it, or \
                 `crispsorter <anything>` will die on platforms with small stacks",
            );
    }

    #[test]
    fn clap_self_handled_flags_are_detected_as_cli_mode() {
        let flags = clap_self_handled_flags();
        assert!(
            flags.iter().any(|f| f == "--version"),
            "clap should expose --version; got {flags:?}"
        );
        let missing: Vec<&String> = flags
            .iter()
            .filter(|f| !super::SUBCOMMANDS.contains(&f.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "clap answers these flags itself and exits, but they are NOT in \
             cli::SUBCOMMANDS, so `crispsorter <flag>` silently opens the GUI \
             instead of printing and exiting — add them to the list:\n  {missing:?}"
        );
    }

    #[test]
    fn the_detection_list_has_no_stale_entries() {
        // The inverse direction: a name left behind after a rename would
        // claim CLI mode for a verb clap then rejects, turning a GUI launch
        // into a usage error. clap's own flags have no subcommand to match,
        // so they are excluded here and covered by the test above instead.
        let real = real_names();
        let self_flags = clap_self_handled_flags();
        let stale: Vec<&str> = super::SUBCOMMANDS
            .iter()
            .copied()
            .filter(|n| !matches!(*n, "help"))
            .filter(|n| !self_flags.iter().any(|f| f == n))
            .filter(|n| !real.iter().any(|r| r == n))
            .collect();
        assert!(
            stale.is_empty(),
            "cli::SUBCOMMANDS names verbs the clap tree does not have: {stale:?}"
        );
    }

    #[test]
    fn a_global_flag_before_the_verb_still_selects_cli_mode() {
        // main.rs scans every argument rather than only argv[1], because
        // `--format json pdf info x.pdf` puts a flag first. Pin that: the
        // scan must find the verb anywhere in the list.
        for argv in [
            vec!["crispsorter", "docx", "check", "a.docx"],
            vec!["crispsorter", "--format", "json", "docx", "check", "a.docx"],
            vec!["crispsorter", "-f", "text", "search", "query"],
        ] {
            assert!(
                argv.iter()
                    .skip(1)
                    .any(|a| super::SUBCOMMANDS.contains(a)),
                "{argv:?} would have launched the GUI"
            );
        }
        // And the GUI launch paths must stay GUI launches.
        for argv in [vec!["crispsorter"], vec!["crispsorter", "--debug"]] {
            assert!(
                !argv.iter().skip(1).any(|a| super::SUBCOMMANDS.contains(a)),
                "{argv:?} was claimed by the CLI"
            );
        }
    }
}

#[cfg(test)]
mod conflict_policy_cli_tests {
    #[test]
    fn accepts_documented_policy_spellings() {
        use crate::sync::conflict::ConflictPolicy;
        for (input, expected) in [
            ("newest", ConflictPolicy::NewestWins),
            ("local_wins", ConflictPolicy::LocalWins),
            ("remote-wins", ConflictPolicy::RemoteWins),
            ("both", ConflictPolicy::KeepBoth),
            ("review", ConflictPolicy::Manual),
        ] {
            assert_eq!(super::parse_conflict_policy(input).unwrap(), expected);
        }
    }

    #[test]
    fn rejects_unknown_policy_with_guidance() {
        let error = super::parse_conflict_policy("overwrite").unwrap_err();
        assert!(error.contains("newest|local|remote|keep-both|manual"));
    }
}

// ── `drives` — the read side of the cloud-drive registry ───────────────────
//
// Drive creation and login live in the GUI, which owns the OAuth/keychain
// flows. The CLI needs the read side because `--drive <id>` arguments (Stage-Q
// `sync cloud-backup backup-shards`, among others) are unusable if there is no
// way to discover an id. Two error messages already told users to run
// `crispsorter drives list` before this existed.

fn cli_instantiate_drive(
    data_dir: &std::path::Path,
    config: &crate::drives::DriveConfig,
) -> Result<Box<dyn crate::drives::CloudDrive>, String> {
    let index_config = crate::index::config_persist::load(data_dir);
    crate::drives::DriveRegistry::instantiate_with_proxy(
        config,
        &cli_proxy_config(&index_config)?,
    )
    .map_err(|e| e.to_string())
}

// ── `crispsorter secrets` ───────────────────────────────────────────────────

fn secret_store_choice(
    kind: SecretStoreKind,
    keychain: Option<PathBuf>,
    prompt: bool,
) -> Result<crate::secrets::vault::BackendChoice, String> {
    use crate::secrets::vault::{BackendChoice, FileKeySource, MacUnlock};
    Ok(match kind {
        SecretStoreKind::Os => BackendChoice::OsDefault,
        SecretStoreKind::Session => BackendChoice::Session,
        SecretStoreKind::File => BackendChoice::File {
            key: FileKeySource::Device,
        },
        SecretStoreKind::FilePassphrase => BackendChoice::File {
            key: FileKeySource::Passphrase,
        },
        SecretStoreKind::Keychain => BackendChoice::MacKeychain {
            path: keychain
                .or_else(crate::secrets::vault::suggested_keychain_path)
                .ok_or_else(|| {
                    "named keychains are macOS-only; pass --keychain <path> if you know better"
                        .to_string()
                })?,
            unlock: if prompt {
                MacUnlock::Prompt
            } else {
                MacUnlock::AppManaged
            },
        },
    })
}

fn cmd_secrets(out: OutFormat, data_dir: Option<PathBuf>, cmd: SecretsCmd) -> Result<(), String> {
    use crate::secrets::vault;
    let dir = resolve_data_dir(data_dir)?;
    vault::init(dir.clone());

    match cmd {
        SecretsCmd::Status => {
            let st = vault::status();
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "dataDir": dir,
                        "status": st,
                    })
                ),
                OutFormat::Text => {
                    println!("store:     {}", st.choice.kind());
                    println!("chosen:    {}", if st.chosen { "yes" } else { "no (still on the default)" });
                    println!("unlocked:  {}", st.unlocked);
                    if st.from_env {
                        println!("note:      overridden by ${}", vault::ENV_BACKEND);
                    }
                    if st.denied {
                        println!("note:      the store refused this session; reads are paused");
                    }
                    if let Some(e) = &st.error {
                        println!("error:     {e}");
                    }
                }
            }
        }
        SecretsCmd::Keychains => {
            let list = vault::list_keychains();
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({ "keychains": list })),
                OutFormat::Text => {
                    if list.is_empty() {
                        println!("(no keychains — this is a macOS-only concept)");
                    }
                    for k in &list {
                        let tag = if k.is_login {
                            "  [login — the one that prompts]"
                        } else if k.is_ours {
                            "  [CrispSorter's own]"
                        } else {
                            ""
                        };
                        println!("{:<24} {}{}", k.name, k.path.display(), tag);
                    }
                }
            }
        }
        SecretsCmd::Use {
            store,
            keychain,
            prompt,
        } => {
            let choice = secret_store_choice(store, keychain, prompt)?;
            vault::select(choice).map_err(|e| e.to_string())?;
            let st = vault::status();
            match out {
                OutFormat::Json => println!("{}", serde_json::json!({ "ok": true, "status": st })),
                OutFormat::Text => {
                    println!("secrets are now kept in: {}", st.choice.kind());
                    if !st.unlocked {
                        println!(
                            "locked — set ${} before the next run, or unlock it in Settings",
                            vault::ENV_PASSPHRASE
                        );
                    }
                    println!("existing secrets stay where they were; `secrets migrate` copies them across");
                }
            }
        }
        SecretsCmd::CreateKeychain {
            path,
            password_from_env,
        } => {
            let _ = (&path, password_from_env);
            #[cfg(not(target_os = "macos"))]
            {
                return Err("named keychains exist only on macOS".to_string());
            }
            #[cfg(target_os = "macos")]
            {
                let path = path
                    .or_else(vault::suggested_keychain_path)
                    .ok_or_else(|| "could not work out where to put the keychain".to_string())?;
                // Never as an argument: a keychain password on the command
                // line lands in shell history and in every `ps` listing.
                let supplied = if password_from_env {
                    std::env::var("CRISPSORTER_NEW_KEYCHAIN_PASSWORD").ok()
                } else {
                    None
                };
                if password_from_env && supplied.is_none() {
                    return Err(
                        "--password-from-env was given but CRISPSORTER_NEW_KEYCHAIN_PASSWORD is unset"
                            .to_string(),
                    );
                }
                let pw = vault::mac_keychain::create_keychain(&path, &dir, supplied.as_deref())
                    .map_err(|e| e.to_string())?;
                match out {
                    OutFormat::Json => println!(
                        "{}",
                        serde_json::json!({
                            "path": path,
                            "password": pw,
                            "generated": supplied.is_none(),
                        })
                    ),
                    OutFormat::Text => {
                        println!("created {}", path.display());
                        println!("password: {pw}");
                        println!(
                            "Write that down. macOS may ask for it later — an item's access list\n\
                             is per-binary, so a rebuilt or re-signed CrispSorter has to prove\n\
                             itself again, and a password nobody knows is a keychain nobody can\n\
                             answer for. It is also saved under {}.",
                            vault::mac_keychain::password_file(&dir, &path).display()
                        );
                        println!("\nNow run:  crispsorter secrets use keychain --keychain {}", path.display());
                    }
                }
            }
        }
        SecretsCmd::Migrate { from, accounts } => {
            let source = secret_store_choice(from, None, false)?;
            let pairs: Vec<(String, String)> = if accounts.is_empty() {
                default_migration_candidates()
            } else {
                accounts
                    .iter()
                    .map(|a| {
                        a.split_once('=')
                            .map(|(s, acct)| (s.to_string(), acct.to_string()))
                            .ok_or_else(|| format!("--account expects service=account, got {a:?}"))
                    })
                    .collect::<Result<_, _>>()?
            };
            let (copied, skipped, failures) =
                vault::migrate(&source, &pairs).map_err(|e| e.to_string())?;
            match out {
                OutFormat::Json => println!(
                    "{}",
                    serde_json::json!({
                        "copied": copied,
                        "skipped": skipped,
                        "failures": failures,
                    })
                ),
                OutFormat::Text => {
                    println!("copied {copied}, not present {skipped}, failed {}", failures.len());
                    for (service, account, why) in &failures {
                        println!("  {service} / {account}: {why}");
                    }
                }
            }
        }
    }
    Ok(())
}

/// Accounts worth trying when `secrets migrate` is given no `--account`.
///
/// There is no "enumerate everything under this service" that is safe to
/// call: on macOS each row would raise its own dialog. So the default is
/// a guess — the LLM providers the app ships with — and anything else
/// gets named explicitly.
fn default_migration_candidates() -> Vec<(String, String)> {
    const PROVIDERS: &[&str] = &[
        "openai", "anthropic", "groq", "mistral", "openrouter", "together",
        "deepseek", "gemini", "cohere", "perplexity", "xai", "ollama",
    ];
    PROVIDERS
        .iter()
        .map(|p| ("CrispSorter.LLM".to_string(), format!("llm-provider:{p}")))
        .collect()
}

fn cmd_drives(
    out: OutFormat,
    data_dir: Option<PathBuf>,
    cmd: DrivesCmd,
) -> Result<(), String> {
    use crate::drives::{DriveRegistry, DriveType};

    let data_dir = resolve_data_dir(data_dir)?;
    let mut registry = DriveRegistry::open(&data_dir).map_err(|e| e.to_string())?;

    match cmd {
        DrivesCmd::Smb(options) => {
            let config = options.apply(&mut registry, &mut std::io::stdin().lock())?;
            println!("{}", serde_json::to_string_pretty(&config).map_err(|_| "Cannot serialize SMB settings")?);
            Ok(())
        }
        DrivesCmd::List { json } => {
            let json = json || matches!(out, OutFormat::Json);
            // Report which transport this build actually uses, not which the
            // provider theoretically supports: for Filen/Internxt that depends
            // on the `drive-*-native` features, and a user debugging a spawn
            // error needs to know which side they are on.
            let transport_of = |kind: &DriveType| -> &'static str {
                match kind {
                    DriveType::Filen if cfg!(feature = "drive-filen-native") => "native",
                    DriveType::Internxt if cfg!(feature = "drive-internxt-native") => "native",
                    DriveType::Filen | DriveType::Internxt => "python-cli",
                    _ => "built-in",
                }
            };

            if json {
                let rows: Vec<_> = registry
                    .drives
                    .iter()
                    .map(|d| {
                        serde_json::json!({
                            "id": d.id,
                            "label": d.label,
                            "kind": d.kind,
                            "path": d.path,
                            "transport": if d.kind == DriveType::Smb { d.smb.clone().unwrap_or_default().backend.name() } else { transport_of(&d.kind) },
                            "smb": d.smb,
                        })
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(
                        &serde_json::json!({"n": rows.len(), "drives": rows})
                    )
                    .unwrap()
                );
            } else if registry.drives.is_empty() {
                println!("no drives registered — add one in the GUI under Index → drives");
            } else {
                println!("{:<38}  {:<12}  {:<10}  {}", "ID", "KIND", "TRANSPORT", "LABEL");
                for d in &registry.drives {
                    println!(
                        "{:<38}  {:<12}  {:<10}  {}",
                        d.id,
                        d.kind.label(),
                        if d.kind == DriveType::Smb { d.smb.clone().unwrap_or_default().backend.name() } else { transport_of(&d.kind) },
                        d.label
                    );
                }
            }
            Ok(())
        }

        DrivesCmd::Ls { drive_id, path, json } => {
            let json = json || matches!(out, OutFormat::Json);
            let cfg = registry
                .drives
                .iter()
                .find(|d| d.id == drive_id)
                .ok_or_else(|| {
                    format!("drive '{drive_id}' not found; run `crispsorter drives list`")
                })?;
            let drive = cli_instantiate_drive(&data_dir, cfg)?;
            let entries = drive
                .list_dir(std::path::Path::new(&path))
                .map_err(|e| e.to_string())?;

            if json {
                let rows: Vec<_> = entries
                    .iter()
                    .map(|e| {
                        serde_json::json!({"name": e.name, "is_dir": e.is_dir, "size": e.size})
                    })
                    .collect();
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "drive": drive_id, "path": path, "n": rows.len(), "entries": rows
                    }))
                    .unwrap()
                );
            } else {
                for e in &entries {
                    let size = if e.is_dir {
                        "-".to_owned()
                    } else {
                        e.size.map(|s| s.to_string()).unwrap_or_else(|| "?".to_owned())
                    };
                    println!("{}  {:>12}  {}", if e.is_dir { "d" } else { "-" }, size, e.name);
                }
            }
            Ok(())
        }
        DrivesCmd::RestoreDeleted { drive_id, trash_path, destination } => {
            let cfg = registry
                .drives
                .iter()
                .find(|d| d.id == drive_id)
                .ok_or_else(|| format!("drive '{drive_id}' not found; run `crispsorter drives list`"))?;
            let drive = cli_instantiate_drive(&data_dir, cfg)?;
            if !drive.probed_capabilities().reversible_trash {
                return Err(format!(
                    "{} does not support restoring deleted items",
                    drive.drive_type().label()
                ));
            }
            drive
                .restore_deleted(
                    std::path::Path::new(&trash_path),
                    destination.as_deref().map(std::path::Path::new),
                )
                .map_err(|e| e.to_string())
        }
        DrivesCmd::Search { drive_id, query, path, max_depth, max_results, content, json } => {
            let query = query.trim().to_lowercase();
            if query.is_empty() { return Err("search query must not be empty".into()); }
            let limit = max_results.clamp(1, 1000);
            let cfg = registry.drives.iter().find(|d| d.id == drive_id)
                .ok_or_else(|| format!("drive '{drive_id}' not found; run `crispsorter drives list`"))?;
            let drive = cli_instantiate_drive(&data_dir, cfg)?;
            let capabilities = drive.probed_capabilities();
            if !capabilities.list {
                return Err(format!("{} does not support listing", drive.drive_type().label()));
            }
            if content && !capabilities.read {
                return Err(format!("{} does not support content reads", drive.drive_type().label()));
            }
            let mut walk_errors = |_path: &std::path::Path, _error: anyhow::Error| {};
            let scan_limit = limit.saturating_mul(100).max(limit);
            let scan = crate::drives::walk_with_scan_budget(
                drive.as_ref(), std::path::Path::new(&path), Some(max_depth.min(32)), Some(scan_limit), &mut walk_errors,
            );
            let rows: Vec<_> = scan.entries.into_iter().filter(|entry| entry.path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.to_lowercase().contains(&query)).unwrap_or(false)
                || (content && !entry.is_dir && entry.size.unwrap_or(u64::MAX) <= crate::drives::MAX_CONTENT_SEARCH_BYTES
                    && crate::drives::read_file_bounded(drive.as_ref(), &entry.path, crate::drives::MAX_CONTENT_SEARCH_BYTES).ok().map(|bytes|
                        crate::drives::content_search_matches(&bytes, &query)).unwrap_or(false)))
                .take(limit).collect();
            let json = json || matches!(out, OutFormat::Json);
            if json {
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "drive": drive_id, "path": path, "query": query, "n": rows.len(), "results": rows,
                    "scanned_entries": scan.scanned_entries, "scan_limit": scan_limit,
                    "scan_limit_reached": scan.limit_reached,
                    "results_limit_reached": rows.len() == limit
                })).unwrap());
            } else {
                if scan.limit_reached {
                    eprintln!("search scan limit reached after {} entries; results may be incomplete", scan.scanned_entries);
                }
                if rows.len() == limit {
                    eprintln!("search result limit reached; additional matches may exist");
                }
                for row in &rows {
                    println!("{}  {}", row.size.map(|n| n.to_string()).unwrap_or_else(|| "?".into()), row.path.display());
                }
            }
            Ok(())
        }
    }
}

// ── `intended-purpose` — inspect / withdraw the acknowledgement ─────────────

fn cmd_intended_purpose(out: OutFormat, cmd: IntendedPurposeCmd) -> Result<(), String> {
    use crate::intended_purpose as ip;

    match cmd {
        IntendedPurposeCmd::Show { json, data_dir } => {
            let dir = resolve_data_dir(data_dir)?;
            let rec = ip::stored(&dir);
            let current = ip::is_acknowledged(&dir);
            if json || matches!(out, OutFormat::Json) {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "acknowledged": current,
                        "statement_version": ip::STATEMENT_VERSION,
                        "record": rec.as_ref().map(|r| serde_json::json!({
                            "version": r.version,
                            "accepted_at_unix": r.accepted_at_unix,
                            "via": r.via,
                        })),
                        "data_dir": dir.display().to_string(),
                    }))
                    .unwrap()
                );
            } else {
                println!("{}", ip::STATEMENT);
                println!();
                match rec {
                    // Report the recorded version *and* the current one: the
                    // interesting case is a record that exists but is stale,
                    // which reads as "acknowledged" if you only print a boolean.
                    Some(r) => println!(
                        "acknowledged: {current}  (recorded v{} at unix {}, via {}; current v{})",
                        r.version,
                        r.accepted_at_unix,
                        if r.via.is_empty() { "unknown" } else { &r.via },
                        ip::STATEMENT_VERSION
                    ),
                    None => println!(
                        "acknowledged: {current}  (no record in {})",
                        dir.display()
                    ),
                }
            }
            Ok(())
        }
        IntendedPurposeCmd::Reset { data_dir } => {
            let dir = resolve_data_dir(data_dir)?;
            let removed = ip::reset(&dir)?;
            if matches!(out, OutFormat::Json) {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "removed": removed,
                        "data_dir": dir.display().to_string(),
                    }))
                    .unwrap()
                );
            } else if removed {
                println!("acknowledgement removed from {}", dir.display());
            } else {
                println!("no acknowledgement was recorded in {}", dir.display());
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod ocr_shared_cli_tests {
    use super::{Cli, Command};
    use clap::Parser;

    #[test]
    fn images_pdf_parses_without_an_index_or_ocr_command() {
        // The full Clap tree overflows libtest's default worker stack in
        // debug builds; the paired native job runs this without
        // RUST_MIN_STACK, so size the thread like the other parser tests.
        std::thread::Builder::new()
            .name("images-pdf-parse-test".into())
            .stack_size(16 * 1024 * 1024)
            .spawn(|| {
                let cli = Cli::try_parse_from(["crispsorter", "images", "pdf", "second.jpg", "first.jpg",
                    "--out", "homework.pdf", "--black-and-white", "--perspective"]).unwrap();
                let Command::Images { cmd: super::ImagesCmd::Pdf(options), .. } = cli.command else { panic!("expected image PDF"); };
                assert_eq!(options.inputs, vec![std::path::PathBuf::from("second.jpg"), std::path::PathBuf::from("first.jpg")]);
                assert!(options.black_and_white && options.perspective);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn every_shared_ocr_engine_accepts_language_and_cpu_options() {
        for engine in std::iter::once("auto")
            .chain(crate::extractors::ocr_policy::EMBEDDED_ENGINES.iter().copied())
            .chain(crate::extractors::ocr_policy::LEGACY_ENGINES.iter().copied()) {
            let parsed = Cli::try_parse_from(["crispsorter", "ocr", "scan.png", "--engine", engine,
                "--language", "deu", "--cpu-pixel-budget"]).unwrap();
            let Command::Ocr { engine: selected, language, cpu_pixel_budget, .. } = parsed.command else { panic!("expected OCR"); };
            assert_eq!(selected, engine);
            assert_eq!(language.as_deref(), Some("deu"));
            assert!(cpu_pixel_budget);
        }
    }

    #[test]
    fn page_journal_is_an_explicit_streaming_option() {
        std::thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(|| {
            let args = ["crispsorter", "ocr", "scan.tiff", "--page-journal", "job"];
            assert!(Cli::try_parse_from(args).is_err());
            let cli = Cli::try_parse_from(args.into_iter().chain(["--stream-pages"])).unwrap();
            let Command::Ocr { page_journal, stream_pages, .. } = cli.command else { panic!("expected OCR"); };
            assert!(stream_pages);
            assert_eq!(page_journal.as_deref(), Some(std::path::Path::new("job")));
        }).unwrap().join().unwrap();
    }

    #[test]
    fn ocr_defaults_to_shared_automatic_and_rejects_unknown_engines() {
        let parsed = Cli::try_parse_from(["crispsorter", "ocr", "scan.png"]).unwrap();
        let Command::Ocr { engine, language, cpu_pixel_budget, .. } = parsed.command else { panic!("expected OCR"); };
        assert_eq!(engine, "auto");
        assert!(language.is_none());
        assert!(!cpu_pixel_budget);
        assert!(Cli::try_parse_from(["crispsorter", "ocr", "scan.png", "--engine", "missing-engine"]).is_err());
    }

    #[test]
    fn table_accepts_saved_policy_directory_and_custom_recognizer() {
        let parsed = Cli::try_parse_from(["crispsorter", "table", "scan.png", "--data-dir", "app-settings",
            "--ocr-model", "custom-language.gguf"]).unwrap();
        let Command::Table { data_dir, ocr_model, grid, .. } = parsed.command else { panic!("expected table"); };
        assert_eq!(data_dir, Some(std::path::PathBuf::from("app-settings")));
        assert_eq!(ocr_model.as_deref(), Some("custom-language.gguf"));
        assert!(!grid);
    }

    #[test]
    fn every_document_ocr_surface_accepts_the_same_pipeline_snapshot() {
        let commands: &[&[&str]] = &[
            &["ocr", "scan.png"], &["table", "scan.png"],
            &["kie", "scan.png", "--labels", "total"],
            &["zone", "scan.png", "--template", "invoice"],
        ];
        for command in commands {
            let args = std::iter::once("crispsorter").chain(command.iter().copied())
                .chain(["--ocr-config", "pipeline.json", "--data-dir", "app-profile"]);
            let cli = Cli::try_parse_from(args).unwrap();
            let (ocr_config, data_dir) = match cli.command {
                Command::Ocr { ocr_config, data_dir, .. }
                | Command::Kie { ocr_config, data_dir, .. }
                | Command::Table { ocr_config, data_dir, .. }
                | Command::Zone { ocr_config, data_dir, .. } => (ocr_config, data_dir),
                _ => panic!("expected document OCR command"),
            };
            assert_eq!(ocr_config, Some(std::path::PathBuf::from("pipeline.json")));
            assert_eq!(data_dir, Some(std::path::PathBuf::from("app-profile")));
        }
    }

    #[test]
    fn cli_overrides_distinguish_false_flags_and_defaults_without_consuming_the_file() {
        use clap::{CommandFactory, FromArgMatches};
        let matches = Cli::command().try_get_matches_from(["crispsorter", "ocr", "--denoise",
            "scan.png", "--cpu-pixel-budget=false", "--model", "custom.gguf"]).unwrap();
        let explicit = super::ocr_options::explicit_options(matches.subcommand_matches("ocr").unwrap());
        assert!(explicit.contains("denoise") && explicit.contains("cpu_pixel_budget") && explicit.contains("det_model"));
        assert!(!explicit.contains("engine") && !explicit.contains("cleanup") && !explicit.contains("layout"));
        let cli = Cli::from_arg_matches(&matches).unwrap();
        let Command::Ocr { file, denoise, cpu_pixel_budget, det_model, .. } = cli.command else { panic!("expected OCR"); };
        assert_eq!(file, std::path::PathBuf::from("scan.png"));
        assert!(denoise && !cpu_pixel_budget);
        assert_eq!(det_model.as_deref(), Some("custom.gguf"));
    }

    #[test]
    fn diagnostic_verbosity_is_global_and_invalid_values_are_rejected() {
        let cli = Cli::try_parse_from(["crispsorter", "--log-verbosity", "silent", "version"]).unwrap();
        assert_eq!(cli.log_verbosity, "silent");
        assert!(Cli::try_parse_from(["crispsorter", "version", "--log-verbosity", "everything"]).is_err());
    }
}
