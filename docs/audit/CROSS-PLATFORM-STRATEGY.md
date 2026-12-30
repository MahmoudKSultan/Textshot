# TextShot — Cross-Platform Strategy (Linux, Windows, macOS)

**Audit Date:** 2026-12-30  
**Current Verified Status (Strict Distinction):**

| Platform | Source Compatibility | Compilation | Packaging | Runtime Testing | Native OS Integration |
|---|---|---|---|---|---|
| **Linux (Ubuntu 24.04 x86_64, Wayland & X11)** | ✅ Yes | ✅ Verified (`cargo build --release`) | ✅ Verified (`.deb` 3.2 MB) | ✅ Executed Live (`MANUAL-TEST-REPORT.md`) | ⚠️ Partial (Portal & Tray work; Global shortcuts missing, Close kills app) |
| **Windows 10 / 11 (x86_64)** | ❌ **NO** (`ashpd` unconditional) | ❌ Not compiled | ❌ Not configured | ❌ Not tested | ❌ Not implemented |
| **macOS (Apple Silicon & Intel)** | ❌ **NO** (`ashpd` unconditional) | ❌ Not compiled | ❌ Not configured | ❌ Not tested | ❌ Not implemented |

---

## 1. Shared Core & Platform Adapter Trait Architecture

Keep the architecture lean — 6 focused traits in `src-tauri/src/application/interfaces/`, implemented in `src-tauri/src/infrastructure/platform/{linux,windows,macos}/` gated by `#[cfg(target_os = "...")]`:

```rust
#[async_trait]
pub trait ScreenCaptureProvider: Send + Sync {
    async fn capture_interactive(&self) -> Result<CapturedImage, AppError>;
    async fn capture_monitor_region(&self, rect: PhysicalRect) -> Result<CapturedImage, AppError>;
    fn check_permission(&self) -> PermissionStatus;
}

#[async_trait]
pub trait GlobalShortcutProvider: Send + Sync {
    async fn register(&self, action: ShortcutAction, binding: &Shortcut) -> Result<(), AppError>;
    async fn unregister(&self, action: ShortcutAction) -> Result<(), AppError>;
    fn capabilities(&self) -> ShortcutCapabilities;
}

pub trait ClipboardProvider: Send + Sync {
    fn write_text(&self, text: &str) -> Result<(), AppError>;
    fn read_text(&self) -> Result<String, AppError>;
    fn read_image(&self) -> Result<Option<DynamicImage>, AppError>; // Enables Clipboard-Image OCR
}

pub trait OcrEngine: Send + Sync {
    fn id(&self) -> &'static str;
    fn recognize(&self, img: &DynamicImage, opts: &OcrOptions) -> Result<OcrResult, AppError>;
    fn available_languages(&self) -> Result<Vec<LanguageInfo>, AppError>;
}

pub trait NotificationProvider: Send + Sync {
    fn notify(&self, title: &str, body: &str) -> Result<(), AppError>;
}

pub trait AutostartProvider: Send + Sync {
    fn is_enabled(&self) -> Result<bool, AppError>;
    fn set_enabled(&self, enabled: bool) -> Result<(), AppError>;
}
```

---

## 2. Platform-by-Platform Implementation Blueprint

### 2.1 Linux (Wayland & X11)
| Subsystem | Implementation | Edge Cases & Notes |
|---|---|---|
| **Screen Capture** | 1. `ashpd` XDG Screenshot Portal (`interactive(true)`) with explicit `ResponseError::Cancelled` check.<br>2. X11/non-portal fallback: `grim` + `slurp` (wlroots Wayland), `spectacle -b -r`, `gnome-screenshot --area`, `xfce4-screenshooter -r`, or built-in Tauri transparent overlay + `xcap` on X11. | Use `$XDG_RUNTIME_DIR` + `tempfile` (`0600`) for CLI fallbacks. Never double-trigger on user cancel (`TS-005`). |
| **Global Shortcuts** | 3-tier: `ashpd::GlobalShortcuts` (GNOME 48+/KDE/Hyprland) -> GNOME `gsettings` + `textshot --capture` single-instance (GNOME < 48 Wayland) -> `tauri-plugin-global-shortcut` (X11). | Zero root/sudo. |
| **OCR Engine** | Tesseract 5 (`tessdata_best`) + Rust `image` preprocessing; optional ONNX (`oar-ocr`). | **Portability warning:** Static-link or bundle `libtesseract` in AppImage/Flatpak so it doesn't crash on `libtesseract.so.4` vs `.so.5` distros! |
| **Clipboard** | `tauri-plugin-clipboard-manager` (`arboard` + `wl-clipboard-rs`) + `read_image()` for clipboard OCR. | Keep Rust tray process alive so Wayland/X11 clipboard ownership persists. |
| **System Tray** | Tauri `tray-icon` (`libayatana-appindicator3`). | Detect missing AppIndicator extension on GNOME and surface non-intrusive guidance in Settings. |
| **Notifications** | `tauri-plugin-notification` (`org.freedesktop.Notifications` / Portal). | Respect DND; never expose full sensitive OCR text in notification body by default. |
| **Autostart** | `tauri-plugin-autostart` (`~/.config/autostart/textshot.desktop` with `--hidden`). | Support Flatpak `org.freedesktop.portal.Background` if packaged as Flatpak. |
| **Packaging** | `.deb` (Ubuntu/Debian), `.rpm` (Fedora/RHEL), `.AppImage` (universal), future Flatpak. | Fix `.deb` metadata; make `gnome-screenshot` a `Recommends`/`Suggests` instead of hard `Depends`. |

### 2.2 Windows 10 & Windows 11
| Subsystem | Implementation | Edge Cases & Notes |
|---|---|---|
| **Screen Capture** | Built-in frameless transparent fullscreen overlay window per monitor (Tauri multi-monitor overlay spanning virtual desktop) + `xcap` / Windows Graphics Capture API (`Windows.Graphics.Capture`) or DXGI Desktop Duplication (`windows` crate). | **HiDPI / Mixed-DPI critical:** Set `PerMonitorV2` DPI awareness in manifest; convert logical selection rects using per-monitor `scale_factor`! Capture screen snapshot *before* displaying dim overlay so the screen freezes cleanly (like PowerToys/Snipping Tool). |
| **Global Shortcuts** | `tauri-plugin-global-shortcut` (`RegisterHotKey`). | Handle conflict with `Win+Shift+T` (PowerToys) and `Win+Shift+S` (Snipping Tool); default `Ctrl+Shift+2`. |
| **OCR Engine** | **Primary:** Native `Windows.Media.Ocr` (`windows` crate, 0 MB download, ~110 ms).<br>**Fallback/Power:** Bundled Tesseract (`tessdata_best`) for languages not installed in Windows Language Packs. | Check `OcrEngine::AvailableRecognizerLanguages()` and guide user or fall back seamlessly. |
| **Permissions** | No special screen-recording OS prompt required for desktop apps; handle UAC-elevated target windows gracefully. | Standard user privilege only. |
| **Clipboard / Tray / Notifications / Autostart** | `tauri-plugin-clipboard-manager`, Tauri `tray-icon` (Shell_NotifyIcon), `tauri-plugin-notification` (WinRT Toast), `tauri-plugin-autostart` (`HKCU\...\Run`). | Ensure AUMID is registered by MSI/NSIS installer so Windows Toast notifications show TextShot's name & icon. |
| **Packaging & Signing** | **NSIS (`.exe`)** for per-user zero-admin installs + **WiX MSI (`.msi`)** for enterprise IT deployment. | Sign binaries & installers with Authenticode (EV/OV cert via Azure Trusted Signing or DigiCert) to avoid SmartScreen warnings. |

### 2.3 macOS (Apple Silicon `aarch64-apple-darwin` & Intel `x86_64-apple-darwin`)
| Subsystem | Implementation | Edge Cases & Notes |
|---|---|---|
| **Screen Capture** | Native `ScreenCaptureKit` (`SCStream`/`SCScreenshotManager`, macOS 12.3+) + transparent crosshair overlay across Retina displays, OR native `screencapture -i -x <secure_tmp>` (leverages macOS's built-in interactive crosshair with zero overlay maintenance and handles Notch/Spaces/Retina automatically!). | **Recommendation:** Start with `screencapture -i -x` (instant native macOS UX, handles multiple Spaces & Retina 2× scaling perfectly) and upgrade to `ScreenCaptureKit` overlay if live magnifier/OCR preview is added. |
| **Permissions** | **Screen Recording (`CGPreflightScreenCaptureAccess` / `CGRequestScreenCaptureAccess`)** is mandatory on macOS 10.15+. | Build a dedicated first-run Permission Onboarding wizard explaining why Screen Recording is needed with a deep-link button to `x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture`. |
| **Global Shortcuts** | `tauri-plugin-global-shortcut` (Carbon `RegisterEventHotKey` — works **without** Accessibility permission!). | Default `Cmd+Shift+2` (avoid `Cmd+Shift+3/4/5` macOS screenshot defaults). |
| **OCR Engine** | **Primary:** Native **Apple Vision Framework (`VNRecognizeTextRequest`) via `objc2-vision`** (0 MB model, Neural Engine accelerated, ~95 ms, accurate English + Arabic on macOS 14+).<br>**Fallback:** Tesseract for unsupported scripts on older macOS 12–13. | Zero external runtime dependencies! |
| **Clipboard / Tray / Notifications / Autostart** | `NSPasteboard` (`tauri-plugin-clipboard-manager`), `NSStatusBar` menu bar icon (template monochrome icon!), `UNUserNotificationCenter`, `SMAppService` (`tauri-plugin-autostart`). | Set `ActivationPolicy::Accessory` (`LSUIElement` toggle) option so TextShot can live purely in the menu bar without cluttering the Dock. |
| **Packaging, Signing & Notarization** | Universal `.app` bundle inside `.dmg` (plus `.tar.gz` updater bundle). | Requires Apple Developer ID Application cert + `notarytool` notarization + stapling; unsigned macOS apps are blocked by Gatekeeper. |

---

## 3. Cargo Target Gating & Native Dependency Cleanup

```toml
[target.'cfg(target_os = "linux")'.dependencies]
ashpd = { version = "0.10", default-features = false, features = ["tokio"] }

[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.58", features = ["Media_Ocr", "Graphics_Imaging", "Storage_Streams"] }
xcap = "0.3"

[target.'cfg(target_os = "macos")'.dependencies]
objc2 = "0.5"
objc2-vision = "0.2"
objc2-foundation = "0.2"
```

---

## 4. Verification Protocol Before Claiming Cross-Platform Support

Never mark Windows or macOS as "supported" from compilation alone. Require 4 explicit graduation gates per OS:
1. **Gate 1 (Compile):** `cargo check` + `cargo test` green in GitHub Actions matrix (`ubuntu-24.04`, `windows-latest`, `macos-14`, `macos-13`).
2. **Gate 2 (Package):** Signed/bundled artifacts produced (`.deb`/`.AppImage`/`.rpm`, `.msi`/`.exe`, `.dmg`).
3. **Gate 3 (Smoke Install):** Automated VM/runner install, launch, version check, clean uninstall.
4. **Gate 4 (Native Manual QA):** Human/automated verification on real hardware covering Screen Recording permission denial/grant, Retina/HiDPI 125%/150%/200% scaling, dual-monitor selection, unfocused global hotkey, clipboard paste, and suspend/resume.
