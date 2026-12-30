# TextShot — Comprehensive Bug & Issue Report

**Total Discovered Issues:** 30 (**6 P0**, **11 P1**, **9 P2**, **4 P3**)  
**Audit Date:** 2026-12-30 | **Baseline Commit:** `bfddbe4`

---

## Priority Summary

| ID | Sev | Platform | Summary | Status |
|---|---|---|---|---|
| `TS-001` | P0 | All (esp. Linux Wayland) | Zero global keyboard shortcuts; requires focusing main window | Verified Live |
| `TS-002` | P0 | All | Synchronous `capture_screen` command blocks GTK/WebKit main thread | Verified Live |
| `TS-003` | P0 | All | System Tray capture never updates UI and ignores user settings | Verified Live |
| `TS-004` | P0 | All | Custom keyboard shortcuts UI & `Ctrl+,` completely non-functional | Verified Live |
| `TS-005` | P0 | Linux | Portal cancellation falls through to `gnome-screenshot` double-dialog | Verified in Code |
| `TS-006` | P0 | Windows, macOS | Unconditional Linux-only deps (`ashpd`, CLI tools, `libtesseract.so.5`) prevent cross-platform builds | Verified in Code |
| `TS-007` | P1 | All | Clicking Window Close (`X`) terminates app instead of hiding to tray | Verified Live |
| `TS-008` | P1 | All | General settings (`auto_copy`, `show_confidence`, `save_screenshot`) reset on restart | Verified Live |
| `TS-009` | P1 | All | "Save screenshot to Pictures" toggle is a complete no-op | Verified in Code |
| `TS-010` | P1 | All | Poor baseline OCR accuracy (8.24% CER) & slow latency (438 ms) due to no preprocessing & quad-lang `tessdata_fast` | Verified Benchmark |
| `TS-011` | P1 | All | `normalize_text()` strips indentation (breaks code/tables) & keeps BiDi control chars | Verified Benchmark |
| `TS-012` | P1 | All | Outbound HTTPS connection to Google Fonts (`172.217.20.106:443`) on every launch | Verified Live |
| `TS-013` | P1 | Linux | Predictable `/tmp/textshot_<pid>.png` temp file (TOCTOU/symlink & overwrite race) | Verified in Code |
| `TS-014` | P1 | All | No concurrency guard on rapid captures (`Ctrl+Enter` or Tray clicks) | Verified in Code |
| `TS-015` | P1 | Linux | Tray "Take Screenshot" calls `unminimize()`/`set_focus()`, contradicting silent capture & failing on GNOME Wayland | Verified Live |
| `TS-016` | P1 | All | Generic swallowed error message & silent idle state when OCR detects no text | Verified in Code |
| `TS-017` | P1 | All | Zero automated tests (0 Rust, 0 JS) and broken `npm run lint` (`exit 2`) | Verified Live |
| `TS-018` | P2 | Linux | High idle memory footprint (~393–411 MB RSS) for background tray utility | Verified Live |
| `TS-019` | P2 | All | Excessive Rust debug build cache (4.2 GB) & unused `cdylib`/`staticlib` targets | Verified Live |
| `TS-020` | P2 | All | No Content Security Policy (CSP) configured in `tauri.conf.json` | Verified in Code |
| `TS-021` | P2 | All | 10 npm dependency vulnerabilities (1 critical, 5 high, 4 moderate) | Verified Live |
| `TS-022` | P2 | All | Default `RUST_LOG` filter `"textshot=info"` silences all `textshot_lib` logs | Verified Live |
| `TS-023` | P2 | All | Missing Copy button, copy confirmation feedback, and desktop notifications | Verified Live |
| `TS-024` | P2 | All | Arabic/RTL text rendered LTR in monospace font without `dir="auto"` | Verified in Code |
| `TS-025` | P2 | All | Help/README reference removed language selector; missing single lang pack breaks all OCR | Verified Live |
| `TS-026` | P2 | All | Version mismatch across 5 files (`0.1.0`/`0.1.1`/`0.1.2`/`0.1.3`) & malformed `.deb` control | Verified Live |
| `TS-027` | P3 | All | Extensive dead/stub code, unused npm/Rust deps, 3 Clippy warnings | Verified Live |
| `TS-028` | P3 | All | Accessibility & UI polish gaps (16px targets, popover overlap, recorder Esc/Ctrl+Enter bugs, UTC time, 404 favicon, no dark mode) | Verified Live |
| `TS-029` | P3 | All | Panic-prone `.unwrap()` on `Mutex::lock()` and `default_window_icon()` | Verified in Code |
| `TS-030` | P3 | All | Unmerged fix branches (`fix/error-handling`, `fix/confidence-score`) and missing CI/CD workflows | Verified Live |

---

## P0 — Critical Issues

### TS-001 — Zero Global Keyboard Shortcuts (Requires Focused Window)
- **Severity:** P0
- **Affected Platform:** Linux (Wayland & X11), Windows, macOS
- **Description:** TextShot has no OS-level global shortcut registration. Users cannot trigger screen capture from another application or while TextShot is minimized/hidden.
- **Reproduction Steps:**
  1. Launch TextShot.
  2. Minimize TextShot (or focus another application).
  3. Press `Ctrl+Enter`.
- **Expected Behavior:** Pressing the configured global shortcut from any application triggers region selection, OCR, clipboard copy, and confirmation notification without opening the main window.
- **Actual Behavior:** Nothing happens. TextShot produces zero log output and never starts capture.
- **Evidence:** `docs/audit/evidence/live_behavior_audit.log` (Session 3: minimized `_NET_WM_STATE_HIDDEN`, `Ctrl+Return` produced `''` log output); `src-tauri/Cargo.toml` contains no global-shortcut crate/plugin.
- **Root Cause (Verified):** Shortcuts are implemented solely via WebView DOM `document.addEventListener("keydown", ...)` in `src/features/capture/components/CapturePanel.tsx:47-56`, which only receives events when the WebView window has OS focus. Additionally, Ubuntu 24.04 (GNOME 46) does not expose `org.freedesktop.portal.GlobalShortcuts`.
- **Relevant Source Files:** `src/features/capture/components/CapturePanel.tsx:47-56`, `src-tauri/Cargo.toml`, `src-tauri/src/lib.rs`
- **Proposed Solution:** Implement a cross-platform `GlobalShortcutProvider` trait: (1) XDG `GlobalShortcuts` portal (`ashpd`) for GNOME 48+/KDE/Hyprland, (2) official GNOME Custom Keybindings (`gsettings`) + `tauri-plugin-single-instance` (`textshot --capture`) for GNOME < 48 Wayland (Ubuntu 24.04), and (3) `tauri-plugin-global-shortcut` for X11/Windows/macOS.
- **Estimated Complexity:** High (3–5 days)
- **Acceptance Criteria:** Pressing the global shortcut while TextShot is minimized, hidden to tray, or unfocused launches region capture on GNOME Wayland (46 & 48+), X11, Windows, and macOS, copies OCR text to clipboard, and shows a desktop notification without stealing focus.

### TS-002 — Synchronous `capture_screen` IPC Command Blocks GTK/WebKit Main Thread
- **Severity:** P0
- **Affected Platform:** All (verified on Linux X11 & Wayland)
- **Description:** `capture_screen` is declared as a synchronous `fn`, causing Tauri v2 to run interactive screenshot capture and Tesseract OCR directly on the main UI thread.
- **Reproduction Steps:**
  1. Launch TextShot.
  2. Click **Capture Screen & OCR**.
  3. Observe the TextShot window while the screenshot portal is open.
- **Expected Behavior:** The button immediately switches to a disabled spinner (`Processing OCR...`) and the window remains responsive while capture and OCR execute on a worker thread.
- **Actual Behavior:** The entire window freezes; the button still renders `"Capture Screen & OCR"` (never paints the loading state) until capture + OCR completely finish.
- **Evidence:** `docs/audit/evidence/07_capture_state.png` (captured 2.5s after clicking Capture while `ashpd` portal was active — button still displays `"Capture Screen & OCR"` instead of `"Processing OCR..."`).
- **Root Cause (Verified):** `src-tauri/src/presentation/commands/capture.rs:47` declares `pub fn capture_screen(...)` (sync) instead of `pub async fn capture_screen(...)` + `tokio::task::spawn_blocking` for Tesseract. Furthermore, `screenshots_provider.rs:82` calls `runtime().block_on(...)` on the main thread.
- **Relevant Source Files:** `src-tauri/src/presentation/commands/capture.rs:46-59`, `src-tauri/src/infrastructure/capture/screenshots_provider.rs:8-14, 79-97`
- **Proposed Solution:** Convert `capture_screen` to `pub async fn capture_screen(...)`, await `ashpd` directly on Tauri's existing async runtime (removing the redundant `OnceLock` Tokio runtime), and run CPU-bound preprocessing + Tesseract inside `tauri::async_runtime::spawn_blocking`.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** UI immediately renders loading state upon clicking Capture; window remains movable/responsive during portal capture and OCR; zero `block_on` calls on main thread.

### TS-003 — System Tray "Take Screenshot" Never Updates UI and Ignores User Settings
- **Severity:** P0
- **Affected Platform:** All (verified on Linux)
- **Description:** Triggering capture from the system tray runs `run_capture(&app)`, which emits `"ocr-result"` and `"error"` events and reads `AppState.config`, but the frontend neither listens to those events nor syncs settings to the backend.
- **Reproduction Steps:**
  1. Launch TextShot, open Settings, disable **Auto-copy to clipboard**.
  2. Right-click System Tray icon -> click **Take Screenshot** and capture text.
- **Expected Behavior:** Capture respects `auto_copy: false` and displays the extracted text (or error) in the main window's `TextPreview`.
- **Actual Behavior:** Capture uses hardcoded `AppConfig::default()` (`auto_copy: true`) and writes to clipboard anyway; `TextPreview` remains blank because no frontend event listener exists.
- **Evidence:** `grep -rn "listen(" src/` returns 0 matches; `src-tauri/src/presentation/commands/capture.rs:35-39, 63-71`; `src-tauri/src/lib.rs:73-76` has no `update_settings` handler.
- **Root Cause (Verified):** Missing `listen("ocr-result", ...)` and `listen("error", ...)` in `CapturePanel.tsx`; missing `update_settings` IPC command and persistent config store in Rust.
- **Relevant Source Files:** `src-tauri/src/presentation/commands/capture.rs:35-72`, `src-tauri/src/lib.rs:45-76`, `src/features/capture/components/CapturePanel.tsx`
- **Proposed Solution:** Add `update_settings` command persisting to XDG/app config dir, load backend settings on startup via `getSettings()`, subscribe to `"ocr-result"`, `"ocr-started"`, and `"ocr-error"` events in `CapturePanel.tsx`, and use shared event constants (`presentation/events/mod.rs`).
- **Estimated Complexity:** Low (0.5–1 day)
- **Acceptance Criteria:** Tray capture respects all saved settings, updates `TextPreview` with text/confidence/errors, and triggers a desktop notification when window is hidden.

### TS-004 — Custom Keyboard Shortcuts UI & `Toggle Settings` (`Ctrl+,`) Are Completely Non-Functional
- **Severity:** P0
- **Affected Platform:** All (verified on Linux)
- **Description:** Recording a new shortcut in Settings -> Shortcuts saves to `localStorage` and updates the badge, but the new shortcut never triggers capture. `Ctrl+,` (Toggle Settings) also never works.
- **Reproduction Steps:**
  1. Open Settings -> Shortcuts tab.
  2. Click `Capture Screen` (`Ctrl+Enter`) and press `Ctrl+Shift+X`.
  3. Close Settings and press `Ctrl+Shift+X`.
  4. Press `Ctrl+,`.
- **Expected Behavior:** `Ctrl+Shift+X` starts capture; `Ctrl+,` toggles the Settings panel.
- **Actual Behavior:** Neither `Ctrl+Shift+X` nor `Ctrl+,` performs any action; `Ctrl+Enter` remains hardcoded.
- **Evidence:** `docs/audit/evidence/06_shortcut_recorded.png`, `docs/audit/evidence/08b_after_restart_shortcuts.png`, `docs/audit/evidence/04b_after_ctrl_comma_xtest.png`, and `live_behavior_audit.log` (`Log growth after Ctrl+Shift+x: 0 bytes`).
- **Root Cause (Verified):** `CapturePanel.tsx:31` calls `const { shortcuts, updateShortcut } = useShortcuts();` without calling `register()`, and hardcodes `(e.ctrlKey || e.metaKey) && e.key === "Enter"` in `CapturePanel.tsx:47-56`.
- **Relevant Source Files:** `src/features/capture/components/CapturePanel.tsx:31, 47-56`, `src/features/capture/hooks/useShortcuts.ts:56-75`
- **Proposed Solution:** Remove hardcoded `Ctrl+Enter` listener, wire `register({ capture: ..., settings: ... })` for in-app shortcuts, sync capture shortcut to the backend `GlobalShortcutProvider`, and pause active shortcut handling while `ShortcutRecorder` is recording.
- **Estimated Complexity:** Low (0.5 day for in-app; coupled with `TS-001` for global)
- **Acceptance Criteria:** Custom capture and settings shortcuts immediately take effect upon recording without restart; old binding stops firing; `Escape` cancels recording without binding `"Escape"`.

### TS-005 — Cancelling XDG Screenshot Portal Spawns Second `gnome-screenshot` Dialog
- **Severity:** P0
- **Affected Platform:** Linux (GNOME, KDE, Wayland/X11 desktops using XDG Portal)
- **Description:** When a user cancels the interactive XDG Desktop Portal screenshot dialog, TextShot treats cancellation as a portal failure and launches `gnome-screenshot --area` as a fallback — forcing the user to cancel twice.
- **Reproduction Steps:**
  1. Click **Capture Screen & OCR** on a desktop with XDG Screenshot Portal and `gnome-screenshot` installed (bundled as `.deb` dependency).
  2. Press `Escape` or click Cancel in the portal overlay.
- **Expected Behavior:** Capture aborts cleanly with no fallback dialog and no error alarm.
- **Actual Behavior:** `capture_interactive()` enters the `Err(portal_err)` branch and executes `try_cli_interactive()`, spawning `gnome-screenshot --area`.
- **Evidence:** Verified in `src-tauri/src/infrastructure/capture/screenshots_provider.rs:82-120`: `request.response()` returns `Err(ashpd::Error::Response(ResponseError::Cancelled))`, which is mapped to `AppError::ScreenCaptureFailed` at lines 112-115, triggering `try_cli_interactive()` at line 90.
- **Root Cause (Verified):** Failure to distinguish `ashpd::Error::Response(ResponseError::Cancelled)` (intentional user cancel) from portal unavailability (`D-Bus ServiceUnknown` / `NotSupported`).
- **Relevant Source Files:** `src-tauri/src/infrastructure/capture/screenshots_provider.rs:82-120`, `src-tauri/src/shared/errors.rs`
- **Proposed Solution:** Add `AppError::CaptureCancelled` variant; match `ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)` and return `Err(AppError::CaptureCancelled)` immediately without running CLI fallback. Only invoke CLI fallback when the portal interface is absent or unsupported.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** Cancelling portal capture returns `CaptureCancelled` within 100 ms, spawns zero CLI tools, and restores idle UI cleanly (no alarming red error).

### TS-006 — Hard-Coded Linux-Only Dependencies Prevent Windows & macOS Builds
- **Severity:** P0
- **Affected Platform:** Windows 10/11, macOS (Apple Silicon & Intel)
- **Description:** The backend unconditionally compiles Linux-specific crates (`ashpd`) and invokes Linux CLI screenshot tools, while dynamically linking system `libtesseract.so.5`.
- **Reproduction Steps:** Attempt `cargo check` on Windows or macOS (or inspect `src-tauri/Cargo.toml` and `screenshots_provider.rs`).
- **Expected Behavior:** Platform-specific dependencies are isolated behind `#[cfg(target_os = ...)]` adapters and traits so the project compiles and packages cleanly on Linux, Windows, and macOS.
- **Actual Behavior:** `ashpd` (Linux D-Bus/Wayland portal) is an unconditional dependency in `Cargo.toml:25` and imported unconditionally in `screenshots_provider.rs:101, 139`; `tauri.conf.json` bundles only `["deb", "appimage"]`; `leptess` requires system `libtesseract` + `libleptonica` + `libclang`.
- **Evidence:** `src-tauri/Cargo.toml:15-27`, `src-tauri/tauri.conf.json:24-37`, `ldd` output showing dynamic link to `libtesseract.so.5` and `liblept.so.5`.
- **Root Cause (Verified):** Architecture lacks OS-gated platform adapter modules and conditional Cargo target dependencies.
- **Relevant Source Files:** `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/src/infrastructure/capture/screenshots_provider.rs`, `src-tauri/src/infrastructure/ocr/tesseract_provider.rs`
- **Proposed Solution:** Refactor platform integrations behind traits (`ScreenCaptureProvider`, `GlobalShortcutProvider`, `OcrEngine`, `NotificationProvider`, `AutostartProvider`) with `#[cfg(target_os = "linux" | "windows" | "macos")]` modules (detailed in `CROSS-PLATFORM-STRATEGY.md`).
- **Estimated Complexity:** High (2–3 weeks for full verified 3-OS parity)
- **Acceptance Criteria:** CI builds, passes unit/integration tests, and produces signed installers on Linux (`.deb`/`.AppImage`), Windows (`.msi`/`.exe`), and macOS (`.dmg`), followed by real native runtime testing on each OS.

---

## P1 — Major Reliability, Accuracy, Security & Usability Issues

### TS-007 — Closing Main Window (`X`) Terminates App Instead of Hiding to System Tray
- **Severity:** P1
- **Affected Platform:** Linux, Windows, macOS (verified live on Linux Wayland)
- **Description:** Clicking the window close button exits the process and destroys the system tray icon, breaking background operation.
- **Reproduction Steps:** Launch TextShot -> click the window's Close (`X`) button -> inspect running processes and tray icon.
- **Expected Behavior:** Window hides to tray (with optional "Quit on close" preference); tray icon and global shortcut remain active in the background.
- **Actual Behavior:** Process terminates immediately (`returncode=0`) and tray icon disappears.
- **Evidence:** Live Wayland AT-SPI test (`[T4] After clicking window Close (X): process exited=True (returncode=0)`); `src-tauri/src/lib.rs` registers no `on_window_event(WindowEvent::CloseRequested)`.
- **Root Cause (Verified):** Missing `CloseRequested` interception calling `api.prevent_close()` and `window.hide()`, plus tray `"show"` handler calling only `unminimize()`/`set_focus()` without `window.show()`.
- **Relevant Source Files:** `src-tauri/src/lib.rs:25-72`
- **Proposed Solution:** Intercept `WindowEvent::CloseRequested` to hide (or destroy WebView to reclaim ~370 MB RAM!) when background-mode is enabled; update Tray `"show"` to recreate/show + unminimize + focus window; keep `"Quit"` for explicit exit.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** Clicking `X` keeps TextShot running in tray; clicking tray **Show Window** restores the window; clicking tray **Quit** exits cleanly with code `0`.

### TS-008 — General Settings Are Not Persisted Across App Restarts
- **Severity:** P1
- **Affected Platform:** All (verified live on Linux)
- **Description:** Toggling Auto-copy, Show confidence score, or Save screenshot is lost immediately when the app restarts.
- **Reproduction Steps:** Open Settings -> toggle all 3 switches -> Quit via Tray -> relaunch TextShot -> open Settings.
- **Expected Behavior:** All modified settings persist across restarts.
- **Actual Behavior:** All 3 switches revert to `defaultSettings` (`true`, `true`, `false`).
- **Evidence:** Side-by-side screenshots `docs/audit/evidence/04_settings_toggled.png` vs `docs/audit/evidence/08_after_restart_settings.png`.
- **Root Cause (Verified):** `CapturePanel.tsx:30` stores settings only in transient React `useState(defaultSettings)` with no disk storage or backend sync.
- **Relevant Source Files:** `src/features/capture/components/CapturePanel.tsx:16-30`, `src-tauri/src/shared/config.rs`, `src-tauri/src/presentation/commands/capture.rs:74-82`
- **Proposed Solution:** Persist `AppConfig` atomically as JSON in `app.path().app_config_dir()/settings.json` (or via `tauri-plugin-store`), load on startup, and expose validated `get_settings` / `update_settings` IPC commands.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** All settings survive app quit/relaunch and OS reboot; corrupted config files safely fall back to defaults with a logged warning.

### TS-009 — "Save Screenshot to Pictures" Setting Toggle Is a Non-Functional Stub
- **Severity:** P1
- **Affected Platform:** All
- **Description:** The Settings panel presents a prominent "Save screenshot to Pictures" toggle that does nothing when enabled.
- **Reproduction Steps:** Enable "Save screenshot to Pictures" -> capture a screen region -> inspect `~/Pictures`.
- **Expected Behavior:** Either saves the captured PNG to `~/Pictures/TextShot/` with a timestamped filename, or the toggle is removed until implemented.
- **Actual Behavior:** `save_screenshot` is never sent to `captureScreen()` and Rust deletes every screenshot immediately after OCR.
- **Evidence:** `CapturePanel.tsx:37` calls `captureScreen(settings.auto_copy)` (omitting `save_screenshot`); `screenshots_provider.rs:127-129` unconditionally removes the screenshot file.
- **Root Cause (Verified):** Feature UI was added without backend implementation.
- **Relevant Source Files:** `src/features/capture/components/SettingsPanel.tsx:177`, `src/features/capture/components/CapturePanel.tsx:37, 78-80`, `src-tauri/src/presentation/commands/capture.rs`
- **Proposed Solution:** Pass `save_screenshot` via unified backend `AppConfig` and write PNG atomically to `dirs::picture_dir()/TextShot/textshot_YYYYMMDD_HHMMSS.png` with `0600` permissions when enabled (default OFF for privacy).
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** When OFF, zero screenshots remain on disk; when ON, PNG is saved to the configured Pictures subfolder and surfaced via toast/open-folder action.

### TS-010 — Poor Baseline OCR Accuracy (8.24% CER) & High Latency (438 ms)
- **Severity:** P1
- **Affected Platform:** All (empirically benchmarked on Linux Tesseract 5.3.4)
- **Description:** Current OCR runs raw un-preprocessed screenshots through 4 simultaneous `tessdata_fast` models (`eng+ara+fra+spa`) at default PSM 3 with 0 DPI metadata.
- **Reproduction Steps:** Run `python3 tests/ocr-benchmark/run_benchmark.py` against the 20-fixture dataset.
- **Expected Behavior:** CER < 2.5% across UI/code/tables/Arabic/dark-mode screenshots and mean latency < 300 ms.
- **Actual Behavior:** Baseline mean CER is **8.24%** (WER **16.17%**), with catastrophic failures on tables (**76.78% CER**), colored banners (**33.54% CER**), mixed Arabic/English (**24.51% CER**), and dark code (**999 ms**, 3.97% CER).
- **Evidence:** `tests/ocr-benchmark/results.json` and `docs/audit/OCR-BENCHMARK.md`.
- **Root Cause (Verified):** (1) Zero image preprocessing (no dark-mode inversion, contrast boost, upscaling, or border padding); (2) no DPI hint (`70 DPI` fallback); (3) PSM 3 splits tabular layouts incorrectly; (4) loading 4 languages simultaneously slows inference by 2.4× and adds cross-language confusion; (5) Ubuntu's 2019 `tessdata_fast` models (`1.4 MB` Arabic) are far weaker than `tessdata_best` (`13 MB` Arabic).
- **Relevant Source Files:** `src-tauri/src/infrastructure/ocr/tesseract_provider.rs:18-42`, `src-tauri/src/shared/config.rs:11`
- **Proposed Solution:** Add a pure-Rust `image` preprocessing pipeline (auto-invert dark mode, autocontrast, 2–3× Lanczos upscale, subtle unsharp, 20–24px white padding, DPI=300), smart PSM selection, targeted language selection (default `eng`, user-selectable + quick presets like `eng+ara`), and `tessdata_best` models.
- **Estimated Complexity:** Medium (2–3 days)
- **Acceptance Criteria:** Re-running `tests/ocr-benchmark/run_benchmark.py` achieves mean CER ≤ 2.5%, English CER ≤ 1.0%, Table CER ≤ 2.0%, and mean latency ≤ 300 ms.

### TS-011 — `normalize_text()` Destroys Code Indentation & Leaves Invisible BiDi Control Characters
- **Severity:** P1
- **Affected Platform:** All
- **Description:** Post-processing trims leading whitespace from every line and leaves Tesseract's injected Unicode BiDi markers (`U+200E`, `U+200F`) in mixed Arabic/English output.
- **Reproduction Steps:** OCR an indented Rust/Python code snippet or mixed Arabic+English sentence.
- **Expected Behavior:** Leading indentation (relative to common minimum indent) is preserved in code/tables; trailing whitespace is trimmed; stray invisible LRM/RLM control chars are cleaned.
- **Actual Behavior:** Every line starts at column 0 (`line.trim()`), breaking Python syntax and Markdown/code indentation; mixed Arabic/English contains 5–11 invisible `U+200E`/`U+200F` characters per snippet.
- **Evidence:** `src-tauri/src/application/use_cases/ocr_processing.rs:1-8`; benchmark BiDi inspection (`03_mixed_arabic_english` had 11 LRM/RLM chars, stripping reduced CER from 23.53% to 16.67%).
- **Root Cause (Verified):** Naive `line.trim()` instead of `line.trim_end()` + common-indent dedent; no BiDi control-character sanitization.
- **Relevant Source Files:** `src-tauri/src/application/use_cases/ocr_processing.rs:1-8`
- **Proposed Solution:** Preserve relative leading indentation (`trim_end()` + common-prefix dedent for code/table mode), strip stray `U+200E`/`U+200F` markers unless requested, and offer single-line vs multiline/code extraction modes.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** Unit tests verify Python/Rust indentation preservation, trailing-space removal, and BiDi cleanup with 100% pass rate.

### TS-012 — Outbound HTTPS Request to Google Fonts on Every App Launch
- **Severity:** P1 (Security & Privacy / Offline Operation)
- **Affected Platform:** All (verified live on Linux)
- **Description:** `src/index.css` imports Inter from `https://fonts.googleapis.com`, causing WebKitGTK to make external network requests on every launch.
- **Reproduction Steps:** Launch TextShot and inspect sockets via `ss -tunap | grep WebKit`.
- **Expected Behavior:** Zero outbound network traffic; 100% offline desktop operation with bundled or system fonts.
- **Actual Behavior:** `WebKitNetworkProcess` establishes an active TCP/443 connection to Google (`172.217.20.106:443`).
- **Evidence:** Live socket capture during production test: `tcp ESTAB 0 0 192.168.1.145:57494 172.217.20.106:443 users:(("WebKitNetworkPr",pid=40624,fd=25))`.
- **Root Cause (Verified):** `src/index.css:1`: `@import url("https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap");`.
- **Relevant Source Files:** `src/index.css:1`, `src-tauri/tauri.conf.json`
- **Proposed Solution:** Remove the remote `@import`, bundle `@fontsource-variable/inter` locally (or use native system UI font stack), and enforce a strict offline CSP (`default-src 'self'`).
- **Estimated Complexity:** Low (0.25 day)
- **Acceptance Criteria:** Running TextShot with network monitoring shows zero outbound DNS or TCP connections; UI renders identically offline.

### TS-013 — Predictable `/tmp/textshot_<pid>.png` Temp File Race & Symlink Vulnerability
- **Severity:** P1 (Security & Reliability)
- **Affected Platform:** Linux (CLI fallback capture)
- **Description:** `try_cli_interactive()` writes screenshots to a predictable filename in world-writable `/tmp`.
- **Reproduction Steps:** Inspect `src-tauri/src/infrastructure/capture/screenshots_provider.rs:16-48` or trigger two concurrent CLI captures.
- **Expected Behavior:** Temporary screenshots use an unpredictable, private directory (`0700`) or `tempfile::Builder` with `O_CREAT | O_EXCL` (`0600`) and guaranteed RAII deletion.
- **Actual Behavior:** Predictable path `/tmp/textshot_<pid>.png` allows symlink/TOCTOU attacks by local users on multi-user systems, exposes sensitive screenshots with default umask (`0644`), and causes concurrent captures to overwrite each other.
- **Evidence:** `screenshots_provider.rs:17-21`: `p.push(format!("textshot_{}.png", std::process::id()))`.
- **Root Cause (Verified):** Manual temp path construction using only PID instead of `tempfile::NamedTempFile` in a private user runtime dir (`$XDG_RUNTIME_DIR/textshot`).
- **Relevant Source Files:** `src-tauri/src/infrastructure/capture/screenshots_provider.rs:16-51`
- **Proposed Solution:** Use `tempfile::Builder::new().prefix("ts_").suffix(".png").tempfile_in(private_runtime_dir)` (mode `0600`, auto-deleted on `Drop` even on panic/error).
- **Estimated Complexity:** Low (0.25 day)
- **Acceptance Criteria:** Temp files are created with `0600` permissions in `$XDG_RUNTIME_DIR` (or `0700` private dir) with random names and verified removed on both success and failure paths.

### TS-014 — No Concurrency Guard on Rapid/Concurrent Captures
- **Severity:** P1
- **Affected Platform:** All
- **Description:** Rapidly pressing `Ctrl+Enter` or clicking System Tray "Take Screenshot" multiple times spawns concurrent capture threads and overlapping portal requests.
- **Reproduction Steps:** Focus TextShot -> press `Ctrl+Enter` twice rapidly (or click Tray "Take Screenshot" twice).
- **Expected Behavior:** Subsequent capture triggers while a capture is in progress are cleanly ignored (or rejected with `CaptureInProgress`).
- **Actual Behavior:** `CapturePanel.tsx:48-53` ignores `loading`; `lib.rs:51-54` spawns unbounded OS threads with no lock.
- **Evidence:** Code verification at `CapturePanel.tsx:47-56` and `lib.rs:46-55`.
- **Root Cause (Verified):** Missing backend `AtomicBool` in-flight guard and missing frontend `loadingRef` check.
- **Relevant Source Files:** `src-tauri/src/lib.rs:46-55`, `src-tauri/src/presentation/commands/capture.rs`, `src/features/capture/components/CapturePanel.tsx:47-56`
- **Proposed Solution:** Add `capture_in_progress: AtomicBool` in `AppState` with RAII drop guard (`compare_exchange(false, true, ...)`), returning `AppError::CaptureInProgress` if already active.
- **Estimated Complexity:** Low (0.25 day)
- **Acceptance Criteria:** Automated concurrency test proves only 1 capture runs at a time even under 10 simultaneous invocations; flag always resets on error/cancel/panic.

### TS-015 — Tray "Take Screenshot" Attempts to Unminimize & Focus Main Window Before Capture
- **Severity:** P1
- **Affected Platform:** Linux (X11 & Wayland)
- **Description:** Clicking "Take Screenshot" in the system tray explicitly calls `window.unminimize()` and `window.set_focus()` right before starting capture.
- **Reproduction Steps:** Minimize TextShot -> click Tray -> **Take Screenshot**.
- **Expected Behavior:** Capture happens silently without raising TextShot's window (so TextShot never occludes the target text).
- **Actual Behavior:** On X11/other WMs, TextShot pops up over the screen the user wants to capture; on GNOME Wayland, Mutter ignores the focus request (`_NET_WM_STATE_HIDDEN` remains set).
- **Evidence:** `src-tauri/src/lib.rs:46-50`; live test Session 3 log (`Window state after Tray 'Take Screenshot': _NET_WM_STATE_HIDDEN`).
- **Root Cause (Verified):** Erroneous `unminimize()`/`set_focus()` block in the `"capture"` tray branch (likely copied from `"show"`).
- **Relevant Source Files:** `src-tauri/src/lib.rs:46-55`
- **Proposed Solution:** Remove `unminimize()`/`set_focus()` from the `"capture"` action; if the main window is currently visible and user enabled "Hide window during capture", hide it before capture and optionally restore afterward.
- **Estimated Complexity:** Low (0.25 day)
- **Acceptance Criteria:** Tray and global-shortcut captures never raise or flash the main TextShot window.

### TS-016 — Generic Swallowed Errors & Silent Failure When OCR Detects No Text
- **Severity:** P1
- **Affected Platform:** All
- **Description:** Any failure (missing Tesseract, missing language pack, clipboard error, permission denied) displays `"Capture failed or was cancelled"`, and empty OCR results silently show the idle placeholder.
- **Reproduction Steps:** Capture a blank solid-color region, or remove a language pack and capture.
- **Expected Behavior:** Distinct, actionable error messages per failure class (`No text detected`, `Tesseract language pack missing`, `Clipboard write failed`, `Permission denied`), and silent neutral state on user cancel.
- **Actual Behavior:** Empty OCR clears `text` to `""` and renders `"Captured text will appear here"` with zero feedback; all errors show `"Capture failed or was cancelled"`.
- **Evidence:** `CapturePanel.tsx:40-42` (`catch { setError("Capture failed or was cancelled"); }`); `TextPreview.tsx:20-39` (`text ? ... : "Captured text will appear here"`). Note: unmerged branch `fix/error-handling` partially attempted to address this.
- **Root Cause (Verified):** Untyped `catch {}` discarding backend error; missing `NoTextDetected` state handling.
- **Relevant Source Files:** `src/features/capture/components/CapturePanel.tsx:33-45`, `src/features/capture/components/TextPreview.tsx:16-40`, `src-tauri/src/presentation/commands/capture.rs:14-44`
- **Proposed Solution:** Return typed error enum `{ code, message, remediation }` from Rust; distinguish `CaptureCancelled` (silent reset), `NoTextDetected` (helpful non-alarming empty state), and fatal errors (actionable banner with fix steps).
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** Each error condition renders its specific actionable message; capturing a blank image shows "No text detected in selected region".

### TS-017 — Zero Automated Test Coverage & Broken Lint Script
- **Severity:** P1
- **Affected Platform:** All
- **Description:** The repository contains zero unit, integration, or UI tests, and `npm run lint` fails immediately.
- **Reproduction Steps:** Run `cd src-tauri && cargo test` and `npm run lint`.
- **Expected Behavior:** Automated Rust and TypeScript test suites pass and linter enforces code quality.
- **Actual Behavior:** `cargo test` reports `0 passed; 0 failed` across all targets; `npm run lint` exits with code `2` (`ESLint: 6.4.0. ESLint couldn't find a configuration file`).
- **Evidence:** Live command output from Step 3 (`CARGO_TEST_EXIT=0` with `running 0 tests`; `LINT_EXIT=2`).
- **Root Cause (Verified):** No `#[cfg(test)]` modules, no Vitest/Jest setup, no `eslint` in `devDependencies`, and no `eslint.config.js`.
- **Relevant Source Files:** `package.json:11`, `src-tauri/src/`
- **Proposed Solution:** Add ESLint v9 flat config + Vitest + React Testing Library for frontend, Rust unit/integration tests + OCR regression test suite (using `tests/ocr-benchmark/`), and wire into GitHub Actions CI.
- **Estimated Complexity:** Medium (2–3 days)
- **Acceptance Criteria:** `npm run lint`, `npm test`, and `cargo test` all pass in CI with ≥75% coverage on core logic and automated OCR CER regression checks.

---

## P2 — Important Improvements

### TS-018 — High Idle Memory Footprint (~393–411 MB RSS) for a Background Utility
- **Severity:** P2
- **Affected Platform:** Linux (WebKitGTK)
- **Description:** Idle TextShot consumes ~393–411 MB RSS (`textshot` ~159 MB + `WebKitWebProcess` ~164–199 MB + `WebKitNetworkProcess` ~55–63 MB) even when minimized or unused.
- **Reproduction Steps:** Launch production TextShot binary, wait 5s, sum RSS of process + WebKit children.
- **Expected Behavior:** Background tray daemon consumes < 30–50 MB RSS when the main window is hidden.
- **Actual Behavior:** Measured `392.6–411.1 MB` RSS continuously while idle.
- **Evidence:** Live measurements (`prod_x11_launch`: `411.1 MB`; Wayland 3-run mean: `392.9 MB`; 5s settled: `392.7 MB`).
- **Root Cause (Verified):** Keeping the WebKitGTK WebView alive permanently while hidden to tray retains full browser renderer + network processes in RAM.
- **Relevant Source Files:** `src-tauri/src/lib.rs`, `src-tauri/tauri.conf.json`
- **Proposed Solution:** Destroy the `main` WebView window on close/hide (keeping the Tauri Rust app + tray + global shortcut alive in pure Rust, ~15–25 MB RSS) and recreate the WebView lazily only when the user opens "Show Window" or "Settings".
- **Estimated Complexity:** Medium (1–2 days)
- **Acceptance Criteria:** Background idle RSS drops from ~395 MB to ≤ 35 MB when window is closed to tray; window reopens in < 250 ms.

### TS-019 — Excessive Rust Build Cache (~4.2 GB) & Unused `cdylib`/`staticlib` Targets
- **Severity:** P2
- **Affected Platform:** All (reproduced `ENOSPC` on Linux dev host)
- **Description:** Running `cargo test` + `cargo clippy` expands `src-tauri/target` to **4.2 GB** (`3.5 GB` deps, `504 MB` build, `238 MB` incremental), exhausting disk space on typical developer partitions.
- **Reproduction Steps:** Run `cd src-tauri && cargo test && cargo clippy --all-targets` and measure `du -sh target`.
- **Expected Behavior:** Dev build cache stays under ~1.5 GB.
- **Actual Behavior:** Reached `4.2 GB` and failed with `No space left on device (os error 28)`.
- **Evidence:** Live build output in Step 3 (`4.2G target`, `3.5G debug/deps`, `504M debug/build`, `238M debug/incremental`).
- **Root Cause (Verified):** `Cargo.toml:10` builds `crate-type = ["lib", "cdylib", "staticlib"]` (mobile artifacts unnecessary on desktop), full DWARF debug info (`debug = 2`) for 540 transitive crates, and `leptess` pulling `bindgen` + `clang-sys`.
- **Relevant Source Files:** `src-tauri/Cargo.toml:8-10, 29-33`
- **Proposed Solution:** Restrict `crate-type = ["lib"]` (or gate mobile types), add `[profile.dev] debug = "line-tables-only"` and `[profile.dev.package."*"] debug = false`, remove unused `sha2`, and document `sccache` / `cargo-sweep` in developer docs.
- **Estimated Complexity:** Low (0.25 day)
- **Acceptance Criteria:** Clean `cargo test && cargo clippy` keeps `target/debug` ≤ 1.6 GB (≥60% reduction).

### TS-020 — No Content Security Policy (CSP) Configured in `tauri.conf.json`
- **Severity:** P2 (Security)
- **Affected Platform:** All
- **Description:** `tauri.conf.json` omits `app.security.csp`, leaving WebView security posture unhardened and allowing external network origins (e.g. Google Fonts).
- **Reproduction Steps:** Inspect `src-tauri/tauri.conf.json`.
- **Expected Behavior:** Explicit restrictive CSP (`default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' asset: data: blob:; font-src 'self'; connect-src ipc: http://ipc.localhost`).
- **Actual Behavior:** No `security` section exists in `tauri.conf.json`.
- **Evidence:** `src-tauri/tauri.conf.json:1-40`; live outbound request to `fonts.googleapis.com` succeeded unhindered.
- **Root Cause (Verified):** `app.security.csp` was never configured.
- **Relevant Source Files:** `src-tauri/tauri.conf.json`
- **Proposed Solution:** Add strict offline CSP to `tauri.conf.json` after removing external Google Fonts (`TS-012`).
- **Estimated Complexity:** Low (0.25 day)
- **Acceptance Criteria:** WebView blocks any external `http://`/`https://` resource loads; app functions 100% cleanly with zero CSP console violations.

### TS-021 — 10 Known npm Dependency Vulnerabilities (1 Critical, 5 High, 4 Moderate)
- **Severity:** P2 (Security)
- **Affected Platform:** All (build & frontend bundle)
- **Description:** `npm audit` reports 10 vulnerabilities across `zod`, `browserslist`, `postcss`, `nanoid`, `source-map-js`, `esbuild`/`vite`, `postcss-selector-parser`, `semver`, and `baseline-browser-mapping`.
- **Reproduction Steps:** Run `npm audit`.
- **Expected Behavior:** Zero high/critical advisories in production and dev dependencies.
- **Actual Behavior:** `10 vulnerabilities (4 moderate, 5 high, 1 critical)`; `zod` (high, `GHSA-mrhx-c7xc-m3w5`) is even unused in source code.
- **Evidence:** Full `npm audit` output captured in Step 3.
- **Root Cause (Verified):** Outdated `package-lock.json`, Vite 5 (`esbuild <= 0.24.2`), and unused `zod` v3.
- **Relevant Source Files:** `package.json`, `package-lock.json`
- **Proposed Solution:** Remove unused `zod` and `zustand`, upgrade Vite to v6+/v7+, run `npm audit fix`, and add `npm audit` + `cargo audit` to CI.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** `npm audit --audit-level=moderate` exits `0`.

### TS-022 — Default `RUST_LOG` Filter (`"textshot=info"`) Silences All Application Logs
- **Severity:** P2
- **Affected Platform:** All (verified live on Linux)
- **Description:** Default `tracing_subscriber` filter targets crate `textshot`, while all library modules log under `textshot_lib`.
- **Reproduction Steps:** Launch TextShot with `RUST_LOG` unset and trigger capture.
- **Expected Behavior:** Structured `INFO` logs appear for startup, capture, OCR, and errors.
- **Actual Behavior:** Zero `textshot_lib` log lines are printed.
- **Evidence:** `docs/audit/evidence/default_log_check.log` (contains only `libEGL` warnings, zero `textshot_lib` entries); `src-tauri/src/lib.rs:21` vs `src-tauri/Cargo.toml:9`.
- **Root Cause (Verified):** Mismatch between library crate name (`textshot_lib`) and default filter string (`"textshot=info"`).
- **Relevant Source Files:** `src-tauri/src/lib.rs:18-24`
- **Proposed Solution:** Change default filter to `"textshot_lib=info,textshot=info"`, emit startup diagnostic log (version, OS, display server, available languages), and never log raw OCR text content (privacy).
- **Estimated Complexity:** Trivial (15 min)
- **Acceptance Criteria:** Running with unset `RUST_LOG` emits clean operational `INFO` logs without leaking captured text.

### TS-023 — Missing Manual Copy Button, Copy Confirmation Toast, and Desktop Notifications
- **Severity:** P2
- **Affected Platform:** All (verified live on Linux)
- **Description:** Users receive no visual or OS notification confirming clipboard copy, and disabling Auto-copy leaves no Copy button in the UI.
- **Reproduction Steps:** Inspect `01_main_window.png` and `TextPreview.tsx`; trigger capture with Auto-copy OFF or while minimized.
- **Expected Behavior:** One-click Copy button + Clear button in Output header, inline "Copied!" badge, and lightweight native desktop notification on background capture (`"Copied 142 characters to clipboard"`).
- **Actual Behavior:** No Copy button (`useClipboard.ts` is unused), no toast, and no `tauri-plugin-notification` integration.
- **Evidence:** `docs/audit/evidence/01_main_window.png`, `src/features/capture/components/TextPreview.tsx`, `src/shared/hooks/useClipboard.ts` (unused).
- **Root Cause (Verified):** Features not wired into UI or Rust backend.
- **Relevant Source Files:** `src/features/capture/components/TextPreview.tsx`, `src/shared/hooks/useClipboard.ts`, `src-tauri/Cargo.toml`
- **Proposed Solution:** Add `tauri-plugin-notification` (configurable in Settings, privacy-safe summary without leaking sensitive text by default), wire `useClipboard` to an explicit Copy button in `TextPreview`, and show brief confirmation feedback.
- **Estimated Complexity:** Low (1 day)
- **Acceptance Criteria:** Background capture posts a lightweight OS notification; Output panel provides one-click Copy with `"Copied"` feedback.

### TS-024 — Arabic & RTL Bidirectional Text Renders Poorly in `TextPreview`
- **Severity:** P2
- **Affected Platform:** All
- **Description:** Extracted text is displayed inside `<pre className="font-mono ...">` with no `dir="auto"`, breaking Arabic reading direction, punctuation placement, and shaping readability.
- **Reproduction Steps:** Inspect `src/features/capture/components/TextPreview.tsx:29-31` and render Arabic/mixed text.
- **Expected Behavior:** Automatic per-paragraph direction (`dir="auto"`), crisp Arabic-capable sans font for prose, and monospace toggle for code.
- **Actual Behavior:** Left-aligned LTR rendering in monospace font regardless of script.
- **Evidence:** `src/features/capture/components/TextPreview.tsx:29-31`.
- **Root Cause (Verified):** Missing `dir="auto"` attribute and unconditional `font-mono` styling.
- **Relevant Source Files:** `src/features/capture/components/TextPreview.tsx:29-31`
- **Proposed Solution:** Add `dir="auto"` (and `unicode-bidi: plaintext` for multiline mixed text), use sans-serif for natural prose / monospace when code mode is active, and make preview editable (`<textarea>` or edit toggle).
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** Pure Arabic aligns RTL with proper punctuation; mixed Arabic+English renders cleanly without reversed punctuation.

### TS-025 — Stale Help/README Language Guidance & Fragile 4-Language Pack Requirement
- **Severity:** P2
- **Affected Platform:** All (verified live on Linux)
- **Description:** Commit `1159bef` removed the OCR language selector and hardcoded `"eng+ara+fra+spa"`, yet Help and README still instruct users to change language in Settings, and missing any 1 of the 4 packs causes *all* OCR to fail.
- **Reproduction Steps:** Open Help panel (`02_help_panel.png` / `HelpPanel.tsx:96, 140`); or uninstall `tesseract-ocr-spa` and attempt English OCR.
- **Expected Behavior:** Language selector lets users choose 1–2 active languages (default `eng`, quick switch to `ara` or `eng+ara`); backend checks installed `tessdata` and gracefully filters unavailable languages instead of crashing.
- **Actual Behavior:** `LepTess::new(None, "eng+ara+fra+spa")` fails completely if any single language file is missing; Help panel instructs users to use a non-existent Settings dropdown.
- **Evidence:** `HelpPanel.tsx:96, 140`, `README.md:107`, `tesseract_provider.rs:19`, `config.rs:11`.
- **Root Cause (Verified):** Incomplete cleanup during commit `1159bef` and lack of installed-language discovery.
- **Relevant Source Files:** `src/features/capture/components/HelpPanel.tsx`, `src/features/capture/components/SettingsPanel.tsx`, `src-tauri/src/infrastructure/ocr/tesseract_provider.rs`, `README.md`
- **Proposed Solution:** Add `list_available_languages` command inspecting installed tessdata/native OS languages, restore a clean multi-select/preset language picker in Settings + quick bar, and validate requested languages before init.
- **Estimated Complexity:** Low (1 day)
- **Acceptance Criteria:** App runs cleanly even with only `eng` installed; UI only offers available (or downloadable) languages; Help & README match actual UI.

### TS-026 — Version Drift Across 5 Files & Malformed `.deb` Package Metadata
- **Severity:** P2
- **Affected Platform:** All (packaging verified on Linux `.deb`)
- **Description:** Application version disagrees across `package.json` (`0.1.0`), `Cargo.toml` (`0.1.2`), `tauri.conf.json` (`0.1.3`), `HelpPanel.tsx` (`v0.1.1`), and `README.md` (`0.1.2`/`0.1.0`). The generated `.deb` control file has `Maintainer: textshot` (missing email) and `Description: (none)`.
- **Reproduction Steps:** Inspect manifests and run `dpkg-deb -I textshot_0.1.3_amd64.deb`.
- **Expected Behavior:** Single source of truth for version (read dynamically in UI via `@tauri-apps/api/app` `getVersion()`) and valid Debian/RPM/MSI/DMG metadata.
- **Actual Behavior:** Four conflicting version numbers and `(none)` package long description.
- **Evidence:** `dpkg-deb -I` output in Step 3; `HelpPanel.tsx:151`; `package.json:4`; `Cargo.toml:3`; `tauri.conf.json:4`.
- **Root Cause (Verified):** Manual version edits without release script or `getVersion()` API call.
- **Relevant Source Files:** `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src/features/capture/components/HelpPanel.tsx:151`, `README.md`
- **Proposed Solution:** Sync versions via a release script, display `getVersion()` in HelpPanel, and populate `bundle.shortDescription`, `bundle.longDescription`, and proper `authors` email in `Cargo.toml`/`tauri.conf.json`.
- **Estimated Complexity:** Trivial (0.25 day)
- **Acceptance Criteria:** All manifests match; `lintian` reports zero metadata errors on `.deb`; UI dynamically shows compiled version.

---

## P3 — Polish, Dead Code & Maintenance Issues

### TS-027 — Extensive Dead/Stub Code, Unused Dependencies & Clippy Warnings
- **Severity:** P3
- **Affected Platform:** All
- **Description:** Leftover scaffolding from the abandoned continuous-monitoring design clutters both Rust and TypeScript codebases, alongside 3 `cargo clippy` warnings.
- **Reproduction Steps:** Inspect unused symbols and run `cargo clippy --all-targets`.
- **Expected Behavior:** Lean codebase with zero unused crates/packages, zero dead stubs, and zero Clippy warnings (`-D warnings`).
- **Actual Behavior:** Unused Rust (`MonitoringSession`, `MonitoringStatusDTO`, `TauriClipboardProvider`, `FilePersistence`, `compute_sha256`, `sha2`, `EVENT_OCR_RESULT`), unused TS (`zod`, `zustand`, `Badge.tsx`, `Button.tsx`, `useClipboard.ts`, `constants/index.ts`, `getSettings`), and 3 `new_without_default` Clippy warnings.
- **Evidence:** Source audit + `cargo clippy` output in Step 3.
- **Root Cause (Verified):** Product pivot from continuous monitoring to on-demand capture without cleanup.
- **Relevant Source Files:** `src-tauri/Cargo.toml`, `package.json`, `src-tauri/src/domain/`, `src-tauri/src/application/`, `src-tauri/src/infrastructure/`, `src/shared/`
- **Proposed Solution:** Remove dead monitoring DTOs/stubs and unused deps (`sha2`, `zod` unless used for IPC schema validation, `zustand` unless adopted for store); add `Default` impls; enforce `cargo clippy -- -D warnings`.
- **Estimated Complexity:** Low (0.5 day)
- **Acceptance Criteria:** `cargo clippy --all-targets -- -D warnings` passes with 0 warnings; no unused dependencies in `Cargo.toml` or `package.json`.

### TS-028 — UI/UX Polish & Accessibility Gaps
- **Severity:** P3
- **Affected Platform:** All (verified live via screenshots)
- **Description:** Multiple small UX and a11y flaws: (a) `?` and `⚙` buttons are 16×16 px with zero padding (`box=576..593, 96..113`); (b) Help and Settings popovers cover the primary Capture CTA button; (c) `Escape` while recording a shortcut both saves `"Escape"` and closes Settings; (d) `Ctrl+Enter` while recording triggers capture; (e) `format_timestamp()` uses UTC; (f) missing `public/icon.png` (404); (g) no dark theme despite `surface.dark` token; (h) unstable inline `onToggle` callbacks churn document event listeners on every render.
- **Reproduction Steps:** Inspect `01_main_window.png`, `02_help_panel.png`, `03_settings_general.png`, `06_shortcut_recorded.png`, and `SettingsPanel.tsx`.
- **Expected Behavior:** ≥32×32 px icon buttons, non-overlapping modal/drawer or dedicated views, clean shortcut recorder modal, local timestamps, dark/light system theme, valid favicon, memoized callbacks.
- **Actual Behavior:** Verified in screenshots and source review.
- **Evidence:** `docs/audit/evidence/01_main_window.png`, `02_help_panel.png`, `03_settings_general.png`, `06_shortcut_recorded.png`; `index.html:5`; `utils.rs:10-19`; `SettingsPanel.tsx:64-73, 108-123`.
- **Root Cause (Verified):** Rapid prototype UI without accessibility or theme pass.
- **Relevant Source Files:** `src/features/capture/components/SettingsPanel.tsx`, `HelpPanel.tsx`, `CapturePanel.tsx`, `index.html`, `tailwind.config.ts`, `src-tauri/src/shared/utils.rs`
- **Proposed Solution:** Add `p-2` icon hit targets, move Settings/Help to clean slide-over panels or tabs, fix `ShortcutRecorder` key handling, implement `dark:` Tailwind classes following OS theme, bundle `public/icon.png`, and use local time formatting.
- **Estimated Complexity:** Medium (1–2 days)
- **Acceptance Criteria:** All interactive targets ≥ 32×32 px; dark & light themes meet WCAG AA contrast (≥ 4.5:1); shortcut recorder cleanly handles `Escape` (cancel) and modifier-only presses; zero 404 console errors.

### TS-029 — Panic-Prone `.unwrap()` Calls on Mutex Locks & App Icon
- **Severity:** P3
- **Affected Platform:** All
- **Description:** Production code calls `.unwrap()` on `Mutex::lock()` (3 places) and `app.default_window_icon()` (1 place), violating `docs/architecture.md` Rule 18 ("Never panic").
- **Reproduction Steps:** Code inspection at `lib.rs:39`, `capture.rs:52, 64, 77`.
- **Expected Behavior:** Graceful error propagation or `unwrap_or_else(|e| e.into_inner())` recovery.
- **Actual Behavior:** Any panic while holding `config` mutex crashes every subsequent IPC/tray call.
- **Evidence:** `src-tauri/src/lib.rs:39`, `src-tauri/src/presentation/commands/capture.rs:52, 64, 77`.
- **Root Cause (Verified):** Direct `.unwrap()` without error mapping.
- **Relevant Source Files:** `src-tauri/src/lib.rs:39`, `src-tauri/src/presentation/commands/capture.rs:52, 64, 77`
- **Proposed Solution:** Replace with `parking_lot::Mutex` (non-poisoning) or `.lock().map_err(|_| AppError::Internal(...))?` and handle missing icon safely via `if let Some(icon) = ...`.
- **Estimated Complexity:** Trivial (15 min)
- **Acceptance Criteria:** Zero `.unwrap()` / `.expect()` calls in non-test Rust code (enforced via `#![warn(clippy::unwrap_used)]`).

### TS-030 — Unmerged Fix Branches & Complete Absence of CI/CD Automation
- **Severity:** P3
- **Affected Platform:** All
- **Description:** Two unmerged branches (`fix/error-handling`, `fix/confidence-score`) remain diverged from `main`, and no `.github/workflows/` exist for builds, tests, linting, security scans, or releases.
- **Reproduction Steps:** Run `git branch -a` and `ls -la .github/workflows`.
- **Expected Behavior:** Clean branch hygiene and automated GitHub Actions pipelines across Linux, Windows, and macOS.
- **Actual Behavior:** `.github/` does not exist; error-handling fixes in `fix/error-handling` never reached `main`.
- **Evidence:** Step 1 `git branch -a` and `ls -la .github` (`NO .github/`).
- **Root Cause (Verified):** Manual local builds and releases only.
- **Relevant Source Files:** `.github/workflows/` (missing)
- **Proposed Solution:** Cherry-pick/incorporate valid improvements from `fix/error-handling`, prune merged/obsolete branches, and add CI/release GitHub Actions workflows (detailed in `RELEASE-READINESS.md`).
- **Estimated Complexity:** Medium (1–2 days)
- **Acceptance Criteria:** Every PR runs lint, unit tests, Clippy, OCR regression benchmark, and 3-OS build check automatically.
