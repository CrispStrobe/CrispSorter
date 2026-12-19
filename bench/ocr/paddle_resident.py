"""Contract checks for the explicit local Paddle document worker, separate from scalar engine selection."""
from __future__ import annotations

import json
import math
from pathlib import Path
import re

import runner

ENGINE = "paddleocr-vl-1.8"
# Matches the pinned F32 runtime layout and published F16 recognizer, respectively.
MODEL_SHA256 = {
    "layout": "b71687e9f7a8581855e06a306c2748cf310f7e8a0e6ef8e77087c96c139ac841",
    "recognizer": "fc6093699582feb01ee68851e8710a5ebc29423fe781fe50011fac70e38671b3",
}
CHECKPOINT = "f81de9c1db9fa5efcc0e7b330ae139303293706c071bbaeea2b0e8cd21c66b61"
LIMITS = {"slots": 16, "threads": 256, "max_tokens": 8192}
RECTIFY_GATE = "CRISPEMBED_PADDLE_RECTIFY"
# These are the shared-graph operation classes recorded by the native
# document parser. Keep in sync with CrispEmbed/tools/paddle_batch_validate.py.
PHASES = {"vision": ("projection", "attention"), "prefill": ("projection", "attention", "kv"),
          "decode": ("projection", "attention", "kv")}
GPU_POLICY = "crispembed_paddle_placement_v1"
SOFTWARE = ("llvmpipe", "lavapipe", "swiftshader", "softpipe", "swrast", "software rasterizer",
            "microsoft basic render driver")
ENV_CONTROLS = (
    "CRISPEMBED_PADDLE_ADMISSION", "CRISPEMBED_PADDLE_ACTIVE_BYTES",
    "CRISPEMBED_PADDLE_ACTIVE_PIXELS", "CRISPEMBED_PADDLE_ACTIVE_TOKENS",
    "CRISPEMBED_PADDLEOCR_STD_PROMPT", "CRISPEMBED_PADDLEOCR_VL_EXACT_OPS",
    "CRISPEMBED_PADDLEOCR_VL_INTERP_POS", "CRISPEMBED_PADDLEOCR_VL_MMAP",
    "CRISPEMBED_PADDLEOCR_VL_PREPROC", "CRISPEMBED_PADDLEOCR_VL_REUSE_DECODE_GRAPH",
    "CRISPEMBED_PADDLEOCR_VL_TEMPLATE_V15",
)


def require(condition, reason):
    if not condition:
        raise ValueError(f"Paddle document worker: {reason}")


def digest(value):
    return isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value) is not None


def unique_object(items):
    result = dict(items)
    require(len(items) == len(result), "duplicate profile field")
    return result


def prepare(args):
    """Validate all inputs and freeze the exact profile before starting the timer."""
    require(args.paddle_profile, "--paddle-profile is required")
    require(not (args.ocr_arg or args.allow_download or args.model_cache or args.model_file),
            "only the offline profile selects arguments, library and models")
    path = Path(args.paddle_profile).resolve(strict=True)
    require(path.is_file() and path.stat().st_size <= 65536, "expected a local profile of at most 64 KiB")
    raw = path.read_bytes()
    data = json.loads(raw.decode("utf-8"), object_pairs_hook=unique_object)
    require(isinstance(data, dict) and data.get("schema") == "crispsorter.paddle.v1" and
            set(data) - {"rectify"} == {"schema", "library", "library_sha256", *MODEL_SHA256, *LIMITS},
            "unexpected profile schema")
    require(type(data.get("rectify", False)) is bool, "rectify must be a boolean")
    require(digest(data["library_sha256"]), "missing library SHA-256")
    for field, upper in LIMITS.items():
        require(type(data[field]) is int and 1 <= data[field] <= upper, f"invalid {field}")
    receipts = []
    for field, expected in {"library": data["library_sha256"], **MODEL_SHA256}.items():
        require(isinstance(data[field], str) and Path(data[field]).is_absolute(), f"expected absolute {field} path")
        artifact = Path(data[field])
        require(artifact.is_file() and artifact.stat().st_size > 0 and runner.sha256_file(artifact) == expected,
                f"{field} file or SHA-256 mismatch")
        receipts.append(dict(role=field, name=artifact.name, bytes=artifact.stat().st_size, sha256=expected))
    engine = dict(id=ENGINE, engine=ENGINE, profile_sha256=runner.sha256_bytes(raw), library_sha256=data["library_sha256"],
                  **{field: data[field] for field in LIMITS}, timeout_s={"cpu": 600, "gpu": 180},
                  env={"CRISPEMBED_PADDLE_BATCH": "1", "CRISPEMBED_PP_DOCLAYOUT_V4": "1",
                       "QWEN2VL_OCR_FORCE_CPU": "1" if args.device == "cpu" else "0"})
    if data.get("rectify", False):
        engine["rectify"] = True
        engine["env"][RECTIFY_GATE] = "1"
    return engine, receipts, str(path)


def check_session(session):
    """Recheck the recorded pins without reopening local model paths during offline scoring."""
    engine = session["engine"]
    require(engine.get("engine") == ENGINE and digest(engine.get("profile_sha256")) and digest(engine.get("library_sha256"))
            and all(type(engine.get(k)) is int and 1 <= engine[k] <= limit for k, limit in LIMITS.items()),
            "incomplete recorded profile")
    receipts = session.get("model_file_receipts")
    require(isinstance(receipts, list) and len(receipts) == 3
            and all(isinstance(r, dict) and isinstance(r.get("role"), str) and integer(r.get("bytes"), 1) for r in receipts)
            and {r.get("role"): r.get("sha256") for r in receipts} == {"library": engine["library_sha256"], **MODEL_SHA256},
            "missing or mismatched profile artifacts")
    require(session.get("profile_mode") == "explicit-pinned-paddle" and session.get("allow_download") is False,
            "offline profile required")
    rectify = engine.get("rectify", False)
    require(type(rectify) is bool and all(
        settings.get(RECTIFY_GATE) == ("1" if rectify else None)
        for settings in (engine.get("env", {}), session.get("environment", {}))
    ), "inconsistent page correction policy")


def integer(value, low=0):
    return type(value) is int and value >= low


def finite(value):
    return type(value) is int or (type(value) is float and math.isfinite(value))


def vector(value, n):
    return isinstance(value, list) and len(value) == n and all(finite(x) and abs(x) < 1e100 for x in value)


def validate_correction(d, rectify):
    """Keep opt-in page correction distinct from the original projective-quad crops."""
    turns = d.get("clockwise_quarter_turns", 0)
    require(integer(turns) and turns < 4, "invalid page rotation")
    if not rectify:
        require(d.get("crop_method") == "clipped_projective_quad"
                and "page_correction" not in d and "page_homography" not in d, "unexpected page correction")
        return
    require(d.get("crop_method") == "paddlex_page" and "clockwise_quarter_turns" in d
            and vector(d.get("warp_params"), 5) and "page_homography" in d, "missing page correction telemetry")
    angle, confidence, shear, kx, ky = d["warp_params"]
    w, h = d["width"], d["height"]
    confident = confidence >= .9 and abs(angle) <= 180
    q = round(angle / 90) if confident else 0
    tilt = math.degrees(math.atan(max(abs(kx)*h/w, abs(ky)*w/h) / 2))
    fine = confident and max(abs(angle - 90*q), abs(shear), tilt) >= 2
    if max(abs(kx), abs(ky)) > 1.5:
        kx = ky = 0
    if fine and any((angle, shear, kx, ky)):
        matrix = d["page_homography"]
        require(d.get("page_correction") == "homography" and turns == 0 and vector(matrix, 9),
                "missing page homography")
        # Test all four page boundaries against the measured warp. Identity
        # would pass a centre-only check even for a strongly tilted page.
        ow, oh = (h, w) if q % 2 else (w, h)
        c, s, t = math.cos(math.radians(angle)), math.sin(math.radians(angle)), math.tan(math.radians(shear))
        limit = max(1., (abs(kx) + abs(ky)) / 1.7)
        for x, y in ((0, 0), (w, 0), (w, h), (0, h)):
            u, v = x / w - .5, y / h - .5
            z = 1 + (kx*u + ky*v) / limit
            dy = (s*u + c*v) / z
            dx = (c*u - s*v) / z + t*dy
            check_mapping(matrix, x, y, (ow*(.5 + dx), oh*(.5 + dy)))
    else:
        require(d.get("page_correction") == ("quarter_turn" if q % 4 else "plain")
                and turns == q % 4 and d["page_homography"] is None, "inconsistent page correction")


def check_mapping(m, x, y, target):
    scale = m[6]*x + m[7]*y + m[8]
    require(scale > 1e-10, "invalid correction transform")
    point = ((m[0]*x + m[1]*y + m[2])/scale, (m[3]*x + m[4]*y + m[5])/scale)
    require(math.dist(point, target) < .02, "inconsistent correction transform")


def validate_crop(d, block, rectify):
    if not rectify:
        require("crop_matrix" not in block, "unexpected crop transform")
        return
    points = block.get("crop_quad")
    w, h = block.get("crop_width"), block.get("crop_height")
    require("crop_matrix" in block and vector(points, 8) and integer(w, 1) and integer(h, 1)
            and max(w, h) <= 32768 and w*h <= 64000000, "missing corrected crop geometry")
    matrix = block["crop_matrix"]
    if matrix is None:
        # Small projected regions may fall back to an unrotated slice.
        require(d["page_correction"] != "quarter_turn" and
                points == [v + offset for v, offset in zip(points[:2]*4, (0, 0, w-1, 0, w-1, h-1, 0, h-1))],
                "missing corrected crop transform")
        return
    require(d["page_correction"] != "plain" and vector(matrix, 9), "invalid corrected crop matrix")
    for i, target in enumerate(((0, 0), (w-1, 0), (w-1, h-1), (0, h-1))):
        check_mapping(matrix, points[2*i], points[2*i+1], target)


def validate_placement(d, device):
    """Require every observed shared operation class to use the requested device."""
    backend = d.get("backend")
    require(isinstance(backend, str) and backend.strip().lower() not in ("", "unknown"), "missing backend")
    gpu = device == "gpu"
    if not gpu:
        require(device == "cpu" and backend.strip().lower() == "cpu" and not d["gpu_projection_steps"],
                "unexpected CPU backend")
        if "placement" not in d:
            return  # Historical CPU receipts predate per-phase instrumentation.
    placement = d.get("placement")
    name = d.get("device_description")
    require(isinstance(placement, dict) and isinstance(name, str) and name.strip(), "missing placement or device identity")
    if gpu:
        require(not backend.strip().lower().startswith("cpu") and name.strip().lower() != "unknown"
                and not any(driver in name.lower() for driver in SOFTWARE), "expected hardware GPU")
    for phase, kinds in PHASES.items():
        total = placement.get(f"shared_{phase}_steps")
        require(integer(total), f"invalid shared {phase} steps")
        if phase == "decode":
            require(total == d["shared_steps"] and (total > 0 or not gpu), "missing or inconsistent shared decode")
        if phase == "prefill":
            # Heterogeneous crop shapes can share decode without packing prefill.
            width = d.get("peak_prefill_width")
            require(integer(width) and width <= d["slots"] and (total > 0) == (width >= 2),
                    "inconsistent packed prefill")
        for kind in kinds:
            value = placement.get(f"gpu_{phase}_{kind}_steps")
            require(integer(value) and value == (total if gpu else 0), f"missing or partial {phase} {kind} placement")
    require(placement["shared_vision_steps"] >= placement["shared_prefill_steps"]
            and placement["gpu_decode_projection_steps"] == d["gpu_projection_steps"], "inconsistent placement totals")


def validate(row, page, engine, device):
    """Reject claimed successes missing per-image evidence, including on retry and review."""
    require(row.get("ok") is True and row.get("truncated") is False and row.get("finish_reason") == "stop",
            "expected complete stop")
    require(digest(engine.get("profile_sha256")) and row.get("profile_sha256") == engine["profile_sha256"]
            and row.get("source_sha256") == page["sha256"], "profile or input hash mismatch")
    d = row.get("document")
    require(isinstance(d, dict) and d.get("schema") == "crispembed.paddle_document.v1"
            and d.get("layout") == "PP-DocLayoutV4" and d.get("recognizer") == "PaddleOCR-VL-1.8"
            and d.get("source_safetensors_sha256") == CHECKPOINT and digest(d.get("rgb_sha256")),
            "missing or mismatched native document")
    require(d.get("complete") is True and d.get("coordinates") == "original_page_pixels" and
            all(integer(d.get(k), 2) and d[k] <= 32768 for k in ("width", "height")) and
            d["width"] * d["height"] <= 64000000 and
            all(integer(d.get(k)) and d[k] == 0 for k in ("truncated_blocks", "incomplete_blocks")) and
            all(integer(d.get(k), 1) and d[k] == engine.get(k) for k in ("slots", "max_tokens")),
            "incomplete document or mismatched decoder configuration")
    blocks = d.get("blocks")
    require(isinstance(blocks, list) and 1 <= len(blocks) <= 300, "missing or oversized block array")
    rectify = engine.get("rectify", False)
    validate_correction(d, rectify)
    texts, ranks, pairs = [], {}, set()
    for i, block in enumerate(blocks):
        require(isinstance(block, dict) and integer(block.get("block_id")) and block["block_id"] == i and
                block.get("complete") is True and block.get("warnings") == [], "unordered or incomplete block")
        quad = block.get("quad")
        require(isinstance(quad, list) and len(quad) == 8 and all(map(finite, quad)), "missing block geometry")
        query, label = block.get("query"), block.get("label")
        require(integer(query) and query < 300 and isinstance(label, str) and label.strip() and
                (query, label) not in pairs and integer(block.get("rank")) and
                block["rank"] == ranks.setdefault(query, len(ranks)) == len(ranks) - 1, "invalid reading order")
        pairs.add((query, label))
        task = block.get("task")
        if task == "image":
            require(block.get("status") == "layout_only" and "text" not in block, "invalid image block")
            continue
        validate_crop(d, block, rectify)
        tokens = block.get("token_ids")
        require(task in ("ocr", "formula", "table", "chart", "seal") and block.get("status") == "eos"
                and block.get("terminal_token") == 2 and isinstance(tokens, list) and 1 <= len(tokens) <= d["max_tokens"]
                and all(map(integer, tokens)) and tokens[-1] == 2 and 2 not in tokens[:-1], "invalid region EOS")
        require(isinstance(block.get("text"), str) and block["text"].strip(), "missing text")
        require(finite(block.get("mean_confidence")) and 0 <= block["mean_confidence"] <= 1, "invalid confidence")
        if task == "table":
            require(isinstance(block.get("table_html"), str) and block["table_html"].strip(), "missing table HTML")
        texts.append(block["text"])
    require(texts and integer(d.get("layout_only_blocks")) and d["layout_only_blocks"] == len(blocks) - len(texts)
            and row.get("text") == "\n".join(texts) and isinstance(row.get("markdown"), str) and row["markdown"].strip(),
            "missing or inconsistent ordered text or Markdown")
    require(all(integer(d.get(k)) for k in ("gpu_projection_steps", "shared_steps", "decode_steps", "peak_width"))
            and d["gpu_projection_steps"] <= d["shared_steps"] <= d["decode_steps"]
            and d["peak_width"] <= min(len(texts), d["slots"])
            and (d["shared_steps"] > 0) == (d["peak_width"] >= 2), "inconsistent decoder counters")
    validate_placement(d, device)
