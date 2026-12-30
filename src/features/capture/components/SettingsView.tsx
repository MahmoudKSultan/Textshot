import { useEffect, useState } from "react";
import type {
  AppSettings,
  ExtractionMode,
  LanguageInfo,
  ModelCatalogEntry,
  PlatformInfo,
  ShortcutBackendStatus,
  ShortcutBindings,
  ThemePreference,
} from "@/shared/types/ipc";
import { formatKeyboardEvent } from "../hooks/useShortcuts";

interface SettingsViewProps {
  settings: AppSettings;
  platform: PlatformInfo;
  languages: LanguageInfo[];
  modelCatalog: ModelCatalogEntry[];
  shortcutStatus: ShortcutBackendStatus;
  onSaveSettings: (next: AppSettings) => Promise<void>;
  onEnableGnomeShortcut: () => Promise<void>;
  onDisableGlobalShortcuts: () => Promise<void>;
  onDownloadModel: (code: string) => Promise<void>;
  onDeleteModel: (code: string) => Promise<void>;
  onClearHistory: () => Promise<void>;
  onRecordingChange: (recording: boolean) => void;
  onClose: () => void;
  errorBanner: string | null;
}

type SettingsTab = "general" | "ocr" | "shortcuts" | "privacy";

function ToggleRow({
  id,
  label,
  description,
  checked,
  onChange,
}: {
  id: string;
  label: string;
  description?: string;
  checked: boolean;
  onChange: (val: boolean) => void;
}) {
  return (
    <div className="flex items-start justify-between gap-4 py-1.5">
      <div className="min-w-0">
        <label htmlFor={id} className="text-[13px] font-medium text-stone-800 dark:text-stone-200 block">
          {label}
        </label>
        {description && (
          <p className="text-[11px] text-stone-500 dark:text-stone-400 mt-0.5 leading-snug">
            {description}
          </p>
        )}
      </div>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`relative inline-flex h-5 w-9 shrink-0 mt-0.5 rounded-full border-2 border-transparent transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500 ${
          checked ? "bg-stone-900 dark:bg-stone-100" : "bg-stone-300 dark:bg-stone-700"
        }`}
      >
        <span
          className={`pointer-events-none inline-block h-4 w-4 rounded-full bg-white dark:bg-stone-950 shadow-sm transition-transform ${
            checked ? "translate-x-4" : "translate-x-0"
          }`}
        />
      </button>
    </div>
  );
}

function ShortcutRecorderRow({
  label,
  value,
  onSave,
  onRecordingChange,
}: {
  label: string;
  value: string;
  onSave: (next: string) => void;
  onRecordingChange: (recording: boolean) => void;
}) {
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    onRecordingChange(recording);
    if (!recording) return;

    const handler = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") {
        setRecording(false);
        return;
      }
      if (e.key === "Backspace" && !e.ctrlKey && !e.altKey && !e.metaKey) {
        onSave("");
        setRecording(false);
        return;
      }
      const formatted = formatKeyboardEvent(e);
      if (formatted) {
        onSave(formatted);
        setRecording(false);
      }
    };

    window.addEventListener("keydown", handler, true);
    return () => {
      window.removeEventListener("keydown", handler, true);
      onRecordingChange(false);
    };
  }, [recording, onSave, onRecordingChange]);

  return (
    <div className="flex items-center justify-between py-2 gap-3">
      <span className="text-[13px] text-stone-700 dark:text-stone-200">{label}</span>
      <button
        type="button"
        onClick={() => setRecording(true)}
        className={`text-xs px-2.5 py-1.5 rounded-lg border font-mono transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500 ${
          recording
            ? "bg-amber-50 dark:bg-amber-950 border-amber-500 text-amber-800 dark:text-amber-300"
            : "bg-white dark:bg-stone-900 border-stone-300 dark:border-stone-700 text-stone-700 dark:text-stone-200 hover:border-stone-400"
        }`}
      >
        {recording ? "Press keys (Esc cancels)..." : value || "Disabled"}
      </button>
    </div>
  );
}

export function SettingsView({
  settings,
  platform,
  languages,
  modelCatalog,
  shortcutStatus,
  onSaveSettings,
  onEnableGnomeShortcut,
  onDisableGlobalShortcuts,
  onDownloadModel,
  onDeleteModel,
  onClearHistory,
  onRecordingChange,
  onClose,
  errorBanner,
}: SettingsViewProps) {
  const [tab, setTab] = useState<SettingsTab>("general");
  const [busyModel, setBusyModel] = useState<string | null>(null);
  const [busyShortcut, setBusyShortcut] = useState(false);

  const patch = (partial: Partial<AppSettings>) => {
    void onSaveSettings({ ...settings, ...partial });
  };

  const patchShortcut = (key: keyof ShortcutBindings, val: string) => {
    void onSaveSettings({
      ...settings,
      shortcuts: { ...settings.shortcuts, [key]: val },
    });
  };

  const installedLangs = languages.filter((l) => l.installed);

  return (
    <div className="flex flex-col flex-1 min-h-0 rounded-xl border border-stone-200 dark:border-stone-800 bg-white dark:bg-stone-900 shadow-sm overflow-hidden">
      {/* Header */}
      <div className="flex items-center justify-between px-4 py-2.5 border-b border-stone-200 dark:border-stone-800 shrink-0">
        <h2 className="text-sm font-semibold text-stone-900 dark:text-stone-100">Settings</h2>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close settings"
          className="px-2.5 py-1 text-xs font-medium rounded-lg text-stone-600 dark:text-stone-300 hover:bg-stone-100 dark:hover:bg-stone-800"
        >
          Done
        </button>
      </div>

      {/* Tabs */}
      <div className="flex border-b border-stone-200 dark:border-stone-800 shrink-0 px-2" role="tablist">
        {(
          [
            ["general", "General"],
            ["ocr", "OCR & Models"],
            ["shortcuts", "Shortcuts"],
            ["privacy", "Privacy & History"],
          ] as [SettingsTab, string][]
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            onClick={() => setTab(id)}
            className={`px-3 py-2 text-xs font-medium border-b-2 transition-colors ${
              tab === id
                ? "border-stone-900 dark:border-stone-100 text-stone-900 dark:text-stone-100"
                : "border-transparent text-stone-500 dark:text-stone-400 hover:text-stone-800 dark:hover:text-stone-200"
            }`}
          >
            {label}
          </button>
        ))}
      </div>

      {errorBanner && (
        <div role="alert" className="mx-4 mt-3 px-3 py-2 rounded-lg bg-red-50 dark:bg-red-950/60 border border-red-200 dark:border-red-800 text-xs text-red-700 dark:text-red-300">
          {errorBanner}
        </div>
      )}

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        {tab === "general" && (
          <div className="space-y-3">
            <div className="flex items-center justify-between">
              <label htmlFor="theme-select" className="text-[13px] font-medium text-stone-800 dark:text-stone-200">
                Appearance
              </label>
              <select
                id="theme-select"
                value={settings.theme}
                onChange={(e) => patch({ theme: e.target.value as ThemePreference })}
                className="text-xs px-2.5 py-1.5 rounded-lg border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-950 text-stone-800 dark:text-stone-100"
              >
                <option value="system">System</option>
                <option value="light">Light</option>
                <option value="dark">Dark</option>
              </select>
            </div>

            <ToggleRow
              id="auto-copy"
              label="Auto-copy to clipboard"
              description="Copy extracted text immediately after OCR completes."
              checked={settings.auto_copy}
              onChange={(v) => patch({ auto_copy: v })}
            />
            <ToggleRow
              id="additive-mode"
              label="Additive capture mode"
              description="Append new OCR captures onto existing clipboard text."
              checked={settings.additive_mode}
              onChange={(v) => patch({ additive_mode: v })}
            />
            <ToggleRow
              id="show-confidence"
              label="Show confidence score"
              checked={settings.show_confidence}
              onChange={(v) => patch({ show_confidence: v })}
            />
            <ToggleRow
              id="save-screenshot"
              label="Save screenshot to Pictures/TextShot"
              description="Saves captured PNG privately (0600 permissions) when enabled."
              checked={settings.save_screenshot}
              onChange={(v) => patch({ save_screenshot: v })}
            />
            <ToggleRow
              id="hide-window-on-capture"
              label="Hide main window during capture"
              description="Prevents TextShot from overlapping text you want to select."
              checked={settings.hide_window_on_capture}
              onChange={(v) => patch({ hide_window_on_capture: v })}
            />
            <ToggleRow
              id="open-window-after-capture"
              label="Open app window after background capture"
              description="Bring TextShot to front after Ctrl+Alt+S capture (text is always copied to clipboard either way)."
              checked={settings.open_window_after_capture}
              onChange={(v) => patch({ open_window_after_capture: v })}
            />
            <ToggleRow
              id="close-to-tray"
              label="Keep running in system tray on close"
              description="Clicking X hides TextShot so global shortcuts stay active."
              checked={settings.close_to_tray}
              onChange={(v) => patch({ close_to_tray: v })}
            />
            <ToggleRow
              id="low-mem-bg"
              label="Low-memory background mode"
              description="Releases WebView RAM while hidden in tray; rehydrates state on reopen."
              checked={settings.low_memory_background}
              onChange={(v) => patch({ low_memory_background: v })}
            />
            <ToggleRow
              id="launch-startup"
              label="Launch at system startup (hidden)"
              checked={settings.launch_at_startup}
              onChange={(v) => patch({ launch_at_startup: v })}
            />
            <ToggleRow
              id="notify-capture"
              label="Desktop notification after capture"
              checked={settings.notify_on_capture}
              onChange={(v) => patch({ notify_on_capture: v })}
            />
          </div>
        )}

        {tab === "ocr" && (
          <div className="space-y-4">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor="ocr-lang-select" className="block text-xs font-medium text-stone-600 dark:text-stone-400 mb-1">
                  OCR Language
                </label>
                <select
                  id="ocr-lang-select"
                  value={settings.ocr_language}
                  onChange={(e) => patch({ ocr_language: e.target.value })}
                  className="w-full text-xs px-2.5 py-2 rounded-lg border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-950 text-stone-800 dark:text-stone-100"
                >
                  <option value="auto">Auto (Smart Script Detection)</option>
                  {installedLangs.some((l) => l.code === "eng") &&
                    installedLangs.some((l) => l.code === "ara") && (
                      <option value="eng+ara">English + Arabic (Mixed)</option>
                    )}
                  {installedLangs.map((l) => (
                    <option key={l.code} value={l.code}>
                      {l.name} ({l.code}){l.is_best_model ? " ★ Best" : ""}
                    </option>
                  ))}
                </select>
              </div>

              <div>
                <label htmlFor="ocr-mode-select" className="block text-xs font-medium text-stone-600 dark:text-stone-400 mb-1">
                  Extraction Mode
                </label>
                <select
                  id="ocr-mode-select"
                  value={settings.extraction_mode}
                  onChange={(e) => patch({ extraction_mode: e.target.value as ExtractionMode })}
                  className="w-full text-xs px-2.5 py-2 rounded-lg border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-950 text-stone-800 dark:text-stone-100"
                >
                  <option value="auto">Auto</option>
                  <option value="prose">Prose (Paragraphs)</option>
                  <option value="code">Code (Preserve Indentation)</option>
                  <option value="single_line">Single Line (Join Wraps)</option>
                  <option value="table">Table (Preserve Columns)</option>
                </select>
              </div>
            </div>

            <div className="flex items-center justify-between">
              <label htmlFor="ocr-engine-select" className="text-[13px] font-medium text-stone-800 dark:text-stone-200">
                OCR Engine
              </label>
              <select
                id="ocr-engine-select"
                value={settings.ocr_engine}
                onChange={(e) => patch({ ocr_engine: e.target.value })}
                className="text-xs px-2.5 py-1.5 rounded-lg border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-950 text-stone-800 dark:text-stone-100"
              >
                <option value="auto">Auto ({platform.default_engine})</option>
                {platform.available_engines.map((e) => (
                  <option key={e} value={e}>
                    {e}
                  </option>
                ))}
              </select>
            </div>

            <ToggleRow
              id="strip-bidi"
              label="Clean invisible BiDi markers"
              description="Removes stray LRM/RLM control characters in mixed Arabic/English text."
              checked={settings.strip_bidi_controls}
              onChange={(v) => patch({ strip_bidi_controls: v })}
            />

            <div className="pt-2 border-t border-stone-200 dark:border-stone-800">
              <p className="text-xs font-semibold text-stone-700 dark:text-stone-300 mb-1">
                Optional High-Accuracy Models (tessdata_best)
              </p>
              <p className="text-[11px] text-stone-500 dark:text-stone-400 mb-2.5">
                Explicit, SHA-256 checksum-verified offline models. Dramatically improves Arabic, code, and table accuracy.
              </p>
              <div className="space-y-1.5">
                {modelCatalog.map((m) => (
                  <div
                    key={m.code}
                    className="flex items-center justify-between px-3 py-2 rounded-lg bg-stone-50 dark:bg-stone-950 border border-stone-200 dark:border-stone-800"
                  >
                    <div>
                      <p className="text-xs font-medium text-stone-800 dark:text-stone-200">
                        {m.name}
                      </p>
                      <p className="text-[11px] text-stone-500 dark:text-stone-400 font-mono">
                        ~{m.size_mb} MB · sha256:{m.sha256.slice(0, 10)}…
                      </p>
                    </div>
                    {m.installed ? (
                      <button
                        type="button"
                        disabled={busyModel === m.code}
                        onClick={async () => {
                          setBusyModel(m.code);
                          try {
                            await onDeleteModel(m.code);
                          } finally {
                            setBusyModel(null);
                          }
                        }}
                        className="px-2.5 py-1 text-xs rounded-md border border-stone-300 dark:border-stone-700 text-stone-600 dark:text-stone-300 hover:bg-red-50 dark:hover:bg-red-950/50 hover:text-red-600"
                      >
                        {busyModel === m.code ? "..." : "Remove"}
                      </button>
                    ) : (
                      <button
                        type="button"
                        disabled={busyModel === m.code}
                        onClick={async () => {
                          setBusyModel(m.code);
                          try {
                            await onDownloadModel(m.code);
                          } finally {
                            setBusyModel(null);
                          }
                        }}
                        className="px-2.5 py-1 text-xs font-medium rounded-md bg-stone-900 dark:bg-stone-100 text-white dark:text-stone-950 hover:opacity-90 disabled:opacity-40"
                      >
                        {busyModel === m.code ? "Downloading..." : "Download"}
                      </button>
                    )}
                  </div>
                ))}
              </div>
            </div>
          </div>
        )}

        {tab === "shortcuts" && (
          <div className="space-y-3">
            <div className="p-3 rounded-lg bg-stone-50 dark:bg-stone-950 border border-stone-200 dark:border-stone-800 space-y-2">
              <div className="flex items-center justify-between gap-2">
                <span className="text-xs font-semibold text-stone-800 dark:text-stone-200">
                  Global Shortcut Status
                </span>
                <span
                  className={`text-[11px] font-medium px-2 py-0.5 rounded-full ${
                    shortcutStatus.active
                      ? "bg-emerald-100 dark:bg-emerald-950 text-emerald-700 dark:text-emerald-400"
                      : "bg-amber-100 dark:bg-amber-950 text-amber-700 dark:text-amber-400"
                  }`}
                >
                  {shortcutStatus.active ? "Active" : "Needs Setup"}
                </span>
              </div>
              <p className="text-xs text-stone-600 dark:text-stone-400 leading-relaxed">
                {shortcutStatus.message}
              </p>
              <div className="flex items-center gap-2 pt-1">
                {shortcutStatus.tier === "gnome_custom_keybinding" && !shortcutStatus.active && (
                  <button
                    type="button"
                    disabled={busyShortcut}
                    onClick={async () => {
                      setBusyShortcut(true);
                      try {
                        await onEnableGnomeShortcut();
                      } finally {
                        setBusyShortcut(false);
                      }
                    }}
                    className="px-3 py-1.5 rounded-lg bg-stone-900 dark:bg-stone-100 text-white dark:text-stone-950 text-xs font-medium"
                  >
                    {busyShortcut ? "Registering..." : "Enable GNOME System Shortcut"}
                  </button>
                )}
                {shortcutStatus.active && (
                  <button
                    type="button"
                    disabled={busyShortcut}
                    onClick={async () => {
                      setBusyShortcut(true);
                      try {
                        await onDisableGlobalShortcuts();
                      } finally {
                        setBusyShortcut(false);
                      }
                    }}
                    className="px-3 py-1.5 rounded-lg border border-stone-300 dark:border-stone-700 text-xs text-stone-700 dark:text-stone-300 hover:bg-stone-100 dark:hover:bg-stone-800"
                  >
                    Unregister Global Shortcuts
                  </button>
                )}
              </div>
              <p className="text-[11px] font-mono text-stone-500 dark:text-stone-400 truncate">
                CLI trigger: {shortcutStatus.manual_cli_command}
              </p>
            </div>

            <div className="divide-y divide-stone-100 dark:divide-stone-800">
              <ShortcutRecorderRow
                label="Capture Screen Text (Global)"
                value={settings.shortcuts.capture}
                onSave={(v) => patchShortcut("capture", v)}
                onRecordingChange={onRecordingChange}
              />
              <ShortcutRecorderRow
                label="Capture Code — Preserve Indent (Global)"
                value={settings.shortcuts.capture_code}
                onSave={(v) => patchShortcut("capture_code", v)}
                onRecordingChange={onRecordingChange}
              />
              <ShortcutRecorderRow
                label="OCR Clipboard Image (In-App)"
                value={settings.shortcuts.capture_clipboard}
                onSave={(v) => patchShortcut("capture_clipboard", v)}
                onRecordingChange={onRecordingChange}
              />
              <ShortcutRecorderRow
                label="Toggle Settings (In-App)"
                value={settings.shortcuts.toggle_settings}
                onSave={(v) => patchShortcut("toggle_settings", v)}
                onRecordingChange={onRecordingChange}
              />
            </div>
            <p className="text-[11px] text-stone-400 dark:text-stone-500">
              Click any shortcut and press a modifier + key combination. Press Esc to cancel, or Backspace to disable.
            </p>
          </div>
        )}

        {tab === "privacy" && (
          <div className="space-y-3">
            <ToggleRow
              id="notify-preview"
              label="Include text snippet in desktop notifications"
              description="Off by default so passwords or private captures never flash on screen."
              checked={settings.notify_include_preview}
              onChange={(v) => patch({ notify_include_preview: v })}
            />
            <ToggleRow
              id="history-enabled"
              label="Enable local OCR history (opt-in)"
              description="Disabled by default. Stored strictly on your device (0600 permissions)."
              checked={settings.history_enabled}
              onChange={(v) => patch({ history_enabled: v })}
            />

            {settings.history_enabled && (
              <div className="grid grid-cols-2 gap-3 pt-1">
                <div>
                  <label htmlFor="hist-max" className="block text-xs text-stone-600 dark:text-stone-400 mb-1">
                    Max saved items
                  </label>
                  <input
                    id="hist-max"
                    type="number"
                    min={5}
                    max={200}
                    value={settings.history_max_items}
                    onChange={(e) => patch({ history_max_items: Number(e.target.value) || 25 })}
                    className="w-full text-xs px-2.5 py-1.5 rounded-lg border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-950"
                  />
                </div>
                <div>
                  <label htmlFor="hist-days" className="block text-xs text-stone-600 dark:text-stone-400 mb-1">
                    Retention (days)
                  </label>
                  <input
                    id="hist-days"
                    type="number"
                    min={1}
                    max={90}
                    value={settings.history_retention_days}
                    onChange={(e) => patch({ history_retention_days: Number(e.target.value) || 7 })}
                    className="w-full text-xs px-2.5 py-1.5 rounded-lg border border-stone-300 dark:border-stone-700 bg-white dark:bg-stone-950"
                  />
                </div>
              </div>
            )}

            <div className="pt-2 border-t border-stone-200 dark:border-stone-800 flex items-center justify-between">
              <div>
                <p className="text-[13px] font-medium text-stone-800 dark:text-stone-200">
                  Clear local OCR history
                </p>
                <p className="text-[11px] text-stone-500 dark:text-stone-400">
                  Permanently removes saved history entries from disk.
                </p>
              </div>
              <button
                type="button"
                onClick={onClearHistory}
                className="px-3 py-1.5 rounded-lg border border-red-300 dark:border-red-800 text-xs font-medium text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-950/50"
              >
                Clear All
              </button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
