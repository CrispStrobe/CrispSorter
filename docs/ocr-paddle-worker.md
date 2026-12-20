# Structured OCR with a local Paddle worker

Use this experimental mode for ordered document blocks, tables, formulas and
per-region recognition evidence. A worker keeps PP-DocLayoutV4 and
PaddleOCR-VL-1.8 resident for its lifetime. Pages arrive sequentially. Within
one page, the recognizer can decode several regions in the same graph.
The ordinary text worker, library indexing and interactive review keep their
existing defaults. For resumable plain-text jobs see [page journals](ocr-journal.md).

## Build and pin a trusted profile

**The profile loads executable native code.** Create the profile yourself from
a trusted build. Keep the profile, library, dependencies and models in private
locations that cannot be changed during the job. A recorded hash only confirms
that the selected bytes match the profile. Never use a document or request to
choose a library.

The [tested CrispEmbed source](https://github.com/CrispStrobe/CrispEmbed/tree/984546b7a79f24b42308f4b6a6af6ffe21b99d67)
exports `crispembed_paddle_document_abi() == 1`. Build the `crispembed-shared`
target. Follow the [model preparation instructions](https://github.com/CrispStrobe/CrispEmbed/blob/984546b7a79f24b42308f4b6a6af6ffe21b99d67/docs/paddle-document.md#reproduce).
The bundled 0.17.21 runtime is unchanged. Check symbols and SHA-256 even if
the development library shares a version number with a release.

| File | Required SHA-256 |
| --- | --- |
| PP-DocLayoutV4 runtime F32 GGUF | `b71687e9f7a8581855e06a306c2748cf310f7e8a0e6ef8e77087c96c139ac841` |
| PaddleOCR-VL-1.8 F16 GGUF | `fc6093699582feb01ee68851e8710a5ebc29423fe781fe50011fac70e38671b3` |

For example, from a directory containing these files, create the profile with
the following command. Adjust the library filename for the platform.

```sh
python3 - <<'PY'
from pathlib import Path
import hashlib, json
lib = Path("libcrispembed.so").resolve(strict=True)
profile = dict(schema="crispsorter.paddle.v1", library=str(lib),
               library_sha256=hashlib.sha256(lib.read_bytes()).hexdigest(),
               layout=str(Path("pp-doclayout-v4-f32.gguf").resolve(strict=True)),
               recognizer=str(Path("paddle-f16.gguf").resolve(strict=True)),
               threads=3, slots=2, max_tokens=256, rectify=False)
with open("profile.json", "x", encoding="utf-8") as f:
    json.dump(profile, f)
PY
```

All file paths must be absolute. Limits are 64 KiB for the profile, 1–256
threads, 1–16 slots and 1–8192 tokens per region. Choose a cap that allows
the longest table to finish. Layout threshold is 0.5. Chart and seal prompts
are disabled. To request page correction set `"rectify": true` and export
`CRISPEMBED_PADDLE_RECTIFY=1`. This requires the extended native initializer.
The default uses clipped quadrilaterals. With correction enabled, the document
records whether the model chose a plain crop, quarter turn or homography.

## Run locally

Build the isolated executable from the CrispSorter source root. You can run
it directly without installing the desktop application.

```sh
cargo build --locked --manifest-path bench/ocr/native/Cargo.toml --features pdf-render
worker=bench/ocr/native/target/debug/crispsorter-paddle-worker
export CRISPEMBED_PP_DOCLAYOUT_V4=1 CRISPEMBED_PADDLE_BATCH=1
export CRISPEMBED_PADDLEOCR_VL_MMAP=1 QWEN2VL_OCR_FORCE_CPU=1
"$worker" ocr-batch-worker --offline --paddle-profile /absolute/profile.json <<'REQUESTS'
{"id":"page","path":"/absolute/page.png","args":["--engine","paddleocr-vl-1.8"]}
{"id":"book","path":"/absolute/book.tiff","args":["--engine","paddleocr-vl-1.8","--stream-pages"]}
{"id":"resumed","path":"/absolute/book.tiff","args":["--engine","paddleocr-vl-1.8","--stream-pages","--page-journal","/absolute/private/job-dir"]}
REQUESTS
```

### Resume a structured Paddle job

Add `--page-journal /absolute/private/job-dir` to a `--stream-pages` request
to keep durable checkpoints for that source and profile. The directory must be
absolute and private; the worker creates it if absent and refuses one already
locked by another worker. `manifest.json` binds the source bytes, format,
profile digest, worker executable digest, engine and pinned layout/recognizer
identities. `page-00000001.json` and later files store each committed page's
RGB digest and ordered structured result before the next page is recognized;
`complete.json` records the ordered page digests and text/Markdown digests once
every page has been processed. Records are written atomically and the directory
is synced on Unix. Restarting the same request re-renders the source, verifies
each committed page's pixels and geometry, and recognizes only pages after the
last committed one; a completed journal is replayed without recognition but
still returns the same response. A changed source, profile, engine, format or
worker, a damaged/swapped record, a non-contiguous record set or a mismatched
complete marker fails closed instead of overwriting the directory. Page files
contain clear structured text; remove the job directory when finished. The
journal does not snapshot the external native runtime beyond the hashed library
and pinned model files, and does not cover interactive review, the GUI or the
index. See [page journals](ocr-journal.md) for the separate plain-text format.

An incomplete recognition stops journaled processing at that page. The response
includes its partial evidence and the journal retains the preceding successful
pages. Retrying the same request starts recognition again at the failed page.

To use the same arguments with the `crispsorter` CLI, install the regular
executable `crispsorter-paddle-worker` (with `.exe` on Windows) beside the
trusted CLI binary. The CLI launches only this sibling and forwards the
profile path, stdin, stdout and stderr. It never searches PATH or takes a
worker path from document data. Install the helper separately for now.
On Linux, loading both runtimes in one process allowed the linked 0.17.21
library to override internal C++ functions in the newer recognizer. Keeping
the models in a dedicated process prevents this collision. Keep older ggml
libraries out of the worker's dynamic loader search path.

PDF input needs `pdf-render` and a compatible local PDFium library. The worker
opens no network connection and never falls back to another engine. It takes
one NDJSON request per line on redirected stdin. Limits are 1 MiB per request,
256 bytes per ID and less than 16 MiB per encoded response. A missing file
or rejected request returns an error and leaves the worker available.

## Interpret the result

- A PNG or JPEG up to 128 MiB yields one `document`. The worker applies
  orientation metadata before computing the RGB digest. The maximum is
  64 million pixels per raster and 32,768 pixels per side. All document
  coordinates refer to the upright input raster before model correction.
- With `--stream-pages`, a TIFF or PDF is snapshotted in temporary storage.
  Allow local disk space for the source. At most the current and next raster
  are in flight. Results are in `pages` in source order with one-based
  `page_number`, physical size in points when available and each native
  `document`. Text and Markdown use a form feed between pages. Split large
  jobs if the retained structured evidence reaches the 15 MiB budget.
- Require `ok` and check `finish_reason`. Partial recognition can retain
  usable blocks while failing the page or group. A length stop with
  `truncated: true` needs a retry with a higher cap. A sampled EOS at the
  last allowed position can still succeed. Layout-only content proves no
  recognition. The original block data includes geometry, raw strings,
  confidence, terminal token and token IDs. Render all OCR as untrusted
  content, including Markdown links and table markup.
- `source_sha256` binds source bytes, `profile_sha256` binds the profile
  and `rgb_sha256` binds the actual pixels. JPEG decoders can round
  differently. Use lossless copies of the same pixels for backend parity.
  Shared-step counters describe each page independently. For corpus runs,
  use the [resident benchmark](../bench/ocr/README.md#paddle-document-profile)
  with one manifest record per raster and independent annotations.


## Replaying the CPU examples

The [retained worker responses](../bench/ocr/tests/captures/paddle-cpu.json)
use the public CC0 table from the linked native checkout. The flat PNG and
two identical TIFF frames used the exact RGB bytes from the native JPEG
decoder. For the correction cases, Pillow converted the source JPEG to RGB
and rotated it by 90 or −5 degrees with bicubic resampling, expansion and
white fill. Run the following from the CrispSorter source root.

```sh
python3 -m unittest discover -s bench/ocr/tests -p test_resident.py -v
```

The test rechecks the native responses, table dimensions, transforms and
rejection of CPU evidence in GPU mode. It needs no model download.
The simple table has no transcription score. For example, the unrotated
response repeats a column heading. Use the original image when reviewing cells.


The [two-column result](../bench/ocr/tests/captures/columns-cpu.json) records
the four-slot run on `commons_test_ocr_document.jpg`. It includes the artifact
hashes and the 44 line-break positions needed to reproduce both scores from
the gold text. The 10 ordered regions contained 748 token IDs. Raw character
error was 44/2,981 (1.476%). Every edit replaced a newline with a space.
Word error and normalized character error were zero. This single fixture
does not establish general OCR quality or GPU throughput.
