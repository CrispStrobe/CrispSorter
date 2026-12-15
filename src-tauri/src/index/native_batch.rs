//! Native, parallel full-text indexing for the desktop queue.
//!
//! The queue screen used to read every file into the webview, hash it there,
//! extract it with JavaScript libraries (pdf.js, mammoth, …) one file at a
//! time, and hash it again natively before committing 16 documents. This
//! command does the same work in Rust: several files are fingerprinted and
//! extracted concurrently with the native extractors (PDFium for PDFs), and
//! every ready document is committed through the verified batch writer,
//! which proves each source unchanged under its lease. Each file is read
//! once: the same bytes are fingerprinted and extracted (see `source_read`).
//!
//! Only formats with a native text extractor are handled, and OCR is never
//! attempted here. A file whose native extraction fails or yields no text is
//! returned as `fallback`; the caller then runs its previous path, which
//! applies the user's OCR settings. Document identity matches that path
//! exactly (plain path location, owner `local`, SHA-256 source hash), so
//! switching paths never duplicates an indexed document.

use super::ingest::{IngestPipeline, RawDocument, SourceReceipt};
use crate::AppState;
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tauri::State;

/// Formats whose native extractor needs neither OCR nor the webview.
const NATIVE_EXTENSIONS: &[&str] = &["pdf", "docx", "epub", "txt", "md", "markdown", "html", "htm"];
/// Extracted text per commit, matching the CLI's batched writer.
const COMMIT_TEXT_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_PREPARE_JOBS: usize = 4;
const MAX_PREPARE_JOBS: usize = 16;
const MAX_FILES_PER_CALL: usize = 512;
/// The previous path's owner for queue-indexed local files.
const QUEUE_OWNER: &str = "local";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeIngestFile {
    pub row_id: i64,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum NativeIngestStatus {
    /// Committed to the index.
    Indexed,
    /// Not handled natively; the caller should use its previous path.
    Fallback,
    /// Handled natively and failed; retrying elsewhere would fail the same way.
    Error,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NativeIngestOutcome {
    pub row_id: i64,
    pub status: NativeIngestStatus,
    pub doc_id: Option<String>,
    pub chunks: usize,
    pub error: Option<String>,
}

impl NativeIngestOutcome {
    fn fallback(row_id: i64, reason: impl Into<String>) -> Self {
        Self { row_id, status: NativeIngestStatus::Fallback, doc_id: None, chunks: 0, error: Some(reason.into()) }
    }
    fn error(row_id: i64, reason: impl Into<String>) -> Self {
        Self { row_id, status: NativeIngestStatus::Error, doc_id: None, chunks: 0, error: Some(reason.into()) }
    }
    fn indexed(row_id: i64, doc_id: Option<String>, chunks: usize) -> Self {
        Self { row_id, status: NativeIngestStatus::Indexed, doc_id, chunks, error: None }
    }
}

pub fn native_extension(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    NATIVE_EXTENSIONS.contains(&ext.as_str()).then_some(ext)
}

/// German/English stop-word vote, identical to the queue screen's fallback,
/// so the language facet does not change with the extraction path.
pub fn detect_language(text: &str) -> String {
    const DE: &[&str] = &["der", "die", "das", "und", "ist", "nicht", "mit", "auf", "an", "von", "zu", "für",
        "sich", "auch", "als", "bei", "aber", "nach", "durch", "über", "werden", "haben", "sein", "eine", "ein",
        "des", "dem", "den", "im", "war", "wie", "ich", "du", "er", "sie", "wir", "ihr"];
    const EN: &[&str] = &["the", "is", "are", "was", "were", "and", "or", "not", "in", "on", "at", "to", "for",
        "of", "with", "by", "from", "this", "that", "it", "they", "we", "you", "he", "she", "have", "has", "had",
        "been", "will", "would", "could", "should"];
    let sample: Vec<char> = text.chars().take(2000).collect::<String>().to_lowercase().chars().collect();
    let (de, en) = (count_js_word_matches(&sample, DE), count_js_word_matches(&sample, EN));
    if de >= en { "de".into() } else { "en".into() }
}

/// Count `/\b(w1|w2|…)\b/g` matches with JavaScript semantics: `\b` is an
/// ASCII word boundary, alternatives are tried in order, matches never overlap.
fn count_js_word_matches(sample: &[char], words: &[&str]) -> usize {
    let word_char = |c: Option<&char>| c.is_some_and(|c| c.is_ascii_alphanumeric() || *c == '_');
    let boundary = |at: usize| word_char(at.checked_sub(1).and_then(|i| sample.get(i))) != word_char(sample.get(at));
    let (mut count, mut at) = (0, 0);
    while at < sample.len() {
        let matched = boundary(at).then(|| words.iter().find_map(|word| {
            let word: Vec<char> = word.chars().collect();
            let end = at + word.len();
            (sample.get(at..end) == Some(word.as_slice()) && boundary(end)).then_some(end)
        })).flatten();
        match matched {
            Some(end) => { count += 1; at = end; }
            None => at += 1,
        }
    }
    count
}

enum Prepared {
    Ready(Box<RawDocument>, SourceReceipt),
    Fallback(String),
}

fn prepare(path: &Path) -> Prepared {
    let Some(ext) = native_extension(path) else { return Prepared::Fallback("No native extractor for this format".into()); };
    if !path.is_absolute() { return Prepared::Fallback("Native indexing requires an absolute local path".into()); }
    let metadata = match std::fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => metadata,
        Ok(_) => return Prepared::Fallback("Not a regular file".into()),
        Err(error) => return Prepared::Fallback(format!("Reading {}: {error}", path.display())),
    };
    if metadata.len() == 0 { return Prepared::Fallback("File is empty".into()); }
    let options = crate::extractors::ExtractOptions::default();
    // One read: these bytes are fingerprinted and, for formats that can, extracted.
    let keep = if crate::extractors::extracts_from_source_bytes(path, &options) { super::source_read::SHARED_READ_BYTES } else { 0 };
    let mut read = match super::source_read::read_source(path, keep) {
        Ok(read) => read,
        Err(error) => return Prepared::Fallback(format!("Reading {}: {error}", path.display())),
    };
    let extracted = match read.bytes.take() {
        Some(bytes) => crate::extractors::extract_from_source_bytes(path, options, &bytes),
        None => crate::extractors::extract_text_from_path_with_opts(path, options),
    };
    let receipt = SourceReceipt::from_read(path.to_path_buf(), &read);
    let source_hash = read.sha256;
    let extracted = match extracted {
        Ok(extracted) => extracted,
        Err(error) => return Prepared::Fallback(format!("Native extraction failed: {error:#}")),
    };
    if extracted.container_source.is_some() || !extracted.members.is_empty() {
        return Prepared::Fallback("Container documents use the container path".into());
    }
    let full_text = super::container_extract::indexed_text(&extracted).to_owned();
    if full_text.trim().is_empty() {
        return Prepared::Fallback("No native text layer; the OCR-capable path decides".into());
    }
    let full_text_md = if matches!(ext.as_str(), "md" | "markdown") { full_text.clone() } else { String::new() };
    let language = extracted.language.clone().filter(|language| !language.trim().is_empty())
        .unwrap_or_else(|| detect_language(&full_text));
    let raw = RawDocument {
        full_text,
        full_text_md,
        headings: extracted.headings,
        filename: path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(),
        ext,
        language,
        source_hash,
        location_uri: path.to_string_lossy().into_owned(),
        owner_id: QUEUE_OWNER.into(),
        tags: extracted.tags,
        mtime_unix: metadata.modified().ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs() as i64),
        file_size: Some(metadata.len() as i64),
        volume_id: crate::volume::volume_id_for_path(path),
        parent_dir: path.parent().map(|parent| parent.to_string_lossy().into_owned()),
        url: extracted.source_url,
        ..Default::default()
    };
    Prepared::Ready(Box::new(raw), receipt)
}

/// Commit ready documents in text-bounded batches; a failed batch is retried
/// document by document so one bad source cannot fail its neighbours.
async fn commit(pipeline: &IngestPipeline, ready: Vec<(i64, RawDocument, SourceReceipt)>) -> Vec<NativeIngestOutcome> {
    let mut outcomes = Vec::with_capacity(ready.len());
    let mut batch: Vec<(i64, RawDocument, SourceReceipt)> = Vec::new();
    let mut bytes = 0usize;
    for item in ready {
        let size = item.1.full_text.len() + item.1.full_text_md.len();
        if !batch.is_empty() && bytes + size > COMMIT_TEXT_BYTES {
            outcomes.extend(commit_batch(pipeline, std::mem::take(&mut batch)).await);
            bytes = 0;
        }
        bytes += size;
        batch.push(item);
    }
    if !batch.is_empty() { outcomes.extend(commit_batch(pipeline, batch).await); }
    outcomes
}

async fn commit_batch(pipeline: &IngestPipeline, batch: Vec<(i64, RawDocument, SourceReceipt)>) -> Vec<NativeIngestOutcome> {
    if batch.len() > 1 {
        let raws = batch.iter().map(|(_, raw, _)| raw.clone()).collect();
        let receipts = batch.iter().map(|(_, _, receipt)| receipt.clone()).collect();
        match pipeline.ingest_documents_batch_read(raws, receipts).await {
            Ok(stats) if stats.doc_ids.len() == batch.len() => {
                // The writer reports the batch total; attribute it evenly for display.
                let share = stats.chunk_count / batch.len();
                return batch.into_iter().zip(stats.doc_ids)
                    .map(|((row_id, _, _), doc_id)| NativeIngestOutcome::indexed(row_id, Some(doc_id), share))
                    .collect();
            }
            Ok(_) => eprintln!("[native_batch] writer did not confirm every identity; committing each file"),
            Err(error) => eprintln!("[native_batch] batch write failed; committing each file: {error:#}"),
        }
    }
    let mut outcomes = Vec::with_capacity(batch.len());
    for (row_id, raw, receipt) in batch {
        outcomes.push(match pipeline.ingest_read_document(raw, receipt).await {
            Ok(stats) => NativeIngestOutcome::indexed(row_id, stats.doc_ids.into_iter().next(), stats.chunk_count),
            Err(error) => NativeIngestOutcome::error(row_id, error.to_string()),
        });
    }
    outcomes
}

pub async fn ingest_native(pipeline: Arc<IngestPipeline>, files: Vec<NativeIngestFile>, prepare_jobs: usize) -> Vec<NativeIngestOutcome> {
    let jobs = prepare_jobs.clamp(1, MAX_PREPARE_JOBS);
    let prepared: Vec<(i64, Result<Prepared, String>)> = futures::stream::iter(files)
        .map(|file| async move {
            let path = PathBuf::from(&file.path);
            let result = tokio::task::spawn_blocking(move || prepare(&path)).await
                .map_err(|error| format!("Native preparation stopped: {error}"));
            (file.row_id, result)
        })
        .buffered(jobs)
        .collect().await;
    let mut outcomes = Vec::new();
    let mut ready = Vec::new();
    for (row_id, result) in prepared {
        match result {
            Ok(Prepared::Ready(raw, receipt)) => ready.push((row_id, *raw, receipt)),
            Ok(Prepared::Fallback(reason)) => outcomes.push(NativeIngestOutcome::fallback(row_id, reason)),
            // A panic inside a native parser must not take the batch down; the
            // previous extraction path still gets its chance with this file.
            Err(reason) => outcomes.push(NativeIngestOutcome::fallback(row_id, reason)),
        }
    }
    outcomes.extend(commit(&pipeline, ready).await);
    outcomes
}

/// Index queue files natively. Returns one outcome per input row.
/// Remote backends have no local writer, so every row falls back.
#[tauri::command]
pub async fn index_ingest_native_batch(
    state: State<'_, AppState>,
    files: Vec<NativeIngestFile>,
    prepare_jobs: Option<usize>,
) -> Result<Vec<NativeIngestOutcome>, String> {
    if files.len() > MAX_FILES_PER_CALL {
        return Err(format!("At most {MAX_FILES_PER_CALL} files per native batch"));
    }
    let log = crate::operation_log::OperationLog::start("index.ingest_native_batch", serde_json::json!({"surface":"gui","files":files.len()}));
    let pipeline = {
        let lock = state.index.lock().await;
        if !lock.config.enabled { return Err("Index is disabled in settings".to_owned()); }
        lock.pipeline.clone()
    };
    let Some(pipeline) = pipeline else {
        log.succeed(serde_json::json!({"fallback": files.len()}));
        return Ok(files.into_iter().map(|file| NativeIngestOutcome::fallback(file.row_id, "Remote index uses the upload path")).collect());
    };
    let outcomes = ingest_native(pipeline, files, prepare_jobs.unwrap_or(DEFAULT_PREPARE_JOBS)).await;
    let count = |status: NativeIngestStatus| outcomes.iter().filter(|outcome| outcome.status == status).count();
    log.succeed(serde_json::json!({"indexed": count(NativeIngestStatus::Indexed),
        "fallback": count(NativeIngestStatus::Fallback), "errors": count(NativeIngestStatus::Error)}));
    Ok(outcomes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn language_vote_matches_the_queue_screen() {
        assert_eq!(detect_language("Das ist nicht der Fall, und die Daten sind über alles."), "de");
        assert_eq!(detect_language("This is the result of the work that they have done."), "en");
        // No stop words: the previous path defaulted to German.
        assert_eq!(detect_language("12345 ---"), "de");
        // Ties favour German, exactly like `deCount >= enCount`.
        assert_eq!(detect_language("die the"), "de");
        // JavaScript's ASCII `\b`: "für" matches between f and r boundaries,
        // while a leading "ü" has no boundary after a space, so "über" never counts.
        assert_eq!(detect_language("für für the"), "de");
        assert_eq!(detect_language("über the"), "en");
        // Alternatives must end at a boundary: "eines" is neither "eine" nor "ein".
        assert_eq!(detect_language("eines the"), "en");
    }

    #[test]
    fn only_native_text_formats_are_claimed() {
        for name in ["a.PDF", "b.docx", "c.epub", "d.txt", "e.md", "f.html", "g.htm", "h.markdown"] {
            assert!(native_extension(Path::new(name)).is_some(), "{name}");
        }
        for name in ["a.png", "b.zip", "c.eml", "d.mp3", "e", "f.doc", "g.pptx"] {
            assert!(native_extension(Path::new(name)).is_none(), "{name}");
        }
    }

    #[test]
    fn text_files_are_prepared_with_the_queue_identity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("note.txt");
        std::fs::write(&path, "The quick brown fox and the lazy dog.").unwrap();
        let Prepared::Ready(raw, receipt) = prepare(&path) else { panic!("text file should be prepared natively") };
        assert_eq!(receipt.path(), path.as_path());
        assert_eq!(raw.location_uri, path.to_string_lossy());
        assert_eq!(raw.owner_id, "local");
        assert_eq!(raw.ext, "txt");
        assert_eq!(raw.language, "en");
        assert_eq!(raw.source_hash, super::super::ingest::hash_local_source(&path).unwrap());
        assert_eq!(raw.file_size, Some(37));
        assert!(raw.full_text.contains("quick brown fox"));
    }

    #[test]
    fn empty_unreadable_and_unsupported_sources_fall_back() {
        let dir = tempfile::tempdir().unwrap();
        let empty = dir.path().join("empty.txt");
        std::fs::write(&empty, "").unwrap();
        let blank = dir.path().join("blank.md");
        std::fs::write(&blank, "  \n\t\n").unwrap();
        let image = dir.path().join("scan.png");
        std::fs::write(&image, b"not really a png").unwrap();
        for path in [empty, blank, image, dir.path().join("missing.pdf"), PathBuf::from("relative.txt")] {
            assert!(matches!(prepare(&path), Prepared::Fallback(_)), "{}", path.display());
        }
    }

    #[test]
    fn markdown_keeps_its_markdown_body() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("readme.md");
        std::fs::write(&path, "# Titel\n\nDas ist der Inhalt und die Beschreibung.").unwrap();
        let Prepared::Ready(raw, _) = prepare(&path) else { panic!("markdown should be prepared natively") };
        assert_eq!(raw.full_text_md, raw.full_text);
        assert_eq!(raw.language, "de");
    }
}
