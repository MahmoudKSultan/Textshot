# TextShot — Executive Summary

**Audit Date:** 2026-12-30  
**Audited Commit:** `bfddbe4` (`main`, `tauri.conf.json` v0.1.3 / `Cargo.toml` v0.1.2 / `package.json` v0.1.0)  
**Test Environment:** Ubuntu 24.04.3 LTS (Linux 7.0.0-44-generic), GNOME Shell 46.0 (Wayland + XWayland), Dual Monitors (`eDP-1` 1920×1080 + `HDMI-1` 2560×1440), 20 CPU threads, 15 GiB RAM, Tesseract 5.3.4 (`tessdata_fast` 2019).  
**Release Recommendation:** **NO-GO** for commercial/cross-platform release; **CONDITIONAL HOLD** for Linux-only patch until P0 blockers (`TS-001`–`TS-005`) are resolved.

---

## 1. Overall Application Health Assessment

TextShot has a clean visual starting point and a valid Tauri v2 + Rust + React foundation (`7.8 MB` stripped binary, `3.2 MB` `.deb`, `163.4 ms` median native window startup). However, live execution, code inspection, and empirical OCR benchmarking revealed that **the core commercial workflow — silent background operation triggered by a global shortcut with fast, high-accuracy OCR — is currently non-functional or severely degraded**.

| Dimension | Current Grade | Key Evidence |
|---|---|---|
| Core Capture & UX Flow | **D** | Sync `capture_screen` freezes GTK main thread (`TS-002`); Portal cancel spawns 2nd `gnome-screenshot` dialog (`TS-005`); Tray capture never updates UI (`TS-003`). |
| Global Shortcuts & Background Ops | **F** | Zero global OS shortcuts (`TS-001`); custom shortcuts UI completely unwired (`TS-004`); closing window kills app instead of hiding to tray (`TS-007`). |
| OCR Accuracy & Speed | **C-** | Current baseline: **8.24% CER / 16.17% WER / 437.7 ms** (76.78% CER on tables, 33.54% on colored banners). With preprocessing + `tessdata_best`: **1.80% CER / 267.2 ms** (**4.6× fewer errors**). |
| Cross-Platform Readiness | **F** | Linux-only (`ashpd`, `gnome-screenshot`, `libappindicator`, dynamic `libtesseract.so.5`); will not compile or run on Windows or macOS (`TS-006`). |
| Security & Privacy | **C** | Outbound HTTPS to Google Fonts (`172.217.20.106:443`) on every launch (`TS-012`); predictable `/tmp/textshot_<pid>.png` race (`TS-013`); no CSP (`TS-020`); 10 npm advisories (`TS-021`). |
| Performance & Resources | **C** | Fast window launch (`163.4 ms`) and low idle CPU (`0.20%`), but **393–411 MB idle RSS** (`TS-018`) and **4.2 GB debug Rust target cache** causing `ENOSPC` on tight disks (`TS-019`). |
| Automated Testing & CI/CD | **F** | **0 Rust tests**, **0 frontend tests**, broken `npm run lint` (`exit 2`), no `.github/workflows/` (`TS-017`, `TS-030`). |

---

## 2. Discovered Issues Summary

A total of **30 verified issues** were identified through full source inspection, automated checks, live desktop execution, and OCR benchmarking (full catalog in [`BUG-REPORT.md`](./BUG-REPORT.md)):

| Severity | Count | Highlights |
|---|---:|---|
| **P0 (Critical)** | **6** | No global shortcuts (`TS-001`); sync IPC freezes UI (`TS-002`); Tray events/settings disconnected (`TS-003`); Custom shortcuts unwired (`TS-004`); Portal cancel double-dialog (`TS-005`); Linux-only code blocks Win/macOS (`TS-006`). |
| **P1 (Major)** | **11** | Window close kills app (`TS-007`); Settings not persisted (`TS-008`); Fake "Save screenshot" switch (`TS-009`); 8.24% baseline OCR CER (`TS-010`); `normalize_text` destroys code indentation (`TS-011`); Google Fonts phone-home (`TS-012`); `/tmp` race (`TS-013`); Concurrent capture race (`TS-014`); Tray steals focus (`TS-015`); Swallowed errors & silent empty OCR (`TS-016`); 0% test coverage & broken lint (`TS-017`). |
| **P2 (Important)** | **9** | ~400 MB idle RSS (`TS-018`); 4.2 GB Rust build cache (`TS-019`); Missing CSP (`TS-020`); 10 npm vulns (`TS-021`); Broken default `RUST_LOG` filter (`TS-022`); No Copy button/notifications (`TS-023`); Broken Arabic RTL preview (`TS-024`); Stale Help/language mismatch (`TS-025`); Version drift across 5 files (`TS-026`). |
| **P3 (Polish)** | **4** | Extensive dead/stub code (`TS-027`); Tap targets, popover overlap, UTC timestamps, missing favicon (`TS-028`); `.unwrap()` panic sites (`TS-029`); Unmerged branches & no CI (`TS-030`). |
| **Total** | **30** | |

---

## 3. Critical Priority Findings

### A. Global Keyboard Shortcuts Root Cause ([`GLOBAL-SHORTCUT-ANALYSIS.md`](./GLOBAL-SHORTCUT-ANALYSIS.md))
1. **No global hotkey implementation exists** in Rust or Tauri (`tauri-plugin-global-shortcut` is absent; only DOM `document.addEventListener("keydown")` exists in `CapturePanel.tsx`).
2. **Even if added naively, X11 hotkeys fail on Wayland, and Ubuntu 24.04 LTS (GNOME 46.0) does NOT ship `org.freedesktop.portal.GlobalShortcuts`** (verified via `busctl --user introspect` and `/usr/share/xdg-desktop-portal/portals/gnome.portal`; GNOME added it in GNOME 48).
3. **Recommended zero-root 3-tier strategy**:
   - **Tier 1:** XDG `org.freedesktop.portal.GlobalShortcuts` via `ashpd` (GNOME 48+, KDE Plasma 5.27+/6, Hyprland).
   - **Tier 2:** Official GNOME Custom Keybinding via `gsettings` invoking `textshot --capture` -> single-instance Unix socket/D-Bus signal (< 5 ms latency, works on Ubuntu 24.04 GNOME 46 Wayland without root or hacks).
   - **Tier 3:** `tauri-plugin-global-shortcut` on X11, Windows (`RegisterHotKey`), and macOS (`RegisterEventHotKey`) + `textshot --capture` CLI trigger for tiling WMs (Sway, i3, Niri).

### B. OCR Accuracy Benchmark & Engine Recommendation ([`OCR-BENCHMARK.md`](./OCR-BENCHMARK.md))
Benchmarked across **20 deterministic ground-truth fixtures** (English, Arabic, mixed BiDi, code light/dark, terminal, math, URLs, tables, small font, low-res, blurry, colored banners, low-contrast, serif):

| Pipeline | Mean CER | Mean WER | EN CER | AR/BiDi CER | Mean Latency | Peak RSS |
|---|---:|---:|---:|---:|---:|---:|
| **Current TextShot** (`eng+ara+fra+spa`, raw, PSM 3, fast) | **8.24%** | **16.17%** | 7.74% | 10.23% | 437.7 ms | 69.5 MB |
| **Tesseract Targeted + Preproc v2** (PSM 6, DPI 300, fast) | **2.05%** | 12.47% | 0.65% | 7.65% | **210.4 ms** | ~40 MB |
| **Tesseract Targeted + Preproc v2** (`tessdata_best`) | **1.80%** | **9.98%** | **0.47%** | **7.12%** | 267.2 ms | 59.5 MB |
| **RapidOCR ONNX** (default PP-OCRv4 `ch/en`, raw) | 26.28% | 71.16% | 11.30% | 86.19% | 1,641.3 ms | 443.4 MB |

**Recommendation:** Adopt a **pluggable `OcrEngine` trait** with:
- **Immediate P0/P1 win (All platforms):** Upgraded preprocessing pipeline (auto-invert dark mode, autocontrast, 2–3× Lanczos upscale, unsharp mask, border padding, DPI 300, PSM 6/3 auto-selection, indentation-preserving normalization, BiDi control-char cleanup) + `tessdata_best` + targeted language selection (eliminates 78% of character errors and halves latency immediately).
- **Platform-native engines (v0.3+):** **Apple Vision (`objc2-vision`)** on macOS (0 MB model, Neural Engine, ~95 ms), **Windows Media OCR / OneOCR** on Windows (0 MB model, ~110 ms), and **Tesseract (`tessdata_best`) + optional ONNX (`oar-ocr` / PaddleOCR)** on Linux (and as offline multi-language fallback everywhere).

---

## 4. Prioritized Next Steps ([`IMPLEMENTATION-ROADMAP.md`](./IMPLEMENTATION-ROADMAP.md))

1. **Phase 1 — Stabilize Core Linux UX & Privacy (1–2 weeks):** Fix all Linux P0s (`async capture_screen`, fix portal cancel double-dialog, wire Tray events & settings sync, fix `useShortcuts().register()`, hide-to-tray on Close, remove Google Fonts, fix `/tmp` race, add CSP, fix logging filter & version drift).
2. **Phase 2 — Global Shortcuts & Frictionless Background Workflow (1–2 weeks):** Implement 3-tier `GlobalShortcutProvider` + `tauri-plugin-single-instance` (`textshot --capture`) + desktop notifications (`tauri-plugin-notification`) + optional WebView destruction when hidden (drop idle RAM from ~400 MB to ~20 MB).
3. **Phase 3 — OCR Quality Leap (1–2 weeks):** Implement pure-Rust `image` preprocessing pipeline, indentation-safe normalizer, language selector + auto-script heuristic, `tessdata_best` manager, and pluggable `OcrEngine` trait + CI CER regression gate (< 2.5% CER).
4. **Phase 4 — Cross-Platform Expansion & Release Automation (3–4 weeks):** Platform adapters for Windows & macOS capture/OCR/shortcuts/autostart, GitHub Actions 3-OS build & test matrix, code signing/notarization, and automated tests targeting ≥75% core coverage.

---

## 5. Index of Audit Deliverables

1. [`EXECUTIVE-SUMMARY.md`](./EXECUTIVE-SUMMARY.md) — This document
2. [`FULL-TECHNICAL-AUDIT.md`](./FULL-TECHNICAL-AUDIT.md) — Architecture, code quality, Rust & React deep dive
3. [`BUG-REPORT.md`](./BUG-REPORT.md) — Full 30-issue catalog (`TS-001`–`TS-030`) with root causes & acceptance criteria
4. [`MANUAL-TEST-REPORT.md`](./MANUAL-TEST-REPORT.md) — Executed live test matrix with screenshots & logs
5. [`OCR-BENCHMARK.md`](./OCR-BENCHMARK.md) — 20-fixture empirical benchmark, preprocessing & engine comparison
6. [`GLOBAL-SHORTCUT-ANALYSIS.md`](./GLOBAL-SHORTCUT-ANALYSIS.md) — Wayland/GNOME 46/X11/Win/macOS shortcut architecture
7. [`CROSS-PLATFORM-STRATEGY.md`](./CROSS-PLATFORM-STRATEGY.md) — Linux, Windows, macOS provider traits & packaging matrix
8. [`SECURITY-AUDIT.md`](./SECURITY-AUDIT.md) — Capabilities, CSP, temp files, network privacy, dependency CVEs
9. [`PERFORMANCE-REPORT.md`](./PERFORMANCE-REPORT.md) — Startup, OCR latency, RAM/CPU, binary & 4.2 GB build cache analysis
10. [`UI-UX-REVIEW.md`](./UI-UX-REVIEW.md) — Commercial desktop UX evaluation, accessibility & RTL review
11. [`PRODUCT-IMPROVEMENTS.md`](./PRODUCT-IMPROVEMENTS.md) — Competitor analysis & prioritized product features
12. [`IMPLEMENTATION-ROADMAP.md`](./IMPLEMENTATION-ROADMAP.md) — Phased execution plan with milestones & effort
13. [`TEST-COVERAGE-REPORT.md`](./TEST-COVERAGE-REPORT.md) — Current 0% baseline & multi-layer test architecture
14. [`RELEASE-READINESS.md`](./RELEASE-READINESS.md) — CI/CD, signing, packaging & GO/NO-GO release gates
15. [`evidence/`](./evidence/) — Isolated live screenshots (`01`–`08b`) and sanitized runtime logs
