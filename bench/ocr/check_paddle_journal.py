"""Verify durable TIFF replay using the pinned models and native worker."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

from PIL import Image


def sha256(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def run_worker(worker, profile, source, journal, request_id):
    request = dict(id=request_id, path=str(source), args=[
        "--engine", "paddleocr-vl-1.8", "--stream-pages", "--page-journal", str(journal),
    ])
    process = subprocess.run(
        [str(worker), "ocr-batch-worker", "--offline", "--paddle-profile", str(profile)],
        input=json.dumps(request) + "\n", encoding="utf-8", capture_output=True, timeout=360,
    )
    if process.returncode:
        raise RuntimeError(f"Worker exited {process.returncode}: {process.stderr}")
    try:
        result = json.loads(process.stdout)
    except ValueError as exc:
        raise RuntimeError(f"Worker response was invalid: {process.stderr}") from exc
    if (result.get("id") != request_id or result.get("ok") is not True
            or result.get("finish_reason") != "stop" or result.get("truncated")
            or result.get("page_count") != 2):
        raise RuntimeError(f"Worker did not complete two pages: {result}")
    return {key: result[key] for key in ("text", "markdown", "pages", "source_sha256")}


def check(args, root):
    profile = root / "profile.json"
    profile.write_text(json.dumps(dict(
        schema="crispsorter.paddle.v1", library=str(args.library),
        library_sha256=sha256(args.library), layout=str(args.layout),
        recognizer=str(args.recognizer), threads=2, slots=2, max_tokens=256,
    )), encoding="utf-8")
    source = root / "pages.tiff"
    with Image.open(args.image) as original:
        first = original.convert("RGB")
        # A distinct second raster checks both page identity and order.
        second = Image.new("RGB", (first.width + 16, first.height + 16), "white")
        second.paste(first, (8, 8))
        first.save(source, save_all=True, append_images=[second])

    completed = root / "completed"
    baseline = run_worker(args.worker, profile, source, completed, "complete")
    pages = baseline["pages"]
    if [page["page_number"] for page in pages] != [1, 2]:
        raise RuntimeError("The worker changed page order")
    rgb = [page["document"]["rgb_sha256"] for page in pages]
    if rgb[0] == rgb[1] or "Temperature of Substances Over Heat" not in baseline["markdown"]:
        raise RuntimeError("The native fixture failed the page or text anchor")
    table_counts = [sum(block["task"] == "table" and bool(block.get("table_html"))
                        for block in page["document"]["blocks"]) for page in pages]
    if table_counts != [1, 1]:
        raise RuntimeError(f"Expected a recognized table on both pages, got {table_counts}")

    resumed = root / "resumed"
    resumed.mkdir()
    for name in ("manifest.json", "page-00000001.json"):
        shutil.copy2(completed / name, resumed / name)
    first_page = resumed / "page-00000001.json"
    first_mtime = first_page.stat().st_mtime_ns
    if run_worker(args.worker, profile, source, resumed, "resume") != baseline:
        raise RuntimeError("Resuming the one-page journal changed the structured result")
    if first_page.stat().st_mtime_ns != first_mtime:
        raise RuntimeError("Resume rewrote the committed first page")
    names = ("page-00000001.json", "page-00000002.json", "complete.json")
    committed = {name: ((resumed / name).stat().st_mtime_ns, sha256(resumed / name))
                 for name in names}
    if run_worker(args.worker, profile, source, resumed, "replay") != baseline:
        raise RuntimeError("Replaying the finished journal changed the structured result")
    if any(((resumed / name).stat().st_mtime_ns, sha256(resumed / name)) != committed[name]
           for name in names):
        raise RuntimeError("Finished replay rewrote a journal record")
    print(json.dumps(dict(
        pages=2, source_sha256=sha256(source), fixture_sha256=sha256(args.image),
        worker_sha256=sha256(args.worker), library_sha256=sha256(args.library),
        layout_sha256=sha256(args.layout), recognizer_sha256=sha256(args.recognizer),
        rgb_sha256=rgb, recognized_tables=table_counts, resume_exact=True, replay_exact=True,
    ), indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("worker", "library", "layout", "recognizer", "image"):
        parser.add_argument("--" + name, type=lambda p: Path(p).resolve(strict=True), required=True)
    with tempfile.TemporaryDirectory(prefix="paddle-journal-") as directory:
        check(parser.parse_args(), Path(directory).resolve())
