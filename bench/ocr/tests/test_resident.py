"""Exercise the persistent-process protocol without OCR models or cloud/GPU resources."""
import argparse
import contextlib
import io
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import paddle_resident
import resident
import runner


def allow_windows_worker_fixture(test):
    if os.name == "nt":
        worker_init = resident.Worker.__init__

        def init(worker, argv, *args, **kwargs):
            # Windows cannot execute a shebang directly.
            worker_init(worker, [sys.executable, *argv], *args, **kwargs)

        fixture = patch.object(resident.Worker, "__init__", init)
        fixture.start()
        test.addCleanup(fixture.stop)


FAKE = r'''
import json, os, sys, time
from pathlib import Path
assert sys.argv[1] == "ocr-batch-worker"
assert "--offline" in sys.argv
for n, line in enumerate(sys.stdin):
    row = json.loads(line)
    assert row["args"][:5] == ["--engine", "fake", "--language", "eng", "--data-dir"]
    assert Path(row["args"][5]).name == "profile" and os.path.isdir(row["args"][5])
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
        allow_windows_worker_fixture(self)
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
        with contextlib.redirect_stdout(io.StringIO()), patch.object(runner, "host_info", return_value={"machine": "\u275d"}):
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


PADDLE_FAKE = r'''
import hashlib, json, os, sys
from pathlib import Path
assert sys.argv[1:4] == ["ocr-batch-worker", "--offline", "--paddle-profile"]
assert os.environ["CRISPEMBED_PADDLE_BATCH"] == os.environ["CRISPEMBED_PP_DOCLAYOUT_V4"] == "1"
profile_hash = hashlib.sha256(Path(sys.argv[4]).read_bytes()).hexdigest()
rectify = json.loads(Path(sys.argv[4]).read_text()).get("rectify", False)
assert os.getenv("CRISPEMBED_PADDLE_RECTIFY") == ("1" if rectify else None)
for line in sys.stdin:
    r = json.loads(line)
    assert r["args"] == ["--engine", "paddleocr-vl-1.8"]
    data = Path(r["path"]).read_bytes()
    mode = data.decode()
    b = dict(block_id=0, complete=True, warnings=[], quad=[0, 0, 10, 0, 10, 10, 0, 10],
             query=1, rank=0, label="text", mean_confidence=.93,
             task="ocr", status="eos", terminal_token=2, token_ids=[13, 2], text="A")
    table = dict(b, block_id=1, query=0, rank=1, label="table", task="table", text="B",
                 table_html="<table><tr><td>B</td></tr></table>")
    doc = dict(schema="crispembed.paddle_document.v1", layout="PP-DocLayoutV4",
               recognizer="PaddleOCR-VL-1.8", source_safetensors_sha256="CHECKPOINT",
               rgb_sha256="a"*64, backend="CPU", coordinates="original_page_pixels",
               slots=2, max_tokens=256, complete=True, truncated_blocks=0, incomplete_blocks=0,
               width=20, height=20, peak_width=2, crop_method="clipped_projective_quad",
               layout_only_blocks=0, blocks=[b, table], decode_steps=1, shared_steps=1, gpu_projection_steps=0)
    row = dict(id=r["id"], text="A\nB", markdown="A\n\n"+table["table_html"], document=doc,
               ok=True, source_sha256=hashlib.sha256(data).hexdigest(), profile_sha256=profile_hash,
               elapsed_ms=12, truncated=False, finish_reason="stop")
    if mode == "cap":
        row.update(ok=False, error="incomplete", truncated=True, finish_reason="length")
        doc.update(complete=False, truncated_blocks=1, incomplete_blocks=1)
        b.update(complete=False, status="length", terminal_token=-1, token_ids=[13])
    if mode == "stale":
        row["profile_sha256"] = "0"*64
    if mode == "image":
        row["source_sha256"] = "c"*64
    if mode == "bad-eos":
        b["token_ids"] = [13]
    if mode == "reorder":
        row["text"] = "B\nA"
    if mode == "bad-rank":
        table["rank"] = 0
    if (rectify and mode != "missing") or mode == "unexpected":
        doc.update(crop_method="paddlex_page", page_correction="plain", page_homography=None,
                   clockwise_quarter_turns=0, warp_params=[0, 1, 0, 0, 0])
        for region in doc["blocks"]:
            region.update(crop_matrix=None, crop_width=10, crop_height=10, crop_quad=[0,0,9,0,9,9,0,9])
        if mode == "turn":
            doc.update(page_correction="quarter_turn", clockwise_quarter_turns=1, warp_params=[90, 1, 0, 0, 0])
            for region in doc["blocks"]:
                region.update(crop_matrix=[0,-1,9,1,0,0,0,0,1], crop_quad=[0,9,0,0,9,0,9,9])
        if mode in ("warp", "bad-matrix", "bad-page"):
            doc.update(page_correction="homography", page_homography=[1,1,-10,0,1,0,0,0,1],
                       warp_params=[0, 1, 45, 0, 0])
            for region in doc["blocks"]:
                region.update(crop_width=20, crop_matrix=[1,1,0,0,1,0,0,0,1], crop_quad=[0,0,19,0,10,9,-9,9])
            if mode == "bad-matrix":
                b["crop_matrix"][2] = 100
            if mode == "bad-page":
                doc["page_homography"] = [1,0,0,0,1,0,0,0,1]
        if mode == "inconsistent":
            doc["clockwise_quarter_turns"] = 2
        if mode == "missing-matrix":
            del table["crop_matrix"]
    if mode.startswith("gpu"):
        placement = dict(shared_vision_steps=1, gpu_vision_projection_steps=1, gpu_vision_attention_steps=1,
                         shared_prefill_steps=1, gpu_prefill_projection_steps=1, gpu_prefill_attention_steps=1,
                         gpu_prefill_kv_steps=1, shared_decode_steps=1, gpu_decode_projection_steps=1,
                         gpu_decode_attention_steps=1, gpu_decode_kv_steps=1)
        doc.update(backend="CUDA0", device_description="Test GPU", gpu_projection_steps=1,
                   peak_prefill_width=2, placement=placement)
        if mode == "gpu-unshared":
            doc.update(shared_steps=0, peak_width=1, gpu_projection_steps=0)
            placement.update(shared_decode_steps=0, gpu_decode_projection_steps=0,
                             gpu_decode_attention_steps=0, gpu_decode_kv_steps=0)
        if mode == "gpu-legacy":
            del doc["placement"]
        if mode == "gpu-software":
            doc.update(backend="Vulkan0", device_description="llvmpipe (LLVM)")
        if mode == "gpu-partial":
            placement["gpu_decode_kv_steps"] = 0
        if mode == "gpu-heterogeneous":
            doc["peak_prefill_width"] = 1
            for k in placement:
                if "decode" not in k:
                    placement[k] = 0
    print(json.dumps(row), flush=True)
'''


class PaddleResidentTest(unittest.TestCase):
    def test_retained_native_cpu_tables_and_page_correction(self):
        fixture = Path(__file__).parent / "captures" / "paddle-cpu.json"
        capture = json.loads(fixture.read_text(encoding="utf-8"))
        for name, mode in (("flat", None), ("turn", "quarter_turn"), ("tilt", "homography")):
            with self.subTest(name=name):
                case = capture["cases"][name]
                engine = dict(slots=capture["slots"], max_tokens=capture["max_tokens"],
                              rectify=case["rectify"], profile_sha256=case["profile_sha256"])
                page = {"sha256": case["source_sha256"]}
                row = case["response"]
                paddle_resident.validate(row, page, engine, "cpu")
                with self.assertRaises(ValueError):
                    paddle_resident.validate(row, page, engine, "gpu")
                document = row["document"]
                self.assertEqual(document.get("page_correction"), mode)
                self.assertEqual(document["rgb_sha256"], case["rgb_sha256"])
                self.assertEqual(document["shared_steps"], 6)
                self.assertEqual(len(document["blocks"]), 2)
                table = document["blocks"][1]["table_html"]
                self.assertEqual(table.count("<tr>"), 6)
                self.assertEqual([r.count("<td>") for r in table.split("<tr>")[1:]], [5] * 6)

    def setUp(self):
        allow_windows_worker_fixture(self)
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name).resolve()
        self.profile = self.root / "profile.json"
        self.data = dict(schema="crispsorter.paddle.v1", slots=2, max_tokens=256, threads=2)
        hashes = {}
        for role in ("library", "layout", "recognizer"):
            path = self.root / role
            path.write_bytes(role.encode())
            self.data[role] = str(path)
            hashes[role] = runner.sha256_file(path)
        self.data["library_sha256"] = hashes.pop("library")
        self.profile.write_text(json.dumps(self.data))
        for mock in (patch.dict(paddle_resident.MODEL_SHA256, hashes),
                     patch.object(runner, "host_info", return_value={"machine": "fake", "cpu_count": 1}),
                     patch.object(runner, "gpu_used_mb", return_value=(999, 99)),
                     patch.object(runner, "nvidia_smi", return_value=[])):
            mock.start()
            self.addCleanup(mock.stop)
        self.binary = self.root / "worker"
        self.binary.write_text(f"#!{sys.executable}\n" + PADDLE_FAKE.replace("CHECKPOINT", paddle_resident.CHECKPOINT))
        self.binary.chmod(0o755)
        self.manifest = self.root / "pages.jsonl"
        self.out = self.root / "bench"

    def bench(self, modes, *extra):
        with self.manifest.open("w") as f:
            for mode in modes:
                image = self.root / (mode + ".png")
                image.write_bytes(mode.encode())
                f.write(resident.json_line(dict(id=mode, path=image.name, sha256=runner.sha256_file(image),
                                                ground_truth="A\nB", tags=["en"])))
        with contextlib.redirect_stdout(io.StringIO()):
            code = resident.main(["run", "--manifest", str(self.manifest), "--output", str(self.out),
                                  "--engine", paddle_resident.ENGINE, "--paddle-profile", str(self.profile),
                                  "--binary", str(self.binary), "--warmup", "0", "--require-quality", *extra])
        summary = json.loads((self.out / "summary.json").read_text())
        rows = [json.loads(line)["response"] for line in (self.out / "receipts.jsonl").read_text().splitlines()]
        return code, summary, rows

    def test_paddle_benchmark_pins_executable_instead_of_linked_launcher(self):
        helper = self.root / "crispsorter-paddle-worker"
        self.binary.rename(helper)
        self.binary = self.root / "crispsorter"
        self.binary.write_text("this launcher must not be executed")
        code, result, _ = self.bench(["ordinary"])
        self.assertEqual((code, result["confirmed_complete_quality_pages"]), (0, 1))
        session = json.loads((self.out / "session.json").read_text())
        self.assertEqual(session["binary_sha256"], runner.sha256_file(helper))
        self.assertEqual(session["worker_argv"][0], str(helper.resolve()))

    def test_artifact_pins_and_output_bound_structure_review(self):
        import route_policy
        code, result, rows = self.bench(["ordinary"], "--warmup", "1")
        self.assertEqual((code, len(rows), result["confirmed_complete_quality_pages"]), (0, 2, 1))
        self.assertEqual(result["profile_sha256"], runner.sha256_file(self.profile))
        self.assertFalse(result["structure_scored"])
        session = json.loads((self.out / "session.json").read_text())
        self.assertEqual([x["role"] for x in session["model_file_receipts"]], ["library", "layout", "recognizer"])
        page = resident.read_manifest(self.manifest)[0]
        page["requires_structure"] = True
        engine = paddle_resident.ENGINE
        candidate = route_policy.read_candidates([engine + "=" + str(self.out)], {page["id"]: page})[engine]
        self.assertEqual(route_policy.comparable(candidate, candidate), [])
        def score(review):
            return route_policy.qualify_page(page, candidate["records"][page["id"]], review,
                                              runner.Scorer(), argparse.Namespace(max_cer=.03, min_recall=.95), None)
        self.assertFalse(score(None)["valid"])
        q = json.loads((self.out / "ordinary.page.json").read_text())
        review = dict(text_sha256=runner.sha256_bytes(rows[-1]["text"].encode()), complete=True, correct=True,
                      source="test", structure_sha256=q["structure_sha256"])
        self.assertTrue(score(review)["valid"])
        with self.assertRaisesRegex(ValueError, "structure digest"):
            score(dict(review, structure_sha256="b"*64))

    def test_native_failures_and_invalid_successes_preserve_document(self):
        code, result, rows = self.bench(["cap", "stale", "image", "bad-eos", "reorder", "bad-rank", "good"])
        self.assertEqual(code, 2)
        self.assertEqual(result["statuses"], {"quality_pass": 1, "truncated": 1, "worker_error": 5})
        self.assertEqual(result["worker_successes"], 1)
        self.assertEqual(rows[0]["document"]["blocks"][0]["status"], "length")
        self.assertTrue(all("document" in r and not r["ok"] for r in rows[:-1]))
        self.assertEqual(rows[-1]["text"], "A\nB")

    def test_replay_validates_eos_again(self):
        self.bench(["good"])
        path = self.out / "receipts.jsonl"
        record = json.loads(path.read_text())
        record["response"]["document"]["blocks"][0]["token_ids"] = [13]
        path.write_text(resident.json_line(record))
        with self.assertRaisesRegex(ValueError, "EOS"):
            resident.main(["retry-manifest", "--manifest", str(self.manifest),
                           "--session-dir", str(self.out), "--out", str(self.root / "retry")])

    def test_rectification_is_opt_in_and_verified_during_replay(self):
        self.profile.write_text(json.dumps(dict(self.data, rectify=True)))
        code, result, rows = self.bench(["plain", "turn", "warp", "missing", "inconsistent",
                                         "missing-matrix", "bad-matrix", "bad-page"])
        self.assertEqual(code, 2)
        self.assertEqual(result["worker_successes"], 3)
        self.assertEqual([r["ok"] for r in rows], [True] * 3 + [False] * 5)
        page = json.loads((self.out / "turn.page.json").read_text())
        self.assertEqual(page["page_correction"], "quarter_turn")
        session = json.loads((self.out / "session.json").read_text())
        self.assertEqual(session["environment"][paddle_resident.RECTIFY_GATE], "1")
        path = self.out / "receipts.jsonl"
        receipt = json.loads(path.read_text().splitlines()[0])
        del receipt["response"]["document"]["page_homography"]
        path.write_text(resident.json_line(receipt))
        with self.assertRaisesRegex(ValueError, "page correction"):
            resident.main(["retry-manifest", "--manifest", str(self.manifest),
                           "--session-dir", str(self.out), "--out", str(self.root / "retry")])

    def test_disabled_rectification_rejects_corrected_output_and_environment_override(self):
        self.profile.write_text(json.dumps(dict(self.data, rectify=False)))
        with patch.dict(os.environ, {paddle_resident.RECTIFY_GATE: "1"}):
            code, _, rows = self.bench(["ordinary", "unexpected"])
        self.assertEqual(code, 2)
        self.assertEqual([r["ok"] for r in rows], [True, False])

    def test_gpu_requires_shared_hardware_placement_even_with_telemetry(self):
        code, result, rows = self.bench(["fallback", "gpu-unshared", "gpu-legacy", "gpu-software", "gpu-partial",
                                         "gpu-heterogeneous", "gpu"], "--device", "gpu")
        self.assertEqual(code, 2)
        self.assertEqual([r["ok"] for r in rows], [False] * 5 + [True, True])
        self.assertEqual(result["shared_gpu_projection_pages"], 2)
        self.assertEqual(result["quality_pass_pages"], 2)
        q = json.loads((self.out / "gpu.page.json").read_text())
        self.assertEqual(q["device_description"], "Test GPU")
        self.assertEqual(q["placement"], rows[-1]["document"]["placement"])
        self.assertEqual(result.pop("gpu_placement_policy"), paddle_resident.GPU_POLICY)
        (self.out / "summary.json").write_text(json.dumps(result))
        with self.assertRaisesRegex(ValueError, "GPU shard placement"):
            resident.main(["combine-shards", "--wall-seconds", "30", "--session-dir", str(self.out)])

    def test_placement_checks_every_operation_and_consistency(self):
        _, _, rows = self.bench(["gpu"], "--device", "gpu")
        d = rows[0]["document"]
        placement = d["placement"]
        for key in placement:
            for value in (0, True, None, -1):
                with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                    bad = dict(placement, **{key: value})
                    paddle_resident.validate_placement(dict(d, placement=bad), "gpu")
        for changes in (dict(peak_prefill_width=1), dict(gpu_projection_steps=0), dict(device_description="unknown")):
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                paddle_resident.validate_placement(dict(d, **changes), "gpu")
        cpu = dict(d, backend="CPU", device_description="CPU", gpu_projection_steps=0,
                   placement={k: int(k.startswith("shared_")) for k in placement})
        paddle_resident.validate_placement(cpu, "cpu")
        cpu["placement"]["gpu_vision_attention_steps"] = 1
        with self.assertRaises(ValueError):
            paddle_resident.validate_placement(cpu, "cpu")

    def test_combine_checks_the_native_profile_and_runtime_controls(self):
        argv = ["combine-shards", "--wall-seconds", "30"]
        for rank in range(2):
            self.out = self.root / f"shard-{rank}"
            code, _, _ = self.bench([f"page-{n}" for n in range(10)], "--shard", f"{rank}/2")
            self.assertEqual(code, 0)
            argv.extend(["--session-dir", str(self.out)])
        stdout = io.StringIO()
        with contextlib.redirect_stdout(stdout):
            resident.main(argv)
        combined = json.loads(stdout.getvalue())
        self.assertEqual(combined["confirmed_complete_quality_pages"], 10)
        self.assertFalse(combined["structure_scored"])
        session = self.out / "session.json"
        data = json.loads(session.read_text())
        data["environment"]["CRISPEMBED_PADDLE_ACTIVE_TOKENS"] = "8127"
        session.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "runtime controls"):
            resident.main(argv)
        data["engine"]["profile_sha256"] = "c"*64
        session.write_text(json.dumps(data))
        with self.assertRaisesRegex(ValueError, "profile mismatch"):
            resident.main(argv)

    def test_profile_and_artifact_mismatch_rejected_before_launch(self):
        for updates in (dict(slots=True), dict(max_tokens=8193), dict(extra=True), dict(library="relative"),
                        dict(rectify=1), dict(rectify="true"), dict(rectify=None),
                        dict(library_sha256="a"*64), dict(layout=self.data["recognizer"])):
            self.profile.write_text(json.dumps(dict(self.data, **updates)))
            with self.subTest(updates=updates), self.assertRaises(ValueError):
                self.bench(["good"])
            self.assertFalse(self.out.exists())
        self.profile.write_text(json.dumps(self.data))
        for flag in ["--allow-download", "--ocr-arg=--stream-pages"]:
            with self.assertRaises(ValueError):
                self.bench(["good"], flag)


if __name__ == "__main__":
    unittest.main()
