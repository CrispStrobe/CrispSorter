"""Exercise the persistent-process protocol without OCR models or cloud/GPU resources."""
import contextlib
import io
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import resident
import runner

FAKE = r'''
import json, os, sys, time
assert sys.argv[1] == "ocr-batch-worker"
assert "--offline" in sys.argv
for n, line in enumerate(sys.stdin):
    row = json.loads(line)
    assert row["args"][:5] == ["--engine", "fake", "--language", "eng", "--data-dir"]
    assert row["args"][5].endswith("/profile") and os.path.isdir(row["args"][5])
    text = open(row["path"]).read()
    if n == 0:
        time.sleep(0.06)
    if text == "hang":
        time.sleep(30)
    if text == "crash":
        sys.exit(78)
    if text == "wrongid":
        row["id"] = "unexpected-id"
    if text == "error":
        print(json.dumps({"id": row["id"], "ok": False, "error": "recognizer failed", "elapsed_ms": 1}), flush=True)
        continue
    if text == "garbage":
        text = "unrelated result"
    if text == "empty":
        text = ""
    print(json.dumps(dict(id=row["id"], ok=True, text=text, elapsed_ms=3,
                         timings_ms={"recognition": 2.5}, truncated=(text == "cut"),
                         pid=os.getpid(), request_index=n)), flush=True)
'''


class ResidentTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.binary = self.root / "fake"
        self.binary.write_text(f"#!{sys.executable}\n" + FAKE)
        self.binary.chmod(0o755)
        self.engines = self.root / "engines.json"
        self.engines.write_text(json.dumps({"engines": [dict(id="fake", engine="fake", devices=["cpu"],
                                                            group="test", cpu_shards=1, timeout_s={"cpu": 30},
                                                            language="page")]}))

    def manifest(self, texts):
        pages = []
        for i, (text, gt) in enumerate(texts):
            name = f"p{i}.png"
            (self.root / name).write_text(text)
            pages.append(dict(id=f"p{i}", path=name, sha256=runner.sha256_file(self.root / name),
                              ground_truth=gt, tags=["en", "prose"]))
        path = self.root / "manifest.jsonl"
        path.write_text("".join(resident.json_line(p) for p in pages))
        return path

    def run_bench(self, texts, *extra):
        manifest = self.manifest(texts)
        out = self.root / "results"
        # Avoid platform probes or GPU dependencies in these dry tests.
        with contextlib.redirect_stdout(io.StringIO()), patch.object(runner, "host_info", return_value={"fake": True}):
            code = resident.main(["run", "--manifest", str(manifest), "--binary", str(self.binary),
                                  "--engines-json", str(self.engines), "--engine", "fake", "--output", str(out),
                                  *extra])
        summary = json.loads((out / "summary.json").read_text())
        receipts = [json.loads(line) for line in (out / "receipts.jsonl").read_text().splitlines()]
        return code, summary, receipts

    def test_worker_stays_resident_and_cold_warm_are_distinct(self):
        code, result, receipts = self.run_bench([("Hello world", "Hello world"), ("Text two", "Text two")])
        self.assertEqual(code, 0)
        self.assertEqual(len(receipts), 3)
        self.assertEqual([x["response"]["request_index"] for x in receipts], [0, 1, 2])
        self.assertEqual(len({x["response"]["pid"] for x in receipts}), 1)
        self.assertEqual(result["quality_pass_pages"], 2)
        self.assertEqual(result["confirmed_complete_quality_pages"], 2)
        self.assertEqual(result["stage_ms"]["recognition"]["samples"], 2)
        self.assertGreater(result["warmup_total_s"], 0.05)
        self.assertGreater(result["worker_all_in_s"], result["measured_warm_s"])
        self.assertTrue(result["all_pages_quality_pass"])

    def test_quality_failures_and_unverified_not_counted(self):
        code, result, receipts = self.run_bench([("Hello", "Hello"), ("garbage", "Hello"), ("empty", "Hello"),
                                                 ("cut", "cut"), ("some", None)], "--require-quality")
        self.assertEqual(code, 2)
        self.assertEqual(result["worker_successes"], 5)
        self.assertEqual(result["quality_pass_pages"], 1)
        self.assertEqual(result["statuses"], {"quality_pass": 1, "quality_fail": 1, "empty": 1,
                                               "truncated": 1, "unverified_nonempty": 1})

    def test_timeout_keeps_completed_receipts_and_marks_unattempted(self):
        code, result, receipts = self.run_bench([("A", "A"), ("hang", "H"), ("B", "B")],
                                                 "--request-timeout", "0.7")
        self.assertEqual(code, 2)
        self.assertIn("deadline", result["aborted"])
        self.assertEqual(result["quality_pass_pages"], 1)
        self.assertEqual(result["statuses"]["not_attempted"], 1)
        self.assertEqual(receipts[-1]["page_id"], "p1")

    def test_mismatch_and_crash_do_not_forge_success(self):
        for i, marker in enumerate(("wrongid", "crash")):
            if i:
                self.root = Path(self.temp.name) / "second"
                self.root.mkdir()
            code, result, receipts = self.run_bench([("A", "A"), (marker, "x")])
            self.assertEqual(code, 2)
            self.assertEqual(result["quality_pass_pages"], 1)
            self.assertFalse(result["all_pages_quality_pass"])
            self.assertFalse(receipts[-1]["response"]["ok"])

    def test_error_response_does_not_stop_later_pages(self):
        code, result, receipts = self.run_bench([("A", "A"), ("error", "B"), ("C", "C")])
        self.assertEqual(code, 2)
        self.assertIsNone(result["aborted"])
        self.assertEqual(result["quality_pass_pages"], 2)
        self.assertEqual(result["statuses"]["worker_error"], 1)
        self.assertEqual(len(receipts), 4)

    def test_retry_manifest_reuses_complete_receipts_and_ignores_partial_tail(self):
        code, result, receipts = self.run_bench([("A", "A"), ("error", "B"), ("C", "C")])
        self.assertEqual(code, 2)
        with (self.root / "results" / "receipts.jsonl").open("a") as f:
            f.write('{"partial":')
        retry = self.root / "retry.jsonl"
        with contextlib.redirect_stdout(io.StringIO()):
            resident.main(["retry-manifest", "--manifest", str(self.root / "manifest.jsonl"),
                           "--session-dir", str(self.root / "results"), "--out", str(retry)])
        self.assertEqual([p["id"] for p in resident.read_manifest(retry)], ["p1"])

    def test_combine_disjoint_shards_uses_explicit_cluster_makespan(self):
        manifest = self.manifest([(str(i), str(i)) for i in range(10)])
        outputs = []
        with contextlib.redirect_stdout(io.StringIO()), patch.object(runner, "host_info", return_value={"fake": True}):
            for i in range(2):
                out = self.root / f"shard{i}"
                outputs.append(str(out))
                code = resident.main(["run", "--manifest", str(manifest), "--binary", str(self.binary),
                                      "--engines-json", str(self.engines), "--engine", "fake", "--output", str(out),
                                      "--shard", f"{i}/2"])
                self.assertEqual(code, 0)
        combined = io.StringIO()
        with contextlib.redirect_stdout(combined):
            resident.main(["combine-shards", "--session-dir", outputs[0], "--session-dir", outputs[1], "--wall-seconds", "2"])
        summary = json.loads(combined.getvalue())
        self.assertEqual(summary["expected_pages"], 10)
        self.assertEqual(summary["quality_pass_pages_per_s"], 5)
        with self.assertRaisesRegex(ValueError, "disjoint"):
            resident.main(["combine-shards", "--session-dir", outputs[0], "--session-dir", outputs[0], "--wall-seconds", "2"])

    def test_pin_mismatch_rejected_and_hash_shards_disjoint(self):
        pages = resident.read_manifest(self.manifest([(str(i), str(i)) for i in range(10)]))
        shards = [{p["id"] for p in resident.select_shard(pages, f"{i}/3")} for i in range(3)]
        self.assertEqual(sum(map(len, shards)), 10)
        self.assertEqual(len(set.union(*shards)), 10)
        self.assertEqual(resident.manifest_identity(pages), resident.manifest_identity([dict(p, path="elsewhere") for p in pages]))
        (self.root / "p0.png").write_text("tampered")
        with self.assertRaisesRegex(ValueError, "SHA-256 mismatch"):
            resident.read_manifest(self.root / "manifest.jsonl")


if __name__ == "__main__":
    unittest.main()
