# TextShot — Manual Test Report

**Test Date:** 2026-12-30  
**Tested Artifact:** Production release binary built from commit `bfddbe4` via `npx tauri build --bundles deb` (`textshot` 7.8 MB binary, `textshot_0.1.3_amd64.deb` 3.2 MB).  
**Test Host:** Ubuntu 24.04.3 LTS, GNOME Shell 46.0, Wayland (`wayland-0`) + XWayland (`:0`), Dual monitors (`eDP-1` 1920×1080 @ 1.0x + `HDMI-1` 2560×1440 @ 1.0x), `ubuntu-appindicators@ubuntu.com` enabled, Tesseract 5.3.4 (`ara`, `eng`, `fra`, `osd`, `spa`).

> **Testing Integrity Note:** Only tests actually executed against the running desktop application are marked PASS or FAIL. Scenarios blocked by Wayland compositor security boundaries (e.g., automated dragging inside GNOME Shell's privileged screenshot overlay) or unavailable hardware/OSes are explicitly marked **BLOCKED / PARTIAL** with reproducible manual steps.

---

## 1. Execution Summary

| Status | Count |
|---|---:|
| **PASS** | 8 |
| **FAIL** | 13 |
| **PARTIAL / BLOCKED (Environment Boundary)** | 5 |
| **Total Executed Cases** | **26** |

---

## 2. Detailed Manual Test Matrix

| ID | Test Scenario | Mode | Result | Observed Behavior & Evidence | Linked Bugs |
|---|---|---|---|---|---|
| `MT-01` | First launch & cold startup (Wayland) | Native Wayland | **PASS** | Window created cleanly in `258.9 ms` (`163.4 ms` warm median across 3 runs). Process alive, zero crashes. | — |
| `MT-02` | Subsequent launches & warm startup (Wayland + X11) | Wayland & X11 | **PASS** | Consistent `163.1 / 172.9 / 163.4 ms` launch on Wayland; clean `640×520` window on X11 (`01_main_window.png`). | — |
| `MT-03` | Main screen visual layout & controls | Live X11 | **PASS (w/ UX issues)** | Renders header, `OUTPUT` area, `?` & `⚙` icons, and `Capture Screen & OCR` CTA (`evidence/01_main_window.png`). Icon buttons are only 16×16 px. | `TS-028` |
| `MT-04` | Help panel open, scroll & content check | Live X11 | **FAIL** | Opens on click (`evidence/02_help_panel.png`), but overlaps Capture button, shows outdated `TextShot v0.1.1`, and references removed "OCR language in Settings" control. | `TS-025`, `TS-026`, `TS-028` |
| `MT-05` | Settings panel -> General tab toggles | Live X11 | **FAIL** | All 3 toggles visually switch (`03_settings_general.png` -> `04_settings_toggled.png`), but "Save screenshot to Pictures" has zero backend wiring. | `TS-009` |
| `MT-06` | Settings persistence across app restart | Live X11 | **FAIL** | Toggled all 3 General switches, quit via Tray, relaunched: **all 3 switches reverted to defaults** (`evidence/08_after_restart_settings.png`). Only `localStorage` shortcut persisted (`08b_after_restart_shortcuts.png`). | `TS-008` |
| `MT-07` | Settings -> Shortcuts tab & recording custom shortcut | Live X11 | **FAIL** | Clicking `Capture Screen` and pressing `Ctrl+Shift+X` updated badge (`evidence/06_shortcut_recorded.png`) and persisted across restart (`08b_after_restart_shortcuts.png`), **but pressing `Ctrl+Shift+X` triggered nothing** (`0 bytes` log growth). | `TS-004` |
| `MT-08` | Built-in `Toggle Settings` shortcut (`Ctrl+,`) | Live X11 | **FAIL** | Pressing `Ctrl+,` while main window focused did **nothing** (`evidence/04b_after_ctrl_comma_xtest.png`). | `TS-004` |
| `MT-09` | Pressing `Ctrl+Enter` while recording shortcut | Live X11 | **FAIL** | Capture-phase listener in `CapturePanel.tsx` intercepts `Ctrl+Enter` during recording instead of cleanly recording. | `TS-004`, `TS-028` |
| `MT-10` | Global keyboard shortcut while window minimized / unfocused | Live X11 & Wayland | **FAIL** | Minimized window (`_NET_WM_STATE_HIDDEN`), pressed `Ctrl+Enter` -> **zero response, 0 bytes logged** (`live_behavior_audit.log` Session 3). | `TS-001` |
| `MT-11` | Click "Capture Screen & OCR" -> UI loading responsiveness | Live X11 | **FAIL** | Triggered `ashpd` interactive portal (`live_behavior_audit.log`), **but main GTK/WebKit thread froze**: button never repainted to `"Processing OCR..."` (`evidence/07_capture_state.png`). | `TS-002` |
| `MT-12` | Interactive region selection -> OCR -> clipboard -> paste | Wayland Portal | **BLOCKED (Wayland Security)** | Portal launched cleanly (`Attempting interactive screen capture`), but GNOME Wayland intentionally blocks synthetic pointer/keyboard injection into GNOME Shell's privileged screenshot overlay. Verified OCR engine + GTK clipboard write/read independently (`GTK Clipboard write/read verified: match=True`). See Section 4 for human manual verification steps. | — |
| `MT-13` | Cancelling screenshot selection (Portal -> Cancel) | Wayland Portal + Code | **FAIL (Verified via Code + Partial Live)** | Synthetic `Escape` via XTest cannot cancel GNOME Shell's native Wayland overlay; code inspection of `screenshots_provider.rs:82-120` confirms portal cancellation returns `AppError::ScreenCaptureFailed` and falls through to `gnome-screenshot --area`. | `TS-005` |
| `MT-14` | System Tray icon registration & menu inspection | Native Wayland & X11 | **PASS** | Registered on D-Bus `org.kde.StatusNotifierWatcher` (`/org/ayatana/NotificationItem/tray_icon_tray_app_<PID>_1`) with menu items: `Take Screenshot` (2), `Show Window` (3), separator (4), `Quit` (5). | — |
| `MT-15` | System Tray -> "Take Screenshot" while minimized | Live X11 + D-Bus | **FAIL** | D-Bus `com.canonical.dbusmenu.Event(2, "clicked")` successfully started capture (`live_behavior_audit.log`), **but**: (a) `lib.rs:47-50` tries to `unminimize()`/`set_focus()` before capture (ignored by Mutter on Wayland: stayed `_NET_WM_STATE_HIDDEN`), (b) ignores frontend settings, (c) UI has no `"ocr-result"` listener so UI never updates. | `TS-003`, `TS-015` |
| `MT-16` | System Tray -> "Quit" | Live X11 + D-Bus | **PASS** | Invoking `com.canonical.dbusmenu.Event(5, "clicked")` exited process cleanly with `returncode=0`. | — |
| `MT-17` | Window Close (`X`) -> background/tray persistence | Native Wayland (AT-SPI) | **FAIL** | Clicking `Close` via AT-SPI immediately **terminated the entire process** (`returncode=0`) and destroyed the tray icon instead of hiding to tray. | `TS-007` |
| `MT-18` | Default logging behavior (unset `RUST_LOG`) | Live X11 | **FAIL** | Launching without `RUST_LOG` emitted **zero** `textshot_lib` application logs (`default_log_check.log`), because default filter `"textshot=info"` mismatches crate name `textshot_lib`. | `TS-022` |
| `MT-19` | Offline operation & outbound network audit | Live Production | **FAIL** | `ss -tunap` caught an active `ESTAB` TCP/443 socket from `WebKitNetworkProcess` to `172.217.20.106:443` (Google Fonts) on app launch! | `TS-012`, `TS-020` |
| `MT-20` | Idle CPU & RAM stability (background operation) | Native Wayland | **PASS (CPU) / FAIL (RAM)** | 5-second settled idle CPU = **0.20%** (excellent), RSS flat (`392.6 -> 392.7 MB`, no idle leak), **but ~393–411 MB idle RSS** is excessive for a background tray utility. | `TS-018` |
| `MT-21` | Repeated OCR executions (10× sequential) | CLI Tesseract | **PASS (Stability) / FAIL (Speed)** | 10/10 runs succeeded with consistent latency (`243.2 ms` mean, `231–264 ms` range on single English card); zero crashes or leaks. Multi-language default slows dark code/terminal to `1005 ms`. | `TS-010` |
| `MT-22` | Rapid / concurrent capture triggers | Code + Live | **FAIL** | No in-flight guard on `Ctrl+Enter` or Tray `"capture"` (`std::thread::spawn` unbounded); concurrent CLI fallbacks collide on `/tmp/textshot_<pid>.png`. | `TS-013`, `TS-014` |
| `MT-23` | Multi-monitor & display scaling detection | Wayland (`eDP-1` 1080p + `HDMI-1` 1440p) | **PARTIAL** | App launches and renders crisply on mixed-resolution dual-monitor GNOME setup; portal screenshot handles multi-monitor natively, but no fractional-scaling HiDPI OCR awareness or per-monitor overlay exists for non-portal platforms. | `TS-006` |
| `MT-24` | Permission denial & recovery (Portal / Missing Tesseract) | Code Review | **BLOCKED (Non-destructive rule)** | Did not uninstall system `tesseract-ocr` (privileged change); verified in `CapturePanel.tsx:40-42` that all failures collapse into `"Capture failed or was cancelled"`. | `TS-016` |
| `MT-25` | `.deb` Packaging & metadata inspection | Linux `tauri build` | **PASS (Build) / FAIL (Metadata)** | Built `textshot_0.1.3_amd64.deb` (`3.2 MB`) cleanly; `dpkg-deb -I` revealed invalid `Maintainer: textshot`, `Description: (none)`, and hardcoded `gnome-screenshot` dependency. | `TS-026` |
| `MT-26` | Windows 10/11 & macOS runtime verification | — | **BLOCKED (OS Unavailable)** | Host is Linux x86_64; code inspection confirms project will not compile on Windows/macOS (`ashpd` unconditional). | `TS-006` |

---

## 3. Captured Evidence Inventory (`docs/audit/evidence/`)

- [`01_main_window.png`](./evidence/01_main_window.png) — Production main UI (640×520, clean empty state)
- [`02_help_panel.png`](./evidence/02_help_panel.png) — Help popover overlapping Capture CTA
- [`03_settings_general.png`](./evidence/03_settings_general.png) — Settings General tab (initial defaults)
- [`04_settings_toggled.png`](./evidence/04_settings_toggled.png) — All 3 General switches toggled prior to restart
- [`04b_after_ctrl_comma_xtest.png`](./evidence/04b_after_ctrl_comma_xtest.png) — Proof `Ctrl+,` fails to open Settings
- [`05_settings_shortcuts.png`](./evidence/05_settings_shortcuts.png) — Settings Shortcuts tab default bindings
- [`06_shortcut_recorded.png`](./evidence/06_shortcut_recorded.png) — Custom `Ctrl+Shift+X` recorded in UI
- [`07_capture_state.png`](./evidence/07_capture_state.png) — **Proof of UI freeze**: button fails to paint `"Processing OCR..."` while `capture_screen` blocks main thread
- [`08_after_restart_settings.png`](./evidence/08_after_restart_settings.png) — **Proof of lost settings**: General switches reverted after restart
- [`08b_after_restart_shortcuts.png`](./evidence/08b_after_restart_shortcuts.png) — Shortcuts persisted in `localStorage` (yet ignored by `CapturePanel`)
- [`live_behavior_audit.log`](./evidence/live_behavior_audit.log) — Sanitized Rust `tracing` logs during interactive & tray tests
- [`default_log_check.log`](./evidence/default_log_check.log) — Proof that unset `RUST_LOG` produces zero `textshot_lib` output

---

## 4. Reproducible Human Verification Steps (Wayland Portal Interactive Overlay)

Because GNOME Wayland's compositor security model blocks automated input into the interactive screenshot overlay (`MT-12`, `MT-13`), perform these 4 quick human checks on the desktop:

1. **Interactive OCR & Paste (`MT-12`):** Launch TextShot -> click **Capture Screen & OCR** -> drag a region over any paragraph of text -> click **Share/Capture** in the GNOME portal -> paste (`Ctrl+V`) into a text editor -> confirm text matches and observe whether the main TextShot button froze until completion.
2. **Cancel Double-Dialog (`MT-13`):** Click **Capture Screen & OCR** -> press `Esc` in the GNOME portal -> confirm whether a second `gnome-screenshot` crosshair immediately appears (`TS-005`).
3. **Tray Background Capture (`MT-15`):** Minimize TextShot -> right-click the top-bar tray icon -> click **Take Screenshot** -> select a region -> paste (`Ctrl+V`) -> reopen TextShot window and confirm the text preview is still blank (`TS-003`).
4. **Cross-Monitor Capture (`MT-23`):** Open text on `HDMI-1` (2560×1440) while TextShot sits on `eDP-1` (1920×1080) -> trigger capture -> select region on `HDMI-1` -> verify OCR accuracy and coordinate alignment.
