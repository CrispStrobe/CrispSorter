#!/usr/bin/env python3
"""Stage only the qualified Lector development libraries, outside the shipping lock."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path
from zipfile import ZipFile

from verify_crispembed_bundle import verify

LOCK = Path(__file__).with_name('lector-linux-candidate.json')


def stage(archive: Path, source: Path, output: Path) -> None:
    report = verify(archive, 'linux-x86_64.zip', LOCK)
    lock = json.loads(LOCK.read_text())

    def git(*args):
        return subprocess.check_output(['git', '-C', str(source), *args], text=True).strip()

    if git('rev-parse', 'HEAD') != report['source_commit']:
        raise ValueError('CrispEmbed source does not match the paired Linux archive')
    if git('status', '--porcelain', '--untracked-files=all', '--', 'crispembed', 'crispembed-sys'):
        raise ValueError('Use clean Rust bindings for the paired Linux archive')
    libraries = {}
    with ZipFile(archive) as bundle:
        for name, digest in lock['libraries'].items():
            data = bundle.read('lib/' + name)
            if hashlib.sha256(data).hexdigest() != digest:
                raise ValueError(f'Native library mismatch: {name}')
            libraries[name] = data
    # Never overwrite the app's runtime or an earlier staging directory.
    output.mkdir()
    for name, data in libraries.items():
        with (output / name).open('xb') as handle:
            handle.write(data)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    parser.add_argument('source', type=Path)
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    stage(args.archive, args.source, args.output)
    print(args.output.resolve())
