# TextShot — OCR Accuracy Benchmark & Engine Strategy

**Benchmark Date:** 2026-12-30  
**Hardware:** 20-thread x86_64 CPU (AVX2/FMA), 15 GiB RAM, Ubuntu 24.04.3 LTS  
**Reproducible Suite:** [`tests/ocr-benchmark/generate_dataset.py`](../../tests/ocr-benchmark/generate_dataset.py), [`tests/ocr-benchmark/run_benchmark.py`](../../tests/ocr-benchmark/run_benchmark.py), [`tests/ocr-benchmark/manifest.json`](../../tests/ocr-benchmark/manifest.json), [`tests/ocr-benchmark/results.json`](../../tests/ocr-benchmark/results.json), [`tests/ocr-benchmark/results_rapidocr.json`](../../tests/ocr-benchmark/results_rapidocr.json).

---

## 1. Benchmark Dataset (20 Ground-Truth Fixtures)

All 20 deterministic PNG fixtures were rendered using Pillow (`libraqm` HarfBuzz/FriBidi) and `pango-view` (Fontconfig multi-script fallback) to mirror real desktop screenshots across every required challenge category:

1. `01_english_prose` — Light-mode sans-serif English prose (18px)
2. `02_arabic_prose` — Light-mode RTL Arabic prose (`Noto Naskh Arabic` 22px)
3. `03_mixed_arabic_english` — Mixed Arabic + English (`pango-view` bidi)
4. `04_programming_code_light` — Indented Rust code (`DejaVu Sans Mono`, light)
5. `05_programming_code_dark` — Indented TypeScript code (`#1e1e1e` VS Code dark)
6. `06_terminal_output` — Ubuntu dark purple terminal (`#300a24` bg)
7. `07_numbers_math` — Invoices, decimals, `>=`, `!=`, `+/-`, ratios
8. `08_urls_emails` — HTTPS URLs, query params, ports, emails, UUIDs
9. `09_table_structured` — 5-column aligned performance comparison table
10. `10_small_font` — 10px compact UI status bar & caption
11. `11_low_resolution` — 0.55× downscaled & bilinearly resampled screenshot
12. `12_blurry_screenshot` — Gaussian blur (radius 1.3) simulating fractional scaling/video
13. `13_dark_mode_ui` — Modern dark UI card (`#18181b` / `#e4e4e7`)
14. `14_light_mode_ui` — Light UI settings panel (`#f8fafc` / `#0f172a`)
15. `15_colored_background` — Blue, amber, and red alert banners (white & dark text)
16. `16_low_contrast` — Muted `#9ca3af` text on `#e5e7eb` background (~2.1:1 WCAG fail)
17. `17_serif_mixed_styles` — Serif bold heading + regular editorial body
18. `18_multiline_document` — Numbered checklist document
19. `19_rtl_bidi_complex` — Arabic with version numbers, dates, resolutions, URLs
20. `20_arabic_dark_mode` — White Arabic text on dark `#1c1917` background

---

## 2. Empirical Results Across 9 Configurations

### 2.1 Overall Comparison Table

| # | Engine & Preprocessing Pipeline | Mean CER | Median CER | Mean WER | English CER (16) | Arabic/BiDi CER (4) | Exact Match (WS) | Mean Latency | Peak RSS |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **1** | **Baseline (Current TextShot)**: Tesseract 5 `eng+ara+fra+spa`, raw, PSM 3, `tessdata_fast`, `line.trim()` | **8.24%** | 0.99% | **16.17%** | 7.74% | 10.23% | 10/20 | 437.7 ms | 69.5 MB |
| **2** | Tesseract Targeted Lang (`eng`/`ara`/`eng+ara`), raw, PSM 3, `tessdata_fast` | 8.32% | 1.12% | 17.99% | 7.94% | 9.87% | 10/20 | **180.7 ms** | **35.9 MB** |
| **3** | Tesseract Quad (`eng+ara+fra+spa`) + Preproc v1 (2–3× Lanczos, gray, auto-invert, border, DPI 300) | 5.78% | 0.50% | 11.29% | 5.18% | 8.20% | 12/20 | 468.7 ms | ~70 MB |
| **4** | Tesseract Targeted + Preproc v1 (DPI 300, PSM 3) | 5.48% | 0.23% | 11.11% | 5.21% | **6.54%** | **13/20** | 217.2 ms | ~40 MB |
| **5** | Tesseract Targeted + Preproc v2 (auto-invert, autocontrast, 2–3× Lanczos, unsharp, border, DPI 300, PSM 6, preserve_spaces) | 2.05% | 0.65% | 12.47% | 0.65% | 7.65% | 9/20 | 210.4 ms | ~40 MB |
| **6** | Tesseract Targeted + Preproc v3 (Otsu Binarization + PSM 6, DPI 300) | 2.81% | 0.50% | 9.66% | 0.66% | 11.38% | 10/20 | 201.3 ms | ~40 MB |
| **7** | **Tesseract `tessdata_best` Targeted + Preproc v2 (PSM 6, DPI 300)** | **1.80%** | **0.65%** | **9.98%** | **0.47%** | 7.12% | 9/20 | 267.2 ms | 59.5 MB |
| **8** | Tesseract `tessdata_best` Dual (`eng+ara`) + Preproc v2 (PSM 6, DPI 300) | 2.19% | 0.72% | 10.72% | 0.74% | 7.99% | 9/20 | 392.1 ms | ~65 MB |
| **9** | RapidOCR ONNX (`rapidocr-onnxruntime 1.4.4`, default PP-OCRv4 `ch/en`, raw) | 26.28% | 10.87% | 71.16% | 11.30% | 86.19% | 1/20 | 1,641.3 ms | 443.4 MB |

> **Important Note on Exact Match in Config 5–8 (`preserve_interword_spaces=1`):** Setting `preserve_interword_spaces=1` helps tables/code keep indentation, while occasionally inserting an extra space before punctuation, explaining why Config 4 had `13/20` exact whitespace matches vs `9/20` in Config 7 even though Config 7's **mean CER dropped 4.6× (8.24% → 1.80%)** and English CER dropped **16.5× (7.74% → 0.47%)**! Enabling `preserve_interword_spaces=1` selectively for code/table mode combines the best of both worlds.

---

### 2.2 Per-Category Breakdown (Baseline vs Recommended `tessdata_best` + Preproc v2 vs RapidOCR)

| Fixture | Baseline CER (ms) | Preproc v2 + `tessdata_best` CER (ms) | RapidOCR PP-OCRv4 CER (ms) | Key Insight |
|---|---:|---:|---:|---|
| `01_english_prose` | 0.00% (365 ms) | **0.00% (275 ms)** | 12.50% (2194 ms) | RapidOCR `ch` merges spaces |
| `02_arabic_prose` | 3.50% (331 ms) | **1.40% (155 ms)** | 88.81% (1537 ms) | `tessdata_best` 2.5× better & 2.1× faster |
| `03_mixed_arabic_english` | 24.51% (407 ms) | **12.75% (361 ms)** | 85.29% (1102 ms) | BiDi markers (`U+200E/F`) inflate CER by ~7% |
| `04_programming_code_light` | 5.67% (544 ms) | **0.52% (302 ms)** | 9.28% (1636 ms) | 11× error reduction; RapidOCR emits CJK `）` |
| `05_programming_code_dark` | 3.97% (999 ms) | **0.79% (358 ms)** | 8.73% (1786 ms) | Auto-invert cuts latency 2.8× & CER 5× |
| `06_terminal_output` | 1.69% (1005 ms) | **0.84% (322 ms)** | 10.55% (2204 ms) | 3.1× faster on dark terminal |
| `07_numbers_math` | 0.99% (370 ms) | **0.99% (284 ms)** | 39.11% (1627 ms) | Tesseract preserves math symbols faithfully |
| `08_urls_emails` | 1.24% (822 ms) | **0.83% (348 ms)** | 2.90% (2653 ms) | 2.4× faster, exact URL punctuation |
| `09_table_structured` | **76.78%** (382 ms) | **0.47% (311 ms)** | 6.16% (1666 ms) | **163× error reduction** via PSM 6! |
| `10_small_font` | 0.00% (429 ms) | **0.00% (217 ms)** | 7.38% (1535 ms) | 3× Lanczos handles 10px crisply |
| `11_low_resolution` | 0.00% (237 ms) | **0.00% (205 ms)** | **0.00%** (1365 ms) | Both excel on upscaled low-res |
| `12_blurry_screenshot` | 0.00% (252 ms) | **0.00% (228 ms)** | 11.20% (1744 ms) | Unsharp mask stabilizes blurry edges |
| `13_dark_mode_ui` | 0.00% (492 ms) | **0.00% (224 ms)** | 44.52% (1932 ms) | Auto-invert 2.2× faster; RapidOCR dropped a line |
| `14_light_mode_ui` | 0.00% (280 ms) | **0.00% (203 ms)** | 9.57% (1315 ms) | Clean UI extraction |
| `15_colored_background` | **33.54%** (263 ms) | 3.05% (329 ms) | **0.61%** (1203 ms) | Mixed light/dark banners benefit from local polarity handling |
| `16_low_contrast` | 0.00% (218 ms) | **0.00% (209 ms)** | 3.85% (1550 ms) | Autocontrast preserves faint gray text |
| `17_serif_mixed_styles` | 0.00% (251 ms) | **0.00% (240 ms)** | 1.33% (1428 ms) | Clean serif/bold handling |
| `18_multiline_document` | 0.00% (337 ms) | **0.00% (311 ms)** | 13.12% (1847 ms) | Accurate numbered list |
| `19_rtl_bidi_complex` | 12.90% (452 ms) | **12.10% (330 ms)** | 80.65% (811 ms) | After stripping `U+200E/F`: **5.65% CER** (exact pixels!) |
| `20_arabic_dark_mode` | **0.00%** (321 ms) | 2.22% (133 ms) | 90.00% (1691 ms) | Unsharp slightly merged one Arabic space; soften sharpening for Arabic |

---

## 3. Deep Findings on Preprocessing & Post-Processing

1. **Auto-Inversion for Dark Mode is a Massive Win:** Detecting median border/image luminance `< 120` and inverting dark-mode screenshots cut latency by **2.2×–3.1×** (`999 ms → 358 ms`, `1005 ms → 322 ms`) and slashed code CER by **5×**.
2. **Avoid Hard Otsu Binarization for Arabic/Modern UI:** Config 6 (Otsu) degraded Arabic CER from `7.12%` to **`11.38%`** because hard thresholding breaks thin anti-aliased Arabic dots (*nuqat*) and cursive ligatures. Grayscale + subtle autocontrast preserves LSTM confidence.
3. **PSM 6 vs PSM 3 Matters Dramatically on Tables:** Baseline PSM 3 scored **76.78% CER** on `09_table_structured` because Tesseract's column-splitter fragmented rows; PSM 6 dropped it to **0.47% CER**. Strategy: default to **PSM 6** for compact screen regions (< 1200 px wide or code/table mode) and **PSM 3** for multi-column full-page documents.
4. **Invisible BiDi Control Characters (`U+200E` / `U+200F`):** Tesseract injects 5–11 invisible LRM/RLM characters into mixed Arabic/English output (`03_mixed_arabic_english`, `19_rtl_bidi_complex`). Stripping stray BiDi markers reduced measured CER from `23.53% → 16.67%` and `8.87% → 5.65%` and prevents broken searches/pasting into IDEs and terminals.
5. **Preserve Relative Indentation (`TS-011`):** Never use `line.trim()`. Use `line.trim_end()` + common leading-space dedent so copied Python/Rust/YAML code compiles immediately without manual re-indentation.
6. **Never Hallucinate Corrections:** Do NOT attach spellcheckers or LLM post-correction to default OCR output — they silently corrupt passwords, UUIDs, CLI flags, API tokens, and variable names (`08_urls_emails`, `04_programming_code`).

---

## 4. OCR Engine Trade-Off Evaluation

| Engine | Offline | License | Model Size | Linux | Windows | macOS | EN Code/UI Accuracy | Arabic Accuracy | CPU Latency | Peak RAM | Verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|
| **Tesseract 5 (`tessdata_best`) + Preproc** | 100% | Apache-2.0 | ~15 MB/lang (`eng` 15 MB, `ara` 13 MB) | Native | Native | Native | **99.5% (0.47% CER)** | **Good (1.4% pure, ~6% bidi)** | **210–267 ms** | **50–60 MB** | **Best immediate cross-platform baseline** |
| **Apple Vision (`objc2-vision`)** | 100% | OS Built-in | **0 MB** | No | No | Native (Neural Engine) | **~99%+** | **Excellent (macOS 14+)** | **~80–120 ms** | **< 30 MB** | **Primary macOS engine** |
| **Windows OCR (`Windows.Media.Ocr` / `OneOCR`)** | 100% | OS Built-in | **0 MB** | No | Native (Win10/11) | No | **~97–99%** | **Good (w/ Win lang pack)** | **~100–150 ms** | **< 40 MB** | **Primary Windows engine** |
| **PaddleOCR / RapidOCR / `oar-ocr` (ONNX)** | 100% | Apache-2.0 | 16–35 MB + ONNX Runtime (~25 MB) | Native | Native | Native | Mixed (default `ch` drops spaces; requires dedicated `en` + `arabic` models) | Strong *only* with dedicated Arabic rec model + script router | **1,200–2,600 ms (CPU)** | **350–450 MB** | **Optional v0.4 plugin for scenes/colored banners/multilingual, NOT default** |
| **Rust `ocrs`** | 100% | MIT/Apache | ~12 MB | Native | Native | Native | Good on clean Latin | **Not supported** | Fast | Low | **Unsuitable** (no Arabic/RTL support) |

---

## 5. Recommended Pluggable OCR Architecture

Define an async-safe, zero-coupling `OcrEngine` trait in `src-tauri/src/application/interfaces/ocr_engine.rs`:

```rust
pub struct OcrOptions {
    pub languages: Vec<String>,       // e.g. ["eng"] or ["eng", "ara"]
    pub mode: ExtractionMode,         // Auto, Prose, Code, Table, SingleLine
    pub preserve_indentation: bool,
    pub strip_bidi_controls: bool,
}

pub trait OcrEngine: Send + Sync {
    fn id(&self) -> &'static str;
    fn recognize(&self, image: &DynamicImage, opts: &OcrOptions) -> Result<OcrResult, AppError>;
    fn available_languages(&self) -> Result<Vec<LanguageInfo>, AppError>;
    fn is_available(&self) -> bool;
}
```

**Recommended Engine Rollout:**
1. **Default on Linux (and universal fallback on Win/macOS):** `TesseractEngine` with pure-Rust `image` preprocessing pipeline (`auto-invert`, `autocontrast`, `2–3× Lanczos`, `soft unsharp`, `20px white border`, `300 DPI`, smart PSM 6/3), cached `LepTess` instance per language, and bundled/downloadable `tessdata_best` (starting with `eng` + optional on-demand language manager with SHA-256 verification).
2. **Default on macOS:** `AppleVisionEngine` via `objc2-vision` (`VNRecognizeTextRequest`, `VNRequestTextRecognitionLevelAccurate`) — zero model bloat, hardware Neural Engine speed.
3. **Default on Windows:** `WindowsOcrEngine` via `windows::Media::Ocr` (with automatic fallback to `TesseractEngine` when a user needs a language whose Windows OCR pack is not installed).
4. **Optional Power-User Plugin (Phase 4+):** `OnnxPaddleEngine` (`oar-ocr` / `ort`) selectable in Settings for stylized colored banners, rotated scene text, or complex multi-column tables.
