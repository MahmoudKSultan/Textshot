use crate::application::interfaces::shortcut_provider::GlobalShortcutProvider;
use crate::domain::models::{ShortcutBackendStatus, ShortcutBindings, ShortcutTier};
use crate::shared::errors::AppError;
use async_trait::async_trait;
use parking_lot::Mutex;
use std::process::Command;
use std::sync::Arc;
use tauri::AppHandle;
use tauri_plugin_global_shortcut::GlobalShortcutExt;

const GNOME_MEDIA_KEYS_SCHEMA: &str = "org.gnome.settings-daemon.plugins.media-keys";
const GNOME_CUSTOM_BINDING_SCHEMA: &str =
    "org.gnome.settings-daemon.plugins.media-keys.custom-keybinding";
const TEXTSHOT_CAPTURE_PATH: &str =
    "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/textshot-capture/";
const TEXTSHOT_CODE_PATH: &str =
    "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/textshot-capture-code/";

pub type ShortcutCallback = Arc<dyn Fn(&str) + Send + Sync>;

/// Convert human accelerator (e.g. `Ctrl+Alt+S`, `Ctrl+Shift+2`) to GNOME/GTK `gsettings` syntax.
/// Uses canonical `<Primary>` for Ctrl and maps `Shift + digit` to XKB shifted keysyms
/// (`2` -> `at`, `3` -> `numbersign`, etc.) so Mutter/GNOME Shell actually fires the binding.
pub fn to_gtk_accelerator(shortcut: &str) -> Result<String, AppError> {
    let trimmed = shortcut.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let parts: Vec<&str> = trimmed
        .split('+')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() < 2 {
        return Err(AppError::InvalidInput(format!(
            "Global shortcut '{}' must include at least one modifier (e.g. Ctrl+Alt+S)",
            shortcut
        )));
    }
    let mut out = String::new();
    let mut has_shift = false;
    for &part in &parts[..parts.len() - 1] {
        match part.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "commandorcontrol" => out.push_str("<Primary>"),
            "shift" => {
                has_shift = true;
                out.push_str("<Shift>");
            }
            "alt" => out.push_str("<Alt>"),
            "super" | "meta" | "command" | "cmd" => out.push_str("<Super>"),
            other => {
                return Err(AppError::InvalidInput(format!(
                    "Unknown shortcut modifier '{}'",
                    other
                )));
            }
        }
    }
    let key = parts[parts.len() - 1];
    let gtk_key = match key.to_ascii_lowercase().as_str() {
        "enter" | "return" => "Return".to_string(),
        "space" => "space".to_string(),
        "comma" | "," => "comma".to_string(),
        "period" | "." => "period".to_string(),
        "escape" | "esc" => {
            return Err(AppError::InvalidInput(
                "Escape cannot be bound as a global shortcut".to_string(),
            ))
        }
        "1" if has_shift => "exclam".to_string(),
        "2" if has_shift => "at".to_string(),
        "3" if has_shift => "numbersign".to_string(),
        "4" if has_shift => "dollar".to_string(),
        "5" if has_shift => "percent".to_string(),
        "6" if has_shift => "asciicircum".to_string(),
        "7" if has_shift => "ampersand".to_string(),
        "8" if has_shift => "asterisk".to_string(),
        "9" if has_shift => "parenleft".to_string(),
        "0" if has_shift => "parenright".to_string(),
        k if k.len() == 1 => k.to_string(),
        _ => key.to_string(),
    };
    out.push_str(&gtk_key);
    Ok(out)
}

/// Convert human accelerator (`Ctrl+Shift+2`) to XDG GlobalShortcuts Portal trigger (`CTRL+SHIFT+2`).
pub fn to_xdg_trigger(shortcut: &str) -> String {
    shortcut
        .split('+')
        .map(|p| match p.trim().to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "commandorcontrol" => "CTRL".to_string(),
            "shift" => "SHIFT".to_string(),
            "alt" => "ALT".to_string(),
            "super" | "meta" | "command" => "LOGO".to_string(),
            k => k.to_string(),
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Parse GVariant string array returned by `gsettings get ... custom-keybindings`,
/// e.g. `@as []` or `['/org/gnome/.../custom0/', '/org/gnome/.../textshot-capture/']`.
pub fn parse_gsettings_str_array(raw: &str) -> Vec<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "@as []" || trimmed == "[]" {
        return Vec::new();
    }
    let inner = trimmed
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(trimmed);

    inner
        .split(',')
        .map(|s| s.trim().trim_matches('\'').trim_matches('"').to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Format paths back into a valid GVariant `as` literal for `gsettings set`.
pub fn format_gsettings_str_array(items: &[String]) -> String {
    if items.is_empty() {
        return "@as []".to_string();
    }
    let quoted: Vec<String> = items
        .iter()
        .map(|s| format!("'{}'", s.replace('\'', "")))
        .collect();
    format!("[{}]", quoted.join(", "))
}

pub fn resolved_cli_binary() -> String {
    if let Ok(appimage) = std::env::var("APPIMAGE") {
        if !appimage.trim().is_empty() {
            return appimage;
        }
    }
    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| "textshot".to_string())
}

pub fn is_wayland_session() -> bool {
    std::env::var("XDG_SESSION_TYPE")
        .map(|v| v.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false)
        || std::env::var("WAYLAND_DISPLAY").is_ok()
}

pub fn is_gnome_desktop() -> bool {
    std::env::var("XDG_CURRENT_DESKTOP")
        .map(|v| v.to_ascii_lowercase().contains("gnome"))
        .unwrap_or(false)
}

pub struct LinuxGlobalShortcutProvider {
    app: AppHandle,
    callback: ShortcutCallback,
    portal_available: Mutex<Option<bool>>,
    portal_task_active: Mutex<bool>,
}

impl LinuxGlobalShortcutProvider {
    pub fn new(app: AppHandle, callback: ShortcutCallback) -> Self {
        Self {
            app,
            callback,
            portal_available: Mutex::new(None),
            portal_task_active: Mutex::new(false),
        }
    }

    async fn check_xdg_portal_available(&self) -> bool {
        if let Some(cached) = *self.portal_available.lock() {
            return cached;
        }
        let available = ashpd::desktop::global_shortcuts::GlobalShortcuts::new()
            .await
            .is_ok();
        *self.portal_available.lock() = Some(available);
        tracing::info!(
            portal_global_shortcuts = available,
            "Probed org.freedesktop.portal.GlobalShortcuts"
        );
        available
    }

    fn run_gsettings(args: &[&str]) -> Result<String, AppError> {
        let out = Command::new("/usr/bin/gsettings")
            .args(args)
            .output()
            .map_err(|e| AppError::ShortcutUnavailable(format!("gsettings failed: {}", e)))?;
        if !out.status.success() {
            return Err(AppError::ShortcutUnavailable(
                String::from_utf8_lossy(&out.stderr).trim().to_string(),
            ));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    fn read_gnome_custom_paths() -> Result<Vec<String>, AppError> {
        let raw = Self::run_gsettings(&["get", GNOME_MEDIA_KEYS_SCHEMA, "custom-keybindings"])?;
        Ok(parse_gsettings_str_array(&raw))
    }

    fn write_gnome_custom_paths(paths: &[String]) -> Result<(), AppError> {
        let encoded = format_gsettings_str_array(paths);
        Self::run_gsettings(&[
            "set",
            GNOME_MEDIA_KEYS_SCHEMA,
            "custom-keybindings",
            &encoded,
        ])?;
        Ok(())
    }

    fn check_gnome_binding_conflict(
        existing_paths: &[String],
        target_path: &str,
        gtk_binding: &str,
    ) -> Result<(), AppError> {
        for p in existing_paths {
            if p == target_path {
                continue;
            }
            let schema_path = format!("{}:{}", GNOME_CUSTOM_BINDING_SCHEMA, p);
            if let Ok(existing_binding) = Self::run_gsettings(&["get", &schema_path, "binding"]) {
                let cleaned = existing_binding.trim().trim_matches('\'');
                if !cleaned.is_empty() && cleaned.eq_ignore_ascii_case(gtk_binding) {
                    let other_name = Self::run_gsettings(&["get", &schema_path, "name"])
                        .unwrap_or_else(|_| "another shortcut".to_string());
                    return Err(AppError::ShortcutConflict(format!(
                        "{} is already assigned to {} in GNOME Keyboard Settings",
                        gtk_binding,
                        other_name.trim().trim_matches('\'')
                    )));
                }
            }
        }
        Ok(())
    }

    /// Atomically register one or more GNOME custom keybindings in a single read-modify-write
    /// of `custom-keybindings` (prevents `dconf` async flush races between consecutive calls).
    fn register_gnome_keybindings_batch(
        entries: &[(&str, &str, &str, &str)],
    ) -> Result<(), AppError> {
        let mut paths = Self::read_gnome_custom_paths()?;

        for &(path, _name, _command, gtk_binding) in entries {
            Self::check_gnome_binding_conflict(&paths, path, gtk_binding)?;
        }

        for &(path, name, command, gtk_binding) in entries {
            let schema_path = format!("{}:{}", GNOME_CUSTOM_BINDING_SCHEMA, path);
            Self::run_gsettings(&["set", &schema_path, "name", name])?;
            Self::run_gsettings(&["set", &schema_path, "command", command])?;
            Self::run_gsettings(&["set", &schema_path, "binding", gtk_binding])?;
            if !paths.iter().any(|p| p == path) {
                paths.push(path.to_string());
            }
        }

        Self::write_gnome_custom_paths(&paths)?;
        Ok(())
    }

    fn unregister_gnome_keybindings() -> Result<(), AppError> {
        let mut paths = Self::read_gnome_custom_paths()?;
        let original_len = paths.len();
        paths.retain(|p| p != TEXTSHOT_CAPTURE_PATH && p != TEXTSHOT_CODE_PATH);
        if paths.len() != original_len {
            Self::write_gnome_custom_paths(&paths)?;
        }
        for p in [TEXTSHOT_CAPTURE_PATH, TEXTSHOT_CODE_PATH] {
            let schema_path = format!("{}:{}", GNOME_CUSTOM_BINDING_SCHEMA, p);
            let _ = Self::run_gsettings(&["reset-recursively", &schema_path]);
        }
        Ok(())
    }

    async fn sync_via_xdg_portal(
        &self,
        bindings: &ShortcutBindings,
    ) -> Result<ShortcutBackendStatus, AppError> {
        use ashpd::desktop::global_shortcuts::{GlobalShortcuts, NewShortcut};

        let portal = GlobalShortcuts::new()
            .await
            .map_err(|e| AppError::ShortcutUnavailable(format!("Portal init failed: {:?}", e)))?;
        let session = portal.create_session().await.map_err(|e| {
            AppError::ShortcutUnavailable(format!("Portal session failed: {:?}", e))
        })?;

        let mut to_bind = Vec::new();
        if !bindings.capture.trim().is_empty() {
            to_bind.push(
                NewShortcut::new("capture", "Capture screen region and copy OCR text")
                    .preferred_trigger(Some(to_xdg_trigger(&bindings.capture).as_str())),
            );
        }
        if !bindings.capture_code.trim().is_empty() {
            to_bind.push(
                NewShortcut::new("capture_code", "Capture code region (preserve indentation)")
                    .preferred_trigger(Some(to_xdg_trigger(&bindings.capture_code).as_str())),
            );
        }

        if !to_bind.is_empty() {
            let _ = portal.bind_shortcuts(&session, &to_bind, None).await;
        }

        let mut active_guard = self.portal_task_active.lock();
        if !*active_guard {
            *active_guard = true;
            let cb = Arc::clone(&self.callback);
            tauri::async_runtime::spawn(async move {
                if let Ok(mut stream) = portal.receive_activated().await {
                    use futures_util::StreamExt;
                    while let Some(activated) = stream.next().await {
                        let id = activated.shortcut_id().to_string();
                        tracing::info!(shortcut_id = %id, "XDG GlobalShortcuts portal activated");
                        cb(&id);
                    }
                }
            });
        }

        Ok(ShortcutBackendStatus {
            tier: ShortcutTier::XdgGlobalShortcutsPortal,
            active: true,
            needs_user_consent: false,
            registered_capture: (!bindings.capture.is_empty()).then(|| bindings.capture.clone()),
            registered_capture_code: (!bindings.capture_code.is_empty())
                .then(|| bindings.capture_code.clone()),
            message: "Global shortcuts active via XDG Desktop Portal.".to_string(),
            manual_cli_command: format!("{} --capture", resolved_cli_binary()),
        })
    }

    fn sync_via_x11(&self, bindings: &ShortcutBindings) -> Result<ShortcutBackendStatus, AppError> {
        let mgr = self.app.global_shortcut();
        let _ = mgr.unregister_all();

        let mut reg_capture = None;
        let mut reg_code = None;

        if !bindings.capture.trim().is_empty() {
            let cb = Arc::clone(&self.callback);
            let spec = bindings.capture.clone();
            mgr.on_shortcut(spec.as_str(), move |_app, _sc, event| {
                if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                    cb("capture");
                }
            })
            .map_err(|e| AppError::ShortcutConflict(format!("{}: {}", spec, e)))?;
            reg_capture = Some(spec);
        }

        if !bindings.capture_code.trim().is_empty() {
            let cb = Arc::clone(&self.callback);
            let spec = bindings.capture_code.clone();
            if let Ok(()) = mgr.on_shortcut(spec.as_str(), move |_app, _sc, event| {
                if event.state == tauri_plugin_global_shortcut::ShortcutState::Pressed {
                    cb("capture_code");
                }
            }) {
                reg_code = Some(spec);
            }
        }

        Ok(ShortcutBackendStatus {
            tier: ShortcutTier::NativeGlobalShortcut,
            active: reg_capture.is_some(),
            needs_user_consent: false,
            registered_capture: reg_capture,
            registered_capture_code: reg_code,
            message: "Global shortcuts active via native X11 binding.".to_string(),
            manual_cli_command: format!("{} --capture", resolved_cli_binary()),
        })
    }
}

#[async_trait]
impl GlobalShortcutProvider for LinuxGlobalShortcutProvider {
    async fn sync_bindings(
        &self,
        bindings: &ShortcutBindings,
        gnome_consent: bool,
    ) -> Result<ShortcutBackendStatus, AppError> {
        let exe = resolved_cli_binary();
        let manual_cmd = format!("{} --capture", exe);

        // Tier 1: XDG GlobalShortcuts Portal (GNOME 48+, KDE Plasma 5.27+/6, Hyprland)
        if is_wayland_session() && self.check_xdg_portal_available().await {
            if let Ok(st) = self.sync_via_xdg_portal(bindings).await {
                return Ok(st);
            }
        }

        // Tier 2: Official GNOME Custom Keybindings via gsettings (Ubuntu 24.04 GNOME 46 Wayland!)
        if is_wayland_session() && is_gnome_desktop() {
            if !gnome_consent {
                return Ok(ShortcutBackendStatus {
                    tier: ShortcutTier::GnomeCustomKeybinding,
                    active: false,
                    needs_user_consent: true,
                    registered_capture: None,
                    registered_capture_code: None,
                    message: "GNOME 46 Wayland requires permission to register a custom system shortcut via GNOME Keyboard Settings (no root required).".to_string(),
                    manual_cli_command: manual_cmd,
                });
            }

            let mut reg_capture = None;
            let mut reg_code = None;
            let mut batch: Vec<(&str, &str, String, String)> = Vec::new();

            if !bindings.capture.trim().is_empty() {
                let gtk = to_gtk_accelerator(&bindings.capture)?;
                let cmd = format!("{} --capture", exe);
                batch.push((
                    TEXTSHOT_CAPTURE_PATH,
                    "TextShot — Capture Screen Text",
                    cmd,
                    gtk,
                ));
                reg_capture = Some(bindings.capture.clone());
            }

            if !bindings.capture_code.trim().is_empty() {
                if let Ok(gtk) = to_gtk_accelerator(&bindings.capture_code) {
                    let cmd = format!("{} --capture-code", exe);
                    batch.push((
                        TEXTSHOT_CODE_PATH,
                        "TextShot — Capture Code (Preserve Indent)",
                        cmd,
                        gtk,
                    ));
                    reg_code = Some(bindings.capture_code.clone());
                }
            }

            if !batch.is_empty() {
                let refs: Vec<(&str, &str, &str, &str)> = batch
                    .iter()
                    .map(|(p, n, c, b)| (*p, *n, c.as_str(), b.as_str()))
                    .collect();
                Self::register_gnome_keybindings_batch(&refs)?;
            }

            tracing::info!(
                capture = ?reg_capture,
                code = ?reg_code,
                "Registered GNOME custom keybindings via gsettings"
            );

            return Ok(ShortcutBackendStatus {
                tier: ShortcutTier::GnomeCustomKeybinding,
                active: reg_capture.is_some(),
                needs_user_consent: false,
                registered_capture: reg_capture,
                registered_capture_code: reg_code,
                message:
                    "Global shortcuts active via GNOME Keyboard Settings (single-instance IPC)."
                        .to_string(),
                manual_cli_command: manual_cmd,
            });
        }

        // Tier 3: Native X11 global hotkeys
        if !is_wayland_session() {
            return self.sync_via_x11(bindings);
        }

        // Other Wayland compositors without GlobalShortcuts portal (e.g. Sway, River, Niri)
        Ok(ShortcutBackendStatus {
            tier: ShortcutTier::ManualCompositorCli,
            active: false,
            needs_user_consent: false,
            registered_capture: None,
            registered_capture_code: None,
            message: format!(
                "Bind your Wayland compositor shortcut to `{}` for instant background capture.",
                manual_cmd
            ),
            manual_cli_command: manual_cmd,
        })
    }

    async fn unregister_all(&self) -> Result<(), AppError> {
        let _ = self.app.global_shortcut().unregister_all();
        if is_gnome_desktop() {
            let _ = Self::unregister_gnome_keybindings();
        }
        Ok(())
    }

    async fn status(
        &self,
        bindings: &ShortcutBindings,
        gnome_consent: bool,
    ) -> ShortcutBackendStatus {
        let manual_cmd = format!("{} --capture", resolved_cli_binary());
        if is_wayland_session() && self.check_xdg_portal_available().await {
            return ShortcutBackendStatus {
                tier: ShortcutTier::XdgGlobalShortcutsPortal,
                active: true,
                needs_user_consent: false,
                registered_capture: Some(bindings.capture.clone()),
                registered_capture_code: Some(bindings.capture_code.clone()),
                message: "Global shortcuts supported via XDG Desktop Portal.".to_string(),
                manual_cli_command: manual_cmd,
            };
        }
        if is_wayland_session() && is_gnome_desktop() {
            let paths = Self::read_gnome_custom_paths().unwrap_or_default();
            let active = gnome_consent && paths.iter().any(|p| p == TEXTSHOT_CAPTURE_PATH);
            return ShortcutBackendStatus {
                tier: ShortcutTier::GnomeCustomKeybinding,
                active,
                needs_user_consent: !gnome_consent,
                registered_capture: active.then(|| bindings.capture.clone()),
                registered_capture_code: (active && paths.iter().any(|p| p == TEXTSHOT_CODE_PATH))
                    .then(|| bindings.capture_code.clone()),
                message: if active {
                    "Global shortcuts active via GNOME Keyboard Settings.".to_string()
                } else {
                    "Click 'Enable GNOME Shortcut' to register a system-wide hotkey (no root required).".to_string()
                },
                manual_cli_command: manual_cmd,
            };
        }
        if !is_wayland_session() {
            return ShortcutBackendStatus {
                tier: ShortcutTier::NativeGlobalShortcut,
                active: !bindings.capture.is_empty(),
                needs_user_consent: false,
                registered_capture: Some(bindings.capture.clone()),
                registered_capture_code: Some(bindings.capture_code.clone()),
                message: "Global shortcuts active via native X11 binding.".to_string(),
                manual_cli_command: manual_cmd,
            };
        }
        ShortcutBackendStatus {
            tier: ShortcutTier::ManualCompositorCli,
            active: false,
            needs_user_consent: false,
            registered_capture: None,
            registered_capture_code: None,
            message: format!("Bind your compositor shortcut to `{}`.", manual_cmd),
            manual_cli_command: manual_cmd,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_human_shortcuts_to_gtk_and_xdg_formats() {
        assert_eq!(to_gtk_accelerator("Ctrl+Alt+S").unwrap(), "<Primary><Alt>s");
        assert_eq!(
            to_gtk_accelerator("Ctrl+Shift+2").unwrap(),
            "<Primary><Shift>at"
        );
        assert_eq!(to_gtk_accelerator("Alt+Shift+T").unwrap(), "<Alt><Shift>t");
        assert_eq!(
            to_gtk_accelerator("Super+Shift+S").unwrap(),
            "<Super><Shift>s"
        );
        assert_eq!(to_xdg_trigger("Ctrl+Alt+S"), "CTRL+ALT+s");
        assert!(to_gtk_accelerator("Escape").is_err());
        assert!(to_gtk_accelerator("A").is_err());
    }

    #[test]
    fn parses_and_formats_gsettings_arrays_preserving_existing_entries() {
        assert_eq!(parse_gsettings_str_array("@as []"), Vec::<String>::new());
        let raw = "['/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/custom0/']";
        let mut parsed = parse_gsettings_str_array(raw);
        assert_eq!(parsed.len(), 1);
        parsed.push(TEXTSHOT_CAPTURE_PATH.to_string());
        let formatted = format_gsettings_str_array(&parsed);
        assert!(formatted.contains("custom0/"));
        assert!(formatted.contains("textshot-capture/"));
        assert_eq!(parse_gsettings_str_array(&formatted), parsed);
    }
}
