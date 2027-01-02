#!/usr/bin/env python3
"""Pin a CrispEmbed runtime pack (e.g. the CUDA backend) in the pack lock.

    # From a published release asset (downloads nothing; give the file):
    python scripts/pin_runtime_pack.py cuda windows-x86_64 \
        crispembed-cuda-backend-windows-x86_64.zip --release v0.17.22 \
        --cuda 13.0 --min-driver 580.88 --write

    # Local proof: pack a directory into an archive first, write a lock copy
    python scripts/pin_runtime_pack.py cuda windows-x86_64 out.zip \
        --from-dir build/pack --release local --cuda 13.3 --min-driver 580.88 \
        --lock-out my-lock.json

The entry records the archive hash, every member's hash and size, the module
and the Windows preload order (cudart, cublasLt, cublas). The ggml commit is
the bundled runtime's (scripts/crispembed-runtime-lock.json): a pack built
from another ggml commit must not be pinned.
"""
import argparse
import hashlib
import json
import re
import sys
import tarfile
import zipfile
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
PACK_LOCK = SCRIPTS / 'crispembed-runtime-packs-lock.json'
RUNTIME_LOCK = SCRIPTS / 'crispembed-runtime-lock.json'
PRELOAD_ORDER = [r'^cudart64_\d+\.dll$', r'^cublasLt64_\d+\.dll$', r'^cublas64_\d+\.dll$']


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def members(archive: Path) -> dict[str, bytes]:
    out = {}
    if archive.name.endswith('.zip'):
        with zipfile.ZipFile(archive) as z:
            for info in z.infolist():
                if not info.is_dir():
                    out[info.filename.rsplit('/', 1)[-1]] = z.read(info)
    else:
        with tarfile.open(archive, 'r:gz') as t:
            for m in t.getmembers():
                if m.isfile():
                    out[m.name.rsplit('/', 1)[-1]] = t.extractfile(m).read()
    return out


def pack_dir(source: Path, archive: Path) -> None:
    files = sorted(p for p in source.iterdir() if p.is_file())
    if archive.name.endswith('.zip'):
        with zipfile.ZipFile(archive, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
            for p in files:
                z.write(p, p.name)
    else:
        with tarfile.open(archive, 'w:gz', compresslevel=9) as t:
            for p in files:
                t.add(p, p.name)


def entry_for(archive: Path, release: str, cuda: str, min_driver: str, ggml: str) -> dict:
    data = archive.read_bytes()
    contents = members(archive)
    module = next((n for n in contents if re.match(r'^(lib)?ggml-cuda\.(dll|so)$', n)), None)
    if not module:
        raise SystemExit(f'{archive}: no ggml-cuda module inside')
    preload = [n for pattern in PRELOAD_ORDER for n in sorted(contents) if re.match(pattern, n)]
    return {
        'asset': archive.name,
        'release': release,
        'sha256': sha256(data),
        'bytes': len(data),
        'ggml_commit': ggml,
        'cuda': cuda,
        'min_driver': min_driver,
        'module': module,
        'preload': preload if module.endswith('.dll') else [],
        'files': {n: {'sha256': sha256(b), 'bytes': len(b)} for n, b in sorted(contents.items())},
    }


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('kind')
    ap.add_argument('platform')
    ap.add_argument('archive', type=Path)
    ap.add_argument('--from-dir', type=Path)
    ap.add_argument('--release', required=True)
    ap.add_argument('--cuda', required=True)
    ap.add_argument('--min-driver', required=True)
    ap.add_argument('--write', action='store_true', help='update scripts/crispembed-runtime-packs-lock.json')
    ap.add_argument('--lock-out', type=Path, help='write the updated lock here instead')
    args = ap.parse_args()
    if args.from_dir:
        pack_dir(args.from_dir, args.archive)
    ggml = json.loads(RUNTIME_LOCK.read_text())['ggml_commit']
    lock = json.loads(PACK_LOCK.read_text())
    if lock['ggml_commit'] != ggml:
        raise SystemExit('pack lock and runtime lock name different ggml commits')
    entry = entry_for(args.archive, args.release, args.cuda, args.min_driver, ggml)
    lock['packs'].setdefault(args.kind, {})[args.platform] = entry
    text = json.dumps(lock, indent=2) + '\n'
    if args.write:
        PACK_LOCK.write_text(text)
    if args.lock_out:
        args.lock_out.write_text(text)
    print(json.dumps(entry, indent=2))
    return 0


if __name__ == '__main__':
    sys.exit(main())
