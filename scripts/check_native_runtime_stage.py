#!/usr/bin/env python3
"""Require a packaged native directory to carry CrispEmbed's own runtime libraries.

CrispEmbed and CrispASR archives both contain ggml under identical file names
(ggml.dll / libggml-base.so.0 ...). A process loads one copy, so whichever the
packaging step copied last silently decides which backends CrispEmbed gets and
which ABI crispembed.dll runs against. v0.15.7 shipped Windows with CrispASR's
ggml next to a CPU-only crispembed.dll — GPU by accident, and an ABI mix.

This check makes the winner explicit: crispembed.dll / libcrispembed.so* and
every ggml library in the CrispEmbed runtime directory must exist in the stage
with identical bytes, and each `--require`d backend module (e.g.
ggml-vulkan.dll) must be there. Comparing crispembed.dll too catches a stale
library left next to the executable by an earlier local build.
"""
import argparse
import hashlib
import re
import sys
from pathlib import Path

RUNTIME = re.compile(r'^(lib)?(ggml|crispembed)[\w.-]*\.(dll|so(\.\d+)*|dylib)$')


def digest(path: Path) -> str:
    h = hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda: stream.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def check(stage: Path, runtime: Path, required: list[str], allow_empty: bool = False) -> list[str]:
    problems = []
    runtime_libs = {p.name: p for p in runtime.rglob('*') if p.is_file() and RUNTIME.match(p.name)}  # symlinks resolved: SONAME links are what the loader opens
    if not runtime_libs and not allow_empty:
        problems.append(f'no CrispEmbed runtime libraries found under {runtime}')
    for name, source in sorted(runtime_libs.items()):
        staged = stage / name
        if not staged.is_file():
            problems.append(f'{name}: missing from {stage}')
        elif digest(staged) != digest(source):
            problems.append(f'{name}: staged copy differs from the pinned CrispEmbed runtime (another archive or a stale build overwrote it)')
    for name in required:
        if name and not (stage / name).is_file():
            problems.append(f'{name}: required GPU backend module is missing')
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--stage', type=Path, required=True)
    parser.add_argument('--runtime', type=Path, required=True)
    parser.add_argument('--require', action='append', default=[])
    parser.add_argument('--allow-empty', action='store_true', help='a runtime without separate ggml libraries is fine')
    args = parser.parse_args()
    problems = check(args.stage, args.runtime, args.require, args.allow_empty)
    for problem in problems:
        print(f'::error::{problem}', file=sys.stderr)
    if not problems:
        print(f'{args.stage}: CrispEmbed runtime verified ({", ".join(args.require) or "no GPU module required"})')
    return 1 if problems else 0


if __name__ == '__main__':
    sys.exit(main())
