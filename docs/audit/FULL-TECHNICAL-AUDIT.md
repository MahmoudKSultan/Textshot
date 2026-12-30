# TextShot — Full Technical Audit

**Repository:** `/home/mahmoud-abu-sultan/projects/textshot`  
**Audited Revision:** `bfddbe4` (`main`) + unmerged branches `fix/confidence-score` (`562da68`) and `fix/error-handling` (`9ecf651`)  
**Stack (Verified):** Tauri v2 (`2.11.2`), Rust (`rustc 1.96.0`, edition 2021), React (`18.3.1`), TypeScript (`5.5.0`), Vite (`5.4.21`), Tailwind CSS (`3.4.0`), `leptess` (`0.14.0` -> system `libtesseract.so.5` 5.3.4 / `liblept.so.5` 1.82.0), `ashpd` (`0.10.3`), `tauri-plugin-clipboard-manager` (`2.3.2`).

---

## 1. Repository & Git Baseline

- **Working tree at audit start:** Clean on `main...origin/main` (`bfddbe4`).
- **Commit history:** 11 commits total on `main` (initial commit `54d6148` through `bfddbe4`).
- **Unmerged branches (stale/drifted):**
  - `fix/confidence-score` (`562da68`): Adds `HelpPanel.tsx` (already merged/present on `main`) and confidence fix (already merged via `9c144b2`).
  - `fix/error-handling` (`9ecf651`, `f550038`): Adds structured `user_facing_error` (`msg##detail`) and restores the OCR language selector — **never merged into `main`**, leaving `main` with swallowed generic errors (`"Capture failed or was cancelled"`) and silent empty-text failures.
- **Version drift across 5 locations (`TS-026`):**
  - `package.json`: `0.1.0`
  - `src-tauri/Cargo.toml`: `0.1.2`
  - `src-tauri/tauri.conf.json`: `0.1.3`
  - `src/features/capture/components/HelpPanel.tsx:151`: `v0.1.1`
  - `README.md`: references `0.1.2` (install instructions) and `0.1.0` (build outputs)

---

## 2. Architecture Audit (Clean Architecture & SOLID)

`docs/architecture.md` specifies a 4-layer Clean Architecture (`Presentation -> Application -> Domain <- Infrastructure`) originally conceived for a *continuous screen monitoring* tool (`StartMonitoringUseCase`, `MonitoringSession`, `SCAN_INTERVAL_MS = 500`, SHA-256 deduplication). The product pivoted to *on-demand interactive region capture*, leaving **half-implemented architectural scaffolding and broken boundaries**:

### 2.1 Layer Violations & Bypassed Abstractions
1. **Presentation calls Infrastructure directly:** `src-tauri/src/presentation/commands/capture.rs` directly instantiates `ScreenshotsCaptureProvider::new()` and `TesseractOCRProvider::new(lang)` and calls `app.clipboard().write_text(&text)` — completely bypassing the Application layer (`use_cases/`) and `ClipboardProvider` trait.
2. **Unused/Stub Traits & Implementations (`TS-027`):**
   - `TauriClipboardProvider` (`src-tauri/src/infrastructure/clipboard/tauri_clipboard_provider.rs`): `write_text()` and `read_text()` unconditionally return `Err(AppError::ClipboardFailed)`.
   - `FilePersistence` (`src-tauri/src/infrastructure/persistence/file_persistence.rs`): `save_text()` and `load_text()` are silent no-ops returning `Ok(())` / `Ok(String::new())`.
   - `CaptureProvider` (`src-tauri/src/application/interfaces/capture_provider.rs`): `capture_region()` unconditionally returns `Err(AppError::ScreenCaptureFailed)`; `capture_full_screen()` is dead code; actual capture goes through an inherent method `ScreenshotsCaptureProvider::capture_interactive()` outside the trait!
   - `domain/entities.rs` (`MonitoringSession`), `domain/models.rs` (`TextSnapshot`, `ClipboardPayload`, `MonitoringStatus`, `OCRStatus`, `ClipboardStatus`), `application/dto.rs` (`MonitoringStatusDTO`, `StartMonitoringDTO`, `StopMonitoringDTO`), `shared/utils.rs` (`compute_sha256` + `sha2` crate), `presentation/events/mod.rs` (`EVENT_OCR_RESULT`): all unused.
3. **Zero Backend Settings Synchronization (`TS-003`, `TS-008`):**
   - `AppState` holds `Mutex<AppConfig>` initialized once with `AppConfig::default()`.
   - Only `get_settings` is exposed as a Tauri command (and the frontend never calls it!). There is **no `update_settings` command** and **no disk persistence** (e.g. `tauri-plugin-store` or XDG config JSON).

---

## 3. Rust Backend Deep Dive

### 3.1 Main-Thread Blocking & Async Runtime Misuse (`TS-002`)
- `src-tauri/src/presentation/commands/capture.rs:46-59`:
  ```rust
  #[tauri::command]
  pub fn capture_screen(...) -> Result<serde_json::Value, String>
  ```
- Because `capture_screen` is **synchronous** (not `async fn`), Tauri v2 invokes it on the **main UI/GTK thread**.
- Inside `ScreenshotsCaptureProvider::capture_interactive()`, it calls `runtime().block_on(Self::capture_interactive_inner())` on a dedicated `OnceLock<tokio::runtime::Runtime>` (`screenshots_provider.rs:8-14`) — blocking the GTK main loop for the entire duration of the user's screenshot selection AND Tesseract OCR!
- **Verified live:** In `docs/audit/evidence/07_capture_state.png`, the React loading state (`Processing OCR...`) cannot even repaint while `capture_screen` is running because WebKitGTK's event loop is frozen.
- **Additionally**, spinning up a separate `tokio::runtime::Runtime` inside `OnceLock` duplicates Tauri's existing async Tokio runtime (`tauri::async_runtime`).

### 3.2 Error Handling, Portal Cancellation & Panics (`TS-005`, `TS-016`, `TS-029`)
- **Portal Cancel Double-Dialog (`screenshots_provider.rs:82-120`):** `capture_interactive_inner()` collapses *every* `ashpd::Error` (including `ashpd::Error::Response(ResponseError::Cancelled)` when the user presses `Esc`) into `AppError::ScreenCaptureFailed`. `capture_interactive()` then catches *any* `Err` and launches `try_cli_interactive()`, spawning `gnome-screenshot --area` immediately after the user cancelled!
- **Panics via `.unwrap()` (`TS-029`):**
  - `lib.rs:39`: `app.default_window_icon().unwrap().clone()`
  - `capture.rs:52, 64, 77`: `state.config.lock().unwrap()` (panics on poisoned mutex)
  - `screenshots_provider.rs:12`: `tokio::runtime::Runtime::new().expect(...)`
- **Stringly-typed IPC errors:** `capture_screen` returns `Result<serde_json::Value, String>` instead of a structured serializable error enum (`AppError` with `code` + `message`), forcing string parsing or generic catch-all UI messages.

### 3.3 Concurrency, Thread Safety & Resource Lifecycle (`TS-013`, `TS-014`)
- **No capture mutex/atomic guard:** Clicking "Take Screenshot" in the tray spawns a new `std::thread::spawn` every time (`lib.rs:51-54`) with no `AtomicBool` in-flight guard. Multiple concurrent captures race on both the XDG portal and `/tmp/textshot_<pid>.png`.
- **Re-initializing Tesseract on every capture (`tesseract_provider.rs:19`):** `leptess::LepTess::new(None, &self.language)` reloads all 4 `.traineddata` LSTM models (`eng+ara+fra+spa`, ~8.7 MB on disk, ~70 MB in RAM) from scratch on *every single capture*. Reusing a warmed instance or caching by language eliminates initialization overhead.
- **No image preprocessing or DPI hint:** `set_image_from_mem(image_bytes)` passes raw PNG bytes directly to Tesseract with no DPI metadata (Tesseract defaults to 70 DPI), no upscaling, no dark-mode inversion, and no PSM selection.
- **Destructive text normalization (`ocr_processing.rs:1-8`, `TS-011`):**
  ```rust
  text.lines().map(|line| line.trim().to_string()).collect::<Vec<_>>().join("\n").trim().to_string()
  ```
  Trims leading indentation on every line — corrupting Python/Rust/JS code blocks and aligned tables.

### 3.4 Logging & Observability (`TS-022`)
- `lib.rs:21`: `.unwrap_or_else(|_| "textshot=info".into())`
- Because `Cargo.toml` sets `[lib] name = "textshot_lib"`, all module log targets are `textshot_lib::...`, NOT `textshot::...`.
- **Verified live (`default_log_check.log`):** With `RUST_LOG` unset, **zero** application logs are emitted.
- `utils.rs:10-19`: `format_timestamp()` computes UTC time (`SystemTime::now()` modulo 86,400) instead of local time, and is emitted in an `"ocr-result"` event the frontend never reads.

### 3.5 Clippy & Compiler Findings
- `cargo clippy --all-targets` exits `0` with **3 warnings** (`clippy::new_without_default` on `ScreenshotsCaptureProvider`, `TauriClipboardProvider`, and `FilePersistence`).
- `Cargo.toml` specifies `crate-type = ["lib", "cdylib", "staticlib"]` — `cdylib` and `staticlib` are unnecessary for desktop-only Tauri and bloat `target/` builds (`TS-019`).

---

## 4. Frontend (React + TypeScript) Deep Dive

### 4.1 Complete Shortcut Disconnect (`TS-001`, `TS-004`)
- `src/features/capture/hooks/useShortcuts.ts` implements `shortcuts`, `updateShortcut`, and `register` (backed by `localStorage` key `textshot-shortcuts`).
- **Critical defect:** `src/features/capture/components/CapturePanel.tsx:31` destructures only `{ shortcuts, updateShortcut }` and **never calls `register()`**!
- Instead, `CapturePanel.tsx:47-56` hardcodes:
  ```ts
  if ((e.ctrlKey || e.metaKey) && e.key === "Enter") { ... handleCapture(); }
  ```
- Consequences (all verified live):
  1. Customizing `Capture Screen` in Settings saves to `localStorage` but **never fires** (`Ctrl+Shift+X` -> 0 log output).
  2. `Toggle Settings` (`Ctrl+,`) is **never bound anywhere**.
  3. Because `CapturePanel`'s listener uses capture phase (`true`) while `ShortcutRecorder` uses bubble phase on `window`, pressing `Ctrl+Enter` while recording triggers a live screenshot capture instead of cleanly recording.
  4. Pressing `Escape` while recording a shortcut both binds the shortcut to `"Escape"` AND closes the Settings popover.
  5. `handleCapture` inside the `keydown` handler does **not** check `if (loading) return`, allowing rapid `Ctrl+Enter` presses to trigger overlapping captures.

### 4.2 Disconnected Tray Events & Missing IPC Contract (`TS-003`)
- Rust emits `"ocr-result"` (`{ text, confidence, timestamp }`) and `"error"` (`{ message }`) in `capture.rs:35-39, 70`.
- `@tauri-apps/api/event` (`listen`) is **never imported anywhere in `src/`**. Tray-initiated captures never update `TextPreview` or display errors in the UI.
- `src/shared/api/tauri.ts`:
  - `captureScreen(autoCopy)` hardcodes `language: null` even though the Rust command accepts `language: Option<String>`.
  - `getSettings()` is defined and exported, yet **never called**.
  - Return types are unvalidated TypeScript assertions (despite `zod` being installed in `package.json`).

### 4.3 State Management, Side Effects & Dead Code (`TS-008`, `TS-009`, `TS-027`, `TS-028`)
- `zustand` and `zod` are declared in `package.json` dependencies (`4.5.0`, `3.23.0`) and **never imported anywhere**.
- `SettingsPanel` toggles update local React `useState` in `CapturePanel` and are lost on restart.
- `save_screenshot` is purely cosmetic UI state with zero backend wiring.
- `HelpPanel` and `SettingsPanel` receive unstable inline arrow functions `onToggle={() => setOpen(p => !p)}`, causing `useEffect` in both components to remove and re-add `document` `mousedown`/`keydown` listeners on every parent state update.
- Dead files: `src/shared/hooks/useClipboard.ts`, `src/shared/ui/atoms/Badge.tsx`, `src/shared/ui/atoms/Button.tsx`, `src/shared/constants/index.ts`, plus `.gitkeep` placeholders in 5 empty directories (`entities/`, `widgets/`, `features/clipboard/`, `features/ocr/`, `shared/lib/`).
- Broken lint script: `package.json` defines `"lint": "eslint . --ext ts,tsx ..."`, but `eslint` is not in `devDependencies` and no ESLint config exists (falls back to an ancient global ESLint 6.4.0 and exits with code 2).
- `index.html:5` references `/icon.png`, which does not exist (`public/` directory is absent -> 404 on startup).

---

## 5. Complete Current Screenshot-to-Clipboard Lifecycle

```text
[User clicks "Capture Screen & OCR" OR presses Ctrl+Enter (focused only)]
       │
       ▼
CapturePanel.handleCapture() ──► setLoading(true) [NEVER PAINTS due to sync block!]
       │
       ▼ invoke("capture_screen", { language: null, autoCopy })
       │  ⚠️ Runs SYNCHRONOUSLY on GTK Main Thread (UI frozen)
       ▼
capture.rs::run_capture_inner()
       ├── ScreenshotsCaptureProvider::capture_interactive()
       │     ├── Dedicated OnceLock Tokio runtime.block_on()
       │     ├── ashpd::desktop::screenshot::Screenshot::request().interactive(true).modal(true)
       │     ├── Reads portal temp file -> deletes portal temp file
       │     └── On ANY error (INCLUDING user Cancel!) ──► try_cli_interactive()
       │           └── Spawns gnome-screenshot / mate-screenshot / xfce4-screenshooter
       │               using predictable /tmp/textshot_<pid>.png
       │
       ├── TesseractOCRProvider::recognize(&img_bytes)
       │     ├── Loads 4 language models fresh from disk (eng+ara+fra+spa, tessdata_fast)
       │     ├── Zero image preprocessing, no DPI set (defaults to 70 DPI), PSM 3
       │     └── Returns UTF-8 text + mean_text_conf()
       │
       ├── ocr_processing::normalize_text() ──► strips leading indentation on every line
       │
       ├── If !text.is_empty() && copy_enabled:
       │     └── tauri_plugin_clipboard_manager::write_text(&text)
       │
       ├── app.emit("ocr-result", ...)  [⚠️ Ignored — no frontend listener!]
       └── Returns { text, confidence } to invoke() promise (or generic error swallowed in UI)
```

---

## 6. Architectural Blockers for Cross-Platform Support

1. **Direct `ashpd` dependency in unconditional `[dependencies]`** (`Cargo.toml:25`) fails compilation on Windows/macOS. Must be gated under `[target.'cfg(target_os = "linux")'.dependencies]`.
2. **Direct `leptess` C++ FFI linking** requires `libtesseract` + `libleptonica` + `libclang`/`bindgen` on every target OS and breaks Linux AppImage portability across glibc/libtesseract SONAME versions.
3. **No platform provider traits** for Global Shortcuts, Notifications, Autostart, or Interactive Screen Region Capture.
4. **No single-instance IPC / CLI argument routing**, which is required for Linux Wayland GNOME custom keybindings and preventing duplicate tray instances across all OSes.
