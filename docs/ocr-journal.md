# Resume a local text OCR job

Use one private directory per document and processing configuration. For example,
after installing the desired models, run

```sh
crispsorter ocr book.tiff --engine tesseract --language eng --offline \
  --stream-pages --page-journal work/book-en --out book.txt
```

If recognition fails or the process is interrupted, run the same command again.
Each successful page is saved before the next OCR call. A restart renders the
input again to check the pixels and skips recognition for valid saved pages.
The command stops at the first error. No partial document is printed or exported.
With `--out`, choose a **new file outside the journal**. If the file already
exists, it is preserved. Omit `--out` to replay the result on stdout, using
`--format text` for plain text or the normal JSON envelope otherwise.

## What survives a restart

- `manifest.json` binds source bytes and format, resolved OCR settings and script,
  the running executable, and model files including registered companions by
  SHA-256. A changed input, profile, executable or model requires a fresh job.
- `page-00000001.json` and subsequent records contain the job ID, one-based
  page number, upright raster digest, text and text digest. These are the
  checkpoints. Blank pages are retained. TIFF pages use the same newline
  trimming as normal text OCR. The page separator is a form feed.
- `failed-*.json` records a stream failure and how many leading pages were
  processed. A hard interruption can leave no failure receipt. Retry always
  checks the committed pages themselves.
- `complete.json` binds the page count, ordered record digests and assembled
  text digest. This marks OCR completion. Publication to `--out` is separate
  and can be retried if another writer claimed the filename.
- `.ocr-lock` is an OS file lock released on process exit. Leave the file
  in place. A concurrent writer fails immediately.

The journal uses the existing same-directory staged writer, file sync,
no-clobber publication and directory sync on Unix. A damaged, swapped or
missing record in a completed job stops replay. Keep the journal on a local
filesystem that supports these operations. The hashes detect accidental
changes and are not an authentication mechanism.

## Limits

The journal is opt-in for the standalone `ocr` command and the resident text
worker (`ocr-batch-worker`) with `--stream-pages` and text rendering on images,
TIFF and PDF. PDF support requires the normal PDF renderer. Worker requests may
pass `--stream-pages --page-journal DIR`; they cannot pass `--out`, so the
controller keeps publication separate. The structured Paddle worker has its
own opt-in `--page-journal` format in [the Paddle worker guide](ocr-paddle-worker.md);
that journal does not share this directory format. GUI and index do not write
here. Use fixed model files. System Tesseract and dynamic Tesseract
language-model selection cannot provide a fixed model inventory. Registry
companions are included automatically. For custom model files the journal
can identify only the weights the model planner lists.

Keep the runtime environment, drivers, shared libraries and model directory
stable during a job. Model contents are hashed at each startup. Size and
modification time are checked around new recognition calls. The journal
does not snapshot the external runtime or provide hardware qualification.

Budget space for one temporary source copy, current and prefetched rasters,
and the saved page text. Only page records up to 64 MiB each are supported.
The assembled text is held in memory. The original source is rechecked
before completion. **Page records contain document text in clear.** Protect
the directory like the input and remove it when finished. Abrupt termination
may leave temporary source, raster or staging files. Use private temporary
storage for sensitive material.
