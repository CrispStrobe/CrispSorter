import hashlib
import json
from pathlib import Path
import tempfile
import unittest
from verify_crispembed_bundle import verify
from check_native_runtime_stage import check


class RuntimeLockTest(unittest.TestCase):
    def test_modified_and_unlisted_bundles_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            bundle = root / 'runtime.zip'
            bundle.write_bytes(b'reviewed runtime bytes')
            lock = root / 'lock.json'
            lock.write_text(json.dumps({'version': 'test', 'source_commit': 'abc', 'assets': {
                'runtime.zip': {'bytes': bundle.stat().st_size,
                                'sha256': hashlib.sha256(bundle.read_bytes()).hexdigest()}}}))
            self.assertEqual(verify(bundle, 'runtime.zip', lock)['source_commit'], 'abc')
            with self.assertRaises(ValueError):
                verify(bundle, 'other-runtime.zip', lock)
            bundle.write_bytes(b'unreviewed replacement')
            with self.assertRaises(ValueError):
                verify(bundle, 'runtime.zip', lock)


    def test_pack_lock_targets_the_bundled_ggml(self):
        scripts = Path(__file__).parent
        runtime = json.loads((scripts / 'crispembed-runtime-lock.json').read_text())
        packs = json.loads((scripts / 'crispembed-runtime-packs-lock.json').read_text())
        self.assertEqual(packs['schema'], 'crispembed-runtime-packs-v1')
        self.assertEqual(packs['ggml_commit'], runtime['ggml_commit'])
        for platforms in packs['packs'].values():
            for entry in platforms.values():
                self.assertEqual(entry['ggml_commit'], runtime['ggml_commit'])
                self.assertIn(entry['module'], entry['files'])

    def test_stage_must_carry_crispembed_ggml(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            runtime, stage = root / 'runtime', root / 'stage'
            runtime.mkdir(); stage.mkdir()
            for name in ['ggml.dll', 'ggml-base.dll', 'ggml-vulkan.dll', 'crispembed.dll']:
                (runtime / name).write_bytes(b'embed ' + name.encode())
                (stage / name).write_bytes(b'embed ' + name.encode())
            self.assertEqual(check(stage, runtime, ['ggml-vulkan.dll']), [])
            (stage / 'ggml-base.dll').write_bytes(b'asr ggml-base.dll')
            self.assertTrue(any('overwrote' in p for p in check(stage, runtime, [])))
            (stage / 'ggml-base.dll').write_bytes(b'embed ggml-base.dll')
            (stage / 'crispembed.dll').write_bytes(b'stale local build')
            self.assertTrue(any(p.startswith('crispembed.dll') for p in check(stage, runtime, [])))
            (stage / 'ggml-vulkan.dll').unlink()
            self.assertTrue(any('ggml-vulkan.dll' in p for p in check(stage, runtime, ['ggml-vulkan.dll'])))
            empty = root / 'empty'; empty.mkdir()
            self.assertTrue(check(stage, empty, []))
            self.assertEqual(check(stage, empty, [], allow_empty=True), [])


if __name__ == '__main__':
    unittest.main()
