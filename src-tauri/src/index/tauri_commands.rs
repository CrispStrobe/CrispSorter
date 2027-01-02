/// Tauri commands for the CrispSorter frontend → index integration.
///
/// ## Local backend path
///
///   `index_init`             → builds LocalIndex + FtsIndex + Embedder + SearchEngine + Pipeline
///   `index_ingest_document`  → `IngestPipeline::ingest_document` (chunk → embed → write both)
///   `index_search`           → `SearchEngine` (FTS + ANN + RRF)
///   `index_build_ivf_pq`        → `LocalIndex::build_vector_index`
///   `index_build_scalar_index`  → `LocalIndex::build_scalar_index` (BTree on parent_dir)
///
/// ## Remote backend path
///
///   `index_init`             → builds Embedder (locally) + RemoteClient
///   `index_ingest_document`  → chunk + embed → durable complete-document HTTP batch
///   `index_search`           → embed query locally → send text + embedding to server → server does FTS+ANN+RRF
///   `index_build_ivf_pq`     → error (not supported for remote backend)
///   `index_build_scalar_index` → error (not supported for remote backend)
use tauri::{Manager, State};

use super::ingest::{IngestStats, L1FileEntry, RawDocument};
use super::{IndexConfig, IndexState, SearchResult};
use crate::AppState;
use crisp_index_protocol::{IngestBatch as RemoteIngestBatch, IngestChunk as RemoteIngestChunk};

// ── Search ────────────────────────────────────────────────────────────────────

/// Inspect the local index vocabulary without starting model inference.
#[tauri::command]
pub async fn index_vocabulary(
    state: State<'_, AppState>,
    prefix: String,
    limit: Option<usize>,
) -> Result<Vec<super::fts_index::VocabularyTerm>, String> {
    if prefix.len() > 128 { return Err("Use a word prefix of at most 128 bytes".into()); }
    let lock = state.index.lock().await;
    if !lock.config.enabled { return Err("Enable the local index to browse indexed words".into()); }
    let fts = lock.engine.as_ref().map(|engine| engine.fts.clone())
        .ok_or("Indexed words are available after the local text index is initialized")?;
    let local = lock.local.clone().ok_or("Indexed words require a local index")?;
    drop(lock);
    let _consistent = local.read_guard(&fts).await.map_err(|e| e.to_string())?;
    tokio::task::spawn_blocking(move || fts.vocabulary(&prefix, limit.unwrap_or(50).clamp(1, 100), &super::SearchFilters::default()))
        .await.map_err(|e| e.to_string())?.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn index_search(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    query: String,
    mode: String, // "text" | "vector" | "hybrid"
    limit: usize,
    owner_id: Option<String>,
    // PLAN P7.6 follow-up. When false (the default), drop hits whose
    // recorded `volume_id` isn't in the currently-mounted set —
    // archive drives that aren't plugged in disappear from results
    // until the user mounts them again. Pass `Some(true)` to override
    // (e.g. "show me everything I've ever indexed, including offline
    // drives" — useful for browse / inventory cases). Rows with no
    // `volume_id` always pass through (legacy ingests, frontend-driven
    // ingests, catalog hits).
    include_unmounted: Option<bool>,
    fuzzy: Option<bool>,
    doc_id_scope: Option<Vec<String>>,
    tag: Option<String>,
    synonyms: Option<bool>,
    search_filters: Option<super::SearchFilters>,
) -> Result<Vec<SearchResult>, String> {
    if !matches!(mode.as_str(), "text" | "vector" | "hybrid") {
        return Err("Choose Full text, Semantic, or Hybrid search".into());
    }
    if query.trim().is_empty() || query.len() > 8192 {
        return Err("Enter a search query of at most 8192 bytes".into());
    }
    // PLAN P7.4.4 — flag the foreground search so the bg_ingest worker
    // pauses while we run. RAII drops at function return.
    let _fg = crate::bg_ingest::ForegroundGuard::new(state.foreground_active.clone());

    let lock = state.index.lock().await;
    let config_enabled = lock.config.enabled;
    let remote_backend = matches!(lock.config.backend_type, super::BackendType::Remote);

    let mut filters = search_filters.unwrap_or_default();
    // Keep older callers working while the UI sends the complete filter set.
    filters.owner_id = owner_id.or(filters.owner_id);
    if let Some(value) = fuzzy { filters.fuzzy = value; }
    if let Some(value) = synonyms { filters.synonyms = value; }
    if let Some(value) = doc_id_scope { filters.doc_id_scope = value; }
    filters.tag = tag.or(filters.tag);
    validate_search_filters(&filters)?;
    if mode != "vector" { filters.query_plan(&query).map_err(|e| e.to_string())?; }
    let limit = limit.clamp(1, 500);
    let catalog_eligible = filters.to_lance_sql().is_none()
        && mode != "vector" && filters.query_intent.as_deref().unwrap_or("advanced") == "advanced"
        && !super::fts_query::has_explicit_syntax(&query).map_err(|e| e.to_string())?;
    let mounted_ids: Option<std::collections::HashSet<String>> = if remote_backend || include_unmounted.unwrap_or(false) { None } else {
        Some(tokio::task::spawn_blocking(crate::volume::list_mounted_volumes).await
            .map_err(|e| format!("list_mounted_volumes join: {e}"))?.into_iter().map(|volume| volume.id).collect())
    };
    // Filter before the candidate limit so offline hits do not crowd out
    // available local documents. Desktop mount IDs cannot establish whether
    // a remote server's source volumes are available. Explicit remote volume
    // constraints remain in search_filters and are negotiated by the client.
    if !remote_backend && lock.engine.is_some() {
        filters.mounted_volume_ids = mounted_ids.as_ref().map(|ids| {
            let mut ids: Vec<String> = ids.iter().cloned().collect(); ids.sort(); ids
        });
    }

    // ── Documents-table channel ──────────────────────────────────────────
    // Run the existing documents-table search first. When the index is
    // disabled or uninitialized we still want to surface catalog hits, so
    // empty results from this branch are fine — they get appended to (not
    // replace) the catalog channel below.
    let mut results: Vec<SearchResult> = if !config_enabled {
        Vec::new()
    } else if let Some(engine) = lock.engine.clone().filter(|_| !remote_backend) {
        // ── Local path: SearchEngine wraps FTS + ANN + RRF ────────────
        drop(lock);
        match mode.as_str() {
            "text" => engine.search_text(&query, &filters, limit).await,
            "vector" => engine.search_vector(&query, &filters, limit).await,
            _ => engine.search_hybrid(&query, &filters, limit).await,
        }
        .map_err(|e| e.to_string())?
    } else {
        // Only transmit predicates represented by the remote schema. Extended
        // metadata predicates also require a capability and response receipt.
        ensure_remote_search_filters_supported(&filters)?;
        // ── Remote path: embed query locally, then call backend ───────
        let backend = lock
            .backend
            .as_ref()
            .ok_or("Index not initialised — call index_init first")?
            .clone();
        let embedder = lock.embedder.clone();
        let config = lock.config.clone();
        drop(lock);
        let proxy = crate::sync::tauri_commands::proxy_config_for_app_state(&state).await?;
        match mode.as_str() {
            "text" => backend.search_text(&query, &filters, limit).await,
            "vector" => {
                if let Some(embedder) = embedder {
                    let embedding = embed_query(Some(embedder), &query).await?;
                    backend.search_vector(&embedding, &filters, limit).await
                } else {
                    let remote = super::remote_client::RemoteClient::new_with_proxy(
                        config
                            .remote_url
                            .clone()
                            .ok_or("remote_url must be set for Remote backend")?,
                        config.remote_api_key.clone().unwrap_or_default(),
                        &proxy,
                    )
                    .map_err(|e| e.to_string())?;
                    remote.search_vector_server(&query, &filters, limit).await
                }
            }
            _ => {
                if let Some(embedder) = embedder {
                    // Negotiate strict lexical semantics before expensive
                    // local query inference. The response is checked again
                    // by the remote client before accepting search results.
                    let remote = super::remote_client::RemoteClient::new_with_proxy(
                        config.remote_url.clone().ok_or("remote_url must be set for Remote backend")?,
                        config.remote_api_key.clone().unwrap_or_default(), &proxy,
                    ).map_err(|e| e.to_string())?;
                    remote.query_language_version(&filters.query_plan(&query).map_err(|e| e.to_string())?.lexical_query, true).await.map_err(|e| e.to_string())?;
                    let embedding = embed_query(Some(embedder), &query).await?;
                    backend
                        .search_hybrid(&query, &embedding, &filters, limit)
                        .await
                } else {
                    let remote = super::remote_client::RemoteClient::new_with_proxy(
                        config
                            .remote_url
                            .clone()
                            .ok_or("remote_url must be set for Remote backend")?,
                        config.remote_api_key.clone().unwrap_or_default(),
                        &proxy,
                    )
                    .map_err(|e| e.to_string())?;
                    remote.search_hybrid_server(&query, &filters, limit).await
                }
            }
        }
        .map_err(|e| e.to_string())?
    };

    // ── Catalog channel (PLAN P6 4c / P7.1) ──────────────────────────────
    // Substring-match across active-catalog filenames. Independent of the
    // index_init state — a user with cataloged drives but no embedding
    // index still gets filename hits. These references occupy the remaining
    // slots for plain lexical queries and retain their separate source badge.
    if let (true, Ok(data_dir)) = (catalog_eligible && results.len() < limit, app.path().app_data_dir()) {
        let remaining = limit.saturating_sub(results.len());
        if let Ok(hits) =
            crate::catalog::lance::search(&data_dir, &query, Some(remaining)).await
        {
            for hit in hits {
                results.push(catalog_hit_to_search_result(hit));
            }
        }
    }

    // ── Volume-availability filter (PLAN P7.6 follow-up) ─────────────────
    // Hide hits whose recorded volume_id isn't currently mounted, unless
    // the caller opts out. Computed once per call (a single shell-out
    // per platform — see `volume::list_mounted_volumes`). Rows without
    // `volume_id` always pass.
    if let Some(mounted_ids) = mounted_ids {
        results.retain(|r| match &r.volume_id {
            Some(id) => mounted_ids.contains(id),
            None => true,
        });
    }

    results.truncate(limit);
    Ok(results)
}

/// Validate ranges at the IPC boundary as well as in the form.
pub(crate) fn validate_search_filters(filters: &super::SearchFilters) -> Result<(), String> {
    filters.validate()
}

fn ensure_remote_search_filters_supported(filters: &super::SearchFilters) -> Result<(), String> {
    // Every metadata predicate is negotiated with the server by RemoteClient.
    // Fuzzy/synonym expansion uses the same lexical transformation as local
    // search. These local model channels still have no remote wire contract.
    if filters.colbert_rerank || filters.omni_search {
        return Err("Remote search does not support the local token reranker or cross-modal model channel. Disable those options or choose the local index.".into());
    }
    Ok(())
}

/// Synthesise a `SearchResult` from a catalog hit so the documents-table
/// + catalog-table results return as a single homogeneous list. Score is
/// a fixed 0.4 — below typical RRF-fused scores from the documents
/// channel but high enough that catalog hits still display when there
/// are no documents-channel matches at all.
fn catalog_hit_to_search_result(hit: crate::catalog::lance::CatalogHit) -> SearchResult {
    let ext = std::path::Path::new(&hit.entry_path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase());
    let title = hit.filename.clone().or_else(|| {
        std::path::Path::new(&hit.entry_path)
            .file_name()
            .map(|f| f.to_string_lossy().into_owned())
    });
    SearchResult {
        // Synthetic doc_id keyed on `catalog:` prefix so a future
        // documents-channel hit on the same path doesn't collide.
        doc_id: format!("catalog:{}", hit.entry_path),
        location_uri: hit.entry_path.clone(),
        owner_id: String::new(),
        title,
        author: None,
        year: None,
        filename: hit.filename,
        ext,
        language: None,
        snippet: String::new(),
        score: 0.4,
        // -1 marks a non-chunk row in the existing convention
        // (used by the documents-table whole-doc metadata rows too).
        chunk_index: -1,
        metadata_json: None,
        catalog_source: Some(hit.catalog_path),
        // Catalog rows pre-date the volume-id metadata; nothing to
        // surface yet. A future per-catalog volume_id field would
        // populate this so catalog hits also disappear when the
        // archive drive isn't mounted.
        volume_id: None,
        indexed_at: 0,
        // Catalog hits are synthetic (built from .caf entries); the
        // .caf format pre-dates the source_hash promotion, so leave
        // it empty. The images dup view filters empty hashes anyway.
        source_hash: String::new(),
        // Catalog channel hits never carry translations — they're
        // metadata-only references.
        text_translated: None,
        text_translated_lang: None,
        // Catalog hits carry no source-URL provenance or tags.
        url: None,
        tags: vec![],
        summary: None,
        doc_status: None,
    }
}

// ── Image search ─────────────────────────────────────────────────────────────

/// Search by image similarity — encode an image via ViT + omni embeddings,
/// ANN-search the `embedding_vit` / `embedding_omni` columns, RRF-merge.
#[tauri::command]
pub async fn index_search_by_image(state: State<'_, AppState>, image_path: String, limit: Option<usize>) -> Result<Vec<SearchResult>, String> {
    let log = crate::operation_log::OperationLog::start("search.image", serde_json::json!({"surface":"gui"}));
    let result = index_search_by_image_inner(state, image_path, limit).await;
    crate::index::finish_logged(log, result, "search_failed", |hits| serde_json::json!({"results": hits.len()}))
}

async fn index_search_by_image_inner(state: State<'_, AppState>,
    image_path: String,
    limit: Option<usize>) -> Result<Vec<SearchResult>, String> {
    let _fg = crate::bg_ingest::ForegroundGuard::new(state.foreground_active.clone());

    let lock = state.index.lock().await;
    let engine = lock
        .engine
        .clone()
        .ok_or("Search engine not initialised — enable the index first")?;
    drop(lock);

    let path = std::path::PathBuf::from(&image_path);
    if !path.exists() {
        return Err(format!("image file not found: {image_path}"));
    }

    engine
        .search_by_image(&path, &Default::default(), limit.unwrap_or(20))
        .await
        .map_err(|e| e.to_string())
}

// ── Index status ──────────────────────────────────────────────────────────────

/// Returns true if the index backend is initialised and ready.
#[tauri::command]
pub async fn index_is_ready(state: State<'_, AppState>) -> Result<bool, String> {
    let lock = state.index.lock().await;
    Ok(lock.config.enabled && lock.backend.is_some())
}

/// Stats about the local index: total rows, unique docs, chunks.
#[derive(Debug, Clone, serde::Serialize)]
pub struct IndexStats {
    pub total_rows: usize,
    pub doc_count: usize,
    pub chunk_count: usize,
}

#[tauri::command]
pub async fn index_stats(state: State<'_, AppState>) -> Result<IndexStats, String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled".into());
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("Stats are only available for the local backend")?
        .clone();
    drop(lock);

    let total_rows = local.count().await.map_err(|e| e.to_string())?;
    let doc_count = local.count_docs().await.map_err(|e| e.to_string())?;
    Ok(IndexStats {
        total_rows,
        doc_count,
        chunk_count: total_rows.saturating_sub(doc_count),
    })
}

/// List all indexed documents (one entry per doc, first chunk only).
#[tauri::command]
pub async fn index_list_documents(
    state: State<'_, AppState>,
    limit: usize,
) -> Result<Vec<super::SearchResult>, String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Ok(vec![]);
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("Document listing is only available for the local backend")?
        .clone();
    drop(lock);

    local.list_documents(limit).await.map_err(|e| e.to_string())
}

/// PLAN P9 — paginated, filterable, sortable browse of the documents
/// table. Replaces the load-the-whole-table fetch in the Catalog
/// overview pane.
///
/// The request is `(filter, sort, page)`; the response is one page of
/// rows + a `next_cursor` (opaque) + a `total_estimate` for the same
/// filter (regardless of page).
#[tauri::command]
pub async fn index_query_documents(
    state: State<'_, AppState>,
    filter: super::schema::DocumentFilter,
    sort: super::schema::SortSpec,
    page: super::schema::PageSpec,
) -> Result<super::schema::DocumentPage, String> {
    let lock = state.index.lock().await;
    let local = match (lock.config.enabled, lock.local.as_ref()) {
        // Index disabled OR not yet initialised on the local backend:
        // hand back an empty page silently rather than an error. The
        // Übersicht pane polls this on every chip change and during
        // app boot, before init_index has finished -- erroring there
        // would surface as a wave of "Document query is only available
        // for the local backend" log lines instead of a clean empty
        // state. Remote-backend mode also lands here (no local
        // LocalIndex); browsing the remote catalog isn't supported
        // yet (P9 step 8 territory).
        (false, _) | (true, None) => {
            return Ok(super::schema::DocumentPage {
                rows: vec![],
                next_cursor: None,
                total_estimate: 0,
            });
        }
        (true, Some(l)) => l.clone(),
    };
    drop(lock);

    local
        .query_documents(&filter, sort, page)
        .await
        .map_err(|e| e.to_string())
}

/// Tag-cloud facets for the Übersicht sidebar (Tier 2). Returns the
/// distinct tags present under `filter` (ignoring its own `tags`
/// selection) with per-tag document counts, sorted by count descending
/// and capped at `limit`. Empty `Vec` when the index is disabled or the
/// local backend isn't initialised yet — same silent-empty contract as
/// `index_query_documents`, since the sidebar polls this on every chip
/// change and during boot.
#[tauri::command]
pub async fn index_tag_facets(
    state: State<'_, AppState>,
    filter: super::schema::DocumentFilter,
    limit: usize,
) -> Result<Vec<super::schema::TagFacet>, String> {
    let lock = state.index.lock().await;
    let local = match (lock.config.enabled, lock.local.as_ref()) {
        (false, _) | (true, None) => return Ok(vec![]),
        (true, Some(l)) => l.clone(),
    };
    drop(lock);

    local
        .tag_facets(&filter, limit)
        .await
        .map_err(|e| e.to_string())
}

/// Cross-corpus deduplication by canonical URL.  Returns groups of ≥2
/// documents sharing the same `url` — e.g. the same article ingested via
/// a wallabag import and a manual folder.
#[tauri::command]
pub async fn index_url_duplicates(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> Result<Vec<super::schema::UrlDuplicateGroup>, String> {
    let lock = state.index.lock().await;
    let local = match (lock.config.enabled, lock.local.as_ref()) {
        (false, _) | (true, None) => return Ok(vec![]),
        (true, Some(l)) => l.clone(),
    };
    drop(lock);

    local
        .url_duplicates(limit.unwrap_or(200))
        .await
        .map_err(|e| e.to_string())
}

/// PLAN P9 step 4 — return the immediate subdirectories of `parent` with
/// their subtree doc counts. Used by the folder-tree pane in Übersicht.
///
/// `parent` is the `parent_dir` value to explore one level deeper.
/// Pass `""` (empty string) to enumerate top-level roots from all indexed rows.
/// `owner_id` is the same per-user filter applied everywhere else.
///
/// Returns an empty array when the index isn't ready or the parent has no
/// children — the UI treats both cases identically (no chevron / leaf node).
#[tauri::command]
pub async fn index_folder_children(
    state: State<'_, AppState>,
    parent: String,
    owner_id: Option<String>,
) -> Result<Vec<super::schema::FolderChild>, String> {
    let lock = state.index.lock().await;
    let local = match (lock.config.enabled, lock.local.as_ref()) {
        (false, _) | (true, None) => return Ok(vec![]),
        (true, Some(l)) => l.clone(),
    };
    drop(lock);

    local
        .folder_children(&parent, owner_id.as_deref())
        .await
        .map_err(|e| e.to_string())
}

// ── Ingest ────────────────────────────────────────────────────────────────────

/// Ingest progress event emitted as `index://ingest-progress`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct IngestProgress {
    pub filename: String,
    pub step: &'static str, // "extracting" | "embedding" | "writing" | "done" | "error"
    pub chunk_index: usize,
    pub chunk_total: usize,
    pub message: String,
}

/// Frontend sends camelCase (Tauri convention); rename so `fullText` ->
/// `full_text` etc.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentIngestInput {
    pub full_text: String,
    pub full_text_md: String,
    pub headings: Vec<String>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    pub filename: String,
    pub ext: String,
    pub language: String,
    pub location_uri: String,
    pub owner_id: String,
    pub source_hash: String,
    /// SHA-256 of the original local file bytes, captured before extraction.
    /// When present, this verified byte digest also becomes source_hash so
    /// content provenance stays independent of the document's location/ID.
    #[serde(default)]
    pub source_fingerprint: Option<String>,
    pub tags: Vec<String>,
    #[serde(default, flatten)]
    pub metadata: super::ingest_metadata::IngestMetadata,
    #[serde(default)]
    pub own_text: Option<String>,
    #[serde(default)]
    pub container_source: Option<crisp_index_protocol::ContainerSourceReceipt>,
    #[serde(default)]
    pub container_coverage: Option<crisp_index_protocol::ContainerCoverage>,
    #[serde(default)]
    pub members: Vec<super::container_ingest::MemberInput>,
}

fn raw_from_input(input: DocumentIngestInput) -> Result<RawDocument,String> {
    let container = match (input.container_source,input.container_coverage) {
        (Some(source),Some(coverage)) => {
            if input.own_text.is_none() { return Err("Container indexing requires the root's own text separately from its aggregate preview".into()); }
            Some(super::container_ingest::ContainerDocument::Root {
                source,coverage,members:input.members.into_iter().map(super::container_ingest::MemberInput::into_raw)
                    .collect::<anyhow::Result<Vec<_>>>().map_err(|error|error.to_string())?,
            })
        }
        (None,None) if input.members.is_empty() => None,
        _ => return Err("Container members require both a source fingerprint receipt and extraction coverage".into()),
    };
    Ok(RawDocument {
        full_text:input.own_text.unwrap_or(input.full_text),full_text_md:input.full_text_md,headings:input.headings,
        title:input.title,author:input.author,year:input.year,filename:input.filename,ext:input.ext,language:input.language,
        source_hash:input.source_hash,location_uri:input.location_uri,owner_id:input.owner_id,tags:input.tags,
        volume_id:input.metadata.volume_id,parent_dir:input.metadata.parent_dir,
        translated_text:input.metadata.text_translated,translated_to_lang:input.metadata.text_translated_lang,
        audio_duration_seconds:input.metadata.audio_duration_seconds,image_camera_make:input.metadata.image_camera_make,
        image_camera_model:input.metadata.image_camera_model,url:input.metadata.url,container,
        ..Default::default()
    })
}

fn source_receipt(input: &DocumentIngestInput) -> Result<Option<(std::path::PathBuf, String)>, String> {
    let Some(hash) = input.source_fingerprint.as_ref() else { return Ok(None); };
    if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("Source fingerprint must be a SHA-256 hex digest".into());
    }
    let path = if input.location_uri.starts_with("crisp+local://") {
        match super::location::FileLocation::from_uri(&input.location_uri).map_err(|e| e.to_string())? {
            super::location::FileLocation::Local { path, .. } => path,
            _ => return Err("Source verification requires a local file".into()),
        }
    } else if !input.location_uri.contains("://") {
        std::path::PathBuf::from(&input.location_uri)
    } else {
        return Err("Source fingerprints are supported only for local files".into());
    };
    if !path.is_absolute() { return Err("Source verification requires an absolute local path".into()); }
    Ok(Some((path, hash.to_ascii_lowercase())))
}

async fn fingerprint_local_source(path: &std::path::Path) -> Result<String, String> {
    let source = path.to_owned();
    tokio::task::spawn_blocking(move || super::ingest::hash_local_source(&source))
        .await.map_err(|e| format!("Source fingerprint worker failed: {e}"))?
        .map_err(|e| format!("Reading source {}: {e}", path.display()))
}

fn local_source_owner(location_uri: &str, requested: Option<String>) -> Result<String, String> {
    if let Some(owner) = requested {
        if owner.trim().is_empty() { return Err("Source owner cannot be empty".into()); }
        return Ok(owner);
    }
    if location_uri.starts_with("crisp+local://") {
        if let super::FileLocation::Local { user_id, .. } = super::FileLocation::from_uri(location_uri)
            .map_err(|e| e.to_string())? {
            return Ok(user_id.to_string());
        }
    }
    Ok("local".into())
}

async fn verify_remote_sources(sources: Vec<(std::path::PathBuf, String)>) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        for (path, expected) in sources {
            let actual = super::ingest::hash_local_source(&path)
                .map_err(|e| format!("Verifying source {} before upload: {e}", path.display()))?;
            if actual != expected {
                return Err(format!("Source changed before upload: {}. Retry this file.", path.display()));
            }
        }
        Ok(())
    }).await.map_err(|e| e.to_string())?
}

/// PLAN P7.4.2 — single-shot path-based ingest. Takes a filesystem
/// path, runs the per-filetype extractor (P7.4.1), computes the
/// source hash, builds a `RawDocument`, and feeds the existing
/// IngestPipeline. The frontend / CLI can call this in a loop to do
/// background ingest of a folder; full scheduler with rate-limiting +
/// progress persistence lands in 7.4.2b.
///
/// `owner_id` defaults to nil-UUID when not supplied — single-user
/// installs can ignore it; multi-user setups should always pass.
#[tauri::command]
pub async fn index_ingest_path(state: State<'_, AppState>, path: String, owner_id: Option<String>, title: Option<String>, author: Option<String>, year: Option<i32>, language: Option<String>) -> Result<IngestStats, String> {
    let log = crate::operation_log::OperationLog::start("index.ingest_path", serde_json::json!({"surface":"gui","files":1}));
    let result = index_ingest_path_inner(&log, state, path, owner_id, title, author, year, language).await;
    crate::index::finish_logged(log, result, "ingest_failed", |stats| serde_json::json!({"count": stats.chunk_count}))
}

async fn index_ingest_path_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    path: String,
    owner_id: Option<String>,
    title: Option<String>,
    author: Option<String>,
    year: Option<i32>,
    language: Option<String>) -> Result<IngestStats, String> {
    let p = std::path::PathBuf::from(&path);
    let owner = owner_id.unwrap_or_else(|| uuid::Uuid::nil().to_string());

    // Stream the fingerprint so a large source is not duplicated in memory.
    // The writer verifies it again after extraction and model work.
    log.step("hashing", serde_json::Value::Null);
    let source_hash = tokio::task::spawn_blocking({
        let p = p.clone();
        move || super::ingest::hash_local_source(&p)
    })
    .await
    .map_err(|e| format!("read join: {e}"))?
    .map_err(|e| format!("reading {}: {e}", p.display()))?;

    // Run the dispatcher off the runtime — pdf_extract is sync and CPU-
    // heavy, the others are quick but still blocking I/O.
    log.step("extracting", serde_json::Value::Null);
    let extract_opts = state.bg_ingest.lock().await.ocr_options();
    let extracted = tokio::task::spawn_blocking({
        let p = p.clone();
        move || crate::extractors::extract_text_from_path_with_opts(&p, extract_opts)
    })
    .await
    .map_err(|e| format!("extract join: {e}"))?
    .map_err(|e| format!("extracting {}: {e}", p.display()))?;

    // Build the location URI in the canonical `crisp+local://` shape.
    // `Uuid::nil()` for machine_id is the placeholder for single-machine
    // setups; a multi-machine deployment would feed a real machine UUID.
    let loc = super::location::FileLocation::Local {
        user_id: uuid::Uuid::parse_str(&owner).unwrap_or_else(|_| uuid::Uuid::nil()),
        machine_id: uuid::Uuid::nil(),
        path: p.clone(),
    };
    let location_uri = loc.to_uri();

    let filename = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();

    // Stat once for mtime (P7.4.3 skip-check) and file size (P9 UX: Übersicht size column).
    let p_meta = std::fs::metadata(&p).ok();
    let raw = RawDocument {
                container: crate::index::container_extract::from_extraction(&extracted).map_err(|error|error.to_string())?,
        full_text: crate::index::container_extract::indexed_text(&extracted).to_owned(),
        full_text_md: String::new(),
        headings: extracted.headings,
        title,
        author,
        year,
        filename,
        ext: extracted.ext,
        language: language.unwrap_or_default(),
        source_hash,
        location_uri,
        owner_id: owner,
        tags: extracted.tags,
        mtime_unix: p_meta.as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        images_indexed: false,
        file_size: p_meta.map(|m| m.len() as i64),
        volume_id: crate::volume::volume_id_for_path(&p),
        parent_dir: p.parent().and_then(|d| d.to_str()).map(|s| s.to_owned()),
        translated_text: extracted.translated_text,
        translated_to_lang: extracted.translated_to_lang,
        // P13.6 Step 7 — audio L2 from the symphonia probe inside
        // extractors::audio::extract.  None for non-audio extractors.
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
    };

    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }
    let pipeline = lock
        .pipeline
        .clone()
        .ok_or("No local ingest pipeline (remote backend?)")?;
    drop(lock);

    log.step("writing", serde_json::Value::Null);
    pipeline
        .ingest_verified_document(raw, p)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn index_ingest_document(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    input: DocumentIngestInput,
) -> Result<IngestStats, String> {
    // One document uses the same atomic complete-document path as a batch.
    // Remote writes must not expose successive partial chunk generations.
    index_ingest_batch(app, state, vec![input]).await
}

// ── Batched L3 ingest (PLAN P11 step 1) ───────────────────────────────────

/// PLAN P11 step 1 -- bulk-ingest N already-extracted documents in one
/// shot. Same per-doc inputs as `index_ingest_document`; the saving
/// is server-side (one Arrow record-batch per ~64*4 chunks instead of
/// one per doc, one Tantivy commit instead of one per doc -- Tantivy
/// commits do segment merges so they're the dominant cost when doc
/// count is high).
///
/// Foreground use case: the producer/consumer pipeline accumulates
/// up to N freshly-embedded documents and flushes them through this
/// command in one call instead of N. Programmatic use case
/// (P12 step 13): the cb-manifest L1 import dispatches one batch
/// per HARD_BATCH chunks of cloud-backup file_manifest rows.
///
/// The local backend commits complete documents through the paired index
/// journal. The remote backend submits one durable `IngestBatch`, verifies
/// original-file fingerprints before upload, and waits for its terminal state.
#[tauri::command]
pub async fn index_ingest_batch(app: tauri::AppHandle, state: State<'_, AppState>, inputs: Vec<DocumentIngestInput>) -> Result<IngestStats, String> {
    let log = crate::operation_log::OperationLog::start("index.ingest_batch", serde_json::json!({"surface":"gui","files":inputs.len()}));
    let result = index_ingest_batch_inner(&log, app, state, inputs).await;
    crate::index::finish_logged(log, result, "ingest_failed", |stats| serde_json::json!({"count": stats.chunk_count}))
}

async fn index_ingest_batch_inner(log: &crate::operation_log::OperationLog, app: tauri::AppHandle,
    state: State<'_, AppState>,
    mut inputs: Vec<DocumentIngestInput>) -> Result<IngestStats, String> {
    if inputs.is_empty() {
        return Ok(IngestStats { chunk_count: 0, embed_time_ms: 0, write_time_ms: 0, doc_ids: Vec::new() });
    }
    if inputs.iter().any(|input| input.own_text.as_deref().unwrap_or(&input.full_text).trim().is_empty() && input.container_source.is_none()) {
        return Err("No searchable text was extracted. Retry extraction or use metadata indexing.".into());
    }
    let sources: Vec<_> = inputs.iter().map(source_receipt)
        .collect::<Result<Vec<_>, _>>()?.into_iter().flatten().collect();
    for input in &mut inputs {
        input.metadata.validate().map_err(|error| error.to_string())?;
        if let Some(fingerprint) = &input.source_fingerprint {
            input.source_hash = fingerprint.to_ascii_lowercase();
        }
    }
    // Enrich real host paths outside the async executor. These source volume
    // IDs are retained remotely as provenance, never treated as server mount
    // liveness. Explicit extractor metadata stays authoritative.
    inputs = tokio::task::spawn_blocking(move || {
        for input in &mut inputs {
            let path = if input.location_uri.starts_with("crisp+local://") {
                match super::location::FileLocation::from_uri(&input.location_uri) {
                    Ok(super::location::FileLocation::Local { path, .. }) => Some(path),
                    _ => None,
                }
            } else if !input.location_uri.contains("://") {
                Some(std::path::PathBuf::from(&input.location_uri))
            } else { None };
            if let Some(path) = path.filter(|path| path.is_absolute()) {
                if input.metadata.parent_dir.is_none() {
                    input.metadata.parent_dir = path.parent().map(|parent| parent.to_string_lossy().into_owned());
                }
                if input.metadata.volume_id.is_none() {
                    input.metadata.volume_id = crate::volume::volume_id_for_path(&path);
                }
            }
            if input.metadata.url.is_none() && (input.location_uri.starts_with("https://") || input.location_uri.starts_with("http://")) {
                input.metadata.url = Some(input.location_uri.clone());
            }
        }
        inputs
    }).await.map_err(|error| format!("Reading source metadata: {error}"))?;
    // Derived paths and URLs obey the same limits as extractor-supplied values.
    for input in &inputs {
        input.metadata.validate().map_err(|error| error.to_string())?;
    }
    let progress_filename = if inputs.len() == 1 { inputs[0].filename.clone() }
        else { format!("(batch of {})", inputs.len()) };
    let total = inputs.len();
    let mut raws = inputs.into_iter().map(raw_from_input).collect::<Result<Vec<_>,_>>()?;

    let lock = state.index.lock().await;

    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }

    let pipeline = lock.pipeline.clone();
    drop(lock);

    if let Some(pipeline) = pipeline {
        use tauri::Emitter;

        macro_rules! emit_batch {
            ($step:expr, $msg:expr) => {
                let _ = app.emit(
                    "index://ingest-progress",
                    IngestProgress {
                        filename: progress_filename.clone(),
                        step: $step,
                        chunk_index: 0,
                        chunk_total: 0,
                        message: $msg.to_owned(),
                    },
                );
            };
        }

        log.step("embedding", serde_json::json!({"backend": "local"}));
        emit_batch!("embedding", "Embedding & writing batch …");

        let result = pipeline
            .ingest_documents_batch_verified(raws, sources)
            .await
            .map_err(|e| e.to_string())?;

        emit_batch!(
            "done",
            format!(
                "Done: {} docs / {} chunks, embed {} ms, write {} ms",
                total, result.chunk_count, result.embed_time_ms, result.write_time_ms
            )
        );

        return Ok(result);
    }

    // ── Remote path: chunk + embed locally, enqueue one HTTP batch, poll ───
    let lock = state.index.lock().await;
    let config = lock.config.clone();
    let embedder = lock.embedder.clone();
    drop(lock);

    use tauri::Emitter;
    macro_rules! emit_batch_remote {
        ($step:expr, $msg:expr) => {
            let _ = app.emit(
                "index://ingest-progress",
                IngestProgress {
                    filename: progress_filename.clone(),
                    step: $step,
                    chunk_index: 0,
                    chunk_total: 0,
                    message: $msg.to_owned(),
                },
            );
        };
    }

    let server_embeds = embedder.is_none();
    emit_batch_remote!(
        "embedding",
        if server_embeds {
            "Preparing remote batch (server-side embedding) …"
        } else {
            "Embedding remote batch …"
        }
    );
    log.step("embedding", serde_json::json!({"backend": "remote"}));
    let embed_start = std::time::Instant::now();
    let mut chunks: Vec<RemoteIngestChunk> = Vec::new();

    let grouped_container_upload=raws.iter().any(|raw|raw.container.is_some());
    super::container_ingest::expand_roots(&mut raws).map_err(|error|error.to_string())?;
    for raw in raws {
        let doc_id = super::ingest::doc_id_for(&raw);
        let cfg = super::ingest::IngestConfig::default();
        let mut text_chunks = super::embedder::chunk_text(
            &raw.full_text,
            cfg.chunk_max_words,
            cfg.chunk_stride,
            &[],
        );
        if text_chunks.is_empty() && raw.container.is_some() {
            text_chunks.push(super::embedder::TextChunk { text:String::new(),start_char:0,end_char:0,chunk_index:0 });
        }
        let dense = if let Some(ref embedder) = embedder.as_ref().filter(|_|!raw.full_text.trim().is_empty()) {
            let texts: Vec<String> = text_chunks.iter().map(|c| c.text.clone()).collect();
            Some({
                use super::embedder::EmbedRole;
                let mut emb = embedder.lock().await;
                emb.embed_dense(texts, EmbedRole::Passage)
                    .map_err(|e| e.to_string())?
            })
        } else {
            None
        };
        let (container_member,container_source,container_coverage)=match &raw.container {
            Some(super::container_ingest::ContainerDocument::Root {source,coverage,..})=>(None,Some(source.clone()),Some(coverage.clone())),
            Some(super::container_ingest::ContainerDocument::Member {locator,coverage})=>(Some(locator.clone()),None,coverage.clone()),
            None=>(None,None,None),
        };
        for (i, tc) in text_chunks.iter().enumerate() {
            chunks.push(RemoteIngestChunk {
                doc_id: doc_id.clone(),
                source_identity_version: container_member.is_none().then_some(1),
                chunk_index: tc.chunk_index,
                chunk_total: Some(i32::try_from(text_chunks.len()).map_err(|_| "Too many document chunks")?),
                chunk_start_char: Some(i32::try_from(tc.start_char).map_err(|_| "Document offset exceeds supported range")?),
                chunk_end_char: Some(i32::try_from(tc.end_char).map_err(|_| "Document offset exceeds supported range")?),
                full_text: tc.text.clone(),
                full_text_md: if i == 0 {
                    Some(raw.full_text_md.clone())
                } else {
                    None
                },
                headings: if i == 0 {
                    Some(raw.headings.clone())
                } else {
                    None
                },
                embedding: dense
                    .as_ref()
                    .and_then(|d| d.vectors.get(i).cloned())
                    .unwrap_or_default(),
                title: raw.title.clone(),
                author: raw.author.clone(),
                year: raw.year,
                filename: raw.filename.clone(),
                ext: raw.ext.clone(),
                language: raw.language.clone(),
                location_uri: raw.location_uri.clone(),
                owner_id: raw.owner_id.clone(),
                source_hash: raw.source_hash.clone(),
                tags: raw.tags.clone(),
                parent_dir: raw.parent_dir.clone(),
                volume_id: raw.volume_id.clone(),
                url: raw.url.clone(),
                text_translated: if tc.chunk_index == 0 { raw.translated_text.clone() } else { None },
                text_translated_lang: if tc.chunk_index == 0 { raw.translated_to_lang.clone() } else { None },
                audio_duration_seconds: raw.audio_duration_seconds,
                image_camera_make: raw.image_camera_make.clone(),
                image_camera_model: raw.image_camera_model.clone(),
                doc_status: None,
                container_member:container_member.clone(),container_source:container_source.clone(),container_coverage:container_coverage.clone(),
            });
        }
    }
    let embed_time_ms = embed_start.elapsed().as_millis() as u64;

    log.step("uploading", serde_json::Value::Null);
    emit_batch_remote!("writing", "Queueing remote batch …");
    let write_start = std::time::Instant::now();
    let proxy = crate::sync::tauri_commands::proxy_config_for_app_state(&state).await?;
    let remote = super::remote_client::RemoteClient::new_with_proxy(
        config.remote_url.clone().ok_or("remote_url missing for remote backend")?,
        config.remote_api_key.clone().unwrap_or_default(),
        &proxy,
    )
    .map_err(|e| e.to_string())?;
    let batch = RemoteIngestBatch { chunks,container_group_version:grouped_container_upload.then_some(crisp_index_protocol::CONTAINER_MEMBERS_VERSION) };
    verify_remote_sources(sources).await?;
    let accepted = remote.ingest_batch(&batch).await.map_err(|e| e.to_string())?;
    log.step("remote_queued", serde_json::json!({"pending": accepted.queue_depth}));
    {
        let mut lock = state.index.lock().await;
        lock.remote_queue_depth = accepted.queue_depth;
    }
    emit_batch_remote!(
        "writing",
        format!(
            "Remote batch queued: {} chunks, server queue depth {}",
            accepted.chunk_count, accepted.queue_depth
        )
    );

    // Poll task status with adaptive backoff: 500 ms for the first 4 polls
    // (≤ 2 s), 2 s for the next 4 polls (≤ 10 s), 5 s thereafter.
    let status = {
        let mut poll_count: u32 = 0;
        loop {
            let status = remote
                .task_status(&accepted.task_id)
                .await
                .map_err(|e| e.to_string())?;
            {
                let mut lock = state.index.lock().await;
                lock.remote_queue_depth = status.queue_depth;
            }

            let msg = match status.state.as_str() {
                "queued" => format!(
                    "Remote task queued: {} / {} chunks complete, server queue depth {}",
                    status.completed_chunks, status.total_chunks, status.queue_depth
                ),
                "processing" => format!(
                    "Remote task processing: {} / {} chunks complete, server queue depth {}",
                    status.completed_chunks, status.total_chunks, status.queue_depth
                ),
                "done" => format!(
                    "Remote task complete: {} / {} chunks, remaining queue depth {}",
                    status.completed_chunks, status.total_chunks, status.queue_depth
                ),
                "failed" => status
                    .error
                    .clone()
                    .unwrap_or_else(|| format!("remote task {} failed", accepted.task_id)),
                other => format!("Remote task state: {other}"),
            };
            let _ = app.emit(
                "index://ingest-progress",
                IngestProgress {
                    filename: progress_filename.clone(),
                    step: if status.state == "done" {
                        "done"
                    } else if status.state == "failed" {
                        "error"
                    } else {
                        "writing"
                    },
                    chunk_index: status.completed_chunks,
                    chunk_total: status.total_chunks,
                    message: msg,
                },
            );

            match status.state.as_str() {
                "queued" | "processing" => {
                    let delay_ms = if poll_count < 4 { 500 } else if poll_count < 8 { 2_000 } else { 5_000 };
                    poll_count += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(delay_ms)).await;
                }
                "done" => break status,
                "failed" => {
                    log.fail("remote_task_failed");
                    let mut lock = state.index.lock().await;
                    lock.remote_queue_depth = status.queue_depth;
                    return Err(status
                        .error
                        .unwrap_or_else(|| format!("remote task {} failed", accepted.task_id)));
                }
                other => return Err(format!("unknown remote task state: {other}")),
            }
        }
    };
    let write_time_ms = write_start.elapsed().as_millis() as u64;

    emit_batch_remote!(
        "done",
        format!(
            "Done: {} docs / {} chunks, embed {} ms, remote queue depth {}",
            total, status.completed_chunks, embed_time_ms, status.queue_depth
        )
    );

    Ok(IngestStats {
        chunk_count: status.completed_chunks,
        embed_time_ms,
        write_time_ms,
        // Older servers do not report their legacy occurrence-ID resolution.
        // Never claim that a generated request ID is the committed server ID.
        doc_ids: Vec::new(),
    })
}

// ── Level-1 (filesystem-only) ingest ──────────────────────────────────────────

/// Quick metadata-only ingest: writes one filesystem-info row per file.
/// No text extraction, no embedding. Use this to bootstrap a catalog
/// before deciding which files to deep-index.
#[tauri::command]
pub async fn index_ingest_l1(state: State<'_, AppState>, files: Vec<L1FileEntry>) -> Result<IngestStats, String> {
    let log = crate::operation_log::OperationLog::start("index.ingest_l1", serde_json::json!({"surface":"gui","files":files.len()}));
    let result = index_ingest_l1_inner(state, files).await;
    crate::index::finish_logged(log, result, "ingest_failed", |stats| serde_json::json!({"count": stats.chunk_count}))
}

async fn index_ingest_l1_inner(state: State<'_, AppState>,
    files: Vec<L1FileEntry>) -> Result<IngestStats, String> {
    let lock = state.index.lock().await;

    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }

    let pipeline = lock
        .pipeline
        .clone()
        .ok_or("L1 ingest requires the local backend; remote not yet wired")?;
    drop(lock);

    pipeline
        .ingest_l1(&files)
        .await
        .map_err(|e| e.to_string())
}

// ── Level-2 promotion ─────────────────────────────────────────────────────────

/// Per-doc result of an L2 promotion.
#[derive(Debug, Clone, serde::Serialize)]
pub struct L2PromoteResult {
    pub doc_id: String,
    /// True if any field was updated.
    pub updated: bool,
    /// Title / author / year that ended up in the row (post-merge).
    pub title: Option<String>,
    pub author: Option<String>,
    pub year: Option<i32>,
    /// Filled with a human-readable cause when the file couldn't be read.
    pub error: Option<String>,
}

/// Read embedded metadata (PDF Info dict, DOCX core.xml, EPUB OPF) for each
/// `doc_id`, write the discovered Title / Author / Year fields back to the
/// row, and promote `metadata_json.level` to at least 2.
#[tauri::command]
pub async fn index_promote_l2(state: State<'_, AppState>, doc_ids: Vec<String>, source_paths: Option<Vec<String>>) -> Result<Vec<L2PromoteResult>, String> {
    let log = crate::operation_log::OperationLog::start("index.promote_l2", serde_json::json!({"surface":"gui","items":doc_ids.len()}));
    let result = index_promote_l2_inner(state, doc_ids, source_paths).await;
    crate::index::finish_logged(log, result, "promote_failed", |rows| serde_json::json!({"completed": rows.iter().filter(|row| row.updated).count(), "failed": rows.iter().filter(|row| row.error.is_some()).count(), "partial": rows.iter().any(|row| row.error.is_some())}))
}

async fn index_promote_l2_inner(state: State<'_, AppState>,
    doc_ids: Vec<String>,
    source_paths: Option<Vec<String>>) -> Result<Vec<L2PromoteResult>, String> {
    use super::l2_metadata;

    if source_paths.as_ref().is_some_and(|paths| paths.len() != doc_ids.len()) {
        return Err("Source paths must align with document IDs".into());
    }

    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled".to_owned());
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("L2 promotion requires the local backend")?
        .clone();
    let fts = lock.fts.clone().ok_or("Full-text index not ready")?;
    drop(lock);

    let mut out = Vec::with_capacity(doc_ids.len());
    for (position, requested_doc_id) in doc_ids.into_iter().enumerate() {
        // Look up the row to find location_uri + existing metadata_json.
        let read_guard = local.read_guard(&fts).await.map_err(|e| e.to_string())?;
        let mut row = local
            .fetch_document_summary(&requested_doc_id)
            .await
            .map_err(|e| e.to_string())?;
        if row.is_none() {
            if let Some(path) = source_paths.as_ref().and_then(|paths| paths.get(position)) {
                row = local.fetch_document_summary_for_uri(path, "local")
                    .await.map_err(|e| e.to_string())?;
            }
        }
        drop(read_guard);
        let row = match row {
            Some(r) => r,
            None => {
                out.push(L2PromoteResult {
                    doc_id: requested_doc_id,
                    updated: false,
                    title: None,
                    author: None,
                    year: None,
                    error: Some("doc_id not found".into()),
                });
                continue;
            }
        };
        let doc_id = row.doc_id.clone();

        // Resolve location_uri to a path. Strip our `crisp+local://…/` prefix.
        let path_str = if row.location_uri.starts_with("crisp+local://") {
            let after = &row.location_uri["crisp+local://".len()..];
            let slash = after.find('/').map(|i| i + 1).unwrap_or(0);
            after[slash.saturating_sub(1)..].to_string()
        } else {
            row.location_uri.clone()
        };
        let path = std::path::PathBuf::from(&path_str);
        if !path.exists() {
            out.push(L2PromoteResult {
                doc_id,
                updated: false,
                title: row.title,
                author: row.author,
                year: row.year,
                error: Some(format!("file missing: {}", path.display())),
            });
            continue;
        }

        let meta = l2_metadata::read(&path);

        // Send only newly extracted keys. The paired writer merges against
        // the current generation and keeps its level monotonic under its lease.
        // A copied read-time snapshot could overwrite newer review evidence.
        let mut merged = serde_json::Map::new();
        merged.insert("level".to_owned(), serde_json::Value::from(2));
        if let Some(pc) = meta.page_count {
            merged.insert("page_count".to_owned(), serde_json::Value::from(pc));
        }
        for (k, v) in meta.extra.iter() {
            merged.insert(k.clone(), v.clone());
        }
        let merged_str = serde_json::to_string(&merged).unwrap_or_else(|_| "{}".to_owned());

        // Only patch fields the row didn't already have — never clobber.
        let title_to_set = match (row.title.as_ref(), meta.title.as_ref()) {
            (None, Some(t)) if !t.trim().is_empty() => Some(t.as_str()),
            _ => None,
        };
        let author_to_set = match (row.author.as_ref(), meta.author.as_ref()) {
            (None, Some(a)) if !a.trim().is_empty() => Some(a.as_str()),
            _ => None,
        };
        let year_to_set = match (row.year, meta.year) {
            (None, Some(y)) => Some(y),
            _ => None,
        };
        let lang_to_set = match (row.language.as_ref(), meta.language.as_ref()) {
            (None, Some(l)) if !l.trim().is_empty() => Some(l.as_str()),
            _ => None,
        };

        let updated = title_to_set.is_some()
            || author_to_set.is_some()
            || year_to_set.is_some()
            || lang_to_set.is_some()
            || meta.page_count.is_some();

        if let Err(e) = local
            .update_l2_fields(
                &doc_id,
                title_to_set,
                author_to_set,
                year_to_set,
                lang_to_set,
                meta.page_count,
                Some(&merged_str),
            )
            .await
        {
            out.push(L2PromoteResult {
                doc_id,
                updated: false,
                title: row.title,
                author: row.author,
                year: row.year,
                error: Some(format!("update failed: {e:#}")),
            });
            continue;
        }

        out.push(L2PromoteResult {
            doc_id,
            updated,
            title: title_to_set.map(|s| s.to_owned()).or(row.title),
            author: author_to_set.map(|s| s.to_owned()).or(row.author),
            year: year_to_set.or(row.year),
            error: None,
        });
    }

    Ok(out)
}

// ── CAF (Catfish/Cathy file index) import / export ───────────────────────────

#[derive(Debug, Clone, serde::Serialize)]
pub struct CafImportResult {
    pub ingested: usize,
    pub skipped: usize,
    pub errors: usize,
    /// Volume label / serial / scan date carried over from the .caf header,
    /// surfaced so the UI can show what catalog the user just imported.
    pub volume_label: String,
    pub volume_serial: u32,
    pub volume_date: u32,
}

/// Read a `.caf` file produced by Cathy / Catfish (or a previous
/// CrispSorter session) and ingest each entry as a Level-1 row in the
/// active LanceDB catalog. The on-disk paths in the .caf are preserved
/// in `location_uri` so promotion to L2 / L3 later still works when the
/// drive is mounted.
#[tauri::command]
pub async fn index_import_caf(state: State<'_, AppState>, path: String) -> Result<CafImportResult, String> {
    let log = crate::operation_log::OperationLog::start("index.import_caf", serde_json::json!({"surface":"gui"}));
    let result = index_import_caf_inner(&log, state, path).await;
    crate::index::finish_logged(log, result, "import_failed", |report| serde_json::json!({"completed": report.ingested, "failed": report.errors, "total": report.ingested + report.skipped + report.errors, "partial": report.errors > 0}))
}

async fn index_import_caf_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    path: String) -> Result<CafImportResult, String> {
    use crate::catalog::caf;
    use std::path::PathBuf;

    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }
    let pipeline = lock
        .pipeline
        .clone()
        .ok_or("Local index pipeline not available — switch to Local backend")?;
    drop(lock);

    let caf_path = PathBuf::from(&path);
    log.step("reading", serde_json::Value::Null);
    let idx = caf::read_file(&caf_path).map_err(|e| format!("read {}: {e}", caf_path.display()))?;
    let total = idx.all_files.len();
    log.step("writing", serde_json::json!({"total": total}));

    let now_ms: i64 = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64;

    // Try to resolve the volume UUID for the scan root. Succeeds when the
    // drive is currently mounted (the root_path exists); returns None when
    // cataloging an offline archive — callers must supply the UUID via the
    // stored `RegisteredCatalog.volumeId` if they want volume-filter to work.
    let caf_volume_id = crate::volume::volume_id_for_path(&idx.root_path);

    // Convert each FileEntry into an L1 row. doc_id is sha256 of the
    // absolute path so subsequent imports of the same .caf are idempotent
    // (same id => updates the row instead of duplicating).
    let mut entries = Vec::with_capacity(total);
    for f in &idx.all_files {
        let abs = f.path.to_string_lossy().to_string();
        let parent = f
            .path
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let filename = f
            .path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| abs.clone());
        let ext = f
            .path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        let doc_id = format!("{:x}", sha2_path(&abs));

        entries.push(super::ingest::L1FileEntry {
            doc_id: doc_id.clone(),
            source_hash: doc_id,
            location_uri: format!("crisp+local://caf-import{}/{}", idx.header.serial, abs),
            owner_id: "local".to_string(),
            filename,
            ext,
            parent_dir: parent,
            size: f.size as i64,
            mtime_ms: (f.mtime as i64) * 1000,
            ctime_ms: (f.mtime as i64) * 1000,
            volume_id: caf_volume_id.clone(),
        });
    }

    let mut ingested = 0usize;
    let mut errors = 0usize;
    // Process in batches to keep LanceDB writes manageable on huge catalogs.
    for chunk in entries.chunks(500) {
        match pipeline.ingest_l1(chunk).await {
            Ok(stats) => ingested += stats.chunk_count,
            Err(_) => {
                errors += chunk.len();
                log.warn("batch_failed", serde_json::json!({"files": chunk.len()}));
            }
        }
    }

    let _ = now_ms; // (timestamp lives inside ingest_l1 already)

    Ok(CafImportResult {
        ingested,
        skipped: total - ingested - errors,
        errors,
        volume_label: idx.header.label.clone(),
        volume_serial: idx.header.serial,
        volume_date: idx.header.date,
    })
}

/// Write the catalog's L1+ rows out as a `.caf` file readable by
/// Catfish / Cathy and any other CrispSorter installation.
///
/// Export a volume slice (or full snapshot) as a portable `.cidx` archive.
///
/// `dest_path` — directory path for the output (created if absent). Conventionally
///   ends in `.cidx`, e.g. `/Volumes/MyDrive/MyDrive.cidx`.
/// `volume_id` — if set, only rows for that volume are exported.
/// `include_embeddings` — include the vector column (large; off by default).
///
/// Returns the number of rows exported.
#[tauri::command]
pub async fn index_export_cidx(state: State<'_, AppState>, dest_path: String, volume_id: Option<String>, include_embeddings: Option<bool>, include_fts: Option<bool>) -> Result<usize, String> {
    let log = crate::operation_log::OperationLog::start("index.export_cidx", serde_json::json!({"surface":"gui"}));
    let result = index_export_cidx_inner(state, dest_path, volume_id, include_embeddings, include_fts).await;
    crate::index::finish_logged(log, result, "export_failed", |rows| serde_json::json!({"rows": rows}))
}

async fn index_export_cidx_inner(state: State<'_, AppState>,
    dest_path: String,
    volume_id: Option<String>,
    include_embeddings: Option<bool>,
    include_fts: Option<bool>) -> Result<usize, String> {
    let local = state.index.lock().await.local.clone()
        .ok_or("Local index not initialised")?;
    let dest = std::path::PathBuf::from(&dest_path);
    local
        .export_cidx(
            &dest,
            volume_id.as_deref(),
            include_embeddings.unwrap_or(false),
            include_fts.unwrap_or(false),
        )
        .await
        .map_err(|e| e.to_string())
}

/// Open a `.cidx` archive for read-only search. Returns basic stats.
#[tauri::command]
pub async fn index_open_cidx(
    _state: State<'_, AppState>,
    cidx_path: String,
) -> Result<serde_json::Value, String> {
    let path = std::path::PathBuf::from(&cidx_path);
    let idx = crate::index::LocalIndex::open_cidx(&path)
        .await
        .map_err(|e| e.to_string())?;
    let chunks = idx.count().await.map_err(|e| e.to_string())?;
    let docs = idx.count_docs().await.map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "path": cidx_path, "docs": docs, "chunks": chunks }))
}

/// `doc_ids` (optional) limits the export to those ids; otherwise every
/// row in the active catalog is written.
#[tauri::command]
pub async fn index_export_caf(state: State<'_, AppState>, path: String, doc_ids: Option<Vec<String>>) -> Result<usize, String> {
    let log = crate::operation_log::OperationLog::start("index.export_caf", serde_json::json!({"surface":"gui"}));
    let result = index_export_caf_inner(state, path, doc_ids).await;
    crate::index::finish_logged(log, result, "export_failed", |files| serde_json::json!({"files": files}))
}

async fn index_export_caf_inner(state: State<'_, AppState>,
    path: String,
    doc_ids: Option<Vec<String>>) -> Result<usize, String> {
    use crate::catalog::caf;
    use crate::catalog::index::{FileEntry, FileIndex, VolumeHeader};
    use std::path::PathBuf;

    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled".to_owned());
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("Local backend required")?
        .clone();
    drop(lock);

    let rows = local
        .list_documents(usize::MAX)
        .await
        .map_err(|e| e.to_string())?;
    let filtered: Vec<_> = match doc_ids {
        Some(ref ids) => rows
            .into_iter()
            .filter(|r| ids.contains(&r.doc_id))
            .collect(),
        None => rows,
    };

    // Pick a sensible root: the longest common ancestor of all paths.
    // Fall back to `/` when paths don't share a prefix.
    let paths: Vec<PathBuf> = filtered
        .iter()
        .map(|r| {
            let uri = &r.location_uri;
            let p = if uri.starts_with("crisp+local://") {
                let after = &uri["crisp+local://".len()..];
                let slash = after.find('/').map(|i| i + 1).unwrap_or(0);
                after[slash.saturating_sub(1)..].to_string()
            } else {
                uri.clone()
            };
            PathBuf::from(p)
        })
        .collect();
    let root = common_path_prefix(&paths).unwrap_or_else(|| PathBuf::from("/"));
    let is_windows_path = paths
        .iter()
        .next()
        .map(|p| p.to_string_lossy().contains('\\') || p.to_string_lossy().chars().nth(1) == Some(':'))
        .unwrap_or(false);

    let mut idx = FileIndex::new(root.clone(), is_windows_path);
    idx.header = VolumeHeader {
        label: "CrispSorter".to_string(),
        alias: "CrispSorter".to_string(),
        serial: 0,
        comment: format!("Exported from CrispSorter ({} rows)", filtered.len()),
        freesize: 0.0,
        archive: 0,
        date: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as u32,
    };

    // Pull file size + mtime out of metadata_json.fs_size / fs_mtime; fall
    // back to 0 when an L1 row never had them.
    for (path, row) in paths.iter().zip(filtered.iter()) {
        let (size, mtime) = parse_l1_meta(&row.metadata_json);
        idx.add(FileEntry::new(path.clone(), size, mtime));
    }

    let out = PathBuf::from(&path);
    caf::write_file(&out, &idx, idx.header.date)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    Ok(idx.all_files.len())
}

/// SHA-256 over a path string, hex-encoded — gives us a deterministic
/// `doc_id` so re-importing the same .caf doesn't duplicate rows.
fn sha2_path(path: &str) -> impl std::fmt::LowerHex {
    use std::hash::{Hash, Hasher};
    // We don't pull `sha2`; a SipHash digest is deterministic enough for
    // doc-id uniqueness and avoids adding a dep just for this.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    path.hash(&mut h);
    HashHex(h.finish())
}

struct HashHex(u64);
impl std::fmt::LowerHex for HashHex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:016x}", self.0)
    }
}

fn common_path_prefix(paths: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
    let first = paths.first()?;
    let comps: Vec<_> = first.components().collect();
    let mut shared = comps.len();
    for p in paths.iter().skip(1) {
        let pc: Vec<_> = p.components().collect();
        let n = comps
            .iter()
            .zip(pc.iter())
            .take_while(|(a, b)| a == b)
            .count();
        shared = shared.min(n);
        if shared == 0 {
            break;
        }
    }
    if shared == 0 {
        None
    } else {
        Some(comps[..shared].iter().collect())
    }
}

fn parse_l1_meta(meta_json: &Option<String>) -> (u64, u32) {
    let Some(s) = meta_json else { return (0, 0); };
    let Ok(v): Result<serde_json::Value, _> = serde_json::from_str(s) else {
        return (0, 0);
    };
    let size = v.get("fs_size").and_then(|x| x.as_i64()).unwrap_or(0).max(0) as u64;
    let mtime_ms = v.get("fs_mtime").and_then(|x| x.as_i64()).unwrap_or(0).max(0);
    (size, (mtime_ms / 1000) as u32)
}

// ── Document delete ───────────────────────────────────────────────────────────

/// P13.6 Step 8 — promote an L1/L2 audio row to L3 (full
/// transcription).  Looks up the row's host path from the
/// `location_uri`, runs the full audio extractor (decode +
/// transcribe + symphonia probe) with `ingest_audio_level=l3`
/// regardless of the IndexConfig setting, then re-ingests through
/// the standard pipeline, which prepares the fresh transcript and embeddings
/// before atomically replacing the old chunks and repairing the text index.
///
/// Used by the "Transcribe" search-result action that surfaces
/// on L1/L2 audio rows in the frontend.  Returns the
/// `IngestStats` for the new ingest so the UI can show progress.
///
/// Errors when:
/// - the `crispasr` cargo feature is off (audio extractor stub);
/// - `location_uri` doesn't map to a local path (e.g. cloud
///   drive without a manifest);
/// - the file isn't actually present on disk;
/// - the audio decoder rejects the file.
#[tauri::command]
pub async fn index_audio_promote_l3(state: State<'_, AppState>, location_uri: String, owner_id: Option<String>) -> Result<IngestStats, String> {
    let log = crate::operation_log::OperationLog::start("index.audio_promote_l3", serde_json::json!({"surface":"gui","files":1}));
    let result = index_audio_promote_l3_inner(&log, state, location_uri, owner_id).await;
    crate::index::finish_logged(log, result, "promote_failed", |stats| serde_json::json!({"count": stats.chunk_count}))
}

async fn index_audio_promote_l3_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    location_uri: String,
    owner_id: Option<String>) -> Result<IngestStats, String> {
    let owner_id = local_source_owner(&location_uri, owner_id)?;
    // Map URI → local path via the existing helper.  Reusing the
    // images-side helper keeps the URI grammar identical across
    // surfaces (crisp+local:// / file:// / bare absolute path).
    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| {
            format!(
                "location_uri does not map to a local path: {location_uri} \
                 (cloud-drive promotes need to first download the file)"
            )
        })?;
    if !path.exists() {
        return Err(format!(
            "file not present on disk: {} \
             (the original may have been moved or deleted since indexing)",
            path.display()
        ));
    }

    log.step("hashing", serde_json::Value::Null);
    let source_hash = fingerprint_local_source(&path).await?;

    // Run the audio extractor with explicit L3 — overrides the
    // IndexConfig.ingest_audio_level setting because the whole
    // point of "promote" is to transcribe regardless of the
    // default-level setting.  audio_extraction_enabled is also
    // ignored: the user explicitly asked for this row, so the
    // master switch doesn't gate it.
    log.step("extracting", serde_json::Value::Null);
    let extracted = {
        let p = path.clone();
        tokio::task::spawn_blocking(move || crate::extractors::audio::extract(&p))
            .await
            .map_err(|e| format!("audio extract join error: {e}"))?
            .map_err(|e| format!("{e:#}"))?
    };

    // Prepare the replacement before taking the writer lease. The writer
    // verifies the same source bytes again before changing either index.
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }
    let pipeline = lock
        .pipeline
        .clone()
        .ok_or_else(|| "No local ingest pipeline (remote backend?)".to_string())?;
    drop(lock);

    let p_meta = std::fs::metadata(&path).ok();

    let raw = RawDocument {
                container: crate::index::container_extract::from_extraction(&extracted).map_err(|error|error.to_string())?,
        full_text: crate::index::container_extract::indexed_text(&extracted).to_owned(),
        full_text_md: extracted.full_text.clone(),
        headings: extracted.headings.clone(),
        title: path.file_stem().map(|s| s.to_string_lossy().into_owned()),
        author: None,
        year: None,
        filename: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ext: extracted.ext.clone(),
        language: extracted.language.clone().unwrap_or_default(),
        source_hash,
        location_uri: location_uri.clone(),
        owner_id,
        tags: vec![],
        mtime_unix: p_meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        images_indexed: false,
        file_size: p_meta.as_ref().map(|m| m.len() as i64),
        volume_id: crate::volume::volume_id_for_path(&path),
        parent_dir: path
            .parent()
            .and_then(|d| d.to_str())
            .map(|s| s.to_owned()),
        translated_text: extracted.translated_text.clone(),
        translated_to_lang: extracted.translated_to_lang.clone(),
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
        url: None,
        embedding_omni: None,
        embedding_vit: None,
    };

    log.step("writing", serde_json::Value::Null);
    pipeline
        .ingest_verified_document(raw, path)
        .await
        .map_err(|e| format!("re-ingest after L3 promote failed: {e:#}"))
}

/// P13.7 Step 2 — promote an L1/L2 image row to L3 (OCR + EXIF).
/// Parallel to [`index_audio_promote_l3`].  Resolves the row's
/// host path from `location_uri`, runs the OCR pipeline with
/// `ingest_image_level=l3` regardless of the IndexConfig
/// setting, then re-ingests through `reingest_document`.
///
/// Used by the "Re-OCR" search-result action on rows with an
/// empty snippet AND an image extension.  Mirrors the rationale
/// in `index_audio_promote_l3`: a user-initiated promote
/// overrides the user's global Settings (master switch + ingest
/// level) because the explicit click is unambiguous intent.
#[tauri::command]
pub async fn index_image_promote_l3(state: State<'_, AppState>, location_uri: String, owner_id: Option<String>) -> Result<IngestStats, String> {
    let log = crate::operation_log::OperationLog::start("index.image_promote_l3", serde_json::json!({"surface":"gui","files":1,"kind":"image"}));
    let result = index_image_promote_l3_inner(&log, state, location_uri, owner_id).await;
    crate::index::finish_logged(log, result, "promote_failed", |stats| serde_json::json!({"count": stats.chunk_count}))
}

async fn index_image_promote_l3_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    location_uri: String,
    owner_id: Option<String>) -> Result<IngestStats, String> {
    let owner_id = local_source_owner(&location_uri, owner_id)?;
    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| {
            format!(
                "location_uri does not map to a local path: {location_uri} \
                 (cloud-drive promotes need to first download the file)"
            )
        })?;
    if !path.exists() {
        return Err(format!(
            "file not present on disk: {} \
             (the original may have been moved or deleted since indexing)",
            path.display()
        ));
    }

    log.step("hashing", serde_json::Value::Null);
    let source_hash = fingerprint_local_source(&path).await?;

    // Force L3 + OCR for this explicit action, retaining the saved recognizer,
    // model stages, language and CPU profile.
    log.step("extracting", serde_json::Value::Null);
    let extract_opts = state.bg_ingest.lock().await.requested_ocr_options();
    let extracted = {
        let p = path.clone();
        tokio::task::spawn_blocking(move || {
            crate::extractors::extract_text_from_path_with_opts(&p, extract_opts)
        })
        .await
        .map_err(|e| format!("image extract join error: {e}"))?
        .map_err(|e| format!("{e:#}"))?
    };

    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }
    let pipeline = lock
        .pipeline
        .clone()
        .ok_or_else(|| "No local ingest pipeline (remote backend?)".to_string())?;
    drop(lock);

    let p_meta = std::fs::metadata(&path).ok();

    let raw = RawDocument {
                container: crate::index::container_extract::from_extraction(&extracted).map_err(|error|error.to_string())?,
        full_text: crate::index::container_extract::indexed_text(&extracted).to_owned(),
        full_text_md: extracted.full_text.clone(),
        headings: extracted.headings.clone(),
        title: path.file_stem().map(|s| s.to_string_lossy().into_owned()),
        author: None,
        year: None,
        filename: path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        ext: extracted.ext.clone(),
        language: extracted.language.clone().unwrap_or_default(),
        source_hash,
        location_uri: location_uri.clone(),
        owner_id,
        tags: vec![],
        mtime_unix: p_meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        images_indexed: false,
        file_size: p_meta.as_ref().map(|m| m.len() as i64),
        volume_id: crate::volume::volume_id_for_path(&path),
        parent_dir: path
            .parent()
            .and_then(|d| d.to_str())
            .map(|s| s.to_owned()),
        translated_text: extracted.translated_text.clone(),
        translated_to_lang: extracted.translated_to_lang.clone(),
        audio_duration_seconds: extracted.audio.as_ref().and_then(|a| a.duration_seconds),
        audio_codec: extracted.audio.as_ref().and_then(|a| a.codec.clone()),
        audio_sample_rate_hz: extracted.audio.as_ref().and_then(|a| a.sample_rate_hz.map(|s| s as i32)),
        audio_channels: extracted.audio.as_ref().and_then(|a| a.channels.map(|c| c as i32)),
        audio_bitrate_kbps: extracted.audio.as_ref().and_then(|a| a.bitrate_kbps.map(|b| b as i32)),
        image_camera_make:  extracted.image_exif.as_ref().and_then(|e| e.camera_make.clone()),
        image_camera_model: extracted.image_exif.as_ref().and_then(|e| e.camera_model.clone()),
        image_lens_model:   extracted.image_exif.as_ref().and_then(|e| e.lens_model.clone()),
        image_taken_at_unix: extracted.image_exif.as_ref().and_then(|e| e.taken_at_unix),
        image_iso:          extracted.image_exif.as_ref().and_then(|e| e.iso.map(|i| i as i32)),
        multivec_packed: None,
        multivec_n_tokens: None,
        url: None,
        embedding_omni: None,
        embedding_vit: None,
    };

    log.step("writing", serde_json::Value::Null);
    pipeline
        .ingest_verified_document(raw, path)
        .await
        .map_err(|e| format!("re-ingest after image L3 promote failed: {e:#}"))
}

/// Delete a document completely: removes all chunks from LanceDB and the
/// corresponding entry from the Tantivy FTS index.
#[tauri::command]
pub async fn index_delete_document(state: State<'_, AppState>, doc_id: String, owner_id: Option<String>, location_uri: Option<String>) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.delete_document", serde_json::json!({"surface":"gui"}));
    let result = index_delete_document_inner(&log, state, doc_id, owner_id, location_uri).await;
    crate::index::finish_logged(log, result, "delete_failed", |_| serde_json::Value::Null)
}

async fn index_delete_document_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    doc_id: String,
    owner_id: Option<String>,
    location_uri: Option<String>) -> Result<(), String> {
    let lock = state.index.lock().await;

    if !lock.config.enabled {
        log.warn("index_disabled", serde_json::Value::Null);
        return Ok(());
    }

    let local = lock.local.clone();
    let fts = lock.fts.clone();
    let config = lock.config.clone();
    drop(lock);

    if let Some(local) = local {
        log.step("deleting", serde_json::json!({"backend": "local"}));
        let fts = fts.ok_or("FTS index not available for delete")?;
        match (owner_id.as_deref(), location_uri.as_deref()) {
            (Some(owner), Some(uri)) => local.delete_occurrence_with_fts(&doc_id, owner, uri, &fts).await,
            (None, None) => local.delete_document_with_fts(&doc_id, &fts).await,
            _ => return Err("Select both the owner and location when deleting a source occurrence".into()),
        }.map_err(|e| e.to_string())?;
    } else if config.backend_type == super::BackendType::Remote {
        log.step("deleting", serde_json::json!({"backend": "remote"}));
        let proxy = crate::sync::tauri_commands::proxy_config_for_app_state(&state).await?;
        let remote = super::remote_client::RemoteClient::new_with_proxy(
            config.remote_url.ok_or("Remote index URL is missing")?,
            config.remote_api_key.unwrap_or_default(), &proxy,
        ).map_err(|e| e.to_string())?;
        remote.delete_doc_scoped(&doc_id, owner_id.as_deref()).await.map_err(|e| e.to_string())?;
    } else {
        return Err("Index not initialised for deletion".into());
    }

    // Audit trail
    if let Ok(dir) = state.data_dir.lock().await.as_ref().ok_or(()) {
        if let Ok(audit) = crate::audit::AuditLog::open_or_create(dir) {
            let _ = audit.log("delete", Some(&doc_id), "", "gui");
        }
    }

    Ok(())
}

// ── Document status ───────────────────────────────────────────────────────────

/// Set or clear the `doc_status` label for every chunk row belonging to
/// `doc_id`.  Pass `null` / `None` to reset the field to NULL.
#[tauri::command]
pub async fn index_set_doc_status(state: State<'_, AppState>, doc_id: String, status: Option<String>) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.set_doc_status", serde_json::json!({"surface":"gui"}));
    let result = index_set_doc_status_inner(state, doc_id, status).await;
    crate::index::finish_logged(log, result, "update_failed", |_| serde_json::Value::Null)
}

async fn index_set_doc_status_inner(state: State<'_, AppState>,
    doc_id: String,
    status: Option<String>) -> Result<(), String> {
    let lock = state.index.lock().await;
    let local = lock
        .local
        .as_ref()
        .ok_or("Index not initialised")?
        .clone();
    drop(lock);
    local
        .set_doc_status(&doc_id, status.as_deref())
        .await
        .map_err(|e| e.to_string())
}

// ── Extraction failure management ─────────────────────────────────────────────

/// Clear the `extraction_failure` blob from a document's `metadata_json` so
/// the background ingest worker will re-attempt extraction on the next run.
/// Returns the failure reason that was stored (to let the caller check
/// retryability), or `null` when no failure was recorded.
#[tauri::command]
pub async fn index_retry_extraction(state: State<'_, AppState>, doc_id: String) -> Result<Option<String>, String> {
    let log = crate::operation_log::OperationLog::start("index.retry_extraction", serde_json::json!({"surface":"gui"}));
    let result = index_retry_extraction_inner(state, doc_id).await;
    crate::index::finish_logged(log, result, "update_failed", |_| serde_json::Value::Null)
}

async fn index_retry_extraction_inner(state: State<'_, AppState>,
    doc_id: String) -> Result<Option<String>, String> {
    let local = state.index.lock().await.local.clone();
    let local = local.ok_or("Local index not initialised")?;
    // Read the stored reason first.
    let reason = local
        .extraction_failure_reason_for_uri_by_doc_id(&doc_id)
        .await
        .map_err(|e| e.to_string())?;
    if local.document_metadata(&doc_id).await.map_err(|e| e.to_string())?
        .get("extraction_skip").and_then(|value| value.as_bool()) == Some(true) {
        local.clear_extraction_failure(&doc_id).await.map_err(|e| e.to_string())?;
        return Ok(reason);
    }
    if let Some(ref r) = reason {
        use crate::index::task_failure::TaskFailureReason;
        // Only clear if the reason is retryable.
        let tfr = match r.as_str() {
            "timeout" => TaskFailureReason::Timeout,
            "other"   => TaskFailureReason::Other,
            "empty_text" => TaskFailureReason::EmptyText,
            _         => return Ok(reason), // non-retryable — refuse
        };
        if tfr.is_retryable() {
            local
                .clear_extraction_failure(&doc_id)
                .await
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(reason)
}

// ── Location update ───────────────────────────────────────────────────────────

#[tauri::command]
pub async fn index_update_location(state: State<'_, AppState>, doc_id: String, new_location_uri: String, owner_id: Option<String>) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.update_location", serde_json::json!({"surface":"gui"}));
    let result = index_update_location_inner(&log, state, doc_id, new_location_uri, owner_id).await;
    crate::index::finish_logged(log, result, "update_failed", |_| serde_json::Value::Null)
}

async fn index_update_location_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    doc_id: String,
    new_location_uri: String,
    owner_id: Option<String>) -> Result<(), String> {
    let lock = state.index.lock().await;

    if !lock.config.enabled {
        log.warn("index_disabled", serde_json::Value::Null);
        return Ok(());
    }

    let backend = lock
        .backend
        .as_ref()
        .ok_or("Index backend not initialised")?
        .clone();
    let config = lock.config.clone();
    drop(lock);

    if config.backend_type == super::BackendType::Remote {
        log.step("updating", serde_json::json!({"backend": "remote"}));
        let proxy = crate::sync::tauri_commands::proxy_config_for_app_state(&state).await?;
        let remote = super::remote_client::RemoteClient::new_with_proxy(
            config.remote_url.ok_or("Remote index URL is missing")?,
            config.remote_api_key.unwrap_or_default(), &proxy,
        ).map_err(|e| e.to_string())?;
        return remote.update_location_scoped(&doc_id, &new_location_uri, owner_id.as_deref())
            .await.map_err(|e| e.to_string());
    }
    log.step("updating", serde_json::json!({"backend": "local"}));
    backend
        .update_location(&doc_id, &new_location_uri)
        .await
        .map_err(|e| e.to_string())
}

fn validate_completed_local_move(old_path: &str, new_path: &str) -> Result<(), String> {
    if old_path == new_path { return Ok(()); }
    let old = std::path::Path::new(old_path);
    let new = std::path::Path::new(new_path);
    if !old.is_absolute() || !new.is_absolute() { return Err("A source move requires absolute local paths".into()); }
    if old.try_exists().map_err(|e| format!("Checking the original path: {e}"))? {
        return Err("The original path exists again. Its indexed source was not reassigned; refresh the two source locations before retrying.".into());
    }
    if !std::fs::metadata(new).map_err(|e| format!("Checking the moved file: {e}"))?.is_file() {
        return Err("The move destination must be an existing file".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn index_update_location_by_path(state: State<'_, AppState>, old_path: String, new_path: String, require_update: Option<bool>) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.update_location_by_path", serde_json::json!({"surface":"gui"}));
    let result = index_update_location_by_path_inner(&log, state, old_path, new_path, require_update).await;
    crate::index::finish_logged(log, result, "update_failed", |_| serde_json::Value::Null)
}

async fn index_update_location_by_path_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    old_path: String,
    new_path: String,
    require_update: Option<bool>) -> Result<(), String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        if require_update.unwrap_or(false) {
            return Err("Enable and initialize the search index before retrying this pending location update".into());
        }
        log.warn("index_disabled", serde_json::Value::Null);
        return Ok(());
    }
    let backend = lock
        .backend
        .as_ref()
        .ok_or("Index backend not initialised")?
        .clone();
    let local = lock.local.clone();
    drop(lock);
    // A deferred retry must not reassign a new file that has appeared at the
    // old path, or point an indexed source at a missing destination.
    let (old, new) = (old_path.clone(), new_path.clone());
    tokio::task::spawn_blocking(move || validate_completed_local_move(&old, &new))
        .await.map_err(|e| format!("Checking source move: {e}"))??;
    if old_path == new_path { return Ok(()); }
    if let Some(local) = local {
        log.step("updating", serde_json::json!({"backend": "local"}));
        let destination = std::path::PathBuf::from(&new_path);
        let volume_id = tokio::task::spawn_blocking(move || crate::volume::volume_id_for_path(&destination))
            .await.map_err(|e| format!("Resolving destination volume: {e}"))?;
        return local.update_location_after_local_move(&old_path, &new_path, volume_id.as_deref())
            .await.map(|_| ()).map_err(|e| e.to_string());
    }
    // Ordinary remote foreground uploads retain the exact supplied local path.
    // The server resolves an unambiguous occurrence before changing its URI.
    log.step("updating", serde_json::json!({"backend": "remote"}));
    backend
        .update_location_by_uri(&old_path, &new_path)
        .await
        .map_err(|e| e.to_string())
}

// ── Index management ──────────────────────────────────────────────────────────

#[tauri::command]
pub async fn index_build_scalar_index(state: State<'_, AppState>) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.build_scalar_index", serde_json::json!({"backend":"local"}));
    let result = index_build_scalar_index_inner(state).await;
    crate::index::finish_logged(log, result, "build_failed", |_| serde_json::Value::Null)
}

async fn index_build_scalar_index_inner(state: State<'_, AppState>) -> Result<(), String> {
    let lock = state.index.lock().await;

    if !lock.config.enabled {
        return Err("Index is disabled".to_owned());
    }

    let local = lock
        .local
        .as_ref()
        .ok_or("Scalar index build is only supported for the local backend")?
        .clone();

    drop(lock);

    local.build_scalar_index().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn index_build_ivf_pq(state: State<'_, AppState>, num_partitions: Option<u32>, sample_rate: Option<u32>) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.build_vector_index", serde_json::json!({"backend":"local"}));
    let result = index_build_ivf_pq_inner(state, num_partitions, sample_rate).await;
    crate::index::finish_logged(log, result, "build_failed", |_| serde_json::Value::Null)
}

/// `num_partitions` — Voronoi cell count. `null` = auto (`sqrt(row_count)`).
/// `sample_rate`    — K-Means training sample = `sample_rate × num_partitions`.
///   Default 256; raise to 512-1024 for very large tables.
async fn index_build_ivf_pq_inner(state: State<'_, AppState>,
    num_partitions: Option<u32>,
    sample_rate: Option<u32>) -> Result<(), String> {
    let lock = state.index.lock().await;

    if !lock.config.enabled {
        return Err("Index is disabled".to_owned());
    }

    let local = lock
        .local
        .as_ref()
        .ok_or("IVF-PQ index build is only supported for the local backend")?
        .clone();

    drop(lock);

    local.build_vector_index(num_partitions, sample_rate)
        .await
        .map_err(|e| e.to_string())
}

/// Initialise (or re-initialise) the index from a data directory path and the
/// current config stored in `AppState`. Called by the Settings UI and by
/// the L1 / L2 / L3 fast-paths in the frontend.
///
/// `with_embedder = false` (or `IndexConfig.use_vector = false`) skips
/// the embedder construction entirely — useful for L1 / L2 ingest which
/// only need the LocalIndex (LanceDB) + FtsIndex. Saves multi-GB
/// downloads + minutes of init time when the user just wants to scan
/// a drive.
#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexDirectoryMode {
    Existing,
    New,
}

fn check_index_directory(path: &std::path::Path, mode: IndexDirectoryMode) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("invalid_index_directory".into());
    }
    match mode {
        IndexDirectoryMode::Existing => {
            let table = format!("{}.lance", super::local_index::TABLE_NAME);
            if !path.join("lance").join(table).is_dir() {
                return Err("existing_index_not_found".into());
            }
        }
        IndexDirectoryMode::New => {
            let mut entries = std::fs::read_dir(path).map_err(|_| "invalid_index_directory")?;
            if entries.next().is_some() {
                return Err("new_index_directory_not_empty".into());
            }
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn index_init(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    data_dir: String,
    with_embedder: Option<bool>,
    config: Option<IndexConfig>,
    directory_mode: Option<IndexDirectoryMode>,
) -> Result<(), String> {
    let log = crate::operation_log::OperationLog::start("index.init", serde_json::json!({"surface":"gui"}));
    let result = index_init_inner(&log, app, state, data_dir, with_embedder, config, directory_mode).await;
    crate::index::finish_logged(log, result, "init_failed", |_| serde_json::Value::Null)
}

async fn index_init_inner(log: &crate::operation_log::OperationLog, app: tauri::AppHandle,
    state: State<'_, AppState>,
    data_dir: String,
    with_embedder: Option<bool>,
    config: Option<IndexConfig>,
    directory_mode: Option<IndexDirectoryMode>,
) -> Result<(), String> {
    if let Some(mode) = directory_mode {
        let path = std::path::PathBuf::from(&data_dir);
        tokio::task::spawn_blocking(move || check_index_directory(&path, mode))
            .await.map_err(|e| e.to_string())??;
    }
    let switch_index = config.is_some();
    let settings_dir = if switch_index { state.data_dir.lock().await.clone() } else { None };
    if switch_index {
        let queue = state.bg_ingest.lock().await.snapshot();
        if queue.active > 0 || queue.pending > 0 {
            return Err("index_ingest_pending".into());
        }
    }
    // Reserve the init slot atomically. If another init is already
    // running, bail out instead of starting a second multi-GB download.
    let config = {
        let mut lock = state.index.lock().await;
        if lock.initializing {
            log.fail("already_running");
            return Err("Index initialisation is already in progress".to_owned());
        }
        lock.initializing = true;
        config.unwrap_or_else(|| lock.config.clone())
    };

    // Four-way decision tree for whether to load a local embedder:
    //   - global `use_vector = false`: never.
    //   - explicit `with_embedder = false` (L1 / L2 fast-path): skip.
    //   - `embedder_location = Server` + Remote backend: server embeds; skip local load.
    //   - default: load.
    let server_embeds = config.embedder_location == super::EmbedderLocation::Server
        && config.backend_type == super::BackendType::Remote;
    let load_embedder = config.use_vector && with_embedder.unwrap_or(true) && !server_embeds;

    log.step("loading", serde_json::json!({
        "backend": if config.backend_type == super::BackendType::Remote { "remote" } else { "local" },
        "mode": if load_embedder { "index.embedder" } else { "index.lexical" },
    }));

    let path = std::path::PathBuf::from(&data_dir);
    let init_result = init_index(&path, config, Some(app), load_embedder).await;
    let ingest_guard = if switch_index { Some(state.bg_ingest.lock().await) } else { None };

    let mut lock = state.index.lock().await;
    lock.initializing = false;
    if ingest_guard.as_ref().is_some_and(|ingest| {
        let queue = ingest.snapshot();
        queue.active > 0 || queue.pending > 0
    }) {
        return Err("index_ingest_pending".into());
    }
    match init_result {
        Ok(new_state) => {
            if let Some(dir) = settings_dir {
                crate::index::config_persist::save(&dir, &new_state.config).map_err(|e| e.to_string())?;
            }
            *lock = new_state;
            Ok(())
        }
        Err(e) => Err(format!("{e:#}")),
    }
}

// ── Embedder benchmark ────────────────────────────────────────────────────────

/// One-shot timing for a single (model, backend) pair. Loads a fresh
/// embedder, embeds the supplied texts, measures wall-clock load + embed
/// time, returns aggregate stats. Does NOT touch the live `IndexState`,
/// so running this while an index is initialised is safe.
#[derive(Debug, Clone, serde::Serialize)]
pub struct EmbedderBenchmark {
    pub backend: &'static str,
    pub model_id: String,
    /// Time to construct the `Embedder` (download + ORT/CrispEmbed init).
    pub load_time_ms: u64,
    /// Time to embed all `texts` in one batch.
    pub embed_time_ms: u64,
    /// `text_count / embed_seconds` — embed throughput.
    pub texts_per_second: f32,
    pub dim: usize,
    pub vectors_count: usize,
    /// Self-similarity sanity check: cosine of vec[0] with itself, expected ≈ 1.0.
    pub self_cosine: f32,
    /// Filled when the run failed (model couldn't be loaded for example).
    pub error: Option<String>,
}

#[tauri::command]
pub async fn index_benchmark_embedder(
    state: State<'_, AppState>,
    model: String,
    backend: String,
    texts: Vec<String>,
) -> Result<EmbedderBenchmark, String> {
    use super::embedder::{Embedder, EmbedderBackend, EmbedderConfig};

    if texts.is_empty() {
        return Err("at least one text required".to_owned());
    }

    let config_template = state.index.lock().await.config.clone();
    let cache_dir = config_template
        .clone()
        .remote_url
        .map(|_| ()); // unused — keep clippy quiet about config_template move
    let _ = cache_dir;

    let model_enum: super::embedder::EmbedderModel =
        serde_json::from_str(&format!("\"{model}\""))
            .map_err(|e| format!("unknown model id '{model}': {e}"))?;

    let backend_enum: EmbedderBackend = match backend.as_str() {
        "onnx" => EmbedderBackend::Onnx,
        "gguf" => EmbedderBackend::Gguf,
        other => return Err(format!("unknown backend '{other}' (expected 'onnx' or 'gguf')")),
    };

    let backend_label: &'static str = match backend_enum {
        EmbedderBackend::Onnx => "onnx",
        EmbedderBackend::Gguf => "gguf",
    };

    // Reuse the live cache dir (so we benchmark against already-downloaded
    // weights when possible).
    let cache_dir = {
        let lock = state.index.lock().await;
        lock.config
            .clone()
            .remote_url
            .as_deref()
            .filter(|_| false); // ignore
        // Fall back to a sane default.
        let _ = lock;
        std::env::temp_dir().join("crispsorter-bench-cache")
    };
    std::fs::create_dir_all(&cache_dir).ok();

    let cfg = EmbedderConfig::new(model_enum, config_template.embedder_device, cache_dir)
        .with_backend(backend_enum);

    let load_start = std::time::Instant::now();
    let embedder = match Embedder::new(cfg).await {
        Ok(e) => e,
        Err(e) => {
            return Ok(EmbedderBenchmark {
                backend: backend_label,
                model_id: model,
                load_time_ms: load_start.elapsed().as_millis() as u64,
                embed_time_ms: 0,
                texts_per_second: 0.0,
                dim: model_enum.dims(),
                vectors_count: 0,
                self_cosine: 0.0,
                error: Some(format!("{e:#}")),
            });
        }
    };
    let load_time_ms = load_start.elapsed().as_millis() as u64;

    let mut emb = embedder;
    let embed_start = std::time::Instant::now();
    let dense = match emb.embed_dense(texts.clone(), super::embedder::EmbedRole::Passage) {
        Ok(d) => d,
        Err(e) => {
            return Ok(EmbedderBenchmark {
                backend: backend_label,
                model_id: model,
                load_time_ms,
                embed_time_ms: 0,
                texts_per_second: 0.0,
                dim: model_enum.dims(),
                vectors_count: 0,
                self_cosine: 0.0,
                error: Some(format!("embed failed: {e:#}")),
            });
        }
    };
    let embed_ms = embed_start.elapsed().as_millis() as u64;

    let dim = dense.vectors.first().map(|v| v.len()).unwrap_or(0);
    let throughput = if embed_ms > 0 {
        (dense.vectors.len() as f32) * 1000.0 / (embed_ms as f32)
    } else {
        0.0
    };
    let self_cos = dense
        .vectors
        .first()
        .map(|v| {
            let n: f32 = v.iter().map(|x| x * x).sum();
            n / (n.sqrt() * n.sqrt() + f32::EPSILON)
        })
        .unwrap_or(0.0);

    Ok(EmbedderBenchmark {
        backend: backend_label,
        model_id: model,
        load_time_ms,
        embed_time_ms: embed_ms,
        texts_per_second: throughput,
        dim,
        vectors_count: dense.vectors.len(),
        self_cosine: self_cos,
        error: None,
    })
}

// ── Build-time capabilities ───────────────────────────────────────────────────

/// What this binary supports at runtime — driven by Cargo features chosen at
/// compile time. The frontend uses this to disable / annotate backends that
/// aren't actually available in the running build (e.g. CrispEmbed/GGUF when
/// `--features crispembed*` was not passed).
#[derive(Debug, Clone, serde::Serialize)]
pub struct IndexCapabilities {
    /// True iff the binary was built with one of `crispembed` /
    /// `crispembed-vulkan` / `crispembed-metal` / `crispembed-cuda`.
    pub crispembed: bool,
    /// Which GPU backend is linked into CrispEmbed at compile time.
    /// `"vulkan"` / `"cuda"` / `"metal"` for the GPU sub-features; `"cpu"`
    /// for plain `crispembed`; `null` when `crispembed` itself is off.
    /// Lets the UI show the correct device choices for the GGUF engine.
    pub crispembed_gpu: Option<&'static str>,
}

#[tauri::command]
pub fn index_capabilities() -> IndexCapabilities {
    // Determine the linked GPU backend by feature. Sub-features are
    // mutually exclusive in practice — only one cmake flag wins per
    // build — so a priority order suffices.
    #[cfg(feature = "crispembed-cuda")]
    const GPU: Option<&str> = Some("cuda");
    #[cfg(all(feature = "crispembed-vulkan", not(feature = "crispembed-cuda")))]
    const GPU: Option<&str> = Some("vulkan");
    #[cfg(all(feature = "crispembed-metal", not(any(feature = "crispembed-cuda", feature = "crispembed-vulkan"))))]
    const GPU: Option<&str> = Some("metal");
    #[cfg(all(
        feature = "crispembed",
        not(any(feature = "crispembed-cuda", feature = "crispembed-vulkan", feature = "crispembed-metal"))
    ))]
    const GPU: Option<&str> = Some("cpu");
    #[cfg(not(feature = "crispembed"))]
    const GPU: Option<&str> = None;

    IndexCapabilities {
        crispembed: cfg!(feature = "crispembed"),
        crispembed_gpu: GPU,
    }
}

/// Approximate first-time download size (in megabytes) for a given embedder
/// model identifier and engine. Lets the UI display something accurate
/// before init runs — the GGUF and ONNX flavours of the same model often
/// differ a lot (e.g. arctic-embed-l-v2 Q4 GGUF is 437 MB whereas the
/// FP32 ONNX is ~1.7 GB).
#[tauri::command]
pub fn index_model_download_mb(model: String, backend: Option<String>) -> u32 {
    use super::embedder::EmbedderModel;
    let normalised = model.replace('_', "-");
    let m: EmbedderModel = match serde_json::from_str(&format!("\"{normalised}\"")) {
        Ok(m) => m,
        Err(_) => return 0,
    };
    match backend.as_deref() {
        Some("gguf") => {
            let g = m.gguf_download_mb();
            if g > 0 { g } else { m.approx_download_mb() }
        }
        _ => m.approx_download_mb(),
    }
}

// ── CrispEmbed registry browse ────────────────────────────────────────────────

/// Single entry in CrispEmbed's bundled model registry.  Mirrors
/// `crispembed::ModelInfo` (which is itself the safe-wrapper view of
/// the C-side `crispembed_model_*` arrays).  Surfacing this through a
/// Tauri command lets the Settings panel display the upstream registry
/// without each new model needing a CrispSorter release.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct EmbedderRegistryEntry {
    pub name: String,
    pub desc: String,
    pub filename: String,
    pub size: String,
    /// `true` when the GGUF file is already present in the model cache dir.
    pub cached: bool,
}

/// Return CrispEmbed's bundled model registry.  Empty Vec when the
/// `crispembed` cargo feature is off — keeps the frontend unconditional.
///
/// Each entry includes `cached: bool` so the Settings panel can show a
/// "Select" button for already-downloaded models and a "Download" button
/// for the rest, without a separate round-trip.
#[tauri::command]
pub async fn embedder_registry_list(state: State<'_, AppState>) -> Result<Vec<EmbedderRegistryEntry>, String> {
    #[cfg(feature = "crispembed")]
    {
        use std::path::PathBuf;
        // Best-effort: resolve cache dir from current config.  Falls back to
        // `None` (unknown) when AppState isn't reachable (shouldn't happen in
        // practice, but we don't want a blocking lock here).
        let cache_dir: Option<PathBuf> = {
            // Try a non-blocking try_lock; fall back to None on contention.
            if let Ok(lock) = state.index.try_lock() {
                let data_dir = state.data_dir.try_lock().ok().and_then(|g| g.clone());
                data_dir.map(|d| super::resolve_model_cache_dir(&lock.config, &d))
            } else {
                None
            }
        };
        if let Some(dir) = cache_dir { crate::model_cache::add_legacy_dir(dir); }

        tokio::task::spawn_blocking(move || {
        crispembed::CrispEmbed::list_models()
            .into_iter()
            .map(|m| {
                let cached = if crate::model_provisioning::enabled() {
                    crate::model_provisioning::is_installed(&m.name)
                } else {
                    // The same lookup recognition uses: the shared cache
                    // first, then earlier download folders.
                    crate::model_cache::locate_registry(&m.name).is_some()
                        || crate::model_cache::locate_files(&[m.filename.as_str()]).is_some()
                };
                EmbedderRegistryEntry {
                    name: m.name,
                    desc: m.desc,
                    filename: m.filename,
                    size: m.size,
                    cached,
                }
            })
            .collect::<Vec<_>>()
        }).await.map_err(|error| format!("Read model registry: {error}"))
    }
    #[cfg(not(feature = "crispembed"))]
    {
        let _ = state;
        Ok(Vec::new())
    }
}

/// Trigger a background download of a registry model by name.  The
/// crispembed `resolve_model` logic checks the cache first and returns
/// immediately if already present, so calling this on a cached model is
/// a no-op.  Returns `Ok(path)` with the resolved cache path on success.
#[tauri::command]
pub async fn embedder_download_registry_model(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    name: String,
    accept_license: Option<bool>,
) -> Result<String, String> {
    // Every exit closes this receipt with a fixed code; the model name and
    // cache path stay out of the log.
    let log = crate::operation_log::OperationLog::start("index.model_download", serde_json::json!({"surface":"gui"}));
    // License-consent gate: record acceptance if the GUI confirmed, then refuse
    // the download when a restrictive (CC-BY-NC / Gemma) model lacks consent.
    if accept_license.unwrap_or(false) {
        crate::index::license_consent::accept(&name);
    }
    crate::index::license_consent::ensure_for_registry_name(&name).map_err(|e| { log.fail("license_required"); e.to_string() })?;
    #[cfg(feature = "ocr-mobile")]
    {
        use tauri::Emitter;
        let _ = state;
        let result = tokio::task::spawn_blocking(move || {
            crate::model_provisioning::download(&name, |update| {
                let _ = app.emit(crate::model_provisioning::PROGRESS_EVENT, update);
            })
        }).await.map_err(|error| { log.fail("worker_failed"); format!("Model installer: {error}") })?;
        return crate::index::finish_logged(log, result, "download_failed", |_| serde_json::Value::Null);
    }
    #[cfg(all(feature = "crispembed", not(feature = "ocr-mobile")))]
    {
        let _ = (app, state);
        // crispembed resolves by name/alias, checks the cache, downloads if
        // missing. Downloads land in the one shared cache resolved at startup
        // (`model_cache`); the process environment is never changed here.
        let path = tokio::task::spawn_blocking(move || {
            // Passes the per-model consent recorded above on to CrispEmbed's
            // download gate as that model's exact licence tag, for this call.
            crate::index::license_consent::resolve_registry_model(&name, Some(true))
                .map_err(|e| format!("crispembed resolve_model failed: {e}"))
        })
        .await
        .map_err(|e| { log.fail("worker_failed"); format!("spawn_blocking join error: {e}") })?;

        // crispembed::CrispEmbed::resolve_model returns the cached
        // path as `String` (NOT `PathBuf`), so no to_string_lossy
        // conversion is needed.
        crate::index::finish_logged(log, path, "download_failed", |_| serde_json::Value::Null)
    }
    #[cfg(not(feature = "crispembed"))]
    {
        let _ = (app, state, name);
        log.fail("unsupported");
        Err("crispembed feature not enabled".into())
    }
}

// ── Model license consent ───────────────────────────────────────────────────

/// Returns the license label if a model (by registry/consent key) requires
/// explicit consent before download/use, else `None`. Lets the GUI decide
/// whether to show the confirmation dialog for any model — not a hardcoded list.
#[tauri::command]
pub fn embedder_model_license(name: String) -> Option<String> {
    #[cfg(feature = "ocr-mobile")]
    if let Ok(Some(info)) = crispembed::CrispEmbed::model_download_info(&name) {
        if info.requires_license_acceptance { return Some(info.license); }
    }
    let lic = crate::index::license_consent::license_for_registry_name(&name);
    lic.requires_consent().then(|| lic.label().to_string())
}

/// Record consent for one or more restrictive models (by registry/consent key).
/// Called by the GUI after the user confirms the license dialog, and replayed
/// on startup from the persisted accepted-list so search/ingest don't re-prompt.
/// Licence facts for the GUI consent dialog: reviewed label, CrispEmbed's
/// licence tag, model card URL and description for one registry model.
#[tauri::command]
pub fn embedder_model_license_info(name: String) -> crate::index::license_consent::LicenseInfo {
    crate::index::license_consent::license_info(&name)
}

#[tauri::command]
pub fn embedder_accept_model_license(keys: Vec<String>) {
    let log = crate::operation_log::OperationLog::start("index.license_accept", serde_json::json!({"count": keys.len()}));
    for k in keys {
        crate::index::license_consent::accept(&k);
    }
    log.succeed(serde_json::Value::Null);
}

// ── Queue depth ───────────────────────────────────────────────────────────────

/// Number of write jobs currently queued or in-flight.
/// Local mode reports the in-process writer-task depth.
/// Remote mode reports the last observed server queue depth for the active
/// foreground remote ingest task.
#[tauri::command]
pub async fn index_queue_depth(state: State<'_, AppState>) -> Result<usize, String> {
    let lock = state.index.lock().await;
    Ok(lock
        .pipeline
        .as_ref()
        .map(|p| p.queue_depth())
        .unwrap_or(lock.remote_queue_depth))
}

// ── Config ────────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn index_get_config(state: State<'_, AppState>) -> Result<IndexConfig, String> {
    let lock = state.index.lock().await;
    Ok(lock.config.clone())
}

#[tauri::command]
pub async fn index_set_config(
    state: State<'_, AppState>,
    config: IndexConfig,
) -> Result<(), String> {
    // Snapshot the value we're persisting BEFORE the in-memory move
    // so the disk write reflects exactly what the UI submitted —
    // not some stale clone we forgot to update.
    let to_persist = config.clone();
    let log = crate::operation_log::OperationLog::start("index.set_config", serde_json::json!({
        "backend": if config.backend_type == super::BackendType::Remote { "remote" } else { "local" },
    }));
    let mut lock = state.index.lock().await;
    if lock.initializing {
        log.fail("already_running");
        return Err("Index initialisation is already in progress".into());
    }
    lock.config = config;
    lock.remote_queue_depth = 0;
    drop(lock);

    // P13.5 follow-up — persist to disk so the user's settings
    // survive an app restart.  Best-effort: failure here is
    // surfaced as a console warning, NOT a Tauri command failure,
    // because the in-memory state already reflects the update and
    // a transient I/O hiccup shouldn't bounce the user back to
    // the old settings panel.  Next call will retry.
    if let Some(dd) = state.data_dir.lock().await.as_ref() {
        if let Err(e) = crate::index::config_persist::save(dd, &to_persist) {
            log.warn("persist_failed", serde_json::Value::Null);
            eprintln!(
                "[index_set_config] persist failed (non-fatal): {e:#} — settings will \
                 reset to defaults on next restart unless saved again"
            );
        }
    } else {
        // Setup hook hasn't run yet — shouldn't happen since
        // index_set_config is called from the UI long after setup
        // completes.  Log so we notice if the ordering ever breaks.
        log.warn("data_dir_unset", serde_json::Value::Null);
        eprintln!(
            "[index_set_config] data_dir not yet set — settings stored in RAM only \
             until the next index_set_config call"
        );
    }
    // The in-memory update is authoritative; persistence problems are warnings.
    log.succeed(serde_json::Value::Null);
    Ok(())
}

// ── Init helper ───────────────────────────────────────────────────────────────

/// Progress event payload emitted as `index://init-progress`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct InitProgress {
    pub step: &'static str,
    pub label: String,
    pub pct: u8, // 0-100
}

/// Build a complete `IndexState` from a data directory path and config.
///
/// ### Local
/// Creates: Embedder + FtsIndex + LocalIndex + SearchEngine + IngestPipeline.
/// All search and ingest operations run on-device.
///
/// ### Remote
/// Creates: Embedder (local, for query/chunk embedding) + RemoteClient.
/// The server handles vector storage, FTS, and hybrid search.
/// The client is responsible for chunking and embedding before pushing.
pub async fn init_index(
    data_dir: &std::path::Path,
    config: IndexConfig,
    app: Option<tauri::AppHandle>,
    load_embedder: bool,
) -> anyhow::Result<IndexState> {
    use super::embedder::EmbedderConfig as EC;
    use super::remote_client::RemoteClient;
    use super::{
        BackendType, Embedder, FtsIndex, IndexBackend, IndexState, IngestConfig, IngestPipeline,
        LocalIndex, SearchEngine,
    };
    use std::sync::Arc;
    use tauri::Emitter;
    use tokio::sync::Mutex;

    macro_rules! emit {
        ($step:expr, $label:expr, $pct:expr) => {
            crate::app_log!("info", "[index-init] {} ({}%)", $label, $pct);
            if let Some(h) = &app {
                let _ = h.emit(
                    "index://init-progress",
                    InitProgress {
                        step: $step,
                        label: $label.to_owned(),
                        pct: $pct,
                    },
                );
            }
        };
    }

    let model = config.embedder_model;
    let device = config.embedder_device;
    let model_name = format!("{:?}", model);

    // Resolve model cache: env override > UI setting > {data_dir}/models.
    // Same dir is used by fastembed (ONNX), hf-hub (external-data ONNX +
    // GGUF embedder + GGUF reranker) — so a single configurable path
    // controls every downloaded weight. Computed up-front because the
    // reranker handle below needs it even when no embedder is loaded.
    let models_dir = super::resolve_model_cache_dir(&config, data_dir);
    println!("[index] Model cache: {}", models_dir.display());

    // Pre-compute the effective embedding dim so LocalIndex's Arrow schema
    // can be built whether or not we end up loading the embedder.
    let probe_cfg = EC::new(model, device, models_dir.clone())
        .with_backend(config.embedder_backend)
        .with_matryoshka_dim(config.matryoshka_dim)
        .with_model_name_override(config.embedder_model_name.clone());
    let effective_dim = probe_cfg.effective_dim();

    // Optional embedder construction. Skipped when:
    //   - caller passed `load_embedder = false` (L1 / L2 fast-path), or
    //   - global `IndexConfig.use_vector = false` (no vectors at all).
    // Saves multi-GB downloads + minutes of init time.
    let embedder_arc: Option<Arc<Mutex<Embedder>>> = if load_embedder {
        let mb = match config.embedder_backend {
            super::embedder::EmbedderBackend::Gguf => {
                let g = model.gguf_download_mb();
                if g > 0 { g } else { model.approx_download_mb() }
            }
            super::embedder::EmbedderBackend::Onnx => model.approx_download_mb(),
        };
        let size_hint = if mb > 0 { format!(" (~{mb} MB)") } else { String::new() };
        emit!(
            "embedder_start",
            format!("Loading embedder model ({model_name}){size_hint}, first run downloads from the network …"),
            5
        );

        let embedder_cfg = EC::new(model, device, models_dir.clone())
            .with_backend(config.embedder_backend)
            .with_matryoshka_dim(config.matryoshka_dim)
            .with_model_name_override(config.embedder_model_name.clone());
        let embedder = Embedder::new(embedder_cfg).await?;
        emit!("embedder_done", "Embedder loaded", 40);
        Some(Arc::new(Mutex::new(embedder)))
    } else {
        emit!(
            "embedder_skipped",
            "Embedder skipped (L1/L2 mode or use_vector=false)",
            40
        );
        None
    };

    // Reranker handle: cheap to construct (no I/O until first scoring call).
    // Shared between IndexState (kept alive across queries) and SearchEngine
    // (calls score_batch on the post-RRF candidate set).
    let reranker_handle: Option<super::RerankerHandle> = config
        .reranker_model
        .map(|m| super::RerankerHandle::new(m, models_dir.clone()));
    let reranker_multilingual_handle: Option<super::RerankerHandle> = config
        .reranker_model_multilingual
        .map(|m| super::RerankerHandle::new(m, models_dir.clone()));

    // P19 — GLiNER NER handle: cheap to construct (no I/O until first
    // extraction). `None` when `ner_enabled = false`.
    let ner_handle: Option<super::NerHandle> =
        super::ner::handle_from_config(&config, models_dir.clone());

    match config.backend_type {
        BackendType::Remote => {
            let url = config
                .remote_url
                .clone()
                .ok_or_else(|| anyhow::anyhow!("remote_url must be set for Remote backend"))?;
            let key = config.remote_api_key.clone().unwrap_or_default();
            let proxy = crate::sync::proxy::ProxyConfig {
                url: config.proxy_url.clone(),
                username: config.proxy_username.clone(),
                password: crate::sync::proxy_secret::get()?,
            };
            let remote: Arc<dyn IndexBackend> =
                Arc::new(RemoteClient::new_with_proxy(url, key, &proxy)?);

            emit!("done", "Remote-Index verbunden", 100);

            Ok(IndexState {
                backend: Some(remote),
                local: None,
                fts: None,
                embedder: embedder_arc,
                engine: None,
                pipeline: None,
                reranker: reranker_handle,
                config,
                remote_queue_depth: 0,
                initializing: false,
                mounted_cidx: None,
                mounted_cidx_path: None,
                mounted_cidx_fts: None,
            })
        }

        // Hybrid: local-first reads, mirror writes once SyncManager ships.
        // For now behaves identically to Local — same init path.
        BackendType::Hybrid | BackendType::Local => {
            let dims = effective_dim;

            // ── LanceDB ────────────────────────────────────────────────
            // Opens first so the migration runner (which needs a Lance
            // handle) can run before FtsIndex is opened.  The Stage Y
            // v103 migration may delete and rebuild the fts/ dir; FTS
            // must therefore open AFTER migrations complete.
            emit!("lance_start", "Öffne Vektor-Datenbank (LanceDB) …", 55);
            let local = Arc::new(LocalIndex::open_or_create(data_dir, dims).await?);
            emit!("lance_done", "Vektor-Datenbank bereit", 70);

            // ── Schema migrations ──────────────────────────────────────
            //
            // Runs AFTER LocalIndex::open_or_create (which already
            // applied the two legacy ad-hoc migrations for parent_dir
            // + volume_id) and BEFORE FtsIndex::open_or_create so that
            // v103 (FTS rebuild for body_translated) can delete and
            // recreate the fts/ dir, with the init path then opening
            // the freshly-upgraded schema.  Ledger lives in
            // `<data_dir>/.crispsorter_migrations.db`.
            {
                use std::sync::Mutex as StdMutex;
                let ledger_path = data_dir.join(".crispsorter_migrations.db");
                let ledger_conn = rusqlite::Connection::open(&ledger_path)
                    .map_err(|e| anyhow::anyhow!("opening migration ledger {}: {e}", ledger_path.display()))?;
                let ledger = Arc::new(StdMutex::new(ledger_conn));
                let mut runner = crate::migrations::MigrationRunner::new();
                runner.register_all(crate::index::migrations::all())?;
                let ctx = crate::migrations::MigrationContext {
                    lance: Some(local.clone()),
                    sqlite: None,
                    data_dir: data_dir.to_path_buf(),
                };
                let summary = runner.run(&ctx, &ledger).await?;
                if !summary.applied.is_empty() {
                    eprintln!(
                        "[index] applied {} schema migration(s): {:?}",
                        summary.applied.len(),
                        summary.applied
                    );
                }
            }

            // ── Tantivy FTS ────────────────────────────────────────────
            // Opens AFTER migrations so v103 rebuilds are visible here.
            let fts_dir = data_dir.join("fts");
            emit!("fts_start", "Öffne Volltext-Index (Tantivy) …", 75);
            let fts = Arc::new(FtsIndex::open_or_create(&fts_dir)?);
            emit!("fts_done", "Volltext-Index bereit", 90);

            let mut engine_inner = SearchEngine::new(
                fts.clone(),
                local.clone(),
                embedder_arc.clone(),
            );
            if let Some(ref h) = reranker_handle {
                engine_inner = engine_inner.with_reranker(h.clone(), config.rerank_top_n);
            } else if config.use_embedder_as_reranker && embedder_arc.is_some() {
                // P13.5 follow-up — bi-encoder fallback.  Only flips
                // on when the user has NOT installed a dedicated
                // cross-encoder reranker (the `else if` branch
                // guarantees it).  Reuses the loaded dense embedder
                // → no extra model download.  `rerank_top_n` comes
                // from the same IndexConfig field the cross-encoder
                // path uses, so users tune the candidate window
                // once and both paths honour it.
                engine_inner = engine_inner.with_embedder_as_reranker(true, config.rerank_top_n);
            }
            // Stage Z — script-aware multilingual reranker.  Independent of
            // the primary reranker; both can be active simultaneously.
            if let Some(ref h) = reranker_multilingual_handle {
                engine_inner = engine_inner.with_multilingual_reranker(h.clone(), config.rerank_top_n);
            }
            let engine = Arc::new(engine_inner);
            let pipeline = Arc::new(
                IngestPipeline::new(
                    fts.clone(),
                    local.clone(),
                    embedder_arc.clone(),
                    IngestConfig { text_only: !config.use_vector, source_verify: config.source_verify, ..Default::default() },
                )
                .with_ner(ner_handle.clone()),
            );
            emit!("recovery", "Recovering interrupted index updates …", 95);
            pipeline.ensure_ready().await?;
            let backend: Arc<dyn IndexBackend> = local.clone();

            emit!("done", "Index bereit", 100);

            Ok(IndexState {
                backend: Some(backend),
                local: Some(local),
                fts: Some(fts),
                embedder: embedder_arc,
                engine: Some(engine),
                pipeline: Some(pipeline),
                reranker: reranker_handle,
                config,
                remote_queue_depth: 0,
                initializing: false,
                mounted_cidx: None,
                mounted_cidx_path: None,
                mounted_cidx_fts: None,
            })
        }
    }
}

// ── P12 — cloud-backup reverse lookup ────────────────────────────────────────

/// Look up a file's cross-tier availability in cloud-backup's manifest SQLite.
/// Reads `source_files` + `archives` to determine where the file lives:
/// local (original_path exists on disk), VPS (archived), cloud (replicated).
///
/// `file_hash`       — from the `crisp+cb-archive://` URI
/// `manifest_db_path` — path to cloud-backup's SQLite database
///
/// Returns `{ original_path, local: bool, vps_archive_id: int|null, status: str }`
#[tauri::command]
pub async fn index_lookup_cb_file(
    manifest_db_path: String,
    file_hash: String,
) -> Result<serde_json::Value, String> {
    use rusqlite::{Connection, OpenFlags};

    let db_path = std::path::PathBuf::from(&manifest_db_path);
    if !db_path.exists() {
        return Err(format!("manifest DB not found: {}", db_path.display()));
    }

    tokio::task::spawn_blocking(move || {
        use rusqlite::OptionalExtension;
        let conn = Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .map_err(|e| format!("open: {e}"))?;

        // Look up source_files by hash.
        let row: Option<(String, i64, f64, String, Option<i64>)> = conn.query_row(
            "SELECT file_path, file_size_bytes, modified_time, status, archived_in
             FROM source_files WHERE file_hash = ?1 LIMIT 1",
            [&file_hash],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        ).optional().map_err(|e| format!("query: {e}"))?;

        let Some((original_path, size, mtime, status, archived_in)) = row else {
            return Ok(serde_json::json!({
                "found": false,
                "file_hash": file_hash,
            }));
        };

        // Check local availability.
        let local_available = std::path::Path::new(&original_path).exists();

        // If archived, fetch full archive row: filename, cloud-upload status, remote path.
        // The `archives` table records:
        //   archive_filename — the .7z name on the VPS
        //   upload_verified  — 1 once the cloud round-trip checksum verified
        //   remote_path      — the Internxt blob path (when uploaded)
        //   local_deleted    — 1 once the original VPS-side file was pruned
        let archive_meta: Option<(Option<String>, i64, Option<String>, i64)> =
            if let Some(aid) = archived_in {
                conn.query_row(
                    "SELECT archive_filename, upload_verified, remote_path, local_deleted
                     FROM archives WHERE archive_id = ?1 LIMIT 1",
                    [aid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                ).optional().map_err(|e| format!("archives query: {e}"))?
            } else {
                None
            };

        let (archive_filename, cloud_uploaded, remote_path, vps_local_deleted) =
            match archive_meta {
                Some((f, v, r, d)) => (f, v != 0, r, d != 0),
                None               => (None, false, None, false),
            };

        Ok(serde_json::json!({
            "found": true,
            "file_hash": file_hash,
            "original_path": original_path,
            "file_size_bytes": size,
            "modified_time": mtime,
            "status": status,
            "local_available": local_available,
            "archived_in": archived_in,
            "archive_filename": archive_filename,
            // P12 — Internxt cloud tier:
            "cloud_uploaded": cloud_uploaded,        // file's archive is verified in Internxt
            "remote_path": remote_path,              // Internxt path of the archive
            "vps_local_deleted": vps_local_deleted,  // VPS-side .7z was pruned (cloud-only)
        }))
    })
    .await
    .map_err(|e| format!("spawn: {e}"))?
}

// ── .cidx mount / browse ─────────────────────────────────────────────────────

/// Mount a `.cidx` archive for offline browse. Stores the read-only
/// `LocalIndex` in `IndexState.mounted_cidx`. Replaces any prior mount.
#[tauri::command]
pub async fn index_mount_cidx(state: State<'_, AppState>, path: String) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.mount_cidx", serde_json::json!({"surface":"gui"}));
    let result = index_mount_cidx_inner(state, path).await;
    crate::index::finish_logged(log, result, "mount_failed", |report| serde_json::json!({"count": report["docs"].as_u64()}))
}

async fn index_mount_cidx_inner(state: State<'_, AppState>,
    path: String) -> Result<serde_json::Value, String> {
    let cidx_path = std::path::PathBuf::from(&path);
    let idx = crate::index::LocalIndex::open_cidx(&cidx_path)
        .await
        .map_err(|e| e.to_string())?;
    let docs   = idx.count_docs().await.map_err(|e| e.to_string())?;
    let chunks = idx.count().await.map_err(|e| e.to_string())?;

    // Load FTS companion if present.
    let fts_dir = cidx_path.join("fts");
    let fts = if fts_dir.exists() {
        crate::index::FtsIndex::open_or_create(&fts_dir).ok().map(std::sync::Arc::new)
    } else {
        None
    };
    let has_fts = fts.is_some();

    {
        let mut lock = state.index.lock().await;
        lock.mounted_cidx      = Some(std::sync::Arc::new(idx));
        lock.mounted_cidx_path = Some(path.clone());
        lock.mounted_cidx_fts  = fts;
    }
    Ok(serde_json::json!({ "path": path, "docs": docs, "chunks": chunks, "has_fts": has_fts }))
}

/// Unmount the currently-mounted `.cidx`.
#[tauri::command]
pub async fn index_unmount_cidx(state: State<'_, AppState>) -> Result<(), String> {
    let mut lock = state.index.lock().await;
    lock.mounted_cidx      = None;
    lock.mounted_cidx_path = None;
    lock.mounted_cidx_fts  = None;
    drop(lock);
    crate::operation_log::OperationLog::start("index.unmount_cidx", serde_json::json!({"surface":"gui"}))
        .succeed(serde_json::Value::Null);
    Ok(())
}

/// Query documents from the mounted `.cidx`. Identical call shape to
/// `index_query_documents` so the frontend can reuse the same code path.
#[tauri::command]
pub async fn index_query_cidx_documents(
    state: State<'_, AppState>,
    filter: super::schema::DocumentFilter,
    sort: super::schema::SortSpec,
    page: super::schema::PageSpec,
) -> Result<super::schema::DocumentPage, String> {
    let cidx = state.index.lock().await.mounted_cidx.clone()
        .ok_or("No .cidx mounted — call index_mount_cidx first")?;
    cidx.query_documents(&filter, sort, page)
        .await
        .map_err(|e| e.to_string())
}

// ── P10 — failed-extraction CLI helpers ──────────────────────────────────────

/// List all documents that have an `extraction_failure` in their metadata.
/// `retryable_only` restricts to Timeout / Other reasons.
#[tauri::command]
pub async fn index_list_failed_extractions(
    state: State<'_, AppState>,
    retryable_only: Option<bool>,
) -> Result<Vec<serde_json::Value>, String> {
    let local = state.index.lock().await.local.clone()
        .ok_or("Local index not initialised")?;
    let rows = local
        .list_failed_extractions(retryable_only.unwrap_or(false))
        .await
        .map_err(|e| e.to_string())?;
    Ok(rows.iter().map(|r| serde_json::json!({
        "doc_id":       r.doc_id,
        "location_uri": r.location_uri,
        "filename":     r.filename,
        "reason":       r.reason,
        "retryable":    r.retryable,
    })).collect())
}

/// Clear `extraction_failure` for all retryable rows (Timeout / Other).
#[tauri::command]
pub async fn index_retry_all_failed(state: State<'_, AppState>) -> Result<usize, String> {
    let log = crate::operation_log::OperationLog::start("index.retry_all_failed", serde_json::json!({"surface":"gui"}));
    let result = index_retry_all_failed_inner(state).await;
    crate::index::finish_logged(log, result, "update_failed", |count| serde_json::json!({"count": count}))
}

async fn index_retry_all_failed_inner(state: State<'_, AppState>) -> Result<usize, String> {
    let local = state.index.lock().await.local.clone()
        .ok_or("Local index not initialised")?;
    local.retry_all_failed_extractions().await.map_err(|e| e.to_string())
}

// ── P21 — CLI↔GUI parity: purge / skip-failed / l1-only-scan ────────────────

/// Purge the local Lance index down to `max_size` bytes.
/// `max_size` is a human string like "2G" / "500M".
/// When `dry_run` is true, no data is deleted — only the excess is reported.
#[tauri::command]
pub async fn index_purge(state: State<'_, AppState>, max_size: String, dry_run: bool) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.purge", serde_json::json!({"mode": if dry_run { "index.purge_dry_run" } else { "index.purge" }}));
    let result = index_purge_inner(state, max_size, dry_run).await;
    crate::index::finish_logged(log, result, "purge_failed", |report| serde_json::json!({"count": report["deleted_rows"].as_u64(), "bytes": report["bytes_reclaimed"].as_u64()}))
}

async fn index_purge_inner(state: State<'_, AppState>,
    max_size: String,
    dry_run: bool) -> Result<serde_json::Value, String> {
    let max_bytes = crate::cli::parse_size_str_pub(&max_size)?;
    let data_dir = state.data_dir.lock().await.clone()
        .ok_or("data_dir not set")?;
    let lance_dir = data_dir.join("lance");
    let current = super::local_index::dir_size_bytes(&lance_dir);
    if current <= max_bytes {
        return Ok(serde_json::json!({
            "status": "already_within_cap",
            "current_bytes": current,
            "max_bytes": max_bytes,
        }));
    }
    if dry_run {
        return Ok(serde_json::json!({
            "dry_run": true,
            "current_bytes": current,
            "max_bytes": max_bytes,
            "excess_bytes": current.saturating_sub(max_bytes),
        }));
    }
    let local = state.index.lock().await.local.clone()
        .ok_or("Local index not initialised")?;
    let (stripped, deleted, reclaimed) = local
        .purge_to_size(&lance_dir, max_bytes)
        .await
        .map_err(|e| e.to_string())?;
    Ok(serde_json::json!({
        "stripped_rows": stripped,
        "deleted_rows": deleted,
        "bytes_reclaimed": reclaimed,
        "final_bytes": super::local_index::dir_size_bytes(&lance_dir),
    }))
}

/// Persist an explicit user skip without discarding source/review metadata.
#[tauri::command]
pub async fn index_skip_all_failed(state: State<'_, AppState>) -> Result<usize, String> {
    let log = crate::operation_log::OperationLog::start("index.skip_all_failed", serde_json::json!({"surface":"gui"}));
    let result = index_skip_all_failed_inner(state).await;
    crate::index::finish_logged(log, result, "update_failed", |count| serde_json::json!({"count": count}))
}

async fn index_skip_all_failed_inner(state: State<'_, AppState>) -> Result<usize, String> {
    let local = state.index.lock().await.local.clone()
        .ok_or("Local index not initialised")?;
    local.skip_failed_extractions().await.map_err(|e| e.to_string())
}

/// Walk a local directory and write L1 (metadata-only) rows into the
/// index.  Mirrors the CLI `index l1-only` command for the GUI.
#[tauri::command]
pub async fn index_l1_only_scan(state: State<'_, AppState>, path: String, owner_id: Option<String>, follow_symlinks: Option<bool>) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.l1_scan", serde_json::json!({"surface":"gui"}));
    let result = index_l1_only_scan_inner(state, path, owner_id, follow_symlinks.unwrap_or(false)).await;
    crate::index::finish_logged(log, result, "scan_failed", |report| serde_json::json!({"files": report["scanned"].as_u64(), "completed": report["written"].as_u64()}))
}

async fn index_l1_only_scan_inner(state: State<'_, AppState>,
    path: String,
    owner_id: Option<String>,
    follow_symlinks: bool) -> Result<serde_json::Value, String> {
    use sha2::{Digest, Sha256};

    let data_dir = state.data_dir.lock().await.clone()
        .ok_or("data_dir not set")?;
    let root = std::path::PathBuf::from(&path);
    if !root.is_dir() {
        return Err(format!("not a directory: {path}"));
    }

    let owner = owner_id.unwrap_or_else(|| uuid::Uuid::nil().to_string());

    let local = crate::index::LocalIndex::open_or_create(&data_dir, 1024)
        .await
        .map_err(|e| e.to_string())?;
    let fts = crate::index::FtsIndex::open_or_create(&data_dir.join("fts"))
        .map_err(|e| e.to_string())?;
    let pipeline = crate::index::ingest::IngestPipeline::new(
        std::sync::Arc::new(fts),
        std::sync::Arc::new(local),
        None,
        crate::index::ingest::IngestConfig::default(),
    );

    let mut total_scanned = 0u64;
    let mut total_written = 0u64;

    let walk_root = root.clone();
    let walk = tokio::task::spawn_blocking(move || crate::fs_walk::collect_files(&walk_root, follow_symlinks))
        .await
        .map_err(|e| format!("folder walk failed: {e}"))?;
    for fp in walk.files {
        total_scanned += 1;

        let meta = match std::fs::metadata(&fp) {
            Ok(m) => m,
            Err(_) => continue,
        };
        if meta.len() == 0 { continue; }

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
                container: None,
            full_text: String::new(),
            full_text_md: String::new(),
            headings: Vec::new(),
            title: None,
            author: None,
            year: None,
            filename,
            ext,
            language: String::new(),
            source_hash: sha256,
            location_uri: loc.to_uri(),
            owner_id: owner.clone(),
            tags: Vec::new(),
            mtime_unix,
            images_indexed: false,
            file_size: Some(file_size),
            volume_id: crate::volume::volume_id_for_path(fp.as_path()),
            parent_dir,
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
        };

        if pipeline.ingest_document(raw).await.is_ok() {
            total_written += 1;
        }
    }

    Ok(serde_json::json!({
        "scanned": total_scanned,
        "written": total_written,
    }))
}

// ── P12 — cloud-backup L3 promotion via retrieve.py ──────────────────────────

/// Promote a `crisp+cb-archive://...` row to L3 by spawning `retrieve.py`
/// to download the file from cloud-backup's cheapest available tier, then
/// running the standard extraction + embedding pipeline on it.
///
/// `doc_id`           — the LanceDB doc_id to update
/// `original_path`    — the original file path stored in the cb-archive URI
///                      (used as the --search query for retrieve.py)
/// `retrieve_py_path` — absolute path to the cloud-backup `retrieve.py` script
/// `output_dir`       — where retrieve.py drops the restored file.
///                      Default: `{app_data_dir}/cb_retrieve/`
/// `owner_id`         — owner UUID (nil = single-user install)
///
/// Returns the IngestStats from the full L3 pipeline on success.
///
/// ## Developer-only (PLAN P36.4)
///
/// The transport here disqualifies the route from any shipped artifact: it
/// runs an interpreter chosen by `CRISPSORTER_PYTHON` against a script path
/// chosen by the *caller*, which is arbitrary code execution wearing a
/// Tauri command's clothes, and a spawn besides. So it is gated the same
/// way `images-crisplens-identify` is — off by default, named in no release
/// recipe, guarded by a test (`no_build_recipe_enables_dev_tools` in
/// `compliance.rs`) — plus a runtime opt-in, because a cargo feature alone
/// is one careless `--features` line away from shipping.
///
/// The functionality is wanted; the transport is what is wrong with it.
/// Porting it to speak to cb-api directly (as `sync::cloud_backup` already
/// does) is the real fix and is tracked in PLAN.md. Gating first is
/// deliberate: it unblocks the store submissions now, and a port done under
/// submission pressure is a port done badly.
#[tauri::command]
pub async fn index_promote_cb_archive(state: State<'_, AppState>, handle: tauri::AppHandle, doc_id: String, original_path: String, retrieve_py_path: String, output_dir: Option<String>, owner_id: Option<String>) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.promote_cb_archive", serde_json::json!({"surface":"gui"}));
    let result = index_promote_cb_archive_inner(state, handle, doc_id, original_path, retrieve_py_path, output_dir, owner_id).await;
    crate::index::finish_logged(log, result, "promote_failed", |_| serde_json::Value::Null)
}

async fn index_promote_cb_archive_inner(state: State<'_, AppState>,
    handle: tauri::AppHandle,
    doc_id: String,
    original_path: String,
    retrieve_py_path: String,
    output_dir: Option<String>,
    owner_id: Option<String>) -> Result<serde_json::Value, String> {
    ensure_dev_tools_enabled("index_promote_cb_archive")?;

    #[cfg(not(all(feature = "dev-tools", feature = "sidecars")))]
    {
        let _ = (state, handle, doc_id, original_path, retrieve_py_path, output_dir, owner_id);
        // Unreachable in practice — `ensure_dev_tools_enabled` already
        // returned above on any build without the feature. Present so the
        // spawn below genuinely does not exist in the artifact, rather than
        // existing behind a runtime `if`.
        Err(DEV_TOOLS_DISABLED.to_string())
    }

    #[cfg(all(feature = "dev-tools", feature = "sidecars"))]
    {
    use tauri::Manager;

    let owner = owner_id.unwrap_or_else(|| uuid::Uuid::nil().to_string());

    // Resolve output directory.
    let out_dir = if let Some(d) = output_dir {
        std::path::PathBuf::from(d)
    } else {
        handle.path().app_data_dir()
            .map_err(|e| format!("app data dir: {e}"))?
            .join("cb_retrieve")
    };
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("mkdir: {e}"))?;

    // Spawn retrieve.py — search by original_path, auto-restore first match.
    // Default interpreter is `python` (Miniconda's name on the user's box).
    // Override via CRISPSORTER_PYTHON env var on hosts where the interpreter
    // is `python3` or lives at an absolute path.
    let py = retrieve_py_path.clone();
    let search_q = original_path.clone();
    let out_arg = out_dir.to_string_lossy().into_owned();
    let py_interp = std::env::var("CRISPSORTER_PYTHON")
        .unwrap_or_else(|_| "python".to_owned());
    let retrieve_out = tokio::task::spawn_blocking(move || {
        std::process::Command::new(&py_interp)
            .args([&py, "-s", &search_q, "-y", "-o", &out_arg])
            .output()
    })
    .await
    .map_err(|e| format!("spawn: {e}"))?
    .map_err(|e| format!("retrieve.py: {e}"))?;

    if !retrieve_out.status.success() {
        let stderr = String::from_utf8_lossy(&retrieve_out.stderr);
        return Err(format!("retrieve.py failed: {}", stderr.trim()));
    }

    // Find the restored file in out_dir (newest file added).
    let basename = std::path::Path::new(&original_path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let restored_path = out_dir.join(&basename);
    if !restored_path.exists() {
        // Fallback: find newest file in out_dir.
        let newest = std::fs::read_dir(&out_dir)
            .ok()
            .and_then(|rd| {
                rd.filter_map(|e| e.ok())
                    .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                    .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())
            })
            .map(|e| e.path());
        if let Some(p) = newest {
            return promote_path(state, doc_id, p, owner, original_path, None).await;
        }
        return Err(format!("restored file not found at {}", restored_path.display()));
    }

    promote_path(state, doc_id, restored_path, owner, original_path, None).await
    }
}

/// Refused message for every dev-only route, so the frontend can match on
/// one string and the wording cannot drift between call sites.
const DEV_TOOLS_DISABLED: &str = "this route is a developer tool and is not \
    available in this build (cargo feature `dev-tools` plus \
    CRISPSORTER_DEV_TOOLS=1)";

/// Two locks, deliberately.
///
/// The cargo feature keeps the code out of the artifact; the environment
/// variable keeps it off even in a developer build that happened to enable
/// the feature. Either alone has a realistic failure mode — a `--features`
/// line copied while chasing a build error, or a shipped binary whose only
/// protection is a flag nobody set — and the point of a dev-only route is
/// that reaching it should take intent.
fn ensure_dev_tools_enabled(route: &str) -> Result<(), String> {
    if !cfg!(feature = "dev-tools") {
        return Err(DEV_TOOLS_DISABLED.to_string());
    }
    match std::env::var("CRISPSORTER_DEV_TOOLS").as_deref() {
        Ok("1") | Ok("true") => Ok(()),
        _ => Err(format!(
            "{route} needs CRISPSORTER_DEV_TOOLS=1 in the environment — \
             {DEV_TOOLS_DISABLED}"
        )),
    }
}

async fn promote_path(
    state: State<'_, AppState>,
    doc_id: String,
    restored_path: std::path::PathBuf,
    owner: String,
    original_path: String,
    location_uri: Option<String>,
) -> Result<serde_json::Value, String> {
    let pipeline = state.index.lock().await.pipeline.clone()
        .ok_or("No local ingest pipeline")?;
    let original = {
        let _consistent = pipeline.vector.read_guard(&pipeline.fts).await.map_err(|e| e.to_string())?;
        if pipeline.vector.document_occurrences(&doc_id).await.map_err(|e| e.to_string())?.len() > 1 {
            return Err("The legacy document identity refers to multiple sources. Reindex the selected owner and location before promoting its archive reference.".into());
        }
        pipeline.vector.fetch_document_summary(&doc_id).await.map_err(|e| e.to_string())?
    };
    if original.as_ref().is_some_and(|row| row.owner_id != owner) {
        return Err("The selected source belongs to another owner; refresh the source selection before promoting it".into());
    }
    let source_hash = fingerprint_local_source(&restored_path).await?;

    let extract_opts = state.bg_ingest.lock().await.ocr_options();
    let extracted = tokio::task::spawn_blocking({
        let p = restored_path.clone();
        move || crate::extractors::extract_text_from_path_with_opts(&p, extract_opts)
    }).await
    .map_err(|e| format!("extract join: {e}"))?
    .map_err(|e| format!("extract: {e}"))?;

    let loc = crate::index::location::FileLocation::Local {
        user_id: uuid::Uuid::parse_str(&owner).unwrap_or_else(|_| uuid::Uuid::nil()),
        machine_id: uuid::Uuid::nil(),
        path: std::path::PathBuf::from(&original_path),
    };

    let bg_meta = restored_path.metadata().ok();
    let raw = crate::index::ingest::RawDocument {
                container: crate::index::container_extract::from_extraction(&extracted).map_err(|error|error.to_string())?,
        full_text: crate::index::container_extract::indexed_text(&extracted).to_owned(),
        full_text_md: String::new(),
        headings: extracted.headings,
        title: original.as_ref().and_then(|row| row.title.clone()),
        author: original.as_ref().and_then(|row| row.author.clone()),
        year: original.as_ref().and_then(|row| row.year),
        filename: original.as_ref().and_then(|row| row.filename.clone())
            .unwrap_or_else(|| restored_path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()),
        ext: extracted.ext,
        language: extracted.language.or_else(|| original.as_ref().and_then(|row| row.language.clone())).unwrap_or_default(),
        source_hash,
        location_uri: location_uri.or_else(|| original.as_ref().map(|row| row.location_uri.clone()))
            .unwrap_or_else(|| loc.to_uri()),
        owner_id: owner,
        tags: original.as_ref().map(|row| row.tags.clone()).unwrap_or_default(),
        mtime_unix: bg_meta.as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        images_indexed: false,
        file_size: bg_meta.map(|m| m.len() as i64),
        volume_id: None,
        parent_dir: std::path::Path::new(&original_path)
            .parent()
            .and_then(|p| p.to_str())
            .map(|s| s.to_owned()),
        translated_text: extracted.translated_text,
        translated_to_lang: extracted.translated_to_lang,
        // P13.6 Step 7 — audio L2 from the symphonia probe inside
        // extractors::audio::extract.  None for non-audio extractors.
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
        url: None,
        embedding_omni: None,
        embedding_vit: None,
    };

    // A selected archive reference must remain that occurrence. The writer
    // checks the expected ID under its lease, including changes made while
    // extraction was running, before recording any mutation intent.
    let stats = if let Some(original) = &original {
        pipeline.ingest_verified_document_for_occurrence(raw, restored_path, original.doc_id.clone()).await
    } else {
        pipeline.ingest_verified_document(raw, restored_path).await
    }.map_err(|e| e.to_string())?;
    let indexed_doc_id = stats.doc_ids.first().cloned()
        .ok_or("The index writer did not return the committed document identity")?;
    Ok(serde_json::json!({
        "doc_id": indexed_doc_id,
        "chunks": stats.chunk_count,
        "embed_ms": stats.embed_time_ms,
    }))
}

// ── P12 — cloud-backup manifest import ───────────────────────────────────────

/// Import file metadata from a cloud-backup SQLite manifest database as L1
/// index rows. No file content is read — this is a filesystem-metadata-only
/// pass that makes the entire backup tree browsable in Übersicht instantly.
///
/// Queries `source_files` (original paths + sizes + mtimes + hashes) and
/// builds one L1 `DocumentChunk` per row with a `crisp+cb-archive://...`
/// or `crisp+local://...` URI depending on whether the file is archived.
///
/// Returns `{ ingested, skipped, errors }`.
#[tauri::command]
pub async fn index_ingest_cb_manifest(state: State<'_, AppState>, manifest_db_path: String, owner_id: Option<String>) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.ingest_cb_manifest", serde_json::json!({"surface":"gui"}));
    let result = index_ingest_cb_manifest_inner(state, manifest_db_path, owner_id).await;
    crate::index::finish_logged(log, result, "ingest_failed", |report| serde_json::json!({"completed": report["ingested"].as_u64(), "total": report["total_rows"].as_u64(), "failed": report["errors"].as_u64()}))
}

async fn index_ingest_cb_manifest_inner(state: State<'_, AppState>,
    manifest_db_path: String,
    owner_id: Option<String>) -> Result<serde_json::Value, String> {
    use rusqlite::{Connection, OpenFlags};

    let pipeline = state.index.lock().await.pipeline.clone()
        .ok_or("No local ingest pipeline initialised")?;
    let owner = owner_id.unwrap_or_else(|| uuid::Uuid::nil().to_string());

    // Open the cloud-backup SQLite read-only.
    let db_path = std::path::PathBuf::from(&manifest_db_path);
    if !db_path.exists() {
        return Err(format!("manifest DB not found: {}", db_path.display()));
    }
    let conn = tokio::task::spawn_blocking(move || {
        Connection::open_with_flags(db_path, OpenFlags::SQLITE_OPEN_READ_ONLY)
    })
    .await
    .map_err(|e| format!("spawn: {e}"))?
    .map_err(|e| format!("open sqlite: {e}"))?;

    // Pull all non-deleted source files.
    let rows: Vec<(String, i64, f64, Option<String>, Option<i64>)> =
        tokio::task::spawn_blocking(move || {
            let mut stmt = conn.prepare(
                "SELECT file_path, file_size_bytes, modified_time, file_hash, archived_in
                 FROM source_files
                 WHERE status NOT IN ('deleted','error')
                 ORDER BY file_path",
            )?;
            let rows = stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, f64>(2)?,
                        r.get::<_, Option<String>>(3)?,
                        r.get::<_, Option<i64>>(4)?,
                    ))
                })?
                .filter_map(|r| r.ok())
                .collect::<Vec<_>>();
            Ok::<_, rusqlite::Error>(rows)
        })
        .await
        .map_err(|e| format!("spawn: {e}"))?
        .map_err(|e| format!("query: {e}"))?;

    // Build L1FileEntry batch (64 at a time).
    let mut ingested = 0usize;
    let mut errors   = 0usize;
    const BATCH: usize = 64;

    let chunks = rows.chunks(BATCH);
    for chunk in chunks {
        let entries: Vec<crate::index::ingest::L1FileEntry> = chunk
            .iter()
            .map(|(path, size, mtime, hash, archived_in)| {
                let hash_str = hash.clone().unwrap_or_default();
                // doc_id: use hash; fall back to UUID if empty.
                let doc_id = if hash_str.is_empty() {
                    uuid::Uuid::new_v4().to_string()
                } else {
                    hash_str.clone()
                };
                // URI: crisp+cb-archive when archived, crisp+local otherwise.
                let location_uri = if let Some(archive_id) = archived_in {
                    crate::index::location::FileLocation::CbArchive {
                        archive_id: *archive_id,
                        file_hash: hash_str.clone(),
                        original_path: path.clone(),
                    }
                    .to_uri()
                } else {
                    crate::index::location::FileLocation::Local {
                        user_id: uuid::Uuid::parse_str(&owner)
                            .unwrap_or_else(|_| uuid::Uuid::nil()),
                        machine_id: uuid::Uuid::nil(),
                        path: std::path::PathBuf::from(path),
                    }
                    .to_uri()
                };

                let p = std::path::Path::new(path);
                let filename = p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let ext = p.extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_ascii_lowercase())
                    .unwrap_or_default();
                let parent_dir = p.parent()
                    .and_then(|d| d.to_str())
                    .unwrap_or("")
                    .to_owned();

                crate::index::ingest::L1FileEntry {
                    doc_id,
                    location_uri,
                    owner_id: owner.clone(),
                    filename,
                    ext,
                    source_hash: hash_str,
                    mtime_ms: (*mtime * 1000.0) as i64,
                    ctime_ms: 0,
                    size: *size,
                    parent_dir,
                    volume_id: None,
                }
            })
            .collect();

        match pipeline.ingest_l1(&entries).await {
            Ok(stats) => ingested += stats.chunk_count,
            Err(e) => {
                errors += 1;
                eprintln!("[cb-manifest] batch error: {e}");
            }
        }
    }

    Ok(serde_json::json!({
        "ingested": ingested,
        "total_rows": rows.len(),
        "errors": errors,
    }))
}

// ── P11/Pillar 5 — generic CloudDrive ingest + promote ───────────────────────

/// Walk a registered cloud drive and write **L1 metadata-only** rows to the
/// local index.  No file content is fetched; the user can hit "Promote to L3"
/// later via `index_promote_drive_archive` to download + extract a specific
/// file on demand.
///
/// `root_path` is the subroot inside the drive to walk (e.g. `/Documents`).
/// `allowed_exts` is a case-insensitive ext filter (without the dot); when
/// empty / None, every file is indexed.  `max_depth` caps recursion (`None`
/// = unbounded).
///
/// Returns `{ ingested, walked, errors }`.  `walked` is the count of file
/// entries the recursive walker emitted; `ingested` is how many made it
/// into LanceDB+Tantivy after L1FileEntry batches went through.
#[tauri::command]
pub async fn index_ingest_drive_manifest(state: State<'_, AppState>, drive_id: String, root_path: String, allowed_exts: Option<Vec<String>>, max_depth: Option<usize>, owner_id: Option<String>) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.ingest_drive_manifest", serde_json::json!({"surface":"gui"}));
    let result = index_ingest_drive_manifest_inner(state, drive_id, root_path, allowed_exts, max_depth, owner_id).await;
    crate::index::finish_logged(log, result, "ingest_failed", |report| serde_json::json!({"completed": report["ingested"].as_u64(), "files": report["walked"].as_u64(), "failed": report["errors"].as_u64()}))
}

async fn index_ingest_drive_manifest_inner(state: State<'_, AppState>,
    drive_id: String,
    root_path: String,
    allowed_exts: Option<Vec<String>>,
    max_depth: Option<usize>,
    owner_id: Option<String>) -> Result<serde_json::Value, String> {
    let pipeline = state.index.lock().await.pipeline.clone()
        .ok_or("No local ingest pipeline initialised")?;
    let owner = owner_id.unwrap_or_else(|| uuid::Uuid::nil().to_string());

    let data_dir = state.data_dir.lock().await.clone()
        .ok_or("data_dir not initialised")?;
    let proxy = crate::sync::tauri_commands::proxy_config_for_app_state(&state).await?;

    // Walk the drive on a blocking thread (CloudDrive ops are sync).
    let did = drive_id.clone();
    let root = root_path.clone();
    let allowed: std::collections::HashSet<String> = allowed_exts
        .unwrap_or_default()
        .into_iter()
        .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
        .collect();
    let walk_res = tokio::task::spawn_blocking(move || {
        let reg = crate::drives::DriveRegistry::open(&data_dir)
            .map_err(|e| format!("open registry: {e}"))?;
        let cfg = reg.drives.iter().find(|d| d.id == did)
            .ok_or_else(|| format!("drive '{did}' not found"))?
            .clone();
        let drive = crate::drives::DriveRegistry::instantiate_with_proxy(&cfg, &proxy)
            .map_err(|e| format!("instantiate drive: {e}"))?;
        let mut walk_errors: Vec<String> = Vec::new();
        let entries = crate::drives::walk(
            drive.as_ref(),
            std::path::Path::new(&root),
            max_depth,
            &mut |p, e| walk_errors.push(format!("{}: {e:#}", p.display())),
        );
        Ok::<_, String>((entries, walk_errors))
    })
    .await
    .map_err(|e| format!("walk join: {e}"))??;

    let (entries, walk_errors) = walk_res;
    let walked = entries.len();

    // Filter by extension and convert to L1FileEntry.
    let mut to_ingest: Vec<crate::index::ingest::L1FileEntry> = Vec::with_capacity(entries.len());
    for ent in &entries {
        let p = ent.path.clone();
        let ext = p.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !allowed.is_empty() && !allowed.contains(&ext) { continue; }

        let location_uri = crate::index::location::FileLocation::Drive {
            drive_id:    drive_id.clone(),
            remote_path: p.to_string_lossy().into_owned(),
        }
        .to_uri();

        let filename = p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let parent_dir = p.parent()
            .and_then(|d| d.to_str())
            .unwrap_or("")
            .to_owned();

        // doc_id = sha256(location_uri).  We never read the bytes during
        // manifest scan, so a content hash isn't available; the URI is
        // stable enough to dedupe within the drive.
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(location_uri.as_bytes());
        let doc_id = hex::encode(h.finalize());

        to_ingest.push(crate::index::ingest::L1FileEntry {
            doc_id,
            source_hash: String::new(),
            location_uri,
            owner_id: owner.clone(),
            filename,
            ext,
            parent_dir,
            size: ent.size.unwrap_or(0) as i64,
            mtime_ms: ent.mtime_unix.unwrap_or(0).saturating_mul(1000),
            ctime_ms: 0,
            volume_id: Some(format!("drive:{drive_id}")),
        });
    }

    let mut ingested = 0usize;
    let mut errors = walk_errors.len();
    const BATCH: usize = 64;
    for chunk in to_ingest.chunks(BATCH) {
        match pipeline.ingest_l1(chunk).await {
            Ok(stats) => ingested += stats.chunk_count,
            Err(e) => {
                errors += 1;
                eprintln!("[drive-ingest] batch error: {e}");
            }
        }
    }

    Ok(serde_json::json!({
        "ingested":   ingested,
        "walked":     walked,
        "errors":     errors,
        "walk_errors": walk_errors,
    }))
}

/// Fetch a file from a registered cloud drive and re-ingest it as L3
/// (full content + embeddings).  Mirrors `index_promote_cb_archive` but
/// uses the `CloudDrive` trait instead of cloud-backup's `retrieve.py`.
///
/// Triggered by the "Promote to L3" button in Übersicht's preview pane
/// when a `crisp+drive://...` row is open.
#[tauri::command]
pub async fn index_promote_drive_archive(state: State<'_, AppState>, handle: tauri::AppHandle, doc_id: String, drive_id: String, remote_path: String, owner_id: Option<String>) -> Result<serde_json::Value, String> {
    let log = crate::operation_log::OperationLog::start("index.promote_drive_archive", serde_json::json!({"surface":"gui"}));
    let result = index_promote_drive_archive_inner(&log, state, handle, doc_id, drive_id, remote_path, owner_id).await;
    crate::index::finish_logged(log, result, "promote_failed", |_| serde_json::Value::Null)
}

async fn index_promote_drive_archive_inner(log: &crate::operation_log::OperationLog, state: State<'_, AppState>,
    handle: tauri::AppHandle,
    doc_id: String,
    drive_id: String,
    remote_path: String,
    owner_id: Option<String>) -> Result<serde_json::Value, String> {
    use tauri::Manager;

    let owner = owner_id.unwrap_or_else(|| uuid::Uuid::nil().to_string());

    // Resolve a staging dir under app_data/drive_retrieve/.
    let out_dir = handle.path().app_data_dir()
        .map_err(|e| format!("app data dir: {e}"))?
        .join("drive_retrieve");
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("mkdir: {e}"))?;

    // Keep each transfer private through extraction/indexing and publish only
    // a complete, bounded provider stream into this per-request directory.
    let basename = std::path::Path::new(&remote_path).file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .ok_or_else(|| format!("remote path has no basename: {remote_path}"))?;
    let staging_dir = tempfile::tempdir_in(&out_dir).map_err(|e| format!("create staging directory: {e}"))?;
    let staged = staging_dir.path().join(&basename);

    // Fetch via the registered drive through the bounded transfer queue.
    // The queue runs the synchronous CloudDrive operation in spawn_blocking,
    // and retries transient provider failures before returning to promotion.
    let data_dir = state.data_dir.lock().await.clone()
        .ok_or("data_dir not initialised")?;
    let proxy = crate::sync::tauri_commands::proxy_config_for_app_state(&state).await?;
    let remote = remote_path.clone();
    let drive_location = crate::index::location::FileLocation::Drive {
        drive_id: drive_id.clone(), remote_path: remote_path.clone(),
    }.to_uri();
    let transfer_queue = state.transfer_queue.clone();
    let transfer = transfer_queue.submit_download_to_file(
        drive_id.clone(),
        std::path::PathBuf::from(&remote),
        staged.clone(),
        None,
        move |path, writer| {
            let reg = crate::drives::DriveRegistry::open(&data_dir)
                .map_err(|e| anyhow::anyhow!("open registry: {e}"))?;
            let cfg = reg.drives.iter().find(|d| d.id == drive_id)
                .ok_or_else(|| anyhow::anyhow!("drive '{}' not found", drive_id))?
                .clone();
            let drive = crate::drives::DriveRegistry::instantiate_with_proxy(&cfg, &proxy)
                .map_err(|e| anyhow::anyhow!("instantiate drive: {e}"))?;
            drive.read_file_to_writer(path, writer)
                .map_err(|e| anyhow::anyhow!("read_file_to_writer: {e:#}"))
        },
    );
    log.step("downloading", serde_json::Value::Null);
    match transfer.handle.await {
        Ok(Ok(_)) => {},
        Ok(Err(e)) => return Err(format!("drive read: {e:#}")),
        Err(e) => return Err(format!("drive read queue task: {e}")),
    };

    // Preserve the registered-drive URI so the result remains retrievable.
    log.step("writing", serde_json::Value::Null);
    promote_path(state, doc_id, staged, owner, remote_path, Some(drive_location)).await
}

// ── Volume helpers ────────────────────────────────────────────────────────────

/// List all currently-mounted volumes with their stable UUID, mount point,
/// and human label. Used by the frontend to:
///   1. Show "drive plugged in / unplugged" status next to catalog entries.
///   2. Build the `volume_ids` allowlist for `index_query_documents` so
///      search results from unmounted drives can be hidden.
///
/// Returns an empty array on platforms where the helper isn't available or
/// any OS call fails — frontend falls back to "no per-volume filter".
#[tauri::command]
pub fn index_list_mounted_volumes() -> Vec<crate::volume::MountedVolume> {
    crate::volume::list_mounted_volumes()
}

/// Resolve a filesystem path to its volume's stable UUID (diskutil UUID on
/// macOS, blkid UUID on Linux, VolumeSerialNumber on Windows).
///
/// Returns `None` when:
///   * `path` does not currently exist (drive not mounted)
///   * the volume has no UUID (tmpfs, some network shares)
///   * the platform helper fails
///
/// Intended for one-time capture at catalog-creation or scan time so the
/// UUID can be stored in `RegisteredCatalog.volumeId` for later offline use.
#[tauri::command]
pub fn index_volume_id_for_path(path: String) -> Option<String> {
    crate::volume::volume_id_for_path(std::path::Path::new(&path))
}

// ── Private helpers ───────────────────────────────────────────────────────────

async fn embed_query(
    embedder: Option<std::sync::Arc<tokio::sync::Mutex<super::Embedder>>>,
    text: &str,
) -> Result<Vec<f32>, String> {
    use super::embedder::EmbedRole;
    let embedder = embedder.ok_or("Embedder not available for remote query embedding")?;
    let mut emb = embedder.lock().await;
    let dense = emb
        .embed_dense(vec![text.to_owned()], EmbedRole::Query)
        .map_err(|e| e.to_string())?;
    dense
        .vectors
        .into_iter()
        .next()
        .ok_or_else(|| "Embedder returned no vectors".to_owned())
}

// ── Per-file document tools (GUI surface for the `ocr`/`kie`/`table` CLI) ─────
//
// These wrap the same underlying CrispEmbed-backed functions the CLI uses, so
// the GUI "Doc tools" buttons in IndexSearch produce byte-identical artifacts.
// All resolve a `location_uri` to a local path (cloud-drive rows must be
// downloaded first) and run the heavy work on a blocking thread.

/// Result of [`tool_ocr_export`]: a structured/searchable artifact written
/// beside the source file.
#[derive(serde::Serialize)]
pub struct OcrExportResult {
    pub saved_path: String,
    pub bytes: usize,
    pub pages: usize,
    pub format: String,
}

/// Export a file's OCR as txt / hOCR / ALTO / searchable PDF / PDF-A, written
/// beside the source as `<stem>.ocr.<ext>`. Reuses the user's persisted Smart
/// OCR Pipeline config (Settings → Smart OCR Pipeline), so dewarp / restore /
/// super-resolution / layout choices apply. GUI surface for `crispsorter ocr
/// --render`.
#[tauri::command]
pub async fn tool_ocr_export(
    state: State<'_, AppState>,
    location_uri: String,
    format: String,
    pdfa: bool,
    stamp_text: Option<String>,
) -> Result<OcrExportResult, String> {
    use crate::extractors::ocr_render::OcrOutputFormat;
    let log=crate::operation_log::OperationLog::start("ocr.tool_export",serde_json::json!({"surface":"gui","format":format}));
    let result: Result<OcrExportResult,String> = async {
    log.step("validating",serde_json::Value::Null);

    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| {
            format!("location_uri does not map to a local path: {location_uri} (download cloud files first)")
        })?;
    if !path.exists() {
        return Err(format!("file not present on disk: {}", path.display()));
    }
    let fmt = OcrOutputFormat::from_name(&format)
        .ok_or_else(|| format!("unknown render format: {format}"))?;

    let extract_opts = state.bg_ingest.lock().await.requested_ocr_options();

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output")
        .to_string();
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let out_path = parent.join(format!("{stem}.ocr.{}", fmt.ext()));

    let out2 = out_path.clone();
    log.step("recognizing_and_writing",serde_json::Value::Null);
    let (bytes_written, n_pages) = tokio::task::spawn_blocking(
        move || -> Result<(usize, usize), String> {
            let (mut bytes, pages) = if fmt == OcrOutputFormat::Text {
                let doc = crate::extractors::extract_text_from_path_with_opts(&path, extract_opts)
                    .map_err(|e| format!("OCR failed: {e:#}"))?;
                (doc.full_text.into_bytes(), 1usize)
            } else {
                let (cfg, _) = crate::extractors::ocr_policy::resolve_extraction_config(&extract_opts)
                    .map_err(|e| e.to_string())?;
                let pages = crate::extractors::ocr_render::render_pages_from_file(&path, &ext, &cfg)?;
                let n = pages.len();
                let bytes = crate::extractors::ocr_render::render(&pages, fmt, pdfa)
                    .map_err(|e| format!("render failed: {e:#}"))?;
                (bytes, n)
            };
            if let Some(text)=stamp_text.filter(|text|!text.is_empty()) {
                if fmt==OcrOutputFormat::Pdf {
                    let staging=tempfile::tempdir().map_err(|error|format!("Stage PDF watermark: {error}"))?;
                    let original=staging.path().join("source.pdf");
                    let stamped=staging.path().join("stamped.pdf");
                    std::fs::write(&original,&bytes).map_err(|error|format!("Stage PDF watermark: {error}"))?;
                    let config=crate::pdf_ops::WatermarkConfig {text,font_size:10.0,angle:0.0,opacity:0.5,color:[0.3,0.3,0.3]};
                    crate::pdf_ops::add_watermark(&original,&config,None,&stamped)?;
                    bytes=std::fs::read(stamped).map_err(|error|format!("Read stamped PDF: {error}"))?;
                }
            }
            crate::ocr_atomic_output::atomic_write(&out2,&bytes,true)?;
            Ok((bytes.len(), pages))
        },
    )
    .await
    .map_err(|e| format!("ocr export join error: {e}"))??;

    Ok(OcrExportResult {
        saved_path: out_path.display().to_string(),
        bytes: bytes_written,
        pages: n_pages,
        format: if pdfa && fmt == OcrOutputFormat::Pdf {
            "pdfa".to_string()
        } else {
            format
        },
    })
    }.await;
    match &result {Ok(export)=>log.succeed(serde_json::json!({"bytes":export.bytes,"pages":export.pages})),Err(_)=>log.fail("export_failed")}
    result
}

/// One extracted key-information field.
#[derive(serde::Serialize)]
pub struct KieFieldDto {
    pub label: String,
    pub value: String,
    pub score: f32,
}

fn requested_tool_ocr_options(
    saved: crate::extractors::ExtractOptions,
    config: Option<crate::extractors::OcrPipelineConfig>,
) -> crate::extractors::ExtractOptions {
    // A Workbench request carries its complete project policy. Do not mix a
    // later global tier/script into that snapshot; omitted configs inherit it.
    let mut options = match config {
        Some(config) => crate::extractors::ExtractOptions { ocr_pipeline: config, ..Default::default() },
        None => saved,
    };
    options.try_ocr = true;
    options.ocr_pdf_min_chars = usize::MAX;
    options
}

/// Key-information extraction over a single file. With `lilt`, runs layout-aware
/// LiLT token classification directly on the image; otherwise OCRs the document
/// and runs zero-shot GLiNER NER over the text. Empty `labels` falls back to the
/// labels configured under Settings → NER. GUI surface for `crispsorter kie`.
#[tauri::command]
pub async fn tool_kie_extract(
    state: State<'_, AppState>,
    location_uri: String,
    labels: Vec<String>,
    threshold: Option<f32>,
    lilt: bool,
    lilt_model: Option<String>,
    config: Option<crate::extractors::OcrPipelineConfig>,
) -> Result<Vec<KieFieldDto>, String> {
    let log=crate::operation_log::OperationLog::start("ocr.kie",serde_json::json!({"surface":"gui","kind":"fields"}));
    let result: Result<Vec<KieFieldDto>,String> = async {
    log.step("validating",serde_json::Value::Null);
    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| {
            format!("location_uri does not map to a local path: {location_uri} (download cloud files first)")
        })?;
    if !path.exists() {
        return Err(format!("file not present on disk: {}", path.display()));
    }

    // Default labels + threshold + model come from the persisted NER settings.
    let (cfg_labels, ner_model, ner_threshold) = {
        let lock = state.index.lock().await;
        (
            lock.config.ner_labels.clone(),
            lock.config.ner_model.clone(),
            lock.config.ner_threshold,
        )
    };
    let labels = if labels.is_empty() { cfg_labels } else { labels };
    if labels.is_empty() {
        return Err("no KIE labels given and Settings → NER has none configured".to_string());
    }
    let thr = threshold.unwrap_or(ner_threshold);
    let opts = requested_tool_ocr_options(state.bg_ingest.lock().await.ocr_options(), config);

    let fields: Vec<(String, String, f32)> = if lilt || lilt_model.is_some() {
        let (config, warnings) = crate::extractors::ocr_policy::resolve_lilt_config(&opts)?;
        log.step("policy_resolved",serde_json::json!({"engine":config.engine,"count":labels.len()}));
        if !warnings.is_empty() {log.warn("policy_warnings",serde_json::json!({"warnings":warnings.len()}));}
        let path2 = path.clone();
        let labels2 = labels.clone();
        tokio::task::spawn_blocking(move || {
            crate::extractors::ocr_crispembed::kie_extract_lilt_with_config(
                &path2,
                &labels2,
                thr,
                lilt_model.as_deref(),
                &config,
            )
        })
        .await
        .map_err(|e| format!("kie join error: {e}"))?
        .map_err(|e| format!("LiLT KIE failed: {e:#}"))?
    } else {
        // GLiNER path: OCR → NER over the extracted text.
        let data_dir = state
            .data_dir
            .lock()
            .await
            .clone()
            .ok_or_else(|| "index not initialised (no data_dir)".to_string())?;
        let cache_dir = {
            let lock = state.index.lock().await;
            super::resolve_model_cache_dir(&lock.config, &data_dir)
        };
        let model = ner_model.unwrap_or_default();
        let path2 = path.clone();
        let doc = tokio::task::spawn_blocking(move || {
            crate::extractors::extract_text_from_path_with_opts(&path2, opts)
        })
        .await
        .map_err(|e| format!("extract join error: {e}"))?
        .map_err(|e| format!("extract failed: {e:#}"))?;
        if doc.full_text.trim().is_empty() {
            return Err("no text extracted from document".to_string());
        }
        let handle =
            crate::index::ner::NerHandle::new(model, labels, thr, 0, 200_000, cache_dir);
        log.step("extracting_fields",serde_json::Value::Null);
        handle.extract_fields(&doc.full_text).await
    };

    Ok(fields
        .into_iter()
        .map(|(label, value, score)| KieFieldDto { label, value, score })
        .collect())
    }.await;
    match &result {Ok(fields)=>log.succeed(serde_json::json!({"results":fields.len()})),Err(_)=>log.fail("field_extraction_failed")}
    result
}

/// Result of [`tool_table_extract`]: detected grid + HTML, optionally saved.
#[derive(serde::Serialize)]
pub struct TableExtractResult {
    pub rows: i32,
    pub cols: i32,
    pub html: String,
    pub saved_path: Option<String>,
}

/// Parse a table image into HTML (and report its grid dimensions). When `save`,
/// writes `<stem>.table.html` beside the source. GUI surface for `crispsorter
/// table`.
#[tauri::command]
pub async fn tool_table_extract(
    state: State<'_, AppState>,
    location_uri: String,
    ocr_model: Option<String>,
    save: bool,
    config: Option<crate::extractors::OcrPipelineConfig>,
) -> Result<TableExtractResult, String> {
    let log=crate::operation_log::OperationLog::start("ocr.tool_table",serde_json::json!({"surface":"gui","kind":"table"}));
    let result: Result<TableExtractResult,String> = async {
    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| {
            format!("location_uri does not map to a local path: {location_uri} (download cloud files first)")
        })?;
    if !path.exists() {
        return Err(format!("file not present on disk: {}", path.display()));
    }

    let options = requested_tool_ocr_options(state.bg_ingest.lock().await.ocr_options(), config);
    let (config, warnings) = crate::extractors::ocr_policy::resolve_table_config(&options)?;
    log.step("policy_resolved",serde_json::json!({"engine":config.engine}));
    if !warnings.is_empty() {log.warn("policy_warnings",serde_json::json!({"warnings":warnings.len()}));}
    let path2 = path.clone();
    let (rows, cols, html) = tokio::task::spawn_blocking(
        move || -> Result<(i32, i32, String), String> {
            crate::extractors::ocr_crispembed::table_extract_with_config(&path2, ocr_model.as_deref(), &config)
                .map_err(|e| format!("table parse failed: {e:#}"))
        },
    )
    .await
    .map_err(|e| format!("table join error: {e}"))??;

    let saved_path = if save {
        log.step("writing",serde_json::json!({"bytes":html.len()}));
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("table")
            .to_string();
        let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let out = parent.join(format!("{stem}.table.html"));
        crate::ocr_atomic_output::atomic_write(&out,html.as_bytes(),true)?;
        Some(out.display().to_string())
    } else {
        None
    };

    Ok(TableExtractResult { rows, cols, html, saved_path })
    }.await;
    match &result {Ok(table)=>log.succeed(serde_json::json!({"rows":table.rows,"cols":table.cols,"saved":table.saved_path.is_some()})),Err(_)=>log.fail("table_extraction_failed")}
    result
}

/// P26.3 — Convert an HTML table to CSV.
/// Parses `<tr>`/`<td>`/`<th>` tags and emits RFC 4180 CSV.
#[tauri::command]
pub async fn tool_table_to_csv(
    html: String,
) -> Result<String, String> {
    Ok(html_table_to_csv(&html))
}

/// Parse an HTML table into CSV rows.
fn html_table_to_csv(html: &str) -> String {
    let mut csv = String::new();
    // Split on <tr> tags
    for row_chunk in html.split("<tr") {
        if !row_chunk.contains("<td") && !row_chunk.contains("<th") {
            continue;
        }
        let mut cells = Vec::new();
        // Split on <td> or <th> tags
        for cell_chunk in row_chunk.split(|_c| false).into_iter().chain(
            // Custom splitting: find each <td...> or <th...> and extract inner text
            std::iter::empty()
        ) {
            let _ = cell_chunk;
        }
        // Re-implement: scan for <td or <th, extract text until </td> or </th>
        let mut pos = 0;
        let bytes = row_chunk.as_bytes();
        while pos < bytes.len() {
            // Find <td or <th
            let td_pos = row_chunk[pos..].find("<td").or_else(|| row_chunk[pos..].find("<th"));
            let Some(rel) = td_pos else { break };
            let start = pos + rel;
            // Skip past the opening tag's >
            let tag_end = row_chunk[start..].find('>');
            let Some(te) = tag_end else { break };
            let content_start = start + te + 1;
            // Find closing tag
            let close = row_chunk[content_start..].find("</td").or_else(|| row_chunk[content_start..].find("</th"));
            let content_end = match close {
                Some(c) => content_start + c,
                None => row_chunk.len(),
            };
            let cell_text = strip_tags(&row_chunk[content_start..content_end]).trim().to_string();
            cells.push(cell_text);
            pos = content_end + 5; // skip past </td> or </th>
        }
        if !cells.is_empty() {
            let escaped: Vec<String> = cells.iter().map(|c| {
                if c.contains(',') || c.contains('"') || c.contains('\n') {
                    format!("\"{}\"", c.replace('"', "\"\""))
                } else {
                    c.clone()
                }
            }).collect();
            csv.push_str(&escaped.join(","));
            csv.push('\n');
        }
    }
    csv
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        if c == '<' { in_tag = true; continue; }
        if c == '>' { in_tag = false; continue; }
        if !in_tag { out.push(c); }
    }
    out
}

#[cfg(test)]
mod table_csv_tests {
    use super::*;

    #[test]
    fn html_table_to_csv_basic() {
        let html = "<table>\
                    <tr><th>Name</th><th>Age</th></tr>\
                    <tr><td>Alice</td><td>30</td></tr>\
                    </table>";
        let csv = html_table_to_csv(html);
        assert!(csv.contains("Name,Age"), "header row missing; csv: {csv:?}");
        assert!(csv.contains("Alice,30"), "data row missing; csv: {csv:?}");
    }

    #[test]
    fn html_table_to_csv_escapes_commas() {
        // A cell containing a comma must be wrapped in double-quotes per RFC 4180.
        let html = "<table><tr><td>Smith, John</td><td>42</td></tr></table>";
        let csv = html_table_to_csv(html);
        assert!(
            csv.contains("\"Smith, John\""),
            "comma in cell should be quoted; csv: {csv:?}"
        );
    }
}

// ── Math OCR tool ───────────────────────────────────────────────────────────

// ── Batch KIE → CSV (P25.6) ──────────────────────────────────────────────────

/// One row in the batch-KIE output: filename + extracted fields.
#[derive(serde::Serialize)]
pub struct BatchKieRow {
    pub filename: String,
    pub fields: Vec<KieFieldDto>,
}

fn batch_kie_supports_path(path: &std::path::Path) -> bool {
    path.extension().and_then(|ext| ext.to_str()).is_some_and(|ext| {
        let ext = ext.to_ascii_lowercase();
        crate::extractors::supported(&ext) || crate::images::is_image_ext(&ext)
    })
}

/// Run KIE (key-information extraction) across all supported files in a folder.
/// Returns one row per file with the extracted field values, plus a CSV string
/// that can be saved to disk.
#[tauri::command]
pub async fn tool_batch_kie(
    state: State<'_, AppState>,
    folder: String,
    labels: Vec<String>,
    threshold: Option<f32>,
) -> Result<(Vec<BatchKieRow>, String), String> {
    let log=crate::operation_log::OperationLog::start("ocr.batch_kie",serde_json::json!({"surface":"gui","kind":"fields"}));
    let result: Result<(Vec<BatchKieRow>,String),String> = async {
    let dir = std::path::PathBuf::from(&folder);
    if !dir.is_dir() {
        return Err(format!("not a directory: {folder}"));
    }

    let (cfg_labels, ner_model, ner_threshold) = {
        let lock = state.index.lock().await;
        (
            lock.config.ner_labels.clone(),
            lock.config.ner_model.clone(),
            lock.config.ner_threshold,
        )
    };
    let labels = if labels.is_empty() { cfg_labels } else { labels };
    if labels.is_empty() {
        return Err("no KIE labels given and Settings → NER has none configured".to_string());
    }
    let thr = threshold.unwrap_or(ner_threshold);

    let data_dir = state.data_dir.lock().await
        .clone()
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let cache_dir = {
        let lock = state.index.lock().await;
        super::resolve_model_cache_dir(&lock.config, &data_dir)
    };
    let model = ner_model;

    // Collect supported files
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|error| format!("Reading KIE folder: {error}"))? {
        let path = entry.map_err(|error| format!("Reading KIE folder entry: {error}"))?.path();
        if path.is_file() && batch_kie_supports_path(&path) {
            files.push(path);
        }
    }
    files.sort();

    let mut rows: Vec<BatchKieRow> = Vec::new();
    let extract_opts = state.bg_ingest.lock().await.requested_ocr_options();

    for (index,file) in files.iter().enumerate() {
        log.step("extracting_file",serde_json::json!({"count":index+1,"total":files.len()}));
        let path2 = file.clone();
        let labels2 = labels.clone();
        let cache2 = cache_dir.clone();
        let model2 = model.clone();
        let opts = extract_opts.clone();

        let fields = tokio::task::spawn_blocking(move || -> Result<Vec<(String, String, f32)>, String> {
            let doc = crate::extractors::extract_text_from_path_with_opts(&path2, opts)
                .map_err(|error| format!("Extracting {} for KIE: {error:#}", path2.display()))?;
            if doc.full_text.trim().is_empty() {
                return Ok(vec![]);
            }
            let handle = crate::index::ner::NerHandle::new(
                model2.unwrap_or_default(), labels2, thr, 0, 200_000, cache2,
            );
            // Block on the async extract_fields from a sync context
            Ok(tokio::runtime::Handle::current()
                .block_on(handle.extract_fields(&doc.full_text)))
        })
        .await
        .map_err(|e| format!("kie join error: {e}"))??;

        let filename = file.file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("?")
            .to_string();

        rows.push(BatchKieRow {
            filename,
            fields: fields
                .into_iter()
                .map(|(label, value, score)| KieFieldDto { label, value, score })
                .collect(),
        });
    }

    // Build CSV
    let mut csv = String::new();
    // Header: filename + one column per label
    csv.push_str("filename");
    for label in &labels {
        csv.push(',');
        csv.push_str(&csv_escape(label));
    }
    csv.push('\n');

    for row in &rows {
        csv.push_str(&csv_escape(&row.filename));
        for label in &labels {
            csv.push(',');
            let val = row.fields.iter()
                .find(|f| f.label == *label)
                .map(|f| f.value.as_str())
                .unwrap_or("");
            csv.push_str(&csv_escape(val));
        }
        csv.push('\n');
    }

    Ok((rows, csv))
    }.await;
    match &result {Ok((rows,csv))=>log.succeed(serde_json::json!({"results":rows.len(),"bytes":csv.len()})),Err(_)=>log.fail("batch_field_extraction_failed")}
    result
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Recognize a mathematical formula in an image and return the LaTeX string.
/// Mirrors the CLI `math-ocr` command for the GUI tool-palette.
#[tauri::command]
pub async fn tool_math_ocr(
    location_uri: String,
    model: Option<String>,
) -> Result<Option<String>, String> {
    let log=crate::operation_log::OperationLog::start("ocr.math",serde_json::json!({"surface":"gui","kind":"formula"}));
    let result: Result<Option<String>,String> = async {
    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| format!("not a local path: {location_uri}"))?;
    if !path.exists() {
        return Err(format!("file not found: {}", path.display()));
    }
    let result = tokio::task::spawn_blocking(move || {
        if let Some(ref m) = model {
            crate::extractors::math_ocr::recognize_formula_with_model(&path, m)
        } else {
            crate::extractors::math_ocr::recognize_formula(&path)
        }
    })
    .await
    .map_err(|e| format!("join error: {e}"))?
    .map_err(|e| format!("math OCR failed: {e:#}"))?;
    Ok(result)
    }.await;
    match &result {Ok(formula)=>log.succeed(serde_json::json!({"characters":formula.as_ref().map_or(0,|s|s.chars().count())})),Err(_)=>log.fail("formula_recognition_failed")}
    result
}

// ── OCR Workbench (interactive proofreading screen) ──────────────────────────
//
// Commands powering the user-steered OCR review loop: open a doc into per-page
// images, OCR a page into regions+confidence, produce the cleaned image to
// compare against, and save corrected results (export / re-ingest / sidecar).

/// Resolve a location_uri to a present local path (shared by the commands below).
fn workbench_resolve(location_uri: &str) -> Result<std::path::PathBuf, String> {
    let path = crate::images::tauri_commands::location_uri_to_local_path(location_uri)
        .ok_or_else(|| format!("location_uri does not map to a local path: {location_uri}"))?;
    if !path.exists() {
        return Err(format!("file not present on disk: {}", path.display()));
    }
    Ok(path)
}

/// Per-document page list returned by [`ocr_doc_open`].
#[derive(serde::Serialize)]
pub struct OcrDocPages {
    pub count: usize,
    /// Stable local image paths, one per page (load via `convertFileSrc`).
    pub pages: Vec<String>,
}

/// Open a document for the workbench: rasterize a PDF/TIFF into per-page PNGs
/// (or pass a single image straight through), copied to a stable temp dir so
/// the frontend can load + re-OCR pages across calls.
#[tauri::command]
pub async fn ocr_doc_open(location_uri: String) -> Result<OcrDocPages, String> {
    let path = workbench_resolve(&location_uri)?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    let pages = tokio::task::spawn_blocking(move || -> Result<Vec<String>, String> {
        use crate::extractors::page_source;
        // Single image: already a stable source path — no rasterization needed.
        const IMG_EXTS: &[&str] = &["png", "jpg", "jpeg", "tif", "tiff", "bmp", "webp"];
        if ext != "pdf" && IMG_EXTS.contains(&ext.as_str()) && ext != "tif" && ext != "tiff" {
            return Ok(vec![path.display().to_string()]);
        }
        let images = if ext == "pdf" {
            page_source::rasterize_pdf(&path).map_err(|e| format!("rasterize PDF: {e:#}"))?
        } else {
            page_source::rasterize_pages(&path, &ext).map_err(|e| format!("rasterize: {e:#}"))?
        };
        // Copy each page to a stable per-doc dir (rasterized temp dir is dropped
        // when `images` goes out of scope).
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        path.display().to_string().hash(&mut hasher);
        let id = format!("{:016x}", hasher.finish());
        let dir = std::env::temp_dir().join("crispsorter_ocr_workbench").join(&id);
        std::fs::create_dir_all(&dir).map_err(|e| format!("create temp dir: {e}"))?;
        let mut out = Vec::with_capacity(images.len());
        for (i, p) in images.paths().iter().enumerate() {
            let dst = dir.join(format!("page_{:04}.png", i + 1));
            std::fs::copy(p, &dst).map_err(|e| format!("copy page {}: {e}", i + 1))?;
            out.push(dst.display().to_string());
        }
        Ok(out)
    })
    .await
    .map_err(|e| format!("ocr_doc_open join error: {e}"))??;

    Ok(OcrDocPages { count: pages.len(), pages })
}

/// One OCR region returned to the workbench.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct OcrRegionDto {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub confidence: f32,
    /// Per-character confidence (PARSeq / Tesseract-LSTM); empty otherwise.
    #[serde(default)]
    pub char_conf: Vec<f32>,
}

/// Result of OCR'ing one page.
#[derive(serde::Serialize)]
pub struct OcrPageResult {
    pub width: i32,
    pub height: i32,
    pub regions: Vec<OcrRegionDto>,
}

/// OCR a single page image into regions (box + text + confidence) using the
/// persisted Smart-OCR-pipeline config. Coordinates are in image pixels.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct OcrCrop { pub x: u32, pub y: u32, pub w: u32, pub h: u32 }

fn page_region_config(
    mut options: crate::extractors::ExtractOptions,
    preset: &str,
    cpu_pixel_budget: Option<bool>,
) -> Result<crate::extractors::OcrPipelineConfig, String> {
    if preset != "custom" {
        options.ocr_pipeline = crate::extractors::ocr_presets::apply(&options.ocr_pipeline, preset)?;
        // A named task is an explicit recipe. A saved global engine must not
        // replace its recognizer or inherit an unrelated CPU profile.
        options.ocr_pipeline.engine = options.ocr_pipeline.stages.first().map(|stage| stage.engine.clone());
        options.ocr_pipeline.cpu_pixel_budget = false;
    }
    if let Some(enabled) = cpu_pixel_budget { options.ocr_pipeline.cpu_pixel_budget = enabled; }
    crate::extractors::ocr_policy::resolve_extraction_config(&options).map(|(config, _)| config)
}

/// This compatibility DTO describes the caller's existing pixels and has no
/// prepared-image asset. Reject transformations it cannot represent instead of
/// returning boxes from a different image or ignoring requested preparation.
fn validate_page_region_config(config: &crate::extractors::OcrPipelineConfig) -> Result<(), String> {
    if matches!(config.engine.as_deref(), Some("ocrs" | "paddle")) {
        return Err("This region endpoint requires an engine with page coordinates. Use the OCR Workbench or plain-text extraction for the selected text-only engine.".into());
    }
    if !config.enabled { return Ok(()); }
    let unsupported_preparation = config.dewarp || config.restore || config.sr || config.layout
        || if config.engine.as_deref() == Some("system_tesseract") {
            config.cleanup_enabled || config.denoise
        } else if config.stages.is_empty() {
            config.cleanup_enabled
        } else {
            config.stages.iter().any(|stage| stage.cleanup.enabled && (
                stage.cleanup.deskew || stage.cleanup.crop_borders || stage.cleanup.page_split
                || stage.cleanup.auto_crop || stage.cleanup.despeckle || stage.cleanup.blackfilter
            ))
        };
    if unsupported_preparation {
        return Err("This region endpoint returns coordinates for the current image and cannot apply the selected cleanup, restoration or layout recipe. Use the OCR Workbench to prepare and recognize the page, or disable these options for current-image recognition.".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn ocr_page_regions(
    state: State<'_, AppState>,
    page_path: String,
    preset: Option<String>,
    region: Option<OcrCrop>,
    cpu_pixel_budget: Option<bool>,
) -> Result<OcrPageResult, String> {
    let log=crate::operation_log::OperationLog::start("ocr.page_regions",serde_json::json!({"surface":"gui"}));
    let result: Result<OcrPageResult,String> = async {
    let path = std::path::PathBuf::from(&page_path);
    if !path.exists() {
        return Err(format!("page image not found: {page_path}"));
    }
    let options = state.bg_ingest.lock().await.requested_ocr_options();
    let task = preset.as_deref().unwrap_or("custom");
    let cfg = page_region_config(options, task, cpu_pixel_budget)?;
    log.step("policy_resolved",serde_json::json!({"engine":cfg.engine,"language":cfg.language,"cpu_budget":cfg.cpu_pixel_budget}));
    validate_page_region_config(&cfg)?;
    crate::extractors::ocr_policy::validate_runtime(&cfg)?;

    tokio::task::spawn_blocking(move || -> Result<OcrPageResult, String> {
        let (w, h) = image::image_dimensions(&path).map_err(|e| e.to_string())?;
        if u64::from(w) * u64::from(h) > 100_000_000 { return Err("Page exceeds the 100 megapixel processing limit".into()); }
        let (cropped, offset) = if let Some(rect) = region {
            if rect.w == 0 || rect.h == 0 || rect.x.checked_add(rect.w).is_none_or(|right| right > w)
                || rect.y.checked_add(rect.h).is_none_or(|bottom| bottom > h) {
                return Err("Selected region is outside the page".into());
            }
            let file = tempfile::Builder::new().suffix(".png").tempfile().map_err(|e| e.to_string())?;
            image::open(&path).map_err(|e| e.to_string())?.crop_imm(rect.x, rect.y, rect.w, rect.h)
                .save(file.path()).map_err(|e| e.to_string())?;
            (Some(file), (rect.x as i32, rect.y as i32))
        } else { (None, (0, 0)) };
        let input = cropped.as_ref().map(|f| f.path()).unwrap_or(&path);
        if cfg.engine.as_deref() == Some("system_tesseract") {
            let result = crate::ocr_word_evidence::recognize(input, cfg.language.as_deref())
                .map_err(|error| format!("OCR failed: {error:#}"))?;
            return Ok(OcrPageResult {
                width: w as i32, height: h as i32,
                regions: result.regions.into_iter().map(|region| OcrRegionDto {
                    text: region.text, x: region.x + offset.0 as f32, y: region.y + offset.1 as f32,
                    w: region.w, h: region.h,
                    // This legacy DTO has no native word-evidence envelope.
                    // Do not relabel native word scores as region confidence.
                    confidence: -1.0, char_conf: Vec::new(),
                }).collect(),
            });
        }
        let regions = if cfg.cpu_pixel_budget {
            crate::extractors::ocr_worker::run_cpu_budget(input, &cfg)
        } else {
            crate::extractors::ocr_crispembed::ocr_regions_detailed(input, &cfg)
        }
            .map_err(|e| format!("OCR failed: {e:#}"))?;
        Ok(OcrPageResult {
            width: w as i32,
            height: h as i32,
            regions: regions
                .into_iter()
                .map(|r| OcrRegionDto {
                    text: r.text,
                    x: r.x + offset.0 as f32,
                    y: r.y + offset.1 as f32,
                    w: r.w,
                    h: r.h,
                    confidence: r.confidence,
                    char_conf: r.char_conf,
                })
                .collect(),
        })
    })
    .await
    .map_err(|e| format!("ocr_page_regions join error: {e}"))?
    }.await;
    match &result {Ok(page)=>log.succeed(serde_json::json!({"regions":page.regions.len()})),Err(_)=>log.fail("region_recognition_failed")}
    result
}

/// Produce the cleaned (classical-cleanup) image for a page → stable temp PNG
/// path, for the workbench's original-vs-cleaned compare. Empty string when
/// cleanup is unavailable (e.g. CrispEmbed not linked).
#[tauri::command]
pub async fn ocr_page_cleaned(page_path: String) -> Result<String, String> {
    let path = std::path::PathBuf::from(&page_path);
    if !path.exists() {
        return Err(format!("page image not found: {page_path}"));
    }
    tokio::task::spawn_blocking(move || {
        crate::extractors::ocr_crispembed::cleaned_page_image(&path)
            .map(|p| p.display().to_string())
            .unwrap_or_default()
    })
    .await
    .map_err(|e| format!("ocr_page_cleaned join error: {e}"))
}

/// Detect if a scanned image is a two-up book spread. Returns the gutter
/// column (x pixel) to split at, or null if single page.
#[tauri::command]
pub async fn ocr_detect_page_split(page_path: String) -> Result<Option<i32>, String> {
    let path = std::path::PathBuf::from(&page_path);
    tokio::task::spawn_blocking(move || {
        Ok(crate::extractors::ocr_crispembed::detect_page_split(&path))
    })
    .await
    .map_err(|e| format!("join: {e}"))?
}

/// Detect content bounding box (trim margins). Returns [x0, y0, x1, y1] or null.
#[tauri::command]
pub async fn ocr_content_bbox(page_path: String) -> Result<Option<(i32, i32, i32, i32)>, String> {
    let path = std::path::PathBuf::from(&page_path);
    tokio::task::spawn_blocking(move || {
        Ok(crate::extractors::ocr_crispembed::content_bbox(&path))
    })
    .await
    .map_err(|e| format!("join: {e}"))?
}

/// One page of corrected regions sent back by the workbench for export.
#[derive(serde::Deserialize)]
pub struct WorkbenchPageInput {
    pub image_path: String,
    pub width: i32,
    pub height: i32,
    pub regions: Vec<OcrRegionDto>,
}

/// Export the workbench's (possibly user-corrected) regions as a structured /
/// searchable artifact (text / hOCR / ALTO / searchable PDF / PDF-A), written
/// beside the source as `<stem>.ocr.<ext>`. Reuses the `ocr_render` path so the
/// corrected text flows into the output layer.
#[tauri::command]
pub async fn ocr_workbench_export(
    location_uri: String,
    format: String,
    pdfa: bool,
    pages: Vec<WorkbenchPageInput>,
) -> Result<OcrExportResult, String> {
    use crate::extractors::ocr_render::{OcrOutputFormat, OcrRegion, RenderPage};
    let log=crate::operation_log::OperationLog::start("ocr.review_export",serde_json::json!({"surface":"gui","format":format,"pages":pages.len()}));
    let result: Result<OcrExportResult,String> = async {

    let path = workbench_resolve(&location_uri)?;
    let fmt = OcrOutputFormat::from_name(&format)
        .ok_or_else(|| format!("unknown render format: {format}"))?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("output").to_string();
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let out_path = parent.join(format!("{stem}.ocr.{}", fmt.ext()));

    let n_pages = pages.len();
    let out2 = out_path.clone();
    let bytes = tokio::task::spawn_blocking(move || -> Result<usize, String> {
        let render_pages: Vec<RenderPage> = pages
            .into_iter()
            .map(|p| {
                let regions = p
                    .regions
                    .into_iter()
                    .map(|r| OcrRegion {
                        text: r.text,
                        x: r.x,
                        y: r.y,
                        w: r.w,
                        h: r.h,
                        confidence: r.confidence,
                    })
                    .collect();
                RenderPage::from_regions(regions, p.width, p.height, p.image_path)
            })
            .collect();
        let bytes = crate::extractors::ocr_render::render(&render_pages, fmt, pdfa)
            .map_err(|e| format!("render failed: {e:#}"))?;
        crate::ocr_atomic_output::atomic_write(&out2,&bytes,true)?;
        Ok(bytes.len())
    })
    .await
    .map_err(|e| format!("ocr_workbench_export join error: {e}"))??;

    Ok(OcrExportResult {
        saved_path: out_path.display().to_string(),
        bytes,
        pages: n_pages,
        format: if pdfa && fmt == OcrOutputFormat::Pdf { "pdfa".into() } else { format },
    })
    }.await;
    match &result {Ok(export)=>log.succeed(serde_json::json!({"bytes":export.bytes,"pages":export.pages})),Err(_)=>log.fail("review_export_failed")}
    result
}

/// Write the workbench's corrected text to a sidecar `<stem>.corrected.txt`.
#[tauri::command]
pub async fn ocr_workbench_sidecar(
    location_uri: String,
    text: String,
) -> Result<String, String> {
    let log=crate::operation_log::OperationLog::start("ocr.sidecar",serde_json::json!({"surface":"gui","bytes":text.len()}));
    let result: Result<String,String> = async {
    let path = workbench_resolve(&location_uri)?;
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("output").to_string();
    let parent = path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let out = parent.join(format!("{stem}.corrected.txt"));
    crate::ocr_atomic_output::atomic_write(&out,text.as_bytes(),true)?;
    Ok(out.display().to_string())
    }.await;
    match &result {Ok(_)=>log.succeed(serde_json::json!({"saved":true})),Err(_)=>log.fail("sidecar_write_failed")}
    result
}

/// Re-ingest a document into the local index with the workbench's corrected
/// text (so search reflects the fixes). Mirrors the image L3 promote, but uses
/// the provided text instead of re-extracting.
#[tauri::command]
pub async fn ocr_workbench_reingest(
    state: State<'_, AppState>,
    location_uri: String,
    text: String,
    owner_id: Option<String>,
) -> Result<IngestStats, String> {
    let log=crate::operation_log::OperationLog::start("ocr.reingest",serde_json::json!({"surface":"gui","characters":text.chars().count()}));
    let result: Result<IngestStats,String> = async {
    let owner_id = local_source_owner(&location_uri, owner_id)?;
    let path = workbench_resolve(&location_uri)?;

    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled in settings".to_owned());
    }
    let pipeline = lock
        .pipeline
        .clone()
        .ok_or_else(|| "No local ingest pipeline (remote backend?)".to_string())?;
    drop(lock);

    let p_meta = std::fs::metadata(&path).ok();
    let source_hash = fingerprint_local_source(&path).await?;

    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    let raw = RawDocument {
                container: None,
        full_text: text.clone(),
        full_text_md: text,
        headings: Vec::new(),
        title: path.file_stem().map(|s| s.to_string_lossy().into_owned()),
        author: None,
        year: None,
        filename: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        ext,
        language: String::new(),
        source_hash,
        location_uri: location_uri.clone(),
        owner_id,
        tags: vec![],
        mtime_unix: p_meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64),
        images_indexed: false,
        file_size: p_meta.as_ref().map(|m| m.len() as i64),
        volume_id: crate::volume::volume_id_for_path(&path),
        parent_dir: path.parent().and_then(|d| d.to_str()).map(|s| s.to_owned()),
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
    };
    pipeline
        .ingest_verified_document(raw, path)
        .await
        .map_err(|e| format!("workbench re-ingest failed: {e:#}"))
    }.await;
    match &result {Ok(_)=>log.succeed(serde_json::json!({"saved":true})),Err(_)=>log.fail("reingest_failed")}
    result
}

// ── Token-level highlighting ──────────────────────────────────────────────────

/// Compute token-level semantic highlights for a document snippet.
/// Returns spans (byte offset + length + score) where the document
/// text is semantically similar to the query at the subword level.
#[tauri::command]
pub async fn index_token_highlight(
    state: State<'_, AppState>,
    query: String,
    doc_text: String,
    threshold: Option<f32>,
) -> Result<Vec<super::token_highlight::TokenSpan>, String> {
    let lock = state.index.lock().await;
    let embedder = lock
        .embedder
        .clone()
        .ok_or("No embedder loaded — enable vector search in settings")?;
    drop(lock);

    let thresh = threshold.unwrap_or(super::token_highlight::DEFAULT_THRESHOLD);
    let spans = super::token_highlight::highlight_tokens(&embedder, &query, &doc_text, thresh).await;
    let merged = super::token_highlight::merge_spans(spans);
    Ok(merged)
}

// ── P22 — "More Like This" ───────────────────────────────────────────────────

/// Find documents similar to a given document (by embedding proximity).
/// Looks up the embedding for `doc_id` at `chunk_index`, then runs an
/// ANN search excluding the source document.
#[tauri::command]
pub async fn index_find_similar(state: State<'_, AppState>, doc_id: String, chunk_index: Option<i32>, limit: Option<usize>) -> Result<Vec<SearchResult>, String> {
    let log = crate::operation_log::OperationLog::start("search.similar", serde_json::json!({"surface":"gui"}));
    let result = index_find_similar_inner(state, doc_id, chunk_index, limit).await;
    crate::index::finish_logged(log, result, "search_failed", |hits| serde_json::json!({"results": hits.len()}))
}

async fn index_find_similar_inner(state: State<'_, AppState>,
    doc_id: String,
    chunk_index: Option<i32>,
    limit: Option<usize>) -> Result<Vec<SearchResult>, String> {
    let _fg = crate::bg_ingest::ForegroundGuard::new(state.foreground_active.clone());
    let lock = state.index.lock().await;
    let local = lock
        .local
        .as_ref()
        .ok_or("Index not initialised")?
        .clone();
    drop(lock);

    let lim = limit.unwrap_or(10);
    local
        .find_similar(&doc_id, chunk_index.unwrap_or(0), lim)
        .await
        .map_err(|e| e.to_string())
}

// ── P22 — Extractive summary ─────────────────────────────────────────────────

/// Generate an extractive summary for a given text (stateless utility).
#[tauri::command]
pub async fn index_generate_summary(
    text: String,
    max_chars: Option<usize>,
) -> Result<Option<String>, String> {
    Ok(super::summary::extractive_summary(
        &text,
        max_chars.unwrap_or(300),
    ))
}

// ── P22 — Natural Language → Filters ─────────────────────────────────────────

/// Parse a natural-language query into structured filters + cleaned text.
#[tauri::command]
pub async fn index_parse_nl_query(
    query: String,
) -> Result<super::nl_query::ParsedQuery, String> {
    Ok(super::nl_query::parse_nl_query(&query))
}

// ── P22 — Corpus Dashboard ──────────────────────────────────────────────────

/// Aggregate corpus statistics for the dashboard view.
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CorpusStats {
    pub total_docs: usize,
    pub total_chunks: usize,
    pub ext_distribution: Vec<(String, usize)>,
    pub lang_distribution: Vec<(String, usize)>,
    pub year_histogram: Vec<(i32, usize)>,
    pub top_tags: Vec<(String, usize)>,
    pub total_size_bytes: u64,
}

#[tauri::command]
pub async fn index_corpus_stats(
    state: State<'_, AppState>,
) -> Result<CorpusStats, String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled".into());
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("Stats are only available for the local backend")?
        .clone();
    drop(lock);

    local.corpus_stats().await.map_err(|e| e.to_string())
}

/// One cluster from K-means topical clustering.
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Cluster {
    pub id: u32,
    pub name: String,
    pub doc_count: usize,
    pub top_terms: Vec<String>,
    pub sample_titles: Vec<String>,
    pub member_doc_ids: Vec<String>,
}

/// LLM-suggested cluster labels — takes existing cluster data and
/// sends it to the configured LLM for human-readable naming.
#[tauri::command]
pub async fn index_label_clusters(state: State<'_, AppState>, clusters: Vec<Cluster>, llm_url: String, llm_model: String) -> Result<Vec<String>, String> {
    let log = crate::operation_log::OperationLog::start("index.label_clusters", serde_json::json!({"items":clusters.len()}));
    let result = index_label_clusters_inner(state, clusters, llm_url, llm_model).await;
    crate::index::finish_logged(log, result, "llm_failed", |labels| serde_json::json!({"count": labels.len()}))
}

async fn index_label_clusters_inner(state: State<'_, AppState>,
    clusters: Vec<Cluster>,
    llm_url: String,
    llm_model: String) -> Result<Vec<String>, String> {
    // Build a prompt with all clusters' top terms + sample titles
    let mut prompt = String::from(
        "You are a librarian organizing a document collection. Below are document clusters, each described by their most distinctive keywords and sample document titles. Generate a short, descriptive label (2-5 words) for each cluster. Return ONLY the labels, one per line, in the same order.\n\n"
    );
    for (i, c) in clusters.iter().enumerate() {
        prompt.push_str(&format!(
            "Cluster {}: keywords=[{}], titles=[{}]\n",
            i + 1,
            c.top_terms.join(", "),
            c.sample_titles.iter().take(3).cloned().collect::<Vec<_>>().join("; "),
        ));
    }
    prompt.push_str("\nLabels:\n");

    // Call the LLM via OpenAI-compatible API
    let config = state.index.lock().await.config.clone();
    let proxy = crate::sync::proxy::ProxyConfig {
        url: config.proxy_url,
        username: config.proxy_username,
        password: crate::sync::proxy_secret::get().map_err(|e| e.to_string())?,
    };
    let client = crate::sync::proxy::build_async_client_with_timeout(
        &proxy,
        std::time::Duration::from_secs(60),
    )
    .map_err(|e| format!("LLM client: {e}"))?;
    let body = serde_json::json!({
        "model": llm_model,
        "messages": [{"role": "user", "content": prompt}],
        "temperature": 0.3,
        "max_tokens": 200,
    });
    let resp = client
        .post(format!("{}/chat/completions", llm_url.trim_end_matches('/')))
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("LLM request failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("LLM returned {}", resp.status()));
    }
    let json: serde_json::Value = resp.json().await.map_err(|e| format!("parse: {e}"))?;
    let content = json["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();

    // Parse one label per line
    let labels: Vec<String> = content
        .lines()
        .map(|l| l.trim().trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ')' || c == ':').trim().to_string())
        .filter(|l| !l.is_empty())
        .collect();

    Ok(labels)
}

/// P24.1 — Topical clustering on the embedding column.
#[tauri::command]
pub async fn index_cluster_documents(state: State<'_, AppState>, k: usize) -> Result<Vec<Cluster>, String> {
    let log = crate::operation_log::OperationLog::start("index.cluster_documents", serde_json::json!({"count":k}));
    let result = index_cluster_documents_inner(state, k).await;
    crate::index::finish_logged(log, result, "cluster_failed", |clusters| serde_json::json!({"items": clusters.len()}))
}

async fn index_cluster_documents_inner(state: State<'_, AppState>,
    k: usize) -> Result<Vec<Cluster>, String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled".into());
    }
    let local = lock
        .local
        .as_ref()
        .ok_or("Clustering requires the local backend")?
        .clone();
    drop(lock);
    local.cluster_documents(k).await.map_err(|e| e.to_string())
}

/// P24.3 — Entity co-occurrence graph node.
#[derive(serde::Serialize, Clone)]
pub struct GraphNode {
    pub id: String,     // e.g. "person:Karl Barth"
    pub label: String,  // e.g. "Karl Barth"
    pub group: String,  // e.g. "person"
    pub doc_count: usize,
}

/// P24.3 — Entity co-occurrence graph edge.
#[derive(serde::Serialize, Clone)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    pub weight: usize, // number of documents where both entities co-occur
}

/// P24.3 — Entity co-occurrence graph.
#[derive(serde::Serialize, Clone)]
pub struct EntityGraph {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// P24.3 — Build an entity co-occurrence graph from NER tags.
#[tauri::command]
pub async fn index_entity_graph(
    state: State<'_, AppState>,
    min_cooccurrence: Option<usize>,
    max_nodes: Option<usize>,
) -> Result<EntityGraph, String> {
    let lock = state.index.lock().await;
    if !lock.config.enabled {
        return Err("Index is disabled".into());
    }
    let local = lock.local.as_ref().ok_or("Entity graph requires local backend")?.clone();
    drop(lock);

    let min_co = min_cooccurrence.unwrap_or(2);
    let max_n = max_nodes.unwrap_or(100);

    // Fetch tag facets (reuse existing infra)
    let facets = local.tag_facets(&Default::default(), 500)
        .await
        .map_err(|e| e.to_string())?;

    // Filter to NER entity tags (person:, org:, loc:, date:)
    let entity_tags: Vec<(String, usize)> = facets.into_iter()
        .filter(|f| f.tag.contains(':') && {
            let prefix = f.tag.split(':').next().unwrap_or("");
            matches!(prefix, "person" | "org" | "loc" | "date")
        })
        .take(max_n)
        .map(|f| (f.tag, f.count as usize))
        .collect();

    if entity_tags.is_empty() {
        return Ok(EntityGraph { nodes: vec![], edges: vec![] });
    }

    // Build nodes
    let nodes: Vec<GraphNode> = entity_tags.iter().map(|(tag, count)| {
        let (group, label) = tag.split_once(':').unwrap_or(("", tag));
        GraphNode {
            id: tag.clone(),
            label: label.to_string(),
            group: group.to_string(),
            doc_count: *count,
        }
    }).collect();

    // Fetch docs with their tags to compute co-occurrence.
    let batches = local.query_tags_for_graph()
        .await
        .map_err(|e| format!("query: {e}"))?;

    // Collect per-document tag sets
    use arrow::array::Array;
    let entity_set: std::collections::HashSet<&str> = entity_tags.iter().map(|(t, _)| t.as_str()).collect();
    let mut doc_tag_sets: Vec<Vec<String>> = Vec::new();

    for batch in &batches {
        if let Some(tags_col) = batch.column_by_name("tags") {
            if let Some(list_arr) = tags_col.as_any().downcast_ref::<arrow::array::ListArray>() {
                for i in 0..batch.num_rows() {
                    if list_arr.is_null(i) { continue; }
                    let vals = list_arr.value(i);
                    if let Some(str_arr) = vals.as_any().downcast_ref::<arrow::array::StringArray>() {
                        let doc_entities: Vec<String> = (0..str_arr.len())
                            .filter_map(|j| {
                                if str_arr.is_null(j) { return None; }
                                let t = str_arr.value(j);
                                if entity_set.contains(t) { Some(t.to_string()) } else { None }
                            })
                            .collect();
                        if doc_entities.len() >= 2 {
                            doc_tag_sets.push(doc_entities);
                        }
                    }
                }
            }
        }
    }

    // Build co-occurrence edges
    let mut edge_map: std::collections::HashMap<(String, String), usize> = std::collections::HashMap::new();
    for tags in &doc_tag_sets {
        for i in 0..tags.len() {
            for j in (i+1)..tags.len() {
                let (a, b) = if tags[i] < tags[j] {
                    (tags[i].clone(), tags[j].clone())
                } else {
                    (tags[j].clone(), tags[i].clone())
                };
                *edge_map.entry((a, b)).or_insert(0) += 1;
            }
        }
    }

    let edges: Vec<GraphEdge> = edge_map.into_iter()
        .filter(|(_, w)| *w >= min_co)
        .map(|((s, t), w)| GraphEdge { source: s, target: t, weight: w })
        .collect();

    Ok(EntityGraph { nodes, edges })
}

#[cfg(test)]
mod workbench_tests {
    use super::{batch_kie_supports_path, page_region_config, requested_tool_ocr_options, validate_page_region_config, OcrRegionDto, ocr_doc_open};

    #[test]
    fn specialist_tools_inherit_global_policy_or_use_a_complete_project_snapshot() {
        use crate::extractors::{ExtractOptions, OcrPipelineConfig, OcrRecLang, OcrTier};
        let mut saved = ExtractOptions::default();
        saved.ocr_tier = OcrTier::Tier3;
        saved.ocr_rec_lang = OcrRecLang::Cjk;
        saved.ocr_pipeline.engine = Some("qwen2vl".into());
        saved.ocr_pipeline.cpu_pixel_budget = true;
        let inherited = requested_tool_ocr_options(saved.clone(), None);
        assert!(inherited.try_ocr);
        assert_eq!(inherited.ocr_pdf_min_chars, usize::MAX);
        assert_eq!(inherited.ocr_tier, OcrTier::Tier3);
        assert_eq!(inherited.ocr_rec_lang, OcrRecLang::Cjk);
        assert!(inherited.ocr_pipeline.cpu_pixel_budget);

        let project: OcrPipelineConfig = serde_json::from_value(serde_json::json!({
            "enabled":true,"engine":"auto","stages":[{"engine":"dbnet_trocr","rec_model":"project-model.gguf"}],
            "min_chars":0,"min_confidence":0
        })).unwrap();
        let requested = requested_tool_ocr_options(saved, Some(project));
        assert!(requested.try_ocr);
        assert_eq!(requested.ocr_tier, OcrTier::Auto);
        assert_eq!(requested.ocr_rec_lang, OcrRecLang::Auto);
        assert!(!requested.ocr_pipeline.cpu_pixel_budget);
        assert_eq!(requested.ocr_pipeline.stages[0].rec_model.as_deref(), Some("project-model.gguf"));
        assert_eq!(requested.ocr_pipeline.min_chars, 0);
        assert_eq!(requested.ocr_pipeline.min_confidence, 0.0);
    }

    #[test]
    fn legacy_region_contract_rejects_unrepresentable_preparation() {
        use crate::extractors::OcrPipelineConfig;
        let current_pixels: OcrPipelineConfig = serde_json::from_value(serde_json::json!({
            "enabled":true,"engine":"tesseract","stages":[{"engine":"tesseract",
                "cleanup":{"enabled":true,"deskew":false,"crop_borders":false,"whiten_background":true}}]
        })).unwrap();
        assert!(validate_page_region_config(&current_pixels).is_ok());
        for field in ["dewarp", "restore", "sr", "layout"] {
            let mut value = serde_json::to_value(&current_pixels).unwrap();
            value[field] = true.into();
            let config = serde_json::from_value(value).unwrap();
            assert!(validate_page_region_config(&config).unwrap_err().contains("OCR Workbench"), "ignored {field}");
        }
        for field in ["deskew", "crop_borders", "page_split", "auto_crop", "despeckle", "blackfilter"] {
            let mut value = serde_json::to_value(&current_pixels).unwrap();
            value["stages"][0]["cleanup"][field] = true.into();
            let config = serde_json::from_value(value).unwrap();
            assert!(validate_page_region_config(&config).is_err(), "ignored or misrepresented {field}");
        }
        let mut system = OcrPipelineConfig { engine:Some("system_tesseract".into()), ..Default::default() };
        assert!(validate_page_region_config(&system).is_ok(), "disabled preparation must remain inactive");
        system.enabled = true;
        assert!(validate_page_region_config(&system).is_err(), "System Tesseract must not ignore cleanup");
        system.cleanup_enabled = false;
        assert!(validate_page_region_config(&system).is_ok());
    }

    #[test]
    fn legacy_region_custom_request_retains_the_saved_engine_and_language() {
        let mut options = crate::extractors::ExtractOptions::default();
        options.ocr_pipeline.engine = Some("system_tesseract".into());
        options.ocr_pipeline.language = Some("eng+deu".into());
        let config = page_region_config(options, "custom", None).unwrap();
        assert_eq!(config.engine.as_deref(), Some("system_tesseract"));
        assert_eq!(config.language.as_deref(), Some("eng+deu"));
        assert!(!config.enabled, "an explicit engine does not enable hidden preprocessing");

        let options = crate::extractors::ExtractOptions { ocr_tier: crate::extractors::OcrTier::Tier2, ..Default::default() };
        assert_eq!(page_region_config(options, "custom", None).unwrap().engine.as_deref(), Some("ocrs"));
    }

    #[test]
    fn region_task_preset_overrides_global_engine_and_keeps_its_prompt() {
        let mut options = crate::extractors::ExtractOptions::default();
        options.ocr_pipeline.engine = Some("tesseract".into());
        options.ocr_pipeline.language = Some("deu".into());
        options.ocr_pipeline.cpu_pixel_budget = true;
        let quick = page_region_config(options.clone(), "quick", None).unwrap();
        assert_eq!(quick.engine.as_deref(), Some("dbnet_trocr"));
        assert!(!quick.cpu_pixel_budget, "a quick task must not inherit Qwen-only isolation");
        let table = page_region_config(options, "tables", Some(true)).unwrap();
        assert_eq!(table.engine.as_deref(), Some("qwen2vl"));
        assert!(table.cpu_pixel_budget);
        assert!(table.stages[0].vlm_prompt.contains("all table rows and columns"));
        assert!(table.stages[0].vlm_prompt.contains("deu"));
        assert_eq!(table.stages[0].det_model.as_deref(), Some("qwen2vl-3b"));
    }

    #[test]
    fn batch_kie_includes_scanned_images_and_case_insensitive_documents() {
        use std::path::Path;
        for name in ["invoice.PNG", "photo.JpEg", "scan.tiff", "invoice.PDF", "letter.docx"] {
            assert!(batch_kie_supports_path(Path::new(name)), "omitted {name}");
        }
        for name in ["no-extension", "program.exe", "cache.unknown"] {
            assert!(!batch_kie_supports_path(Path::new(name)), "accepted {name}");
        }
    }

    #[test]
    fn ocr_region_dto_char_conf_defaults_empty() {
        // Export payloads / older clients may omit char_conf — must deserialize.
        let r: OcrRegionDto = serde_json::from_str(
            r#"{"text":"abc","x":1.0,"y":2.0,"w":3.0,"h":4.0,"confidence":0.5}"#,
        )
        .expect("deserializes without char_conf");
        assert!(r.char_conf.is_empty());
        assert_eq!(r.text, "abc");

        // ...and round-trips when present.
        let r2: OcrRegionDto = serde_json::from_str(
            r#"{"text":"x","x":0,"y":0,"w":1,"h":1,"confidence":0.9,"char_conf":[0.1,0.95]}"#,
        )
        .expect("deserializes with char_conf");
        assert_eq!(r2.char_conf, vec![0.1, 0.95]);
        let json = serde_json::to_string(&r2).unwrap();
        assert!(json.contains("char_conf"));
    }

    #[tokio::test]
    async fn ocr_doc_open_single_image_is_one_page() {
        // A single image needs no rasterization → returned as its own one page.
        let tmp = tempfile::TempDir::new().unwrap();
        let p = tmp.path().join("scan.png");
        image::RgbImage::new(80, 40).save(&p).unwrap();
        let res = ocr_doc_open(p.display().to_string())
            .await
            .expect("opens a single image");
        assert_eq!(res.count, 1);
        assert_eq!(res.pages.len(), 1);
        // (path may be canonicalized, e.g. /var → /private/var on macOS)
        assert!(res.pages[0].ends_with("scan.png"), "got {}", res.pages[0]);
        assert!(std::path::Path::new(&res.pages[0]).exists());
    }
}

// ── P26.4 — Zoned OCR template commands ──────────────────────────────────

#[tauri::command]
pub async fn template_create(
    state: State<'_, AppState>,
    name: String,
    width: u32,
    height: u32,
) -> Result<i64, String> {
    let store = get_template_store(&state).await?;
    store.create_template(&name, width, height).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn template_add_zone(
    state: State<'_, AppState>,
    template_id: i64,
    label: String,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    zone_type: Option<String>,
) -> Result<i64, String> {
    let store = get_template_store(&state).await?;
    store.add_zone(template_id, &label, x, y, w, h, zone_type.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn template_list(
    state: State<'_, AppState>,
) -> Result<Vec<super::templates::TemplateSummary>, String> {
    let store = get_template_store(&state).await?;
    store.list_templates().map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn template_get(
    state: State<'_, AppState>,
    id: i64,
) -> Result<Option<super::templates::Template>, String> {
    let store = get_template_store(&state).await?;
    store.get_template(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn template_delete(
    state: State<'_, AppState>,
    id: i64,
) -> Result<(), String> {
    let store = get_template_store(&state).await?;
    store.delete_template(id).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn template_apply(
    state: State<'_, AppState>,
    location_uri: String,
    template_id: i64,
) -> Result<Vec<super::zone_ocr::ZoneResult>, String> {
    let log=crate::operation_log::OperationLog::start("ocr.template",serde_json::json!({"surface":"gui"}));
    let result: Result<Vec<super::zone_ocr::ZoneResult>,String> = async {
    let store = get_template_store(&state).await?;
    let template = store.get_template(template_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("Template {} not found", template_id))?;

    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| format!("Cannot resolve path: {location_uri}"))?;
    if !path.exists() {
        return Err(format!("File not found: {}", path.display()));
    }

    let opts = state.bg_ingest.lock().await.requested_ocr_options();
    tokio::task::spawn_blocking(move || {
        super::zone_ocr::extract_zones_with_opts(&path, &template, &opts)
    })
    .await
    .map_err(|e| format!("join: {e}"))?
    .map_err(|e| e.to_string())
    }.await;
    match &result {Ok(zones)=>log.succeed(serde_json::json!({"results":zones.len()})),Err(_)=>log.fail("template_extraction_failed")}
    result
}

#[tauri::command]
pub async fn omr_detect(
    location_uri: String,
    x: f64, y: f64, w: f64, h: f64,
    threshold: Option<f64>,
) -> Result<super::omr::CheckmarkResult, String> {
    let path = crate::images::tauri_commands::location_uri_to_local_path(&location_uri)
        .ok_or_else(|| format!("Cannot resolve path: {location_uri}"))?;
    if !path.exists() {
        return Err(format!("File not found: {}", path.display()));
    }
    let thr = threshold.unwrap_or(super::omr::DEFAULT_THRESHOLD);
    tokio::task::spawn_blocking(move || {
        super::omr::detect_checkmark(&path, "detection", x, y, w, h, thr)
    })
    .await
    .map_err(|e| format!("join: {e}"))?
    .map_err(|e| e.to_string())
}

async fn get_template_store(state: &State<'_, AppState>) -> Result<super::templates::TemplateStore, String> {
    let data_dir = state.data_dir.lock().await;
    let dir = data_dir.as_ref().ok_or("App data dir not set")?;
    super::templates::TemplateStore::open_or_create(dir).map_err(|e| e.to_string())
}


#[cfg(test)]
mod source_receipt_boundary_tests {
    use super::{local_source_owner, source_receipt, validate_completed_local_move, DocumentIngestInput};

    fn input(location_uri: &str, fingerprint: Option<&str>) -> DocumentIngestInput {
        DocumentIngestInput {
            full_text: "searchable source".into(), full_text_md: String::new(),
            headings: Vec::new(), title: None, author: None, year: None,
            filename: "source.txt".into(), ext: "txt".into(), language: "en".into(),
            location_uri: location_uri.into(), owner_id: "local".into(),
            source_hash: "legacy-text-derived-id".into(),
            source_fingerprint: fingerprint.map(str::to_owned), tags: Vec::new(),
            metadata: Default::default(),
            own_text: None, container_source: None, container_coverage: None, members: Vec::new(),
        }
    }

    #[test]
    fn source_receipts_accept_absolute_files_and_normalize_digest_case() {
        let path = if cfg!(windows) { r"C:\fixtures\source.txt" } else { "/fixtures/source.txt" };
        let fingerprint = "AB".repeat(32);
        let receipt = source_receipt(&input(path, Some(&fingerprint))).unwrap().unwrap();
        assert_eq!(receipt.0, std::path::PathBuf::from(path));
        assert_eq!(receipt.1, "ab".repeat(32));
    }

    #[test]
    fn source_receipts_reject_remote_and_relative_paths() {
        let fingerprint = "ab".repeat(32);
        for path in ["source.txt", "../source.txt", "https://example.invalid/source.txt", "s3://bucket/source.txt"] {
            assert!(source_receipt(&input(path, Some(&fingerprint))).is_err(), "accepted {path}");
        }
    }

    #[test]
    fn source_receipts_reject_malformed_digests() {
        for fingerprint in [String::new(), "ab".repeat(31), "ab".repeat(33), "zz".repeat(32)] {
            assert!(source_receipt(&input("/fixtures/source.txt", Some(&fingerprint))).is_err());
        }
    }

    #[test]
    fn generated_text_without_source_bytes_has_no_file_receipt() {
        assert!(source_receipt(&input("https://example.invalid/imported", None)).unwrap().is_none());
    }

    #[test]
    fn promotion_preserves_explicit_owner_and_scoped_uri_owner() {
        let uri = "crisp+local://00000000-0000-0000-0000-000000000000@00000000-0000-0000-0000-000000000000/fixtures/source.txt";
        assert_eq!(local_source_owner(uri, Some("another-owner".into())).unwrap(), "another-owner");
        assert_eq!(local_source_owner(uri, None).unwrap(), uuid::Uuid::nil().to_string());
        assert_eq!(local_source_owner("/fixtures/source.txt", None).unwrap(), "local");
        assert!(local_source_owner(uri, Some(" ".into())).is_err());
    }

    #[test]
    fn deferred_move_refuses_a_reused_original_path_and_a_missing_destination() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("before.txt");
        let new = dir.path().join("after.txt");
        std::fs::write(&old, b"original source").unwrap();
        std::fs::rename(&old, &new).unwrap();
        assert!(validate_completed_local_move(old.to_str().unwrap(), new.to_str().unwrap()).is_ok());
        std::fs::write(&old, b"an independently indexed source").unwrap();
        assert!(validate_completed_local_move(old.to_str().unwrap(), new.to_str().unwrap()).is_err());
        std::fs::remove_file(&old).unwrap();
        std::fs::remove_file(&new).unwrap();
        assert!(validate_completed_local_move(old.to_str().unwrap(), new.to_str().unwrap()).is_err());
    }
}

#[cfg(test)]
mod search_filter_boundary_tests {
    use super::{ensure_remote_search_filters_supported, validate_search_filters};
    use crate::index::SearchFilters;

    #[test]
    fn search_ranges_fail_closed() {
        assert!(validate_search_filters(&SearchFilters {
            tags: vec!["invoice".into(), "reviewed".into()], ..Default::default()
        }).is_ok());
        assert!(validate_search_filters(&SearchFilters {
            tags: vec![" ".into()], ..Default::default()
        }).is_err());
        assert!(validate_search_filters(&SearchFilters {
            year_min: Some(2025), year_max: Some(2020), ..Default::default()
        }).is_err());
        assert!(validate_search_filters(&SearchFilters {
            audio_duration_min_seconds: Some(-1.0), ..Default::default()
        }).is_err());
        assert!(validate_search_filters(&SearchFilters {
            audio_duration_max_seconds: Some(f64::NAN), ..Default::default()
        }).is_err());
        assert!(validate_search_filters(&SearchFilters {
            audio_duration_min_seconds: Some(0.0), audio_duration_max_seconds: Some(0.0),
            ..Default::default()
        }).is_ok());
    }

    #[test]
    fn remote_index_defers_metadata_capabilities_and_refuses_unmapped_model_channels() {
        assert!(ensure_remote_search_filters_supported(&SearchFilters {
            language: Some("de".into()), year_min: Some(2000), year_max: Some(2025),
            ext: vec!["pdf".into()], tag: Some("invoice".into()),
            source_hash_prefix: Some("abc".into()), doc_id_scope: vec!["one".into()],
            ..Default::default()
        }).is_ok());
        for filters in [
            SearchFilters { parent_dir_prefix: Some("/docs".into()), ..Default::default() },
            SearchFilters { prefer_translated_lang: Some("en".into()), ..Default::default() },
            SearchFilters { synonyms: true, fuzzy: true, ..Default::default() },
            SearchFilters { doc_status: Some("reviewed".into()), ..Default::default() },
            SearchFilters { tags: vec!["required".into()], mounted_volume_ids: Some(vec![]), ..Default::default() },
        ] { assert!(ensure_remote_search_filters_supported(&filters).is_ok()); }
        for filters in [
            SearchFilters { colbert_rerank: true, ..Default::default() },
            SearchFilters { omni_search: true, ..Default::default() },
        ] { assert!(ensure_remote_search_filters_supported(&filters).is_err()); }
    }
}
