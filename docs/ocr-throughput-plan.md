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
