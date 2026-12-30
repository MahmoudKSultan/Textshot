#!/usr/bin/env python3
"""
Reproducible OCR Benchmark Harness for TextShot.
Evaluates CER (Character Error Rate), WER (Word Error Rate), Exact-Match accuracy,
latency (ms), and peak memory across multiple OCR engines & preprocessing pipelines.
"""

import io
import json
import os
import re
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from PIL import Image, ImageFilter, ImageOps, ImageStat

BASE_DIR = Path(__file__).resolve().parent
MANIFEST_PATH = BASE_DIR / "manifest.json"
OUT_JSON = BASE_DIR / "results.json"


def levenshtein(seq1, seq2) -> int:
    n, m = len(seq1), len(seq2)
    if n == 0:
        return m
    if m == 0:
        return n
    prev = list(range(m + 1))
    curr = [0] * (m + 1)
    for i in range(1, n + 1):
        curr[0] = i
        s1i = seq1[i - 1]
        for j in range(1, m + 1):
            cost = 0 if s1i == seq2[j - 1] else 1
            curr[j] = min(prev[j] + 1, curr[j - 1] + 1, prev[j - 1] + cost)
        prev, curr = curr, prev
    return prev[m]


def normalize_whitespace(text: str) -> str:
    return re.sub(r"\s+", " ", text).strip()


def textshot_normalize(text: str) -> str:
    """Replicates TextShot's exact current normalize_text() in ocr_processing.rs."""
    return "\n".join(line.strip() for line in text.splitlines()).strip()


def compute_metrics(gt: str, pred: str) -> dict:
    gt_norm = normalize_whitespace(gt)
    pred_norm = normalize_whitespace(pred)
    char_dist = levenshtein(gt_norm, pred_norm)
    cer = char_dist / max(1, len(gt_norm))

    gt_words = gt_norm.split()
    pred_words = pred_norm.split()
    word_dist = levenshtein(gt_words, pred_words)
    wer = word_dist / max(1, len(gt_words))

    exact_strict = gt.strip() == pred.strip()
    exact_ws = gt_norm == pred_norm
    return {
        "cer": round(cer, 4),
        "wer": round(wer, 4),
        "exact_strict": exact_strict,
        "exact_ws": exact_ws,
        "gt_len": len(gt_norm),
        "pred_len": len(pred_norm),
    }


def is_dark_mode(gray: Image.Image) -> bool:
    """Heuristic: check border/overall median luminance to detect light-on-dark images."""
    stat = ImageStat.Stat(gray)
    return stat.median[0] < 120


def preprocess_none(img: Image.Image) -> Image.Image:
    return img


def preprocess_v1_clean(img: Image.Image) -> Image.Image:
    """2x Lanczos upscale, grayscale, auto-invert dark mode, 16px white padding."""
    gray = ImageOps.grayscale(img)
    if is_dark_mode(gray):
        gray = ImageOps.invert(gray)
    w, h = gray.size
    scale = 3 if min(w, h) < 120 else 2
    up = gray.resize((w * scale, h * scale), Image.Resampling.LANCZOS)
    padded = ImageOps.expand(up, border=20, fill=255)
    return padded


def preprocess_v2_enhanced(img: Image.Image) -> Image.Image:
    """Adaptive 2x-3x upscale, grayscale, auto-invert, autocontrast, subtle unsharp, padding."""
    gray = ImageOps.grayscale(img)
    if is_dark_mode(gray):
        gray = ImageOps.invert(gray)
    # Autocontrast lifts low-contrast text (like #9ca3af on #e5e7eb) without destroying anti-aliasing
    gray = ImageOps.autocontrast(gray, cutoff=1)
    w, h = gray.size
    scale = 3 if h < 130 else 2
    up = gray.resize((w * scale, h * scale), Image.Resampling.LANCZOS)
    sharp = up.filter(ImageFilter.UnsharpMask(radius=1.2, percent=120, threshold=3))
    padded = ImageOps.expand(sharp, border=24, fill=255)
    return padded


def preprocess_v3_otsu(img: Image.Image) -> Image.Image:
    """2x upscale + grayscale + auto-invert + Otsu binarization."""
    gray = ImageOps.grayscale(img)
    if is_dark_mode(gray):
        gray = ImageOps.invert(gray)
    gray = ImageOps.autocontrast(gray, cutoff=1)
    w, h = gray.size
    up = gray.resize((w * 2, h * 2), Image.Resampling.LANCZOS)
    # Compute Otsu threshold
    hist = up.histogram()
    total = sum(hist)
    sum_all = sum(i * h for i, h in enumerate(hist))
    sum_b = 0.0
    w_b = 0
    max_var = 0.0
    thresh = 128
    for t in range(256):
        w_b += hist[t]
        if w_b == 0:
            continue
        w_f = total - w_b
        if w_f == 0:
            break
        sum_b += t * hist[t]
        m_b = sum_b / w_b
        m_f = (sum_all - sum_b) / w_f
        var_between = w_b * w_f * (m_b - m_f) ** 2
        if var_between > max_var:
            max_var = var_between
            thresh = t
    bw = up.point(lambda p: 255 if p > thresh else 0, mode="L")
    return ImageOps.expand(bw, border=20, fill=255)


def run_tesseract(
    image_path: Path,
    *,
    lang: str,
    psm: int = 3,
    dpi: int | None = None,
    tessdata_dir: str | None = None,
    preserve_spaces: bool = False,
) -> tuple[str, float]:
    cmd = ["tesseract", str(image_path), "stdout", "-l", lang, "--psm", str(psm)]
    if dpi is not None:
        cmd.extend(["--dpi", str(dpi)])
    if tessdata_dir:
        cmd.extend(["--tessdata-dir", tessdata_dir])
    if preserve_spaces:
        cmd.extend(["-c", "preserve_interword_spaces=1"])

    t0 = time.perf_counter()
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    elapsed_ms = (time.perf_counter() - t0) * 1000.0
    if proc.returncode != 0:
        return f"[ERROR: {proc.stderr.strip()}]", elapsed_ms
    return proc.stdout, elapsed_ms


def evaluate_config(
    name: str,
    samples: list[dict],
    *,
    preprocess_fn,
    lang_mode: str,  # "quad" | "targeted"
    psm: int = 3,
    dpi: int | None = None,
    tessdata_dir: str | None = None,
    apply_textshot_norm: bool = False,
    preserve_spaces: bool = False,
) -> dict:
    per_sample = []
    with tempfile.TemporaryDirectory(prefix="ts_bench_") as tmpdir:
        tmp = Path(tmpdir)
        for s in samples:
            src_img_path = BASE_DIR / s["file"]
            img = Image.open(src_img_path)
            proc_img = preprocess_fn(img)
            if proc_img is img:
                run_path = src_img_path
            else:
                run_path = tmp / f"{s['id']}.png"
                proc_img.save(run_path, dpi=(dpi or 300, dpi or 300))

            lang = "eng+ara+fra+spa" if lang_mode == "quad" else s["expected_lang"]
            # If tessdata_best only has eng & ara, map accordingly
            if tessdata_dir and lang_mode == "quad":
                lang = "eng+ara"

            raw_out, latency_ms = run_tesseract(
                run_path,
                lang=lang,
                psm=psm,
                dpi=dpi,
                tessdata_dir=tessdata_dir,
                preserve_spaces=preserve_spaces,
            )
            pred = textshot_normalize(raw_out) if apply_textshot_norm else raw_out.strip()
            m = compute_metrics(s["ground_truth"], pred)
            m["id"] = s["id"]
            m["category"] = s["category"]
            m["lang_used"] = lang
            m["latency_ms"] = round(latency_ms, 1)
            m["pred_preview"] = pred[:140].replace("\n", " \\n ")
            per_sample.append(m)

    cers = [r["cer"] for r in per_sample]
    wers = [r["wer"] for r in per_sample]
    lats = [r["latency_ms"] for r in per_sample]
    en_cers = [r["cer"] for r in per_sample if not any(k in r["id"] for k in ("arabic", "rtl"))]
    ar_cers = [r["cer"] for r in per_sample if any(k in r["id"] for k in ("arabic", "rtl"))]

    summary = {
        "config": name,
        "mean_cer": round(statistics.mean(cers), 4),
        "median_cer": round(statistics.median(cers), 4),
        "mean_wer": round(statistics.mean(wers), 4),
        "english_mean_cer": round(statistics.mean(en_cers), 4),
        "arabic_bidi_mean_cer": round(statistics.mean(ar_cers), 4),
        "exact_ws_matches": sum(1 for r in per_sample if r["exact_ws"]),
        "exact_strict_matches": sum(1 for r in per_sample if r["exact_strict"]),
        "total_samples": len(per_sample),
        "mean_latency_ms": round(statistics.mean(lats), 1),
        "median_latency_ms": round(statistics.median(lats), 1),
        "p95_latency_ms": round(sorted(lats)[int(len(lats) * 0.95) - 1], 1),
        "samples": per_sample,
    }
    return summary


def main() -> None:
    with open(MANIFEST_PATH, encoding="utf-8") as f:
        samples = json.load(f)

    tessdata_best_dir = os.environ.get("TESSDATA_BEST_DIR")

    configs = [
        ("1_baseline_current_quad_raw", dict(preprocess_fn=preprocess_none, lang_mode="quad", psm=3, dpi=None, apply_textshot_norm=True)),
        ("2_targeted_lang_raw", dict(preprocess_fn=preprocess_none, lang_mode="targeted", psm=3, dpi=None, apply_textshot_norm=False)),
        ("3_quad_preproc_v1_dpi300", dict(preprocess_fn=preprocess_v1_clean, lang_mode="quad", psm=3, dpi=300)),
        ("4_targeted_preproc_v1_dpi300", dict(preprocess_fn=preprocess_v1_clean, lang_mode="targeted", psm=3, dpi=300)),
        ("5_targeted_preproc_v2_enhanced_psm6", dict(preprocess_fn=preprocess_v2_enhanced, lang_mode="targeted", psm=6, dpi=300, preserve_spaces=True)),
        ("6_targeted_preproc_v3_otsu_psm6", dict(preprocess_fn=preprocess_v3_otsu, lang_mode="targeted", psm=6, dpi=300)),
    ]

    if tessdata_best_dir and Path(tessdata_best_dir).is_dir():
        configs.append(
            ("7_tessdata_best_targeted_preproc_v2_psm6", dict(preprocess_fn=preprocess_v2_enhanced, lang_mode="targeted", psm=6, dpi=300, tessdata_dir=tessdata_best_dir, preserve_spaces=True))
        )
        configs.append(
            ("8_tessdata_best_eng_ara_preproc_v2_psm6", dict(preprocess_fn=preprocess_v2_enhanced, lang_mode="quad", psm=6, dpi=300, tessdata_dir=tessdata_best_dir, preserve_spaces=True))
        )

    all_results = []
    print(f"{'Configuration':<42} | {'CER':>6} | {'WER':>6} | {'EN CER':>6} | {'AR CER':>6} | {'Exact':>5} | {'Lat(ms)':>7}")
    print("-" * 98)
    for name, kwargs in configs:
        res = evaluate_config(name, samples, **kwargs)
        all_results.append(res)
        print(
            f"{name:<42} | {res['mean_cer']*100:5.2f}% | {res['mean_wer']*100:5.2f}% | "
            f"{res['english_mean_cer']*100:5.2f}% | {res['arabic_bidi_mean_cer']*100:5.2f}% | "
            f"{res['exact_ws_matches']:>2}/{res['total_samples']:<2} | {res['mean_latency_ms']:7.1f}"
        )

    with open(OUT_JSON, "w", encoding="utf-8") as f:
        json.dump(all_results, f, ensure_ascii=False, indent=2)
    print(f"\nSaved detailed benchmark results to {OUT_JSON}")


if __name__ == "__main__":
    main()
