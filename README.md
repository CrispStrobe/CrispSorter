# CrispSorter

**AI-powered document organiser.** Drop in a folder of PDFs, DOCX files, or ebooks — CrispSorter extracts Title, Author, and Year from each one using a local LLM and moves them into a clean, consistent hierarchy like `Sorted/Author/Year/Title.pdf`. Every step runs on your device; nothing leaves your machine unless you explicitly configure a cloud provider.

Successor to BiblioForge and ZotBiblioForge — no Python, no cloud required.

Version 0.13 adds Inbox / Review / Library navigation, cited document questions,
OCR recovery presets and reviewable extracted fields. See the
[workflow guide](docs/library-workflows.md) for usage and the optional newer
CrispEmbed service integrations.

---

## Shared catalogue engine

The `crates/crispcat` library is the explicitly MIT-licensed, UI-independent
Cathy/Catfish catalogue engine; the application keeps its existing licence.
CAF v8 round trips now preserve explicit empty directories and directory
modification timestamps. Scans capture those directory records. Legacy v1–v6
zero-size provenance is exposed separately from exact v7/v8 zero-byte files.
Cooperative read/write cancellation leaves an existing output untouched.
CrispCloud reuses this format slice behind its Rust/SQLite catalogue API;
CAF remains an interoperability export rather than a second live database.
The primary application CLI is `crispsorter`; the small catalogue-only companion
is `crispcat`. No new app release tag is required to consume a pinned crate
checkpoint from source.

## How it works

1. **Ingest** — drag in files or an entire folder tree
2. **Analyse** — a local (or cloud) LLM reads each document and suggests Title, Author, Year
3. **Review** — edit any field inline in the grid; preview extracted text alongside
4. **Sort** — accept suggestions and files are moved to `Sorted/{Author}/{Year}/{Title}.{ext}`

---

## Supported file types

| Format | Extraction method |
|---|---|
| PDF (digital) | pdfjs-dist (JS) or pdf-extract (native Rust) |
| PDF (scanned) | [Smart OCR pipeline](docs/ocr-workflow.md) — per-page rasterize (PDFium) → cleanup → engine → accept-gate; or the legacy 4-tier ladder (CrispEmbed GGUF / PaddleOCR / ocrs / Tesseract) |
| Image (PNG/JPG/TIFF) | Smart OCR pipeline; multi-frame TIFF split per page; output as text / hOCR / ALTO / searchable PDF |
| DOCX / Word | mammoth.js |
| EPUB | @lingo-reader/epub-parser (DRM detection via META-INF/encryption.xml) |
| TXT / Markdown | direct UTF-8 |
| PowerPoint `.pptx` | native OOXML reader — visual-order text, speaker notes, comments |
| Excel / OpenDocument / RTF / EPUB / legacy `.doc` + `.ppt` | [anydoc](https://github.com/firecrawl/anydoc) → Markdown (`--features anydoc`) |

---

## Regulatory note — where you may deploy this

CrispSorter runs local AI models to sort, OCR, transcribe, translate and search
documents. Nothing it does is high-risk under the EU AI Act **as shipped**, but
that depends on what you point it at: a *deployer* who applies automatic
document classification to CV screening, credit files, exam material or
law-enforcement records enters the Annex III high-risk regime and takes on those
obligations directly. Doing that is outside the intended use.

Speech synthesised **on your machine** is watermarked by default (CrispASR's
marked synthesis path, enforced by a test). Chat, summary and translation output
is machine-generated and should be treated as such when you pass it on.

If you connect an **AIToolkit backend**, the images and speech it generates carry
a machine-readable AI marking embedded in the file's own metadata (XMP for WAV and
images, ID3v2 for MP3), so they stay identifiable after you save them —
re-encoding or converting can strip it. Where the backend reports that it could
not mark a file, the panel says so. See [`docs/ai-act.md`](docs/ai-act.md) § 5.

The full inventory — every AI capability, its classification, and the reasoning
— is in [`docs/ai-act.md`](docs/ai-act.md). If you are the one *using* it, or
responsible for people who do, read
[`docs/ai-literacy.md`](docs/ai-literacy.md) instead: what each capability gets
wrong, how to spot it, and how a document sorter turns into a high-risk system
without anybody deciding to build one.

## AI backends

### Local / offline (no API key needed)

| Backend | Notes |
|---|---|
| **Ollama** | Easiest option — CrispSorter can start the server for you and pull models |
| **mistral.rs** | Native binary, CUDA on Windows, Metal on macOS |
| **llama.cpp** | GGUF sidecar, configurable GPU offload layers |
| **MLX** | Apple Silicon Neural Engine + GPU (macOS only) |
| **WebLLM** | Runs compact models in-app via WebGPU; no server, no install |
| **ONNX Runtime** | Transformers.js with WebGPU or WASM/CPU fallback |

### Cloud (opt-in, bring your own key)

Groq · OpenRouter · Together · Cerebras · Mistral · OpenAI · Anthropic · Nebius · Scaleway · Poe · Google (Gemini)

API keys you enter in the Settings tab are stored in the **OS keychain** (macOS Keychain / Windows Credential Manager / Linux Secret Service) — never in plaintext on disk. See the [Translate tab](#translate-tab) section below for the migration story.

---

## Features

- **Document search workspace** — exact and proximity query builder, saved search
  views, keyboard result/preview navigation, independent passage find, stored
  chunk navigation, source citations, and reproducible result reports. Local
  full-text searches support complete match counts, matching facets, and streamed
  CSV/JSON exports beyond the interactive result window. Retrieval preserves
  owner identity, document diversity, and late passages; remote structured
  filters and stored evidence use capability negotiation. See the
  [capability and verification guide](docs/search-workspace-completion.md).
- **Bounded ZIP content indexing** — nested member text through existing
  document/OCR extractors, explicit coverage notes, shared expansion limits, and
  source fingerprints. One archive remains one indexed source with labeled
  member sections; skipped member names are not claims of extracted content.
- **Native mail and presentation intake** — foreground EML, MBOX, and PPTX
  extraction reads bounded source snapshots outside the webview, retains source
  fingerprints, and records text-only and attachment coverage limits.

- **OCR document workspace** — multi-document projects with automatic recovery, page preparation, confidence-colored word review, multiline editing and passage split/merge, previewed partial re-OCR, vocabulary and correction rules, logical document structure and per-passage formatting, saved whole-page text drafts with previewed changes, batch pause/resume, independently editable table/formula/field results with original-source inspection, previewed table row/column and cell repair, continuation-table joins with explicit mapping and preserved inputs, and checked searchable/editable exports. Structured Word export preserves reviewed headings, lists, styles, columns and pictures, with explicit table/formula selection and placement. Excel export creates explicitly selected, named and ordered worksheets with literal values and merged cells, including saved tables whose source is now historical. See [the workspace guide](docs/ocr-workspace.md) and the [scoped implementation roadmap](docs/ocr-roadmap.md) for current format limitations, remaining work, and acceptance gates.

- **Four-tier OCR** (in quality order):
  - **Tier 4 — CrispEmbed GGUF** (`--features crispembed`): DBNet/TrOCR printed-text recognition by default, with complete Qwen2.5-VL and other configurable OCR stages; all-GGUF, no ORT dependency
  - **Tier 3 — PaddleOCR** (`--features paddle-ocr`): multilingual incl. CJK, ONNXRuntime via the existing ort dep, ~60 MB models auto-download; CJK/Latin model selection per document
  - **Tier 2 — ocrs**: pure Rust, zero system install, Latin-script (EN/DE/FR/…)
  - **Tier 1 — Tesseract**: shell-out for users with the system install
- **Smart OCR pipeline** (`--features crispembed`, opt-in) — a configurable orchestrator that runs **image cleanup → OCR engine → quality accept-gate → escalation**, with a source-type **router** (screenshot / scanned-doc / photo) picking the recipe per image. Per-stage cleanup (deskew / crop / whiten / Otsu+Sauvola binarize + learned **NAFNet** denoise); 7 selectable engines (DBNet+TrOCR, Surya, **Tesseract-LSTM**, GOT-OCR2, GLM-OCR, Qwen2.5-VL, InternVL2); optional post-OCR **punctuation/spacing/truecasing** restore (FireRedPunc / PCS); and an optional **layout-aware reading-order** pass (column-aware). All rendering/ML stays in C++ (CrispEmbed). Full per-stage builder + master toggle in **Settings → Smart OCR Pipeline**, or drive it ad-hoc from the CLI (`crispsorter ocr`, below). See [docs/ocr-workflow.md](docs/ocr-workflow.md).
- **Multi-page + structured output** (`--features crispembed`) — multi-frame **TIFF** and scanned **PDF** (`--features pdf-render`, PDFium) are rasterized to one image per page and OCR'd in reading order. Results render to plain text, **hOCR**, **ALTO 3.1**, or a **searchable PDF** (original image + invisible positioned text layer) via CrispEmbed's `ocr_render` — `crispsorter ocr <file> --render hocr|alto|pdf`.
- **Layout-aware extraction** (`--features crispembed`): RT-DETRv2 document layout detection (17 region types — text, title, table, figure, formula, etc.) as a pre-pass before OCR; routes text regions to OCR, formula regions to math OCR, skips figures
- **Math OCR** (`--features crispembed`): formula → LaTeX via PP-FormulaNet-L (printed) or PosFormer (handwritten); integrates with layout detection to auto-detect formula regions
- **Cross-modal search** (`--features crispembed`): BidirLM-Omni shared 2048-D embedding space for text, audio, and images; type "photo of sunset" → image hits without OCR, "podcast about Bosnia" → audio hits without transcription
- **ViT image embeddings** (`--features crispembed`): SigLIP/CLIP visual similarity search — "find similar images" works across different crops, formats, and resolutions
- **Face detection** (`--features crispembed`): YuNet (0.2 MB) detects presence + location of faces in photos (bounding box + confidence only — no biometric recognition, EU AI Act compliant)
- **Batch operations** — multi-select, bulk re-analyse with different models, bulk accept/reject, **content-confirmed duplicate detection** (size → SHA-256), **book-chapter grouping** (ISBN-13 prefix detection — De Gruyter, Brill, Mohr Siebeck, etc.; only the representative file goes through the LLM, metadata propagates to siblings), edited-volume toggle
- **Robust ingest at scale**: 300 s extraction timeout, L2 fallback row when extraction fails (title/author still searchable), automatic DRM detection (EPUB ADEPT/FairPlay), classified failure reasons (timeout / DRM / corrupt / unsupported / password) with retryable-vs-permanent semantics, N-worker parallel pool, retry-on-fail UI button
- **Session persistence** — auto-save and resume; full session history; durable SQLite job queue
- **Built-in AI chat** — query across the documents in your current batch using any configured provider
- **Voice chat (push-to-talk + auto-speak)** — mic button transcribes speech via on-device CrispASR; replies are read back through the platform's native synth (macOS `say`, Windows SAPI, Linux espeak/spd-say). All offline; opt-in.
- **Audio + video transcription** (P13.5, complete) — drop audio or video files into a watched folder and they're indexed as first-class searchable documents, exactly like PDFs.  Supports 22 extensions: WAV / MP3 / M4A / FLAC / OGG / OPUS / AAC for pure audio, MP4 / MOV / MKV / WebM / M4V for video (audio-stream demux only — no video decode), and AVI / WMV / FLV / TS / AMR / RA via an automatic ffmpeg shell-out fallback for the long tail.  Decoder is pure-Rust [`symphonia`](https://github.com/pdeljanov/Symphonia) for tier 1; resampling to the canonical 16 kHz mono Float32 happens via linear interpolation (same approach `whisper.cpp` uses internally) before handoff to CrispASR.
- **CLI ASR + TTS** — `crispsorter chat transcribe <file>` runs any of **24 ASR backends** (`whisper`, `parakeet`, `distil-whisper`, `omniasr`, `qwen3`, `granite`, `voxtral`, …) over any input the audio module can decode.  `crispsorter chat tts "Hello world" --output out.wav` synthesises via **5 TTS backends** (`kokoro`, `qwen3-tts`, `vibevoice-tts`, `orpheus`, `chatterbox`).  All backends are addressable by string + opt-in via `--features crispasr-metal / -cuda / -vulkan`.
- **Audio language identification + backend routing** — `--language auto` detects the input's language via LID (Whisper encoder / Silero / Ecapa / Firered) and routes per `--policy as-configured | strict | auto`.  Example: `--backend parakeet --policy auto --fallback whisper --language ja` transcribes Japanese audio via `whisper` instead of parakeet (which is 25 EU languages only).  Curated per-backend capability table in `asr/lang.rs` mirrors the CrispASR README feature matrix so the routing decision is informed.
- **Index-time text-LID** — every extracted document (PDF, DOCX, EPUB, TXT, audio transcript) optionally goes through a text-LID pass via CrispASR's CLD3 / GlotLID-V3 / LID-176 fastText backends.  Detected ISO 639-1 code lands in the LanceDB `language` column for search-time filtering, faceting, and per-language reranker routing.  Opt-in via `ExtractOptions::text_lid_model`.
- **Cross-document translation** — two surfaces, both wired end-to-end through the GUI:
  - **On-demand**: search-results panel ships a per-row "Translate to …" button + target-language dropdown in the filter row.  Clicking calls the `translate_text` Tauri command; result renders inline below the original snippet with cached / backend badges.  SHA-256-keyed SQLite `translation_cache` makes repeated clicks on the same chunk instant.  Bosnian PDF found via vector search → click "Translate to en" → m2m100 inline.
  - **Index-time batch**: flipped on from `Settings → Search Index → Index-time translation` (dropdown with en/de/fr/es/it/ja/zh) → persisted to `<data_dir>/index_config.json` → next `bg_ingest` pass auto-resolves CLD3 text-LID + runs MT after each extraction, writing into dedicated `text_translated` + `text_translated_lang` LanceDB columns alongside the original `full_text`.  Useful for an English-only corpus that wants foreign-language documents pre-translated and searchable by English keywords without per-query MT overhead.
  - **Search-side query rewrite**: `SearchFilters::prefer_translated_lang = Some("en")` restricts results to rows whose `text_translated_lang` matches, AND swaps the displayed snippet from the original to the translated text — the search-results UI's preview shows the English text that matches the English query, not the source-language original.
  - **4 MT backends**: `m2m100` (default, 100 langs any-to-any), `m2m100-wmt21` (EN↔{zh,de,fr,ja,ru,is,ha} direction-specific), `madlad` (419 langs via target-language prefix), `gemma4-e2b` (dual ASR+MT).
- **Multimodal Settings + L1/L2/L3 ingest depth** (P13.6 + P13.7) — `Settings → Search Index → Multimodal processing` exposes (a) a master switch + ASR backend dropdown (whisper / whisper-large-v3 / whisper-small / whisper-medium / parakeet / qwen3-omni) + LID method + audio ingest depth (L1=filesystem only / L2=symphonia probe / L3=full transcription, default L3); (b) the parallel image controls — master switch + image ingest depth (L1 / L2=EXIF / L3=EXIF+OCR); (c) an opt-in push to an optional external image service — **deferred, never completed**; see the note under *Photos / Bilder vertical*.  Audio L2 metadata (`duration / codec / sample_rate / channels / bitrate_kbps`) and image L2 EXIF (`camera_make / camera_model / lens_model / taken_at_unix / iso`) land in dedicated LanceDB columns via schema migrations v101 + v102.  Per-row promotion via "Transcribe" (audio) / "Re-OCR" (image) buttons on search results that re-ingest a specific row through the L3 pipeline regardless of the global level.  Drop zones in both Stapel + Kataloge accept all 22 audio/video extensions and surface a "Transcribing" status badge while whisper runs.
- **CLI search with cloud-backup-parity filters** (P13.7) — `crispsorter index search "query"` accepts `--ext pdf,docx --hash a1b2c3 --folder-prefix /path --lang de --translated-to en --year-min 2020 --year-max 2025 --min-size 100KB --max-size 50MB --after 2023-01-01 --before 2025-06-01 --audio-duration-min 60 --audio-duration-max 1800 --image-camera-make Apple --image-camera-model 'iPhone 15 Pro' --url-domain spiegel.de --limit 50 -f table|json`.  Pushes ext / hash / folder / language / year / audio-duration / image-camera filters into LanceDB scalar SQL; size + date filters post-hoc on `metadata_json.fs_size` / `fs_mtime` (promote to scalar columns is a tracked follow-up).  Mirrors `../cloud-backup`'s `search.py` flag set so users moving between the two tools don't relearn the surface.
- **Optional external image service** (opt-in, and behind a cargo feature that is off by default, so it is absent from released builds) — a two-phase hash-dedup then upload path for pushing local images to a self-hosted image service. Off unless you both enable the feature at build time and opt in at runtime.
- **Schema-migration framework** — versioned `Migration` async trait with SQLite ledger at `<data-dir>/.crispsorter_migrations.db`.  Gap detection, duplicate-version rejection, downgrade guard (ledger says vN applied but no matching migration registered → refuse to proceed), failure isolation (mid-run failure leaves the ledger consistent for resume).  Three real consumers landed: `AddTextTranslatedColumns` (v100, P13.5), `AddAudioMetadataColumns` (v101, P13.6), `AddImageMetadataColumns` (v102, P13.7).
- **Folder watcher** — watch one or more folders; new files dropped in get auto-added to the batch (no auto-move — you still review and press Start)
- **PDF metadata pre-fill** — read Title / Author / Year from a PDF's `/Info` dict and XMP packet before the LLM runs
- **DOCX surgery** (P30, complete) — OOXML-level operations on `.docx` files, in the document tab's DOCX panel and as CLI verbs: **validate** (seven structural checks — the report lists what passed as well as what failed, because a report with no passes is indistinguishable from a check that never ran), **properties** (page geometry, margins, default font, sections — a measurement the document does not state reads as "not stated", never as 0), **heading inference** from bold + font size for scanned→OCR→DOCX files with no heading styles (these also feed the search index, where they earn a term-frequency boost), **restyle to a template** (graft a document's body into another's styles, headers and footers, with semantic style remapping), **footnotes ⇄ endnotes**, **inline `[N]` markers → real Word footnotes**, **quote normalisation** in five national styles, and **revision-ID stripping**.  Every operation writes a new file; none overwrites the input.
- **PDF editor** (P27 + P32, complete) — a direct-manipulation page editor (thumbnail grid, drag-reorder, rotate, crop, insert, page numbers, watermark) on one undoable edit session, plus the read/edit operations that usually need qpdf or Ghostscript and here need neither: **real redaction** (the intersecting glyphs are removed from the content stream, then the area is covered — the covering rectangle stays because composite fonts, form XObjects and raster content are out of the scrub's reach, and all three are counted in the report), **text editing** tiers 1–2 (cover-and-retype, or in-place `Tj`/`TJ` substitution), **text regions** that wrap and align inside a dragged box using real base-14 glyph widths (overflow is reported and never drawn), **AcroForm** read / fill / flatten (fill refuses an unknown field name rather than producing a form that looks filled), **annotation round-trip** into the FTS-searchable store plus Kindle-clippings import with document anchoring, **AES-256 encryption**, and **size reduction** via stream deflation + object streams.  Every one of them has a CLI verb and a GUI panel; `scripts/verify_pdf_independent.py` checks 140 claims about the output with qpdf, poppler, MuPDF, pypdf and pikepdf, on fixtures those tools authored.
- **BibTeX export** — generate a `.bib` file from sorted batch metadata; LaTeX-escaped, deduplicated citation keys
- **Script export** — generate a `.bat` / `.sh` script to review moves before executing them
- **JSON sort plans** — `batch process` → `batch apply` pipeline produces a structured plan you can audit before applying
- **Customisable output** — `{Author}/{Year}/{Title}` template configurable in Settings, save extracted `.txt` transcript alongside files
- **Editable grid** — column visibility, width, sort; inline field editing; metadata edits immediately update the sort destination path
- **Search index** — optional semantic + full-text search over all sorted documents (local, remote, or hybrid), with optional cross-encoder reranking, sparse retrieval (BGE-M3/SPLADE), and Matryoshka dim truncation
- **Mountable archive index (`.cidx`)** — export a per-volume slice of the search index as a portable directory (LanceDB + optional Tantivy FTS companion). Ship the archive drive + `.cidx` in the same backup snapshot; CrispSorter mounts it as a read-only "Archiv" tab and full-text search works offline.
- **External backup integration** — optional metadata import and sync for compatible self-hosted servers. The ordinary local index and registered cloud drives do not require a backup server.
- **cloud-backup HTTP sync** (P13.7 Step 5, complete) — incremental manifest sync over HTTP against the cloud-backup VPS without rsync'ing the SQLite DB.  Adds a small FastAPI module (`../cloud-backup/api/app.py`, deployed via the new `cb-api.service` systemd unit) that exposes `POST /api/manifest/push`, `GET /api/manifest/pull`, `POST /api/index/push-embeddings`, `GET /api/index/by-embedding` against the same catalog database that `vps_worker.py` writes to today.  Bearer auth via a new `api_keys` table (bcrypt-hashed; mint via `python -m api.admin mint <NAME>` on the VPS).  Default per-owner scoping (`CRISP_CB_SHARED_OWNERS=1` env flips into shared-catalog mode).  Client side: `crispsorter sync cloud-backup {status,push-manifest,pull,login,logout}` CLI + Settings → Cloud-backup sync panel.  Token stored in OS keychain under `CrispSorter.CloudBackup`, never in `index_config.json`.  Live-verified against the production VPS (3 env-gated `cb_sync_live_*` tests pass; default test run skips them when `CB_SYNC_TEST_URL`/`CB_SYNC_TEST_API_KEY` env are absent).
- **cloud-backup TB-scale tier split** (cb-api Stage W) — the remote `cb-api` backend now keeps the SQLite catalog at metadata-only size and routes body text (`full_text`) into per-shard LanceDB on attached object storage.  Toggled per-deployment via `CB_BODY_BACKEND=lance` (default `sqlite` for back-compat).  The CrispSorter wire client (`cloud_backup.rs::ManifestRow` / `ManifestPullResponse` / `SearchHit`) works against both backends with **zero protocol changes** — `crispsorter sync cloud-backup pull --include-full-text` returns identical bytes whether the cb-api stores bodies in SQLite or Lance.  Catalog typically shrinks ~3× on a body-heavy corpus after the migration; extrapolated to 5 TB of PDFs it stays around 3 GB on the block volume.
- **Source URL + tags as first-class metadata** (v106 / v107) — read-later exports, web-archive captures, and YAML-headered markdown carry an `url:` and `tags: [...]` in their frontmatter; the markdown extractor lifts both into `DocumentChunk.url` (Arrow Utf8) and `DocumentChunk.tags` (Arrow `List<Utf8>`).  PDF extractor lifts a source URL from lopdf's Info dict / XMP `<dc:source>` when present.  Both round-trip through cb-api sync (no protocol change beyond optional fields with `#[serde(default)]`).  Local CLI: `--url-domain spiegel.de` on `index search` filters via LanceDB scalar SQL.  Federated path: `crispsorter sync cloud-backup hybrid-search --url-domain spiegel.de --tag pocket-import` pushes both filters into cb-api's `/api/v2/index/search`; the URL filter becomes `url LIKE '%spiegel.de%'`, the tag filter becomes `array_has(tags, 'pocket-import')`.  Both surface on every hit so the UI can render the original-source link + tag chips without a second round-trip.
- **Cloud drives** — register **WebDAV**, **Filen**, **Internxt**, **SMB**, or a local/OS-mounted path (Quellen → Cloud-Ordner → Anlegen). Native Filen/Internxt are included by the `desktop` feature; other builds need their explicit native provider features. The former Python subprocess drives are removed. A separately configured WebDAV server is still available where appropriate. SMB offers explicit OS-mount or experimental direct Rust access; see [GUI/CLI settings](docs/SMB_RUST_ROLLOUT.md). Manifest-only L1 ingest and per-row promotion use stable `crisp+drive://<id>/<remote-path>` identities.
- **Native Filen protocol** — the `drive-filen-native` feature, included by `desktop`, uses the reusable Rust client. It stores the complete session in the selected secret vault, supports Filen v1/v2/v3 crypto, TTL-aware cache listings with fresh-read bypass, recursive `*`/`?`/`**` search, path listings with depth limits, copy/move/rename, replace/update, trash/restore/permanent delete, timestamp metadata, bounded chunk and file concurrency, retries, range downloads, resumable uploads, streamed local path uploads and recursive downloads, streaming progress callbacks, actionable 2FA errors, and cross-client Python↔Rust live round-trips. Configure `TransferConfig` from Rust consumers for chunk size, chunk workers, file workers, retry count, and retry backoff; configure listing TTL separately with `set_listing_cache_ttl`.
- **Document translation (Translate tab)** — end-to-end `.docx` → `.docx` translation via the [`crisp-docx`](https://github.com/CrispStrobe/crisp-docx) workspace. Pick an input docx, a target language, and an LLM provider; the Tauri command streams paragraph-by-paragraph translation progress to the UI. Paragraph styles, sections, bookmarks, and footnote references are preserved in v0.1; intra-paragraph bold/italic span preservation (v0.2) is gated behind a `--features translate-align` build that pulls in CrispEmbed for SimAlign-driven word alignment. **Offline NMT** (CrispASR's m2m100 / wmt21 / madlad / gemma4-e2b GGUF models) is supported as a `Nmt` provider option for zero-network translation. **OS-keychain credential storage**: when settings.json holds a plain-text apiKey from earlier versions, a one-time migration moves it into the OS-native credential vault under the service `CrispSorter.LLM` and replaces the JSON entry with a `@keyring/llm-provider:<id>` sentinel. New keys typed into the form migrate the same way on save.
- **Photos / Bilder vertical** (P13, local features complete) — dedicated "Bilder" tab in Übersicht with image-row filtering (jpg/jpeg/png/webp/heic/heif/tiff/bmp), lazy-loaded thumbnails via IntersectionObserver, click-to-open preview pane with a curated EXIF metadata table (camera, lens, aperture/ISO/exposure, GPS, taken-at), SHA-256 byte-identical dup grouping, and perceptual-hash near-duplicate grouping for resize / re-encode catches. **Deferred: an optional connector to a self-hosted image service.** Partially built, never finished, and deliberately not completed. It sits behind a cargo feature that is off by default and absent from every release build, so shipped artifacts do not contain it and the UI does not offer it. Do not treat it as a supported feature — the remaining work, and the decision to defer, are tracked internally rather than here.

---

## Native Filen development and testing

The `desktop` feature includes both native Filen and Internxt. Minimal/mobile
builds select provider features explicitly and still need target/device
qualification. There is no Python subprocess fallback. See
[the shared storage-engine design](docs/STORAGE_ENGINE_ARCHITECTURE.md) for reuse
from the Flutter apps, runtime boundaries, licenses and tests:

The Filen and Internxt clients live in
[crisp-cloud-rs](https://github.com/CrispStrobe/crisp-cloud-rs) and are pinned
by git `rev` in `src-tauri/Cargo.toml`; test or change them there:

```bash
# Native client and CLI, in a crisp-cloud-rs checkout at the pinned rev
# (python3 scripts/crisp_cloud_rev.py prints it)
cargo test -p crisp-filen --lib
cargo run -p crisp-filen -- --help

# Back in CrispSorter:

# Tauri desktop build with native Filen routing
cargo check -p crispsorter --features desktop,drive-filen-native

# Mobile compile check: no desktop subprocess or OpenSSL features
cargo check -p crispsorter --no-default-features \
  --features drive-filen-native --target aarch64-apple-ios
```

The live suite is opt-in and creates/cleans unique test folders. Provide
credentials through the shell environment; do not commit them:

```bash
export FILEN_EMAIL="$(sed -n 's/^FILEN_LOGIN=//p' /path/to/.env)"
export FILEN_PASSWORD="$(sed -n 's/^FILEN_PW=//p' /path/to/.env)"
# in the crisp-cloud-rs checkout
  cargo test -p crisp-filen --test filen_live \
  -- --ignored --nocapture --test-threads=1
```

The hermetic suite covers gateway response parsing, listing-cache
invalidation, retries, concurrency limits, recursive wildcard matching,
range/resume behavior, mutations, and cryptographic vectors from Filen's MIT
Go SDK. The live suite covers Rust↔Python interoperability plus upload,
download, search, timestamps, replace, copy, trash, restore, and batch paths.

### Generic cloud-provider live tests

Google Drive, OneDrive, and generic WebDAV use separate ignored live tests at
the `CloudDrive` boundary. They never run in ordinary unit test commands and
never query the OS keychain. Supply a short-lived OAuth bearer token for the
API providers, or WebDAV credentials explicitly:

```bash
export CRISPSORTER_GOOGLE_ACCESS_TOKEN='...'
cargo test -p crispsorter --lib google_drive::tests::google_drive_live_file_round_trip \
  -- --ignored --nocapture --test-threads=1

export CRISPSORTER_ONEDRIVE_ACCESS_TOKEN='...'
cargo test -p crispsorter --lib onedrive::tests::onedrive_live_file_round_trip \
  -- --ignored --nocapture --test-threads=1

export WEBDAV_TEST_URL='https://cloud.example/remote.php/dav/files/user/'
export WEBDAV_TEST_USER='user'
export WEBDAV_TEST_PASS='...'
cargo test -p crispsorter --lib webdav::tests::webdav_live_write_read_delete_roundtrip \
  -- --ignored --nocapture --test-threads=1
```

Each test uses a unique temporary name, verifies provider operations, and
removes its remote fixtures. Run these only against accounts dedicated to
test mutations. The manual GitHub Actions live job accepts the same values as
repository secrets; ordinary CI remains hermetic.

See [docs/cloud-provider-parity.md](docs/cloud-provider-parity.md) for the
provider contract, security lessons, queue/restore design, test matrix, and
remaining implementation gaps.

## Headless CLI mode

The same binary doubles as a CLI tool. Detection is on the first argument — running `crispsorter` with no args (the typical GUI launch) bypasses clap entirely.

Registered-drive search is available headlessly as well as in the GUI:

```bash
crispsorter drives search --drive <drive-id> "report" --path /documents
crispsorter drives search --drive <drive-id> "invoice" --content --json
```

Search is bounded to depth 8 (maximum 32) and 100 results by default. Filename matching is
the default; `--content` additionally reads only provider-readable files up to
256 KiB. This is a bounded fallback, not unrestricted provider full-text
search.

```bash
crispsorter version
crispsorter doctor                                     # OCR engines, embedder cache, etc.
crispsorter index init --model bge-m3 --device metal   # download embedder weights
crispsorter index ingest /path/to/docs                 # full extraction + embedding pipeline
crispsorter index stats                                # docs / chunks / fts-docs counts

# Ad-hoc OCR (needs --features crispembed) — run the smart pipeline on one file.
# Primary engine + optional pre-processors + optional post-processor + output format:
crispsorter ocr scan.pdf                               # plain text to stdout
crispsorter ocr scan.png --engine tesseract --source-type scanned_doc \
    --denoise --punct-model fireredpunc                # cleanup+denoise → Tesseract-LSTM → punctuation restore
crispsorter ocr paper.pdf --render hocr                # hOCR (XHTML + region geometry)
crispsorter ocr paper.pdf --render alto --out paper.xml
crispsorter ocr paper.pdf --render pdf  --out paper-searchable.pdf  # searchable PDF (binary → needs --out)
# --pdfa currently fails explicitly: archival conformance has not been validated.
# The separate PDF metadata helper does not make arbitrary PDFs PDF/A-conformant.
crispsorter ocr photo.jpg --layout --drop-headers-footers          # layout-aware reading order
crispsorter ocr lowres-scan.png --sr                               # super-resolve (PAN 4×) low-res pages before OCR
crispsorter ocr blurry-scan.jpg --restore                          # Restormer denoise+deblur before OCR
crispsorter ocr book-photo.jpg --dewarp --restore --sr --sr-engine esrgan  # full restore chain: dewarp → deblur → SR (Real-ESRGAN)

# OCR models: nothing is downloaded during recognition. Before OCR the CLI
# prints the models the run needs (size, licence); on a terminal it asks
# [y/N], a script must pass --yes, and a non-terminal run without it exits
# non-zero listing the missing models. Downloads are SHA-256 verified,
# resumable, and land in the shared cache (CRISPEMBED_CACHE_DIR, default
# ~/.cache/crispembed) the app uses too.
crispsorter models plan tesseract --language deu           # what the engine needs, installed or not (-f text|json)
crispsorter models pull tesseract --language deu           # install with progress on stderr
crispsorter models pull paddle --language ja                # PaddleOCR (CJK recognizer) and ocrs weights too
crispsorter --yes ocr scan.png --engine qwen2vl            # scripts: download what is missing without asking
crispsorter --offline ocr scan.png --engine tesseract      # never download; fail if a model is missing
#   --download-models is an alias of --yes; restricted models still need --accept-license.

# Key-information extraction (KIE) — pull structured fields from a document.
crispsorter kie receipt.png --labels "total,date,vendor,tax"       # OCR + zero-shot NER → label·value·score
crispsorter kie invoice.pdf  --labels "invoice number,due date,amount" -f json
crispsorter kie form.png --labels "name,date,total" --lilt              # layout-aware (LiLT) extraction
#   The same labels under Settings → NER also tag documents at ingest, so the
#   fields become searchable (e.g. `total:€42.50`). See docs/ocr-workflow.md.

# Table structure recognition — parse a table image into HTML (rule-based + per-cell OCR).
crispsorter table invoice-table.png                                # → HTML <table>
crispsorter table receipt.png --grid                               # just rows × cols (no OCR)
#   engines: dbnet_trocr|surya|tesseract|got|glm|qwen2vl|internvl2
#   --render: text(default)|hocr|alto|pdf   ·  full flag list: crispsorter ocr --help

# PDF read / edit (P27 + P32) — pure Rust, no qpdf or Ghostscript needed.
crispsorter pdf info report.pdf                        # pages, size, metadata
crispsorter pdf text report.pdf                        # the text layer (use `ocr` for scans)
crispsorter pdf merge a.pdf b.pdf --out both.pdf
crispsorter pdf extract book.pdf --pages 3,7-9 --out excerpt.pdf
crispsorter -f text pdf documents stack.pdf            # where each document starts, e.g. 1-3,4,5-9
crispsorter pdf split stack.pdf --documents --out-dir split/   # one PDF per document
#   Builds with the `doc-split` feature; see docs/ocr-workspace.md.
crispsorter pdf compress scan.pdf --out smaller.pdf    # deflate streams + pack objects
#   Images are never recompressed; reports what it actually deflated, and
#   discards the output if the page count or catalog changed.

# Real redaction — removes the glyphs, then covers the area.
crispsorter pdf redact-regions contract.pdf --rect 1,72,640,220,14 --out clean.pdf
#   `pdf redact --patterns …` is the older, VISUAL-ONLY blackout and says so.

# Text editing (tiers 1–2): cover-and-retype, or substitute in place.
crispsorter pdf overprint form.pdf --rect 2,72,300,180,16 --text "Grace Hopper" --out fixed.pdf
crispsorter pdf substitute-text draft.pdf --find 2025 --replace 2026 --out final.pdf

# Text regions — wrap and align inside a box, with real base-14 glyph widths.
crispsorter pdf text-region page.pdf --rect 1,72,400,220,120 \
    --text "$(cat note.txt)" --font times-roman --size 10 --align justify --out noted.pdf
#   Overflow is reported and NOT drawn; characters the face lacks are listed.

# AcroForms + annotations
crispsorter pdf form-fields tax.pdf -f json
crispsorter pdf fill-form tax.pdf --set "fullName=Ada Lovelace" --out filled.pdf
crispsorter pdf flatten-form filled.pdf --out flat.pdf
crispsorter pdf annotations paper.pdf                  # the PDF's own /Annots
crispsorter pdf export-annotations paper.pdf --to markdown --out notes.md
crispsorter pdf import-annotations paper.pdf           # into the FTS-searchable store
crispsorter pdf kindle-import "My Clippings.txt" --doc-id book --document book.pdf
#   full verb list: crispsorter pdf --help

# DOCX surgery (P30) — OOXML-level operations via crisp-docx.
crispsorter docx check contract.docx                    # 7 structural checks, exit 1 on issues
crispsorter docx info contract.docx                     # page geometry, default font, styles
crispsorter docx headings scanned.docx                  # infer H1/H2/H3 from bold + font size
crispsorter docx restyle --source draft.docx --blueprint house-style.docx --out final.docx
crispsorter docx convert-notes paper.docx --to endnotes --out paper-endnotes.docx
crispsorter docx inject-footnotes paper.docx \
    --note '1=See Barth, KD II/2' --note '2=ibid.' --out annotated.docx
crispsorter docx normalize-quotes text.docx --style german --out text-de.docx
crispsorter docx strip-rsids bloated.docx --out clean.docx

crispsorter index search "karl barth"                  # BM25 FTS

# Richer search (P13.7) — cloud-backup parity filter set
crispsorter index search "klimaschutz" \
    --ext pdf,docx --lang de --year-min 2020 \
    --folder-prefix /Users/foo/papers \
    --min-size 100KB --max-size 50MB \
    --after 2023-01-01 \
    --limit 30 -f table
crispsorter index search "podcast" \
    --ext mp3,wav,m4a --audio-duration-min 600 --audio-duration-max 3600 \
    --lang en --limit 20
crispsorter index search "berlin" \
    --ext jpg,png --image-camera-make Apple --after 2024-01-01 -f json
crispsorter index list-failed --retryable-only
crispsorter index retry-failed [--dry-run]
crispsorter index export-cidx my-archive.cidx --include-fts
crispsorter index inspect-cidx my-archive.cidx
crispsorter index ingest-cb-manifest backup-manifest.db # import file metadata only

crispsorter batch add ~/Downloads/papers/              # enqueue for the GUI
crispsorter batch list
crispsorter batch process --llm-url http://localhost:11434/v1 --llm-model llama3 \
                          --path-template '{Author}/{Year}/{Title}' \
                          --out-plan plan.json         # → JSON sort plan
crispsorter batch apply plan.json                      # execute the plan

crispsorter chat query "Was ist die Hauptthese?" --context-files paper.pdf

# Audio + video transcription (P13.5 — needs --features crispasr-metal / -cuda / -vulkan)
crispsorter chat transcribe interview.mp3                         # whisper, plain-text to stdout
crispsorter chat transcribe interview.mp3 -f json -o out.json     # JSON envelope with decode metadata
crispsorter chat transcribe long-recording.wav --stream            # partials to stderr as Whisper commits
                                                                   # rolling windows (step=3000ms /
                                                                   # length=10000ms / keep=200ms);
                                                                   # final transcript still routes to -o.
crispsorter chat transcribe ja-podcast.m4a \
    --backend parakeet --policy auto --fallback whisper \
    --language auto --lid-model ~/models/cld3-f16.gguf
# → LID detects ja, parakeet doesn't speak Japanese, routes to whisper automatically.
# JSON output carries: detected_language, confidence, decision, used_backend.

crispsorter chat transcribe bosnian-interview.wav \
    --language bs --translate-to en --translate-backend m2m100
# → transcribe via whisper (Bosnian is in whisper's 99 langs), then translate
#   transcript bs → en via m2m100.  JSON output carries the original + translation.

# TTS — synthesise to WAV via CrispASR TTS backends
crispsorter chat tts "Hello, world." --output /tmp/hello.wav
crispsorter chat tts "Hallo Welt." --backend orpheus --speaker Anton --output /tmp/de.wav
crispsorter chat tts "..." --backend qwen3-tts --voice ~/voices/sample.wav \
    --voice-ref-text "..." --output /tmp/cloned.wav

crispsorter catalog scan ~/Volumes/Backup --hash sha256 --out backup.caf
crispsorter catalog find-dupes Backup1.caf Backup2.caf --strategy hash:sha256

# Photos / Bilder vertical (P13)
crispsorter images extensions                          # print canonical IMAGE_EXTS
crispsorter images count                               # image-row count in the local index
crispsorter images list --limit 20                     # newest-first photo rows
crispsorter images thumbnail /tmp/x.jpg --size 256 --out /tmp/x.png
crispsorter images pdf *.JPG --out homework.pdf --black-and-white --perspective
crispsorter images exif /tmp/x.jpg                     # curated EXIF (json/text)
crispsorter images duplicates                          # SHA-256 dup clusters
crispsorter images near-duplicates --threshold 8       # pHash near-dup clusters


crispsorter completion zsh > ~/.zsh/completions/_crispsorter
crispsorter manpage --out /usr/share/man/man1/
```

Image-only PDF preparation needs the paired native PDF build and runs without OCR or models; see [CLI options and runtime requirements](docs/images-pdf-cli.md).

The catalog primitives also ship as a tiny standalone binary (`crispcat`) — `cargo install --path crates/crispcat-cli`. No Tauri, no LanceDB, no embedder; just `.caf` I/O, parallel scanner, duplicate engine.

---

## Runtime modes

CrispSorter has three runtime modes (Settings → Search Index → Backend):

| Mode | Reads | Writes | Use case |
|---|---|---|---|
| **Standalone** (`local`) | local LanceDB + Tantivy | local | single machine, fully offline (default) |
| **Server** (`remote`) | self-hosted `crisp-index-server` | remote via HTTP | index lives on a VPS or GPU box |
| **Hybrid** (`hybrid`) | local-first cache | local + mirror to remote outbox | laptop ↔ VPS, offline-capable |

In Hybrid mode, writes go to the local cache and queue to a SQLite **sync outbox** (`sync_outbox.db`). A background worker drains the outbox to the remote server when it's reachable. The nav sidebar shows a `⇅ N` chip indicating pending count + online state; clicking it triggers an immediate push.

---

## Search index

CrispSorter can index files directly; no separate backup repository or server is
required. In **Settings → Search Index**, enable the local index and choose an
embedding model. Add an existing folder through the index ingest view, or use:

```bash
crispsorter index ingest --text-only /path/to/documents
crispsorter index search "search terms"
crispsorter index stats
```

For semantic search, enable vector embeddings in Settings and initialise an
embedding model before ingesting. Passage chunks use the loaded tokenizer and
its actual context limit. GGUF backends that do not expose a tokenizer cannot
yet perform vector indexing; use an ONNX backend or text-only mode.

The model must match when indexing and searching vectors. Extraction failures
and image-only PDFs may need a different parser or OCR; check ingest results and
failed files. A backup manifest alone contains metadata, not the body text or
vectors. If the original files are still present, index that folder directly.
Otherwise restore the files first, or register a supported cloud drive, scan it
in the index ingest view and promote selected files to extract and embed them.
An encrypted archive is a single file to a cloud drive until its contents are
restored; scanning it does not index its members.

For saved articles, import exported article files such as Markdown or HTML into
that local index. Exported URLs and tags in supported Markdown frontmatter can
be retained. The optional cloud-backup connector is available in desktop builds
when a compatible server URL and credential are configured; the client does not
need a server checkout. Open the federated search view to search the remote
index and open an article's source URL. Importing metadata and article bodies
are separate choices; remote search requires a reachable, authenticated server.

In **Settings → Secret storage**, users can choose an encrypted file vault or
session-only storage instead of the OS keychain; an existing named macOS
keychain can also be selected. For headless compatible-server clients,
`CB_SYNC_API_KEY` or `CB_SYNC_API_KEY_FILE` supplies the token without opening
any vault. On Unix the token file must be accessible only to its owner. A
device-keyed file vault does not require a password, but its key is stored on the
same device; a passphrase vault offers stronger protection against file copies.

CrispSorter can build a searchable index of your sorted documents — combining BM25 full-text search (Tantivy) with dense vector search (LanceDB) fused via Reciprocal Rank Fusion (RRF). This lets you ask natural-language questions across your entire library.

Open **Settings → Search Index → Index manager** to add an existing index or
create one in an empty folder. Select a saved index and choose **Open index**
to make it active. A new local entry starts in full-text mode with embeddings
off. Removing an entry from the manager leaves its files on disk.

Use **Search in Library** or **Ctrl/⌘+Shift+F** to jump to the active index's
search box. Select the active index name in Search to open the Index Manager.
Your typed query stays in the search box as you switch indexes. Run it when
you are ready to search the newly opened index. Query help, full-corpus
reports and document actions are available in the information disclosures.

### Two backends

#### Local backend (default)

Everything runs on your machine.

```
Documents
  └─► Extract text / markdown (PDF, DOCX, TXT, MD)
  └─► Chunk text (sliding window, configurable size)
  └─► Embed locally (fastembed — BGE-M3, E5-Large, MiniLM, …)
  └─► Write to local LanceDB + Tantivy
  └─► Search via hybrid RRF
```

Best for: privacy-first use, laptops with enough RAM, small-to-medium libraries.

#### Remote backend (crisp-index-server)

Embedding happens locally; storage and search happen on your self-hosted server.

```
Documents
  └─► Extract text / markdown  (same as local)
  └─► Chunk + embed locally    (fastembed — required even in remote mode)
  └─► POST /v1/ingest          ──► crisp-index-server VPS
                                       ├── LanceDB (ANN)
                                       └── Tantivy (BM25)
  └─► POST /v1/search          ──► server runs hybrid RRF
                                       └─► results returned to app
```

Best for: shared team libraries, very large corpora, keeping client storage small.

No GPU is needed on the server — all neural embedding is done by the client.

---

### GPU acceleration

The local embedder uses ONNX Runtime with automatic execution-provider selection:

| Setting | Backend used |
|---|---|
| `Auto` (default) | CoreML + Metal on macOS · CUDA on Windows/Linux · CPU fallback |
| `Metal` | Apple CoreML / Metal / Neural Engine (macOS only) |
| `CUDA` | NVIDIA CUDA (Windows/Linux) |
| `CPU` | Force CPU — lower memory pressure, no GPU required |

On an M-series Mac with BGE-M3, expect ~2–3 GB RAM (ONNX arena + model weights) and ~1–3 s per document for embedding.

---

### Search query syntax

The full-text component of every search mode supports the following syntax:

| Pattern | Meaning | Example |
|---|---|---|
| `word` | Exact term (case-insensitive) | `barth` |
| `word1 word2` | Implicit AND — both terms required | `karl barth` |
| `word1 AND word2` | Explicit AND | `grace AND theology` |
| `word1 OR word2` | Either term | `rahner OR barth` |
| `NOT word` | Exclude term | `NOT nietzsche` |
| `"phrase"` | Exact phrase | `"grace alone"` |
| `word*` | Prefix wildcard | `theolog*` matches *theologisch*, *theology*, … |
| `wor?` | Single-character wildcard | `grac?` |
| `word~2` | Fuzzy match (edit distance) | `barth~1` also matches *Bart* |
| `a w/10 b` | *a* within 10 words of *b* (either order) | `grace w/5 faith` |
| `a pre/5 b` | *a* appears before *b* within 5 words | `sola pre/3 fide` |
| `(a OR b) w/N c` | Grouped proximity | `(faith OR grace) w/20 works` |

> **Hybrid mode** runs full-text and vector (semantic) search in parallel and fuses them with Reciprocal Rank Fusion. You get both keyword precision and semantic recall.

---

### Supported document formats for indexing

| Format | Plain text | Markdown / headings |
|---|---|---|
| PDF | pdfjs-dist text layer | heuristic heading detection |
| DOCX | mammoth plain-text | `mammoth.convertToMarkdown` |
| TXT | direct | — |
| MD / Markdown | direct | `#`/`##`/`###` headings parsed |
| EPUB | native EPUB reader, with recovery for damaged reading-order references | — |
| PPTX | native reader → GFM | one heading per slide (title or number) |
| XLSX / ODT / ODS / ODP / RTF / DOC | anydoc → GFM | `#` headings parsed from the conversion |

Headings extracted from DOCX/MD/PDF are stored in the index and boost search relevance.

#### Office and e-book conversion (`--features anydoc`)

Formats without a native extractor — older PowerPoint, spreadsheets,
OpenDocument, RTF and legacy `.doc` — go through [anydoc](https://github.com/firecrawl/anydoc),
a pure-Rust converter when that optional feature is enabled. EPUB has a
native reader and can fall back to anydoc when available. Both run without a
subprocess or network.

```bash
crispsorter convert budget.xlsx --out budget.md    # → file (GFM tables)
crispsorter convert report.odt --emit headings     # → outline only
crispsorter index ingest ./papers --anydoc auto    # default: additive only
```

#### PowerPoint (`.pptx`) — native reader, no feature required

`.pptx` does **not** go through anydoc. It has its own OOXML reader
(`extractors/pptx.rs`, built on `zip` + `quick-xml`) because three things a
deck needs are exactly what a generic converter drops:

- **Reading order from geometry.** Shapes are sorted by their `<a:off>`
  offset — top-to-bottom, then left-to-right — not by XML document order.
  Dragging a box up the slide does not rewrite the XML, so the two routinely
  disagree. Shapes that inherit position from the layout keep XML order and
  sort last.
- **Comments**, from both the classic (`p:cm`) and modern (`p188:cm`) parts,
  with author names resolved from `commentAuthors.xml` / `authors.xml`.
- **Slide boundaries.** Every slide gets its own numbered heading, titled or
  not, so per-slide provenance survives.

Slide order comes from the presentation's `sldIdLst`, not from `slideN.xml`
filenames — reordering a deck in PowerPoint rewrites the former and leaves
the latter alone.

```bash
crispsorter convert deck.pptx                          # → Markdown, slides as ## sections
crispsorter convert deck.pptx --emit docx --out d.docx # → Word, slide titles as real Heading 1
crispsorter convert deck.pptx --emit rtf  --out d.rtf  # → Rich Text
crispsorter convert deck.pptx --emit headings          # → slide outline
crispsorter convert deck.pptx --no-comments --no-notes # → body text only
crispsorter convert deck.pptx --wrap-text 80           # → wrap paragraphs
crispsorter convert deck.pptx --xml-order              # → authoring order instead
crispsorter convert deck.pptx --engine anydoc          # → generic converter instead
```

The default is overridable in both directions. `--engine anydoc` sends a
`.pptx` through the generic converter — useful to compare the two, or when a
deck trips the native reader; `--engine native` forces the dedicated reader
and fails if the format has none. The PPTX-only flags have no effect under
`--engine anydoc` (it models neither comments nor geometry) and the command
says so rather than silently ignoring them.

The same override exists on the ingest side: `index ingest --anydoc prefer`
routes `.pptx` (and PDF, DOCX, CSV) to anydoc instead of the native
extractor, falling back automatically if the conversion fails or comes back
empty.

All of the above is also available in the GUI: the document tab has a
**Convert** panel next to the PDF and DOCX ones. It asks the backend what the
chosen file and this build can actually do, then disables what is unreachable
(Word/RTF off the native path, every non-`.pptx` format on a build without the
converter) rather than offering it and failing. Preview renders in place;
"Convert and save" writes a file.

Images and charts are not extracted — a picture on a slide needs
`crispsorter ocr`, not conversion. Legacy binary `.ppt` is handled by anydoc
instead, and so needs `--features anydoc`.

`--anydoc` picks how far the converter reaches:

| Mode | Behaviour |
|---|---|
| `auto` (default) | Only formats nothing else reads. Cannot change how an already-supported file extracts. |
| `prefer` | Also takes PDF, DOCX and CSV ahead of the native extractors — Markdown structure instead of flat text, at the cost of the OCR ladder (PDF) and heading inference (DOCX). Falls back to the native path whenever conversion fails or returns near-empty text. |
| `never` | Pins the pre-anydoc behaviour. |

The feature is **off by default and not part of the `desktop` set**: the
upstream crate is new and still landing correctness fixes in exactly these
formats. It is pinned to an exact version — bump it deliberately, with the
extractor tests re-run, rather than via `cargo update`.

Scanned pages still need OCR, not conversion — use `crispsorter ocr`.

---

### Embedding models

CrispSorter ships with a carefully benchmarked set of embedding models. All run entirely on-device via ONNX Runtime with optional CoreML / CUDA acceleration.

#### Benchmark results

Measured on Apple M-series (CPU-only, batch=32, 3 documents, hybrid search).
`ch/s` = document-chunks embedded per second · `Acc` = top-1 retrieval accuracy (0–1) · `RSS` = resident memory while the model is loaded.

| Model | Dims | ch/s | Acc | RSS MB | Notes |
|---|---|---|---|---|---|
| Jina-v2 Small EN | 512 | 8.56 | 1.00 | 2421 | Fast encoder, English |
| Multilingual MiniLM | 384 | 6.10 | 1.00 | 2505 | Fastest multilingual; lower quality |
| Qwen3-Emb uint8 (calibrated) | 1024 | 6.01 | 1.00 | 1407 | Compact, calibrated quant |
| **Octen-0.6B INT8** (default) | 1024 | 6.09 | 1.00 | 1348 | ✅ Best balance; recommended |
| Octen-0.6B INT8 Full | 1024 | 6.35 | 1.00 | 1207 | Smallest RAM (~1.2 GB); embedding table also quantized; 570 MB file |
| Qwen3-Emb INT8 | 1024 | 5.78 | 0.50 | 1857 | Lower accuracy on hybrid test |
| Jina-v2 Base EN | 768 | 6.85 | 1.00 | 2843 | Solid English encoder |
| Snowflake Arctic-L v2 | 1024 | 5.77 | 1.00 | 2479 | |
| BGE-M3 | 1024 | 2.39 | 1.00 | 3266 | Also produces sparse vectors for hybrid BM25+dense fusion |
| **Octen-0.6B INT4** | 1024 | 2.62 | 1.00 | 1151 | 🔋 Lowest RAM; good for constrained machines |
| PIXIE-Rune-v1.0 | 1024 | 4.04 | 1.00 | 3489 | 74 languages |
| Octen-0.6B FP32 | 1024 | 3.89 | 1.00 | 2590 | Reference; no accuracy gain over INT8 |
| Jina-v5 Nano | 768 | 1.98 | 1.00 | 2051 | 32k context |
| Jina-v3 | 1024 | 0.16 | 1.00 | 5153 | Multilingual, very slow on CPU |

#### About the Octen models

**Octen-Embedding-0.6B** is a Qwen3-0.6B fine-tune trained specifically for semantic search and retrieval. The FP32, INT8, and INT4 ONNX files are produced by our own `export_octen_onnx.py` / `quantize_octen_int8.py` / `quantize_octen_int4.py` scripts from the original `Octen/Octen-Embedding-0.6B` safetensors — no third-party ONNX conversions.

| Variant | File size | Quantisation method | RAM (RSS) |
|---|---|---|---|
| FP32 | 2.38 GB | none (reference) | ~2.6 GB |
| INT8 | 1.06 GB | ORT dynamic, MatMul-only, per-tensor | ~1.3 GB |
| INT8 Full | 0.57 GB | ORT dynamic, MatMul + Gather (embedding table) | ~1.4 GB |
| INT4 | 0.90 GB | ORT `MatMulNBits`, block_size=32, symmetric | ~1.2 GB |

The embedding layer (token lookup table, ~600 MB) is intentionally left in FP32 in the INT8 and INT4 variants — quantising it saves memory but measurably degrades multilingual quality. The INT8 Full variant does quantise the embedding table, saving ~450 MB vs INT8.

All four variants maintain **1.00 retrieval accuracy** on the benchmark suite (top-1 hybrid search). INT4 is ~15% smaller than INT8 but runs at roughly half the throughput on CPU due to `MatMulNBits` dequantisation overhead. Choose INT8 for speed, INT4 if you need to minimise resident memory.

#### Quantization quality metrics

Measured on Apple M-series (CPU, batch=1, 8 texts across 3 language-topic pairs).
`Cosine drift` = mean cosine similarity between quantized and FP32 embeddings (1.0 = identical) · `Min drift` = worst-case per-vector cosine · `Triplet margin` = mean (sim(anchor,positive) − sim(anchor,negative)) · `Anisotropy` = avg pairwise cosine over 8 diverse texts (lower = more uniform embedding space).

| Variant | Cosine drift (mean) | Cosine drift (min) | Ordering (3/3) | Triplet margin | Anisotropy | Unit-norm |
|---|---|---|---|---|---|---|
| INT8 (MatMul-only) | 0.8301 | 0.6737 | ✅ 3/3 | 0.2398 | 0.2358 | ✅ |
| INT8 Full (+ Gather) | 0.8382 | 0.6975 | ✅ 3/3 | 0.2604 | 0.2245 | ✅ |
| INT4 (MatMulNBits) | **0.9451** | **0.9303** | ✅ 3/3 | 0.2412 | 0.2333 | ✅ |

**Notable finding:** INT4 has *higher* cosine fidelity to FP32 than INT8, because `MatMulNBits` uses fine-grained block-wise quantisation (block_size=32) while dynamic INT8 uses coarser per-tensor calibration. All three quantised variants correctly rank semantically related pairs above unrelated ones across English and German texts.

### Settings UI (Settings → Search Index)

| Setting | Description |
|---|---|
| **Enable search index** | Toggle indexing on/off globally |
| **Search mode** | `Text` (BM25 only), `Vector` (ANN only), or `Hybrid` (RRF + optional sparse) |
| **Backend** | `Local` (on-device LanceDB) or `Remote` (crisp-index-server) |
| **Remote URL** | Base URL of your crisp-index-server, e.g. `https://crisp.example.com` |
| **Remote API key** | Bearer token configured on the server (`CRISP_API_KEY`) |
| **Embedder model** | 36 variants spanning BGE / E5 / MiniLM / Nomic / Mxbai / Snowflake / PIXIE / Qwen3 / Octen / Jina / GTE / EmbeddingGemma. Asymmetric query/passage prefixes auto-applied per model. |
| **Inference Backend** | `ONNX` (fastembed/ORT) or `GGUF` (CrispEmbed — Metal/Vulkan/CUDA via llama.cpp); only shown for models with both backends |
| **Reranker** | Optional cross-encoder rerank pass over the top-N hybrid hits (BGE-Reranker v2-m3 / base, Jina-Reranker v2 multilingual). GGUF only. |
| **Matryoshka dim** | Truncate embeddings to a smaller dim (128/256/384/512/768) — only meaningful for MRL-trained models (BGE-M3, Snowflake Arctic L v2, PIXIE-Rune). GGUF only. |
| **Device** | `Auto`, `CPU`, `Metal` (macOS), `CUDA` (Windows/Linux) |
| **Model cache directory** | Where downloaded weights live (ONNX + GGUF + reranker). External-volume override survives app re-installs. Honours `CRISPSORTER_MODEL_CACHE_DIR` env var. |
| **Data directory** | Where local LanceDB + Tantivy files are stored |
| **Apply & Init** | Apply settings and (re)initialise the index |
| **Build IVF-PQ** | Build approximate nearest-neighbour index after bulk ingest (≥ 10 000 rows) |

> The embedder model and dimension **must match** between client and server. Change `EMBED_DIMS` on the server when switching models.

---

### Location tracking

When a file is moved during a sort operation, CrispSorter updates its stored `location_uri` in the index so search results always point to the current file path. URIs follow the scheme:

```
crisp+local://<machine-uuid>/<user-uuid>/absolute/path/to/file.pdf
```

Remote backend: the update is sent as `POST /v1/docs/:doc_id/location`.

---

### Building the ANN index (IVF-PQ)

LanceDB performs a flat brute-force scan on small datasets. Once you have indexed ≥ 10 000 chunks, click **Build IVF-PQ** in Settings (or call `POST /v1/admin/build-ivf-pq` on the server) to build an approximate nearest-neighbour index. Vector search becomes ~10–100× faster on large libraries.

---

## Development

### Prerequisites

- **Node.js** (LTS)
- **Rust** via [rustup.rs](https://rustup.rs/)
- **Windows GPU** (optional): CUDA 12.x + Visual Studio Build Tools with "Desktop development with C++"

### Quick start

```bash
npm install
npm run tauri dev
npm run tauri build
```

### Build artifacts location (optional, recommended for low-disk macOS / Linux)

A full Tauri build of this workspace can grow `target/` to **20–25 GB**.
On a 460 GB MacBook Pro that fills the boot disk fast, especially with
sibling repos (`fastembed-rs`, `CrispEmbed`, …) all building locally.

The recommended setup keeps every Rust project's build artifacts on an
external volume, isolated per-repo, via a tiny zsh wrapper around
`cargo`.  Add to `~/.zshenv` (so it's picked up by both interactive
shells and scripts):

```sh
cargo() {
  local root
  root="$(git rev-parse --show-toplevel 2>/dev/null)"
  if [[ -n "$root" && -z "$CARGO_TARGET_DIR" && -d <external-volume> ]]; then
    CARGO_TARGET_DIR="<external-volume>/code/cargo-target/$(basename "$root")" \
      command cargo "$@"
  else
    command cargo "$@"
  fi
}
```

Each repo's compiled artifacts land at
`<external-volume>/code/cargo-target/<reponame>/`.  The wrapper falls back
to the default `./target/` when not in a git repo, when
`CARGO_TARGET_DIR` is already set (one-off overrides win), or when the
external volume isn't mounted — so it's safe to leave on for any machine.

Per-repo subdirs (instead of one shared `target-dir`) keep `cargo clean`
scoped to the current repo and avoid feature-flag thrash between projects.

Adapt the path to your own external volume, or drop the `-d <external-volume>`
guard if you'd rather always redirect.

### Windows — optimised scripts

```powershell
# Set up MSVC / Rust environment paths
.\paths.ps1

# Dev mode (add --clean for a fresh build after feature-flag changes)
.\recompile.ps1

# Production .exe (add --clean for a fresh full rebuild)
.\recompile-exe.ps1

# Build production installer and publish to GitHub
.\release.ps1
```

`recompile.ps1` and `recompile-exe.ps1` automatically pick up CrispEmbed
when the sibling repo (`..\CrispEmbed`) and a staged prebuilt
(`src-tauri\crispembed-prebuilt\crispembed.lib`) are both present — they
delegate to `enable-crispembed.ps1` with the matching `-Mode` and pass
`--clean` through. Pass `--no-crispembed` to opt out for a single run
without removing the staged prebuilt.

`download-llama-backends.ps1` downloads pre-built llama.cpp binaries for Windows.

### Optional: CrispEmbed (GGUF) backend

CrispSorter ships with two embedding backends: **FastEmbed (ONNX)** by default,
and **CrispEmbed (GGUF)** as an opt-in. CrispEmbed reuses the llama.cpp GPU
stack (Vulkan / CUDA / Metal), gives smaller model files via GGUF
quantisation, and is significantly faster on supported models (≈ 9× faster
than FastEmbed on MiniLM-L6 per the upstream benchmarks).

**It is feature-gated at compile time.** Default builds (`recompile.ps1`,
`npm run tauri dev`) deliberately *do not* link CrispEmbed in, because:

- The high-level `crispembed` Rust crate lives in the sibling repo
  [CrispStrobe/CrispEmbed](https://github.com/CrispStrobe/CrispEmbed)
  (Cargo path dep at `../../CrispEmbed/crispembed`).
- The native C++ library can either be built from source via CMake
  (~15 minutes) or downloaded as a prebuilt tarball from CrispEmbed's
  GitHub release.

To enable it, use the **`enable-crispembed`** helper instead of `recompile`:

```powershell
# Windows (dev)
.\enable-crispembed.ps1

# Windows (production .exe)
.\enable-crispembed.ps1 -Mode build

# Force a specific GPU backend (default: vulkan on Win/Linux, metal on macOS)
.\enable-crispembed.ps1 -Backend cuda
.\enable-crispembed.ps1 -Backend cpu

# Skip the prebuilt download (reuse already-extracted libs)
.\enable-crispembed.ps1 -SkipDownload
```

```bash
# macOS / Linux
./enable-crispembed.sh
./enable-crispembed.sh build               # production
./enable-crispembed.sh dev --backend cuda
./enable-crispembed.sh dev --skip-download
```

The script:

1. Ensures the `CrispEmbed` source repo is checked out at `..\CrispEmbed`
   (`gh repo clone` if missing).
2. Downloads the OS-matching prebuilt C++ library tarball from CrispEmbed's
   latest GitHub release into `src-tauri\crispembed-prebuilt\`.
3. Sets `CRISPEMBED_SYS_LIB_DIR` so `crispembed-sys` links the prebuilt
   instead of running its own CMake build.
4. Copies `crispembed.dll` + `ggml*.dll` into:
   - `src-tauri\target\debug\` and `src-tauri\target\release\` so the dev
     and production .exe can find them at runtime,
   - `src-tauri\bin\` so the Tauri bundler picks them up for the installer
     (per `tauri.conf.json` → `resources: ["bin/*.dll"]`).
5. Hands off to `npm run tauri dev` or `npm run tauri build` with the
   matching Cargo feature flag (`crispembed-vulkan` / `crispembed-metal` /
   `crispembed-cuda` / `crispembed`).

Once it succeeds, the **CrispEmbed (GGUF)** option in *Settings → Search Index*
is no longer greyed out for models that have a verified GGUF equivalent
(PIXIE-Rune, Snowflake Arctic-L v2, Octen-0.6B, Jina v5, Qwen3-Embedding,
BGE-large-EN-v1.5, multilingual-E5-large, mxbai-embed-large-v1,
nomic-embed-text-v1.5).

#### GPU acceleration with CrispEmbed

The upstream **prebuilt CrispEmbed tarballs are CPU-only** (no
`ggml-cuda.dll` / `ggml-vulkan.dll` / `ggml-metal.dylib`). If you pass
`-Backend cuda` / `vulkan` / `metal`, the script still runs and the app
still launches, but inference falls back to CPU. The script prints a
warning when this happens.

For real GPU acceleration, build CrispEmbed from source and point the
script at the resulting library directory:

```powershell
# 1. Build CrispEmbed with the GPU backend you want
cd ..\CrispEmbed
.\build-cuda.bat            # or .\build-vulkan.bat
cd ..\CrispSorter

# 2. Tell the enable script to use that build instead of the GH release tarball
.\enable-crispembed.ps1 -Backend cuda -LibDir ..\CrispEmbed\build-cuda\src\Release
```

(The `-LibDir` argument also wins over `CRISPEMBED_SYS_LIB_DIR` in the
environment, so if you've already set that you can simply re-run the
script with `-SkipDownload`.)

Mirroring CrispASR's per-target tarball matrix (CUDA / Vulkan / Metal
variants in upstream CI) is on the roadmap — see
[`PLAN.md`](./PLAN.md) → "CrispEmbed CI: per-target lib tarballs".

### macOS — release script

```bash
# Build production app and publish .dmg to GitHub
./release.sh
```

Requires `gh` CLI authenticated (`gh auth login`) and `create-dmg` (`brew install create-dmg`).

---

## Troubleshooting

### Missing CLI Logs
By default, Tauri 2 does not pipe frontend `console.log` to the terminal. To see these:
1. **Developer Tools**: Right-click in the app and select **Inspect Element** (or `Cmd+Opt+I` on macOS) to open the WebView console.
2. **Rust Logs**: For backend/sidecar logs, run with:
   ```bash
   RUST_LOG=debug npm run tauri dev
   ```

### EPUB Extraction / "process is not defined"
If EPUB extraction fails with a reference to the Node.js `process` global, ensure the global shim in `src/app.html` is present. CrispSorter includes a built-in shim for `process.env`, `process.version`, and `process.cwd()` to support browser-incompatible libraries.

---

## Architecture

The GUI uses Svelte/TypeScript and the application backend uses Rust. SMB, Filen
and Internxt responsibilities, proposed reuse from Flutter, explicit fallback
rules and qualification are documented in
[STORAGE_ENGINE_ARCHITECTURE.md](docs/STORAGE_ENGINE_ARCHITECTURE.md).

| Layer | Technology |
|---|---|
| Frontend | Svelte 5 (Runes) + SvelteKit + Lucide Icons |
| Chat UI | Deep Chat |
| Desktop shell | Tauri v2 (Rust) |
| Native inference | mistral.rs (CUDA / Metal) |
| In-app inference | WebLLM (`@mlc-ai/web-llm`), ONNX Runtime (`@huggingface/transformers`) |
| PDF extraction | pdfjs-dist + pdf-extract (Rust) |
| OCR | Tesseract.js |
| DOCX | mammoth.js |
| Persistence | tauri-plugin-store |
| Embedding (local) | fastembed-rs (ONNX) — fork at `CrispStrobe/fastembed-rs` `feat/new-model-entries` |
| Embedding (GGUF) | [CrispEmbed](https://github.com/CrispStrobe/CrispEmbed) — optional sibling crate; Metal/Vulkan/CUDA via llama.cpp |
| Speech-to-text | [CrispASR](https://github.com/CrispStrobe/CrispASR) — optional sibling crate; 24 ASR backends (Whisper/Parakeet/Qwen3/Granite/Voxtral/Canary/Cohere/OmniASR/…) addressable by string |
| Text-to-speech (CLI / index) | [CrispASR](https://github.com/CrispStrobe/CrispASR) — 5 TTS backends (Kokoro/Qwen3-TTS/VibeVoice-TTS/Orpheus/Chatterbox), 24 kHz mono Float32 output via the `audio::writer` |
| Text-to-speech (GUI auto-speak) | Native platform synth — `say` (macOS), SAPI (Windows), `spd-say`/`espeak` (Linux) |
| Audio + video decode | [`symphonia`](https://github.com/pdeljanov/Symphonia) tier 1 (WAV/MP3/M4A/FLAC/OGG/OPUS/AAC, MP4/MOV/MKV/WebM/M4V demux), `ffmpeg` shell-out tier 2 for the AVI/WMV/FLV/TS/AMR long tail |
| Language ID | [CrispASR](https://github.com/CrispStrobe/CrispASR) — audio LID (Whisper encoder / Silero / Ecapa / Firered) and text LID (CLD3 / GlotLID-V3 / LID-176 fastText, routed by GGUF `general.architecture`) |
| Translation | [CrispASR](https://github.com/CrispStrobe/CrispASR) — 4 MT backends (M2M-100 / WMT21-dense / MADLAD-400 / Gemma4-E2B); on-demand Tauri command + index-time batch column |
| Schema migrations | In-tree `crate::migrations` framework — async `Migration` trait, SQLite version ledger at `<data-dir>/.crispsorter_migrations.db` |
| Vector store (local) | LanceDB (embedded) |
| Full-text (local) | Tantivy (with ASCII-folding for German umlaut search) |
| Folder watcher | `notify` (FSEvents/inotify/ReadDirectoryChangesW) |
| PDF metadata | `lopdf` (/Info dict) + `quick-xml` (XMP packet) |
| Search server | crisp-index-server (axum + LanceDB + Tantivy) |
| Catalog primitives | `crispcat` workspace crate (extracted from `src-tauri/src/catalog/`); standalone CLI in `crates/crispcat-cli` |
| OCR Tier 3 | PaddleOCR DB + SVTR via [`usls`](https://crates.io/crates/usls) (ONNXRuntime); CJK + Latin recognition models |
| Wire types | `crisp-index-protocol` workspace crate — single source of truth for `IngestChunk` / `SearchRequest` / `SearchHit` shapes |

---

## Testing

```bash
# Fast unit tests (no network, no model download)
cargo test -p crispsorter --lib                    # ~200 unit tests across the desktop app
cargo test -p crispcat                           # ~20 unit tests in the catalog library

# Standalone CLI integration tests (compile + spawn `crispcat` binary)
cargo test -p crispcat-cli                       # 8 e2e tests on real .caf files

# Full Tauri-binary smoke tests (require ~30 GB free disk for the build).
# Each test spawns the actual `crispsorter` binary and exercises a real subcommand.
cargo test -p crispsorter --test cli_smoke -- --ignored

# Heavy: full ingest → search → delete e2e.
# Downloads ~90 MB of all-MiniLM-L6-v2 ONNX weights from HuggingFace on first run.
cargo test -p crispsorter --test cli_e2e_embedder -- --ignored
```

The unit-test sweep (`cargo test --workspace`) covers cross-cutting components:
URI round-trips (incl. `crisp+cb-archive://`), failure-reason classification,
EPUB DRM detection (real zip fixtures), background-ingest state machine, OCR
tier dispatch, runtime-mode serde, sync outbox lifecycle, drive registry,
FTS query parser, embedder backend selection, full `.caf` v6/v7/v8 round-trip,
and CrispEmbed GGUF metadata.

The integration tests (`--ignored`) use real files: the `crispcat-cli`
suite scans real folder trees and validates SHA-256 deduplication; the
`cli_smoke` suite exercises `version` / `doctor` / `catalog scan|browse|find-dupes` /
`batch add|list|apply` / `index list-failed|stats` / `completion` / `manpage`;
the `cli_e2e_embedder` suite downloads a small embedder, ingests three text
files, runs BM25 search, exports a `.cidx` archive with the FTS companion,
and verifies `inspect-cidx` reports the right counts.

> **Tip for laptops with tight boot disks:** point Cargo at an external
> volume to keep the build artifacts off `/`:
> ```bash
> CARGO_TARGET_DIR=/Volumes/External/cargo-target/crispsorter \
> cargo test --workspace
> ```

---

## License

**AGPL-3.0** — see [LICENSE](LICENSE).

### Search your Wallabag articles

CrispSorter can import a Wallabag account directly into its local search index;
cloud-backup and a VPS are not required. Enable and initialise **Settings →
Search Index**, and switch vector embeddings off if you only need keyword
search. Under **Wallabag**, enter your HTTPS instance URL, username and password,
and the client ID and secret from an API client created in Wallabag's Developer
settings, then select **Import Wallabag articles**. Credentials are held in
memory by default. Optional save/load buttons use the secret store selected in
Settings, including its session and encrypted-file options; no store is
accessed automatically. HTTP is accepted only for localhost.

Search locally by article title or full text; results include tags (including `wallabag:archived` and `wallabag:starred`
when applicable), a link to
the original article, and a **Read** button for the saved text. Run the import
again to fetch additions and changes. It scans all pages and skips unchanged
articles already present in the index. The import is read-only: articles
removed from Wallabag are not automatically removed locally. The account is not
continuously synchronised, and each run requires credentials to be entered or explicitly loaded again. Large
libraries take longer when vector embeddings are enabled.

The standalone `crates/crispcat-format` library exposes the CAF codec and metadata types with only serde at runtime. It builds outside the application workspace and can be consumed as a pinned Git dependency; `crispcat` keeps compatible re-exports. Existing MIT notices are retained. Registry publication is a separate step.
