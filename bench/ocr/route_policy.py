#!/usr/bin/env python3
"""Offline CS-TH06 class-routing evidence from matched resident OCR receipts.

This evaluates an oracle of independently supplied document/page class labels.
It neither implements nor measures a deployed class detector. It never writes
app settings, provisions models, sends documents or promotes a policy.
"""
from __future__ import annotations

import argparse
import collections
import json
import math
from pathlib import Path
import re
import sys

import paddle_resident
import resident
import runner

SCHEMA = "crispsorter-ocr-route-evidence-v1"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def is_sha(value):
    return isinstance(value, str) and bool(re.fullmatch(r"[0-9a-f]{64}", value))


def is_nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def finite_number(value, *, positive=False):
    return (isinstance(value, (int, float)) and not isinstance(value, bool) and math.isfinite(value)
            and (value > 0 if positive else value >= 0))


def jsonl(path):
    with Path(path).open("r", encoding="utf-8") as f:
        for n, line in enumerate(f, 1):
            if not line.strip():
                continue
            value = json.loads(line)
            require(isinstance(value, dict), f"{path}:{n}: object required")
            yield value


def read_labels(path):
    labels, groups, hashes = {}, {}, {}
    for r in jsonl(path):
        pid = runner.safe_name(r.get("id"))
        require(pid not in labels, f"duplicate gold ID {pid}")
        require(is_sha(r.get("sha256")) and isinstance(r.get("ground_truth"), str), f"{pid}: pin and text gold required")
        require(is_nonempty(r.get("class")) and is_nonempty(r.get("group")) and is_nonempty(r.get("label_source")),
                f"{pid}: independent class, document group and label provenance required")
        split = r.get("split")
        require(split in ("qualification", "holdout"), f"{pid}: unknown split")
        previous = groups.setdefault(r["group"], split)
        require(previous == split, f"group leakage between qualification and holdout: {r['group']}")
        previous_hash_split = hashes.setdefault(r["sha256"], split)
        require(previous_hash_split == split, "identical image bytes leaked across splits")
        require(isinstance(r.get("requires_structure"), bool), f"{pid}: explicit requires_structure boolean required")
        tags = r.get("tags", [])
        require(isinstance(tags, list) and all(isinstance(t, str) for t in tags), f"{pid}: invalid tags")
        labels[pid] = dict(r, tags=tags, ground_truth_sha256=runner.sha256_bytes(r["ground_truth"].encode()))
    require(labels, "empty gold manifest")
    require({r["split"] for r in labels.values()} == {"qualification", "holdout"}, "both splits required")
    return labels


def read_reviews(path, labels):
    """Independent output-bound manual proof; not inferred from detector confidence."""
    reviews = {}
    if path is None:
        return reviews
    for r in jsonl(path):
        pid, engine = r.get("id"), r.get("engine")
        require(pid in labels and is_nonempty(engine), "review references an unknown page or engine")
        require(is_sha(r.get("text_sha256")) and is_nonempty(r.get("source")) and
                isinstance(r.get("complete"), bool) and isinstance(r.get("correct"), bool),
                f"{engine}/{pid}: review must bind exact output hash and explicit independent completion/correctness/vetting")
        k = (engine, pid)
        require(k not in reviews, f"duplicate manual review {k}")
        reviews[k] = r
    return reviews


def host_fingerprint(host):
    # Host name differs in independent parallel jobs; compare hardware, not DNS IDs.
    return {k: host.get(k) for k in ("machine", "cpu_model", "cpu_count", "gpus")}


def read_candidates(specs, labels):
    manifest_sha = resident.manifest_identity(list(labels.values()))
    engines = {}
    for spec in specs:
        name, sep, directory = spec.partition("=")
        require(sep and is_nonempty(name) and is_nonempty(directory), "candidate must be ENGINE_ID=SESSION_DIRECTORY")
        root = Path(directory)
        session = json.loads((root / "session.json").read_text(encoding="utf-8"))
        require(session.get("schema") == resident.SCHEMA, f"{name}: unsupported resident receipt schema")
        require(session.get("manifest_sha256") == manifest_sha, f"{name}: manifest identity mismatch (including pinned text/image/tags/order)")
        require((session.get("engine") or {}).get("id") == name, f"{name}: candidate name does not equal recorded engine ID")
        if name == paddle_resident.ENGINE:
            paddle_resident.check_session(session)
        require(is_sha(session.get("binary_sha256")), f"{name}: missing binary digest")
        rank, n = runner.parse_shard(session["shard"])
        expected = [p["id"] for p in resident.select_shard(list(labels.values()), session["shard"])]
        require(session.get("page_ids") == expected, f"{name}: shard's selected IDs differ from original manifest")
        environment = session.get("environment") or {}
        model_files = session.get("model_file_receipts") or []
        require(isinstance(model_files, list) and all(is_nonempty(r.get("name")) and is_sha(r.get("sha256")) and
                finite_number(r.get("bytes"), positive=True) for r in model_files), f"{name}: invalid artifact receipt")
        provenance = dict(binary_sha256=session["binary_sha256"], device=session.get("device"),
                          hardware=host_fingerprint(session.get("host") or {}), engine=session["engine"],
                          model_files=model_files, environment={k: v for k, v in environment.items() if k != "CUDA_VISIBLE_DEVICES"},
                          profile_mode=session.get("profile_mode"), warmup=session.get("warmup"),
                          allow_download=session.get("allow_download"), hourly_cost=session.get("gpu_hourly_cost"),
                          shard_count=n)
        entry = engines.setdefault(name, dict(provenance=provenance, records={}, ranks=set(), sessions=[]))
        require(entry["provenance"] == provenance and rank not in entry["ranks"], f"{name}: duplicate or inconsistently configured shards")
        entry["ranks"].add(rank)
        entry["sessions"].append(dict(directory=root.name, session_sha256=runner.sha256_file(root / "session.json"),
                                      receipts_sha256=runner.sha256_file(root / "receipts.jsonl"), environment=environment))
        local = set()
        for r in jsonl(root / "receipts.jsonl"):
            if r.get("warmup") is True:
                continue
            pid = r.get("page_id")
            require(pid in expected and pid not in local and pid not in entry["records"], f"{name}: duplicate/unexpected receipt {pid}")
            local.add(pid)
            p = labels[pid]
            require(r.get("id") == pid and r.get("image_sha256") == p["sha256"] and
                    r.get("ground_truth_sha256") == p["ground_truth_sha256"], f"{name}/{pid}: receipt input ID or pin mismatch")
            row = r.get("response") or {}
            require(row.get("id") == pid and isinstance(row.get("ok"), bool), f"{name}/{pid}: malformed result")
            require(not row["ok"] or isinstance(row.get("text"), str), f"{name}/{pid}: missing text")
            # Hash the actual document before discarding bulky per-region token
            # arrays. Never use a separate digest supplied by the worker.
            structure = row.get("structure")
            if name == paddle_resident.ENGINE and row["ok"]:
                paddle_resident.validate(row, p, session["engine"], session["device"])
                structure = row["document"]
            structure_sha = (runner.sha256_bytes(resident.json_line(structure).encode())
                             if p["requires_structure"] and isinstance(structure, (dict, list)) else None)
            compact = {key: row.get(key) for key in ("ok", "text", "truncated", "finish_reason")}
            entry["records"][pid] = dict(row=compact, latency_s=r.get("request_wall_s"), structure_sha256=structure_sha)
    return engines


def qualify_page(p, candidate, review, scorer, args, hourly_cost):
    result = dict(id=p["id"], quality_pass=False, complete=False, correct=False, valid=False,
                  latency_s=None, estimated_cost=None, metrics=None, status="missing_receipt")
    if candidate is None:
        require(review is None, "manual review has no matching receipt")
        return result
    row = candidate["row"]
    latency = candidate.get("latency_s")
    if finite_number(latency, positive=True):
        result["latency_s"] = latency
        if finite_number(hourly_cost):
            result["estimated_cost"] = latency * hourly_cost / 3600
    if not row["ok"]:
        require(review is None, "manual review cannot certify a failed receipt")
        result["status"] = "worker_error"
        return result
    text = row["text"]
    text_sha = runner.sha256_bytes(text.encode())
    result["text_sha256"] = text_sha
    if review is not None:
        require(review["text_sha256"] == text_sha, f"{p['id']}: review text digest mismatch")
        result["review_source"] = review["source"]
    metrics = scorer.score(text, p["ground_truth"])
    result["metrics"] = metrics
    metric = runner.primary_metric(p["tags"])
    good = metrics["word_recall"] >= args.min_recall if metric == "word_recall" else metrics["cer_nospace"] <= args.max_cer
    # No false success on missing text or partial-gold receipts with zero text.
    if p["ground_truth"].strip() and not text.strip():
        good = False
    result["quality_pass"] = good
    explicit_truncation = row.get("truncated") is True or row.get("finish_reason") == "length"
    explicit_complete = row.get("truncated") is False or row.get("finish_reason") == "stop"
    result["complete"] = not explicit_truncation and (
        review["complete"] if review is not None else explicit_complete)
    # Textual correctness comes from independently labeled gold. Structural pages
    # always require a separate checked, output-bound layout/reading-order review.
    if p["requires_structure"]:
        # A text-only result cannot establish layout/geometry correctness. Require
        # a separately exposed structure artifact plus review binding its exact digest.
        structure_digest = candidate["structure_sha256"]
        result["structure_sha256"] = structure_digest
        if review is not None and review.get("structure_sha256") is not None:
            require(is_sha(review["structure_sha256"]) and review["structure_sha256"] == structure_digest,
                    f"{p['id']}: review structure digest mismatch")
        result["correct"] = bool(good and structure_digest and review is not None and
                                 review.get("structure_sha256") == structure_digest and review["correct"])
    else:
        result["correct"] = good and (review["correct"] if review is not None else True)
    result["valid"] = good and result["complete"] and result["correct"]
    missing = []
    if not good:
        missing.append("text_quality")
    if not result["complete"]:
        missing.append("completion")
    if not result["correct"]:
        missing.append("correctness")
    result["status"] = "valid" if result["valid"] else "+".join(missing)
    return result


def totals(rows):
    def sum_if_complete(key):
        values = [r.get(key) for r in rows]
        return sum(values) if all(v is not None for v in values) else None
    n = len(rows)
    valid = sum(r["valid"] for r in rows)
    return dict(pages=n, valid_pages=valid, valid_fraction=valid / n if n else None,
                statuses=dict(collections.Counter(r["status"] for r in rows)),
                total_request_wall_s=sum_if_complete("latency_s"),
                estimated_compute_cost=sum_if_complete("estimated_cost"),
                latency_samples=sum(r["latency_s"] is not None for r in rows),
                cost_samples=sum(r["estimated_cost"] is not None for r in rows))


def comparable(entry, baseline):
    a, b = entry["provenance"], baseline["provenance"]
    keys = ("binary_sha256", "device", "hardware", "warmup", "allow_download", "shard_count")
    problems = [k for k in keys if a.get(k) != b.get(k)]
    # The explicit native engine never reads the saved app settings. Its
    # worker-level model and library pins were checked in read_candidates.
    if any(entry["profile_mode"] != ("explicit-pinned-paddle" if entry["engine"]["id"] == paddle_resident.ENGINE
                                     else "isolated-empty-at-start") for entry in (a, b)):
        problems.append("isolated_profile_not_proven")
    # Nonempty explicit file receipts are provenance of supplied artifacts, not proof
    # of backend/model residency. Native qualification remains an external gate.
    if not a["model_files"] or not b["model_files"]:
        problems.append("model_artifact_receipts_missing")
    if not a["hardware"].get("machine") or not a["hardware"].get("cpu_count"):
        problems.append("hardware_identity_incomplete")
    if a["allow_download"] or b["allow_download"]:
        problems.append("download_inclusive_arm")
    if a["device"] == "gpu" and not a["hardware"].get("gpus"):
        problems.append("gpu_identity_missing")
    return sorted(set(problems))


def evaluate(args):
    labels = read_labels(args.labels)
    engines = read_candidates(args.candidate, labels)
    require(args.baseline in engines, "baseline must identify a candidate receipt set")
    reviews = read_reviews(args.reviews, labels)
    require(all(engine in engines for engine, _ in reviews), "manual review references an unknown engine")
    hourly_rates = {}
    for spec in args.hourly_cost:
        name, sep, cost = spec.partition("=")
        require(sep and name in engines and name not in hourly_rates, "hourly cost must uniquely identify a candidate")
        cost = float(cost)
        require(finite_number(cost), "cost rate must be finite and nonnegative")
        hourly_rates[name] = cost
    scorer = runner.Scorer()
    evidence = {}
    for name, engine in engines.items():
        cost = hourly_rates.get(name, engine["provenance"]["hourly_cost"])
        evidence[name] = {pid: qualify_page(p, engine["records"].get(pid), reviews.get((name, pid)), scorer, args, cost)
                          for pid, p in labels.items()}
    baseline = engines[args.baseline]
    classes = sorted({p["class"] for p in labels.values()})
    policies, evaluation = {}, {}
    for cls in classes:
        qual_ids = [p["id"] for p in labels.values() if p["class"] == cls and p["split"] == "qualification"]
        groups = len({labels[pid]["group"] for pid in qual_ids})
        enough = len({labels[pid]["sha256"] for pid in qual_ids}) >= args.min_pages and groups >= args.min_groups
        base_totals = totals([evidence[args.baseline][pid] for pid in qual_ids])
        base_problems = comparable(baseline, baseline)
        base_valid = enough and base_totals["valid_pages"] == len(qual_ids) and not base_problems
        evaluations, fast = {}, []
        for name, entry in engines.items():
            m = totals([evidence[name][pid] for pid in qual_ids])
            reasons = comparable(entry, baseline)
            if not enough:
                reasons.append("insufficient_qualification_pages_or_groups")
            if m["valid_pages"] != len(qual_ids):
                reasons.append("one_or_more_pages_invalid")
            if not base_valid:
                reasons.append("baseline_unqualified")
            s, b = m["total_request_wall_s"], base_totals["total_request_wall_s"]
            speedup = b / s if s and b else None
            c, bc = m["estimated_compute_cost"], base_totals["estimated_compute_cost"]
            cost_ratio = c / bc if c is not None and bc and bc > 0 else None
            if name != args.baseline:
                if speedup is None or speedup < args.min_speedup:
                    reasons.append("insufficient_or_missing_latency_improvement")
                if cost_ratio is None or cost_ratio > args.max_cost_ratio:
                    reasons.append("excessive_or_unknown_cost_ratio")
                if not reasons:
                    fast.append((s, c, name))
            evaluations[name] = dict(**m, speedup_vs_baseline=speedup, estimated_cost_ratio_vs_baseline=cost_ratio,
                                     reasons=sorted(set(reasons)), qualified=not reasons)
        if fast:
            chosen = min(fast)[2]  # frozen latency objective, then cost then stable ID
            route = "fast_class_candidate"
        else:
            chosen = args.baseline
            route = "fallback_class" if base_valid else "unqualified_fallback"
        policies[cls] = dict(engine=chosen, disposition=route, qualification_pages=len(qual_ids), qualification_groups=groups,
                             candidates=evaluations)
        held = [p["id"] for p in labels.values() if p["class"] == cls and p["split"] == "holdout"]
        # Do not backfill a failed route with baseline text after inspecting the gold.
        ctrl_metrics = totals([evidence[args.baseline][pid] for pid in held])
        route_metrics = totals([evidence[chosen][pid] for pid in held])
        held_groups = len({labels[pid]["group"] for pid in held})
        held_unique = len({labels[pid]["sha256"] for pid in held})
        holdout_issues = []
        if held_unique < args.min_pages or held_groups < args.min_groups:
            holdout_issues.append("insufficient_holdout_pages_or_groups")
        if route_metrics["valid_pages"] != len(held) or ctrl_metrics["valid_pages"] != len(held):
            holdout_issues.append("invalid_or_missing_holdout_output")
        if route == "unqualified_fallback":
            holdout_issues.append("qualification_fallback_unqualified")
        if route == "fast_class_candidate":
            rt, ct = route_metrics["total_request_wall_s"], ctrl_metrics["total_request_wall_s"]
            rc, cc = route_metrics["estimated_compute_cost"], ctrl_metrics["estimated_compute_cost"]
            if not (rt and ct and ct / rt >= args.min_speedup):
                holdout_issues.append("holdout_latency_regression_or_missing")
            if not (rc is not None and cc and rc / cc <= args.max_cost_ratio):
                holdout_issues.append("holdout_cost_regression_or_missing")
        evaluation[cls] = dict(all_vlm=ctrl_metrics, routed=route_metrics, holdout_groups=held_groups,
                               evidence_gate_pass=not holdout_issues, reasons=holdout_issues,
                               fast_route_followup_candidate=(route == "fast_class_candidate" and not holdout_issues))
    holdout = [pid for pid, p in labels.items() if p["split"] == "holdout"]
    routed = [evidence[policies[labels[pid]["class"]]["engine"]][pid] for pid in holdout]
    control = [evidence[args.baseline][pid] for pid in holdout]
    holdout_totals = dict(all_vlm=totals(control), routed=totals(routed))
    a, b = holdout_totals["all_vlm"], holdout_totals["routed"]
    holdout_totals["speedup_vs_all_vlm"] = a["total_request_wall_s"] / b["total_request_wall_s"] if a["total_request_wall_s"] and b["total_request_wall_s"] else None
    holdout_totals["estimated_cost_ratio_vs_all_vlm"] = b["estimated_compute_cost"] / a["estimated_compute_cost"] if a["estimated_compute_cost"] and b["estimated_compute_cost"] is not None else None
    report = dict(schema=SCHEMA, label_manifest_sha256=runner.sha256_file(args.labels),
                  corpus_manifest_sha256=resident.manifest_identity(list(labels.values())),
                  manual_reviews_sha256=runner.sha256_file(args.reviews) if args.reviews else None,
                  scorer=scorer.identity, baseline=args.baseline,
                  thresholds=dict(min_pages=args.min_pages, min_groups=args.min_groups, max_cer=args.max_cer,
                                  min_recall=args.min_recall, min_speedup=args.min_speedup, max_cost_ratio=args.max_cost_ratio),
                  cost_basis="per-page host request wall time × supplied/session hourly rate; not measured all-in billed cost",
                  hourly_cost_overrides=hourly_rates,
                  engines={name: {"provenance": e["provenance"], "sessions": e["sessions"]} for name, e in engines.items()},
                  qualification_policy=policies, holdout_by_class=evaluation, holdout_totals=holdout_totals,
                  holdout_page_routes=[dict(id=pid, page_class=labels[pid]["class"], route=policies[labels[pid]["class"]]["engine"],
                                            validity=routed[i]["status"], baseline_validity=control[i]["status"])
                                       for i, pid in enumerate(holdout)],
                  per_page_evidence=evidence,
                  actual_classifier_measured=False, promotion_authorized=False,
                  notes=["Offline oracle class labels; not an actual runtime detector or scheduling benchmark.",
                         "Qualification uses only frozen qualification document groups; holdout results do not change chosen routes.",
                         "Explicit fallback is not a guarantee of valid output; absent/failed holdout receipts count against both arms.",
                         "Model receipt evidence and runtime latency are insufficient for license, strict GPU, or production quality qualification without external checks."])
    return report


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--labels", required=True, help="independently labeled, grouped and split gold JSONL")
    p.add_argument("--candidate", required=True, action="append", help="ENGINE_ID=resident session directory; repeat per shard")
    p.add_argument("--baseline", required=True, help="explicit all-VLM engine ID")
    p.add_argument("--reviews", help="independent output-bound completion/structural reviews JSONL")
    p.add_argument("--hourly-cost", default=[], action="append", help="ENGINE_ID=nonnegative hourly cost rate; measured duration used for estimate")
    p.add_argument("--min-pages", type=int, default=10)
    p.add_argument("--min-groups", type=int, default=2)
    p.add_argument("--max-cer", type=float, default=.10)
    p.add_argument("--min-recall", type=float, default=.90)
    p.add_argument("--min-speedup", type=float, default=1.15)
    p.add_argument("--max-cost-ratio", type=float, default=1.0)
    p.add_argument("--out", required=True, help="new JSON report path (no overwrite)")
    args = p.parse_args(argv)
    require(args.min_pages > 0 and args.min_groups > 0 and 0 <= args.max_cer <= 1 and 0 <= args.min_recall <= 1 and
            finite_number(args.min_speedup, positive=True) and args.min_speedup > 1 and finite_number(args.max_cost_ratio) and 0 < args.max_cost_ratio <= 1,
            "invalid qualification thresholds")
    report = evaluate(args)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("x", encoding="utf-8") as f:
        f.write(resident.json_line(report))
    print(resident.json_line(report["holdout_totals"]), end="")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, KeyError, OSError) as exc:
        print(f"route evaluator: {exc}", file=sys.stderr)
        raise SystemExit(2)
