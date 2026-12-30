#!/usr/bin/env python3
"""
Generate a reproducible, deterministic OCR benchmark dataset for TextShot.
Uses Pillow with libraqm (HarfBuzz + FriBidi + FreeType) for accurate Latin, Arabic,
and mixed RTL/LTR text rendering, plus post-effects (blur, low-resolution scaling).
"""

import json
import subprocess
import textwrap
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

OUT_DIR = Path(__file__).resolve().parent / "fixtures"

FONTS = {
    "sans": "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "sans_bold": "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "mono": "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "serif": "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
    "serif_bold": "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
    "arabic_naskh": "/usr/share/fonts/truetype/noto/NotoNaskhArabic-Regular.ttf",
    "arabic_sans": "/usr/share/fonts/truetype/noto/NotoSansArabic-Regular.ttf",
}


def wrap_text_for_width(text: str, font: ImageFont.FreeTypeFont, max_w: int) -> list[str]:
    lines: list[str] = []
    for para in text.split("\n"):
        if not para:
            lines.append("")
            continue
        # Preserve leading indentation for code/tables
        leading_spaces = len(para) - len(para.lstrip(" "))
        if font.getlength(para) <= max_w:
            lines.append(para)
            continue
        words = para.lstrip(" ").split(" ")
        prefix = " " * leading_spaces
        cur = prefix + words[0]
        for w in words[1:]:
            test = cur + " " + w
            if font.getlength(test) <= max_w:
                cur = test
            else:
                lines.append(cur)
                cur = prefix + w
        lines.append(cur)
    return lines


def render_card(
    text: str,
    out_path: Path,
    *,
    width: int = 800,
    padding: int = 28,
    bg_hex: str = "#ffffff",
    fg_hex: str = "#111827",
    font_key: str = "sans",
    font_size: int = 18,
    rtl: bool = False,
    line_spacing: float = 1.45,
    extra_banners: list[tuple[str, str, str]] | None = None,
    rich_lines: list[tuple[str, str]] | None = None,
) -> None:
    font = ImageFont.truetype(FONTS[font_key], font_size)

    if extra_banners:
        banner_h = 72
        gap = 14
        total_h = padding * 2 + len(extra_banners) * banner_h + (len(extra_banners) - 1) * gap
        img = Image.new("RGB", (width, total_h), bg_hex)
        draw = ImageDraw.Draw(img)
        y = padding
        for b_bg, b_fg, b_text in extra_banners:
            draw.rounded_rectangle(
                [padding, y, width - padding, y + banner_h], radius=8, fill=b_bg
            )
            bbox = draw.textbbox((0, 0), b_text, font=font)
            th = bbox[3] - bbox[1]
            draw.text((padding + 18, y + (banner_h - th) / 2 - bbox[1]), b_text, fill=b_fg, font=font)
            y += banner_h + gap
        img.save(out_path)
        return

    if rich_lines:
        line_h = int(font_size * line_spacing)
        total_h = padding * 2 + len(rich_lines) * line_h + 12
        img = Image.new("RGB", (width, total_h), bg_hex)
        draw = ImageDraw.Draw(img)
        y = padding
        for fk, line_text in rich_lines:
            f = ImageFont.truetype(FONTS[fk], font_size + (4 if "bold" in fk else 0))
            draw.text((padding, y), line_text, fill=fg_hex, font=f)
            y += line_h + (6 if "bold" in fk else 0)
        img.save(out_path)
        return

    lines = wrap_text_for_width(text, font, width - 2 * padding)
    line_h = int(font_size * line_spacing)
    height = max(110, padding * 2 + len(lines) * line_h + 8)
    img = Image.new("RGB", (width, height), bg_hex)
    draw = ImageDraw.Draw(img)

    y = padding
    for line in lines:
        if rtl:
            # Right-align Arabic/RTL lines with HarfBuzz + FriBidi direction="rtl"
            bbox = draw.textbbox((0, 0), line, font=font, direction="rtl")
            tw = bbox[2] - bbox[0]
            draw.text((width - padding - tw, y), line, fill=fg_hex, font=font, direction="rtl")
        else:
            draw.text((padding, y), line, fill=fg_hex, font=font)
        y += line_h

    img.save(out_path)


SAMPLES = [
    {
        "id": "01_english_prose",
        "category": "English text",
        "expected_lang": "eng",
        "ground_truth": (
            "TextShot captures any selected region of your screen, extracts the text "
            "using offline optical character recognition, and copies the result directly "
            "to your system clipboard without interrupting your workflow."
        ),
        "render": {"width": 760, "bg_hex": "#ffffff", "fg_hex": "#111827", "font_key": "sans", "font_size": 18},
    },
    {
        "id": "02_arabic_prose",
        "category": "Arabic text",
        "expected_lang": "ara",
        "ground_truth": (
            "يتيح تطبيق التقاط النصوص استخراج الكتابة العربية بدقة عالية من أي منطقة على الشاشة\n"
            "ونسخها تلقائيا إلى الحافظة دون الحاجة إلى الاتصال بالإنترنت."
        ),
        "render": {
            "width": 820,
            "bg_hex": "#ffffff",
            "fg_hex": "#111827",
            "font_key": "arabic_naskh",
            "font_size": 22,
            "rtl": True,
            "line_spacing": 1.8,
        },
    },
    {
        "id": "03_mixed_arabic_english",
        "category": "Mixed Arabic and English",
        "expected_lang": "eng+ara",
        "ground_truth": (
            "مشروع TextShot يدعم نظام Linux و Windows و macOS.\n"
            "الإصدار الحالي هو v0.1.3 ويستخدم محرك Tesseract OCR."
        ),
        "render": {
            "use_pango": True,
            "width": 760,
            "bg_hex": "#ffffff",
            "fg_hex": "#111827",
            "pango_font": "Noto Sans 16",
            "rtl": True,
        },
    },
    {
        "id": "04_programming_code_light",
        "category": "Programming code (light)",
        "expected_lang": "eng",
        "ground_truth": (
            "pub fn normalize_text(input: &str) -> String {\n"
            "    let mut lines: Vec<&str> = Vec::new();\n"
            "    for line in input.lines() {\n"
            "        if !line.trim().is_empty() {\n"
            "            lines.push(line.trim_end());\n"
            "        }\n"
            "    }\n"
            "    lines.join(\"\\n\")\n"
            "}"
        ),
        "render": {"width": 760, "bg_hex": "#fafafa", "fg_hex": "#1e293b", "font_key": "mono", "font_size": 16},
    },
    {
        "id": "05_programming_code_dark",
        "category": "Programming code (dark)",
        "expected_lang": "eng",
        "ground_truth": (
            "async function captureRegion(lang: string): Promise<OcrResult> {\n"
            "  const res = await invoke<OcrResult>(\"capture_screen\", { lang });\n"
            "  if (res.confidence < 70 || res.text.length === 0) {\n"
            "    throw new Error(`Low confidence: ${res.confidence}%`);\n"
            "  }\n"
            "  return res;\n"
            "}"
        ),
        "render": {"width": 840, "bg_hex": "#1e1e1e", "fg_hex": "#d4d4d4", "font_key": "mono", "font_size": 16},
    },
    {
        "id": "06_terminal_output",
        "category": "Terminal output",
        "expected_lang": "eng",
        "ground_truth": (
            "$ cargo test --release\n"
            "   Compiling textshot v0.1.3 (/home/user/projects/textshot/src-tauri)\n"
            "    Finished `release` profile [optimized] target(s) in 14.28s\n"
            "     Running unittests src/lib.rs\n"
            "test result: ok. 24 passed; 0 failed; 0 ignored; 0 measured"
        ),
        "render": {"width": 860, "bg_hex": "#300a24", "fg_hex": "#eeeeec", "font_key": "mono", "font_size": 15},
    },
    {
        "id": "07_numbers_math",
        "category": "Numbers and mathematical symbols",
        "expected_lang": "eng",
        "ground_truth": (
            "Invoice #2026-08491 | Total: $1,429.75 (Tax: 14.5%)\n"
            "Formula: f(x) = 3x^2 - 5x + 12 >= 0\n"
            "Metrics: CER = 0.023, WER = 0.041, Latency = 185ms +/- 12ms\n"
            "Range: [0.00, 100.00] != NaN | Ratio: 16:9 (2560x1440)"
        ),
        "render": {"width": 820, "bg_hex": "#ffffff", "fg_hex": "#111827", "font_key": "sans", "font_size": 17},
    },
    {
        "id": "08_urls_emails",
        "category": "URLs and email addresses",
        "expected_lang": "eng",
        "ground_truth": (
            "Repository: https://github.com/MahmoudKSultan/textshot/releases/tag/v0.1.3\n"
            "API Endpoint: https://api.example-service.dev:8443/v2/ocr?lang=eng&mode=fast\n"
            "Contact: support_team+ocr@textshot-app.org\n"
            "Token ID: 9f84c2a1-7e3b-4d09-b612-8a4f0e12d3c5"
        ),
        "render": {"width": 900, "bg_hex": "#ffffff", "fg_hex": "#0f172a", "font_key": "mono", "font_size": 15},
    },
    {
        "id": "09_table_structured",
        "category": "Tables and structured text",
        "expected_lang": "eng",
        "ground_truth": (
            "Engine          Platform        Size      Latency   Accuracy\n"
            "Tesseract 5     Cross-platform  19 MB     420 ms    89.4%\n"
            "RapidOCR ONNX   Cross-platform  24 MB     180 ms    96.8%\n"
            "Apple Vision    macOS           0 MB      95 ms     98.2%\n"
            "Windows OCR     Windows 10/11   0 MB      110 ms    95.6%"
        ),
        "render": {"width": 840, "bg_hex": "#ffffff", "fg_hex": "#1f2937", "font_key": "mono", "font_size": 16},
    },
    {
        "id": "10_small_font",
        "category": "Small fonts (10px)",
        "expected_lang": "eng",
        "ground_truth": (
            "Status: Ready | Scale: 1.0x | Shortcut: Ctrl+Shift+2 | Clipboard: Synced\n"
            "Warning: Low resolution text below 10px requires 2x-3x upscaling before OCR."
        ),
        "render": {"width": 660, "bg_hex": "#ffffff", "fg_hex": "#1f2937", "font_key": "sans", "font_size": 10},
    },
    {
        "id": "11_low_resolution",
        "category": "Low-resolution image",
        "expected_lang": "eng",
        "ground_truth": (
            "Low resolution screenshots often occur on remote desktops,\n"
            "video calls, or compressed documentation images."
        ),
        "render": {"width": 660, "bg_hex": "#ffffff", "fg_hex": "#111827", "font_key": "sans", "font_size": 15},
        "postprocess": "low_res",
    },
    {
        "id": "12_blurry_screenshot",
        "category": "Blurry screenshot",
        "expected_lang": "eng",
        "ground_truth": (
            "Fractional display scaling or video compression can introduce\n"
            "Gaussian blur that degrades character edges during recognition."
        ),
        "render": {"width": 740, "bg_hex": "#ffffff", "fg_hex": "#111827", "font_key": "sans", "font_size": 17},
        "postprocess": "blur",
    },
    {
        "id": "13_dark_mode_ui",
        "category": "Dark-mode interface",
        "expected_lang": "eng",
        "ground_truth": (
            "Global Keyboard Shortcuts\n"
            "Press Ctrl+Shift+S from any window to capture a screen region.\n"
            "Extracted text is copied automatically to your clipboard."
        ),
        "render": {"width": 740, "bg_hex": "#18181b", "fg_hex": "#e4e4e7", "font_key": "sans", "font_size": 17},
    },
    {
        "id": "14_light_mode_ui",
        "category": "Light-mode interface",
        "expected_lang": "eng",
        "ground_truth": (
            "Settings Overview\n"
            "Auto-copy to clipboard: Enabled\n"
            "Show confidence score: Enabled\n"
            "Launch at system startup: Disabled"
        ),
        "render": {"width": 700, "bg_hex": "#f8fafc", "fg_hex": "#0f172a", "font_key": "sans", "font_size": 17},
    },
    {
        "id": "15_colored_background",
        "category": "Colored backgrounds",
        "expected_lang": "eng",
        "ground_truth": (
            "INFO: Capture completed in 215 milliseconds.\n"
            "WARNING: Wayland GlobalShortcuts portal unavailable on GNOME 46.\n"
            "ERROR: Tesseract language pack 'deu' is not installed."
        ),
        "render": {
            "width": 820,
            "bg_hex": "#f3f4f6",
            "font_key": "sans",
            "font_size": 17,
            "extra_banners": [
                ("#1d4ed8", "#ffffff", "INFO: Capture completed in 215 milliseconds."),
                ("#f59e0b", "#1c1917", "WARNING: Wayland GlobalShortcuts portal unavailable on GNOME 46."),
                ("#dc2626", "#ffffff", "ERROR: Tesseract language pack 'deu' is not installed."),
            ],
        },
    },
    {
        "id": "16_low_contrast",
        "category": "Low-contrast text",
        "expected_lang": "eng",
        "ground_truth": (
            "Muted placeholder text and subtle secondary captions\n"
            "frequently fail OCR without contrast normalization."
        ),
        "render": {"width": 720, "bg_hex": "#e5e7eb", "fg_hex": "#9ca3af", "font_key": "sans", "font_size": 17},
    },
    {
        "id": "17_serif_mixed_styles",
        "category": "Different font families (Serif/Bold)",
        "expected_lang": "eng",
        "ground_truth": (
            "Typography Evaluation\n"
            "Serif typefaces such as DejaVu Serif, combined with bold headings\n"
            "and editorial layouts, appear frequently in PDFs and articles."
        ),
        "render": {
            "width": 760,
            "bg_hex": "#fffdf7",
            "fg_hex": "#1c1917",
            "font_key": "serif",
            "font_size": 17,
            "rich_lines": [
                ("serif_bold", "Typography Evaluation"),
                ("serif", "Serif typefaces such as DejaVu Serif, combined with bold headings"),
                ("serif", "and editorial layouts, appear frequently in PDFs and articles."),
            ],
        },
    },
    {
        "id": "18_multiline_document",
        "category": "Multiline structured text",
        "expected_lang": "eng",
        "ground_truth": (
            "Release Checklist v0.2.0\n"
            "1. Verify Wayland and X11 global shortcuts.\n"
            "2. Confirm clipboard persistence after window hide.\n"
            "3. Run automated OCR regression suite (CER < 3%).\n"
            "4. Sign and notarize macOS and Windows installers."
        ),
        "render": {"width": 760, "bg_hex": "#ffffff", "fg_hex": "#111827", "font_key": "sans", "font_size": 17},
    },
    {
        "id": "19_rtl_bidi_complex",
        "category": "RTL and bidirectional text",
        "expected_lang": "eng+ara",
        "ground_truth": (
            "تم اختبار النسخة 2.4.1 بتاريخ 2026-12-30 على شاشة 2560x1440.\n"
            "الرابط الرسمي: https://example.org/docs وتكلفة التشغيل 0 دولار."
        ),
        "render": {
            "use_pango": True,
            "width": 800,
            "bg_hex": "#ffffff",
            "fg_hex": "#111827",
            "pango_font": "Noto Naskh Arabic 16",
            "rtl": True,
        },
    },
    {
        "id": "20_arabic_dark_mode",
        "category": "Arabic dark mode",
        "expected_lang": "ara",
        "ground_truth": (
            "مرحبا بك في تطبيق استخراج النصوص الفوري.\n"
            "اضغط على الاختصار المخصص لتحديد أي جزء من الشاشة."
        ),
        "render": {
            "width": 780,
            "bg_hex": "#1c1917",
            "fg_hex": "#fafaf9",
            "font_key": "arabic_sans",
            "font_size": 21,
            "rtl": True,
            "line_spacing": 1.8,
        },
    },
]


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    manifest = []

    for sample in SAMPLES:
        out_path = OUT_DIR / f"{sample['id']}.png"
        render_cfg = dict(sample["render"])
        if render_cfg.pop("use_pango", False):
            cmd = [
                "pango-view",
                "--no-display",
                "-q",
                f"--font={render_cfg['pango_font']}",
                f"--background={render_cfg['bg_hex']}",
                f"--foreground={render_cfg['fg_hex']}",
                "--margin=28",
                f"--width={render_cfg['width']}",
                "-t",
                sample["ground_truth"],
                "-o",
                str(out_path),
            ]
            if render_cfg.get("rtl"):
                cmd.extend(["--align=right", "--rtl"])
            subprocess.run(cmd, check=True)
        else:
            render_card(sample["ground_truth"], out_path, **render_cfg)

        post = sample.get("postprocess")
        if post == "low_res":
            img = Image.open(out_path)
            w, h = img.size
            small = img.resize((int(w * 0.55), int(h * 0.55)), Image.Resampling.BILINEAR)
            back = small.resize((w, h), Image.Resampling.BILINEAR)
            back.save(out_path)
        elif post == "blur":
            img = Image.open(out_path)
            blurred = img.filter(ImageFilter.GaussianBlur(radius=1.3))
            blurred.save(out_path)

        manifest.append(
            {
                "id": sample["id"],
                "file": f"fixtures/{sample['id']}.png",
                "category": sample["category"],
                "expected_lang": sample["expected_lang"],
                "ground_truth": sample["ground_truth"],
            }
        )

    manifest_path = OUT_DIR.parent / "manifest.json"
    with open(manifest_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)

    print(f"Generated {len(manifest)} OCR benchmark fixtures in {OUT_DIR}")


if __name__ == "__main__":
    main()
