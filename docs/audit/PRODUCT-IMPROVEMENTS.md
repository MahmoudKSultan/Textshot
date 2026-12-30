# TextShot — Competitor Research & Prioritized Product Improvements

**Audit Date:** 2026-12-30

---

## 1. Competitor Landscape Comparison

| Capability | **TextSniper** (macOS, Paid) | **Shottr** (macOS, Freemium) | **PowerToys Text Extractor** (Win, Free/OSS) | **Capture2Text** (Win, GPL) | **NormCap** (Cross-platform, GPL) | **TextShot Today (v0.1.3)** | **TextShot Target (v1.0)** |
|---|---|---|---|---|---|---|---|
| **Platforms** | macOS | macOS | Windows 10/11 | Windows | Linux, Win, macOS | Linux only | **Linux, Win, macOS** |
| **Core OCR Engine** | Apple Vision | Apple Vision | Windows OCR | Tesseract | Tesseract (Python/PySide) | Tesseract 5 (raw fast) | **Pluggable: Native OS + Preprocessed Tesseract Best + opt. ONNX** |
| **Global Shortcut (Unfocused)** | ✅ `Cmd+Shift+2` | ✅ Customizable | ✅ `Win+Shift+T` | ✅ `Win+Q` | ⚠️ CLI / WM binding on Wayland | ❌ Missing (`TS-001`) | **✅ 3-Tier incl. GNOME 46/48 Wayland** |
| **Silent Tray Operation** | ✅ Menu bar | ✅ Menu bar | ✅ Background | ✅ Tray | ⚠️ Tray | ❌ Broken (`TS-003/007/015`) | **✅ < 35 MB idle daemon** |
| **Arabic + Mixed BiDi Quality** | ✅ Good | ✅ Good | ✅ Good (w/ pack) | ⚠️ Moderate | ⚠️ Moderate | ❌ Poor (10.2% CER, LTR UI) | **✅ Best-in-class (RTL UI + BiDi clean + `tessdata_best`/Native)** |
| **Code Indentation Mode** | ❌ | ❌ | ❌ | ❌ | ⚠️ Raw mode | ❌ Strips indent (`TS-011`) | **✅ Dedicated Code Mode (preserves indent, zero hallucination)** |
| **Clipboard Image / File OCR** | ✅ | ✅ | ❌ | ❌ | ❌ | ❌ | **✅ Clipboard + Drag-Drop + File** |
| **Single-Line / Join Lines Mode** | ✅ Additive / No line breaks | ✅ | ❌ | ❌ | ✅ Parse vs Raw | ❌ | **✅ Auto / Single-Line / Code / Table** |
| **Lightweight Binary Footprint** | ~15 MB | ~5 MB | Part of ~300 MB suite | ~40 MB | ~150+ MB (Python bundle) | **7.8 MB binary / 3.2 MB .deb** | **~8–12 MB binary (huge advantage over NormCap!)** |
| **100% Offline & Zero Telemetry** | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ Google Fonts (`TS-012`) | **✅ Strict zero-network offline** |

---

## 2. TextShot's Differentiation Opportunity

Every existing competitor has a clear gap:
- **TextSniper & Shottr** are macOS-only and closed-source/paid.
- **PowerToys Text Extractor** is Windows-only and lacks code-indentation mode, clipboard-image OCR, and history.
- **NormCap** is cross-platform and open-source, but carries a heavy Python/Qt runtime footprint and does not leverage native Apple Vision / Windows OCR or solve Ubuntu 24.04 GNOME Wayland global shortcuts out of the box.

**TextShot's Winning Niche:** The **fastest, smallest, 100% offline, open-source cross-platform screen-to-text utility** that combines **native Rust/Tauri speed** (~8 MB), **first-class Linux Wayland + Windows + macOS global hotkeys**, **developer-friendly code/terminal extraction (preserving indentation without LLM hallucination)**, and **best-in-class Arabic + English BiDi support**.

---

## 3. Prioritized Product Improvements (Anti-Bloat Discipline)

Improvements are strictly tiered so TextShot becomes extraordinary at its core mission without turning into a bloated screenshot editor or PDF suite.

### Tier 1 — Must-Have Core Product Differentiators (v0.2–v0.3)
1. **Frictionless Silent Global-Shortcut Workflow (`TS-001`, `TS-007`, `TS-023`):** Press global shortcut -> select region -> copy -> subtle desktop toast -> keep working. Never steal focus.
2. **Code-Friendly Extraction Mode (`TS-011`):** Preserves relative indentation, avoids word-wrapping joins, keeps exact punctuation (`->`, `::`, `!==`, backticks), and disables dictionary-based "autocorrect" bias.
3. **Single-Line vs Multiline Extraction Mode:** Like TextSniper's beloved "Keep Line Breaks" toggle — lets users grab wrapped paragraph text from PDFs/slides as a clean single flowing paragraph OR preserve line breaks.
4. **OCR Directly from Clipboard Image & Drag-and-Drop / File Picker:** Paste (`Ctrl+V`) any screenshot/image from clipboard or drag-drop a PNG/JPEG/WebP onto TextShot to extract text immediately — zero extra capture step!
5. **Smart Language Picker & Quick Switch (with Arabic/RTL First-Class Support):** Fast switching (`EN`, `AR`, `EN+AR`, custom), installed-language discovery, and `dir="auto"` editable preview.
6. **Launch at System Startup (`--hidden`) + Privacy-Safe Notifications:** True install-and-forget productivity utility.

### Tier 2 — High-Value Power-User Enhancements (v0.4–v1.0)
7. **Editable Text Preview with Instant Re-Copy:** Fix a single character or select a substring right in the preview box without opening another editor.
8. **Optional Opt-In Local OCR History (Disabled by Default):** Last N captures (e.g., 20) accessible from main window & Tray `Recent Captures` menu, with privacy pause toggle, auto-expiry, and instant "Clear All".
9. **Quick-Access Tray Actions & Multiple Capture Shortcuts:** Separate optional hotkeys for *Standard Capture* (`Ctrl+Shift+2`) and *Code / Single-Line Capture* (`Ctrl+Shift+3`), plus `OCR Clipboard Image` from tray.
10. **Structured Table Extraction (TSV/Markdown):** Using bounding-box x/y coordinates from Tesseract TSV / Apple Vision / Windows OCR to emit tab-separated rows that paste straight into Excel/Sheets/Markdown!
11. **Additive / Append Capture Mode (inspired by TextSniper):** Optional mode that appends consecutive captures to the clipboard (great for grabbing multiple slides or multi-page non-selectable UIs).

### Explicitly Deferred / Out of Scope (Avoid Bloat)
- **Batch Multi-File OCR & Full PDF Document OCR:** Deferred to post-v1.0 (or separate CLI subcommand `textshot ocr file.png`), as multi-page PDF layout parsing pulls TextShot away from instant screen-region productivity into document management bloat.
- **Screenshot Annotation / Markup Editor:** Leave to Flameshot/Shottr; TextShot owns text extraction.
- **Cloud OCR / AI Summarization / Auto-Translation:** Never bundle by default; would violate TextShot's core zero-network privacy promise.
