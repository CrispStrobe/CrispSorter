"""Synthetic independent-class, matched-receipt route evaluation (no model, GPU, network)."""
from argparse import Namespace
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import resident
import route_policy as rp
import runner


class RoutePolicyTest(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.label_path = self.root / "labels.jsonl"
        self.pages = []
        for cls in ("clean", "structured", "historical"):
            for split in ("qualification", "holdout"):
                for i in range(2):
                    pid = f"{cls}-{split}-{i}"
                    self.pages.append(dict(id=pid, sha256=runner.sha256_bytes(pid.encode()),
                                           ground_truth=f"gold content {pid}", tags=["en"],
                                           split=split, group=pid, label_source="synthetic independent fixture",
                                           requires_structure=cls == "structured", **{"class": cls}))
        self.write_rows(self.label_path, self.pages)
        self.gold = rp.read_labels(self.label_path)
        self.review_path = self.root / "reviews.jsonl"
        self.reviews = []
        self.args = Namespace(labels=self.label_path, candidate=[], baseline="vlm", reviews=None,
                              hourly_cost=[], min_pages=2, min_groups=2, max_cer=.05, min_recall=.95,
                              min_speedup=1.5, max_cost_ratio=1.0)

    @staticmethod
    def write_rows(path, rows):
        path.write_text("".join(resident.json_line(r) for r in rows), encoding="utf-8")

    def candidate(self, name, latency, *, corrupt_holdout=False, no_complete=False, cost=2.0,
                  no_model_pin=False, corrupt_hash=False, missing=False, bad_review=False, review=True):
        d = self.root / name
        d.mkdir()
        session = dict(schema=resident.SCHEMA, manifest_sha256=resident.manifest_identity(list(self.gold.values())),
                       page_ids=list(self.gold), engine=dict(id=name), shard="0/1", binary_sha256="a" * 64,
                       device="cpu", host=dict(machine="x86_64", cpu_count=8),
                       model_file_receipts=[] if no_model_pin else [dict(name=f"{name}.gguf", sha256="b" * 64, bytes=123)],
                       profile_mode="isolated-empty-at-start", allow_download=False, warmup=1,
                       gpu_hourly_cost=cost)
        (d / "session.json").write_text(json.dumps(session))
        rows = []
        for p in self.gold.values():
            pid = p["id"]
            if missing and pid == "clean-qualification-0":
                continue
            text = p["ground_truth"]
            if name != "vlm" and (p["class"] == "historical" or corrupt_holdout and p["split"] == "holdout"):
                text = "bad"
            row = dict(id=pid, ok=True, text=text)
            if not no_complete:
                row["truncated"] = False
            if p["requires_structure"]:
                row["structure"] = {"reading_order": ["b1"], "blocks": [{"id": "b1", "bbox": [0, 0, 1, 1]}]}
            r = dict(id=pid, page_id=pid, image_sha256=("d" * 64 if corrupt_hash else p["sha256"]),
                     ground_truth_sha256=p["ground_truth_sha256"], warmup=False, request_wall_s=latency, response=row)
            rows.append(r)
            if p["requires_structure"] and review:
                self.reviews.append(dict(engine=name, id=pid, text_sha256=runner.sha256_bytes(text.encode()),
                                         complete=True, correct=(name == "vlm" or not bad_review), source="checked structure",
                                         structure_sha256=runner.sha256_bytes(resident.json_line(row["structure"]).encode())))
        self.write_rows(d / "receipts.jsonl", rows)
        self.args.candidate.append(f"{name}={d}")

    def evaluate(self):
        if self.reviews:
            self.write_rows(self.review_path, self.reviews)
            self.args.reviews = self.review_path
        return rp.evaluate(self.args)

    def test_quality_first_route_selection_and_oracle_holdout(self):
        self.candidate("vlm", 2)
        self.candidate("small", .5, bad_review=True)
        report = self.evaluate()
        p = report["qualification_policy"]
        self.assertEqual(p["clean"]["engine"], "small")
        self.assertEqual(p["structured"]["engine"], "vlm")  # gold text alone doesn't qualify layout
        self.assertEqual(p["historical"]["engine"], "vlm")  # fast engine failed text gate
        self.assertEqual(report["holdout_totals"]["all_vlm"]["valid_pages"], 6)
        self.assertEqual(report["holdout_totals"]["routed"]["valid_pages"], 6)
        self.assertEqual(report["holdout_totals"]["routed"]["total_request_wall_s"], 9)
        self.assertEqual(report["holdout_totals"]["all_vlm"]["total_request_wall_s"], 12)
        self.assertTrue(report["holdout_by_class"]["clean"]["fast_route_followup_candidate"])
        self.assertFalse(report["promotion_authorized"])
        self.assertFalse(report["actual_classifier_measured"])

    def test_holdout_failure_is_not_adaptively_swapped_to_baseline(self):
        self.candidate("vlm", 2)
        self.candidate("small", .5, corrupt_holdout=True, bad_review=True)
        report = self.evaluate()
        self.assertEqual(report["qualification_policy"]["clean"]["engine"], "small")
        self.assertEqual(report["holdout_by_class"]["clean"]["routed"]["valid_pages"], 0)
        self.assertFalse(report["holdout_by_class"]["clean"]["fast_route_followup_candidate"])
        self.assertIn("invalid_or_missing_holdout_output", report["holdout_by_class"]["clean"]["reasons"])

    def test_unknown_completion_and_missing_receipts_never_qualify(self):
        self.candidate("vlm", 2)
        self.candidate("small", .5, no_complete=True, missing=True)
        report = self.evaluate()
        self.assertEqual(report["qualification_policy"]["clean"]["engine"], "vlm")
        self.assertFalse(report["per_page_evidence"]["small"]["clean-qualification-1"]["complete"])
        self.assertEqual(report["per_page_evidence"]["small"]["clean-qualification-0"]["status"], "missing_receipt")

    def test_missing_cost_or_artifact_provenance_blocks_fast_route(self):
        self.candidate("vlm", 2)
        self.candidate("small", .5, cost=None, no_model_pin=True)
        report = self.evaluate()
        r = report["qualification_policy"]["clean"]["candidates"]["small"]
        self.assertIn("model_artifact_receipts_missing", r["reasons"])
        self.assertIn("excessive_or_unknown_cost_ratio", r["reasons"])
        self.assertEqual(report["qualification_policy"]["clean"]["engine"], "vlm")

    def test_group_leakage_and_image_identity_violation_rejected(self):
        self.pages[2]["group"] = self.pages[0]["group"]
        self.write_rows(self.label_path, self.pages)
        with self.assertRaisesRegex(ValueError, "group leakage"):
            rp.read_labels(self.label_path)
        self.pages[2]["group"] = self.pages[2]["id"]
        self.pages[2]["sha256"] = self.pages[0]["sha256"]
        self.write_rows(self.label_path, self.pages)
        with self.assertRaisesRegex(ValueError, "image bytes leaked"):
            rp.read_labels(self.label_path)

    def test_mismatched_pin_or_stale_review_rejected(self):
        self.candidate("vlm", 2, corrupt_hash=True)
        with self.assertRaisesRegex(ValueError, "pin mismatch"):
            self.evaluate()
        self.args.candidate.clear()
        self.candidate("small", .5)
        self.args.baseline = "small"
        self.reviews = [r for r in self.reviews if r["engine"] == "small"]
        self.reviews[0]["text_sha256"] = "c" * 64
        with self.assertRaisesRegex(ValueError, "review text digest mismatch"):
            self.evaluate()

    def test_unqualified_baseline_explicit(self):
        self.candidate("vlm", 2, no_complete=True, review=False)
        self.candidate("small", .5)
        report = self.evaluate()
        self.assertEqual(report["qualification_policy"]["clean"]["disposition"], "unqualified_fallback")
        self.assertFalse(report["holdout_by_class"]["clean"]["evidence_gate_pass"])


if __name__ == "__main__":
    unittest.main()
