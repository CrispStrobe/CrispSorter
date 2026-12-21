# Full-text indexing performance and scale

The desktop index uses LanceDB for document rows and Tantivy for lexical search.
PDFium is the default PDF text extractor when the bundled library is available.
The Rust parser remains available for missing PDFium, extraction failures and empty
text layers. OCR decisions retain the original page boundaries.

## Windows measurements

All full-index measurements used local input, fresh indexes unless marked as
refreshes, and disabled vectors and OCR. The build used the same release profile
for both sides of each comparison.

| Workload | Previous | Candidate |
| --- | ---: | ---: |
| 30 PDFs, native extraction with metadata | 12.9 s | 4.9 s with PDFium |
| 30 PDFs, full indexing | 15.5 s with Rust extraction | 7.0 s with PDFium |
| 512 synthetic text files, already using the batched writer | 6.37 s | 0.94 s with the optimized pipeline |
| Same synthetic text files, refresh | 9.04 s | 1.16 s |
| 30 PDFs, full indexing with PDFium on both sides | 5.51 s | 4.81 s |
| 320 text fixtures with 64 interleaved whitespace-only files | 17.97 s | 0.80 s |

PDFium recovered searchable text in 27 of 30 PDFs, compared with 22 for the
Rust parser. Page counts and blank-page positions agreed on all 25 files both
parsers opened. Across documents both opened, PDFium recovered 99.3% of the
distinct normalized terms the Rust parser produced. The pipeline benchmark
preserved source identities through fresh indexing and refreshes.

The CLI batches identity checks, reuses one source read for native PDF hashing
and extraction, and overlaps bounded preparation with commits. Both LanceDB
and Tantivy remain covered by the durable intent. The writer re-verifies source
content under its lease. PDFium document lifetimes are serialized and the
preparation queue remains concurrent. Supported settings are
`--prepare-jobs`, `--text-batch-size` and `--source-verify-jobs`. The defaults
are four preparers, one source verification reader and 128 documents per
commit with a 16 MiB text cap. Source verification supports one to four
readers. All checks complete under the writer lease before recording a write
intent. The full network-folder trial favored one reader, so use more only
after measuring the storage path. A failed check preserves the prior index.
A 256-document batch took
0.71 s on the small text fixture. The Windows CLI contract and 58 targeted
ingest tests passed. One direct Tantivy test setup hit an intermittent Windows
file-open error and passed on rerun.

The interleaved-text fixture uses four preparers and a 128-document commit
limit. Both builds indexed 256 files. The optimized build skipped the 64
empty inputs before the commit queue and reduced commits from 64 to two.
The end-to-end Windows CLI contract also passed with interleaved empty
inputs and an incremental text update.

### Native PDF extractor comparison

On a separate 48-PDF sample, using in-memory input, PDFium took 0.37 s and
`pdf-extract` took 0.63 s. PDFium opened all 48 files. The Rust parser panicked
on one malformed stream. The other 47 files had the same page counts and
blank-page positions. The measured single-pass Rust shortcut improved parser
time by about 1% on the 30-PDF sample. Reusing the metadata parse still avoids
a second Rust document parse when the fallback is used.

[Docling Parse](https://github.com/docling-project/docling-parse) 7.27.1 took
7.43 s on the 48-file sample with serial text-line extraction and opened all
48. Its MIT C++ parser is a candidate for difficult layout cases.
[OSS Document Scanner](https://github.com/ossappscollective/OSS-DocumentScanner)
offers mobile scan-preprocessing examples.
[PDF4QT](https://github.com/JakubMelka/PDF4QT#2-legal-issues) has an MIT engine
and its documented build depends on LGPL Qt. The existing bundled
[BSD-style PDFium](https://pdfium.googlesource.com/pdfium/+/refs/heads/main/LICENSE)
has the strongest speed and integration result here.

## Desktop queue indexing

The Library queue used to extract every file in the webview: it read the
whole file into JavaScript, hashed it there, parsed PDFs with pdf.js one file
at a time, hashed it again natively and committed 16 documents per batch.
It now claims 64 files and sends PDF, DOCX, EPUB, TXT, Markdown and HTML
files to `index_ingest_native_batch`. Four native preparers fingerprint and
extract concurrently (PDFium for PDFs, one read shared by hashing and
parsing for PDFs up to 64 MiB), and ready documents are committed through
the verified batch writer in 16 MiB text slices. The writer re-checks every
source fingerprint under its lease; a failed batch is retried per document.

Identity is unchanged: the plain path location, owner `local` and SHA-256
source hash match the webview path, so re-indexing never duplicates a
document. Rows with no native text layer, unsupported formats, extraction
failures and remote indexes fall back to the previous path. With OCR
enabled, PDFs keep using that path so scanned pages inside digital PDFs are
still recognized. Natively indexed rows also record file size and
modification time.

The background watcher no longer hashes a committed source a second time
after extraction; the writer's receipt check covers it, with the file
identity recorded by the single read. The explicit check remains for the
"no text extracted" record, which has no writer receipt.

### Read once, verify identity

The CLI, the native batch and the background watcher read each file up to
64 MiB once; the same bytes are hashed and extracted (PDF, DOCX, CSV, HTML,
EPUB, PPTX, plain-text formats, and archives and mail containers, whose
private snapshot is written from those bytes). Larger files, formats that
only read from a path (OCR images, audio, anydoc conversions) and anydoc
fallbacks after a failed native parse read the path. Next
to the hash, the reader records the file's identity from the open handle
before and after the read: volume serial, file index, size, last-write and
change time on Windows; device, inode, size, mtime and ctime on Unix. If
the identity changed during the read, none is recorded and the writer
re-hashes the file.

Under the writer lease the receipt check compares the current identity
instead of hashing the file again. A file is re-hashed when its identity
differs or cannot be read. The residual case this mode accepts is an
in-place rewrite that keeps the size and restores both timestamps; on Unix
ctime still exposes it. `--source-verify full` (or `source_verify: "full"` in
the index config) re-hashes every source under the lease, as before.

The writer task keeps one full-text writer across consecutive jobs while it
holds the lease (up to one second of queued work), waits for its merges and
releases it together with the lease, so other processes can still write
between sessions. Recovery replays use the same writer. Occurrence lookups
match `doc_id IN (...) OR location_uri IN (...)` and check the owner in
code. Scalar indexes on these columns are deliberately not created: with
Lance 2.0 a filtered `LIMIT 1` scan on an indexed column returned no row
where `LIMIT 10` returned the match.

On a local corpus of about 14,000 files, the writer's source verification
fell from 10 to 16 s per run to about 2 s, and the total writer time per
run fell from 56 to 82 s to 37 to 54 s.

## Scaling on limited hardware

- Put mutable catalogs, journals and active scratch on local or attached block
  storage. Serve archive bytes from cold storage. Take consistent snapshots
  and transfer immutable archives with checksums.
- Build metadata and native full text before scheduling OCR. Limit active OCR
  by page geometry, available memory and measured accuracy. Generate vectors
  for collections that benefit from semantic search.
- Budget separately for raw files, extracted text, lexical indexes, vectors,
  scratch and backups. Measure by document and page distribution as well as
  by source bytes. One million 1,024-dimensional float32 vectors alone occupy
  about 3.8 GiB before graphs, rows, scratch and replicas.
- Route queries by owner and collection. Split unusually large collections
  into bounded leaf partitions. Evaluate broad queries separately because
  they require more shard work.

## Backend qualification

A durable SQLite FTS5 prototype indexed the 512 small text files in a median
0.16 s, with two source reads, SHA-256 verification and term, phrase and prefix
checks. CrispSorter also tracks identity collisions, reviews, archives,
permissions, ranking and crash recovery. Match these contracts when comparing
production candidates.

| Engine | Candidate workload | Qualification focus |
| --- | --- | --- |
| LanceDB plus Tantivy | Embedded hybrid search | Manifest and fragment growth, compaction, filtered search, writer recovery |
| SQLite plus Tantivy or FTS5 | Embedded text-only catalog | Atomic metadata updates, German search parity, incremental refresh |
| OpenSearch | Multi-node lexical service | Image and JVM cost, indexing throughput, replica and merge overhead, scoped and broad query p95 |
| Qdrant | Vector-heavy service | Image size, on-disk vectors, quantization recall, payload filters and snapshot recovery |
| PostgreSQL plus pgvector | Remote ranked text and vectors | German search quality, HNSW maintenance, replication and local durability |

Compare compressed image size by platform, installed size, peak resident
memory, WAL and index size, warm and cold p95, and update throughput on the
same corpus and hardware. Establish multi-terabyte capacity with staged
ingestion and representative queries at increasing shard counts.
See [SQLite FTS5](https://www.sqlite.org/fts5.html),
[OpenSearch Docker](https://docs.opensearch.org/latest/install-and-configure/install-opensearch/docker/),
[Qdrant capacity planning](https://qdrant.tech/documentation/capacity-planning/)
and [pgvector](https://github.com/pgvector/pgvector#hnsw).

### Container image and service measurements

Compressed layer sizes from the Linux OCI manifests in MiB:

| Image | Linux amd64 | Linux arm64 |
| --- | ---: | ---: |
| OpenSearch 3.10.0 | 1,107 | 845 |
| Qdrant 1.20.2 | 71 | 69 |
| PostgreSQL 18 with pgvector 0.8.7 | 158 | 156 |

The [hosted three-engine run](https://github.com/CrispStrobe/CrispSorter/actions/runs/45270345212)
loaded 4,096 records with 128-dimensional vectors and eight groups. It capped
each Linux amd64 service at two CPU cores and 3 GiB RAM and verified scoped
results and exact self-vector hits. OpenSearch used a 1 GiB JVM heap.
PostgreSQL used `COPY`, a stored German `tsvector` with a GIN index, and a
pgvector cosine HNSW index.

| Measurement | OpenSearch | Qdrant | PostgreSQL + pgvector |
| --- | ---: | ---: | ---: |
| Installed image | 1,615 MiB | 188 MiB | 442 MiB |
| Cold image pull | 16.87 s | 2.17 s | 5.74 s |
| Service startup after pull | 21.09 s | 0.67 s | 1.27 s |
| Bulk load until visible | 4.31 s | 0.34 s | 0.90 s |
| Warm scoped term request p95 | 16.81 ms | 0.90 ms | 1.14 ms |
| Warm vector request p95 | 21.34 ms | 1.29 ms | 1.03 ms |
| Memory after queries | 1.40 GiB | 51.5 MiB | 44.5 MiB |

OpenSearch and PostgreSQL ranked the term results. Qdrant filtered by term
and group. Qdrant finished its vector indexes 1.35 s after load start, and
PostgreSQL finished all three secondary indexes 1.96 s after load start.
The [first two-engine run](https://github.com/CrispStrobe/CrispSorter/actions/runs/45260934512)
had OpenSearch term and vector p95 values of 5.94 and 7.52 ms, illustrating
variation across hosted runs. Memory is a post-query sample. These small
runs leave peak RAM, maintenance cost, ranking parity and durability under
load open. Test Qdrant first for a dedicated vector service. If one remote
database needs ranked lexical search and vectors, include PostgreSQL in the
pilot. Test OpenSearch when its lexical features or distributed replicas
justify the heavier footprint.

## OCR qualification

See [Windows OCR measurements](ocr-windows-cpu-qualification.md) for the
German model, image size, worker, cropping and Vulkan sweeps.

Use the same rendered pages and reference transcriptions for OCRS, CrispEmbed
GGML Tesseract and PP-OCR. Compare German character and word error rates,
missing pages, cold and warm wall time, peak RAM and VRAM, model bytes and
raster bytes at several DPIs. Include clean scans, difficult scans, tables
and mixed digital/scanned PDFs. Test CPU first, then the available GPU or
Metal backend. Promote a model or DPI default only on measurements for the
device tier and document class.
