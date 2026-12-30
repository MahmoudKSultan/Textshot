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

const EXTRACTION_MODES: [ExtractionMode, string][] = [
  ["auto", "Auto"],
  ["prose", "Prose"],
  ["code", "Code"],
  ["single_line", "Single-Line"],
  ["table", "Table"],
];

function SettingsGroup({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="space-y-1.5">
      <h3 className="text-[11px] font-semibold uppercase tracking-wider text-ts-muted px-1">
        {title}
      </h3>
      <div className="rounded-xl bg-ts-card border border-ts-border shadow-sm divide-y divide-ts-border">
        {children}
      </div>
    </section>
  );
}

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
    <div className="flex items-start justify-between gap-4 px-4 py-3">
      <div className="min-w-0">
        <label htmlFor={id} className="text-[13px] font-medium text-ts-ink block cursor-pointer">
          {label}
        </label>
        {description && (
          <p className="text-[12px] text-ts-muted mt-0.5 leading-snug">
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
        className={`relative inline-flex h-5 w-9 shrink-0 mt-0.5 rounded-full border-2 border-transparent transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary ${
          checked ? "bg-ts-primary" : "bg-ts-container-high"
        }`}
      >
        <span
          className={`pointer-events-none inline-block h-4 w-4 rounded-full bg-white shadow-sm transition-transform duration-150 ${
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
    <div className="flex items-center justify-between px-4 py-3 gap-3">
      <span className="text-[13px] font-medium text-ts-ink">{label}</span>
      <button
        type="button"
        onClick={() => setRecording(true)}
        className={`text-xs px-2.5 py-1.5 rounded-lg border font-mono transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary ${
          recording
            ? "bg-ts-warning-bg border-ts-warning-ink text-ts-warning-ink"
            : "bg-ts-low border-ts-border text-ts-ink hover:border-ts-primary"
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
    <div className="flex flex-col flex-1 min-h-0">
      {/* Stitch Flush Subheader */}
      <div className="px-4 py-3 border-b border-ts-border bg-ts-card flex items-center justify-between shrink-0">
        <h2 className="text-[16px] font-semibold tracking-tight text-ts-ink">Settings</h2>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close settings"
          className="px-3 py-1 text-xs font-medium rounded-lg bg-ts-card border border-ts-border text-ts-ink hover:bg-ts-container transition-colors"
        >
          Done
        </button>
      </div>

      {/* Segmented Pill Bar + Scrollable Tab Content */}
      <div className="flex-1 flex flex-col min-h-0 px-4 pt-3 pb-4 gap-3">
        <div
          className="grid grid-cols-4 gap-1 p-1 rounded-xl bg-ts-container border border-ts-border shrink-0"
          role="tablist"
          aria-label="Settings sections"
        >
          {(
            [
              ["general", "General"],
              ["ocr", "OCR & Models"],
              ["shortcuts", "Shortcuts"],
              ["privacy", "Privacy"],
            ] as [SettingsTab, string][]
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={tab === id}
              onClick={() => setTab(id)}
              className={`py-1.5 px-2 text-xs font-medium rounded-lg text-center transition-colors duration-150 ${
                tab === id
                  ? "bg-ts-card text-ts-ink shadow-sm"
                  : "text-ts-muted hover:text-ts-ink"
              }`}
            >
              {label}
            </button>
          ))}
        </div>

        {errorBanner && (
          <div
            role="alert"
            className="px-3 py-2 rounded-xl bg-ts-error-bg border border-ts-error/30 text-xs text-ts-error shrink-0"
          >
            {errorBanner}
          </div>
        )}

        <div className="flex-1 overflow-y-auto pr-0.5 space-y-4">
          {tab === "general" && (
            <div className="space-y-4">
              <SettingsGroup title="Appearance">
                <div className="flex items-center justify-between px-4 py-3 gap-3">
                  <div>
                    <span className="text-[13px] font-medium text-ts-ink block">Theme</span>
                    <span className="text-[12px] text-ts-muted">
                      Follow desktop theme or lock light/dark
                    </span>
                  </div>
                  <div className="inline-flex p-1 rounded-lg bg-ts-container border border-ts-border">
                    {(
                      [
                        ["system", "System"],
                        ["light", "Light"],
                        ["dark", "Dark"],
                      ] as [ThemePreference, string][]
                    ).map(([value, label]) => (
                      <button
                        key={value}
                        type="button"
                        onClick={() => patch({ theme: value })}
                        className={`px-2.5 py-1 text-xs font-medium rounded-md transition-colors ${
                          settings.theme === value
                            ? "bg-ts-card text-ts-ink shadow-sm"
                            : "text-ts-muted hover:text-ts-ink"
                        }`}
                      >
                        {label}
                      </button>
                    ))}
                  </div>
                </div>
              </SettingsGroup>

              <SettingsGroup title="Capture & Clipboard">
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
                  label="Show accuracy score"
                  description="Display OCR confidence badge in the editor toolbar."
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
              </SettingsGroup>

              <SettingsGroup title="Window & Background">
                <ToggleRow
                  id="open-window-after-capture"
                  label="Open app window after background capture"
                  description="Bring TextShot to front after a global shortcut capture (text is always copied either way)."
                  checked={settings.open_window_after_capture}
                  onChange={(v) => patch({ open_window_after_capture: v })}
                />
                <ToggleRow
                  id="hide-window-on-capture"
                  label="Hide main window during capture"
                  description="Prevents TextShot from covering text you want to select."
                  checked={settings.hide_window_on_capture}
                  onChange={(v) => patch({ hide_window_on_capture: v })}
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
              </SettingsGroup>

              <SettingsGroup title="Notifications">
                <ToggleRow
                  id="notify-capture"
                  label="Desktop notification after capture"
                  description="Shows a clickable popup with accuracy — click to open TextShot."
                  checked={settings.notify_on_capture}
                  onChange={(v) => patch({ notify_on_capture: v })}
                />
              </SettingsGroup>
            </div>
          )}

          {tab === "ocr" && (
            <div className="space-y-4">
              {/* Stitch Recognition Pipeline Card */}
              <SettingsGroup title="Recognition Pipeline">
                {/* Language Row */}
                <div className="px-4 py-3 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <label htmlFor="ocr-lang-select" className="block text-[13px] font-medium text-ts-ink">
                      Recognition Language
                    </label>
                    <p className="text-[12px] text-ts-muted">
                      Supports English, Arabic RTL, and mixed bidi text.
                    </p>
                  </div>
                  <select
                    id="ocr-lang-select"
                    value={settings.ocr_language}
                    onChange={(e) => patch({ ocr_language: e.target.value })}
                    className="rounded-lg bg-ts-low border border-ts-border text-ts-ink text-xs pl-3 py-1.5 shrink-0 focus:outline-none focus:border-ts-primary focus:ring-1 focus:ring-ts-primary"
                  >
                    <option value="auto">Auto (Smart Script Detection)</option>
                    {installedLangs.some((l) => l.code === "eng") &&
                      installedLangs.some((l) => l.code === "ara") && (
                        <option value="eng+ara">English + Arabic (ENG+ARA)</option>
                      )}
                    {installedLangs.map((l) => (
                      <option key={l.code} value={l.code}>
                        {l.name} ({l.code.toUpperCase()}){l.is_best_model ? " ★" : ""}
                      </option>
                    ))}
                  </select>
                </div>

                {/* Stitch 5-way Extraction Mode Segmented Control */}
                <div className="px-4 py-3 space-y-2">
                  <div>
                    <p className="text-[13px] font-medium text-ts-ink">Extraction Mode</p>
                    <p className="text-[12px] text-ts-muted">
                      Optimize layout parsing for prose, code indentation, or tables.
                    </p>
                  </div>
                  <div
                    role="radiogroup"
                    aria-label="Extraction Mode"
                    className="grid grid-cols-5 gap-1 p-1 rounded-lg bg-ts-container border border-ts-border"
                  >
                    {EXTRACTION_MODES.map(([modeValue, modeLabel]) => {
                      const active = settings.extraction_mode === modeValue;
                      return (
                        <button
                          key={modeValue}
                          type="button"
                          role="radio"
                          aria-checked={active}
                          onClick={() => patch({ extraction_mode: modeValue })}
                          className={`px-2 py-1 rounded-md text-xs font-medium transition-colors duration-150 ${
                            active
                              ? "bg-ts-card text-ts-ink shadow-sm"
                              : "text-ts-muted hover:text-ts-ink"
                          }`}
                        >
                          {modeLabel}
                        </button>
                      );
                    })}
                  </div>
                </div>

                {/* OCR Engine Row */}
                <div className="px-4 py-3 flex items-center justify-between gap-3">
                  <div className="min-w-0">
                    <label htmlFor="ocr-engine-select" className="block text-[13px] font-medium text-ts-ink">
                      OCR Engine
                    </label>
                    <p className="text-[12px] text-ts-muted">
                      100% local inference with zero network calls.
                    </p>
                  </div>
                  <select
                    id="ocr-engine-select"
                    value={settings.ocr_engine}
                    onChange={(e) => patch({ ocr_engine: e.target.value })}
                    className="rounded-lg bg-ts-low border border-ts-border text-ts-ink text-xs pl-3 py-1.5 shrink-0 focus:outline-none focus:border-ts-primary focus:ring-1 focus:ring-ts-primary"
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
              </SettingsGroup>

              {/* Stitch 2-Column Offline Models Grid */}
              <section className="space-y-1.5">
                <h3 className="text-[11px] font-semibold uppercase tracking-wider text-ts-muted px-1">
                  Offline Models (tessdata_best)
                </h3>
                <div className="grid grid-cols-2 gap-2">
                  {modelCatalog.map((m) => (
                    <article
                      key={m.code}
                      className="rounded-xl bg-ts-card border border-ts-border shadow-sm p-3 flex flex-col justify-between gap-2.5"
                    >
                      <div className="space-y-1">
                        <div className="flex items-center justify-between gap-2">
                          <h4 className="text-[13px] font-medium text-ts-ink truncate">
                            {m.name}
                          </h4>
                          <span className="font-mono text-[11px] font-medium px-1.5 py-0.5 rounded-md bg-ts-success-bg text-ts-success-ink shrink-0">
                            SHA-256 ✓
                          </span>
                        </div>
                        <p className="font-mono text-xs text-ts-muted tabular-nums">
                          ~{m.size_mb} MB · {m.installed ? "Installed" : "Available"}
                        </p>
                      </div>
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-[11.5px] text-ts-muted">
                          {m.installed ? "Ready offline" : "Optional upgrade"}
                        </span>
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
                            className="px-2.5 py-1 text-xs rounded-lg border border-ts-border text-ts-muted hover:bg-ts-error-bg hover:text-ts-error hover:border-transparent transition-colors"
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
                            className="px-2.5 py-1 text-xs font-medium rounded-lg bg-ts-primary hover:bg-ts-primary-deep text-white disabled:opacity-40 transition-colors"
                          >
                            {busyModel === m.code ? "Downloading..." : "Download"}
                          </button>
                        )}
                      </div>
                    </article>
                  ))}
                </div>
              </section>
            </div>
          )}

          {tab === "shortcuts" && (
            <div className="space-y-4">
              <div className="p-4 rounded-xl bg-ts-card border border-ts-border shadow-sm space-y-2">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[13px] font-semibold text-ts-ink">
                    Global Shortcut Status
                  </span>
                  <span
                    className={`inline-flex items-center gap-1.5 text-[11px] font-medium px-2 py-0.5 rounded-full ${
                      shortcutStatus.active
                        ? "bg-ts-success-bg text-ts-success-ink"
                        : "bg-ts-warning-bg text-ts-warning-ink"
                    }`}
                  >
                    <span
                      className={`w-1.5 h-1.5 rounded-full ${
                        shortcutStatus.active ? "bg-ts-success-dot" : "bg-amber-500"
                      }`}
                    />
                    {shortcutStatus.active ? "Active" : "Needs Setup"}
                  </span>
                </div>
                <p className="text-xs text-ts-muted leading-relaxed">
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
                      className="px-3 py-1.5 rounded-lg bg-ts-primary hover:bg-ts-primary-deep text-white text-xs font-medium shadow-sm transition-colors"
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
                      className="px-3 py-1.5 rounded-lg border border-ts-border text-xs text-ts-ink hover:bg-ts-container transition-colors"
                    >
                      Unregister Global Shortcuts
                    </button>
                  )}
                </div>
                <p className="text-[11px] font-mono text-ts-muted truncate">
                  CLI trigger: {shortcutStatus.manual_cli_command}
                </p>
              </div>

              <SettingsGroup title="Keybindings">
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
              </SettingsGroup>
              <p className="text-[11.5px] text-ts-muted px-1">
                Click any shortcut and press a modifier + key combination. Press Esc to cancel, or Backspace to disable.
              </p>
            </div>
          )}

          {tab === "privacy" && (
            <div className="space-y-4">
              <SettingsGroup title="Privacy & Retention">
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
                  <div className="grid grid-cols-2 gap-3 px-4 py-3">
                    <div>
                      <label htmlFor="hist-max" className="block text-[11.5px] font-medium text-ts-muted mb-1">
                        Max saved items
                      </label>
                      <input
                        id="hist-max"
                        type="number"
                        min={5}
                        max={200}
                        value={settings.history_max_items}
                        onChange={(e) => patch({ history_max_items: Number(e.target.value) || 25 })}
                        className="w-full text-xs px-2.5 py-1.5 rounded-lg border border-ts-border bg-ts-low text-ts-ink focus:outline-none focus:border-ts-primary"
                      />
                    </div>
                    <div>
                      <label htmlFor="hist-days" className="block text-[11.5px] font-medium text-ts-muted mb-1">
                        Retention (days)
                      </label>
                      <input
                        id="hist-days"
                        type="number"
                        min={1}
                        max={90}
                        value={settings.history_retention_days}
                        onChange={(e) => patch({ history_retention_days: Number(e.target.value) || 7 })}
                        className="w-full text-xs px-2.5 py-1.5 rounded-lg border border-ts-border bg-ts-low text-ts-ink focus:outline-none focus:border-ts-primary"
                      />
                    </div>
                  </div>
                )}

                <div className="px-4 py-3 flex items-center justify-between gap-3">
                  <div>
                    <p className="text-[13px] font-medium text-ts-ink">
                      Clear local OCR history
                    </p>
                    <p className="text-[12px] text-ts-muted">
                      Permanently removes saved history entries from disk.
                    </p>
                  </div>
                  <button
                    type="button"
                    onClick={onClearHistory}
                    className="px-3 py-1.5 rounded-lg border border-ts-error/40 text-xs font-medium text-ts-error hover:bg-ts-error-bg/60 transition-colors shrink-0"
                  >
                    Clear All
                  </button>
                </div>
              </SettingsGroup>
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
