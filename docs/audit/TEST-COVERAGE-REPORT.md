# TextShot — Test Coverage Report & Automated Testing Strategy

**Audit Date:** 2026-12-30  
**Current Automated Test Coverage:** **0%** (0 Rust tests, 0 frontend tests, broken linter)

---

## 1. Current Baseline Verification

| Check | Command Executed | Exit Code | Result |
|---|---|---:|---|
| TypeScript Type Check & Bundle | `npm run build` (`tsc && vite build`) | `0` | ✅ Passes (42 modules, 1.34s) |
| Frontend Linter | `npm run lint` | **`2`** | ❌ **FAILS** (`eslint` missing from `devDependencies`; no config; fell back to system ESLint 6.4.0) |
| Rust Unit & Integration Tests | `cd src-tauri && cargo test` | `0` | ❌ **0 tests found** (`0 passed; 0 failed` across lib, bin, doc-tests) |
| Rust Clippy | `cargo clippy --all-targets` | `0` | ⚠️ 3 warnings (`clippy::new_without_default`) |
| OCR Regression Benchmark | `python3 tests/ocr-benchmark/run_benchmark.py` *(added during audit)* | `0` | ✅ 20-fixture deterministic suite now established (baseline CER: 8.24%) |
| E2E / Packaging Smoke Tests | None | N/A | ❌ Not implemented |

---

## 2. Multi-Layer Automated Testing Plan

### Layer 1: Rust Unit Tests (`cargo test --lib`) — Target ≥ 85% Core Coverage
- **Text Post-Processing (`ocr_processing.rs`):**
  - Preserving Python/Rust/YAML relative indentation (`Code` mode) vs trimming trailing whitespace.
  - Joining wrapped lines cleanly (`SingleLine` mode) without merging paragraph breaks.
  - Stripping invisible Unicode BiDi markers (`U+200E`, `U+200F`, `U+202A..E`, `U+2066..9`) without mangling Arabic letters, numbers, or URLs.
  - Handling empty, whitespace-only, emoji, and RTL-only inputs.
- **Image Preprocessing (`infrastructure/ocr/preprocess.rs`):**
  - Deterministic golden-image assertions: dark-mode detection (`#18181b` -> inverted, `#ffffff` -> untouched), small-height 3× upscale vs standard 2× upscale, autocontrast expansion on low-contrast inputs, border padding dimensions, DPI metadata preservation.
  - Rejecting malformed or oversized (> 50 MB / > 16384×16384) buffers cleanly with `AppError` (never panicking).
- **Config & Settings Persistence (`shared/config.rs`):**
  - Round-trip JSON serialization/deserialization, atomic write-then-rename, schema migration from old versions, safe fallback on corrupt/missing JSON, language string allowlist validation.
- **Concurrency & State Machine (`application/use_cases/capture.rs`):**
  - Mock `ScreenCaptureProvider` + mock `OcrEngine` + mock `ClipboardProvider` verifying:
    - Portal cancel (`AppError::CaptureCancelled`) **never** triggers CLI fallback or error notification.
    - 10 concurrent capture triggers execute exactly 1 capture (`AtomicBool` guard) and always release guard on panic/error.
    - `auto_copy: false` skips clipboard write; `auto_copy: true` writes normalized text; empty OCR result returns `NoTextDetected` without overwriting existing clipboard!
    - `save_screenshot: true` writes PNG atomically; `false` leaves zero files behind.
- **Shortcut Parser & Formatter:**
  - Bidirectional conversion between internal `Shortcut`, GTK/GNOME accelerator strings (`<Control><Shift>2`), XDG Portal strings, and Tauri accelerator strings (`CommandOrControl+Shift+2`).

### Layer 2: Real OCR Regression Integration Tests (`cargo test --test ocr_regression`)
- Uses the **real 20-fixture ground-truth dataset** in [`tests/ocr-benchmark/fixtures/`](../../tests/ocr-benchmark/fixtures/) and [`manifest.json`](../../tests/ocr-benchmark/manifest.json) (no mocks!).
- Runs the actual Rust `TesseractEngine` + preprocessing pipeline against every fixture and asserts hard regression thresholds:
  - Overall mean CER ≤ `2.5%`
  - English fixtures mean CER ≤ `1.0%`
  - Table fixture (`09_table_structured`) CER ≤ `2.0%`
  - Pure Arabic (`02_arabic_prose`, `20_arabic_dark_mode`) CER ≤ `3.0%`
  - Code fixtures (`04`, `05`) preserve leading indentation (`assert!(out.contains("    let mut"))`)
  - Blank white/black image fixture returns `AppError::NoTextDetected` (not crash or garbage).

### Layer 3: OS Integration Tests (Non-Mocked, Gated per Runner OS)
- **Clipboard Integration (`cargo test --test clipboard_it`):** Writes unique UUID string to real OS clipboard and reads it back (on Xvfb/headless Linux, Windows runner, macOS runner).
- **Temp File Security (`cargo test --test security_it`):** Verifies CLI capture temp files reside in private `0700` dir, have `0600` mode on Unix, use unpredictable names, and are deleted on Drop.
- **Single-Instance IPC (`cargo test --test ipc_it`):** Spawns primary daemon listener, connects secondary client with `--capture`, verifies signal receipt in < 50 ms.
- **GNOME `gsettings` Keybinding Adapter (Linux integration test using temporary `dconf` profile):** Verifies idempotent register, update, and clean unregister without touching unrelated user keybindings.

### Layer 4: Frontend Unit, Component & IPC Contract Tests (Vitest + React Testing Library)
- Install `vitest`, `@testing-library/react`, `@testing-library/user-event`, `@testing-library/jest-dom`, `jsdom`, and ESLint v9 (`typescript-eslint`, `eslint-plugin-react-hooks`, `eslint-plugin-jsx-a11y`).
- **Component Tests:**
  - `CapturePanel`: verifies loading spinner renders during async capture, `"ocr-result"` and `"ocr-error"` Tauri events update UI (tray capture regression test!), custom shortcuts fire via `useShortcuts().register()`, `Ctrl+,` toggles Settings, rapid shortcut presses are ignored while loading.
  - `SettingsPanel`: verifies toggles invoke `update_settings`, shortcut recorder ignores modifier-only keys, `Escape` cancels recording without binding `"Escape"` or closing Settings.
  - `TextPreview`: verifies `dir="auto"` on Arabic text, Copy button calls clipboard plugin and displays `"Copied!"`, `NoTextDetected` renders helpful message, error state shows actionable copy.
- **IPC Contract Tests:** Validate TypeScript request/response schemas (matching Rust `serde` structs via `ts-rs` or shared JSON schema fixtures) so parameter renames (like `autoCopy` vs `auto_copy`) never silently break IPC.

### Layer 5: Desktop E2E & Packaging Smoke Tests
- **Tauri WebDriver (`tauri-driver` + WebdriverIO) on Linux/Windows CI:** Launches built app, clicks Settings/Help, toggles switches, restarts app, asserts persistence, verifies zero console errors and zero CSP violations.
- **Packaging Smoke Tests (Per OS in CI):**
  - **Linux `.deb`:** `dpkg-deb -I` metadata validation + `lintian` + clean `apt install` in fresh Ubuntu 24.04 container + `textshot --version` check.
  - **Linux `.AppImage`:** Runs inside minimal container *without* host `libtesseract5` to verify true self-contained portability.
  - **Windows `.msi`/`.exe` & macOS `.dmg`:** Silent install, signature verification (`signtool verify` / `codesign --verify --deep --strict` + `spctl --assess`), `--version` check, uninstall check.
