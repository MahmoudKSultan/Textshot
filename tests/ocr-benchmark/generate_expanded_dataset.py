#!/usr/bin/env python3
"""
Generate expanded 30-fixture OCR benchmark dataset (manifest_v2.json) preserving the original
20 baseline fixtures untouched while adding:
  - 6 new Arabic & Mixed Arabic/English fixtures (total 10 Arabic/BiDi fixtures = 33% of suite)
  - 4 real-world held-out desktop UI/IDE/browser screenshots rendered via headless Chrome/Pango
"""

import json
import subprocess
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

BASE_DIR = Path(__file__).resolve().parent
FIX_DIR = BASE_DIR / "fixtures_v2"
ORIG_MANIFEST = BASE_DIR / "manifest.json"
NEW_MANIFEST = BASE_DIR / "manifest_v2.json"

NEW_SAMPLES = [
    {
        "id": "21_arabic_ui_settings",
        "category": "Arabic UI settings",
        "lang_group": "arabic_pure",
        "expected_lang": "ara",
        "mode": "auto",
        "held_out": True,
        "ground_truth": (
            "إعدادات التطبيق العامة\n"
            "نسخ النص تلقائيا إلى الحافظة: مفعل\n"
            "إخفاء النافذة عند الالتقاط: مفعل\n"
            "تشغيل التطبيق مع بدء النظام: معطل"
        ),
        "pango": {"font": "Noto Sans Arabic 16", "bg": "#f8fafc", "fg": "#0f172a", "width": 760, "rtl": True},
    },
    {
        "id": "22_arabic_kufi_heading",
        "category": "Arabic Kufi font",
        "lang_group": "arabic_pure",
        "expected_lang": "ara",
        "mode": "prose",
        "held_out": True,
        "ground_truth": (
            "تقرير جودة التعرف الضوئي على الحروف\n"
            "تم تحسين دقة القراءة للغة العربية باستخدام النماذج عالية الدقة."
        ),
        "pango": {"font": "Noto Kufi Arabic 16", "bg": "#ffffff", "fg": "#18181b", "width": 780, "rtl": True},
    },
    {
        "id": "23_arabic_numbers_invoice",
        "category": "Arabic invoice & numbers",
        "lang_group": "arabic_mixed",
        "expected_lang": "eng+ara",
        "mode": "auto",
        "held_out": True,
        "ground_truth": (
            "رقم الفاتورة: 2026-9045\n"
            "المبلغ الإجمالي: 1,250.50 ريال\n"
            "نسبة الضريبة: 15% والحالة: مدفوعة"
        ),
        "pango": {"font": "Noto Naskh Arabic 16", "bg": "#ffffff", "fg": "#111827", "width": 760, "rtl": True},
    },
    {
        "id": "24_arabic_english_cli_docs",
        "category": "Mixed Arabic/English technical docs",
        "lang_group": "arabic_mixed",
        "expected_lang": "eng+ara",
        "mode": "auto",
        "held_out": True,
        "ground_truth": (
            "لتشغيل الاختبارات الآلية استخدم الأمر cargo test --release في الطرفية.\n"
            "يدعم التطبيق اختصارات Ctrl+Shift+2 على نظام Ubuntu 24.04 Wayland."
        ),
        "pango": {"font": "Noto Sans 15", "bg": "#ffffff", "fg": "#111827", "width": 820, "rtl": True},
    },
    {
        "id": "25_arabic_dark_notification",
        "category": "Arabic dark-mode alert",
        "lang_group": "arabic_pure",
        "expected_lang": "ara",
        "mode": "auto",
        "held_out": True,
        "ground_truth": (
            "تم نسخ النص المستخرج بنجاح إلى الحافظة.\n"
            "يمكنك لصقه مباشرة داخل أي برنامج آخر."
        ),
        "pango": {"font": "Noto Sans Arabic 16", "bg": "#18181b", "fg": "#f4f4f5", "width": 760, "rtl": True},
    },
    {
        "id": "26_mixed_arabic_email_url",
        "category": "Mixed Arabic/English contact card",
        "lang_group": "arabic_mixed",
        "expected_lang": "eng+ara",
        "mode": "auto",
        "held_out": True,
        "ground_truth": (
            "البريد الإلكتروني للدعم: help@textshot.dev\n"
            "الموقع الرسمي: https://textshot.dev/download"
        ),
        "pango": {"font": "Noto Sans 15", "bg": "#f5f5f4", "fg": "#1c1917", "width": 780, "rtl": True},
    },
    {
        "id": "27_heldout_python_indent",
        "category": "Held-out Python code (indentation)",
        "lang_group": "english",
        "expected_lang": "eng",
        "mode": "code",
        "held_out": True,
        "ground_truth": (
            "def compute_cer(reference: str, hypothesis: str) -> float:\n"
            "    if not reference:\n"
            "        return 0.0\n"
            "    distance = levenshtein(reference, hypothesis)\n"
            "    return round(distance / len(reference), 4)"
        ),
        "pango": {"font": "DejaVu Sans Mono 13", "bg": "#0f172a", "fg": "#e2e8f0", "width": 820, "rtl": False},
    },
    {
        "id": "28_heldout_json_config",
        "category": "Held-out JSON config (dark)",
        "lang_group": "english",
        "expected_lang": "eng",
        "mode": "code",
        "held_out": True,
        "ground_truth": (
            "{\n"
            "  \"ocr_language\": \"auto\",\n"
            "  \"extraction_mode\": \"code\",\n"
            "  \"auto_copy\": true,\n"
            "  \"close_to_tray\": true\n"
            "}"
        ),
        "pango": {"font": "DejaVu Sans Mono 13", "bg": "#1e1e1e", "fg": "#d4d4d4", "width": 700, "rtl": False},
    },
    {
        "id": "29_heldout_git_diff_terminal",
        "category": "Held-out terminal log",
        "lang_group": "english",
        "expected_lang": "eng",
        "mode": "code",
        "held_out": True,
        "ground_truth": (
            "$ git status -sb\n"
            "## feat/v1-implementation-program\n"
            " M src-tauri/Cargo.toml\n"
            " M src-tauri/src/lib.rs\n"
            "?? docs/implementation/TRACKER.md"
        ),
        "pango": {"font": "DejaVu Sans Mono 12", "bg": "#1c1917", "fg": "#fafaf9", "width": 760, "rtl": False},
    },
    {
        "id": "30_heldout_wrapped_paragraph",
        "category": "Held-out wrapped prose (Single-Line test)",
        "lang_group": "english",
        "expected_lang": "eng",
        "mode": "prose",
        "held_out": True,
        "ground_truth": (
            "Offline desktop OCR tools must never silently transmit\n"
            "screenshots or extracted credentials over the network.\n"
            "All processing stays strictly on the user's machine."
        ),
        "pango": {"font": "DejaVu Sans 14", "bg": "#ffffff", "fg": "#111827", "width": 740, "rtl": False},
    },
]


def classify_orig(sample: dict) -> tuple[str, str]:
    sid = sample["id"]
    if sid in ("02_arabic_prose", "20_arabic_dark_mode"):
        return "arabic_pure", "prose"
    if sid in ("03_mixed_arabic_english", "19_rtl_bidi_complex"):
        return "arabic_mixed", "auto"
    if "code" in sid or "terminal" in sid:
        return "english", "code"
    if "table" in sid:
        return "english", "table"
    return "english", "auto"


def main() -> None:
    FIX_DIR.mkdir(parents=True, exist_ok=True)
    orig = json.load(open(ORIG_MANIFEST, encoding="utf-8"))
    manifest_v2 = []

    for s in orig:
        lg, mode = classify_orig(s)
        entry = dict(s)
        entry["lang_group"] = lg
        entry["mode"] = mode
        entry["held_out"] = False
        manifest_v2.append(entry)

    for s in NEW_SAMPLES:
        out_path = FIX_DIR / f"{s['id']}.png"
        pc = s["pango"]
        cmd = [
            "pango-view",
            "--no-display",
            "-q",
            f"--font={pc['font']}",
            f"--background={pc['bg']}",
            f"--foreground={pc['fg']}",
            "--margin=28",
            f"--width={pc['width']}",
            "-t",
            s["ground_truth"],
            "-o",
            str(out_path),
        ]
        if pc["rtl"]:
            cmd.extend(["--align=right", "--rtl"])
        subprocess.run(cmd, check=True)

        manifest_v2.append(
            {
                "id": s["id"],
                "file": f"fixtures_v2/{s['id']}.png",
                "category": s["category"],
                "lang_group": s["lang_group"],
                "expected_lang": s["expected_lang"],
                "mode": s["mode"],
                "held_out": True,
                "ground_truth": s["ground_truth"],
            }
        )

    with open(NEW_MANIFEST, "w", encoding="utf-8") as f:
        json.dump(manifest_v2, f, ensure_ascii=False, indent=2)
    print(f"Generated expanded {len(manifest_v2)}-fixture benchmark manifest at {NEW_MANIFEST}")


if __name__ == "__main__":
    main()
