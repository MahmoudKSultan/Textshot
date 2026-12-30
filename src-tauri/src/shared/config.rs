use crate::domain::models::{ExtractionMode, OcrHistoryItem, ShortcutBindings, ThemePreference};
use crate::shared::errors::AppError;
use crate::shared::utils::{atomic_write_private, validate_language_spec};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const CURRENT_SCHEMA_VERSION: u32 = 3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct AppSettings {
    pub schema_version: u32,
    pub ocr_language: String,
    pub extraction_mode: ExtractionMode,
    pub ocr_engine: String,
    pub auto_copy: bool,
    pub additive_mode: bool,
    pub show_confidence: bool,
    pub save_screenshot: bool,
    pub hide_window_on_capture: bool,
    pub open_window_after_capture: bool,
    pub close_to_tray: bool,
    pub low_memory_background: bool,
    pub start_hidden: bool,
    pub launch_at_startup: bool,
    pub notify_on_capture: bool,
    pub notify_include_preview: bool,
    pub strip_bidi_controls: bool,
    pub history_enabled: bool,
    pub history_max_items: usize,
    pub history_retention_days: u32,
    pub theme: ThemePreference,
    pub shortcuts: ShortcutBindings,
    pub gnome_shortcut_consent: bool,
    pub onboarding_completed: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            ocr_language: "auto".to_string(),
            extraction_mode: ExtractionMode::Auto,
            ocr_engine: "auto".to_string(),
            auto_copy: true,
            additive_mode: false,
            show_confidence: true,
            save_screenshot: false,
            hide_window_on_capture: true,
            open_window_after_capture: false,
            close_to_tray: true,
            low_memory_background: cfg!(target_os = "linux"),
            start_hidden: false,
            launch_at_startup: false,
            notify_on_capture: true,
            notify_include_preview: false, // Privacy-safe default: never show captured text in OS notifications
            strip_bidi_controls: true,
            history_enabled: false, // Opt-in privacy default
            history_max_items: 25,
            history_retention_days: 7,
            theme: ThemePreference::System,
            shortcuts: ShortcutBindings::default(),
            gnome_shortcut_consent: false,
            onboarding_completed: false,
        }
    }
}

impl AppSettings {
    pub fn validate_and_migrate(mut self) -> Result<Self, AppError> {
        self.ocr_language = validate_language_spec(&self.ocr_language)?;
        if self.history_max_items == 0 {
            self.history_max_items = 25;
        }
        if self.history_max_items > 200 {
            self.history_max_items = 200;
        }
        if self.history_retention_days == 0 {
            self.history_retention_days = 7;
        }
        if self.schema_version < CURRENT_SCHEMA_VERSION {
            // Migrate v0/v1 legacy defaults (e.g. "eng+ara+fra+spa" -> "auto")
            if self.ocr_language == "eng+ara+fra+spa" {
                self.ocr_language = "auto".to_string();
            }
            // Migrate v2 Shift+digit defaults that fail XKB keysym matching on GNOME Wayland
            if self.schema_version < 3 {
                if self.shortcuts.capture == "Ctrl+Shift+2" {
                    self.shortcuts.capture = "Ctrl+Alt+S".to_string();
                }
                if self.shortcuts.capture_code == "Ctrl+Shift+3" {
                    self.shortcuts.capture_code = "Ctrl+Alt+C".to_string();
                }
                if self.shortcuts.capture_clipboard == "Ctrl+Shift+4" {
                    self.shortcuts.capture_clipboard = "Ctrl+Alt+V".to_string();
                }
            }
            self.schema_version = CURRENT_SCHEMA_VERSION;
        }
        Ok(self)
    }
}

/// Manages atomic settings and opt-in history storage in the user's config directory.
#[derive(Debug, Clone)]
pub struct ConfigStore {
    settings_path: PathBuf,
    history_path: PathBuf,
}

impl ConfigStore {
    pub fn new(config_dir: PathBuf) -> Self {
        Self {
            settings_path: config_dir.join("settings.json"),
            history_path: config_dir.join("history.json"),
        }
    }

    pub fn default_config_dir() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(std::env::temp_dir)
            .join("textshot")
    }

    pub fn settings_path(&self) -> &Path {
        &self.settings_path
    }

    pub fn load_settings(&self) -> AppSettings {
        let raw = match fs::read_to_string(&self.settings_path) {
            Ok(s) => s,
            Err(_) => return AppSettings::default(),
        };

        match serde_json::from_str::<AppSettings>(&raw) {
            Ok(parsed) => {
                let prev_ver = parsed.schema_version;
                match parsed.validate_and_migrate() {
                    Ok(migrated) => {
                        if prev_ver < CURRENT_SCHEMA_VERSION {
                            let _ = self.save_settings(&migrated);
                        }
                        migrated
                    }
                    Err(e) => {
                        tracing::warn!("Invalid settings values, reverting to defaults: {}", e);
                        AppSettings::default()
                    }
                }
            }
            Err(e) => {
                tracing::warn!("Corrupt settings.json, reverting to defaults: {}", e);
                AppSettings::default()
            }
        }
    }

    pub fn save_settings(&self, settings: &AppSettings) -> Result<(), AppError> {
        let validated = settings.clone().validate_and_migrate()?;
        let json = serde_json::to_vec_pretty(&validated)
            .map_err(|e| AppError::StorageError(format!("Failed to serialize settings: {}", e)))?;
        atomic_write_private(&self.settings_path, &json)
    }

    pub fn load_history(&self, retention_days: u32, max_items: usize) -> Vec<OcrHistoryItem> {
        let raw = match fs::read_to_string(&self.history_path) {
            Ok(s) => s,
            Err(_) => return Vec::new(),
        };
        let mut items: Vec<OcrHistoryItem> = serde_json::from_str(&raw).unwrap_or_default();
        prune_history(&mut items, retention_days, max_items);
        items
    }

    pub fn save_history(&self, items: &[OcrHistoryItem]) -> Result<(), AppError> {
        let json = serde_json::to_vec_pretty(items)
            .map_err(|e| AppError::StorageError(format!("Failed to serialize history: {}", e)))?;
        atomic_write_private(&self.history_path, &json)
    }

    pub fn clear_history(&self) -> Result<(), AppError> {
        if self.history_path.exists() {
            fs::remove_file(&self.history_path)
                .map_err(|e| AppError::StorageError(format!("Failed to delete history: {}", e)))?;
        }
        Ok(())
    }
}

pub fn prune_history(items: &mut Vec<OcrHistoryItem>, retention_days: u32, max_items: usize) {
    let cutoff = chrono::Local::now().naive_local()
        - chrono::Duration::days(i64::from(retention_days.max(1)));
    items.retain(|item| {
        chrono::NaiveDateTime::parse_from_str(&item.timestamp_iso, "%Y-%m-%dT%H:%M:%S")
            .map(|dt| dt >= cutoff)
            .unwrap_or(true)
    });
    if items.len() > max_items {
        items.truncate(max_items);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_roundtrip_and_persistence() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ConfigStore::new(dir.path().to_path_buf());

        let s = AppSettings {
            auto_copy: false,
            save_screenshot: true,
            ocr_language: "eng+ara".to_string(),
            theme: ThemePreference::Dark,
            ..Default::default()
        };
        store.save_settings(&s).expect("save");

        let loaded = store.load_settings();
        assert!(!loaded.auto_copy);
        assert!(loaded.save_screenshot);
        assert_eq!(loaded.ocr_language, "eng+ara");
        assert_eq!(loaded.theme, ThemePreference::Dark);
    }

    #[test]
    fn migrates_legacy_v1_settings() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ConfigStore::new(dir.path().to_path_buf());
        fs::write(
            store.settings_path(),
            r#"{"schema_version": 1, "ocr_language": "eng+ara+fra+spa", "auto_copy": false}"#,
        )
        .unwrap();

        let loaded = store.load_settings();
        assert_eq!(loaded.schema_version, CURRENT_SCHEMA_VERSION);
        assert_eq!(loaded.ocr_language, "auto");
        assert!(!loaded.auto_copy);
    }

    #[test]
    fn corrupt_settings_falls_back_cleanly() {
        let dir = tempfile::tempdir().expect("tempdir");
        let store = ConfigStore::new(dir.path().to_path_buf());
        fs::write(store.settings_path(), "{not valid json").unwrap();

        let loaded = store.load_settings();
        assert_eq!(loaded, AppSettings::default());
    }
}
