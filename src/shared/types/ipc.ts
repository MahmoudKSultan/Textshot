export type ExtractionMode = "auto" | "prose" | "code" | "single_line" | "table";
export type CaptureSource = "interactive" | "clipboard_image" | "image_file";
export type ThemePreference = "system" | "light" | "dark";

export type ShortcutTier =
  | "xdg_global_shortcuts_portal"
  | "gnome_custom_keybinding"
  | "native_global_shortcut"
  | "manual_compositor_cli"
  | "disabled";

export interface ErrorPayload {
  code: string;
  message: string;
  remediation: string | null;
}

export interface ShortcutBindings {
  capture: string;
  capture_code: string;
  capture_clipboard: string;
  toggle_settings: string;
}

export interface AppSettings {
  schema_version: number;
  ocr_language: string;
  extraction_mode: ExtractionMode;
  ocr_engine: string;
  auto_copy: boolean;
  additive_mode: boolean;
  show_confidence: boolean;
  save_screenshot: boolean;
  hide_window_on_capture: boolean;
  open_window_after_capture: boolean;
  close_to_tray: boolean;
  low_memory_background: boolean;
  start_hidden: boolean;
  launch_at_startup: boolean;
  notify_on_capture: boolean;
  notify_include_preview: boolean;
  strip_bidi_controls: boolean;
  history_enabled: boolean;
  history_max_items: number;
  history_retention_days: number;
  theme: ThemePreference;
  shortcuts: ShortcutBindings;
  gnome_shortcut_consent: boolean;
  onboarding_completed: boolean;
}

export interface CaptureOutcome {
  text: string;
  confidence: number;
  language_used: string;
  engine_id: string;
  mode: ExtractionMode;
  source: CaptureSource;
  copied_to_clipboard: boolean;
  appended_to_clipboard: boolean;
  saved_screenshot_path: string | null;
  timestamp: string;
  char_count: number;
  word_count: number;
  total_ms: number;
}

export interface OcrHistoryItem {
  id: string;
  text: string;
  confidence: number;
  language_used: string;
  mode: ExtractionMode;
  source: CaptureSource;
  timestamp_iso: string;
  display_time: string;
}

export interface LanguageInfo {
  code: string;
  name: string;
  native_name: string;
  installed: boolean;
  is_best_model: boolean;
  rtl: boolean;
}

export interface ModelCatalogEntry {
  code: string;
  name: string;
  size_mb: number;
  sha256: string;
  url: string;
  installed: boolean;
}

export interface ShortcutBackendStatus {
  tier: ShortcutTier;
  active: boolean;
  needs_user_consent: boolean;
  registered_capture: string | null;
  registered_capture_code: string | null;
  message: string;
  manual_cli_command: string;
}

export interface PlatformInfo {
  os: string;
  display_server: string;
  desktop_environment: string;
  app_version: string;
  tray_supported: boolean;
  screen_permission_granted: boolean;
  default_engine: string;
  available_engines: string[];
}

export interface AppSnapshot {
  settings: AppSettings;
  last_result: CaptureOutcome | null;
  last_error: ErrorPayload | null;
  is_capturing: boolean;
  shortcut_status: ShortcutBackendStatus;
  platform: PlatformInfo;
  available_languages: LanguageInfo[];
  history: OcrHistoryItem[];
}
