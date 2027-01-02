#!/usr/bin/env python3
"""Vendor or verify the legacy-doc-parser.js release (MPL-2.0).

  python scripts/legacy_doc_parser_bundle.py check
      Verify src-tauri/resources/legacy-doc-parser against lock.json.
  python scripts/legacy_doc_parser_bundle.py update js-vX.Y.Z
      Download that release of CrispStrobe/legacy-doc-parser, verify it
      against its published SHA256SUMS.txt, replace the vendored files and
      rewrite lock.json. Review the diff (and THIRD_PARTY_NOTICES.txt) before
      committing; the Rust test `vendored_files_match_the_lock` checks it too.
"""

import argparse
import hashlib
import json
import sys
import urllib.request
from pathlib import Path

REPOSITORY = "CrispStrobe/legacy-doc-parser"
DIRECTORY = Path(__file__).resolve().parents[1] / "src-tauri/resources/legacy-doc-parser"
LOCK = DIRECTORY / "lock.json"
FILES = (
    "legacy-doc-parser.js",
    "legacy-doc-parser.prelude.js",
    "BUNDLE-INFO.json",
    "LICENSE",
    "THIRD_PARTY_NOTICES.txt",
)


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def check() -> int:
    lock = json.loads(LOCK.read_text(encoding="utf-8"))
    failures = 0
    for name, entry in lock["files"].items():
        data = (DIRECTORY / name).read_bytes()
        if sha256(data) != entry["sha256"] or len(data) != entry["bytes"]:
            print(f"MISMATCH {name}")
            failures += 1
    info = json.loads((DIRECTORY / "BUNDLE-INFO.json").read_text(encoding="utf-8"))
    if info["sha256"] != lock["files"]["legacy-doc-parser.js"]["sha256"]:
        print("MISMATCH BUNDLE-INFO.json sha256")
        failures += 1
    print(f"{lock['tag']}: {len(lock['files']) - failures}/{len(lock['files'])} files match")
    return 1 if failures else 0


def download(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=60) as response:  # noqa: S310 (fixed https host)
        return response.read()


def update(tag: str) -> int:
    if not tag.startswith("js-v"):
        sys.exit("tag must look like js-vX.Y.Z")
    base = f"https://github.com/{REPOSITORY}/releases/download/{tag}"
    sums = {}
    for line in download(f"{base}/SHA256SUMS.txt").decode("utf-8").splitlines():
        digest, name = line.split(maxsplit=1)
        sums[name.lstrip("*")] = digest
    files = {}
    for name in FILES:
        data = download(f"{base}/{name}")
        if sums.get(name) != sha256(data):
            sys.exit(f"{name}: checksum does not match the release's SHA256SUMS.txt")
        (DIRECTORY / name).write_bytes(data)
        files[name] = {"sha256": sha256(data), "bytes": len(data)}
    info = json.loads((DIRECTORY / "BUNDLE-INFO.json").read_text(encoding="utf-8"))
    lock = {
        "tag": tag,
        "release_url": f"https://github.com/{REPOSITORY}/releases/tag/{tag}",
        "source_commit": info["commit"],
        "dart_version": info["dartVersion"],
        "license": "MPL-2.0",
        "files": files,
    }
    LOCK.write_text(json.dumps(lock, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"Vendored {tag} ({files['legacy-doc-parser.js']['bytes']} bytes)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("check")
    commands.add_parser("update").add_argument("tag")
    args = parser.parse_args()
    return check() if args.command == "check" else update(args.tag)


if __name__ == "__main__":
    sys.exit(main())
