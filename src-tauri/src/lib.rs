pub mod asr;
pub mod audio;
pub mod audit;
pub mod batch_session;
mod batch_file_ops;
mod duplicate_file_ops;
mod batch_script;
pub mod capabilities;
pub mod bg_ingest;
pub mod images;
pub mod image_pdf;
/// Re-export the extracted crispcat workspace crate as `catalog` so existing
/// `crate::catalog::…` paths in the rest of the binary keep working unchanged.
pub use crispcat as catalog;
pub mod cli;
pub mod ai_provenance;
mod compliance;
pub mod intended_purpose;
pub mod convert_tools;
pub mod docx_tools;
pub mod drives;
pub mod extractors;
pub mod folder_access;
pub mod fs_walk;
pub mod index;
pub mod jobs;
pub mod kindle_clippings;
pub mod kindle_import;
pub mod kindle_match;
pub mod migrations;
pub mod ocr_workspace;
mod ocr_extract;
mod ocr_import_payload;
pub(crate) mod ocr_atomic_output;
mod ocr_photo;
pub mod doc_split;
mod ocr_reading_order;
mod ocr_text_export;
pub mod model_provisioning;
pub mod model_cache;
pub mod gpu_runtime;
pub mod ocr_models;
pub mod ocr_builtin_models;
pub mod operation_log;
pub mod ocr_word_evidence;
pub mod ocr_document;
pub mod ocr_office;
#[cfg(feature = "ocr-office")]
pub mod ocr_docx;
#[cfg(feature = "ocr-office")]
pub mod ocr_xlsx;
pub mod pdf_annots;
pub mod pdf_base14;
pub mod pdf_compress;
pub mod pdf_export;
pub mod pdf_forms;
pub mod pdf_ops;
pub mod pdf_redact;
pub mod pdf_session;
pub mod pdf_text_edit;
pub mod pdf_text_region;
pub mod plugins;
pub mod platform_share;
pub mod secrets;
pub mod sync;
pub mod translate;
#[cfg(feature = "desktop")]
pub mod tts;
pub mod volume;
pub mod wallabag;
#[cfg(feature = "desktop")]
pub mod watcher;

/// Speak `text` aloud.
///
/// Replaces any in-flight utterance — calling `tts_speak` twice in a row
/// interrupts the first and starts the second.
///
/// The return value tells the caller whether it still has work to do.
/// `{"mode":"native"}` means a platform synth is already speaking and
/// `tts_stop` interrupts it. `{"mode":"webview", …}` carries watermarked
/// WAV bytes the caller must play itself — the sandboxed path, where
/// spawning `say` is not an option (PLAN P36.2).
#[cfg(feature = "desktop")]
#[tauri::command]
async fn tts_speak(
    state: tauri::State<'_, AppState>,
    text: String,
) -> Result<Option<tts::SpeakOutcome>, String> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    ensure_intended_purpose(&state, "tts_speak").await?;

    #[cfg(feature = "sidecars")]
    {
        // Stop any current utterance first — overlapping synths make the
        // output unintelligible and the user's mental model is "speak this
        // now, not after the previous reply finishes".
        {
            let mut slot = state.tts_process.lock().await;
            if let Some(mut prev) = slot.take() {
                tts::kill_quietly(&mut prev).await;
            }
        }
        let child = tts::spawn_speak(&text)
            .await
            .map_err(|e| format!("TTS spawn failed: {e:#}"))?;
        let mut slot = state.tts_process.lock().await;
        *slot = Some(child);
        Ok(Some(tts::SpeakOutcome::Native))
    }

    #[cfg(not(feature = "sidecars"))]
    {
        // In-process synthesis reuses the same lazily-loaded CrispASR
        // handle voice input already builds, so speech costs no second
        // model load. Interrupting is the webview's job here: it owns the
        // element that is playing.
        let handle = asr_handle(&state).await;
        let outcome = tts::speak_in_process(&handle, &text)
            .await
            .map_err(|e| format!("TTS synthesis failed: {e:#}"))?;
        Ok(Some(outcome))
    }
}

#[cfg(feature = "desktop")]
/// Start watching `folder` recursively. Idempotent — adding the same
/// folder twice does not create a duplicate watcher.
/// `mode`: "off" | "analyse" | "sort" (default "off").
/// `initial_scan`: when true and mode ≠ off, walk existing files once.
#[tauri::command]
async fn watch_start(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    folder: String,
    mode: Option<String>,
    initial_scan: Option<bool>,
) -> Result<(), String> {
    let path = std::path::PathBuf::from(folder);
    let watch_mode: watcher::WatchMode = match mode.as_deref() {
        Some("analyse") => watcher::WatchMode::Analyse,
        Some("sort") => watcher::WatchMode::Sort,
        _ => watcher::WatchMode::Off,
    };
    let log = operation_log::OperationLog::start("watch.start", serde_json::json!({"mode": watch_mode.log_name()}));
    let Some(data_dir) = state.data_dir.lock().await.clone() else {
        log.fail("data_dir_unavailable");
        return Err("data_dir not initialised".to_string());
    };
    let automation = match watcher::rules::AutomationEngine::load(&data_dir) {
        Ok(engine) => std::sync::Arc::new(engine),
        Err(e) => {
            log.fail("rules_load_failed");
            return Err(format!("load automation rules failed: {e:#}"));
        }
    };
    let mut guard = state.watcher.lock().await;
    let result = watcher::start(
        &mut guard,
        app,
        path,
        watch_mode,
        initial_scan.unwrap_or(false),
        automation,
    )
    .map_err(|e| format!("watch_start failed: {e:#}"));
    match &result {
        Ok(()) => log.succeed(serde_json::json!({"count": guard.list().len()})),
        Err(_) => log.fail("watch_start_failed"),
    }
    result
}

#[cfg(feature = "desktop")]
/// Stop watching a single folder. Returns true if a watcher was
/// actually removed; false when the folder wasn't being watched
/// (idempotent — frontend can call this without checking first).
#[tauri::command]
async fn watch_stop_one(state: tauri::State<'_, AppState>, folder: String) -> Result<bool, String> {
    let path = std::path::PathBuf::from(folder);
    let mut guard = state.watcher.lock().await;
    let removed = watcher::stop_one(&mut guard, &path);
    crate::app_log!("info", "watch: stop folder removed={} remaining={}", removed, guard.list().len());
    Ok(removed)
}

#[cfg(feature = "desktop")]
/// Stop all active watchers. No-op when none are running.
#[tauri::command]
async fn watch_stop_all(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.watcher.lock().await;
    let count = guard.list().len();
    watcher::stop_all(&mut guard);
    if count > 0 { crate::app_log!("info", "watch: stopped all watchers count={}", count); }
    Ok(())
}

#[cfg(feature = "desktop")]
/// Returns all currently watched folders (sorted, canonical paths).
#[tauri::command]
async fn watch_list(state: tauri::State<'_, AppState>) -> Result<Vec<String>, String> {
    let guard = state.watcher.lock().await;
    Ok(guard.list())
}

#[cfg(feature = "desktop")]
/// Set the auto-process mode for an already-watched folder.
#[tauri::command]
async fn watch_set_mode(
    state: tauri::State<'_, AppState>,
    folder: String,
    mode: String,
) -> Result<(), String> {
    let path = std::path::PathBuf::from(&folder);
    let watch_mode = match mode.as_str() {
        "analyse" => watcher::WatchMode::Analyse,
        "sort" => watcher::WatchMode::Sort,
        _ => watcher::WatchMode::Off,
    };
    let log = operation_log::OperationLog::start("watch.mode", serde_json::json!({"mode": watch_mode.log_name()}));
    let mut guard = state.watcher.lock().await;
    let result = guard.set_mode(&path, watch_mode).map_err(|e| e.to_string());
    match &result { Ok(()) => log.succeed(serde_json::Value::Null), Err(_) => log.fail("watch_mode_failed") }
    result
}

#[cfg(feature = "desktop")]
/// Returns watched folders with their modes.
#[tauri::command]
async fn watch_list_modes(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<(String, watcher::WatchMode)>, String> {
    let guard = state.watcher.lock().await;
    Ok(guard.list_with_modes())
}

#[cfg(feature = "desktop")]
/// Queue status: pending files per folder + daily rate counters.
#[tauri::command]
async fn watch_queue_status(
    state: tauri::State<'_, AppState>,
) -> Result<watcher::QueueStatus, String> {
    let guard = state.watcher.lock().await;
    Ok(guard.queue_status().await)
}

#[cfg(feature = "desktop")]
/// Report tokens consumed by auto-processing (called after each file).
#[tauri::command]
async fn watch_record_tokens(state: tauri::State<'_, AppState>, tokens: u64) -> Result<(), String> {
    let guard = state.watcher.lock().await;
    guard.record_tokens_used(tokens).await;
    Ok(())
}

#[cfg(feature = "desktop")]
/// List persisted automation rules, including disabled examples on first run.
#[tauri::command]
async fn automation_list_rules(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<watcher::rules::AutomationRule>, String> {
    let data_dir = state.data_dir.lock().await.clone().ok_or("data_dir not initialised")?;
    watcher::rules::load_rules(&data_dir).map_err(|e| e.to_string())
}

#[cfg(feature = "desktop")]
/// Replace or add one named automation rule and persist the complete set.
#[tauri::command]
async fn automation_save_rule(
    state: tauri::State<'_, AppState>,
    rule: watcher::rules::AutomationRule,
) -> Result<Vec<watcher::rules::AutomationRule>, String> {
    let log = operation_log::OperationLog::start("automation.rule_save", serde_json::json!({
        "items": rule.actions.len(), "count": rule.triggers.len(),
    }));
    if rule.name.trim().is_empty() {
        log.fail("rule_name_empty");
        return Err("automation rule name must not be empty".into());
    }
    if rule.actions.is_empty() || rule.triggers.is_empty() {
        log.fail("rule_incomplete");
        return Err("automation rules require at least one trigger and action".into());
    }
    let result = async {
        let data_dir = state.data_dir.lock().await.clone().ok_or("data_dir not initialised")?;
        let mut rules = watcher::rules::load_rules(&data_dir).map_err(|e| e.to_string())?;
        let replaced = if let Some(existing) = rules.iter_mut().find(|item| item.name == rule.name) {
            *existing = rule;
            true
        } else {
            rules.push(rule);
            false
        };
        rules.sort_by_key(|item| item.priority);
        watcher::rules::save_rules(&data_dir, &rules).map_err(|e| e.to_string())?;
        Ok::<_, String>((rules, replaced))
    }.await;
    match result {
        Ok((rules, replaced)) => {
            log.succeed(serde_json::json!({"total": rules.len(), "overwrite": replaced}));
            Ok(rules)
        }
        Err(error) => { log.fail("rules_save_failed"); Err(error) }
    }
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn automation_add_rule(
    state: tauri::State<'_, AppState>,
    rule: watcher::rules::AutomationRule,
) -> Result<Vec<watcher::rules::AutomationRule>, String> {
    automation_save_rule(state, rule).await
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn automation_update_rule(
    state: tauri::State<'_, AppState>,
    rule: watcher::rules::AutomationRule,
) -> Result<Vec<watcher::rules::AutomationRule>, String> {
    automation_save_rule(state, rule).await
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn automation_delete_rule(
    state: tauri::State<'_, AppState>,
    name: String,
) -> Result<Vec<watcher::rules::AutomationRule>, String> {
    let log = operation_log::OperationLog::start("automation.rule_delete", serde_json::Value::Null);
    let result = async {
        let data_dir = state.data_dir.lock().await.clone().ok_or("data_dir not initialised")?;
        let mut rules = watcher::rules::load_rules(&data_dir).map_err(|e| e.to_string())?;
        let before = rules.len();
        rules.retain(|item| item.name != name);
        let removed = before - rules.len();
        watcher::rules::save_rules(&data_dir, &rules).map_err(|e| e.to_string())?;
        Ok::<_, String>((rules, removed))
    }.await;
    match result {
        Ok((rules, removed)) => {
            log.succeed(serde_json::json!({"count": removed, "total": rules.len()}));
            Ok(rules)
        }
        Err(error) => { log.fail("rules_save_failed"); Err(error) }
    }
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn automation_set_enabled(
    state: tauri::State<'_, AppState>,
    name: String,
    enabled: bool,
) -> Result<Vec<watcher::rules::AutomationRule>, String> {
    let log = operation_log::OperationLog::start("automation.rule_toggle", serde_json::json!({"accepted": enabled}));
    let result = async {
        let data_dir = state.data_dir.lock().await.clone().ok_or("data_dir not initialised")?;
        let mut rules = watcher::rules::load_rules(&data_dir).map_err(|e| e.to_string())?;
        let rule = rules.iter_mut().find(|item| item.name == name)
            .ok_or_else(|| format!("automation rule '{name}' not found"))?;
        rule.enabled = enabled;
        watcher::rules::save_rules(&data_dir, &rules).map_err(|e| e.to_string())?;
        Ok::<_, String>(rules)
    }.await;
    match &result {
        Ok(rules) => log.succeed(serde_json::json!({"total": rules.len()})),
        Err(_) => log.fail("rules_save_failed"),
    }
    result
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn automation_test_rule(
    state: tauri::State<'_, AppState>,
    file_path: String,
    match_all: Option<bool>,
) -> Result<Vec<watcher::rules::Action>, String> {
    let data_dir = state.data_dir.lock().await.clone().ok_or("data_dir not initialised")?;
    let rules = watcher::rules::load_rules(&data_dir).map_err(|e| e.to_string())?;
    let path = std::path::PathBuf::from(file_path);
    let metadata = std::fs::metadata(&path).map_err(|e| format!("reading sample file: {e}"))?;
    let extension = path.extension().and_then(|value| value.to_str()).unwrap_or("");
    let file = watcher::rules::FileContext {
        path: &path,
        extension,
        size: metadata.len(),
        doctype: None,
        tags: &[],
    };
    Ok(watcher::rules::evaluate(&file, &rules, match_all.unwrap_or(false)))
}

#[cfg(feature = "desktop")]
/// Report a file as failed during auto-processing.
#[tauri::command]
async fn watch_report_failure(
    state: tauri::State<'_, AppState>,
    path: String,
    folder: String,
    error: String,
) -> Result<(), String> {
    let guard = state.watcher.lock().await;
    guard.report_failure(&path, &folder, &error).await;
    // The file and error text stay in the dead-letter list the UI shows.
    crate::app_log!("warn", "watch: auto-process failure recorded as dead letter");
    Ok(())
}

#[cfg(feature = "desktop")]
/// Get the dead letter list (failed auto-process files).
#[tauri::command]
async fn watch_dead_letters(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<watcher::DeadLetter>, String> {
    let guard = state.watcher.lock().await;
    Ok(guard.dead_letters().await)
}

#[cfg(feature = "desktop")]
/// Dismiss a dead letter by path.
#[tauri::command]
async fn watch_dismiss_dead_letter(
    state: tauri::State<'_, AppState>,
    path: String,
) -> Result<(), String> {
    let guard = state.watcher.lock().await;
    guard.dismiss_dead_letter(&path).await;
    crate::app_log!("info", "watch: dead letter dismissed");
    Ok(())
}

#[cfg(feature = "desktop")]
/// Retry a dead letter — removes from dead list, returns the entry.
#[tauri::command]
async fn watch_retry_dead_letter(
    state: tauri::State<'_, AppState>,
    path: String,
) -> Result<Option<watcher::DeadLetter>, String> {
    let guard = state.watcher.lock().await;
    let entry = guard.retry_dead_letter(&path).await;
    crate::app_log!("info", "watch: dead letter retry requested found={}", entry.is_some());
    Ok(entry)
}

// ── Doctor diagnostic (CLI↔GUI parity) ─────────────────────────────────

/// Return the same environment diagnostics the CLI `doctor` command
/// prints, as a JSON object the Settings panel can render.
#[tauri::command]
async fn doctor_check() -> Result<serde_json::Value, String> {
    let tesseract = crate::extractors::ocr::is_tesseract_installed();
    let ocrs_models = crate::extractors::ocr_ocrs::is_ocrs_available();
    let paddle_ocr = crate::extractors::ocr_paddle::is_paddle_ocr_available();
    let pdf_extract_ok = true;
    let crispembed_available = cfg!(feature = "crispembed");
    let face_detection = crate::images::face::is_face_detection_available();
    // Check model cache — use HOME env like cmd_doctor does (no `dirs` crate).
    let model_cache = std::env::var_os("HOME")
        .map(|h| {
            std::path::PathBuf::from(h)
                .join("Library/Application Support/com.crispstrobe.crispsorter/models")
        })
        .unwrap_or_default();
    let embedder_cached = model_cache.exists()
        && std::fs::read_dir(&model_cache)
            .map(|d| d.count() > 0)
            .unwrap_or(false);
    let lance_dir = std::env::var_os("HOME").map(|h| {
        std::path::PathBuf::from(h)
            .join("Library/Application Support/com.crispstrobe.crispsorter/lance")
    });
    Ok(serde_json::json!({
        "tesseract_installed": tesseract,
        "ocrs_models_available": ocrs_models,
        "paddle_ocr_available": paddle_ocr,
        "pdf_extract_compiled_in": pdf_extract_ok,
        "crispembed_available": crispembed_available,
        "face_detection_available": face_detection,
        "embedder_model_cached": embedder_cached,
        "lance_dir_exists": lance_dir.as_ref().map(|p| p.exists()).unwrap_or(false),
        "lance_dir": lance_dir.as_ref().map(|p| p.display().to_string()),
        // Which ggml backends/devices this process registered and which one
        // CrispEmbed uses (gpu_runtime::activate_process ran in `main`).
        "gpu_runtime": crate::gpu_runtime::report(),
    }))
}

// ── Volume awareness (PLAN P7.6) ────────────────────────────────────────

/// List currently-mounted volumes with their stable id, mount point,
/// and human label. Used by the frontend to show "Volumes" in index
/// filters once the matching search-time filter lands. Each call
/// shells out (`mount` / `findmnt` / `wmic`); the list is small and
/// the call is rare (a settings panel open) so we don't cache.
#[tauri::command]
async fn volume_list_mounted() -> Result<Vec<volume::MountedVolume>, String> {
    Ok(tokio::task::spawn_blocking(volume::list_mounted_volumes)
        .await
        .map_err(|e| format!("volume_list_mounted join error: {e}"))?)
}

// ── Catalog (Cathy/Catfish .caf) commands ────────────────────────────────
//
// Phase 1 of PLAN P6: load/save .caf files + scan a folder into a
// FileIndex. The frontend gets the FileIndex JSON-serialized; the
// `size_index` and `hash_index` buckets are #[serde(skip)] so the
// payload stays linear in `all_files` length.

/// Read a .caf file and return its full FileIndex. For huge catalogs,
/// prefer `catalog_metadata` first to decide whether to load the body.
#[tauri::command]
async fn catalog_load_caf(path: String) -> Result<catalog::index::FileIndex, String> {
    let p = std::path::PathBuf::from(path);
    tokio::task::spawn_blocking(move || catalog::caf::read_file(&p).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("catalog_load_caf join error: {e}"))?
}

/// Write a FileIndex to disk in v8 .caf format. The `created_date`
/// (epoch seconds) is what gets stamped into the header — pass 0 to
/// use the current time.
#[tauri::command]
async fn catalog_save_caf(
    path: String,
    index: catalog::index::FileIndex,
    created_date: u32,
) -> Result<(), String> {
    let p = std::path::PathBuf::from(path);
    let date = if created_date == 0 {
        catalog::caf::unix_now()
    } else {
        created_date
    };
    tokio::task::spawn_blocking(move || {
        catalog::caf::write_file(&p, &index, date).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("catalog_save_caf join error: {e}"))?
}

/// Walk a directory tree (rayon-parallel) and produce a FileIndex.
/// Compute the SHA-256 hex digest of a single file. Used by the batch
/// pre-processor (P15a) to confirm content-identical duplicates after a
/// size-bucket match — cheaper than reading the file in JS.
/// Returns an error string if the file is unreadable.
#[tauri::command]
async fn file_sha256(path: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || {
        let mut file = std::fs::File::open(&path).map_err(|e| format!("read {path}: {e}"))?;
        sha256_open_file(&mut file).map_err(|e| format!("read {path}: {e}"))
    })
    .await
    .map_err(|e| format!("spawn_blocking: {e}"))?
}

fn sha256_open_file(file: &mut std::fs::File) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut hash = Sha256::new();
    let mut buffer = [0u8; 128 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 { break; }
        hash.update(&buffer[..count]);
    }
    Ok(hex::encode(hash.finalize()))
}

/// Verify a distinct retained file and the reviewed hash in the same native
/// operation as deletion. Arbitrary delete_files cannot provide this guarantee.
#[tauri::command]
async fn delete_duplicate_copy(keep_path: String, path: String, expected_sha256: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        duplicate_file_ops::delete_verified_copy(
            std::path::Path::new(&keep_path), std::path::Path::new(&path),
            &expected_sha256, sha256_open_file,
        )
    }).await.map_err(|error| format!("duplicate verification task failed: {error}"))?
}

/// `hash_algo` is one of `"md5"`, `"sha1"`, `"sha256"`, or absent for
/// no hashing (Cathy-classic behaviour).
/// Observed scan failures return an error, so the UI does not silently save or
/// overwrite a catalog from incomplete data. The FileIndex response is unchanged.
#[tauri::command]
async fn catalog_scan_dir(
    root: String,
    hash_algo: Option<String>,
    max_size_bytes: Option<u64>,
    follow_symlinks: Option<bool>,
) -> Result<catalog::index::FileIndex, String> {
    let p = std::path::PathBuf::from(root);
    let opts = catalog::scan::ScanOptions {
        hash: hash_algo.as_deref().map(str::parse::<catalog::scan::HashAlgo>).transpose()?,
        max_size_bytes,
        follow_symlinks: follow_symlinks.unwrap_or(false),
    };
    tokio::task::spawn_blocking(move || {
        catalog::scan::scan_dir(&p, opts).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("catalog_scan_dir join error: {e}"))?
}

/// Like [`catalog_scan_dir`], but returns the files that could be read plus
/// a completeness report instead of failing on the first unreadable entry.
/// Whole-drive and home-folder scans routinely meet a few unreadable folders
/// (`.Trashes`, `.Spotlight-V100`, privacy-protected `~/Library` folders);
/// the UI shows the issues and asks before saving a partial catalog, because
/// the CAF format itself cannot record that it is incomplete.
#[tauri::command]
async fn catalog_scan_dir_report(
    root: String,
    hash_algo: Option<String>,
    max_size_bytes: Option<u64>,
    follow_symlinks: Option<bool>,
) -> Result<catalog::scan::ScanReport, String> {
    let p = std::path::PathBuf::from(root);
    let opts = catalog::scan::ScanOptions {
        hash: hash_algo.as_deref().map(str::parse::<catalog::scan::HashAlgo>).transpose()?,
        max_size_bytes,
        follow_symlinks: follow_symlinks.unwrap_or(false),
    };
    tokio::task::spawn_blocking(move || {
        catalog::scan::scan_dir_with_report(&p, opts).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| format!("catalog_scan_dir_report join error: {e}"))?
}

/// Cheap header-only read for index-listing UIs. Avoids decoding the
/// full element block — typically a few-hundred-byte read regardless
/// of catalog size.
#[derive(serde::Serialize)]
struct CafMetadataDto {
    version: u8,
    device: String,
    volume: String,
    alias: String,
    serial: u32,
    comment: String,
    date: u32,
    file_count: i32,
    total_size: u64,
    archive: i16,
    freesize: f32,
}

/// Find duplicates of `source` files inside one or more `destinations`.
///
/// `source` and `destinations` can be either .caf paths (loaded
/// automatically) or directory paths (scanned on the fly with the
/// configured hash strategy). Mixed inputs are allowed.
///
/// `strategy` is one of `"name-and-size"` (Cathy default — same name +
/// same size) or `"hash:<algo>"` where `<algo>` is `md5` / `sha1` /
/// `sha256`. Hash strategy reads bytes for size-collision candidates
/// only, so it stays cheap on large catalogs.
#[tauri::command]
async fn catalog_find_duplicates(
    source: String,
    destinations: Vec<String>,
    strategy: Option<String>,
) -> Result<Vec<catalog::dedup::DuplicateMatch>, String> {
    let strategy = parse_match_strategy(strategy.as_deref())?;
    tokio::task::spawn_blocking(move || -> Result<_, String> {
        let src_index = load_or_scan_for_dedup(&source)?;
        let mut all_matches: Vec<catalog::dedup::DuplicateMatch> = Vec::new();
        for dest in destinations {
            let dst_index = load_or_scan_for_dedup(&dest)?;
            let opts = catalog::dedup::DedupOptions { strategy };
            let mut matches = catalog::dedup::find_duplicates(&src_index, &dst_index, &opts);
            all_matches.append(&mut matches);
        }
        Ok(all_matches)
    })
    .await
    .map_err(|e| format!("catalog_find_duplicates join error: {e}"))
    .and_then(|r| r)
}

/// Render a deletion script (bash / batch / powershell) from a
/// duplicate-match list. The script never auto-runs — the caller is
/// expected to save and review before executing.
///
/// `format` is `"bash"`, `"batch"`, or `"powershell"`; `target` is
/// `"destinations"` (default — delete duplicates, keep the source) or
/// `"source"` (delete the source, keep the destinations).
#[tauri::command]
async fn catalog_generate_deletion_script(
    matches: Vec<catalog::dedup::DuplicateMatch>,
    format: Option<String>,
    target: Option<String>,
) -> Result<String, String> {
    let format = match format
        .as_deref()
        .unwrap_or("bash")
        .to_ascii_lowercase()
        .as_str()
    {
        "bash" => catalog::dedup::ScriptFormat::Bash,
        "batch" | "bat" | "cmd" => catalog::dedup::ScriptFormat::Batch,
        "powershell" | "ps" | "ps1" => catalog::dedup::ScriptFormat::Powershell,
        other => return Err(format!("unknown script format `{other}`")),
    };
    let target = match target.as_deref().unwrap_or("destinations") {
        "destinations" | "dest" => catalog::dedup::DeletionTarget::Destinations,
        "source" | "src" => catalog::dedup::DeletionTarget::Source,
        other => return Err(format!("unknown deletion target `{other}`")),
    };
    Ok(catalog::dedup::generate_deletion_script(
        &matches, format, target,
    ))
}

/// Parse the user-facing `strategy` string into the typed enum.
///
/// Accepts:
/// * `None`, `""`, or `"name-and-size"` → name+size match (Cathy default).
/// * `"hash:md5"` / `"hash:sha1"` / `"hash:sha256"` → byte-level match.
/// * Bare `"md5"` / `"sha1"` / `"sha256"` → same as `hash:<algo>` (so a
///   simpler frontend dropdown works without prefix gymnastics).
fn parse_match_strategy(s: Option<&str>) -> Result<catalog::dedup::MatchStrategy, String> {
    let s = s.unwrap_or("").to_ascii_lowercase();
    match s.as_str() {
        "" | "name-and-size" => Ok(catalog::dedup::MatchStrategy::NameAndSize),
        "hash:md5" | "md5" => Ok(catalog::dedup::MatchStrategy::Hash(
            catalog::scan::HashAlgo::Md5,
        )),
        "hash:sha1" | "sha1" => Ok(catalog::dedup::MatchStrategy::Hash(
            catalog::scan::HashAlgo::Sha1,
        )),
        "hash:sha256" | "sha256" => Ok(catalog::dedup::MatchStrategy::Hash(
            catalog::scan::HashAlgo::Sha256,
        )),
        other => Err(format!(
            "unknown match strategy `{other}` (try name-and-size / hash:md5 / hash:sha1 / hash:sha256)"
        )),
    }
}

/// Toggle whether a catalog is materialized into the LanceDB
/// `catalog_entries` table — i.e. whether its entries participate in
/// the unified search alongside the documents table.
///
/// `active = true`: load the .caf, insert all rows tagged with
///   `catalog_path`. Replaces any prior rows for that catalog (calls
///   the drop path first) so a re-materialize after a refresh is
///   idempotent.
/// `active = false`: delete every row where `catalog_path = X`.
#[tauri::command]
async fn catalog_set_active(
    catalog_path: String,
    active: bool,
    data_dir: String,
) -> Result<usize, String> {
    let cp = std::path::PathBuf::from(catalog_path);
    let dd = std::path::PathBuf::from(data_dir);
    if active {
        // Off-thread: .caf I/O + Arrow build + Lance write are all
        // sync-ish work that'd block the runtime if we ran them inline.
        let cp_clone = cp.clone();
        let idx = tokio::task::spawn_blocking(move || {
            catalog::caf::read_file(&cp_clone).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| format!("read_file join error: {e}"))??;
        catalog::lance::materialize(&dd, &cp, &idx)
            .await
            .map_err(|e| e.to_string())
    } else {
        catalog::lance::drop_catalog(&dd, &cp)
            .await
            .map(|_| 0)
            .map_err(|e| e.to_string())
    }
}

// ── Background ingest commands (PLAN P7.4.2b) ────────────────────────────

/// Attach durable scheduler state and run its blocking storage operation
/// without occupying an async runtime worker.
async fn with_background_storage<T, F>(
    app: tauri::AppHandle,
    background: Arc<Mutex<bg_ingest::BackgroundIngest>>,
    action: F,
) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce(&mut bg_ingest::BackgroundIngest) -> anyhow::Result<T> + Send + 'static,
{
    let data_dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    // Storage recovery and SQLite acknowledgements stay off the async runtime.
    // Reattaching is idempotent and lets a command retry a failed startup open.
    tauri::async_runtime::spawn_blocking(move || {
        let mut background = background.blocking_lock();
        background.attach_storage(&data_dir)?;
        action(&mut background)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn bg_ingest_start(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    paths: Vec<String>,
    owner_id: Option<String>,
) -> Result<bg_ingest::BgStatusSnapshot, String> {
    let items: Vec<bg_ingest::PendingIngest> = paths
        .into_iter()
        .map(|p| bg_ingest::PendingIngest {
            path: std::path::PathBuf::from(p),
            owner_id: owner_id.clone(),
            location_uri: None,
            expected_doc_id: None,
            title: None,
            author: None,
            year: None,
            language: None,
        })
        .collect();
    let bg = state.bg_ingest.clone();
    with_background_storage(app.clone(), bg.clone(), move |g| g.enqueue(items)).await?;
    bg_ingest::ensure_worker(bg.clone(), app);
    let snap = bg.lock().await.snapshot();
    Ok(snap)
}

#[tauri::command]
async fn bg_ingest_status(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
) -> Result<bg_ingest::BgStatusSnapshot, String> {
    with_background_storage(app, state.bg_ingest.clone(), |g| Ok(g.snapshot())).await
}

#[tauri::command]
async fn bg_ingest_pause(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    with_background_storage(app, state.bg_ingest.clone(), |g| g.pause()).await
}

#[tauri::command]
async fn bg_ingest_resume(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    let bg = state.bg_ingest.clone();
    with_background_storage(app.clone(), bg.clone(), |g| g.resume()).await?;
    bg_ingest::ensure_worker(bg, app);
    Ok(())
}

#[tauri::command]
async fn bg_ingest_cancel(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    with_background_storage(app, state.bg_ingest.clone(), |g| g.cancel()).await
}

#[tauri::command]
async fn bg_ingest_clear(app: tauri::AppHandle, state: tauri::State<'_, AppState>) -> Result<(), String> {
    with_background_storage(app, state.bg_ingest.clone(), |g| g.clear()).await
}

/// Update the OCR options used by the background ingest worker.
/// Called from Settings.svelte when ocrEnabled or ocrTier changes.
#[tauri::command]
async fn bg_ingest_set_ocr(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    enabled: bool,
    tier: String,
    rec_lang: Option<String>,
) -> Result<(), String> {
    with_background_storage(app, state.bg_ingest.clone(), move |bg| {
        let previous = (bg.ocr_enabled, bg.ocr_tier.clone(), bg.ocr_rec_lang.clone());
        bg.ocr_enabled = enabled;
        bg.ocr_tier = tier;
        if let Some(lang) = rec_lang { bg.ocr_rec_lang = lang; }
        if let Err(error) = bg.persist_settings() {
            (bg.ocr_enabled, bg.ocr_tier, bg.ocr_rec_lang) = previous;
            return Err(error);
        }
        Ok(())
    }).await
}

/// Set the smart OCR-pipeline config (C++ orchestrator: cleanup + NAFNet +
/// source-type routing + accept-gate). Called from Settings.svelte's OCR
/// Pipeline panel. The `config` deserialises into `OcrPipelineConfig`.
#[tauri::command]
async fn bg_ingest_set_ocr_pipeline(
    app: tauri::AppHandle,
    state: tauri::State<'_, AppState>,
    config: crate::extractors::OcrPipelineConfig,
) -> Result<(), String> {
    crate::extractors::ocr_policy::validate_config(&config)?;
    with_background_storage(app, state.bg_ingest.clone(), move |bg| {
        let previous = bg.ocr_pipeline.clone();
        bg.ocr_pipeline = config;
        if let Err(error) = bg.persist_settings() {
            bg.ocr_pipeline = previous;
            return Err(error);
        }
        Ok(())
    }).await
}

/// Export the LanceDB documents table to a .caf file (PLAN P6 4d).
///
/// Walks the documents table once (whole-doc rows only, `chunk_index =
/// 0`), extracts the local file path from each `crisp+local://...` URI,
/// stat()s the file for current size + mtime (falls back to 0 if the
/// file's gone), and writes the result as a v8 .caf at `out_path`.
///
/// Skips non-local URIs (`crisp+vps`, `crisp+internxt*`) — the .caf
/// format has no place for those provenance bits, and a Cathy reader
/// looking at one would be confused by an absolute path with no
/// matching device.
///
/// Returns the number of entries actually written. The caller knows
/// the discrepancy with the documents-table row count if any URIs got
/// skipped.
#[tauri::command]
async fn catalog_export_sorted(
    state: tauri::State<'_, AppState>,
    out_path: String,
    limit: Option<usize>,
) -> Result<usize, String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled — initialise it first".into());
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("Local index not available (remote backend?)")?
        .clone();
    drop(lock);

    let docs = local
        .list_documents(limit.unwrap_or(usize::MAX))
        .await
        .map_err(|e| e.to_string())?;

    tokio::task::spawn_blocking(move || -> Result<usize, String> {
        use catalog::index::{FileEntry, FileIndex};
        let out = std::path::PathBuf::from(out_path);
        // Root = "/" is the safe default — entries carry absolute paths
        // from arbitrary drives, the writer's dir-allocation walks
        // each up to the root regardless.
        let mut idx = FileIndex::new(std::path::PathBuf::from("/"), cfg!(windows));

        for hit in docs {
            // Extract the local filesystem path from the URI; skip
            // non-local locations.
            let loc = match index::location::FileLocation::from_uri(&hit.location_uri) {
                Ok(loc) => loc,
                Err(_) => continue,
            };
            let path = match loc {
                index::location::FileLocation::Local { path, .. } => path,
                _ => continue,
            };
            // stat() for live size + mtime; fall through to 0 / 0 when
            // the file's been moved / removed since indexing.
            let (size, mtime) = match std::fs::metadata(&path) {
                Ok(m) => {
                    let s = m.len();
                    let t = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as u32)
                        .unwrap_or(0);
                    (s, t)
                }
                Err(_) => (0, 0),
            };
            idx.add(FileEntry::new(path, size, mtime));
        }

        let n = idx.len();
        catalog::caf::write_file(&out, &idx, catalog::caf::unix_now())
            .map_err(|e| e.to_string())?;
        Ok(n)
    })
    .await
    .map_err(|e| format!("catalog_export_sorted join error: {e}"))?
}

/// Substring search over filenames in the materialized catalog table.
/// Filenames only — for path-component or content matching, the existing
/// `index_search` covers documents-table rows; future Phase 4c will
/// merge both channels via RRF.
#[tauri::command]
async fn catalog_search(
    query: String,
    data_dir: String,
    limit: Option<usize>,
) -> Result<Vec<catalog::lance::CatalogHit>, String> {
    let dd = std::path::PathBuf::from(data_dir);
    catalog::lance::search(&dd, &query, limit)
        .await
        .map_err(|e| e.to_string())
}

/// Distinct catalog paths currently materialized — useful for the UI
/// to verify the search-side state matches the registry's `active`
/// flag (frontend store can drift from backend reality if a write
/// failed).
#[tauri::command]
async fn catalog_active_list(data_dir: String) -> Result<Vec<String>, String> {
    let dd = std::path::PathBuf::from(data_dir);
    catalog::lance::list_active(&dd)
        .await
        .map_err(|e| e.to_string())
}

/// `source` / `destination` arg can be either a .caf path or a folder.
/// Detect by extension + file-vs-dir; load the .caf or scan the folder
/// (no inline hashing — dedup_options decides whether to hash).
fn load_or_scan_for_dedup(path: &str) -> Result<catalog::index::FileIndex, String> {
    let p = std::path::PathBuf::from(path);
    if p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("caf") {
        catalog::caf::read_file(&p).map_err(|e| format!("loading {}: {e}", p.display()))
    } else if p.is_dir() {
        catalog::scan::scan_dir(&p, catalog::scan::ScanOptions::default())
            .map_err(|e| format!("scanning {}: {e}", p.display()))
    } else {
        Err(format!(
            "{} is neither a .caf file nor a directory",
            p.display()
        ))
    }
}

#[tauri::command]
async fn catalog_metadata(path: String) -> Result<CafMetadataDto, String> {
    let p = std::path::PathBuf::from(path);
    tokio::task::spawn_blocking(move || catalog::caf::read_metadata(&p).map_err(|e| e.to_string()))
        .await
        .map_err(|e| format!("catalog_metadata join error: {e}"))
        .and_then(|r| r)
        .map(|m| CafMetadataDto {
            version: m.version,
            device: m.device,
            volume: m.volume,
            alias: m.alias,
            serial: m.serial,
            comment: m.comment,
            date: m.date,
            file_count: m.file_count,
            total_size: m.total_size,
            archive: m.archive,
            freesize: m.freesize,
        })
}

/// Stop any in-flight TTS utterance. No-op when nothing is speaking.
///
/// Only the `sidecars` path has anything to stop: it owns a synth process.
/// On the in-process path the audio lives in a webview element the caller
/// created, so the caller stops it — the command stays registered and
/// succeeds so the frontend needs no second code path.
#[cfg(feature = "desktop")]
#[tauri::command]
async fn tts_stop(state: tauri::State<'_, AppState>) -> Result<(), String> {
    #[cfg(feature = "sidecars")]
    {
        let mut slot = state.tts_process.lock().await;
        if let Some(mut child) = slot.take() {
            tts::kill_quietly(&mut child).await;
        }
    }
    #[cfg(not(feature = "sidecars"))]
    let _ = state;
    Ok(())
}

/// Audio/video extraction result returned to the JS-side
/// `extractText` dispatcher.  Mirrors a subset of the Rust-side
/// `ExtractedDocument` — only the fields the frontend actually
/// surfaces today (text + detected source language).  Adding
/// fields here is cheap (serde defaults handle frontend rollback)
/// so future steps can grow the shape without breaking older
/// JS callers.
#[derive(serde::Serialize)]
struct AudioExtractResult {
    text: String,
    /// Whisper-detected source language as an ISO 639-1 code
    /// (e.g. `"en"`, `"de"`, `"bs"`).  `None` when the ASR
    /// backend didn't run a LID pass or the audio was too short
    /// for a confident classification.
    language: Option<String>,
}

/// File-path-based audio/video extraction for the JS-side
/// `extractText` dispatcher.  Wraps [`extractors::audio::extract`]
/// (symphonia tier-1 + ffmpeg fallback + shared CrispASR handle) and
/// returns transcript + detected source language — keeps the large
/// `Vec<f32>` PCM buffer entirely inside the Rust process.  Use this
/// from the frontend whenever a dropped/picked file's extension is
/// in `MULTIMODAL_EXTENSIONS` (the audio/video subset) — the same
/// path the bg_ingest classifier walks for index-time audio.
///
/// Spawns into a blocking thread because the audio extractor builds
/// a nested current-thread tokio runtime (the standard pattern for
/// bridging the sync extractor boundary into async ASR).
///
/// Errors out with a clear --features hint when the binary was built
/// without `crispasr-*`; the JS side surfaces the message verbatim
/// on the failing entry so the user knows to rebuild via
/// `enable-crispasr.sh` / `.ps1`.
#[tauri::command]
async fn audio_extract_text(path: String) -> Result<AudioExtractResult, String> {
    let p = std::path::PathBuf::from(&path);
    tokio::task::spawn_blocking(move || {
        extractors::audio::extract(&p)
            .map(|doc| AudioExtractResult {
                text: doc.full_text,
                language: doc.language,
            })
            .map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("audio_extract_text join error: {e}"))?
}

/// Lightweight L2 audio metadata probe — symphonia format reader
/// only, no decode pass.  Returns duration / codec / sample rate /
/// channels / bitrate so the UI can pre-fill row tooltips and the
/// (default-hidden) duration column.  Same data goes into the
/// LanceDB `audio_*` columns at index-time via the bg_ingest path
/// (added by schema-migration v101 in P13.6 Step 3c).
///
/// Cost: O(1) container header scan; sub-millisecond on a typical
/// 200 MB mp3 vs the 30-60 s full ASR transcribe.  spawn_blocking
/// because the long-tail of containers occasionally needs a deeper
/// header read (truncated mp4 / streaming m4a).
#[tauri::command]
async fn audio_metadata(path: String) -> Result<audio::probe::AudioMetadata, String> {
    let p = std::path::PathBuf::from(&path);
    tokio::task::spawn_blocking(move || {
        audio::probe::probe_metadata(&p).map_err(|e| format!("{e:#}"))
    })
    .await
    .map_err(|e| format!("audio_metadata join error: {e}"))?
}

/// The app's single CrispASR handle, created on first use.
///
/// Both directions of speech go through this: `asr_transcribe` (voice in)
/// and, on sandboxed builds, `tts_speak` (voice out). Sharing one handle
/// means the model is loaded once, not once per direction.
///
/// Cheap to call — the handle is a clonable lazy slot, and the actual
/// model download + load happens inside its first `transcribe` /
/// `synthesize`.
async fn asr_handle(state: &AppState) -> asr::AsrHandle {
    // Resolve model cache from the active IndexConfig (so voice and
    // embedder share the same external-volume override) with a sane
    // app-data fallback when the index is disabled.
    let cache_dir = {
        let idx = state.index.lock().await;
        let data_dir_for_default = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .map(|h| h.join(".cache").join("crispsorter"))
            .unwrap_or_else(|| std::path::PathBuf::from("."));
        index::resolve_model_cache_dir(&idx.config, &data_dir_for_default)
    };

    let mut slot = state.asr.lock().await;
    if slot.is_none() {
        *slot = Some(asr::AsrHandle::new(asr::AsrConfig::default(), cache_dir));
    }
    slot.as_ref().unwrap().clone()
}

/// Transcribe Float32 PCM 16 kHz mono audio to text via CrispASR.
///
/// Lazy-initializes the ASR handle on first call (the handle's first
/// `transcribe()` then triggers the model download + load). The model
/// cache is shared with the embedder via the same `model_cache_dir`
/// resolution flow.
#[tauri::command]
async fn asr_transcribe(
    state: tauri::State<'_, AppState>,
    pcm: Vec<f32>,
) -> Result<String, String> {
    if pcm.is_empty() {
        return Ok(String::new());
    }

    asr_handle(&state)
        .await
        .transcribe(pcm)
        .await
        .map_err(|e| format!("ASR transcribe failed: {e:#}"))
}

use futures::StreamExt;
#[cfg(feature = "desktop")]
use mistralrs::{
    best_device, initialize_logging, GgufModelBuilder, IsqType, Model, PagedAttentionMetaBuilder,
    RequestBuilder, TextMessageRole, TextMessages,
};
use serde::Serialize;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;
use tauri::Emitter;
use tauri::Manager;
use tokio::sync::Mutex;

// ── App-wide log relay ────────────────────────────────────────────────────
// Ring buffer of recent log messages + Tauri event emission so the frontend
// can display a live log panel.  Works even when there is no console
// (Windows release builds with `windows_subsystem = "windows"`).

use std::sync::LazyLock;

/// In-memory ring buffer of the most recent log messages.
static LOG_BUFFER: LazyLock<std::sync::Mutex<LogRing>> =
    LazyLock::new(|| std::sync::Mutex::new(LogRing::new(500)));

struct LogRing {
    entries: Vec<LogEntry>,
    max: usize,
}

#[derive(Serialize, Clone, Debug)]
pub struct LogEntry {
    pub ts: f64,       // seconds since UNIX epoch
    pub level: String, // "info", "warn", "error"
    pub msg: String,
}

impl LogRing {
    fn new(max: usize) -> Self {
        Self {
            entries: Vec::with_capacity(max),
            max,
        }
    }
    fn push(&mut self, entry: LogEntry) {
        if self.entries.len() >= self.max {
            self.entries.remove(0);
        }
        self.entries.push(entry);
    }
    fn snapshot(&self) -> Vec<LogEntry> {
        self.entries.clone()
    }
}

/// Global app handle set once in `run()`, used by `app_log!` from anywhere.
static APP_HANDLE: LazyLock<std::sync::Mutex<Option<tauri::AppHandle>>> =
    LazyLock::new(|| std::sync::Mutex::new(None));

/// Log a message to stderr, the ring buffer, and the frontend (via Tauri event).
pub fn app_log(level: &str, msg: String) {
    if !operation_log::enabled(level) { return; }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    // Logging must not panic when a CLI consumer closes its diagnostic pipe.
    let _ = writeln!(std::io::stderr().lock(), "[{level}] {msg}");
    let entry = LogEntry {
        ts,
        level: level.to_string(),
        msg,
    };
    if let Ok(mut buf) = LOG_BUFFER.lock() {
        buf.push(entry.clone());
    }
    if let Ok(guard) = APP_HANDLE.lock() {
        if let Some(ref handle) = *guard {
            let _ = handle.emit("app-log", &entry);
        }
    }
}

/// Convenience macro: `app_log!("info", "loaded model {}", name);`
#[macro_export]
macro_rules! app_log {
    ($level:expr, $($arg:tt)*) => {
        $crate::app_log($level, format!($($arg)*))
    };
}

/// Fire-and-forget Tauri event using the global `APP_HANDLE` set up in
/// `run()`. Lets module-level code (where there's no `tauri::AppHandle`
/// in scope — e.g. the embedder prefetch progress callback) emit events
/// without threading the handle through every async call.
pub fn emit_app_event<T: serde::Serialize + Clone>(event: &str, payload: &T) {
    if let Ok(guard) = APP_HANDLE.lock() {
        if let Some(ref handle) = *guard {
            let _ = handle.emit(event, payload);
        }
    }
}

#[tauri::command]
fn get_logs() -> Vec<LogEntry> {
    LOG_BUFFER.lock().map(|b| b.snapshot()).unwrap_or_default()
}

/// Pipe a frontend log entry into the same ring buffer + Tauri event
/// channel the Rust side uses, so per-file extraction errors and
/// tauri-plugin-fs permission rejections show up in the in-app Logs
/// panel alongside Rust-side messages.
#[tauri::command]
fn frontend_log(level: String, msg: String) {
    // Clamp the level to the small set the LogPanel knows how to colour.
    let level = match level.as_str() {
        "error" | "warn" | "info" | "debug" => level,
        _ => "info".to_string(),
    };
    app_log(&level, msg);
}

#[tauri::command]
fn set_log_verbosity(level: String) -> Result<(), String> {
    operation_log::set_verbosity(&level)
}

#[derive(Serialize)]
pub struct FileEntry {
    path: String,
    size: u64,
}

#[derive(Serialize, Clone)]
struct DownloadProgress {
    id: String,
    received: u64,
    total: u64,
}

// Global state to hold the high-level Model instance and current model path
// Using tokio::sync::Mutex because guards need to be Send across await points in Tauri commands
#[cfg(feature = "sidecars")]
use tokio::process::Child as TokioChild;

/// Intended-purpose gate for a Tauri command, resolving `data_dir` from state.
///
/// One helper rather than the same six lines at each choke point: the whole
/// value of the gate is that *every* output-producing path goes through it, and
/// four hand-copied blocks are four chances for one to be forgotten or to drift.
/// See `intended_purpose.rs` for what is gated and why chat is not among them.
pub(crate) async fn ensure_intended_purpose(
    state: &AppState,
    operation: &str,
) -> Result<(), String> {
    let data_dir = state
        .data_dir
        .lock()
        .await
        .clone()
        .ok_or("data_dir not initialised")?;
    crate::intended_purpose::ensure(&data_dir, operation)
}

pub struct AppState {
    #[cfg(feature = "desktop")]
    model: Mutex<Option<Arc<Model>>>,
    #[cfg(feature = "desktop")]
    current_model_path: Mutex<Option<String>>,
    // The three managed helper servers. `sidecars`, not `desktop`: a
    // sandboxed desktop build still talks to llama.cpp / MLX / Ollama over
    // HTTP, it just cannot be the thing that started them (PLAN P36.2).
    #[cfg(feature = "sidecars")]
    sidecar_process: Mutex<Option<TokioChild>>,
    #[cfg(feature = "sidecars")]
    mlx_process: Mutex<Option<TokioChild>>,
    #[cfg(feature = "sidecars")]
    ollama_process: Mutex<Option<TokioChild>>,
    pub index: Mutex<index::IndexState>,
    /// Speech-to-text handle. Lazy-loaded on first `asr_transcribe` call.
    /// `None` until the user invokes voice input; `Some` thereafter.
    pub asr: Mutex<Option<asr::AsrHandle>>,
    #[cfg(feature = "sidecars")]
    /// Currently-speaking TTS child process, if any. Held so `tts_stop`
    /// can kill it mid-utterance. Absent on the in-process path, where the
    /// webview owns the playing audio.
    pub tts_process: Mutex<Option<TokioChild>>,
    #[cfg(feature = "desktop")]
    /// Folder-watcher state. Single watched directory for v1; the
    /// `notify::RecommendedWatcher` lives inside the state and gets
    /// dropped when the user changes folders or stops watching.
    pub watcher: Mutex<watcher::WatcherState>,
    /// Background full-content ingest queue + worker (PLAN P7.4.2b).
    /// Lives in its own Arc so the worker task can hold a reference
    /// without borrowing the AppState lifetime.
    pub bg_ingest: Arc<Mutex<bg_ingest::BackgroundIngest>>,
    /// Counter of in-flight foreground searches (PLAN P7.4.4 — QoS).
    pub foreground_active: Arc<std::sync::atomic::AtomicUsize>,
    /// Durable per-file ingest job queue (PLAN P10 job persistence).
    pub job_queue: Arc<std::sync::Mutex<Option<jobs::JobQueue>>>,
    /// SQLite-backed batch session store.
    pub batch_session_store: Arc<std::sync::Mutex<Option<batch_session::BatchSessionStore>>>,
    /// App data directory, set once in the Tauri setup hook.
    pub data_dir: tokio::sync::Mutex<Option<std::path::PathBuf>>,
    /// One bounded transfer queue shared by GUI cloud-drive operations.
    /// CLI invocations have their own process lifetime and use a local queue.
    pub transfer_queue: sync::transfer_queue::TransferQueue,
}

// ── Sidecar commands ───────────────────────────────────────────────────────
// These spawn OS-level processes (llama.cpp, MLX, Ollama), which mobile does
// not offer and App Sandbox forbids.  Gated behind `feature = "sidecars"`;
// see `mod no_sidecars` below for what a sandboxed build registers instead.

#[cfg(feature = "sidecars")]
#[tauri::command]
async fn start_llamacpp_sidecar(
    state: tauri::State<'_, AppState>,
    app_handle: tauri::AppHandle,
    model_path: String,
    port: u16,
) -> Result<String, String> {
    let mut sidecar_lock = state.sidecar_process.lock().await;

    // Kill existing process if running
    if let Some(mut child) = sidecar_lock.take() {
        let _ = child.kill().await;
    }

    app_log!("info", "Starting llama-server sidecar, port={}", port);
    // Lifecycle receipt: spawn, then ready / not ready from the health loop.
    // The model path stays out of the log.
    let log = operation_log::OperationLog::start("app.sidecar.llama_cpp", serde_json::json!({}));

    // Resolve the bin directory: in dev it's src-tauri/bin, in release it's next to the exe
    let bin_dir = if cfg!(debug_assertions) {
        let exe_path = std::env::current_exe().map_err(|e| {
            log.fail("binary_missing");
            e.to_string()
        })?;
        // target/debug/tauri-app.exe  →  src-tauri/bin
        exe_path
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("bin")
    } else {
        let resource_dir = app_handle
            .path()
            .resource_dir()
            .map_err(|e: tauri::Error| {
                log.fail("binary_missing");
                e.to_string()
            })?;
        resource_dir.join("bin")
    };

    let bin_dir_str = bin_dir.to_string_lossy().to_string();
    println!("[Sidecar] Library/Bin path: {}", bin_dir_str);

    // Locate the llama-server executable (Tauri appends the target triple)
    let exe_name = if cfg!(windows) {
        "llama-server-x86_64-pc-windows-msvc.exe"
    } else if cfg!(target_os = "macos") {
        if cfg!(target_arch = "aarch64") {
            "llama-server-aarch64-apple-darwin"
        } else {
            "llama-server-x86_64-apple-darwin"
        }
    } else {
        "llama-server-x86_64-unknown-linux-gnu"
    };

    let exe_path = bin_dir.join(exe_name);
    if !exe_path.exists() {
        log.fail("binary_missing");
        return Err(format!(
            "llama-server binary not found at: {}",
            exe_path.display()
        ));
    }

    // Build PATH so Windows can find the DLLs next to the exe
    let current_path = std::env::var("PATH").unwrap_or_default();
    let augmented_path = if cfg!(windows) {
        format!("{};{}", bin_dir_str, current_path)
    } else {
        current_path
    };

    // Always request maximum GPU offload; llama.cpp silently falls back to CPU if no GPU backend is loaded
    let ngl_value = "99";

    let mut child = tokio::process::Command::new(&exe_path)
        .args([
            "-m",
            &model_path,
            "--port",
            &port.to_string(),
            "--host",
            "0.0.0.0",
            "-ngl",
            ngl_value,
            "--parallel",
            "1",
            "-c",
            "4096",
        ])
        // Set CWD to bin dir so Windows finds the DLLs relative to the exe
        .current_dir(&bin_dir)
        .env("PATH", &augmented_path)
        // Tells ggml_backend_load_all() where to find backend DLLs
        .env("GGML_BACKEND_PATH", &bin_dir_str)
        .env("DYLD_LIBRARY_PATH", &bin_dir_str) // macOS
        .env("LD_LIBRARY_PATH", &bin_dir_str) // Linux
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| {
            println!("[Sidecar] SPAWN ERROR: {}", e);
            log.fail("spawn_failed");
            e.to_string()
        })?;

    println!("[Sidecar] Spawned PID: {:?}", child.id());
    log.step("spawned", serde_json::json!({}));

    // Stream stdout
    if let Some(stdout) = child.stdout.take() {
        let app = app_handle.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                println!("[llama.cpp] {}", line);
                let _ = app.emit("sidecar-log", &line);
            }
        });
    }

    // Stream stderr + detect early exit
    if let Some(stderr) = child.stderr.take() {
        let app = app_handle.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                eprintln!("[llama.cpp] ERR: {}", line);
                let _ = app.emit("sidecar-log", format!("[ERR] {}", line));
                // Detect a fatal startup error and surface it immediately
                if line.contains("no backends are loaded")
                    || line.contains("failed to load model")
                    || line.contains("exiting due to")
                {
                    let _ = app.emit("sidecar-failed", &line);
                }
            }
        });
    }

    // Health-check loop — emits sidecar-ready or sidecar-failed
    {
        let app = app_handle.clone();
        let health_url = format!("http://localhost:{}/health", port);
        println!("[Sidecar] Health check target: {}", health_url);
        tokio::spawn(async move {
            for attempt in 1..=30u32 {
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                match reqwest::get(&health_url).await {
                    Ok(r) if r.status().is_success() => {
                        println!("[Sidecar] llama-server ready after {}s", attempt * 2);
                        log.succeed(serde_json::json!({"attempt": attempt}));
                        let _ = app.emit("sidecar-ready", true);
                        return;
                    }
                    _ => {
                        println!("[Sidecar] Waiting for server... attempt {}/30", attempt);
                    }
                }
            }
            println!("[Sidecar] llama-server did not become ready within 60s");
            log.fail("not_ready");
            let _ = app.emit("sidecar-failed", "Server did not respond within 60s");
        });
    }

    *sidecar_lock = Some(child);
    Ok("Sidecar starting".to_string())
}

#[cfg(feature = "sidecars")]
#[tauri::command]
async fn stop_llamacpp_sidecar(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut sidecar_lock = state.sidecar_process.lock().await;
    if let Some(mut child) = sidecar_lock.take() {
        let _ = child.kill().await;
        println!("[Sidecar] Stopped.");
        operation_log::OperationLog::start("app.sidecar.llama_cpp_stop", serde_json::json!({}))
            .succeed(serde_json::json!({}));
    }
    Ok(())
}

#[cfg(feature = "sidecars")]
#[tauri::command]
async fn start_mlx_server(
    state: tauri::State<'_, AppState>,
    app_handle: tauri::AppHandle,
    model_path: String,
    port: u16,
) -> Result<String, String> {
    let mut mlx_lock = state.mlx_process.lock().await;
    if let Some(mut child) = mlx_lock.take() {
        let _ = child.kill().await;
        let _ = child.wait().await;
    }

    // Tauri inherits a minimal PATH — augment with common Python install locations
    let home = std::env::var("HOME").unwrap_or_default();
    let current_path = std::env::var("PATH").unwrap_or_default();
    let augmented_path = format!(
        "{home}/.local/bin:{home}/miniconda3/bin:{home}/miniconda3/condabin:{home}/anaconda3/bin:{home}/.pyenv/shims:{home}/.pyenv/bin:/opt/homebrew/bin:/opt/homebrew/sbin:/usr/local/bin:{current_path}"
    );

    // Resolve the real binary path via login shell (handles conda/pyenv/homebrew)
    let resolved_bin = tokio::process::Command::new("/bin/zsh")
        .args(["-l", "-c", "which mlx_lm.server 2>/dev/null"])
        .env("PATH", &augmented_path)
        .output()
        .await
        .ok()
        .and_then(|o| {
            if o.status.success() {
                String::from_utf8(o.stdout).ok()
            } else {
                None
            }
        })
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "mlx_lm.server".to_string());

    println!("[MLX] Starting server on port {}", port);
    // Lifecycle receipt; the model id and binary path stay out of the log.
    let log = operation_log::OperationLog::start("app.sidecar.mlx", serde_json::json!({}));

    let mut child = tokio::process::Command::new(&resolved_bin)
        .args([
            "--model",
            &model_path,
            "--port",
            &port.to_string(),
            "--trust-remote-code",
        ])
        .env("PATH", &augmented_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| {
            log.fail("spawn_failed");
            format!(
                "Failed to start '{}': {}. Install with: pip install mlx-lm",
                resolved_bin, e
            )
        })?;
    log.step("spawned", serde_json::json!({}));

    if let Some(stdout) = child.stdout.take() {
        let app = app_handle.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                println!("[MLX] {}", line);
                let _ = app.emit("mlx-log", &line);
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app = app_handle.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                println!("[MLX ERR] {}", line);
                let _ = app.emit("mlx-log", &line);
            }
        });
    }

    // Poll until server is accepting connections, then emit mlx-ready
    {
        let app = app_handle.clone();
        let health_url = format!("http://localhost:{}/v1/models", port);
        tokio::spawn(async move {
            for attempt in 1..=60u32 {
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                match reqwest::get(&health_url).await {
                    Ok(r) if r.status().is_success() => {
                        println!("[MLX] Server ready after {}s", attempt * 2);
                        log.succeed(serde_json::json!({"attempt": attempt}));
                        let _ = app.emit("mlx-ready", true);
                        return;
                    }
                    _ => {
                        println!("[MLX] Waiting for server... attempt {}/60", attempt);
                    }
                }
            }
            println!("[MLX] Server did not become ready within 120s");
            log.fail("not_ready");
            let _ = app.emit(
                "mlx-log",
                "[MLX] Server did not respond within 120s — check logs",
            );
        });
    }

    println!("[MLX] Server spawned (PID: {:?})", child.id());
    *mlx_lock = Some(child);
    Ok(format!("MLX server starting on port {}", port))
}

#[cfg(feature = "desktop")]
#[tauri::command]
fn get_mlx_cache_dir() -> String {
    std::env::var("HF_HUB_CACHE")
        .or_else(|_| std::env::var("HF_HOME").map(|h| format!("{}/hub", h)))
        .unwrap_or_else(|_| {
            let home = std::env::var("HOME").unwrap_or_default();
            format!("{}/.cache/huggingface/hub", home)
        })
}

#[cfg(feature = "desktop")]
#[tauri::command]
fn check_mlx_models_cached(repo_ids: Vec<String>) -> Vec<bool> {
    let hub_dir = std::path::PathBuf::from(get_mlx_cache_dir());
    repo_ids
        .iter()
        .map(|repo_id| {
            let dir_name = format!("models--{}", repo_id.replace('/', "--"));
            hub_dir.join(&dir_name).exists()
        })
        .collect()
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn delete_mlx_model(repo_id: String) -> Result<String, String> {
    let dir_name = format!("models--{}", repo_id.replace('/', "--"));
    let cache_dir = std::path::PathBuf::from(get_mlx_cache_dir()).join(&dir_name);
    // The repo id and cache path stay out of the log.
    let log = operation_log::OperationLog::start("models.mlx_delete", serde_json::json!({"backend": "local"}));
    if cache_dir.exists() {
        fs::remove_dir_all(&cache_dir).map_err(|e| {
            log.fail("remove_failed");
            e.to_string()
        })?;
        log.succeed(serde_json::json!({}));
        Ok(format!("Deleted: {}", cache_dir.display()))
    } else {
        log.fail("not_found");
        Err(format!("Not found in cache: {}", cache_dir.display()))
    }
}

#[cfg(feature = "sidecars")]
#[tauri::command]
async fn start_ollama(
    state: tauri::State<'_, AppState>,
    app_handle: tauri::AppHandle,
) -> Result<String, String> {
    let log = operation_log::OperationLog::start("app.sidecar.ollama", serde_json::json!({}));
    // Check if Ollama is already running externally
    if let Ok(r) = reqwest::get("http://localhost:11434/api/tags").await {
        if r.status().is_success() {
            log.succeed(serde_json::json!({"reused": true}));
            let _ = app_handle.emit("ollama-ready", true);
            return Ok("Ollama already running".to_string());
        }
    }

    let mut ollama_lock = state.ollama_process.lock().await;
    // Kill any previously managed process
    if let Some(mut child) = ollama_lock.take() {
        let _ = child.kill().await;
    }

    // Find ollama binary
    #[cfg(windows)]
    let ollama_bin = {
        let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let candidate = std::path::PathBuf::from(&local_app_data)
            .join("Programs")
            .join("Ollama")
            .join("ollama.exe");
        if candidate.exists() {
            candidate.to_string_lossy().to_string()
        } else {
            "ollama".to_string()
        }
    };
    #[cfg(not(windows))]
    let ollama_bin = "ollama".to_string();

    println!("[Ollama] Starting: {} serve", ollama_bin);

    let mut child = tokio::process::Command::new(&ollama_bin)
        .arg("serve")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| {
            log.fail("spawn_failed");
            format!("Failed to start ollama: {}. Is Ollama installed?", e)
        })?;
    log.step("spawned", serde_json::json!({}));

    if let Some(stdout) = child.stdout.take() {
        let app = app_handle.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(stdout).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                println!("[Ollama] {}", line);
                let _ = app.emit("ollama-log", &line);
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        let app = app_handle.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                println!("[Ollama ERR] {}", line);
                let _ = app.emit("ollama-log", format!("[ERR] {}", line));
            }
        });
    }

    {
        let app = app_handle.clone();
        tokio::spawn(async move {
            for attempt in 1..=30u32 {
                tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
                match reqwest::get("http://localhost:11434/api/tags").await {
                    Ok(r) if r.status().is_success() => {
                        println!("[Ollama] Ready after {}s", attempt * 2);
                        log.succeed(serde_json::json!({"attempt": attempt}));
                        let _ = app.emit("ollama-ready", true);
                        return;
                    }
                    _ => println!("[Ollama] Waiting... attempt {}/30", attempt),
                }
            }
            println!("[Ollama] Did not become ready within 60s");
            log.fail("not_ready");
            let _ = app.emit("ollama-failed", "Ollama did not respond within 60s");
        });
    }

    *ollama_lock = Some(child);
    Ok("Ollama starting".to_string())
}

#[cfg(feature = "sidecars")]
#[tauri::command]
async fn stop_ollama(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut ollama_lock = state.ollama_process.lock().await;
    if let Some(mut child) = ollama_lock.take() {
        let _ = child.kill().await;
        println!("[Ollama] Stopped.");
        operation_log::OperationLog::start("app.sidecar.ollama_stop", serde_json::json!({}))
            .succeed(serde_json::json!({}));
    }
    Ok(())
}

#[cfg(feature = "sidecars")]
#[tauri::command]
async fn stop_mlx_server(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let mut mlx_lock = state.mlx_process.lock().await;
    if let Some(mut child) = mlx_lock.take() {
        let _ = child.kill().await;
        println!("[MLX] Server stopped");
        operation_log::OperationLog::start("app.sidecar.mlx_stop", serde_json::json!({}))
            .succeed(serde_json::json!({}));
    }
    Ok(())
}

// ── Sandboxed desktop: the same six commands, minus the launcher ───────────
//
// P36.2. `desktop-mas` keeps llama.cpp, MLX and Ollama in the provider list
// — they are reached over loopback HTTP, which
// `com.apple.security.network.client` permits and which is how every other
// App Store client of a local model server works. What it cannot do is be
// the process that *starts* them.
//
// So the commands stay registered rather than disappearing from
// `generate_handler!`: a missing command surfaces to the frontend as an
// opaque "command not found", while these say what happened and what to do
// about it. `capabilities()` (P36.5) reports `sidecars: false` so the UI
// never offers the button in the first place — this is the backstop, not
// the mechanism.
#[cfg(all(feature = "desktop", not(feature = "sidecars")))]
mod no_sidecars {
    /// One message, four call sites — the text is the user-facing
    /// contract, and four hand-copied variants would drift.
    fn cannot_launch(server: &str, how_to_start: &str) -> String {
        format!(
            "this build cannot start {server} for you: launching a helper \
             process is not permitted in a sandboxed app. Start it yourself \
             ({how_to_start}) and CrispSorter will connect to it over \
             localhost as usual."
        )
    }

    #[tauri::command]
    pub async fn start_llamacpp_sidecar(
        _state: tauri::State<'_, crate::AppState>,
        _app_handle: tauri::AppHandle,
        _model_path: String,
        _port: u16,
    ) -> Result<String, String> {
        Err(cannot_launch("llama-server", "`llama-server -m <model> --port <port>`"))
    }

    #[tauri::command]
    pub async fn stop_llamacpp_sidecar(
        _state: tauri::State<'_, crate::AppState>,
    ) -> Result<(), String> {
        // Nothing of ours is running, so "stopped" is the truthful answer.
        // Erroring here would make the frontend's teardown path noisy for
        // no reason.
        Ok(())
    }

    #[tauri::command]
    pub async fn start_mlx_server(
        _state: tauri::State<'_, crate::AppState>,
        _app_handle: tauri::AppHandle,
        _model_path: String,
        _port: u16,
    ) -> Result<String, String> {
        Err(cannot_launch(
            "the MLX server",
            "`mlx_lm.server --model <model> --port <port>`",
        ))
    }

    #[tauri::command]
    pub async fn stop_mlx_server(
        _state: tauri::State<'_, crate::AppState>,
    ) -> Result<(), String> {
        Ok(())
    }

    #[tauri::command]
    pub async fn start_ollama(
        _state: tauri::State<'_, crate::AppState>,
        app_handle: tauri::AppHandle,
    ) -> Result<String, String> {
        use tauri::Emitter;
        // An already-running Ollama is the expected case here, and it needs
        // no launcher at all — report it exactly as the spawning path does
        // so the frontend's ready-state handling is identical.
        if let Ok(r) = reqwest::get("http://localhost:11434/api/tags").await {
            if r.status().is_success() {
                let _ = app_handle.emit("ollama-ready", true);
                return Ok("Ollama already running".to_string());
            }
        }
        Err(cannot_launch("Ollama", "`ollama serve`, or the Ollama app"))
    }

    #[tauri::command]
    pub async fn stop_ollama(_state: tauri::State<'_, crate::AppState>) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(all(feature = "desktop", not(feature = "sidecars")))]
use no_sidecars::{
    start_llamacpp_sidecar, start_mlx_server, start_ollama, stop_llamacpp_sidecar, stop_mlx_server,
    stop_ollama,
};

#[tauri::command]
async fn delete_files(paths: Vec<String>) -> Result<Vec<String>, String> {
    let log = operation_log::OperationLog::start("files.delete", serde_json::json!({"items": paths.len()}));
    let mut results = Vec::new();
    let (mut deleted, mut failed) = (0usize, 0usize);
    for path in paths {
        match fs::remove_file(&path) {
            Ok(_) => { deleted += 1; results.push(format!("Deleted: {}", path)) }
            Err(e) => { failed += 1; results.push(format!("Error deleting {}: {}", path, e)) }
        }
    }
    // Per-path outcomes stay in the returned list; the log gets counts only.
    log.succeed(serde_json::json!({"completed": deleted, "failed": failed, "partial": failed > 0}));
    Ok(results)
}

#[tauri::command]
async fn get_app_data_dir(app_handle: tauri::AppHandle) -> Result<String, String> {
    let dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
async fn extract_pdf_native(path: String) -> Result<String, String> {
    app_log!("info", "Extracting PDF (Rust-native): {}", path);
    pdf_extract::extract_text(&path).map_err(|e| {
        app_log!("error", "PDF extraction failed: {} — {}", path, e);
        e.to_string()
    })
}

#[derive(Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct ArchiveExtractOptions {
    try_ocr: bool,
    ocr_pdf_min_chars: Option<usize>,
    ocr_tier: Option<String>,
    ocr_rec_lang: Option<String>,
    ocr_pipeline: Option<extractors::OcrPipelineConfig>,
}

fn native_extract_options(options: Option<ArchiveExtractOptions>) -> Result<extractors::ExtractOptions, String> {
    let options = options.unwrap_or_default();
    Ok(extractors::ExtractOptions {
        try_ocr: options.try_ocr,
        ocr_pdf_min_chars: options.ocr_pdf_min_chars.unwrap_or(32),
        ocr_tier: match options.ocr_tier.as_deref().unwrap_or("auto") {
            "auto" => extractors::OcrTier::Auto,
            "tier1" => extractors::OcrTier::Tier1,
            "tier2" => extractors::OcrTier::Tier2,
            "tier3" => extractors::OcrTier::Tier3,
            "tier4" => extractors::OcrTier::Tier4,
            other => return Err(format!("Unknown archive OCR tier: {other}")),
        },
        ocr_rec_lang: match options.ocr_rec_lang.as_deref().unwrap_or("auto") {
            "auto" => extractors::OcrRecLang::Auto,
            "latin" => extractors::OcrRecLang::Latin,
            "cjk" => extractors::OcrRecLang::Cjk,
            other => return Err(format!("Unknown archive OCR recognition language: {other}")),
        },
        ocr_pipeline: options.ocr_pipeline.unwrap_or_default(),
        ..Default::default()
    })
}

/// Compressed bytes and document/OCR processing remain in the bounded native
/// container pipeline. The response keeps root content and members separate.
#[tauri::command]
async fn archive_extract_text(path: String, options: Option<ArchiveExtractOptions>) -> Result<extractors::native_text::NativeExtractionResult, String> {
    let opts = native_extract_options(options)?;
    tauri::async_runtime::spawn_blocking(move || {
        let path = std::path::Path::new(&path);
        if !path.is_absolute() { return Err("Archive extraction requires a local absolute file-system path".to_string()); }
        if !path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ["zip","tar","gz","gzip","tgz","7z"].contains(&ext.to_ascii_lowercase().as_str())) {
            return Err("Archive extraction supports ZIP, TAR, GZIP, and 7z containers".to_string());
        }
        let doc = extractors::extract_container_from_path(path, opts).map_err(|error| format!("{error:#}"))?;
        extractors::native_text::NativeExtractionResult::from_document(doc).map_err(|error| format!("{error:#}"))
    }).await.map_err(|error| format!("Archive extraction worker failed: {error}"))?
}

/// Read existing email and presentation text through the bounded native
/// snapshot pipeline. Compressed/binary source bytes stay out of the webview.
#[tauri::command]
async fn native_extract_text(path: String, options: Option<ArchiveExtractOptions>) -> Result<extractors::native_text::NativeExtractionResult, String> {
    let opts = native_extract_options(options)?;
    tauri::async_runtime::spawn_blocking(move || {
        let path = std::path::Path::new(&path);
        if !path.is_absolute() { return Err("Native text extraction requires a local absolute file-system path".to_string()); }
        let ext = path.extension().and_then(|ext| ext.to_str()).unwrap_or_default().to_ascii_lowercase();
        let doc = match ext.as_str() {
            "eml" | "mbox" | "msg" => extractors::extract_container_from_path(path, opts),
            "pptx" => extractors::native_text::extract(path),
            // InDesign, PostScript: OCR options reach their embedded previews.
            e if extractors::publishing_ext(e) => extractors::extract_text_from_path_with_opts(path, opts),
            // Office formats without a webview reader: legacy Word, Excel,
            // PowerPoint, OpenDocument, RTF and Word templates.
            e if extractors::office_native_ext(e) => extractors::extract_text_from_path(path),
            _ => return Err("Native text extraction supports EML, MSG, MBOX, PPTX, InDesign, PostScript and Office files only".to_string()),
        }.map_err(|error| format!("{error:#}"))?;
        extractors::native_text::NativeExtractionResult::from_document(doc).map_err(|error| format!("{error:#}"))
    }).await.map_err(|error| format!("Native extraction worker failed: {error}"))?
}

/// PDF metadata, merged from the legacy `/Info` dictionary and the
/// modern XMP packet. Where both are present, XMP wins (it's typically
/// richer and better-curated by publisher tooling); `/Info` fills any
/// gaps.
///
/// Fields are `Option` because real-world PDFs are inconsistent — most
/// academic PDFs have a Title and Author, fewer have a non-default
/// Producer-as-Author, and CreationDate quality varies wildly.
#[derive(serde::Serialize, Default, Clone, Debug)]
struct PdfMetadata {
    title: Option<String>,
    author: Option<String>,
    subject: Option<String>,
    keywords: Option<String>,
    /// Year extracted from CreationDate (preferred) or ModDate fallback.
    year: Option<i32>,
    /// Raw producer string — exposed so the frontend can decide whether
    /// to trust the metadata (academic-publisher producers are usually
    /// reliable; "Print to PDF" / generic OS dialogs less so).
    producer: Option<String>,
}

impl PdfMetadata {
    /// Merge `other` into `self`, taking `other`'s values where they're
    /// present. Used to layer XMP (preferred) on top of `/Info` (fallback).
    fn merge_in(&mut self, other: PdfMetadata) {
        if other.title.is_some() {
            self.title = other.title;
        }
        if other.author.is_some() {
            self.author = other.author;
        }
        if other.subject.is_some() {
            self.subject = other.subject;
        }
        if other.keywords.is_some() {
            self.keywords = other.keywords;
        }
        if other.year.is_some() {
            self.year = other.year;
        }
        if other.producer.is_some() {
            self.producer = other.producer;
        }
    }
}

/// P27.10 — Export text to DOCX format.
#[cfg(feature = "desktop")]
#[tauri::command]
async fn export_to_docx(
    title: String,
    body: String,
    out_path: String,
) -> Result<extractors::export::ExportResult, String> {
    tokio::task::spawn_blocking(move || {
        extractors::export::export_to_docx(&title, &body, std::path::Path::new(&out_path))
    })
    .await
    .map_err(|e| format!("join: {e}"))?
}

/// P27.10 — Export text to standalone HTML format.
#[cfg(feature = "desktop")]
#[tauri::command]
async fn export_to_html(
    title: String,
    body: String,
    out_path: String,
) -> Result<extractors::export::ExportResult, String> {
    tokio::task::spawn_blocking(move || {
        extractors::export::export_to_html(&title, &body, std::path::Path::new(&out_path))
    })
    .await
    .map_err(|e| format!("join: {e}"))?
}

/// P24.6 — Read clipboard content (text or image).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[tauri::command]
async fn clipboard_capture() -> Result<extractors::clipboard::ClipboardContent, String> {
    tokio::task::spawn_blocking(extractors::clipboard::read_clipboard)
        .await
        .map_err(|e| format!("join: {e}"))?
}

/// P24.6 — Save clipboard image to a temp PNG file (for OCR pipeline).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[tauri::command]
async fn clipboard_save_image() -> Result<(String, u32, u32), String> {
    let (path, w, h) =
        tokio::task::spawn_blocking(extractors::clipboard::save_clipboard_image_to_temp)
            .await
            .map_err(|e| format!("join: {e}"))??;
    Ok((path.to_string_lossy().into_owned(), w, h))
}

/// P24.5 — Parse an RSS/Atom feed from a URL.
#[cfg(feature = "desktop")]
#[tauri::command]
async fn feed_fetch_and_parse(
    state: tauri::State<'_, AppState>,
    url: String,
) -> Result<extractors::feed::ParsedFeed, String> {
    let config = state.index.lock().await.config.clone();
    let proxy = sync::proxy::ProxyConfig {
        url: config.proxy_url,
        username: config.proxy_username,
        password: sync::proxy_secret::get().map_err(|e| e.to_string())?,
    };
    extractors::feed::fetch_and_parse_with_proxy(&url, &proxy).await
}

/// P24.5 — Parse a local feed file (XML).
#[cfg(feature = "desktop")]
#[tauri::command]
async fn feed_parse_file(path: String) -> Result<extractors::feed::ParsedFeed, String> {
    let bytes = tokio::fs::read(&path)
        .await
        .map_err(|e| format!("read {path}: {e}"))?;
    extractors::feed::parse_feed(&bytes)
}

#[tauri::command]
async fn extract_pdf_metadata(path: String) -> Result<PdfMetadata, String> {
    use lopdf::Document;
    app_log!("info", "Reading PDF metadata: {}", path);

    let doc = Document::load(&path).map_err(|e| {
        app_log!("error", "lopdf load failed for {}: {}", path, e);
        format!("lopdf load failed: {e}")
    })?;

    // Start with the legacy Info dict and layer XMP on top — XMP fields,
    // when present, are typically better-curated by publisher tooling
    // (Springer / Elsevier / IEEE all write good XMP). Info fills gaps.
    let mut meta = read_info_dict(&doc);
    if let Some(xmp) = read_xmp_packet(&doc) {
        meta.merge_in(xmp);
    }
    Ok(meta)
}

fn read_info_dict(doc: &lopdf::Document) -> PdfMetadata {
    use lopdf::Object;
    let info_id = match doc.trailer.get(b"Info") {
        Ok(Object::Reference(r)) => *r,
        _ => return PdfMetadata::default(),
    };
    let dict = match doc.get_object(info_id) {
        Ok(Object::Dictionary(d)) => d.clone(),
        _ => return PdfMetadata::default(),
    };

    let read_str = |key: &[u8]| -> Option<String> {
        dict.get(key).ok().and_then(|o| {
            o.as_str()
                .ok()
                .and_then(decode_pdf_string)
                .filter(|s| !s.trim().is_empty())
        })
    };

    let creation = read_str(b"CreationDate");
    let mod_date = read_str(b"ModDate");
    let year = creation
        .as_deref()
        .and_then(parse_pdf_date_year)
        .or_else(|| mod_date.as_deref().and_then(parse_pdf_date_year));

    PdfMetadata {
        title: read_str(b"Title"),
        author: read_str(b"Author"),
        subject: read_str(b"Subject"),
        keywords: read_str(b"Keywords"),
        year,
        producer: read_str(b"Producer"),
    }
}

/// Locate the catalog's `/Metadata` stream and parse its XMP payload.
/// Returns `None` when the PDF has no XMP packet, when decompression
/// fails, or when the XML doesn't expose any of the dc:/xmp: fields
/// we know about. Failures are non-fatal — a missing XMP just means
/// the caller falls back to the /Info dict.
fn read_xmp_packet(doc: &lopdf::Document) -> Option<PdfMetadata> {
    use lopdf::Object;
    // Catalog: trailer/Root → dict → /Metadata stream.
    let root_id = match doc.trailer.get(b"Root").ok()? {
        Object::Reference(r) => *r,
        _ => return None,
    };
    let catalog = match doc.get_object(root_id).ok()? {
        Object::Dictionary(d) => d,
        _ => return None,
    };
    let meta_id = match catalog.get(b"Metadata").ok()? {
        Object::Reference(r) => *r,
        _ => return None,
    };
    let stream = match doc.get_object(meta_id).ok()? {
        Object::Stream(s) => s,
        _ => return None,
    };
    let bytes = stream
        .decompressed_content()
        .ok()
        .unwrap_or_else(|| stream.content.clone());
    if bytes.is_empty() {
        return None;
    }
    parse_xmp_xml(&bytes)
}

/// Minimal XMP/RDF walker. We only care about a handful of fields and
/// the document layout is well-constrained, so a state-machine over
/// `quick-xml` events stays much smaller than pulling in a full RDF
/// parser. Handles the typical wrapping:
///
/// ```xml
/// <dc:title><rdf:Alt><rdf:li xml:lang="x-default">…</rdf:li></rdf:Alt></dc:title>
/// <dc:creator><rdf:Seq><rdf:li>…</rdf:li><rdf:li>…</rdf:li></rdf:Seq></dc:creator>
/// <xmp:CreateDate>2023-03-15T10:30:00Z</xmp:CreateDate>
/// ```
fn parse_xmp_xml(xml: &[u8]) -> Option<PdfMetadata> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Field {
        Title,
        Creator,
        Subject,
        Description,
        Date,
    }

    let mut reader = Reader::from_reader(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let mut stack: Vec<Field> = Vec::new();
    let mut out = PdfMetadata::default();
    let mut creators: Vec<String> = Vec::new();
    let mut subjects: Vec<String> = Vec::new();

    let field_for = |prefix: Option<&[u8]>, local: &[u8]| -> Option<Field> {
        match (prefix, local) {
            (Some(b"dc"), b"title") => Some(Field::Title),
            (Some(b"dc"), b"creator") => Some(Field::Creator),
            (Some(b"dc"), b"subject") => Some(Field::Subject),
            (Some(b"dc"), b"description") => Some(Field::Description),
            (Some(b"xmp"), b"CreateDate")
            | (Some(b"xmp"), b"ModifyDate")
            | (Some(b"xmp"), b"MetadataDate") => Some(Field::Date),
            _ => None,
        }
    };

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let prefix = e.name().prefix().map(|p| p.as_ref().to_vec());
                let local = e.local_name().as_ref().to_vec();
                if let Some(f) = field_for(prefix.as_deref(), &local) {
                    stack.push(f);
                }
            }
            Ok(Event::End(e)) => {
                let prefix = e.name().prefix().map(|p| p.as_ref().to_vec());
                let local = e.local_name().as_ref().to_vec();
                if field_for(prefix.as_deref(), &local).is_some() {
                    stack.pop();
                }
            }
            Ok(Event::Text(e)) => {
                // quick-xml 0.38: xml_content() decodes the bytes and
                // unescapes XML entities (&amp; &lt; etc.) in one step.
                let Ok(decoded) = e.xml_content() else {
                    continue;
                };
                let trimmed = decoded.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let Some(field) = stack.last() else {
                    continue;
                };
                match field {
                    Field::Title => {
                        if out.title.is_none() {
                            out.title = Some(trimmed.to_owned());
                        }
                    }
                    Field::Creator => creators.push(trimmed.to_owned()),
                    Field::Subject => subjects.push(trimmed.to_owned()),
                    Field::Description => {
                        if out.subject.is_none() {
                            out.subject = Some(trimmed.to_owned());
                        }
                    }
                    Field::Date => {
                        if out.year.is_none() {
                            // ISO-8601 dates lead with YYYY — same as the
                            // PDF /Info dict path. Reuse the same parser.
                            if let Some(y) = parse_pdf_date_year(trimmed) {
                                out.year = Some(y);
                            }
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => return None,
            _ => {}
        }
        buf.clear();
    }

    if !creators.is_empty() {
        out.author = Some(creators.join(" and "));
    }
    if !subjects.is_empty() {
        out.keywords = Some(subjects.join(", "));
    }

    if out.title.is_none()
        && out.author.is_none()
        && out.subject.is_none()
        && out.keywords.is_none()
        && out.year.is_none()
    {
        return None;
    }
    Some(out)
}

/// Decode a raw PDF string. Handles three real-world cases:
/// - UTF-16BE with BOM (FE FF …): the most common modern producer choice.
/// - PDFDocEncoding (legacy 8-bit superset of WinANSI): fallback when no BOM.
/// - Plain UTF-8: some recent tools write this directly.
fn decode_pdf_string(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    // UTF-16BE BOM
    if bytes.len() >= 2 && bytes[0] == 0xFE && bytes[1] == 0xFF {
        let pairs: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16(&pairs).ok();
    }
    // UTF-8 — accept if the bytes are valid.
    if let Ok(s) = std::str::from_utf8(bytes) {
        return Some(s.to_owned());
    }
    // PDFDocEncoding fallback: lossy ASCII for now (covers Title/Author for
    // most English/European-language PDFs). A full PDFDocEncoding table
    // would handle the eight characters that diverge from Latin-1; not
    // worth the table for v1.
    Some(String::from_utf8_lossy(bytes).into_owned())
}

/// Parse the year from a PDF date string. PDF dates look like:
///   D:YYYYMMDDHHmmSSOHH'mm'
/// where everything after YYYY is optional. We just need the year.
fn parse_pdf_date_year(s: &str) -> Option<i32> {
    let s = s.trim_start_matches("D:").trim();
    if s.len() < 4 {
        return None;
    }
    s[..4]
        .parse::<i32>()
        .ok()
        .filter(|&y| (1000..=9999).contains(&y))
}

#[cfg(test)]
mod dest_failure_tests {
    use super::describe_dest_failure;
    use std::path::Path;

    #[cfg(unix)]
    #[test]
    fn eperm_is_reported_as_a_sandbox_refusal_not_a_permissions_problem() {
        // The distinction this whole helper exists for: a 545-item sort
        // reported 512 rows of "not writable at target", which sent the user
        // to check mode bits that were never involved.
        let e = std::io::Error::from_raw_os_error(1); // EPERM
        let msg = describe_dest_failure(Path::new("/Users/x/Documents/Sorted"), &e);
        assert!(msg.starts_with("NOT_PERMITTED:"), "got {msg}");
        assert!(msg.contains("/Users/x/Documents/Sorted"), "must name the folder: {msg}");
        assert!(msg.contains("picked"), "must say what to do: {msg}");
    }

    #[cfg(unix)]
    #[test]
    fn eacces_stays_a_permissions_problem() {
        let e = std::io::Error::from_raw_os_error(13); // EACCES
        let msg = describe_dest_failure(Path::new("/ro/dir"), &e);
        assert!(msg.starts_with("NOT_WRITABLE:"), "got {msg}");
    }

    #[test]
    fn every_message_names_the_directory_that_failed() {
        // The old format carried only the errno, so the report could not say
        // which of several destination roots was refused.
        let e = std::io::Error::new(std::io::ErrorKind::Other, "disk on fire");
        let msg = describe_dest_failure(Path::new("/some/where"), &e);
        assert!(msg.contains("/some/where"), "got {msg}");
    }
}

#[cfg(test)]
mod pdf_metadata_tests {
    use super::*;

    #[test]
    fn pdf_date_year_modern_format() {
        assert_eq!(parse_pdf_date_year("D:20240315133045+02'00'"), Some(2024));
        assert_eq!(parse_pdf_date_year("D:1999"), Some(1999));
        assert_eq!(parse_pdf_date_year("D:2025Z"), Some(2025));
    }

    #[test]
    fn pdf_date_year_without_d_prefix() {
        // Some producers emit a date without the "D:" sentinel.
        assert_eq!(parse_pdf_date_year("20240315"), Some(2024));
    }

    #[test]
    fn pdf_date_year_rejects_garbage() {
        assert_eq!(parse_pdf_date_year(""), None);
        assert_eq!(parse_pdf_date_year("D:"), None);
        assert_eq!(parse_pdf_date_year("not-a-date"), None);
        // Out-of-range year keeps None — guards against producer bugs that
        // emit "0000…" or unix-epoch ms instead of a year.
        assert_eq!(parse_pdf_date_year("D:0000"), None);
    }

    #[test]
    fn pdf_string_decode_utf16be_bom() {
        // "Hello" in UTF-16BE with BOM
        let bytes = b"\xFE\xFF\x00H\x00e\x00l\x00l\x00o";
        assert_eq!(decode_pdf_string(bytes), Some("Hello".to_string()));
    }

    #[test]
    fn pdf_string_decode_utf8() {
        assert_eq!(
            decode_pdf_string("Müller & Co.".as_bytes()),
            Some("Müller & Co.".to_string())
        );
    }

    #[test]
    fn pdf_string_decode_empty_returns_none() {
        assert_eq!(decode_pdf_string(b""), None);
    }

    #[test]
    fn xmp_parses_dc_alt_title_and_seq_creator() {
        let xml = br#"<?xml version="1.0"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/"
                     xmlns:xmp="http://ns.adobe.com/xap/1.0/">
      <dc:title>
        <rdf:Alt><rdf:li xml:lang="x-default">A Theory of Everything</rdf:li></rdf:Alt>
      </dc:title>
      <dc:creator>
        <rdf:Seq>
          <rdf:li>Smith, John</rdf:li>
          <rdf:li>Doe, Jane</rdf:li>
        </rdf:Seq>
      </dc:creator>
      <xmp:CreateDate>2023-03-15T10:30:00Z</xmp:CreateDate>
    </rdf:Description>
  </rdf:RDF>
</x:xmpmeta>"#;
        let m = parse_xmp_xml(xml).expect("XMP must parse");
        assert_eq!(m.title.as_deref(), Some("A Theory of Everything"));
        assert_eq!(m.author.as_deref(), Some("Smith, John and Doe, Jane"));
        assert_eq!(m.year, Some(2023));
    }

    #[test]
    fn xmp_parses_subject_and_keywords() {
        let xml = br#"<?xml version="1.0"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">
      <dc:description>
        <rdf:Alt><rdf:li xml:lang="x-default">An abstract about cats and physics.</rdf:li></rdf:Alt>
      </dc:description>
      <dc:subject>
        <rdf:Bag>
          <rdf:li>cats</rdf:li>
          <rdf:li>physics</rdf:li>
        </rdf:Bag>
      </dc:subject>
    </rdf:Description>
  </rdf:RDF>
</x:xmpmeta>"#;
        let m = parse_xmp_xml(xml).expect("XMP must parse");
        assert_eq!(
            m.subject.as_deref(),
            Some("An abstract about cats and physics.")
        );
        assert_eq!(m.keywords.as_deref(), Some("cats, physics"));
    }

    #[test]
    fn xmp_returns_none_when_no_known_fields() {
        // Only contains pdf:Producer which we don't read from XMP — Info
        // dict covers Producer. Should return None to signal "nothing
        // to merge".
        let xml = br#"<?xml version="1.0"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    <rdf:Description xmlns:pdf="http://ns.adobe.com/pdf/1.3/">
      <pdf:Producer>Acrobat Distiller 11</pdf:Producer>
    </rdf:Description>
  </rdf:RDF>
</x:xmpmeta>"#;
        assert!(parse_xmp_xml(xml).is_none());
    }

    #[test]
    fn xmp_parser_resilient_to_truncated_input() {
        // Real-world XMP packets sometimes get cut off mid-stream. We
        // should still return whatever we managed to parse rather than
        // panic.
        let xml = br#"<?xml version="1.0"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/">
  <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
    <rdf:Description xmlns:dc="http://purl.org/dc/elements/1.1/">
      <dc:title>
        <rdf:Alt><rdf:li xml:lang="x-default">Stub</rdf:li></rdf:Alt>
      </dc:title>"#;
        // Truncated: missing closing tags. quick-xml returns Err on EOF
        // mid-element; parse_xmp_xml maps that to None (no partial
        // metadata, since we can't trust what we collected up to a parse
        // failure).
        let _ = parse_xmp_xml(xml);
    }

    #[test]
    fn merge_in_xmp_wins_when_present() {
        let mut info = PdfMetadata {
            title: Some("Info Title".into()),
            author: Some("Info Author".into()),
            year: Some(2020),
            ..Default::default()
        };
        let xmp = PdfMetadata {
            title: Some("XMP Title".into()),
            year: None, // XMP didn't carry a date — Info should win
            ..Default::default()
        };
        info.merge_in(xmp);
        assert_eq!(info.title.as_deref(), Some("XMP Title"));
        // Author wasn't touched by XMP → Info value persists
        assert_eq!(info.author.as_deref(), Some("Info Author"));
        // Year wasn't touched by XMP → Info value persists
        assert_eq!(info.year, Some(2020));
    }
}

#[tauri::command]
fn scan_folder(folder_path: String, extensions: Vec<String>) -> Result<Vec<FileEntry>, String> {
    let log = operation_log::OperationLog::start("files.scan", serde_json::Value::Null);
    let mut entries = Vec::new();
    let path = Path::new(&folder_path);
    if path.is_file() {
        if let Some(ext) = path.extension() {
            let ext_lower = ext.to_string_lossy().to_lowercase();
            if extensions.iter().any(|e| e == &ext_lower) {
                let size = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
                entries.push(FileEntry {
                    path: folder_path.clone(),
                    size,
                });
            }
        }
    } else if path.is_dir() {
        if let Err(e) = scan_dir_recursive(path, &extensions, &mut entries) {
            log.fail("scan_failed");
            return Err(e.to_string());
        }
        entries.sort_by(|a, b| a.path.cmp(&b.path));
    } else {
        log.fail("path_not_found");
        return Err(format!("Path does not exist: {}", folder_path));
    }
    let bytes: u64 = entries.iter().map(|entry| entry.size).sum();
    log.succeed(serde_json::json!({"files": entries.len(), "bytes": bytes}));
    Ok(entries)
}

fn scan_dir_recursive(
    dir: &Path,
    extensions: &[String],
    entries: &mut Vec<FileEntry>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.starts_with('.'))
            .unwrap_or(false)
        {
            continue;
        }
        if path.is_dir() {
            scan_dir_recursive(&path, extensions, entries)?;
        } else if let Some(ext) = path.extension() {
            let ext_lower = ext.to_string_lossy().to_lowercase();
            if extensions.iter().any(|e| e == &ext_lower) {
                let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                entries.push(FileEntry {
                    path: path.to_string_lossy().into_owned(),
                    size,
                });
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod file_operation_log_tests {
    fn terminal(events: &[crate::operation_log::OperationEvent], operation: &str) -> crate::operation_log::OperationEvent {
        let terminals: Vec<_> = events.iter()
            .filter(|event| event.operation == operation && ["completed", "failed", "cancelled"].contains(&event.phase.as_str()))
            .cloned().collect();
        assert_eq!(terminals.len(), 1, "exactly one terminal receipt for {operation}");
        terminals[0].clone()
    }

    #[test]
    fn scan_folder_logs_counts_without_paths() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("private-name.pdf"), b"12345").unwrap();
        let folder = directory.path().to_string_lossy().into_owned();
        let (result, events) = crate::operation_log::capture(|| super::scan_folder(folder, vec!["pdf".into()]));
        assert_eq!(result.unwrap().len(), 1);
        let done = terminal(&events, "files.scan");
        assert_eq!(done.phase, "completed");
        assert_eq!(done.context.get("files").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(done.context.get("bytes").and_then(|v| v.as_u64()), Some(5));
        assert!(!serde_json::to_string(&events).unwrap().contains("private-name"));

        let missing = directory.path().join("private-missing").to_string_lossy().into_owned();
        let (result, events) = crate::operation_log::capture(|| super::scan_folder(missing, vec!["pdf".into()]));
        assert!(result.is_err());
        let failed = terminal(&events, "files.scan");
        assert_eq!((failed.phase.as_str(), failed.code.as_deref()), ("failed", Some("path_not_found")));
        assert!(!serde_json::to_string(&events).unwrap().contains("private-"));
    }

    #[test]
    fn delete_files_logs_partial_counts_without_paths() {
        let directory = tempfile::tempdir().unwrap();
        let present = directory.path().join("private-present.txt");
        std::fs::write(&present, b"x").unwrap();
        let paths = vec![present.to_string_lossy().into_owned(),
            directory.path().join("private-absent.txt").to_string_lossy().into_owned()];
        let (result, events) = crate::operation_log::capture(|| futures::executor::block_on(super::delete_files(paths)));
        assert_eq!(result.unwrap().len(), 2);
        assert!(!present.exists());
        let done = terminal(&events, "files.delete");
        assert_eq!(done.phase, "completed");
        assert_eq!(done.context.get("completed").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(done.context.get("failed").and_then(|v| v.as_u64()), Some(1));
        assert_eq!(done.context.get("partial"), Some(&serde_json::Value::Bool(true)));
        assert!(!serde_json::to_string(&events).unwrap().contains("private-"));
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchExecutionPayload {
    items: Vec<BatchExecutionItem>,
    save_txt: bool,
    mode: String, // "move", "copy", "script_move", "script_copy"
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct BatchExecutionItem {
    id: String,
    original_path: String,
    target_path: String,
    extracted_text: Option<String>,
    /// LanceDB doc_id — set when the document was indexed.  If present and the
    /// move succeeds, the index location is updated automatically.
    doc_id: Option<String>,
    /// Pre-built `crisp+local://...` URI for the destination path.  The
    /// frontend computes this using the same user/machine UUIDs stored in
    /// app settings.
    new_location_uri: Option<String>,
}

#[derive(serde::Serialize)]
struct BatchExecutionResult {
    success: bool,
    error: Option<String>,
}

/// Explain why a destination directory could not be created, in terms the
/// user can act on.
///
/// The distinction that matters on macOS is `EPERM` vs `EACCES`. Permission
/// *bits* yield `EACCES` (13); `EPERM` (1) means something stronger refused —
/// and for a sandboxed build that is almost always the sandbox itself. The
/// shipped App Store SKU holds only `files.user-selected.read-write`, so it
/// can write where the user has *picked* a folder and nowhere else. Sorting
/// into a destination root the user never selected therefore fails with
/// `EPERM`, no matter what the directory's mode bits say — which is why the
/// old "not writable at target" wording sent people to check permissions that
/// were never the problem.
fn describe_dest_failure(parent: &Path, e: &std::io::Error) -> String {
    #[cfg(unix)]
    const EPERM: i32 = 1;
    #[cfg(unix)]
    if e.raw_os_error() == Some(EPERM) {
        return format!(
            "NOT_PERMITTED: {} — the operating system refused, not the folder's \
             permissions. This build is sandboxed and may only write to folders \
             you have picked yourself; choose this destination through the folder \
             picker, or sort into one you already selected.",
            parent.display()
        );
    }
    format!("NOT_WRITABLE: {} — {}", parent.display(), e)
}

#[tauri::command]
async fn execute_batch(
    state: tauri::State<'_, AppState>,
    payload: BatchExecutionPayload,
) -> Result<std::collections::HashMap<String, BatchExecutionResult>, String> {
    // Intended-purpose gate. This is the choke point where AI-derived
    // suggestions stop being suggestions and start moving the user's files, so
    // it is the one place the notice has to be unavoidable. Acknowledging is a
    // one-time act (persisted with the statement version + a timestamp), which
    // means every batch this app executes is one where the statement was shown —
    // the artifact carries the notice. See src/intended_purpose.rs for where
    // that inference stops holding.
    ensure_intended_purpose(&state, "execute_batch").await?;

    let mut results = std::collections::HashMap::new();
    // Destination parents, diagnosed once each rather than once per item.
    // `None` = created (or already there); `Some(err)` = why not.
    //
    // Without the memo, a destination root the app cannot create produced one
    // failure *per item*: a 545-item sort reported 512 identical
    // "NOT_WRITABLE: Operation not permitted (os error 1)" rows, which says
    // neither which directory was refused nor what to do about it. It also
    // meant 545 doomed `mkdir` syscalls.
    let mut parent_status: std::collections::HashMap<std::path::PathBuf, Option<String>> =
        std::collections::HashMap::new();
    let is_script_mode = payload.mode.starts_with("script_");
    let is_windows = std::env::consts::OS == "windows";
    let script_name = if is_windows { "sort_files.ps1" } else { "sort_files.sh" };
    let mut script = batch_script::Script::new(is_windows);
    let mut index_location_failures = 0usize;

    for item in &payload.items {
        let src = Path::new(&item.original_path);
        let dest = Path::new(&item.target_path);

        if is_script_mode {
            script.add(&item.original_path, &item.target_path, payload.mode == "script_move")?;
            results.insert(
                item.id.clone(),
                BatchExecutionResult {
                    success: true,
                    error: None,
                },
            );
            continue;
        }

        // Direct execution mode
        if !src.exists() {
            results.insert(
                item.id.clone(),
                BatchExecutionResult {
                    success: false,
                    error: Some("SOURCE_NOT_FOUND".to_string()),
                },
            );
            continue;
        }

        if let Some(parent) = dest.parent() {
            let status = parent_status
                .entry(parent.to_path_buf())
                .or_insert_with(|| match fs::create_dir_all(parent) {
                    Ok(()) => None,
                    Err(e) => Some(describe_dest_failure(parent, &e)),
                });
            if let Some(reason) = status.clone() {
                results.insert(
                    item.id.clone(),
                    BatchExecutionResult {
                        success: false,
                        error: Some(reason),
                    },
                );
                continue;
            }
        }

        // A sidecar is only useful if the file itself is not already text.
        let src_is_txt = src.extension().and_then(|e| e.to_str())
            .map(|s| s.eq_ignore_ascii_case("txt")).unwrap_or(false);
        let sidecar_text = if payload.save_txt && !src_is_txt {
            item.extracted_text.as_deref()
        } else {
            None
        };
        let outcome = batch_file_ops::execute(src, dest, sidecar_text, payload.mode == "copy");
        let exec_result = BatchExecutionResult {
            success: outcome.success,
            error: outcome.error,
        };
        // P11: if the move succeeded and the document was indexed, update the location URI.
        if exec_result.success {
            if let (Some(doc_id), Some(new_uri)) = (&item.doc_id, &item.new_location_uri) {
                let lock = state.index.lock().await;
                if lock.config.enabled {
                    if let Some(backend) = lock.backend.clone() {
                        drop(lock);
                        if backend.update_location(doc_id, new_uri).await.is_err() {
                            index_location_failures += 1;
                        }
                    }
                }
            }
        }
        results.insert(item.id.clone(), exec_result);
    }

    // One line per batch, not per item: which kind of destination refusal
    // happened is the operational signal (sandbox vs folder permissions).
    let (mut dirs_not_permitted, mut dirs_not_writable) = (0usize, 0usize);
    for reason in parent_status.values().flatten() {
        if reason.starts_with("NOT_PERMITTED") { dirs_not_permitted += 1 } else { dirs_not_writable += 1 }
    }
    if dirs_not_permitted + dirs_not_writable > 0 {
        app_log!("warn", "execute_batch: destination folders could not be created not_permitted={} not_writable={}",
            dirs_not_permitted, dirs_not_writable);
    }
    if index_location_failures > 0 {
        app_log!("warn", "execute_batch: index location update failed for {} moved document(s)", index_location_failures);
    }

    if is_script_mode && !payload.items.is_empty() {
        // Save the generated script to the first item's parent directory or a common root if possible.
        // For simplicity, we'll try to put it in the first item's destination parent.
        if let Some(first_item) = payload.items.first() {
            let dest = Path::new(&first_item.target_path);
            if let Some(parent) = dest.parent() {
                let script_path = parent.join(script_name);
                if let Err(e) = fs::OpenOptions::new().write(true).create_new(true).open(&script_path)
                    .and_then(|mut file| file.write_all(script.finish().as_bytes())) {
                    app_log!("error", "execute_batch: sort script could not be saved");
                    return Err(format!("Failed to save script to {:?}: {}", script_path, e));
                }
                app_log!("info", "execute_batch: sort script saved items={}", payload.items.len());
            }
        }
    }

    Ok(results)
}

#[tauri::command]
async fn download_file(
    window: tauri::Window,
    id: String,
    url: String,
    path: String,
) -> Result<(), String> {
    let response = reqwest::get(url).await.map_err(|e| e.to_string())?;
    let total_size = response
        .content_length()
        .ok_or("Failed to get content length")?;

    let mut file = fs::File::create(&path).map_err(|e| e.to_string())?;
    let mut stream = response.bytes_stream();
    let mut downloaded: u64 = 0;

    while let Some(item) = stream.next().await {
        let chunk = item.map_err(|e| e.to_string())?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;

        let _ = window.emit(
            "download-progress",
            DownloadProgress {
                id: id.clone(),
                received: downloaded,
                total: total_size,
            },
        );
    }
    Ok(())
}

#[cfg(feature = "desktop")]
#[tauri::command]
async fn run_mistralrs_query(
    state: tauri::State<'_, AppState>,
    model_path: String,
    prompt: String,
    max_tokens: Option<usize>,
    no_thinking: Option<bool>,
) -> Result<String, String> {
    let mut model_lock = state.model.lock().await;
    let mut current_path_lock = state.current_model_path.lock().await;

    // Check if we need to load or swap the model
    let needs_load = match &*current_path_lock {
        Some(path) if path == &model_path => model_lock.is_none(),
        _ => true,
    };

    if needs_load {
        // Model paths / repo ids stay out of the log; the receipt has timing
        // and a fixed failure code, the caller keeps the detailed error.
        let log = operation_log::OperationLog::start("llm.local_load", serde_json::json!({"backend": "local"}));
        let loaded: Result<_, String> = async {
        let device = best_device(false).map_err(|e| e.to_string())?;
        app_log!("info", "Target hardware device: {:?}", device);

        if model_path.starts_with("\\\\") {
            println!(
                "[mistral.rs] WARNING: Model path appears to be a UNC network share ('{}').",
                model_path
            );
            println!("[mistral.rs] This will SEVERELY degrade performance even if synced. Please use a local drive (e.g. C:\\).");
        }

        let model = if model_path.ends_with(".gguf") && Path::new(&model_path).exists() {
            // Local GGUF file
            let path = Path::new(&model_path);
            let parent = path
                .parent()
                .ok_or("Invalid model path")?
                .to_str()
                .ok_or("Non-UTF8 path")?
                .to_string();
            let filename = path
                .file_name()
                .ok_or("Invalid model filename")?
                .to_str()
                .ok_or("Non-UTF8 filename")?
                .to_string();

            println!(
                "[mistral.rs] Loading local GGUF: ID='{}', File='{}'",
                parent, filename
            );
            GgufModelBuilder::new(parent, vec![filename])
                .with_device(device)
                .with_logging()
                .with_throughput_logging()
                .with_paged_attn(|| PagedAttentionMetaBuilder::default().build())
                .map_err(|e| e.to_string())?
                .build()
                .await
        } else {
            // Assume it's an HF Repo ID or URL that mistralrs can handle
            let parts: Vec<&str> = model_path.split('/').collect();
            if parts.len() >= 3 && model_path.contains(".gguf") {
                let filename = parts.last().unwrap().to_string();
                let repo_id = parts[..parts.len() - 1].join("/");
                println!(
                    "[mistral.rs] Loading remote HF GGUF: Repo='{}', File='{}'",
                    repo_id, filename
                );
                GgufModelBuilder::new(repo_id, vec![filename])
                    .with_device(device)
                    .with_logging()
                    .with_throughput_logging()
                    .with_paged_attn(|| PagedAttentionMetaBuilder::default().build())
                    .map_err(|e| e.to_string())?
                    .build()
                    .await
            } else {
                println!(
                    "[mistral.rs] Loading as TextModel (Repo ID): {}",
                    model_path
                );
                mistralrs::TextModelBuilder::new(model_path.clone())
                    .with_device(device)
                    .with_logging()
                    .with_throughput_logging()
                    .with_isq(IsqType::Q4K) // Ensure remote models are quantized
                    .build()
                    .await
            }
        }
        .map_err(|e| e.to_string())?;
        Ok::<_, String>(model)
        }.await;
        let model = match loaded {
            Ok(model) => { log.succeed(serde_json::Value::Null); model }
            Err(error) => { log.fail("model_load_failed"); return Err(error); }
        };

        *model_lock = Some(Arc::new(model));
        *current_path_lock = Some(model_path.clone());
    }

    // We can unwrap here because we ensured it's Some above
    let model = model_lock.as_ref().unwrap();

    let max_len = max_tokens.unwrap_or(512);
    // User requested thinking=false by default for performance
    let thinking = if let Some(nt) = no_thinking {
        !nt
    } else {
        false
    };

    let request = RequestBuilder::from(
        TextMessages::new().add_message(TextMessageRole::User, prompt.clone()),
    )
    .set_sampler_max_len(max_len)
    .enable_thinking(thinking);

    println!(
        "[mistral.rs] Sending chat request (prompt len={}, max_tokens={}, thinking={})...",
        prompt.len(),
        max_len,
        thinking
    );
    let start_time = std::time::Instant::now();
    // The frontend LLM client records timing for this call; Rust only adds
    // a fixed line on failure, never the native error text.
    let response = model.send_chat_request(request).await.map_err(|e| {
        app_log!("error", "mistralrs: chat request failed");
        e.to_string()
    })?;
    let duration = start_time.elapsed();

    let content = response.choices[0]
        .message
        .content
        .as_ref()
        .cloned()
        .unwrap_or_default();
    let total_tokens = response.usage.completion_tokens;
    let tps = if duration.as_secs_f32() > 0.0 {
        total_tokens as f32 / duration.as_secs_f32()
    } else {
        0.0
    };

    println!("[mistral.rs] Query complete in {:?}. Response length: {}. Usage: P={}, C={}. Speed: {:.2} t/s", 
        duration,
        content.len(),
        response.usage.prompt_tokens,
        total_tokens,
        tps
    );

    Ok(content)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[cfg(feature = "desktop")]
    initialize_logging();
    // The GUI has no console in release builds; repeat the startup line from
    // gpu_runtime::activate_process (run in `main`) into the app log.
    if let Some(report) = gpu_runtime::report() {
        app_log!("info", "gpu-runtime: {}", report.summary());
    }
    // `mut` is only used by the `sidecars` block below, so a sandboxed
    // build has nothing to reassign. Allowed rather than restructured: the
    // plugin list stays one readable chain, and the alternative is two
    // near-identical `Builder::default()` expressions behind a `cfg`.
    #[cfg_attr(not(feature = "sidecars"), allow(unused_mut))]
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_mobile_provider::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_store::Builder::new().build());
    // P36.1 — the two plugins that exist to run other programs. Absent from
    // the sandboxed build by construction: `sidecars` is the only feature
    // that pulls them in as dependencies at all.
    #[cfg(feature = "sidecars")]
    {
        builder = builder
            .plugin(tauri_plugin_shell::init())
            .plugin(tauri_plugin_process::init());
    }
    builder
        .setup(|app| {
            // Store global handle so app_log!() works from any thread.
            if let Ok(mut h) = APP_HANDLE.lock() {
                *h = Some(app.handle().clone());
            }
            app_log!("info", "CrispSorter v{} starting", env!("CARGO_PKG_VERSION"));
            // One receipt for the stateful part of startup: each subsystem
            // that fails to come up is a warning code, never a path.
            let startup = operation_log::OperationLog::start("app.startup", serde_json::json!({"surface": "gui"}));
            if app.path().app_data_dir().is_err() {
                startup.warn("data_dir_unavailable", serde_json::json!({}));
            }

            // Initialise job queue + store data_dir now that it is known.
            if let Ok(data_dir) = app.path().app_data_dir() {
                if let Err(error) = model_provisioning::initialize(&data_dir) {
                    app_log!("error", "OCR model store: {error}");
                    startup.warn("model_store_unavailable", serde_json::json!({}));
                }
                // Settings downloads used to land here; keep them findable.
                model_cache::add_legacy_dir(data_dir.join("models"));
                // Before anything can read a secret: pin the vault to the
                // real data dir, so the user's chosen store is in force from
                // the first read rather than from whenever Settings is
                // first opened.
                secrets::vault::init(data_dir.clone());
                // Reopen the folder permissions the user granted earlier.
                // Must happen before anything writes: a sandboxed build
                // has no access to a previously-picked folder until its
                // bookmark is resolved and started.
                folder_access::set_data_dir(data_dir.clone());
                // Count only: the folder paths are private.
                let not_restored = folder_access::restore_all().len();
                if not_restored > 0 {
                    startup.warn("folder_access_not_restored", serde_json::json!({"failed": not_restored}));
                }
                if secrets::vault::status().error.is_some() {
                    startup.warn("secret_store_unavailable", serde_json::json!({}));
                }
                let state: tauri::State<'_, AppState> = app.state();
                // Store data_dir for drive_* commands and similar.
                // Use try_lock so we don't block the sync setup hook.
                if let Ok(mut dd) = state.data_dir.try_lock() {
                    *dd = Some(data_dir.clone());
                }
                match jobs::JobQueue::open_or_create(&data_dir) {
                    Ok(q) => {
                        if let Ok(mut guard) = state.job_queue.lock() {
                            *guard = Some(q);
                        }
                    }
                    Err(e) => {
                        app_log!("error", "Failed to open job queue: {e}");
                    }
                }
                if let Err(error) = state.bg_ingest.blocking_lock().attach_storage(&data_dir) {
                    app_log!("error", "Failed to restore background indexing queue: {error}");
                }
                match batch_session::BatchSessionStore::open_or_create(&data_dir) {
                    Ok(s) => {
                        if let Ok(mut guard) = state.batch_session_store.lock() {
                            *guard = Some(s);
                        }
                        app_log!("info", "Batch session store opened at {}/batch_session.db", data_dir.display());
                    }
                    Err(e) => {
                        app_log!("error", "Failed to open batch session store: {e}");
                    }
                }

                // P13.5 follow-up — load persisted IndexConfig from
                // <data_dir>/index_config.json so `index_get_config`
                // returns the user's saved settings on first call,
                // not the in-memory defaults from IndexState::disabled().
                // Falls back to default silently when the file is missing
                // (fresh install) — see config_persist::load doc.
                //
                // tokio::sync::Mutex::blocking_lock is fine in the
                // synchronous setup hook — the runtime isn't driving
                // any tasks against state.index at this moment.
                // try_lock's `MutexGuard<'_, _>` was hitting an
                // E0597 because the temporary held a borrow longer
                // than `state` lived; blocking_lock returns a guard
                // with the same lifetime but the borrow checker
                // accepts it because it's not a Result<…> temporary
                // ladder.
                let persisted = index::config_persist::load(&data_dir);
                {
                    let mut idx_lock = state.index.blocking_lock();
                    idx_lock.config = persisted;
                }
                // P13.6 Step 5 — apply audio_asr_backend from the
                // persisted config to the shared extractors::audio
                // handle.  Set-once via OnceLock; subsequent
                // index_set_config UI submissions won't retroactively
                // change the loaded handle (restart required).  Same
                // constraint the existing embedder has.
                {
                    let idx_lock = state.index.blocking_lock();
                    extractors::audio::set_audio_asr_backend_override(
                        &idx_lock.config.audio_asr_backend,
                    );
                }
                app_log!("info", "Loaded persisted IndexConfig");

                // P13.7 Stage J — background drain task for the
                // cb_manifest_push outbox.  Runs every 30s while
                // the app is open AND the user has opted in via
                // `cloud_backup_push_manifests_enabled`.  Drain is
                // a no-op when the outbox is empty or the URL/
                // token is missing — cheap to leave running.
                //
                // Snapshot the handle so the task can read state
                // without owning it; tokio::spawn lifts ownership
                // into the runtime.
                let drain_handle = app.handle().clone();
                // tauri::async_runtime::spawn — NOT tokio::spawn — because
                // the .setup() callback runs synchronously before the
                // tokio reactor is attached.  tauri::async_runtime
                // wraps the tokio runtime in a way that's reachable
                // from setup.  Bare tokio::spawn here panics with
                // "no reactor running".
                tauri::async_runtime::spawn(async move {
                    use std::time::Duration;
                    let mut replay_delay = Duration::from_secs(60);
                    let mut next_replay = tokio::time::Instant::now();
                    // 30s feels right: fresh enough that a user
                    // who pushes a manifest then opens cloud-backup
                    // search sees the row within seconds; not so
                    // tight that an idle app burns CPU.  Operators
                    // who want immediate flush can hit the
                    // `crispsorter sync cloud-backup drain` CLI
                    // or the Settings → "Sync now" button.
                    let mut ticker = tokio::time::interval(Duration::from_secs(30));
                    ticker.set_missed_tick_behavior(
                        tokio::time::MissedTickBehavior::Skip,
                    );
                    loop {
                        ticker.tick().await;
                        if let Some(state) = drain_handle.try_state::<AppState>() {
                            if tokio::time::Instant::now() >= next_replay {
                                let (cloud_backup_url, proxy) = {
                                    let idx = state.index.lock().await;
                                    let url = idx.config.cloud_backup_url.clone().unwrap_or_default();
                                    drop(idx);
                                    let proxy = match crate::sync::tauri_commands::proxy_config_for_app_state(&state).await {
                                        Ok(proxy) => proxy,
                                        Err(error) => {
                                            app_log!("warn", "offline queue proxy configuration failed: {error}");
                                            replay_delay = crate::sync::offline_queue::next_replay_delay(replay_delay, 1);
                                            next_replay = tokio::time::Instant::now() + replay_delay;
                                            continue;
                                        }
                                    };
                                    (url, proxy)
                                };
                                // Probe once before replaying.  A failed probe
                                // is a connectivity state, not an operation
                                // failure: keep queued bytes intact and back
                                // off without consuming their retry budget.
                                match crate::sync::offline_replay::probe_reconnect(&cloud_backup_url, &proxy).await {
                                    Ok(true) => {}
                                    Ok(false) => {
                                        replay_delay = crate::sync::offline_queue::next_replay_delay(replay_delay, 1);
                                        next_replay = tokio::time::Instant::now() + replay_delay;
                                        app_log!("info", "offline queue replay deferred: cloud-backup health is not ready; next probe in {}s", replay_delay.as_secs());
                                        continue;
                                    }
                                    Err(error) => {
                                        replay_delay = crate::sync::offline_queue::next_replay_delay(replay_delay, 1);
                                        next_replay = tokio::time::Instant::now() + replay_delay;
                                        app_log!("info", "offline queue replay deferred: connectivity probe failed: {error}; next probe in {}s", replay_delay.as_secs());
                                        continue;
                                    }
                                }
                                // Replay staged provider writes opportunistically.
                                // The shared TransferQueue performs bounded retries;
                                // repeated failures back off independently of the
                                // manifest maintenance ticker.
                                match crate::sync::tauri_commands::replay_offline_queue(&state, 4).await {
                                    Ok(result) => {
                                        let failed = result["failed"].as_u64().unwrap_or(0) as usize;
                                        replay_delay = crate::sync::offline_queue::next_replay_delay(
                                            replay_delay,
                                            failed,
                                        );
                                        next_replay = tokio::time::Instant::now() + replay_delay;
                                        if result["replayed"].as_u64().unwrap_or(0) > 0 || failed > 0 {
                                            app_log!("info", "offline queue replay: {result}; next attempt in {}s", replay_delay.as_secs());
                                        }
                                    }
                                    Err(error) => {
                                        replay_delay = crate::sync::offline_queue::next_replay_delay(
                                            replay_delay,
                                            1,
                                        );
                                        next_replay = tokio::time::Instant::now() + replay_delay;
                                        app_log!("warn", "offline queue replay failed: {error}; next attempt in {}s", replay_delay.as_secs());
                                    }
                                }
                            }
                            let (enabled, url_opt) = {
                                let idx = state.index.lock().await;
                                (
                                    idx.config.cloud_backup_push_manifests_enabled,
                                    idx.config.cloud_backup_url.clone(),
                                )
                            };
                            if !enabled { continue; }
                            let Some(url) = url_opt.filter(|s| !s.is_empty()) else { continue };
                            let Ok(Some(token)) = crate::sync::secret::get_token_for_url(&url) else { continue };
                            let proxy = {
                                let idx = state.index.lock().await;
                                let Ok(password) = crate::sync::proxy_secret::get() else { continue };
                                crate::sync::proxy::ProxyConfig {
                                    url: idx.config.proxy_url.clone(),
                                    username: idx.config.proxy_username.clone(),
                                    password,
                                }
                            };
                            let Ok(cli) = crate::sync::cloud_backup::CloudBackupClient::new_with_proxy(
                                &url,
                                &token,
                                &proxy,
                            ) else { continue };
                            let data_dir = state.data_dir.lock().await.clone();
                            let Some(data_dir) = data_dir else { continue };
                            let Ok(mgr) = crate::sync::SyncManager::open(&data_dir) else { continue };
                            // Drain up to 200 entries per tick; if more
                            // accumulate, the next tick picks them up.
                            match mgr.drain_cb_outbox(&cli, 200).await {
                                Ok((pushed, failed)) if pushed > 0 || failed > 0 => {
                                    app_log!(
                                        "info",
                                        "cb-api outbox drain: pushed={pushed} failed={failed}"
                                    );
                                }
                                _ => {}  // nothing to drain or transient error
                            }
                            // Stage U — also drain cb_file_upload entries (thin-client mode).
                            let thin_enabled = {
                                state.index.lock().await.config.local_extraction_enabled == false
                            };
                            if thin_enabled {
                                match mgr.drain_cb_file_uploads(&cli, 8).await {
                                    Ok((up, fail)) if up > 0 || fail > 0 => {
                                        app_log!(
                                            "info",
                                            "cb-api file-upload drain: uploaded={up} failed={fail}"
                                        );
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                });
            }

            // P13.7 Stage P — hourly LRU purge: when the user has set
            // `local_max_size_bytes`, trim the lance dir down to that cap.
            // Runs every 3600 s; cheap no-op when no cap is configured or
            // the index is already within bounds.
            {
                let purge_handle = app.handle().clone();
                // tauri::async_runtime::spawn (not tokio::spawn) for the
                // same reason as the drain task above — setup() runs
                // before the tokio reactor is attached.
                tauri::async_runtime::spawn(async move {
                    use std::time::Duration;
                    let mut ticker = tokio::time::interval(Duration::from_secs(3600));
                    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                    loop {
                        ticker.tick().await;
                        if let Some(state) = purge_handle.try_state::<AppState>() {
                            let (max_bytes_opt, data_dir_opt) = {
                                let idx = state.index.lock().await;
                                (
                                    idx.config.local_max_size_bytes,
                                    state.data_dir.try_lock().ok().and_then(|g| g.clone()),
                                )
                            };
                            let (Some(max_bytes), Some(data_dir)) = (max_bytes_opt, data_dir_opt) else { continue };
                            let lance_dir = data_dir.join("lance");
                            if crate::index::local_index::dir_size_bytes(&lance_dir) <= max_bytes { continue; }
                            match crate::index::LocalIndex::open_or_create(&data_dir, 1024).await {
                                Ok(local) => {
                                    match local.purge_to_size(&lance_dir, max_bytes).await {
                                        Ok((s, d, r)) if s > 0 || d > 0 => {
                                            app_log!("info",
                                                "index purge: stripped={s} deleted={d} reclaimed={r}B");
                                        }
                                        Err(e) => {
                                            app_log!("error", "index purge failed: {e}");
                                        }
                                        _ => {}
                                    }
                                }
                                Err(e) => app_log!("error", "index purge open failed: {e}"),
                            }
                        }
                    }
                });
            }

            startup.succeed(serde_json::json!({"store": secrets::active_store_log_kind()}));
            Ok(())
        })
        .manage(AppState {
            #[cfg(feature = "desktop")]
            model: Mutex::new(None),
            #[cfg(feature = "desktop")]
            current_model_path: Mutex::new(None),
            #[cfg(feature = "sidecars")]
            sidecar_process: Mutex::new(None),
            #[cfg(feature = "sidecars")]
            mlx_process: Mutex::new(None),
            #[cfg(feature = "sidecars")]
            ollama_process: Mutex::new(None),
            index: Mutex::new(index::IndexState::disabled()),
            asr: Mutex::new(None),
            #[cfg(feature = "sidecars")]
            tts_process: Mutex::new(None),
            #[cfg(feature = "desktop")]
            watcher: Mutex::new(watcher::WatcherState::new()),
            bg_ingest: Arc::new(Mutex::new(bg_ingest::BackgroundIngest::new())),
            foreground_active: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            job_queue: Arc::new(std::sync::Mutex::new(None)),
            batch_session_store: Arc::new(std::sync::Mutex::new(None)),
            data_dir: tokio::sync::Mutex::new(None),
            transfer_queue: sync::transfer_queue::TransferQueue::shared(),
        })
        // P32.1a — open PDF editing sessions, keyed by session id.
        .manage(pdf_session::PdfSessions::default())
        .invoke_handler({
            // Desktop-only commands are gated behind `feature = "desktop"`.
            // Mobile builds register only the common set.
            #[cfg(feature = "desktop")]
            { tauri::generate_handler![
            get_logs,
            frontend_log,
            set_log_verbosity,
            execute_batch,
            scan_folder,
            download_file,
            run_mistralrs_query,
            start_llamacpp_sidecar,
            stop_llamacpp_sidecar,
            start_mlx_server,
            stop_mlx_server,
            start_ollama,
            stop_ollama,
            get_mlx_cache_dir,
            check_mlx_models_cached,
            delete_mlx_model,
            delete_files,
            delete_duplicate_copy,
            extract_pdf_native,
            archive_extract_text,
            native_extract_text,
            extract_pdf_metadata,
            feed_fetch_and_parse,
            feed_parse_file,
            clipboard_capture,
            clipboard_save_image,
            export_to_docx,
            export_to_html,
            get_app_data_dir,
            index::tauri_commands::index_search,
            index::tauri_commands::index_vocabulary,
            index::evidence::index_read_passage,
            index::explanation::index_explain_passage,
            index::container_open::index_open_container_member,
            index::summary_commands::index_search_summary,
            index::summary_commands::index_search_summary_generation,
            index::summary_commands::index_cancel_search_summary,
            index::summary_commands::index_export_lexical_report,
            index::summary_commands::index_write_search_report,
            index::evidence::index_retrieve_passages,
            index::evidence::index_filename_only_count,
            index::fields::index_get_fields,
            index::fields::index_review_field,
            index::fields::index_approve_fields,
            index::fields::verify_sort_field_source,
            index::experimental::crispembed_probe,
            index::experimental::crispembed_rerank_passages,
            index::experimental::crispembed_classify_document,
            index::tauri_commands::index_search_by_image,
            index::tauri_commands::index_token_highlight,
            index::translate_commands::translate_text,
            wallabag::wallabag_sync,
            wallabag::wallabag_read,
            index::tauri_commands::index_ingest_document,
            index::tauri_commands::index_ingest_batch,
            index::native_batch::index_ingest_native_batch,
            index::tauri_commands::index_ingest_l1,
            index::tauri_commands::index_promote_l2,
            index::tauri_commands::index_import_caf,
            index::tauri_commands::index_export_caf,
            index::tauri_commands::index_export_cidx,
            index::tauri_commands::index_open_cidx,
            sync::tauri_commands::sync_status,
            sync::tauri_commands::sync_get_conflict_policy,
            sync::tauri_commands::sync_set_conflict_policy,
            sync::tauri_commands::sync_list_conflicts,
            sync::tauri_commands::sync_ack_conflict,
            sync::tauri_commands::sync_accept_remote_conflict,
            sync::tauri_commands::transfer_queue_status,
            sync::tauri_commands::transfer_queue_cancel,
            sync::tauri_commands::offline_queue_status,
            sync::tauri_commands::offline_queue_list,
            sync::tauri_commands::offline_queue_retry_failed,
            sync::tauri_commands::offline_queue_purge_failed,
            sync::tauri_commands::offline_queue_replay,
            sync::tauri_commands::sync_push,
            sync::tauri_commands::sync_pull,
            sync::tauri_commands::sync_enqueue,
            sync::tauri_commands::sync_clear_failed,
            sync::tauri_commands::sync_offline_enqueue,
            sync::tauri_commands::sync_offline_cancel,
            sync::tauri_commands::sync_pair_list,
            sync::tauri_commands::sync_pair_upsert,
            sync::tauri_commands::sync_pair_delete,
            sync::tauri_commands::sync_pair_plan,
            sync::tauri_commands::sync_pair_runs,
            sync::tauri_commands::sync_pair_remote_plan,
            sync::tauri_commands::sync_pair_compare,
            sync::tauri_commands::sync_pair_pull,
            sync::tauri_commands::sync_pair_push,
            // P13.7 Step 5 — cloud-backup HTTP API target
            sync::tauri_commands::sync_cb_status,
            sync::tauri_commands::sync_cb_set_token,
            sync::tauri_commands::sync_cb_clear_token,
            sync::tauri_commands::proxy_set_password,
            sync::tauri_commands::proxy_test_connection,
            sync::tauri_commands::sync_cb_manifest_push,
            sync::tauri_commands::sync_cb_manifest_pull,
            sync::tauri_commands::sync_cb_embeddings_push,
            sync::tauri_commands::sync_cb_search,
            sync::tauri_commands::sync_cb_upload_file,
            sync::tauri_commands::sync_cb_download_file,
            sync::tauri_commands::sync_cb_drain,
            sync::tauri_commands::sync_cb_embed_query,
            sync::tauri_commands::sync_cb_embed_models,
            sync::tauri_commands::sync_cb_v2_search,
            sync::tauri_commands::sync_cb_partition,
            sync::tauri_commands::sync_status_all,
            sync::tauri_commands::sync_cb_backup_shards,
            sync::tauri_commands::backup_job_list,
            sync::tauri_commands::backup_job_upsert,
            sync::tauri_commands::backup_job_delete,
            sync::tauri_commands::backup_job_runs,
            sync::tauri_commands::backup_job_due,
            sync::tauri_commands::backup_job_scheduler_snapshot,
            sync::tauri_commands::backup_job_snapshot_list,
            sync::tauri_commands::backup_job_restore,
            sync::tauri_commands::sync_cb_restore_shard,
            sync::tauri_commands::sync_cb_import_from_manifest_db,
            sync::tauri_commands::sync_federated_search,
            sync::tauri_commands::sync_cb_admin_mint,
            sync::tauri_commands::sync_cb_admin_revoke,
            sync::tauri_commands::sync_cb_admin_list_keys,
            sync::tauri_commands::sync_cb_extract_status,
            sync::tauri_commands::sync_skeleton_search,
            drives::tauri_commands::drive_list,
            drives::tauri_commands::drive_create,
            drives::tauri_commands::drive_update,
            drives::tauri_commands::drive_delete,
            drives::tauri_commands::drive_credentials_status,
            drives::tauri_commands::drive_disconnect,
            drives::tauri_commands::drive_oauth_start,
            drives::tauri_commands::drive_oauth_refresh,
            drives::tauri_commands::drive_oauth_revoke,
            drives::tauri_commands::drive_list_dir,
            drives::tauri_commands::drive_search,
            drives::tauri_commands::drive_search_report,
            drives::tauri_commands::drive_stat,
            drives::tauri_commands::drive_capabilities,
            drives::tauri_commands::drive_create_dir,
            drives::tauri_commands::drive_move_path,
            drives::tauri_commands::drive_copy_path,
            drives::tauri_commands::drive_delete_path,
            drives::tauri_commands::drive_trash_with_receipt,
            drives::tauri_commands::drive_trash_receipts,
            drives::tauri_commands::drive_restore_trash_receipt,
            drives::tauri_commands::drive_recheck_trash_receipt,
            drives::tauri_commands::drive_restore_deleted,
            drives::tauri_commands::drive_share_link,
            drives::tauri_commands::drive_list_versions,
            drives::tauri_commands::drive_restore_version,
            drives::tauri_commands::drive_mount,
            drives::tauri_commands::drive_unmount,
            drives::tauri_commands::drive_mount_status,
            drives::tauri_commands::drive_read_file,
            drives::tauri_commands::drive_write_file,
            drives::tauri_commands::drive_delta_upload,
            drives::tauri_commands::drive_delta_download,
            drives::tauri_commands::drive_upload_resumable,
            drives::tauri_commands::drive_download_resumable,
            drives::tauri_commands::drive_native_login,
            drives::tauri_commands::drive_filen_native_login,
            drives::tauri_commands::drive_native_logout,
            drives::tauri_commands::drive_native_support,
            drives::tauri_commands::drive_native_refresh,
            doctor_check,
            gpu_runtime::commands::gpu_runtime_status,
            gpu_runtime::commands::gpu_runtime_install_cuda,
            gpu_runtime::commands::gpu_runtime_remove_cuda,
            gpu_runtime::commands::gpu_runtime_set_preference,
            images::tauri_commands::images_list,
            images::tauri_commands::images_default_extensions,
            images::tauri_commands::images_thumbnail,
            images::tauri_commands::images_exif,
            images::tauri_commands::images_duplicates,
            images::tauri_commands::images_near_duplicates,
            images::tauri_commands::images_detect_faces,
            intended_purpose::tauri_commands::intended_purpose_status,
            intended_purpose::tauri_commands::intended_purpose_acknowledge,
            images::images_crisplens_supported,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_settings_get,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_settings_set,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_session_status,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_login,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_logout,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_status,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_watchfolders,
            #[cfg(feature = "images-crisplens-identify")]
            images::crisplens::tauri_commands::images_crisplens_people,
            #[cfg(feature = "images-crisplens-identify")]
            images::crisplens::tauri_commands::images_crisplens_image_faces,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_search,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_image_by_hash,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_image_by_local_path,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_image_push,
            index::tauri_commands::index_ingest_cb_manifest,
            index::tauri_commands::index_promote_cb_archive,
            index::tauri_commands::index_lookup_cb_file,
            index::tauri_commands::index_ingest_drive_manifest,
            index::tauri_commands::index_promote_drive_archive,
            index::tauri_commands::index_mount_cidx,
            index::tauri_commands::index_unmount_cidx,
            index::tauri_commands::index_query_cidx_documents,
            index::tauri_commands::index_list_failed_extractions,
            index::tauri_commands::index_retry_all_failed,
            index::tauri_commands::index_purge,
            index::tauri_commands::index_skip_all_failed,
            index::tauri_commands::index_l1_only_scan,
            fs_walk::index_list_folder_files,
            index::tauri_commands::index_ingest_path,
            index::tauri_commands::index_update_location,
            index::tauri_commands::index_update_location_by_path,
            index::tauri_commands::index_retry_extraction,
            index::tauri_commands::index_build_ivf_pq,
            index::tauri_commands::index_build_scalar_index,
            index::tauri_commands::index_list_mounted_volumes,
            index::tauri_commands::index_volume_id_for_path,
            index::tauri_commands::index_folder_children,
            index::tauri_commands::index_queue_depth,
            index::tauri_commands::index_get_config,
            index::tauri_commands::index_set_config,
            index::tauri_commands::index_init,
            index::tauri_commands::index_is_ready,
            index::tauri_commands::index_stats,
            index::tauri_commands::index_list_documents,
            index::tauri_commands::index_query_documents,
            index::tauri_commands::index_tag_facets,
            index::tauri_commands::index_delete_document,
            index::tauri_commands::index_set_doc_status,
            index::tauri_commands::index_audio_promote_l3,
            index::tauri_commands::index_image_promote_l3,
            index::tauri_commands::tool_ocr_export,
            index::tauri_commands::tool_kie_extract,
            index::tauri_commands::tool_table_extract,
            index::tauri_commands::tool_table_to_csv,
            index::tauri_commands::tool_batch_kie,
            index::tauri_commands::template_create,
            index::tauri_commands::template_add_zone,
            index::tauri_commands::template_list,
            index::tauri_commands::template_get,
            index::tauri_commands::template_delete,
            index::tauri_commands::template_apply,
            index::tauri_commands::omr_detect,
            index::tauri_commands::tool_math_ocr,
            ocr_workspace::ocr_workspace_capabilities,
            ocr_extract::ocr_extract_image,
            model_provisioning::ocr_workspace_install_mobile_models,
            ocr_models::ocr_models_required,
            ocr_models::ocr_models_catalog,
            ocr_models::ocr_models_install,
            ocr_models::ocr_models_cancel,
            ocr_models::ocr_models_remove,
            model_provisioning::ocr_workspace_model_storage,
            model_provisioning::ocr_workspace_clean_model_storage,
            model_provisioning::ocr_workspace_remove_mobile_model,
            ocr_workspace::ocr_workspace_import,
            ocr_workspace::ocr_workspace_import_image,
            ocr_workspace::ocr_workspace_import_bytes,
            ocr_workspace::ocr_workspace_cancel_import,
            ocr_workspace::ocr_workspace_assess_photo,
            ocr_workspace::ocr_workspace_find_documents,
            ocr_workspace::ocr_workspace_transform,
            ocr_workspace::ocr_workspace_prepare,
            ocr_workspace::ocr_workspace_recognize,
            ocr_workspace::ocr_workspace_save,
            ocr_workspace::ocr_workspace_load,
            ocr_workspace::ocr_workspace_list,
            ocr_workspace::ocr_workspace_export,
            ocr_workspace::ocr_workspace_cancel_export,
            ocr_workspace::ocr_workspace_export_target,
            ocr_workspace::ocr_workspace_discard_export,
            ocr_workspace::ocr_workspace_write_text,
            ocr_workspace::ocr_workspace_extract_fields,
            index::tauri_commands::ocr_doc_open,
            index::tauri_commands::ocr_page_regions,
            index::tauri_commands::ocr_page_cleaned,
            index::tauri_commands::ocr_detect_page_split,
            index::tauri_commands::ocr_workbench_export,
            index::tauri_commands::ocr_content_bbox,
            index::tauri_commands::ocr_workbench_sidecar,
            index::tauri_commands::ocr_workbench_reingest,
            index::tauri_commands::index_capabilities,
            index::tauri_commands::index_model_download_mb,
            index::tauri_commands::embedder_registry_list,
            index::tauri_commands::embedder_download_registry_model,
            index::tauri_commands::embedder_model_license_info,
            index::tauri_commands::embedder_model_license,
            index::tauri_commands::embedder_accept_model_license,
            index::tauri_commands::index_benchmark_embedder,
            index::tauri_commands::index_find_similar,
            index::tauri_commands::index_generate_summary,
            index::tauri_commands::index_parse_nl_query,
            index::tauri_commands::index_corpus_stats,
            index::tauri_commands::index_cluster_documents,
            index::tauri_commands::index_label_clusters,
            index::tauri_commands::index_entity_graph,
            index::comparison::tauri_commands::compare_documents,
            index::comparison::tauri_commands::compare_texts_raw,
            index::versioning::tauri_commands::version_record,
            index::versioning::tauri_commands::version_history,
            index::versioning::tauri_commands::version_current,
            index::retention::tauri_commands::retention_add_rule,
            index::retention::tauri_commands::retention_list_rules,
            index::retention::tauri_commands::retention_delete_rule,
            index::retention::tauri_commands::retention_set_enabled,
            index::annotations::tauri_commands::annotation_add,
            index::annotations::tauri_commands::annotation_list,
            index::annotations::tauri_commands::annotation_update,
            index::annotations::tauri_commands::annotation_delete,
            index::annotations::tauri_commands::annotation_search,
            index::annotations::tauri_commands::highlight_add,
            index::annotations::tauri_commands::highlight_list,
            index::annotations::tauri_commands::highlight_reading_list,
            index::annotations::tauri_commands::highlight_update,
            index::annotations::tauri_commands::highlight_delete,
            index::annotations::tauri_commands::highlight_count,
            asr_transcribe,
            audio_extract_text,
            audio_metadata,
            tts_speak,
            tts_stop,
            watch_start,
            watch_stop_one,
            watch_stop_all,
            watch_list,
            watch_set_mode,
            watch_list_modes,
            watch_queue_status,
            watch_record_tokens,
            automation_list_rules,
            automation_save_rule,
            automation_add_rule,
            automation_update_rule,
            automation_delete_rule,
            automation_set_enabled,
            automation_test_rule,
            watch_report_failure,
            watch_dead_letters,
            watch_dismiss_dead_letter,
            watch_retry_dead_letter,
            volume_list_mounted,
            file_sha256,
            catalog_load_caf,
            catalog_save_caf,
            catalog_scan_dir,
            catalog_scan_dir_report,
            catalog_metadata,
            catalog_find_duplicates,
            catalog_generate_deletion_script,
            catalog_set_active,
            catalog_search,
            catalog_active_list,
            catalog_export_sorted,
            bg_ingest_start,
            bg_ingest_status,
            bg_ingest_pause,
            bg_ingest_resume,
            bg_ingest_cancel,
            bg_ingest_clear,
            bg_ingest_set_ocr,
            bg_ingest_set_ocr_pipeline,
            jobs::tauri_commands::jobs_create,
            jobs::tauri_commands::jobs_list,
            jobs::tauri_commands::jobs_get,
            jobs::tauri_commands::jobs_set_status,
            jobs::tauri_commands::jobs_delete,
            jobs::tauri_commands::jobs_add_files,
            jobs::tauri_commands::jobs_claim_batch,
            jobs::tauri_commands::jobs_mark_done,
            jobs::tauri_commands::jobs_mark_error,
            jobs::tauri_commands::jobs_retry_errors,
            jobs::tauri_commands::jobs_mark_skipped,
            jobs::tauri_commands::jobs_set_doc_id,
            jobs::tauri_commands::jobs_reclaim,
            jobs::tauri_commands::jobs_pending_count,
            jobs::tauri_commands::jobs_list_files,
            jobs::tauri_commands::jobs_remove_file,
            jobs::tauri_commands::jobs_remove_files_by_status,
            batch_session::tauri_commands::batch_session_load,
            batch_session::tauri_commands::batch_session_upsert_item,
            batch_session::tauri_commands::batch_session_upsert_items_bulk,
            batch_session::tauri_commands::batch_session_replace,
            batch_session::tauri_commands::batch_session_delete_items,
            batch_session::tauri_commands::batch_session_clear,
            batch_session::tauri_commands::batch_session_set_extracted_text,
            batch_session::tauri_commands::batch_session_get_extracted_text,
            batch_session::tauri_commands::batch_session_is_migrated,
            batch_session::tauri_commands::batch_session_mark_migrated,
            batch_session::tauri_commands::batch_session_record_processed,
            batch_session::tauri_commands::batch_session_lookup_history,
            batch_session::tauri_commands::batch_session_history_count,
            translate::tauri_commands::translate_dry_run,
            translate::tauri_commands::translate_docx,
            convert_tools::convert_capabilities,
            convert_tools::convert_document,
            docx_tools::docx_check,
            docx_tools::docx_analyze,
            docx_tools::docx_infer_headings,
            docx_tools::docx_transplant,
            docx_tools::docx_convert_notes,
            docx_tools::docx_inject_footnotes,
            docx_tools::docx_strip_rsids,
            docx_tools::docx_normalize_quotes,
            secrets::tauri_commands::secret_get,
            secrets::tauri_commands::secret_set,
            secrets::tauri_commands::secret_delete,
            secrets::tauri_commands::secrets_bulk_set,
            secrets::tauri_commands::secrets_list_known,
            folder_access::tauri_commands::folder_access_probe,
            folder_access::tauri_commands::folder_access_should_ask,
            folder_access::tauri_commands::folder_access_grant,
            folder_access::tauri_commands::folder_access_decline,
            folder_access::tauri_commands::folder_access_forget,
            folder_access::tauri_commands::folder_access_list,
            secrets::vault_commands::secret_backend_options,
            secrets::vault_commands::secret_backend_status,
            secrets::vault_commands::secret_backend_select,
            secrets::vault_commands::secret_backend_unlock,
            secrets::vault_commands::secret_backend_retry,
            secrets::vault_commands::secret_backend_migrate,
            secrets::vault_commands::secret_backend_create_keychain,
            secrets::vault_commands::secret_backend_keychain_password,
            pdf_ops::tauri_commands::pdf_info,
            pdf_ops::tauri_commands::pdf_reorder_pages,
            pdf_ops::tauri_commands::pdf_extract_pages,
            pdf_ops::tauri_commands::pdf_remove_pages,
            pdf_ops::tauri_commands::pdf_rotate_pages,
            pdf_ops::tauri_commands::pdf_crop_pages,
            pdf_ops::tauri_commands::pdf_merge,
            pdf_ops::tauri_commands::pdf_split,
            doc_split::pdf_find_documents,
            pdf_ops::tauri_commands::pdf_add_page_numbers,
            pdf_ops::tauri_commands::pdf_add_watermark,
            pdf_ops::tauri_commands::pdf_insert_blank_page,
            pdf_ops::tauri_commands::pdf_edit_metadata,
            pdf_ops::tauri_commands::pdf_decrypt,
            pdf_ops::tauri_commands::pdf_linearize,
            pdf_ops::tauri_commands::pdf_repair,
            pdf_ops::tauri_commands::pdf_is_encrypted,
            pdf_ops::tauri_commands::pdf_encrypt,
            pdf_ops::tauri_commands::pdf_redact_regions,
            pdf_ops::tauri_commands::pdf_sign,
            pdf_ops::tauri_commands::pdf_redact_text,
            pdf_ops::tauri_commands::pdf_convert_pdfa,
            pdf_ops::tauri_commands::pdf_detect_signatures,
            pdf_ops::tauri_commands::pdf_sanitise,
            pdf_ops::tauri_commands::pdf_add_text_box,
            // P32.1a — stateful editing session (open / mutate / undo / save).
            pdf_session::tauri_commands::pdf_session_open,
            pdf_session::tauri_commands::pdf_session_apply,
            pdf_session::tauri_commands::pdf_session_undo,
            pdf_session::tauri_commands::pdf_session_redo,
            pdf_session::tauri_commands::pdf_session_state,
            pdf_session::tauri_commands::pdf_session_save,
            pdf_session::tauri_commands::pdf_session_export_temp,
            pdf_session::tauri_commands::pdf_session_close,
            // P32.3 — in-PDF annotation round-trip + export.
            pdf_annots::tauri_commands::pdf_read_annotations,
            pdf_annots::tauri_commands::pdf_write_annotations,
            pdf_annots::tauri_commands::pdf_export_annotations,
            pdf_annots::tauri_commands::pdf_import_annotations,
            pdf_annots::tauri_commands::pdf_stamp_annotations,
            // P32.7 — true redaction (scrub the content stream, then cover).
            pdf_redact::tauri_commands::pdf_redact_hard,
            // P32.5 — AcroForm read / fill / flatten.
            pdf_forms::tauri_commands::pdf_read_form_fields,
            pdf_forms::tauri_commands::pdf_fill_form,
            pdf_forms::tauri_commands::pdf_flatten_form,
            // P32.8 — on-page text editing (tier 1 overprint, tier 2 substitution).
            pdf_text_edit::tauri_commands::pdf_overprint,
            pdf_text_edit::tauri_commands::pdf_substitute_text,
            // P32.6 — size reduction; P32.9 — text regions.
            pdf_compress::tauri_commands::pdf_compress,
            pdf_text_region::tauri_commands::pdf_draw_text_regions,
            pdf_text_region::tauri_commands::pdf_measure_text_region,
            pdf_export::tauri_commands::pdf_export_text,
            pdf_export::tauri_commands::pdf_export_docx,
            // P32.2 — print + native share, desktop now / iOS-ready seam.
            platform_share::tauri_commands::platform_capabilities,
            // P36.5 — what this build compiled in. The frontend gates every
            // conditional surface on this instead of sniffing the user agent.
            capabilities::tauri_commands::build_capabilities,
            platform_share::tauri_commands::platform_print,
            platform_share::tauri_commands::platform_open_external,
            platform_share::tauri_commands::platform_share,
            // P32.4 — Kindle clippings import.
            kindle_import::tauri_commands::kindle_list_books,
            kindle_import::tauri_commands::kindle_import,
            audit::tauri_commands::audit_log_event,
            audit::tauri_commands::audit_query,
            audit::tauri_commands::audit_count,
            audit::tauri_commands::audit_summary,
        ] }
            // ── Mobile build: same commands minus desktop-only sidecars ────
            // Note: clipboard_capture/clipboard_save_image excluded (arboard
            // doesn't support Android/iOS).
            #[cfg(not(feature = "desktop"))]
            { tauri::generate_handler![
            ocr_extract::ocr_extract_image,
            ocr_workspace::ocr_workspace_capabilities,
            get_logs,
            frontend_log,
            set_log_verbosity,
            execute_batch,
            scan_folder,
            download_file,
            delete_files,
            delete_duplicate_copy,
            extract_pdf_native,
            archive_extract_text,
            native_extract_text,
            extract_pdf_metadata,
            get_app_data_dir,
            index::tauri_commands::index_search,
            index::tauri_commands::index_vocabulary,
            index::evidence::index_read_passage,
            index::explanation::index_explain_passage,
            index::container_open::index_open_container_member,
            index::summary_commands::index_search_summary,
            index::summary_commands::index_search_summary_generation,
            index::summary_commands::index_cancel_search_summary,
            index::summary_commands::index_export_lexical_report,
            index::summary_commands::index_write_search_report,
            index::evidence::index_retrieve_passages,
            index::evidence::index_filename_only_count,
            index::fields::index_get_fields,
            index::fields::index_review_field,
            index::fields::index_approve_fields,
            index::fields::verify_sort_field_source,
            index::experimental::crispembed_probe,
            index::experimental::crispembed_rerank_passages,
            index::experimental::crispembed_classify_document,
            index::tauri_commands::index_search_by_image,
            index::tauri_commands::index_token_highlight,
            index::translate_commands::translate_text,
            wallabag::wallabag_sync,
            wallabag::wallabag_read,
            index::tauri_commands::index_ingest_document,
            index::tauri_commands::index_ingest_batch,
            index::native_batch::index_ingest_native_batch,
            index::tauri_commands::index_ingest_l1,
            index::tauri_commands::index_promote_l2,
            index::tauri_commands::index_import_caf,
            index::tauri_commands::index_export_caf,
            index::tauri_commands::index_export_cidx,
            index::tauri_commands::index_open_cidx,
            sync::tauri_commands::sync_status,
            sync::tauri_commands::sync_get_conflict_policy,
            sync::tauri_commands::sync_set_conflict_policy,
            sync::tauri_commands::sync_list_conflicts,
            sync::tauri_commands::sync_ack_conflict,
            sync::tauri_commands::sync_accept_remote_conflict,
            sync::tauri_commands::transfer_queue_status,
            sync::tauri_commands::transfer_queue_cancel,
            sync::tauri_commands::offline_queue_status,
            sync::tauri_commands::offline_queue_list,
            sync::tauri_commands::offline_queue_retry_failed,
            sync::tauri_commands::offline_queue_purge_failed,
            sync::tauri_commands::offline_queue_replay,
            sync::tauri_commands::sync_push,
            sync::tauri_commands::sync_pull,
            sync::tauri_commands::sync_enqueue,
            sync::tauri_commands::sync_clear_failed,
            sync::tauri_commands::sync_offline_enqueue,
            sync::tauri_commands::sync_offline_cancel,
            sync::tauri_commands::sync_pair_list,
            sync::tauri_commands::sync_pair_upsert,
            sync::tauri_commands::sync_pair_delete,
            sync::tauri_commands::sync_pair_plan,
            sync::tauri_commands::sync_pair_runs,
            sync::tauri_commands::sync_pair_remote_plan,
            sync::tauri_commands::sync_pair_compare,
            sync::tauri_commands::sync_pair_pull,
            sync::tauri_commands::sync_pair_push,
            sync::tauri_commands::sync_cb_status,
            sync::tauri_commands::sync_cb_set_token,
            sync::tauri_commands::sync_cb_clear_token,
            sync::tauri_commands::proxy_set_password,
            sync::tauri_commands::proxy_test_connection,
            sync::tauri_commands::sync_cb_manifest_push,
            sync::tauri_commands::sync_cb_manifest_pull,
            sync::tauri_commands::sync_cb_embeddings_push,
            sync::tauri_commands::sync_cb_search,
            sync::tauri_commands::sync_cb_upload_file,
            sync::tauri_commands::sync_cb_download_file,
            sync::tauri_commands::sync_cb_drain,
            sync::tauri_commands::sync_cb_embed_query,
            sync::tauri_commands::sync_cb_embed_models,
            sync::tauri_commands::sync_cb_v2_search,
            sync::tauri_commands::sync_cb_partition,
            sync::tauri_commands::sync_status_all,
            sync::tauri_commands::sync_cb_backup_shards,
            sync::tauri_commands::backup_job_list,
            sync::tauri_commands::backup_job_upsert,
            sync::tauri_commands::backup_job_delete,
            sync::tauri_commands::backup_job_runs,
            sync::tauri_commands::backup_job_due,
            sync::tauri_commands::backup_job_scheduler_snapshot,
            sync::tauri_commands::backup_job_snapshot_list,
            sync::tauri_commands::backup_job_restore,
            sync::tauri_commands::sync_cb_restore_shard,
            sync::tauri_commands::sync_cb_import_from_manifest_db,
            sync::tauri_commands::sync_federated_search,
            sync::tauri_commands::sync_cb_admin_mint,
            sync::tauri_commands::sync_cb_admin_revoke,
            sync::tauri_commands::sync_cb_admin_list_keys,
            sync::tauri_commands::sync_cb_extract_status,
            sync::tauri_commands::sync_skeleton_search,
            drives::tauri_commands::drive_list,
            drives::tauri_commands::drive_create,
            drives::tauri_commands::drive_update,
            drives::tauri_commands::drive_delete,
            drives::tauri_commands::drive_credentials_status,
            drives::tauri_commands::drive_disconnect,
            drives::tauri_commands::drive_oauth_start,
            drives::tauri_commands::drive_oauth_refresh,
            drives::tauri_commands::drive_oauth_revoke,
            drives::tauri_commands::drive_list_dir,
            drives::tauri_commands::drive_search,
            drives::tauri_commands::drive_search_report,
            drives::tauri_commands::drive_stat,
            drives::tauri_commands::drive_capabilities,
            drives::tauri_commands::drive_create_dir,
            drives::tauri_commands::drive_move_path,
            drives::tauri_commands::drive_copy_path,
            drives::tauri_commands::drive_delete_path,
            drives::tauri_commands::drive_trash_with_receipt,
            drives::tauri_commands::drive_trash_receipts,
            drives::tauri_commands::drive_restore_trash_receipt,
            drives::tauri_commands::drive_recheck_trash_receipt,
            drives::tauri_commands::drive_share_link,
            drives::tauri_commands::drive_list_versions,
            drives::tauri_commands::drive_restore_version,
            drives::tauri_commands::drive_mount,
            drives::tauri_commands::drive_unmount,
            drives::tauri_commands::drive_mount_status,
            drives::tauri_commands::drive_read_file,
            drives::tauri_commands::drive_write_file,
            drives::tauri_commands::drive_delta_upload,
            drives::tauri_commands::drive_delta_download,
            drives::tauri_commands::drive_upload_resumable,
            drives::tauri_commands::drive_download_resumable,
            drives::tauri_commands::drive_native_login,
            drives::tauri_commands::drive_filen_native_login,
            drives::tauri_commands::drive_native_logout,
            drives::tauri_commands::drive_native_support,
            drives::tauri_commands::drive_native_refresh,
            doctor_check,
            images::tauri_commands::images_list,
            images::tauri_commands::images_default_extensions,
            images::tauri_commands::images_thumbnail,
            images::tauri_commands::images_exif,
            images::tauri_commands::images_duplicates,
            images::tauri_commands::images_near_duplicates,
            images::tauri_commands::images_detect_faces,
            intended_purpose::tauri_commands::intended_purpose_status,
            intended_purpose::tauri_commands::intended_purpose_acknowledge,
            images::images_crisplens_supported,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_settings_get,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_settings_set,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_session_status,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_login,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_logout,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_status,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_watchfolders,
            #[cfg(feature = "images-crisplens-identify")]
            images::crisplens::tauri_commands::images_crisplens_people,
            #[cfg(feature = "images-crisplens-identify")]
            images::crisplens::tauri_commands::images_crisplens_image_faces,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_search,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_image_by_hash,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_image_by_local_path,
            #[cfg(feature = "images-crisplens")]
            images::crisplens::tauri_commands::images_crisplens_image_push,
            index::tauri_commands::index_ingest_cb_manifest,
            index::tauri_commands::index_promote_cb_archive,
            index::tauri_commands::index_lookup_cb_file,
            index::tauri_commands::index_ingest_drive_manifest,
            index::tauri_commands::index_promote_drive_archive,
            index::tauri_commands::index_mount_cidx,
            index::tauri_commands::index_unmount_cidx,
            index::tauri_commands::index_query_cidx_documents,
            index::tauri_commands::index_list_failed_extractions,
            index::tauri_commands::index_retry_all_failed,
            index::tauri_commands::index_purge,
            index::tauri_commands::index_skip_all_failed,
            index::tauri_commands::index_l1_only_scan,
            fs_walk::index_list_folder_files,
            index::tauri_commands::index_ingest_path,
            index::tauri_commands::index_update_location,
            index::tauri_commands::index_update_location_by_path,
            index::tauri_commands::index_retry_extraction,
            index::tauri_commands::index_build_ivf_pq,
            index::tauri_commands::index_build_scalar_index,
            index::tauri_commands::index_list_mounted_volumes,
            index::tauri_commands::index_volume_id_for_path,
            index::tauri_commands::index_folder_children,
            index::tauri_commands::index_queue_depth,
            index::tauri_commands::index_get_config,
            index::tauri_commands::index_set_config,
            index::tauri_commands::index_init,
            index::tauri_commands::index_is_ready,
            index::tauri_commands::index_stats,
            index::tauri_commands::index_list_documents,
            index::tauri_commands::index_query_documents,
            index::tauri_commands::index_tag_facets,
            index::tauri_commands::index_delete_document,
            index::tauri_commands::index_set_doc_status,
            index::tauri_commands::index_audio_promote_l3,
            index::tauri_commands::index_image_promote_l3,
            index::tauri_commands::tool_ocr_export,
            index::tauri_commands::tool_kie_extract,
            index::tauri_commands::tool_table_extract,
            index::tauri_commands::tool_table_to_csv,
            index::tauri_commands::tool_batch_kie,
            index::tauri_commands::template_create,
            index::tauri_commands::template_add_zone,
            index::tauri_commands::template_list,
            index::tauri_commands::template_get,
            index::tauri_commands::template_delete,
            index::tauri_commands::template_apply,
            index::tauri_commands::omr_detect,
            index::tauri_commands::tool_math_ocr,
            ocr_workspace::ocr_workspace_capabilities,
            model_provisioning::ocr_workspace_install_mobile_models,
            ocr_models::ocr_models_required,
            ocr_models::ocr_models_catalog,
            ocr_models::ocr_models_install,
            ocr_models::ocr_models_cancel,
            ocr_models::ocr_models_remove,
            model_provisioning::ocr_workspace_model_storage,
            model_provisioning::ocr_workspace_clean_model_storage,
            model_provisioning::ocr_workspace_remove_mobile_model,
            ocr_workspace::ocr_workspace_import,
            ocr_workspace::ocr_workspace_import_image,
            ocr_workspace::ocr_workspace_import_bytes,
            ocr_workspace::ocr_workspace_cancel_import,
            ocr_workspace::ocr_workspace_assess_photo,
            ocr_workspace::ocr_workspace_find_documents,
            ocr_workspace::ocr_workspace_transform,
            ocr_workspace::ocr_workspace_prepare,
            ocr_workspace::ocr_workspace_recognize,
            ocr_workspace::ocr_workspace_save,
            ocr_workspace::ocr_workspace_load,
            ocr_workspace::ocr_workspace_list,
            ocr_workspace::ocr_workspace_export,
            ocr_workspace::ocr_workspace_cancel_export,
            ocr_workspace::ocr_workspace_export_target,
            ocr_workspace::ocr_workspace_discard_export,
            ocr_workspace::ocr_workspace_write_text,
            ocr_workspace::ocr_workspace_extract_fields,
            index::tauri_commands::ocr_doc_open,
            index::tauri_commands::ocr_page_regions,
            index::tauri_commands::ocr_page_cleaned,
            index::tauri_commands::ocr_workbench_export,
            index::tauri_commands::ocr_workbench_sidecar,
            index::tauri_commands::ocr_detect_page_split,
            index::tauri_commands::ocr_workbench_reingest,
            index::tauri_commands::ocr_content_bbox,
            index::tauri_commands::index_capabilities,
            index::tauri_commands::index_model_download_mb,
            index::tauri_commands::embedder_registry_list,
            index::tauri_commands::embedder_download_registry_model,
            index::tauri_commands::embedder_model_license_info,
            index::tauri_commands::embedder_model_license,
            index::tauri_commands::embedder_accept_model_license,
            index::tauri_commands::index_benchmark_embedder,
            index::tauri_commands::index_find_similar,
            index::tauri_commands::index_generate_summary,
            index::tauri_commands::index_parse_nl_query,
            index::tauri_commands::index_corpus_stats,
            index::tauri_commands::index_cluster_documents,
            index::tauri_commands::index_entity_graph,
            index::tauri_commands::index_label_clusters,
            index::comparison::tauri_commands::compare_documents,
            index::comparison::tauri_commands::compare_texts_raw,
            index::versioning::tauri_commands::version_record,
            index::versioning::tauri_commands::version_history,
            index::versioning::tauri_commands::version_current,
            index::retention::tauri_commands::retention_add_rule,
            index::retention::tauri_commands::retention_list_rules,
            index::retention::tauri_commands::retention_delete_rule,
            index::retention::tauri_commands::retention_set_enabled,
            index::annotations::tauri_commands::annotation_add,
            index::annotations::tauri_commands::annotation_list,
            index::annotations::tauri_commands::annotation_update,
            index::annotations::tauri_commands::annotation_delete,
            index::annotations::tauri_commands::annotation_search,
            index::annotations::tauri_commands::highlight_add,
            index::annotations::tauri_commands::highlight_list,
            index::annotations::tauri_commands::highlight_reading_list,
            index::annotations::tauri_commands::highlight_update,
            index::annotations::tauri_commands::highlight_delete,
            index::annotations::tauri_commands::highlight_count,
            asr_transcribe,
            audio_extract_text,
            audio_metadata,
            volume_list_mounted,
            file_sha256,
            catalog_load_caf,
            catalog_save_caf,
            catalog_scan_dir,
            catalog_scan_dir_report,
            catalog_metadata,
            catalog_find_duplicates,
            catalog_generate_deletion_script,
            catalog_set_active,
            catalog_search,
            catalog_active_list,
            catalog_export_sorted,
            bg_ingest_start,
            bg_ingest_status,
            bg_ingest_pause,
            bg_ingest_resume,
            bg_ingest_cancel,
            bg_ingest_clear,
            bg_ingest_set_ocr,
            bg_ingest_set_ocr_pipeline,
            jobs::tauri_commands::jobs_create,
            jobs::tauri_commands::jobs_list,
            jobs::tauri_commands::jobs_get,
            jobs::tauri_commands::jobs_set_status,
            jobs::tauri_commands::jobs_delete,
            jobs::tauri_commands::jobs_add_files,
            jobs::tauri_commands::jobs_claim_batch,
            jobs::tauri_commands::jobs_mark_done,
            jobs::tauri_commands::jobs_mark_error,
            jobs::tauri_commands::jobs_retry_errors,
            jobs::tauri_commands::jobs_mark_skipped,
            jobs::tauri_commands::jobs_set_doc_id,
            jobs::tauri_commands::jobs_reclaim,
            jobs::tauri_commands::jobs_pending_count,
            jobs::tauri_commands::jobs_list_files,
            jobs::tauri_commands::jobs_remove_file,
            jobs::tauri_commands::jobs_remove_files_by_status,
            batch_session::tauri_commands::batch_session_load,
            batch_session::tauri_commands::batch_session_upsert_item,
            batch_session::tauri_commands::batch_session_upsert_items_bulk,
            batch_session::tauri_commands::batch_session_replace,
            batch_session::tauri_commands::batch_session_delete_items,
            batch_session::tauri_commands::batch_session_clear,
            batch_session::tauri_commands::batch_session_set_extracted_text,
            batch_session::tauri_commands::batch_session_get_extracted_text,
            batch_session::tauri_commands::batch_session_is_migrated,
            batch_session::tauri_commands::batch_session_mark_migrated,
            batch_session::tauri_commands::batch_session_record_processed,
            batch_session::tauri_commands::batch_session_lookup_history,
            batch_session::tauri_commands::batch_session_history_count,
            translate::tauri_commands::translate_dry_run,
            translate::tauri_commands::translate_docx,
            convert_tools::convert_capabilities,
            convert_tools::convert_document,
            docx_tools::docx_check,
            docx_tools::docx_analyze,
            docx_tools::docx_infer_headings,
            docx_tools::docx_transplant,
            docx_tools::docx_convert_notes,
            docx_tools::docx_inject_footnotes,
            docx_tools::docx_strip_rsids,
            docx_tools::docx_normalize_quotes,
            secrets::tauri_commands::secret_get,
            secrets::tauri_commands::secret_set,
            secrets::tauri_commands::secret_delete,
            secrets::tauri_commands::secrets_bulk_set,
            secrets::tauri_commands::secrets_list_known,
            folder_access::tauri_commands::folder_access_probe,
            folder_access::tauri_commands::folder_access_should_ask,
            folder_access::tauri_commands::folder_access_grant,
            folder_access::tauri_commands::folder_access_decline,
            folder_access::tauri_commands::folder_access_forget,
            folder_access::tauri_commands::folder_access_list,
            secrets::vault_commands::secret_backend_options,
            secrets::vault_commands::secret_backend_status,
            secrets::vault_commands::secret_backend_select,
            secrets::vault_commands::secret_backend_unlock,
            secrets::vault_commands::secret_backend_retry,
            secrets::vault_commands::secret_backend_migrate,
            secrets::vault_commands::secret_backend_create_keychain,
            secrets::vault_commands::secret_backend_keychain_password,
            pdf_ops::tauri_commands::pdf_info,
            pdf_ops::tauri_commands::pdf_reorder_pages,
            pdf_ops::tauri_commands::pdf_extract_pages,
            pdf_ops::tauri_commands::pdf_remove_pages,
            pdf_ops::tauri_commands::pdf_rotate_pages,
            pdf_ops::tauri_commands::pdf_crop_pages,
            pdf_ops::tauri_commands::pdf_merge,
            pdf_ops::tauri_commands::pdf_split,
            doc_split::pdf_find_documents,
            pdf_ops::tauri_commands::pdf_add_page_numbers,
            pdf_ops::tauri_commands::pdf_add_watermark,
            pdf_ops::tauri_commands::pdf_insert_blank_page,
            pdf_ops::tauri_commands::pdf_edit_metadata,
            pdf_ops::tauri_commands::pdf_decrypt,
            pdf_ops::tauri_commands::pdf_linearize,
            pdf_ops::tauri_commands::pdf_repair,
            pdf_ops::tauri_commands::pdf_is_encrypted,
            pdf_ops::tauri_commands::pdf_encrypt,
            pdf_ops::tauri_commands::pdf_redact_regions,
            pdf_ops::tauri_commands::pdf_redact_text,
            pdf_ops::tauri_commands::pdf_sign,
            pdf_ops::tauri_commands::pdf_convert_pdfa,
            pdf_ops::tauri_commands::pdf_detect_signatures,
            pdf_ops::tauri_commands::pdf_sanitise,
            pdf_ops::tauri_commands::pdf_add_text_box,
            // P32.1a — stateful editing session (open / mutate / undo / save).
            pdf_session::tauri_commands::pdf_session_open,
            pdf_session::tauri_commands::pdf_session_apply,
            pdf_session::tauri_commands::pdf_session_undo,
            pdf_session::tauri_commands::pdf_session_redo,
            pdf_session::tauri_commands::pdf_session_state,
            pdf_session::tauri_commands::pdf_session_save,
            pdf_session::tauri_commands::pdf_session_export_temp,
            pdf_session::tauri_commands::pdf_session_close,
            // P32.3 — in-PDF annotation round-trip + export.
            pdf_annots::tauri_commands::pdf_read_annotations,
            pdf_annots::tauri_commands::pdf_write_annotations,
            pdf_annots::tauri_commands::pdf_export_annotations,
            pdf_annots::tauri_commands::pdf_import_annotations,
            pdf_annots::tauri_commands::pdf_stamp_annotations,
            // P32.7 — true redaction (scrub the content stream, then cover).
            pdf_redact::tauri_commands::pdf_redact_hard,
            // P32.5 — AcroForm read / fill / flatten.
            pdf_forms::tauri_commands::pdf_read_form_fields,
            pdf_forms::tauri_commands::pdf_fill_form,
            pdf_forms::tauri_commands::pdf_flatten_form,
            // P32.8 — on-page text editing (tier 1 overprint, tier 2 substitution).
            pdf_text_edit::tauri_commands::pdf_overprint,
            pdf_text_edit::tauri_commands::pdf_substitute_text,
            // P32.6 — size reduction; P32.9 — text regions.
            pdf_compress::tauri_commands::pdf_compress,
            pdf_text_region::tauri_commands::pdf_draw_text_regions,
            pdf_text_region::tauri_commands::pdf_measure_text_region,
            pdf_export::tauri_commands::pdf_export_text,
            pdf_export::tauri_commands::pdf_export_docx,
            // P32.2 — print + native share, desktop now / iOS-ready seam.
            platform_share::tauri_commands::platform_capabilities,
            // P36.5 — what this build compiled in. The frontend gates every
            // conditional surface on this instead of sniffing the user agent.
            capabilities::tauri_commands::build_capabilities,
            platform_share::tauri_commands::platform_print,
            platform_share::tauri_commands::platform_open_external,
            platform_share::tauri_commands::platform_share,
            // P32.4 — Kindle clippings import.
            kindle_import::tauri_commands::kindle_list_books,
            kindle_import::tauri_commands::kindle_import,
            audit::tauri_commands::audit_log_event,
            audit::tauri_commands::audit_query,
            audit::tauri_commands::audit_count,
            audit::tauri_commands::audit_summary,
        ] }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
