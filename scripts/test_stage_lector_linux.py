"""Offline checks for staging a paired Lector build. No external runtime required."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import stage_lector_linux as candidate


class Candidate(unittest.TestCase):
    def test_require_matched_source_archive_and_library(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            out = root / 'staged'
            archive = root / 'runtime.zip'
            lock = root / 'candidate.json'

            def git(*args):
                return subprocess.check_output(['git', '-C', str(root), *args], text=True).strip()

            git('init', '-q')
            bindings = root / 'crispembed' / 'Cargo.toml'
            bindings.parent.mkdir()
            bindings.write_text('fixture')
            git('add', 'crispembed')
            git('-c', 'user.name=Test', '-c', 'user.email=test@example.invalid',
                'commit', '-qm', 'Fixture')
            rev = git('rev-parse', 'HEAD')
            with ZipFile(archive, 'w') as bundle:
                bundle.writestr('lib/libtest.so', b'test')
            digest = hashlib.sha256(archive.read_bytes()).hexdigest()
            library = hashlib.sha256(b'test').hexdigest()

            def pin(source=rev, file_hash=digest, lib_hash=library):
                lock.write_text(json.dumps({
                    'source_commit': source, 'version': 'fixture',
                    'assets': {'linux-x86_64.zip': {
                        'bytes': archive.stat().st_size, 'sha256': file_hash}},
                    'libraries': {'libtest.so': lib_hash}}))

            with patch.object(candidate, 'LOCK', lock):
                for key in ('source', 'file_hash', 'lib_hash'):
                    pin(**{key: 'wrong'})
                    with self.assertRaises(ValueError):
                        candidate.stage(archive, root, out)
                    self.assertFalse(out.exists())
                pin()
                bindings.write_text('changed')
                with self.assertRaises(ValueError):
                    candidate.stage(archive, root, out)
                bindings.write_text('fixture')
                candidate.stage(archive, root, out)
                self.assertEqual((out / 'libtest.so').read_bytes(), b'test')
                with self.assertRaises(FileExistsError):
                    candidate.stage(archive, root, out)


if __name__ == '__main__':
    unittest.main()
