use crate::shared::errors::ErrorPayload;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExtractionMode {
    #[default]
    Auto,
    Prose,
    Code,
    SingleLine,
    Table,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CaptureSource {
    Interactive,
    ClipboardImage,
    ImageFile,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreference {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcrOptions {
    pub language: String,
    pub mode: ExtractionMode,
    pub strip_bidi_controls: bool,
    pub engine_preference: String,
}

impl Default for OcrOptions {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
            mode: ExtractionMode::Auto,
            strip_bidi_controls: true,
            engine_preference: "auto".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcrResult {
    pub text: String,
    pub raw_text: String,
    pub confidence: f64,
    pub language_used: String,
    pub engine_id: String,
    pub preprocess_ms: u64,
    pub recognize_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CaptureOutcome {
    pub text: String,
    pub confidence: f64,
    pub language_used: String,
    pub engine_id: String,
    pub mode: ExtractionMode,
    pub source: CaptureSource,
    pub copied_to_clipboard: bool,
    pub appended_to_clipboard: bool,
    pub saved_screenshot_path: Option<String>,
    pub timestamp: String,
    pub char_count: usize,
    pub word_count: usize,
    pub total_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OcrHistoryItem {
    pub id: String,
    pub text: String,
    pub confidence: f64,
    pub language_used: String,
    pub mode: ExtractionMode,
    pub source: CaptureSource,
    pub timestamp_iso: String,
    pub display_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LanguageInfo {
    pub code: String,
    pub name: String,
    pub native_name: String,
    pub installed: bool,
    pub is_best_model: bool,
    pub rtl: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelCatalogEntry {
    pub code: String,
    pub name: String,
    pub size_mb: u32,
    pub sha256: String,
    pub url: String,
    pub installed: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutAction {
    Capture,
    CaptureCode,
    CaptureClipboard,
    ToggleSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShortcutBindings {
    pub capture: String,
    pub capture_code: String,
    pub capture_clipboard: String,
    pub toggle_settings: String,
}

impl Default for ShortcutBindings {
    fn default() -> Self {
        #[cfg(target_os = "macos")]
        {
            Self {
                capture: "Command+Shift+2".to_string(),
                capture_code: "Command+Shift+3".to_string(),
                capture_clipboard: "Command+Shift+4".to_string(),
                toggle_settings: "Command+,".to_string(),
            }
        }
        #[cfg(not(target_os = "macos"))]
        {
            Self {
                capture: "Ctrl+Shift+2".to_string(),
                capture_code: "Ctrl+Shift+3".to_string(),
                capture_clipboard: "Ctrl+Shift+4".to_string(),
                toggle_settings: "Ctrl+,".to_string(),
            }
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ShortcutTier {
    XdgGlobalShortcutsPortal,
    GnomeCustomKeybinding,
    NativeGlobalShortcut,
    ManualCompositorCli,
    Disabled,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShortcutBackendStatus {
    pub tier: ShortcutTier,
    pub active: bool,
    pub needs_user_consent: bool,
    pub registered_capture: Option<String>,
    pub registered_capture_code: Option<String>,
    pub message: String,
    pub manual_cli_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlatformInfo {
    pub os: String,
    pub display_server: String,
    pub desktop_environment: String,
    pub app_version: String,
    pub tray_supported: bool,
    pub screen_permission_granted: bool,
    pub default_engine: String,
    pub available_engines: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AppSnapshot {
    pub settings: crate::shared::config::AppSettings,
    pub last_result: Option<CaptureOutcome>,
    pub last_error: Option<ErrorPayload>,
    pub is_capturing: bool,
    pub shortcut_status: ShortcutBackendStatus,
    pub platform: PlatformInfo,
    pub available_languages: Vec<LanguageInfo>,
    pub history: Vec<OcrHistoryItem>,
}
