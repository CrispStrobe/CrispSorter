# Bulk OCR throughput programme (2026-12-19)

Extends [OCR roadmap](ocr-roadmap.md), especially OCR-18c, without changing its
interactive review/evidence guarantees. Native engine work is tracked in
[CrispEmbed's OCR throughput plan](https://github.com/CrispStrobe/CrispEmbed/blob/main/OCR-THROUGHPUT-PLAN.md).
Existing P20 routing/acceptance and crash recovery are starting points, not
evidence of bulk throughput. All tasks remain unqualified until source-bound
evidence meets their definitions of done.

## Targets and test contract

[Reference run](https://huggingface.co/datasets/davanstrien/britannica-1st-3rd-ocr-1771-1797):
18,544 historical pages, 4 RTX PRO 6000s, ~31 minutes, 3.33 compute pages/s/GPU
and ~2.50 all-in, $5.68 reported cost, 199 truncated regions across 168 pages.
[Two-stage reference recipe](https://huggingface.co/datasets/uv-scripts/ocr/blob/main/paddleocr-vl-1.8-saturate.py)
is PP-DocLayoutV4 + PaddleOCR-VL-1.8, dynamic crop inference, 2400px longest edge.
Use its stable source page IDs and pinned data bytes; do not equate reported
generated text with truth or the current CPU Paddle v4 DB+SVTR path with VL 1.8.

Compare OCR-only/full structured parser separately from end-to-end import,
metadata, embedding and indexing. Record per-stage and all-in duration,
startup-inclusive and model-resident valid pages/s, failures/truncations, CER/WER,
region recall/reading order/table structure, GPU VRAM/utilization and cost.
Use fixed 100/1,000/full-corpus subsets and independent gold panels; retain
existing class-specific quality gates. Mixed intelligent routing is a separate
experiment, not a way to inflate the all-VLM comparison. Report native GPU
fallback as a failure of strict GPU qualification.

## Work packages

| ID | Scope / dependencies | Definition of done |
|---|---|---|
| CS-TH01 (P0) | Resident native bulk OCR CLI/worker, reuse loaded engine and single-page extraction contract | Multiple requests per process without reinitializing same model; owned results per stable ID, structured errors, bounded framing, cancellation/recovery and timestamp tests. No change to existing scalar review path, no claim of shared-graph batch from residency |
| CS-TH02 (P0) | Throughput benchmark mode in bench/ocr distinct from per-page process latency | Mock persistent worker tests; process startup and cold/warm wall time, source/model/config/manifest hashes, complete/error/empty/truncated pages, quality scores, stage timers, GPU strict telemetry; sharding/restart tests; comparison with existing runner without overwriting prior evidence |
| CS-TH03 (P1) | Async producer/consumer pipeline: bounded page rasterization, in-flight prefetch/pixels/bytes, native recognition, output assembly, indexing | Render lazily from page source, overlap work with bounded memory. Compare disk vs native in-memory input; no entire-book bitmap collection, no implicit downscale; preserve pixel-to-source geometry and source isolation, cancel and retry, observed stage overlap. Integrate additive qualified native batch ABI from CE-TH05/06 instead of concurrent calls into global mutex |
| CS-TH04 (P1) | Durable native bulk job journal / manifest, ordered UI projection, immutable outputs | Freeze processing config and source content identity. Persist page result before marking done; no lost results, stale revision overwrite, duplicate logical outputs or source mutation on kill/restart; explicit errors and retry; separate opt-in queue, interactive review remains responsive/exact |
| CS-TH05 (P1) | Explicit PaddleOCR-VL-1.8 + layout V4 profile | Pin qualified released vendor runtime and complete permissive model artifacts, discover capabilities honestly, round-trip block/role/coordinates/Markdown/tables/formulas/confidence, region truncation and partial error receipts. Existing Paddle v4 stays distinct; no unverified model default |
| CS-TH06 (P2) | Quality-gated intelligent routing | Digital text bypass only with text coverage/readability tests; clean scan PP-OCRv6, complex layouts/Fraktur eligible qualified VLM, specialist formula/table as appropriate, uncertain pages escalate. Persist chosen model/profile/route and reasons, compare all-VLM vs mixed with class quality and latency, no unqualified model promotion |
| CS-TH07 (P2) | Configurable local/self-hosted/cloud batch workers | Explicit endpoint opt-in, local-only default, bounded one worker/model/device, disjoint shard IDs and durable merge with resume; reject unapproved upload; TLS/auth/credentials outside logs/artifacts; 1/2/4 device measured scaling, no auto-paid jobs |
| CS-TH08 (P2) | CUDA container, HF Jobs recipe and shared quality-constrained tuning | Reproducible image/source/model/manifest identities, explicit GPU budget/timeout/page cap; dry-run and synthetic/mock CI plus optional authorized actual GPU; choose a measured backend/model profile only if complete quality passes, memory/latency constraints and independent holdout evidence |
| CS-TH09 (P3) | Background batch indexing/metadata, batched writes and performance UI | Respect frozen revisions, bounded queue and durable page results before index acknowledgments, avoid per-page redundant model loads or unnecessary synchronous checkpoints; UI shows stage progress/valid throughput, partial and failed states, progress across restart, cancel and retry; end-to-end compare normal corpus including digital PDF/DOCX |

## Safety and integration

Keep workspace's existing sequential review semantics, immutable revision approval,
source protection and exact selected order. A bulk scheduler may finish out of
order internally but results are keyed and displayed in document order. Do not
drop checks for faster benchmark scores, reuse a stale config's checkpoint or
mark unsupported metadata as supported. Distinguish OCR region confidence from
calibrated correctness. Python benchmark tooling is dev-only; preserve native
desktop runtime and permissive code/model dependency policy. Cloud upload is
explicit and must not silently use user documents.

Record exact native release/consumer pin, PR/head, tests, CI/artifacts and measured
qualification separately. Current model caching retains a global mutex; current
interactive queue is serial; existing benchmark runner spawns one process per
page. Existing HF/Kaggle benchmark support and OCR-18c are reused, not replaced.

## 2026-12-19 implementation checkpoint

The following bounded increments are integrated on main; none establishes the
reference GPU throughput target. Record the full application/native CI when it
settles; the observed local tests include isolated production-source harnesses
and synthetic worker cases, not a finished all-platform native qualification.

| Work package | Integrated PR / evidence | Remaining gate |
|---|---|---|
| CS-TH01 | [#131](https://github.com/CrispStrobe/CrispSorter/pull/131), merge `ce030717`: resident `ocr-batch-worker`, NDJSON and model-cache reuse using the same scalar CLI path. 4 isolated Rust protocol/parser controls pass. | Native real-model smoke CI [50482306568](https://github.com/CrispStrobe/CrispSorter/actions/runs/50482306568) queued; true shared graph batching depends on CrispEmbed, not present. |
| CS-TH02/07 (benchmark portion) | [#130](https://github.com/CrispStrobe/CrispSorter/pull/130), merge `c486a667`: resident benchmark, durable receipts/retry, stable sharding/makespan, quality/telemetry/cost. 8 focused tests pass. | Full real native GPU run and full-corpus comparison pending; this is a benchmark worker, not a new production cloud uploader. |
| Corpus/source pin | [#132](https://github.com/CrispStrobe/CrispSorter/pull/132), merge `80729283`: runtime-lock/scorer metadata corrected; all four upstream Git blobs at both source revisions verified byte-identical; gold/scorer unchanged. | Benchmark suite passed 41/41 after correction. Preserve pinned data. |
| CS-TH06 (evaluation only) | [#133](https://github.com/CrispStrobe/CrispSorter/pull/133), merge `d1c2a517`: offline class qualification and holdout comparison, correct/complete/latency/cost gates, structural review requirement. 7 focused and 48/48 integrated benchmark tests pass. | Independently labeled real corpus, classifier accuracy, permissive/qualified model choice, native runtime routing integration and user-facing evidence remain pending. No changed automatic routes. |
| CS-TH03 (first bounded headless path) | [#134](https://github.com/CrispStrobe/CrispSorter/pull/134), merge `a25e9452`: opt-in `--stream-pages` for plaintext OCR/resident worker; overlapping raster/recognition, at most current+next source PNG, ordered output and cleanup. 18 production page-source tests with/without PDF support, real two-page rotated PDFium geometry/pixel parity, 5 CLI/parser controls passed. | Full native real TIFF OCR parity CI [50483247048](https://github.com/CrispStrobe/CrispSorter/actions/runs/50483247048) queued; structured/interactive/index paths unchanged; full in-memory page pipeline and per-page durable production job still open. |
| CS-TH04 (structured worker journal) | [PR 138](https://github.com/CrispStrobe/CrispSorter/pull/138) prepares an opt-in `--page-journal DIR` for `--stream-pages` requests: immutable manifest, atomic per-page records, complete marker, directory lock and fail-closed replay. Isolated `crispsorter-paddle-worker` crate tests cover interrupted resume, zero-recognition replay, lock exclusivity, source/profile mismatch and tampered records. | Hosted workflow/real-model run, interactive review/GUI/index journaling and production queue integration remain open. |
| CS-TH04 (resident text worker journal) | [PR 142](https://github.com/CrispStrobe/CrispSorter/pull/142) prepares acceptance of `--stream-pages --page-journal DIR` in a resident text worker request, keeps `--out` forbidden and replays the existing text journal through the shared dispatch path; adds a parser/validation test for acceptance without running a model. Local syntax parsing and `git diff --check` pass; local compilation/tests were unavailable because the sibling crisp-docx checkout is missing. | Hosted CI, real-model worker resume, GUI/index journaling and production queue integration remain open. |

## Resident document and recovery paths

- **CS-TH01/03/05.** The [local Paddle profile](ocr-paddle-worker.md) loads
  the ABI 1 implementation from [CrispEmbed #326](https://github.com/CrispStrobe/CrispEmbed/pull/326)
  using an explicit library hash and fixed model hashes. It supports ordered
  blocks, Markdown, optional correction and bounded TIFF/PDF raster streaming.
  The desktop release lock remains at 0.17.21. A standalone executable
  isolates the profile from the linked library in the CLI.
- **CS-TH02/06/07.** The [resident benchmark](../bench/ocr/README.md#paddle-document-profile)
  checks EOS IDs, profile, source, structure and device placement on replay.
  The [CPU captures](../bench/ocr/tests/captures/paddle-cpu.json) cover the
  original, quarter-turned and tilted table. Each retained its caption and
  six rows of five cells. With correction off the PNG and two TIFF frames
  matched the same-build single-slot control on all 189 IDs and confidence
  values. A cap of one token marked both regions truncated. Cell contents
  remain unscored. A [two-column run](../bench/ocr/tests/captures/columns-cpu.json)
  had zero word errors and 44 newline differences across 2,981 characters.
  No GPU or corpus rate is established.
- **CS-TH04.** The [text journal](ocr-journal.md) resumes a standalone
  streamed job with fixed inputs, executable, models and settings. An
  isolated process test killed the worker during the second TIFF page.
  Restart reused the first page and published the ordered text once.
  The test used the production journal and raster code with a substitute
  recognizer. The [structured Paddle worker](ocr-paddle-worker.md#resume-a-structured-paddle-job)
  now has its own opt-in `--page-journal` manifest, atomic page records,
  complete marker and directory lock, with source/profile/worker binding and
  damage rejection; worker tests pass locally. Interactive review, GUI and
  index journaling remain open.

Before changing defaults, qualify a released native library in the complete
application, including isolated worker packaging on each platform. Benchmark against
independent gold pages and real GPUs before enabling dynamic routing.
Multi-device throughput, end-to-end indexing and the background UI remain open.
