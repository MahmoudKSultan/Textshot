# TextShot — Prioritized Implementation Roadmap

**Audit Baseline:** v0.1.3 (`bfddbe4`) -> **Target:** v1.0.0 Commercial Cross-Platform Release  
**Note:** No production code changes were made during this audit phase; execution begins after approval of this roadmap.

---

## Roadmap Overview

| Phase | Target Release | Focus | Issues Closed | Est. Effort |
|---|---|---|---|---|
| **Phase 1** | **v0.2.0** (Linux Stabilization) | Fix all Linux P0/P1 reliability, privacy, UI freeze, settings & shortcut bugs | `TS-002`, `TS-003`, `TS-004`, `TS-005`, `TS-007`, `TS-008`, `TS-009`, `TS-012`, `TS-013`, `TS-014`, `TS-015`, `TS-016`, `TS-019`, `TS-020`, `TS-021`, `TS-022`, `TS-026`, `TS-027`, `TS-029` | 1.5–2 weeks |
| **Phase 2** | **v0.3.0** (Global Shortcuts & Background UX) | 3-tier global shortcuts (incl. Ubuntu 24.04 GNOME 46), low-RAM background daemon, notifications, autostart, dark mode & UX polish | `TS-001`, `TS-018`, `TS-023`, `TS-024`, `TS-028` | 1.5–2 weeks |
| **Phase 3** | **v0.4.0** (OCR Quality Leap & Core Productivity) | Pure-Rust preprocessing, `tessdata_best` manager, pluggable `OcrEngine`, Code/Single-Line/Table modes, Clipboard & Drag-Drop OCR, automated tests + CI | `TS-010`, `TS-011`, `TS-017`, `TS-025`, `TS-030` | 2 weeks |
| **Phase 4** | **v1.0.0** (Cross-Platform & Release Readiness) | Windows (`Windows.Media.Ocr` + multi-DPI overlay) & macOS (`objc2-vision` + Screen Recording onboarding), signed installers, 3-OS CI & real hardware QA | `TS-006` + full Release Readiness gates | 3–4 weeks |

---

## Phase 1 — v0.2.0: Stabilize Core Linux Experience, Security & Build Hygiene

**Exit Goal:** Zero crashes, zero UI freezes, 100% offline privacy, real settings persistence, clean error UX, and slim Rust dev builds.

1. **Async Capture & Concurrency Guard (`TS-002`, `TS-014`):**
   - Convert `capture_screen` to `pub async fn`, remove duplicate `OnceLock` Tokio runtime, run OCR in `tauri::async_runtime::spawn_blocking`, add `AtomicBool` `capture_in_progress` RAII guard.
2. **Fix Portal Cancellation & Secure Temp Files (`TS-005`, `TS-013`):**
   - Match `ashpd::Error::Response(ResponseError::Cancelled)` -> `AppError::CaptureCancelled` (never fall through to `gnome-screenshot`).
   - Replace `/tmp/textshot_<pid>.png` with `tempfile::Builder` inside `$XDG_RUNTIME_DIR/textshot` (`0700`/`0600`, RAII auto-delete).
3. **Wire Unified Settings, Persistence & Tray Events (`TS-003`, `TS-007`, `TS-008`, `TS-009`, `TS-015`, `TS-016`):**
   - Persist `AppConfig` atomically in `app_config_dir()/settings.json`; add `update_settings` IPC command.
   - Subscribe frontend to `"ocr-started"`, `"ocr-result"`, `"ocr-error"` events; implement actual `save_screenshot` to `~/Pictures/TextShot/`; remove `unminimize()`/`set_focus()` from Tray `"capture"`; intercept `WindowEvent::CloseRequested` to hide to tray.
   - Return typed `AppError` enum (`CaptureCancelled`, `NoTextDetected`, `MissingLanguagePack`, `ClipboardFailed`, etc.) and display distinct actionable UI states.
4. **Fix In-App Shortcuts (`TS-004`):**
   - Remove hardcoded `Ctrl+Enter` in `CapturePanel.tsx`, wire `useShortcuts().register()`, pause handling while recording, and make `Escape` cancel recording cleanly.
5. **Security, Privacy & Build Hygiene (`TS-012`, `TS-019`, `TS-020`, `TS-021`, `TS-022`, `TS-026`, `TS-027`, `TS-029`):**
   - Bundle local Inter font (remove Google Fonts `@import`), add strict offline CSP in `tauri.conf.json`.
   - Remove unused `zod`, `zustand`, `sha2`, and dead monitoring stubs; upgrade Vite/deps (`npm audit` = 0 high/critical).
   - Fix default `RUST_LOG` to `"textshot_lib=info"`, remove `.unwrap()` panics, sync version across all manifests + `getVersion()` in UI, fix `.deb` control metadata.
   - Optimize `Cargo.toml` (`crate-type = ["lib"]`, `[profile.dev.package."*"] debug = false`) to cut `target/debug` from 4.2 GB to ≤ 1.5 GB.

---

## Phase 2 — v0.3.0: Frictionless Global Shortcuts, Low-RAM Daemon & Polished UX

**Exit Goal:** Press one hotkey from any app -> select region -> text in clipboard + subtle notification, using < 35 MB RAM in background.

1. **Single-Instance & CLI Trigger (`textshot --capture`, `textshot --hidden`):**
   - Add `tauri-plugin-single-instance` so secondary invocations signal the running background daemon in < 5 ms.
2. **3-Tier `GlobalShortcutProvider` (`TS-001`):**
   - Tier 1: `ashpd::desktop::global_shortcuts::GlobalShortcuts` (GNOME 48+, KDE Plasma, Hyprland).
   - Tier 2: Official GNOME Custom Keybinding via `gsettings` invoking `textshot --capture` with explicit user consent & clean unregistration (Ubuntu 24.04 GNOME 46 Wayland).
   - Tier 3: `tauri-plugin-global-shortcut` for Linux X11 (+ Windows/macOS in Phase 4) with conflict detection.
   - Change default global shortcut from conflicting `Ctrl+Enter` to `Ctrl+Shift+2` (Linux/Win) / `Cmd+Shift+2` (macOS).
3. **Low-RAM Background Mode (`TS-018`):**
   - Destroy `main` WebView when closed to tray (reclaiming ~360 MB WebKitGTK RAM) and recreate lazily on "Show Window" / "Settings".
4. **Desktop Notifications & Autostart (`TS-023`):**
   - Add `tauri-plugin-notification` (privacy-safe default summary) and `tauri-plugin-autostart` (`--hidden`).
5. **UI/UX Upgrade (`TS-024`, `TS-028`):**
   - System-adaptive Dark/Light theme, 32×32 px icon targets, non-overlapping Settings/Help view, editable `dir="auto"` RTL-safe `TextPreview`, Copy/Clear toolbar with `"Copied!"` feedback, footer status bar, first-run shortcut/tray onboarding, and enriched Tray menu.

---

## Phase 3 — v0.4.0: OCR Accuracy Leap, Productivity Modes & Automated Quality Gates

**Exit Goal:** Mean benchmark CER ≤ 2.0%, English CER ≤ 0.7%, mean latency ≤ 250 ms, ≥ 75% automated test coverage, full CI enforcement.

1. **Pluggable `OcrEngine` Trait & Warm Worker Thread (`TS-010`):**
   - Abstract `OcrEngine`, keep a warm `LepTess` worker cached per language (eliminates 60–120 ms reload overhead per capture).
2. **Pure-Rust Preprocessing Pipeline (`image` crate):**
   - Auto-invert dark mode (border/median luminance `< 120`), autocontrast (`cutoff = 1%`), adaptive 2–3× Lanczos upscaling for small/low-res regions, soft unsharp mask (disabled/tuned gently for Arabic), 20px white padding, explicit 300 DPI metadata, smart PSM 6/3 selection.
3. **Faithful Post-Processing & Extraction Modes (`TS-011`):**
   - Preserve relative leading indentation (Code Mode), strip stray `U+200E`/`U+200F` BiDi markers, add Single-Line (join wrapped lines) and TSV Table mode.
4. **Language Management & `tessdata_best` (`TS-025`):**
   - Discover installed languages dynamically, restore multi-language picker + quick presets (`EN`, `AR`, `EN+AR`), support SHA-256-verified on-demand `tessdata_best` downloads to `app_data_dir()/tessdata/`.
5. **Clipboard Image & Drag-Drop / File OCR:**
   - Support `Ctrl+V` image OCR, drag-drop image files, and optional opt-in local OCR history.
6. **Testing & CI Foundation (`TS-017`, `TS-030`):**
   - Add ESLint v9, Vitest + RTL, Rust unit/integration tests, automated OCR CER regression test (failing CI if mean CER > 2.5%), and GitHub Actions CI workflow.

---

## Phase 4 — v1.0.0: Verified Cross-Platform Expansion (Windows & macOS)

**Exit Goal:** Signed, notarized, hardware-tested native installers on Linux, Windows 10/11, and macOS (Apple Silicon & Intel).

1. **Gate Linux crates under `#[cfg(target_os = "linux")]` (`TS-006`)** and implement all 6 platform traits cleanly.
2. **Windows 10/11 Adapter:**
   - `Windows.Media.Ocr` primary engine + Tesseract fallback; PerMonitorV2 HiDPI-aware frozen fullscreen region-selection overlay (`xcap` / DXGI); `tauri-plugin-global-shortcut`; NSIS (`.exe`) & MSI (`.msi`) packaging + Authenticode signing.
3. **macOS Adapter (arm64 + x86_64):**
   - `objc2-vision` (`VNRecognizeTextRequest`) primary engine; `screencapture -i -x` / `ScreenCaptureKit` capture; Screen Recording permission onboarding wizard (`CGPreflightScreenCaptureAccess`); menu bar template icon + `LSUIElement` option; Developer ID signing + Apple `notarytool` notarization + `.dmg`.
4. **Linux Portability & Auto-Updates:**
   - Fix AppImage/Flatpak `libtesseract` SONAME portability (static link or bundled `.so` + `tessdata_best`); add `.rpm` target; configure `tauri-plugin-updater` with Ed25519 signatures.
5. **Real Hardware QA Sign-Off:** Complete manual verification matrix on physical/native Windows 11, macOS Apple Silicon, Ubuntu 24.04 Wayland, Fedora/GNOME 48, KDE Plasma 6, and X11 before tagging `v1.0.0`.
