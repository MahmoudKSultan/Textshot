# TextShot — Global Keyboard Shortcuts Analysis

**Priority:** CRITICAL (`TS-001`, `TS-004`, `TS-015`)  
**Audited Host Verification:** Ubuntu 24.04.3 LTS, GNOME Shell 46.0, Wayland (`wayland-0`), `xdg-desktop-portal 1.18.4`, `xdg-desktop-portal-gnome 46.2`, `xdg-desktop-portal-gtk 1.15.1`.

---

## 1. Root Cause Analysis of the Current Failure

1. **Zero OS-level global shortcut code exists in TextShot:**
   - `src-tauri/Cargo.toml` does not include `tauri-plugin-global-shortcut`, `global-hotkey`, `ashpd` `GlobalShortcuts`, or any CLI/single-instance IPC mechanism.
   - `src/features/capture/components/CapturePanel.tsx:47-56` attaches a WebView-local `document.addEventListener("keydown", ...)` checking hardcoded `(e.ctrlKey || e.metaKey) && e.key === "Enter"`.
   - Browser/WebView `keydown` events **only fire when the TextShot window has OS keyboard focus**. Live test `MT-10` proved that pressing `Ctrl+Enter` while TextShot is minimized produces **0 bytes of log output**.
2. **In-app custom shortcuts are also completely broken (`TS-004`):**
   - `useShortcuts.ts` stores bindings in `localStorage`, but `CapturePanel.tsx:31` never calls `register()`. Both customized capture bindings (`Ctrl+Shift+X`) and `Toggle Settings` (`Ctrl+,`) silently do nothing.
3. **Why naive Tauri global-shortcut plugins STILL fail on Ubuntu 24.04 GNOME Wayland:**
   - **Wayland Security Model:** Wayland strictly prohibits applications from passively eavesdropping on global keystrokes (`XGrabKey` only intercepts XWayland-focused apps, NOT native Wayland apps like GNOME Shell, Firefox, Chrome, VS Code, or Alacritty).
   - **Verified Portal Gap on Ubuntu 24.04 LTS:** Introspecting `org.freedesktop.portal.Desktop` (`busctl --user introspect`) and `/usr/share/xdg-desktop-portal/portals/gnome.portal` on this machine confirmed:
     ```text
     Interfaces=Access;Account;AppChooser;Background;Clipboard;DynamicLauncher;
                FileChooser;InputCapture;Lockdown;Print;RemoteDesktop;
                ScreenCast;Screenshot;Settings;Wallpaper;
     ```
     **`org.freedesktop.portal.GlobalShortcuts` IS NOT AVAILABLE on Ubuntu 24.04 LTS (GNOME 46).** GNOME only merged `GlobalShortcuts` portal support in **GNOME 48** (`xdg-desktop-portal-gnome 48`, Ubuntu 25.04+ / Fedora 42+).

---

## 2. Platform & Compositor Capability Matrix

| Platform / Compositor | `XGrabKey` / `tauri-plugin-global-shortcut` | XDG `GlobalShortcuts` Portal | Native Compositor Binding (`textshot --capture`) | Recommended Primary Method |
|---|---|---|---|---|
| **Ubuntu 24.04 / GNOME 40–47 Wayland** | ❌ Broken (XWayland only) | ❌ Not available | ✅ **`gsettings` Custom Keybinding** (zero root!) | **Tier 2: GNOME `gsettings` + Single-Instance IPC** |
| **GNOME 48+ Wayland (Ubuntu 25.04+, Fedora 42+)** | ❌ Broken | ✅ Native (`ashpd`) | ✅ Works | **Tier 1: XDG `GlobalShortcuts` Portal** |
| **KDE Plasma 5.27+ / 6 Wayland** | ❌ Broken | ✅ Native (`ashpd`) | ✅ `kglobalaccel` | **Tier 1: XDG `GlobalShortcuts` Portal** |
| **Hyprland Wayland** | ❌ Broken | ✅ Native (`xdg-desktop-portal-hyprland`) | ✅ `hyprland.conf` | **Tier 1: XDG `GlobalShortcuts` Portal** |
| **Sway / i3 / River / Niri / wlroots** | ❌ Broken (Wayland) | ⚠️ Partial | ✅ Native WM config (`bindsym ... exec textshot --capture`) | **CLI Trigger + Guided One-Line Config Snippet** |
| **Linux X11 (XFCE, Cinnamon, MATE, i3, GNOME Xorg)** | ✅ Works (`XGrabKey`) | ❌ N/A | ✅ Works | **Tier 3: `tauri-plugin-global-shortcut`** |
| **Windows 10 / 11** | ✅ Works (`RegisterHotKey`) | N/A | N/A | **Tier 3: `tauri-plugin-global-shortcut`** |
| **macOS (Apple Silicon & Intel)** | ✅ Works (`RegisterEventHotKey` / Carbon) | N/A | N/A | **Tier 3: `tauri-plugin-global-shortcut`** |

---

## 3. Recommended Zero-Root 3-Tier `GlobalShortcutProvider` Architecture

All three tiers converge on the exact same Rust `CaptureOrchestrator::trigger_background_capture()` pipeline — zero root, zero `uinput`/`evdev` security bypasses, zero keyloggers.

### Foundation: Single-Instance Daemon + Fast CLI Trigger (`textshot --capture`)
Add `tauri-plugin-single-instance` (or a `$XDG_RUNTIME_DIR/textshot.sock` Unix socket / D-Bus name `com.textshot.desktop`):
1. When TextShot is running in the background (tray daemon), launching `textshot --capture` detects the primary instance, sends `"capture"` over IPC, and exits in **< 5 ms** (never spawning a second WebKitGTK process!).
2. If TextShot is *not* running yet, `textshot --capture` starts headless (without opening the main window), captures -> OCR -> copies to clipboard -> notifies -> stays in tray (or exits after clipboard persistence handoff).

### Tier 1: XDG `GlobalShortcuts` Portal (GNOME 48+, KDE Plasma, Hyprland)
- Probe `org.freedesktop.portal.GlobalShortcuts` via `ashpd::desktop::global_shortcuts::GlobalShortcuts::new().await`.
- Call `create_session()`, `bind_shortcuts()` with `preferred_trigger` (e.g., `"<Control><Shift>2"` or `"<Super><Shift>t"`), and listen on the `receive_activated()` D-Bus stream.
- **Advantages:** Native OS conflict detection, user-visible shortcut management in System Settings, survives suspend/resume, Flatpak/Snap sandbox compliant.

### Tier 2: Official GNOME Custom Keybinding via `gsettings` (Ubuntu 24.04 GNOME 46 Wayland!)
- Detected when `XDG_SESSION_TYPE == "wayland"` AND `XDG_CURRENT_DESKTOP` contains `GNOME` AND Tier 1 portal returns `NotSupported` / `InterfaceNotFound`.
- Uses standard, unprivileged GNOME user schema (`gsettings` / `gio::Settings` — the exact same API GNOME Control Center uses!):
  - Reads `org.gnome.settings-daemon.plugins.media-keys custom-keybindings`.
  - Appends `/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/textshot-capture/` (idempotent, never clobbers other user keybindings!).
  - Sets:
    - `name`: `'TextShot — Capture Screen Text'`
    - `command`: `'<resolved_binary_path> --capture'`
    - `binding`: `'<Control><Shift>2'` (or user's configured accelerator in GTK format)
- **Lifecycle:**
  - **Update shortcut:** Updates `binding` key cleanly in place.
  - **Unregister / Uninstall / Disable:** Removes only the `textshot-capture` entry from `custom-keybindings` and resets its sub-keys.
  - **Suspend & Resume:** Managed natively by `gsd-media-keys` (100% immune to suspend/resume drops).
  - **User Transparency:** Show a clear one-time consent prompt ("Register system shortcut in GNOME Keyboard Settings") with exact status indicator (`Global Shortcut: Active via GNOME Settings`).

### Tier 3: `tauri-plugin-global-shortcut` (Linux X11, Windows, macOS)
- Uses `RegisterHotKey` (Windows), `RegisterEventHotKey` (macOS — does **not** require full Accessibility permission for standard hotkeys!), and `XGrabKey` (Linux X11).
- Properly unregisters old shortcut before registering new shortcut; returns structured `ShortcutConflict` error if another app already owns the binding (e.g., `Ctrl+Shift+S` conflicting with browser screenshot or Flameshot).

---

## 4. End-to-End Frictionless Background Lifecycle Details

| Concern | Current Issue | Production Solution |
|---|---|---|
| **Default Shortcut Choice** | `Ctrl+Enter` conflicts with sending messages in Slack/Discord/email/terminals! | Change default global capture shortcut to **`Ctrl+Shift+2`** (Linux/Win) / **`Cmd+Shift+2`** (macOS) or **`Alt+Shift+T`** — never `Ctrl+Enter`! |
| **Window Self-Capture** | Tray `"capture"` calls `unminimize()` + `set_focus()` (`TS-015`). | Never raise window on Tray/Global capture. If main window is visible and "Hide window on capture" is enabled, call `window.hide()` + 150 ms compositor settle delay before capture, then optionally restore. |
| **Focus Restoration** | Focusing TextShot steals focus from user's editor/browser. | Silent background capture never takes focus; after GNOME portal/overlay closes, compositor automatically returns focus to the user's previous window. |
| **Clipboard Persistence (Wayland/X11)** | On Linux, clipboard data vanishes if the owning process exits (unless a clipboard manager like `clipboard-indicator` is running). | Keep the lightweight Rust background tray process alive (it owns the Wayland/X11 clipboard selection cleanly while consuming ~20 MB RAM if WebView is destroyed when hidden!). |
| **Multiple Rapid Activations** | Unbounded threads & temp file collisions (`TS-014`). | `AtomicBool` `capture_in_progress` guard with RAII drop reset + 300 ms debounce. |
| **Suspend & Resume** | X11 grabs can occasionally drop after display-server reset; portals/gsettings survive natively. | Re-verify X11/Windows hotkey registration on `Resume` power event (D-Bus `org.freedesktop.login1.Manager::PrepareForSleep(false)`). |
| **Autostart on Login** | Not implemented. | Add `tauri-plugin-autostart` (`~/.config/autostart/textshot.desktop` on Linux, Registry `HKCU\...\Run` on Windows, `SMAppService`/LaunchAgent on macOS) with `--hidden` startup flag so TextShot starts silently in the tray. |
