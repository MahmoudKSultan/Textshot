# TextShot — System Architecture (v0.2.0)

## 1. Architectural Overview

TextShot follows a pragmatic Clean Architecture with strict OS-gated platform boundaries and a single authoritative backend state in Rust (`AppState`):

```text
React + TypeScript UI (Thin Presentation Layer)
  │  Typed Tauri IPC Commands (async) & Event Subscriptions
  ▼
src-tauri/src/presentation/
  ├── commands/capture.rs     (16 async IPC commands + AppState event emission)
  └── events/mod.rs           (Typed event name constants)
  ▼
src-tauri/src/application/
  ├── use_cases/
  │   ├── capture_orchestrator.rs   (Single authoritative pipeline for UI/Tray/Shortcut/CLI/Clipboard/File)
  │   └── ocr_processing.rs         (Mode-aware faithful normalization + BiDi cleanup + additive merge)
  └── interfaces/                   (6 platform-agnostic Rust traits)
      ├── capture_provider.rs       (ScreenCaptureProvider)
      ├── ocr_provider.rs           (OcrEngine)
      ├── clipboard_provider.rs     (ClipboardProvider)
      ├── shortcut_provider.rs      (GlobalShortcutProvider)
      ├── notification_provider.rs  (NotificationProvider)
      └── autostart_provider.rs     (AutostartProvider)
  ▼
src-tauri/src/domain/
  └── models.rs                     (ExtractionMode, CaptureOutcome, AppSnapshot, LanguageInfo, etc.)
  ▲
src-tauri/src/infrastructure/
  ├── ocr/
  │   ├── preprocess.rs             (Auto-invert, autocontrast, 2-3x Lanczos, 300 DPI pHYs PNG)
  │   ├── tesseract_engine.rs       (Warm LepTess worker, smart PSM, TSV indentation reconstruction)
  │   ├── model_manager.rs          (Optional pinned SHA-256 tessdata_best downloader)
  │   ├── windows_ocr_engine.rs     (cfg(windows): Windows.Media.Ocr)
  │   ├── apple_vision_engine.rs    (cfg(macos): objc2-vision VNRecognizeTextRequest)
  │   └── registry.rs               (Pluggable OcrEngineRegistry with automatic fallback)
  ├── platform/
  │   ├── linux/                    (ashpd Portal w/ cancel handling + secure CLI fallback; 3-tier shortcuts)
  │   ├── windows/                  (xcap HiDPI capture; RegisterHotKey)
  │   └── macos/                    (screencapture -i -x; RegisterEventHotKey)
  ├── clipboard/                    (tauri-plugin-clipboard-manager text + image)
  ├── notifications/                (tauri-plugin-notification)
  └── autostart/                    (tauri-plugin-autostart --hidden)
```

---

## 2. Core Lifecycle Guarantees

### 2.1 Single Authoritative Capture Pipeline
Every entry point (Main Window CTA, System Tray menu, Global Keyboard Shortcut, Single-Instance CLI `--capture*`, Clipboard Image OCR, Drag-and-Drop / Open Image File) routes through `CaptureOrchestrator`:
1. Acquires an `AtomicBool` in-flight guard (`InFlightGuard` RAII Drop) — prevents overlapping captures and temp-file races.
2. Runs async capture (never blocking the GTK/WebView main thread).
3. Distinguishes intentional user cancellation (`AppError::CaptureCancelled`) from missing portal/permission failures.
4. Executes CPU-bound image decoding, preprocessing, and OCR on `tokio::task::spawn_blocking` via the warm cached `OcrEngine`.
5. Applies faithful mode-aware post-processing without AI hallucination.
6. Writes to system clipboard (supporting optional Additive append mode) and persists opt-in local history (`0600`).
7. Updates `AppState` (`last_result`, `last_error`, `history`) and emits typed Tauri events.
8. Posts a privacy-safe desktop notification (character/word count & confidence only by default).

### 2.2 Low-Memory Background Daemon & WebView Rehydration
- Closing the main window (`X`) keeps the Rust tray daemon + global shortcut listener + clipboard ownership alive (`RunEvent::ExitRequested` prevents exit unless `explicit_quit` is set).
- When `low_memory_background` is enabled (default on Linux), closing to tray destroys the WebKitGTK `WebKitWebProcess`, reclaiming ~170 MB RSS immediately.
- Reopening via Tray **Show TextShot** lazily rebuilds the WebView window; React calls `get_snapshot()` on mount and rehydrates settings, latest background OCR output, shortcut status, and opt-in history seamlessly.

### 2.3 Security & Privacy Boundaries
- **Offline by default:** Local bundled `@fontsource/inter` fonts and strict `tauri.conf.json` CSP (`default-src 'self'`).
- **Private storage:** Settings (`settings.json`), opt-in history (`history.json`), and transient CLI screenshots (`$XDG_RUNTIME_DIR/textshot/`) are created with `0700`/`0600` owner-only permissions and RAII cleanup.
- **No sensitive logging:** Application logs record timings, character counts, engine IDs, and error codes — never raw OCR text or clipboard contents.
- **Verified optional models:** `tessdata_best` downloads are explicit user-triggered actions verified against pinned SHA-256 digests before atomic installation.
