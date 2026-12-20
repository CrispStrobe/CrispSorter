#!/usr/bin/env python3
"""Measure same-process OCR throughput without replacing the single-page runner.

One long-lived `ocr-batch-worker` per shard. Inputs are hash-pinned local page
images; JSONL responses are durably recorded even if a worker fails. Warmup,
recognition, shutdown and offline scoring are timed separately. No cloud job
is submitted and no results are uploaded by this script.
"""
from __future__ import annotations

import argparse
import collections
import json
import math
import os
import queue
import re
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

import paddle_resident
import runner

SCHEMA = "crispsorter-ocr-resident-v1"
WARMUP_PREFIX = "__warmup__"
MAX_LINE_BYTES = 16 * 1024 * 1024


def json_line(value):
    return json.dumps(value, ensure_ascii=False, allow_nan=False, sort_keys=True) + "\n"


def write_json(path, value):
    tmp = path.with_suffix(path.suffix + ".tmp")
    with tmp.open("w", encoding="utf-8") as f:
        f.write(json_line(value))
        f.flush()
        os.fsync(f.fileno())
    tmp.replace(path)


def read_manifest(path):
    """Strictly validate the page manifest and pin each image before timing."""
    path = Path(path).resolve()
    pages, seen = [], set()
    for i, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip():
            continue
        d = json.loads(line)
        if not isinstance(d, dict):
            raise ValueError(f"manifest line {i}: expected object")
        pid = runner.safe_name(d.get("id"))
        if pid.startswith(WARMUP_PREFIX) or pid in seen:
            raise ValueError(f"manifest line {i}: reserved or duplicate ID {pid!r}")
        seen.add(pid)
        image = (path.parent / d["path"]).resolve()
        sha = d.get("sha256")
        if not isinstance(sha, str) or not re.fullmatch(r"[0-9a-f]{64}", sha):
            raise ValueError(f"manifest line {i}: image sha256 required")
        if runner.sha256_file(image) != sha:
            raise ValueError(f"manifest line {i}: image SHA-256 mismatch: {pid}")
        gt = d.get("ground_truth")
        if gt is not None and not isinstance(gt, str):
            raise ValueError(f"manifest line {i}: ground_truth must be a string")
        tags = d.get("tags", [])
        if not isinstance(tags, list) or not all(isinstance(t, str) for t in tags):
            raise ValueError(f"manifest line {i}: tags must be strings")
        pages.append(dict(id=pid, path=str(image), sha256=sha, ground_truth=gt,
                          ground_truth_sha256=runner.sha256_bytes(gt.encode()) if gt is not None else None,
                          tags=tags))
    if not pages:
        raise ValueError("empty manifest")
    return pages


def manifest_identity(pages):
    # Portably identifies the data, not its mount point on a particular GPU node.
    portable = [{k: p[k] for k in ("id", "sha256", "ground_truth_sha256", "tags")} for p in pages]
    return runner.sha256_bytes(json_line(portable).encode())


def select_shard(pages, spec):
    rank, count = runner.parse_shard(spec)
    return [p for p in pages if int(runner.sha256_bytes(p["id"].encode()), 16) % count == rank]


def worker_args(engine, tags):
    flags = ["--engine", engine["engine"], *engine.get("args", [])]
    lang = engine.get("language")
    if lang == "page":
        lang = runner.page_language(tags)
    return flags + (["--language", lang] if lang else [])


class ProtocolError(Exception):
    pass


class Worker:
    """Single persistent NDJSON subprocess, hard deadlines and process-tree cleanup."""
    def __init__(self, argv, env, stderr, gpu=False):
        self.messages = queue.Queue(maxsize=4)
        self.stop = threading.Event()
        self.gpu = gpu
        self.resource = dict(peak_tree_rss_mb=None, gpu_peak_device_mb=None,
                             gpu_peak_process_mb=None, gpu_max_util_pct=None, samples=0)
        self.proc = subprocess.Popen(argv, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=stderr, start_new_session=(os.name != "nt"))
        self.reader = threading.Thread(target=self._read, daemon=True)
        self.reader.start()
        self.monitor = threading.Thread(target=self._monitor, daemon=True)
        self.monitor.start()

    def _emit(self, value):
        while not self.stop.is_set():
            try:
                self.messages.put(value, timeout=0.1)
                return
            except queue.Full:
                continue

    def _read(self):
        try:
            while not self.stop.is_set():
                line = self.proc.stdout.readline(MAX_LINE_BYTES + 1)
                if not line:
                    self._emit(ProtocolError("worker stdout closed"))
                    break
                if len(line) > MAX_LINE_BYTES or not line.endswith(b"\n"):
                    self._emit(ProtocolError("oversized or partial NDJSON response"))
                    break
                try:
                    self._emit(json.loads(line))
                except (ValueError, UnicodeError) as e:
                    self._emit(ProtocolError(f"invalid worker NDJSON: {e}"))
                    break
        except OSError as e:
            self._emit(ProtocolError(f"worker read failed: {e}"))

    def _max(self, name, value):
        if value is not None:
            prev = self.resource[name]
            self.resource[name] = max(prev, value) if prev is not None else value

    def _monitor(self):
        # Device-wide values are not proof of GPU inference. Only process-attributed
        # memory is evidence that the worker (or a child) used a GPU at all.
        last_gpu = float("-inf")
        while not self.stop.is_set():
            tree = [self.proc.pid]
            if os.path.isdir("/proc/self"):
                try:
                    tree = runner.proc_tree(self.proc.pid)
                    self._max("peak_tree_rss_mb", sum(runner.rss_kb(pid) for pid in tree) / 1024)
                    self.resource["samples"] += 1
                except OSError:
                    pass
            if self.gpu and time.monotonic() - last_gpu >= 1:
                last_gpu = time.monotonic()
                used, util = runner.gpu_used_mb()
                self._max("gpu_peak_device_mb", used)
                self._max("gpu_max_util_pct", util)
                rows = runner.nvidia_smi("pid,used_memory", apps=True)
                if rows is not None:
                    mine = 0.0
                    for row in rows:
                        try:
                            if int(row[0]) in tree:
                                mine += float(row[1])
                        except (ValueError, IndexError):
                            pass
                    self._max("gpu_peak_process_mb", mine)
            self.stop.wait(0.25)

    def request(self, obj, timeout):
        start = time.monotonic()
        # Request payloads contain only a path/id and a small CLI flag vector;
        # a write fits the pipe's normal capacity. The writer thread nevertheless
        # enforces the deadline even if a failed child has stopped consuming stdin.
        sent = queue.Queue(maxsize=1)
        payload = json_line(obj).encode()
        def send():
            try:
                self.proc.stdin.write(payload)
                self.proc.stdin.flush()
                sent.put(None)
            except OSError as e:
                sent.put(ProtocolError(f"worker write failed: {e}"))
        t = threading.Thread(target=send, daemon=True)
        t.start()
        try:
            err = sent.get(timeout=max(0, timeout))
            if err:
                raise err
            out = self.messages.get(timeout=max(0, timeout - (time.monotonic() - start)))
        except queue.Empty as e:
            raise TimeoutError(f"worker exceeded request deadline ({timeout:.3f}s)") from e
        if isinstance(out, Exception):
            raise out
        if not isinstance(out, dict) or out.get("id") != obj["id"] or not isinstance(out.get("ok"), bool):
            raise ProtocolError("response ID or success flag mismatch")
        if out["ok"] and not isinstance(out.get("text"), str):
            raise ProtocolError("successful response has no text string")
        if not out["ok"] and not isinstance(out.get("error"), str):
            raise ProtocolError("failed response has no error string")
        return out, time.monotonic() - start

    def close(self, graceful=True):
        try:
            if graceful:
                self.proc.stdin.close()
                self.proc.wait(timeout=5)
            else:
                self.kill()
        except (OSError, subprocess.TimeoutExpired):
            self.kill()
        finally:
            self.exit_monotonic = time.monotonic()
            self.stop.set()
            self.reader.join(timeout=1)
            self.monitor.join(timeout=30)
            self.proc.stdin.close()
            self.proc.stdout.close()
        return self.proc.returncode

    def kill(self):
        try:
            if os.name == "nt":
                self.proc.kill()
            else:
                os.killpg(self.proc.pid, signal.SIGKILL)
        except (OSError, ProcessLookupError):
            pass
        self.proc.wait(timeout=10)


def qualify(row, page, scorer, max_cer, min_recall, *, session=None):
    paddle = session is not None and session["engine"]["id"] == paddle_resident.ENGINE
    if not row.get("ok"):
        if paddle and row.get("truncated") is True and row.get("finish_reason") == "length":
            return {"status": "truncated", "metrics": None, "quality_pass": False}
        return {"status": "worker_error", "metrics": None, "quality_pass": False}
    if paddle:
        paddle_resident.validate(row, page, session["engine"], session["device"])
    gt = page["ground_truth"]
    metrics = scorer.score(row["text"], gt) if gt is not None else None
    if row.get("truncated") is True or row.get("finish_reason") == "length":
        status = "truncated"
    elif gt is None:
        status = "unverified_nonempty" if row["text"].strip() else "unverified_empty"
    elif not row["text"].strip() and gt.strip():
        status = "empty"
    elif runner.primary_metric(page["tags"]) == "word_recall":
        status = "quality_pass" if metrics["word_recall"] >= min_recall else "quality_fail"
    else:
        status = "quality_pass" if metrics["cer_nospace"] <= max_cer else "quality_fail"
    return dict(status=status, metrics=metrics, quality_pass=(status == "quality_pass"),
                reported_complete=(row.get("truncated") is False or row.get("finish_reason") == "stop"))


def rate(n, seconds):
    return n / seconds if seconds and seconds > 0 else None


def percentile(values, p):
    if not values:
        return None
    s = sorted(values)
    return s[max(0, math.ceil(len(s) * p) - 1)]


def prepare(args):
    cache = Path(args.cache_dir).resolve()
    pages, identity = runner.load_corpus(args.corpus, cache / "manifests")
    pages = runner.select_pages(pages, args.pages, args.tags)
    provider = runner.ImageProvider(cache / "images")
    out = Path(args.out).resolve()
    if out.exists():
        raise ValueError(f"refusing to overwrite {out}")
    out.parent.mkdir(parents=True, exist_ok=True)
    if not pages:
        raise ValueError("empty corpus selection")
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8", dir=out.parent, delete=False) as f:
        tmp = Path(f.name)
        try:
            for p in pages:
                image = provider.get(p)
                f.write(json_line(dict(id=p["id"], path=str(image), sha256=p["image"]["sha256"],
                                       ground_truth=p["ground_truth"], tags=p["tags"])))
            f.flush()
            os.fsync(f.fileno())
            os.link(tmp, out)  # atomically publish, failing if another run claimed it
        finally:
            tmp.unlink(missing_ok=True)
    print(json_line(dict(corpus=identity, pages=len(pages), manifest=str(out))), end="")


def retry_manifest(args):
    """Export only missing/failed pages from an interrupted or unsuccessful session.

    This is a new benchmark input (subset), not a way to silently combine the
    old and restarted session's cold/warm timing. Never modifies the receipts.
    """
    pages = read_manifest(args.manifest)
    session_dir = Path(args.session_dir)
    session = json.loads((session_dir / "session.json").read_text(encoding="utf-8"))
    if session.get("schema") != SCHEMA or session.get("manifest_sha256") != manifest_identity(pages):
        raise ValueError("retry requires the original, identical manifest")
    if session["engine"]["id"] == paddle_resident.ENGINE:
        paddle_resident.check_session(session)
    pages = select_shard(pages, session["shard"])
    if session["page_ids"] != [p["id"] for p in pages]:
        raise ValueError("prior session's page IDs do not match its shard")
    expected = {p["id"]: p for p in pages}
    accepted, seen = set(), set()
    scorer = runner.Scorer()
    if session["scorer"] != scorer.identity:
        raise ValueError("retry requires the same scorer identity")
    with (session_dir / "receipts.jsonl").open("rb") as f:
        for line in f:
            if not line.endswith(b"\n"):
                break  # interrupted write; not a committed receipt
            r = json.loads(line)
            if r.get("warmup") is True:
                continue
            pid = r.get("page_id")
            if pid not in expected or pid in seen or r.get("id") != pid:
                raise ValueError("unknown or duplicated previous receipt ID")
            seen.add(pid)
            p = expected[pid]
            row = r.get("response") or {}
            if r.get("image_sha256") != p["sha256"] or r.get("ground_truth_sha256") != p["ground_truth_sha256"] or row.get("id") != pid:
                raise ValueError("previous receipt does not match the pinned page")
            result = qualify(row, p, scorer, session["max_cer"], session["min_recall"], session=session)
            # Unannotated nonempty pages may be resumed as usable OCR output,
            # but are never promoted to gold-passed benchmark pages.
            if result["quality_pass"] or result["status"] == "unverified_nonempty":
                if not args.require_completion or result.get("reported_complete"):
                    accepted.add(pid)
    remaining = [p for p in pages if p["id"] not in accepted]
    out = Path(args.out).resolve()
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open("x", encoding="utf-8") as f:
        for p in remaining:
            f.write(json_line({k: p[k] for k in ("id", "path", "sha256", "ground_truth", "tags")}))
    print(json_line(dict(previous_attempted=len(seen), reusable=len(accepted), remaining=len(remaining),
                         manifest=str(out), note="new subset; measure and report separately")), end="")


def combine_shards(args):
    """Combine disjoint full-manifest shards only with observed simultaneous makespan."""
    sessions = []
    for directory in args.session_dir:
        d = Path(directory)
        session = json.loads((d / "session.json").read_text(encoding="utf-8"))
        summary = json.loads((d / "summary.json").read_text(encoding="utf-8"))
        if session.get("schema") != SCHEMA or summary.get("schema") != SCHEMA or any(
            session.get(k) != summary.get(k) for k in ("manifest_sha256", "shard", "device")
        ):
            raise ValueError("session/summary identity mismatch")
        if summary["expected_pages"] != len(session["page_ids"]):
            raise ValueError("session/summary page count mismatch")
        if session["engine"]["id"] == paddle_resident.ENGINE:
            paddle_resident.check_session(session)
            if summary.get("profile_sha256") != session["engine"]["profile_sha256"]:
                raise ValueError("session/summary Paddle profile mismatch")
            if session["device"] == "gpu" and (
                    summary.get("gpu_placement_policy") != paddle_resident.GPU_POLICY
                    or summary.get("shared_gpu_projection_pages") != summary.get("worker_successes")):
                raise ValueError("unverified Paddle GPU shard placement")
        sessions.append((session, summary))
    first = sessions[0][0]
    _, total = runner.parse_shard(first["shard"])
    common = ("manifest_sha256", "manifest_page_count", "binary_sha256", "model_file_receipts", "engine", "device", "scorer", "max_cer", "min_recall", "warmup", "allow_download")
    ids, ranks = set(), set()
    for s, _ in sessions:
        rank, n = runner.parse_shard(s["shard"])
        page_ids = set(s["page_ids"])
        if n != total or rank in ranks or ids & page_ids or len(page_ids) != len(s["page_ids"]) or any(s[k] != first[k] for k in common):
            raise ValueError("shards must be disjoint, distinct and identically configured")
        if first["engine"]["id"] == paddle_resident.ENGINE and any(
                s["environment"].get(k) != first["environment"].get(k)
                for k in set(s["environment"]) | set(first["environment"]) if k != "CUDA_VISIBLE_DEVICES"):
            raise ValueError("Paddle shard runtime controls differ")
        if any(int(runner.sha256_bytes(pid.encode()), 16) % total != rank for pid in page_ids):
            raise ValueError("shard assignment mismatch")
        ranks.add(rank)
        ids.update(page_ids)
    if len(ranks) != total or len(ids) != first["manifest_page_count"]:
        raise ValueError("incomplete shard coverage")
    summaries = [x[1] for x in sessions]
    if args.wall_seconds < max(r["worker_all_in_s"] for r in summaries):
        raise ValueError("cluster makespan cannot be shorter than its longest worker duration")
    statuses = collections.Counter()
    for r in summaries:
        statuses.update(r["statuses"])
        if sum(r["statuses"].values()) != r["expected_pages"]:
            raise ValueError("invalid status counts")
    ok = sum(r["worker_successes"] for r in summaries)
    quality = sum(r["quality_pass_pages"] for r in summaries)
    confirmed = sum(r["confirmed_complete_quality_pages"] for r in summaries)
    costs = [r["estimated_gpu_compute_cost"] for r in summaries]
    cost = sum(costs) if all(x is not None for x in costs) else None
    result = dict(schema=SCHEMA, manifest_sha256=first["manifest_sha256"], shards=total,
                  expected_pages=len(ids), statuses=dict(statuses), worker_successes=ok,
                  quality_pass_pages=quality, confirmed_complete_quality_pages=confirmed,
                  supplied_cluster_wall_s=args.wall_seconds,
                  worker_success_pages_per_s=rate(ok, args.wall_seconds),
                  quality_pass_pages_per_s=rate(quality, args.wall_seconds),
                  completion_confirmed_pages_per_s=rate(confirmed, args.wall_seconds),
                  estimated_gpu_compute_cost=cost,
                  estimated_gpu_compute_cost_per_1000_quality_pages=1000 * cost / quality if cost is not None and quality else None,
                  aborted_shards=sum(r["aborted"] is not None for r in summaries),
                  gpu_process_memory_observed_all=all(r["gpu_process_memory_observed"] for r in summaries) if first["device"] == "gpu" else None)
    if first["engine"]["id"] == paddle_resident.ENGINE:
        result.update(quality_scope="text_only", structure_scored=False,
                      profile_sha256=first["engine"]["profile_sha256"],
                      shared_gpu_projection_pages=sum(r["shared_gpu_projection_pages"] for r in summaries))
        if first["device"] == "gpu":
            result["gpu_placement_policy"] = paddle_resident.GPU_POLICY
    print(json_line(result), end="")


def run(args):
    all_pages = read_manifest(args.manifest)
    pages = select_shard(all_pages, args.shard)
    if not pages:
        raise ValueError("empty shard")
    paddle = args.engine == paddle_resident.ENGINE
    if paddle:
        engine, model_file_receipts, profile_path = paddle_resident.prepare(args)
    else:
        if args.paddle_profile:
            raise ValueError("--paddle-profile requires --engine paddleocr-vl-1.8")
        engine = next((e for e in runner.load_engines(args.engines_json) if e["id"] == args.engine), None)
        if engine is None or args.device not in engine["devices"]:
            raise ValueError("unknown engine configuration or unsupported device")
        model_file_receipts = []
    if engine.get("license_gated") and not args.accept_license:
        raise ValueError("this configuration requires explicit --accept-license (check model terms)")
    engine = {**engine, "args": [*engine.get("args", []), *args.ocr_arg]}
    if any(flag.split("=", 1)[0] == "--data-dir" for flag in engine["args"]):
        raise ValueError("benchmark isolates its own --data-dir; do not override it")
    for path in sorted(map(Path, args.model_file), key=lambda p: p.name):
        model_file_receipts.append(dict(name=path.name, bytes=path.stat().st_size, sha256=runner.sha256_file(path)))
    if not paddle and len({r["name"] for r in model_file_receipts}) != len(model_file_receipts):
        raise ValueError("model receipt file names must be distinct")
    binary = Path(args.binary).resolve()
    if not binary.is_file():
        raise ValueError("binary must identify a local executable file")
    if paddle and binary.name.casefold() in {"crispsorter", "crispsorter.exe"}:
        # Address the isolated executable directly. The controller must hash,
        # measure and terminate the process that actually owns the models.
        worker = binary.with_name("crispsorter-paddle-worker" + binary.suffix)
        if worker.is_symlink() or not worker.is_file():
            raise ValueError("install the isolated Paddle worker beside the CLI or pass it as --binary")
        binary = worker
    env = os.environ.copy()
    if paddle:
        env.pop(paddle_resident.RECTIFY_GATE, None)
    env.update(engine.get("env", {}))
    if args.model_cache:
        env["CRISPEMBED_CACHE_DIR"] = str(Path(args.model_cache).resolve())
    env["CRISPSORTER_ACCEPT_INTENDED_PURPOSE"] = "1"
    # Force offline unless deliberately using the download-inclusive experimental arm.
    argv = [str(binary), "ocr-batch-worker", "--yes" if args.allow_download else "--offline"]
    if paddle:
        argv.extend(["--paddle-profile", profile_path])
    if args.accept_license and not paddle:
        argv.append("--accept-license")
    scorer = runner.Scorer()
    outdir = Path(args.output).resolve()
    outdir.mkdir(parents=True, exist_ok=False)
    profile = outdir / "profile"
    if not paddle:
        profile.mkdir()
    identity = dict(schema=SCHEMA, manifest_sha256=manifest_identity(all_pages), shard=args.shard,
                    page_ids=[p["id"] for p in pages], manifest_page_count=len(all_pages), binary_sha256=runner.sha256_file(binary),
                    build_info=runner.find_build_info(binary), engine=engine, device=args.device,
                    model_file_receipts=model_file_receipts, profile_mode="explicit-pinned-paddle" if paddle else "isolated-empty-at-start",
                    environment={k: env[k] for k in ("CUDA_VISIBLE_DEVICES", "OMP_NUM_THREADS", "GGML_NUM_THREADS",
                                                       "CRISPEMBED_QWEN2VL_NO_REPEAT_NGRAM", "CRISPEMBED_MAX_PIXELS",
                                                       "CRISPEMBED_VLM_RELEASE_COMPUTE") if k in env},
                    worker_argv=argv, host=runner.host_info(args.device), scorer=scorer.identity,
                    max_cer=args.max_cer, min_recall=args.min_recall,
                    warmup=args.warmup, request_timeout_s=args.request_timeout,
                    allow_download=args.allow_download, accept_license=args.accept_license,
                    gpu_hourly_cost=args.gpu_hourly_cost)
    if paddle:
        identity["environment"].update(engine["env"])
        identity["environment"].update({k: env[k] for k in paddle_resident.ENV_CONTROLS if k in env})
    write_json(outdir / "session.json", identity)
    seen = {}  # page IDs -> receipt offsets, not full text retained in RAM
    successes = 0
    aborted = None
    start = time.monotonic()
    with (outdir / "worker.stderr.log").open("wb") as stderr, (outdir / "receipts.jsonl").open("x", encoding="utf-8") as receipts:
        worker = None
        first_reply, warm_finished, last_reply, worker_end = None, None, None, None
        try:
            worker = Worker(argv, env, stderr, gpu=args.device == "gpu")
            work = [(f"{WARMUP_PREFIX}{i}", pages[i % len(pages)], True) for i in range(args.warmup)]
            work += [(p["id"], p, False) for p in pages]
            for i, (rid, p, warmup) in enumerate(work):
                left = args.total_timeout - (time.monotonic() - start)
                if left <= 0:
                    raise TimeoutError("session time budget exceeded")
                try:
                    flags = worker_args(engine, p["tags"])
                    if not paddle:
                        flags.extend(["--data-dir", str(profile)])
                    row, elapsed = worker.request(dict(id=rid, path=p["path"], args=flags),
                                                  min(left, args.request_timeout or engine["timeout_s"][args.device]))
                    if paddle and row["ok"]:
                        try:
                            paddle_resident.validate(row, p, engine, args.device)
                        except ValueError as exc:
                            # Preserve the original document, but never let a bad
                            # success count as a valid warm-up, retry or route.
                            row = dict(row, ok=False, native_ok=True, error=str(exc))
                except (TimeoutError, ProtocolError) as e:
                    # No reload and no substitution: this is a single-process performance run.
                    row, elapsed = dict(id=rid, ok=False, error=str(e)), None
                    aborted = str(e)
                t = time.monotonic() - start
                if elapsed is not None and first_reply is None:
                    first_reply = t
                record = dict(id=rid, page_id=p["id"], image_sha256=p["sha256"],
                              ground_truth_sha256=p["ground_truth_sha256"], warmup=warmup,
                              received_s=t, request_wall_s=elapsed, response=row)
                offset = receipts.tell()
                receipts.write(json_line(record)); receipts.flush(); os.fsync(receipts.fileno())
                if warmup:
                    if not row["ok"] or aborted:
                        aborted = aborted or "warm-up failed; refusing warm throughput measurement"
                        break
                    if i + 1 == args.warmup:
                        warm_finished = time.monotonic() - start
                else:
                    seen[p["id"]] = offset
                    successes += row["ok"]
                    last_reply = time.monotonic() - start
                if aborted:
                    break
        except (TimeoutError, ProtocolError, OSError) as e:
            aborted = str(e)
        finally:
            if worker:
                rc = worker.close(graceful=aborted is None)
                if rc and aborted is None:
                    aborted = f"worker exited with status {rc}"
            worker_end = (worker.exit_monotonic if worker else time.monotonic()) - start
    # Scoring only after the resident worker exits so CER CPU cost cannot throttle OCR.
    statuses = collections.Counter()
    kval, confirmed, projection_pages = 0, 0, 0
    elapsed_ms = []
    request_wall_s = []
    stage_ms = collections.defaultdict(list)
    with (outdir / "receipts.jsonl").open("r", encoding="utf-8") as receipts:
        for p in pages:
            offset = seen.get(p["id"])
            rec = None
            if offset is not None:
                receipts.seek(offset)
                rec = json.loads(receipts.readline())
            q = qualify(rec["response"], p, scorer, args.max_cer, args.min_recall, session=identity) if rec else dict(status="not_attempted", metrics=None, quality_pass=False)
            statuses[q["status"]] += 1
            kval += q["quality_pass"]
            confirmed += q["quality_pass"] and q.get("reported_complete", False)
            if rec:
                if rec["request_wall_s"] is not None:
                    request_wall_s.append(rec["request_wall_s"])
                row = rec["response"]
                if paddle and row["ok"]:
                    document = row["document"]
                    projection_pages += document["gpu_projection_steps"] > 0
                    q.update(structure_sha256=runner.sha256_bytes(json_line(document).encode()),
                             shared_steps=document["shared_steps"], gpu_projection_steps=document["gpu_projection_steps"],
                             backend=document["backend"], structure_scored=False)
                    if "placement" in document:
                        q.update(device_description=document["device_description"], placement=document["placement"])
                    if engine.get("rectify"):
                        q.update(crop_method=document["crop_method"], page_correction=document["page_correction"])
                v = row.get("elapsed_ms")
                if isinstance(v, (int, float)) and not isinstance(v, bool) and math.isfinite(v) and v >= 0:
                    elapsed_ms.append(v)
                for key, ms in (row.get("timings_ms") or {}).items() if isinstance(row.get("timings_ms"), dict) else ():
                    if isinstance(ms, (int, float)) and not isinstance(ms, bool) and math.isfinite(ms) and ms >= 0:
                        stage_ms[key].append(ms)
            write_json(outdir / (p["id"] + ".page.json"), dict(id=p["id"], input_sha256=p["sha256"], **q))
    warm = (last_reply - warm_finished) if warm_finished is not None and last_reply is not None else None
    resources = worker.resource if worker else {}
    gpu_evidence = bool((resources.get("gpu_peak_process_mb") or 0) > 0) if args.device == "gpu" else None
    comparable = aborted is None and len(seen) == len(pages) and kval == len(pages)
    # GPU attribution does not prove every model op ran on GPU; strict backend proof is an external requirement.
    summary = dict(schema=SCHEMA, aborted=aborted, worker_pid=worker.proc.pid if worker else None,
                   manifest_sha256=identity["manifest_sha256"], shard=args.shard, device=args.device,
                   expected_pages=len(pages), attempted_pages=len(seen), worker_successes=successes,
                   quality_pass_pages=kval, confirmed_complete_quality_pages=confirmed, statuses=dict(statuses),
                   all_pages_quality_pass=comparable, full_completion_evidence=confirmed == len(pages),
                   gpu_process_memory_observed=gpu_evidence, resources=resources,
                   first_response_s=first_reply, warmup_total_s=warm_finished, measured_warm_s=warm,
                   worker_all_in_s=worker_end, worker_success_pages_per_s=rate(successes, worker_end),
                   quality_pass_pages_per_s=rate(kval, worker_end),
                   warm_quality_pass_pages_per_s=rate(kval, warm),
                   warm_worker_success_pages_per_s=rate(successes, warm),
                   completion_confirmed_pages_per_s=rate(confirmed, worker_end),
                   request_wall_s=dict(p50=percentile(request_wall_s, .5), p95=percentile(request_wall_s, .95)),
                   worker_elapsed_ms=dict(p50=percentile(elapsed_ms, .5), p95=percentile(elapsed_ms, .95),
                                          mean=statistics.mean(elapsed_ms) if elapsed_ms else None),
                   stage_ms={k: dict(samples=len(v), total=sum(v), p50=percentile(v, .5), p95=percentile(v, .95)) for k, v in stage_ms.items()},
                   estimated_gpu_compute_cost=(args.gpu_hourly_cost * worker_end / 3600 if args.gpu_hourly_cost is not None else None),
                   estimated_gpu_compute_cost_per_1000_quality_pages=(1000 * args.gpu_hourly_cost * worker_end / 3600 / kval if args.gpu_hourly_cost is not None and kval else None),
                   scoring_and_report_s=time.monotonic() - start - worker_end)
    if paddle:
        summary.update(quality_scope="text_only", structure_scored=False,
                       profile_sha256=engine["profile_sha256"], shared_gpu_projection_pages=projection_pages)
        if args.device == "gpu":
            summary["gpu_placement_policy"] = paddle_resident.GPU_POLICY
    write_json(outdir / "summary.json", summary)
    print(json_line(summary), end="")
    runtime_pass = aborted is None and len(seen) == len(pages) and successes == len(pages)
    return 0 if runtime_pass and (not args.require_quality or comparable) else 2


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__)
    subs = p.add_subparsers(dest="command", required=True)
    prep = subs.add_parser("prepare", help="materialize the existing pinned corpus (explicit download/cache)")
    prep.add_argument("--corpus", choices=["gold-v1", "real-scans-v2"], default="gold-v1")
    prep.add_argument("--cache-dir", required=True)
    prep.add_argument("--out", required=True)
    prep.add_argument("--pages", default="all")
    prep.add_argument("--tags", default="")
    retry = subs.add_parser("retry-manifest", help="export missing/failed pages from a previous session")
    retry.add_argument("--manifest", required=True)
    retry.add_argument("--session-dir", required=True)
    retry.add_argument("--out", required=True)
    retry.add_argument("--require-completion", action="store_true", help="retry pages with missing completion telemetry too")
    combine = subs.add_parser("combine-shards", help="summarize all disjoint shards using observed cluster makespan")
    combine.add_argument("--session-dir", action="append", required=True)
    combine.add_argument("--wall-seconds", type=float, required=True, help="observed first-start-to-last-finish cluster time, not summed worker durations")
    r = subs.add_parser("run", help="run one resident worker for a manifest shard")
    r.add_argument("--binary", required=True)
    r.add_argument("--manifest", required=True)
    r.add_argument("--output", required=True, help="new, unique run-directory; never overwritten")
    r.add_argument("--engine", required=True, help="engine configuration ID from engines.json or explicit paddleocr-vl-1.8")
    r.add_argument("--paddle-profile", help="local pinned library and model profile for paddleocr-vl-1.8")
    r.add_argument("--engines-json", default=runner.DEFAULT_ENGINES)
    r.add_argument("--ocr-arg", action="append", default=[], help="append one OCR flag/value, use --ocr-arg=--flag")
    r.add_argument("--device", choices=["cpu", "gpu"], default="cpu")
    r.add_argument("--shard", default="0/1")
    r.add_argument("--warmup", type=int, default=1)
    r.add_argument("--request-timeout", type=float, default=None)
    r.add_argument("--total-timeout", type=float, default=7200)
    r.add_argument("--max-cer", type=float, default=.10, help="maximum CER without spaces on non-receipt gold pages")
    r.add_argument("--min-recall", type=float, default=.90, help="minimum word recall on receipt gold pages")
    r.add_argument("--require-quality", action="store_true", help="nonzero exit unless every gold page passes the quality gate")
    r.add_argument("--model-cache")
    r.add_argument("--model-file", action="append", default=[], help="record size and SHA-256 of an explicitly preselected local weight file; repeat for each weights/artifact file")
    r.add_argument("--accept-license", action="store_true")
    r.add_argument("--allow-download", action="store_true", help="explicitly permit model downloads (cold timing includes them)")
    r.add_argument("--gpu-hourly-cost", type=float, help="estimated cost of the single charged GPU worker per hour")
    args = p.parse_args(argv)
    if args.command == "prepare":
        prepare(args)
        return 0
    if args.command == "retry-manifest":
        retry_manifest(args)
        return 0
    if args.command == "combine-shards":
        if not math.isfinite(args.wall_seconds) or args.wall_seconds <= 0:
            p.error("wall-seconds must be positive and finite")
        combine_shards(args)
        return 0
    if not (0 <= args.warmup and math.isfinite(args.total_timeout) and args.total_timeout > 0 and
            (args.request_timeout is None or math.isfinite(args.request_timeout) and args.request_timeout > 0)
            and 0 <= args.max_cer <= 1 and 0 <= args.min_recall <= 1 and
            (args.gpu_hourly_cost is None or math.isfinite(args.gpu_hourly_cost) and args.gpu_hourly_cost >= 0)):
        p.error("invalid warmup, timeout, quality gate or cost")
    return run(args)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (ValueError, OSError, KeyError) as e:
        print(f"resident benchmark: {e}", file=sys.stderr)
        raise SystemExit(2)
