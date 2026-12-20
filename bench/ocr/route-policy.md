# CS-TH06: offline intelligent OCR route evidence

`route_policy.py` evaluates class-dependent *candidate policies* from independently
labeled gold and matched, already-produced `resident.py` receipts. It is not a classifier,
production routing decision, model license approval, strict-backend GPU qualification,
or live mixed-engine scheduler. It downloads nothing and changes no app configuration.
Use independent document groups for qualification and holdout, predeclare all gates,
and never tune class labels/splits on model outputs. Provenance is required, not assumed;
operator attestations and supplied model hash receipts still require independent review.

## Inputs

1. A JSONL label manifest in the **same order** as the resident benchmark input, with
   the same `id`, `sha256`, `ground_truth`, `tags`, plus:

   - `class`: independently annotated page class such as `clean-print`, `historical`,
     `complex-layout`, `form`, `digital-text`, `formula` or `table`; no fixed engine assumptions.
   - `group`: stable source document ID (all its pages on only one split).
   - `split`: `qualification` or `holdout`; both required. Duplicate bytes across splits
     and duplicate page IDs are rejected; duplicate bytes don't inflate minimum sample counts.
   - `label_source`: independent annotation provenance (e.g. panel manifest revision).
   - `requires_structure`: explicit Boolean. True requires a structured native artifact
     and independently checked structure/reading order. The explicit Paddle document
     worker produces this artifact. Digital bypass additionally needs independent text-layer
     coverage and readability evidence before any production integration.

2. One or more `resident.py` session directories (`session.json`, `receipts.jsonl`) per
   candidate engine, all generated on the same original manifest. The engine name must
   match its recorded ID; supplied shards, source/image/gold pins and exact single-page
   IDs must agree. Use `resident.py run --model-file ...` to record every selected artifact,
   same hardware/runtime, isolated profile, resolution, controlled generation and warm-up.
   Missing receipt rows are counted as failures. Different hardware, runtime binary,
   missing model provenance or download-inclusive arms cannot qualify a fast policy.

3. Optional independent manual review JSONL rows (`--reviews`). Each row has `engine`,
   `id`, SHA-256 `text_sha256` of exact recognized text bytes (UTF-8), Boolean `complete`,
   Boolean `correct`, nonempty `source` of the independent check. When needed, this can
   certify completion lacking a native finish reason. An explicit native truncation always
   fails. For `requires_structure` the row must also supply `structure_sha256` (SHA-256 of
   UTF-8 `resident.json_line(response["structure"])`), matching the actual returned structured
   dict/list artifact. For the [Paddle document profile](README.md#paddle-document-profile),
   use `response["document"]` instead. The per-page result already records this digest.
   Profile and artifact pins, input hashes, block completion, text and device evidence
   are checked again during review. Text-only receipts or stale review hashes never
   qualify structured work.
   Reported detector confidence is not a correctness/completeness certificate.

Example (paths/engine IDs illustrative; no real benchmarks run by this command):

```sh
python3 bench/ocr/route_policy.py --labels independent-labels.jsonl \
    --candidate vlm=results/vlm --candidate fast=results/fast --baseline vlm \
    --reviews independent-output-reviews.jsonl \
    --hourly-cost vlm=2.75 --hourly-cost fast=2.75 \
    --min-pages 10 --min-groups 2 --max-cer .10 --min-recall .90 \
    --min-speedup 1.15 --max-cost-ratio 1 --out class-route-evidence.json
```

## Selection and evidence

- Evaluate every page against the frozen scorer (CER without spaces, or receipt recall
  on partial-gold receipts), explicit nontruncation/completion and correctness requirements.
  No qualification by successful call count, detector confidence or median quality alone.
- Require *every* qualifying class page and the baseline to pass, enough distinct image
  bytes and independent document groups, matched model/artifact/runtime/device receipts,
  host wall-time samples and cost estimate improvement/non-regression. Cost estimate is
  measured request wall time times supplied/session hourly rate, **not actually billed
  all-in cost**; an absent or incomparable estimate cannot qualify the fast route.
- Select the lowest total measured latency among passing candidate engines (cost then ID
  breaks ties) using **qualification** groups only. Otherwise record explicit baseline
  fallback or unqualified fallback. Neither guarantees acceptable output.
- Compare frozen oracle policy and all-VLM baseline on the same disjoint **holdout** groups.
  Never repair bad holdout results by swapping in another engine after seeing the gold.
  Count missing/failed/low-quality/incomplete outputs in the denominator. The JSON report
  includes class/page route decisions, reasons, per-page validity and metrics, stage evidence
  provenance, holdout outcomes, coverage, aggregate request latency and estimated compute
  cost. A fast route becomes a *follow-up candidate* only if its independently held-out
  class meets the same evidence gates. Small samples and holdout failures withhold that
  designation; no production promotion is authorized by the report.

These are offline summed per-request timings, not measured live scheduling makespan:
classifier accuracy, confidence calibration, text-layer verification, actual fallback
latency, queue overlap, model switches, complete region/geometry equivalence, licenses and
strict GPU residency remain external gates. Report raw receipt artifacts, pin the policy and
use a new independent holdout for further tuning. Keep confidential text and receipts local;
the derived report retains hashes and metrics, not raw OCR text/gold.

No-network synthetic tests:

```sh
python3 -m unittest discover -s bench/ocr/tests -p test_route_policy.py -v
```
