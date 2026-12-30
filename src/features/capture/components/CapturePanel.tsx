import { useCallback, useEffect, useRef, useState } from "react";
import { open as openFileDialog } from "@tauri-apps/plugin-dialog";
import {
  captureClipboardImage,
  captureScreen,
  clearHistory,
  copyText,
  deleteHistoryItem,
  deleteLanguageModel,
  disableGlobalShortcuts,
  downloadLanguageModel,
  enableGnomeGlobalShortcut,
  getModelCatalog,
  getSnapshot,
  listLanguages,
  ocrImageBytes,
  ocrImageFile,
  parseIpcError,
  subscribeEvents,
  updateSettings,
} from "@/shared/api/tauri";
import { useTheme } from "@/shared/hooks/useTheme";
import type {
  AppSettings,
  CaptureOutcome,
  ErrorPayload,
  ExtractionMode,
  LanguageInfo,
  ModelCatalogEntry,
  OcrHistoryItem,
  PlatformInfo,
  ShortcutBackendStatus,
} from "@/shared/types/ipc";
import { useInAppShortcuts } from "../hooks/useShortcuts";
import { CaptureButton } from "./CaptureButton";
import { HelpView } from "./HelpView";
import { HistoryView } from "./HistoryView";
import { OnboardingBanner } from "./OnboardingBanner";
import { SettingsView } from "./SettingsView";
import { TextPreview } from "./TextPreview";

type ActiveView = "workspace" | "settings" | "history" | "help";

const DEFAULT_SETTINGS: AppSettings = {
  schema_version: 3,
  ocr_language: "auto",
  extraction_mode: "auto",
  ocr_engine: "auto",
  auto_copy: true,
  additive_mode: false,
  show_confidence: true,
  save_screenshot: false,
  hide_window_on_capture: true,
  open_window_after_capture: false,
  close_to_tray: true,
  low_memory_background: true,
  start_hidden: false,
  launch_at_startup: false,
  notify_on_capture: true,
  notify_include_preview: false,
  strip_bidi_controls: true,
  history_enabled: false,
  history_max_items: 25,
  history_retention_days: 7,
  theme: "system",
  shortcuts: {
    capture: "Ctrl+Alt+S",
    capture_code: "Ctrl+Alt+C",
    capture_clipboard: "Ctrl+Alt+V",
    toggle_settings: "Ctrl+,",
  },
  gnome_shortcut_consent: false,
  onboarding_completed: false,
};

const DEFAULT_SHORTCUT_STATUS: ShortcutBackendStatus = {
  tier: "disabled",
  active: false,
  needs_user_consent: false,
  registered_capture: null,
  registered_capture_code: null,
  message: "",
  manual_cli_command: "textshot --capture",
};

const DEFAULT_PLATFORM: PlatformInfo = {
  os: "linux",
  display_server: "wayland",
  desktop_environment: "GNOME",
  app_version: "0.2.0",
  tray_supported: true,
  screen_permission_granted: true,
  default_engine: "tesseract",
  available_engines: ["tesseract"],
};

export function CapturePanel() {
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [text, setText] = useState("");
  const [outcome, setOutcome] = useState<CaptureOutcome | null>(null);
  const [error, setError] = useState<ErrorPayload | null>(null);
  const [settingsError, setSettingsError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);
  const [view, setView] = useState<ActiveView>("workspace");
  const [shortcutStatus, setShortcutStatus] = useState<ShortcutBackendStatus>(DEFAULT_SHORTCUT_STATUS);
  const [platform, setPlatform] = useState<PlatformInfo>(DEFAULT_PLATFORM);
  const [languages, setLanguages] = useState<LanguageInfo[]>([]);
  const [modelCatalog, setModelCatalog] = useState<ModelCatalogEntry[]>([]);
  const [history, setHistory] = useState<OcrHistoryItem[]>([]);
  const [isRecordingShortcut, setIsRecordingShortcut] = useState(false);
  const [isDraggingFile, setIsDraggingFile] = useState(false);
  const [onboardingBusy, setOnboardingBusy] = useState(false);
  const [bannerDismissed, setBannerDismissed] = useState(false);

  const loadingRef = useRef(loading);
  loadingRef.current = loading;

  useTheme(settings.theme);

  // Hydrate authoritative backend state on mount (survives low-RAM WebView destroy/recreate!)
  useEffect(() => {
    let active = true;
    void (async () => {
      try {
        const snap = await getSnapshot();
        if (!active) return;
        setSettings(snap.settings);
        setOutcome(snap.last_result);
        setText(snap.last_result?.text ?? "");
        setError(snap.last_error);
        setLoading(snap.is_capturing);
        setShortcutStatus(snap.shortcut_status);
        setPlatform(snap.platform);
        setLanguages(snap.available_languages);
        setHistory(snap.history);
      } catch (e) {
        if (active) setError(parseIpcError(e));
      }
      try {
        const cat = await getModelCatalog();
        if (active) setModelCatalog(cat);
      } catch {
        // non-fatal
      }
    })();

    const unlistenPromise = subscribeEvents({
      onOcrStarted: () => {
        setLoading(true);
        setError(null);
      },
      onOcrResult: (res) => {
        setLoading(false);
        setError(null);
        setOutcome(res);
        setText(res.text);
      },
      onOcrError: (err) => {
        setLoading(false);
        setError(err);
      },
      onCaptureCancelled: () => {
        setLoading(false);
      },
      onSettingsUpdated: (s) => setSettings(s),
      onShortcutStatus: (st) => setShortcutStatus(st),
      onHistoryUpdated: (h) => setHistory(h),
    });

    return () => {
      active = false;
      void unlistenPromise.then((fns) => fns.forEach((fn) => fn()));
    };
  }, []);

  const handleCapture = useCallback(
    async (modeOverride?: ExtractionMode) => {
      if (loadingRef.current) return;
      setLoading(true);
      setError(null);
      setView("workspace");
      try {
        const res = await captureScreen({
          language: settings.ocr_language,
          mode: modeOverride ?? settings.extraction_mode,
          autoCopy: settings.auto_copy,
          additive: settings.additive_mode,
        });
        setOutcome(res);
        setText(res.text);
      } catch (e) {
        const parsed = parseIpcError(e);
        if (parsed.code !== "CAPTURE_CANCELLED" && parsed.code !== "CAPTURE_IN_PROGRESS") {
          setError(parsed);
        }
      } finally {
        setLoading(false);
      }
    },
    [settings.ocr_language, settings.extraction_mode, settings.auto_copy, settings.additive_mode],
  );

  const handleCaptureClipboard = useCallback(async () => {
    if (loadingRef.current) return;
    setLoading(true);
    setError(null);
    setView("workspace");
    try {
      const res = await captureClipboardImage({
        language: settings.ocr_language,
        mode: settings.extraction_mode,
      });
      setOutcome(res);
      setText(res.text);
    } catch (e) {
      setError(parseIpcError(e));
    } finally {
      setLoading(false);
    }
  }, [settings.ocr_language, settings.extraction_mode]);

  const handleOpenFile = useCallback(async () => {
    if (loadingRef.current) return;
    try {
      const selected = await openFileDialog({
        multiple: false,
        filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "bmp", "tiff"] }],
      });
      if (!selected || typeof selected !== "string") return;
      setLoading(true);
      setError(null);
      setView("workspace");
      const res = await ocrImageFile(selected, {
        language: settings.ocr_language,
        mode: settings.extraction_mode,
      });
      setOutcome(res);
      setText(res.text);
    } catch (e) {
      setError(parseIpcError(e));
    } finally {
      setLoading(false);
    }
  }, [settings.ocr_language, settings.extraction_mode]);

  // Support Ctrl+V pasting a screenshot/image directly into the workspace:
  // 1) keydown fallback calls native Rust/GTK clipboard image reader (works reliably on GNOME Wayland
  //    even when no editable textarea has focus, where WebKitGTK does not fire DOM `paste` events).
  // 2) DOM paste listener also handles clipboardData image items if the editor is focused.
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (view !== "workspace" || loadingRef.current || isRecordingShortcut) return;
      if ((e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey && e.key.toLowerCase() === "v") {
        const tag = (document.activeElement?.tagName ?? "").toLowerCase();
        if (tag === "textarea" || tag === "input") return;
        e.preventDefault();
        void handleCaptureClipboard();
      }
    };

    const onPaste = (e: ClipboardEvent) => {
      if (view !== "workspace" || loadingRef.current) return;
      const items = e.clipboardData?.items;
      if (!items) return;
      for (const item of Array.from(items)) {
        if (item.type.startsWith("image/")) {
          e.preventDefault();
          const file = item.getAsFile();
          if (!file) return;
          void file.arrayBuffer().then(async (buf) => {
            setLoading(true);
            setError(null);
            try {
              const res = await ocrImageBytes(new Uint8Array(buf), {
                language: settings.ocr_language,
                mode: settings.extraction_mode,
              });
              setOutcome(res);
              setText(res.text);
            } catch (err) {
              setError(parseIpcError(err));
            } finally {
              setLoading(false);
            }
          });
          return;
        }
      }
    };

    document.addEventListener("keydown", onKeyDown, true);
    window.addEventListener("paste", onPaste);
    return () => {
      document.removeEventListener("keydown", onKeyDown, true);
      window.removeEventListener("paste", onPaste);
    };
  }, [view, isRecordingShortcut, handleCaptureClipboard, settings.ocr_language, settings.extraction_mode]);

  // Wired in-app shortcuts (fixes TS-004!)
  useInAppShortcuts(settings.shortcuts, isRecordingShortcut, {
    onCapture: () => void handleCapture(),
    onCaptureCode: () => void handleCapture("code"),
    onCaptureClipboard: () => void handleCaptureClipboard(),
    onToggleSettings: () => setView((v) => (v === "settings" ? "workspace" : "settings")),
  });

  const handleSaveSettings = useCallback(async (next: AppSettings) => {
    setSettingsError(null);
    setSettings(next);
    try {
      const saved = await updateSettings(next);
      setSettings(saved);
    } catch (e) {
      const parsed = parseIpcError(e);
      setSettingsError(parsed.message);
    }
  }, []);

  const handleEnableGnome = useCallback(async () => {
    setOnboardingBusy(true);
    setSettingsError(null);
    try {
      const st = await enableGnomeGlobalShortcut();
      setShortcutStatus(st);
    } catch (e) {
      setSettingsError(parseIpcError(e).message);
    } finally {
      setOnboardingBusy(false);
    }
  }, []);

  const handleDisableShortcuts = useCallback(async () => {
    setSettingsError(null);
    try {
      const st = await disableGlobalShortcuts();
      setShortcutStatus(st);
    } catch (e) {
      setSettingsError(parseIpcError(e).message);
    }
  }, []);

  const handleDrop = useCallback(
    async (e: React.DragEvent<HTMLDivElement>) => {
      e.preventDefault();
      setIsDraggingFile(false);
      if (loadingRef.current) return;
      const file = e.dataTransfer.files?.[0];
      if (!file || !file.type.startsWith("image/")) return;
      setLoading(true);
      setError(null);
      setView("workspace");
      try {
        const buf = await file.arrayBuffer();
        const res = await ocrImageBytes(new Uint8Array(buf), {
          language: settings.ocr_language,
          mode: settings.extraction_mode,
        });
        setOutcome(res);
        setText(res.text);
      } catch (err) {
        setError(parseIpcError(err));
      } finally {
        setLoading(false);
      }
    },
    [settings.ocr_language, settings.extraction_mode],
  );

  const installedLangs = languages.filter((l) => l.installed);

  const cycleTheme = () => {
    const next = settings.theme === "dark" ? "light" : "dark";
    void handleSaveSettings({ ...settings, theme: next });
  };

  return (
    <div
      className="flex flex-col gap-3 flex-1 min-h-0"
      onDragOver={(e) => {
        e.preventDefault();
        setIsDraggingFile(true);
      }}
      onDragLeave={() => setIsDraggingFile(false)}
      onDrop={(e) => void handleDrop(e)}
    >
      {/* Top Bar */}
      <header className="flex items-center justify-between gap-2 shrink-0">
        <div className="flex items-center gap-2.5 min-w-0">
          <div className="w-7 h-7 rounded-lg bg-gradient-to-br from-indigo-500 to-violet-600 text-white flex items-center justify-center shadow-sm shadow-indigo-500/25 shrink-0">
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2.2}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M4 8V6a2 2 0 012-2h2M4 16v2a2 2 0 002 2h2m8-16h2a2 2 0 012 2v2m-4 12h2a2 2 0 002-2v-2M8 10h8M8 14h5" />
            </svg>
          </div>
          <h1 className="text-[15px] font-semibold text-zinc-900 dark:text-zinc-100 tracking-tight">
            TextShot
          </h1>
          <span className="text-[10.5px] px-1.5 py-0.5 rounded-md bg-zinc-200/75 dark:bg-white/[0.06] text-zinc-600 dark:text-zinc-400 font-mono">
            v{platform.app_version}
          </span>
        </div>

        {/* Quick Controls + ≥32px accessible navigation icon buttons (TS-028) */}
        <div className="flex items-center gap-1.5">
          {view === "workspace" && (
            <div className="flex items-center gap-1.5 mr-0.5">
              <div className="inline-flex items-center h-8 rounded-lg surface-card pl-2 pr-0.5">
                <span className="text-[10.5px] font-medium text-zinc-400 dark:text-zinc-500 mr-1 select-none">
                  Lang
                </span>
                <select
                  aria-label="Quick OCR language"
                  value={settings.ocr_language}
                  onChange={(e) => void handleSaveSettings({ ...settings, ocr_language: e.target.value })}
                  className="h-full text-xs font-medium bg-transparent text-zinc-800 dark:text-zinc-200 focus:outline-none cursor-pointer"
                >
                  <option value="auto">Auto</option>
                  {installedLangs.some((l) => l.code === "eng") &&
                    installedLangs.some((l) => l.code === "ara") && (
                      <option value="eng+ara">EN+AR</option>
                    )}
                  {installedLangs.map((l) => (
                    <option key={l.code} value={l.code}>
                      {l.code.toUpperCase()}
                    </option>
                  ))}
                </select>
              </div>

              <div className="inline-flex items-center h-8 rounded-lg surface-card pl-2 pr-0.5">
                <span className="text-[10.5px] font-medium text-zinc-400 dark:text-zinc-500 mr-1 select-none">
                  Mode
                </span>
                <select
                  aria-label="Quick extraction mode"
                  value={settings.extraction_mode}
                  onChange={(e) =>
                    void handleSaveSettings({
                      ...settings,
                      extraction_mode: e.target.value as ExtractionMode,
                    })
                  }
                  className="h-full text-xs font-medium bg-transparent text-zinc-800 dark:text-zinc-200 focus:outline-none cursor-pointer"
                >
                  <option value="auto">Auto</option>
                  <option value="code">Code</option>
                  <option value="single_line">1-Line</option>
                  <option value="table">Table</option>
                  <option value="prose">Prose</option>
                </select>
              </div>
            </div>
          )}

          <button
            type="button"
            onClick={cycleTheme}
            aria-label="Toggle color theme"
            title={settings.theme === "dark" ? "Switch to Light Theme" : "Switch to Dark Theme"}
            className="w-8 h-8 flex items-center justify-center rounded-lg text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/70 dark:hover:bg-white/[0.08] hover:text-zinc-800 dark:hover:text-zinc-200 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500"
          >
            {settings.theme === "dark" ? (
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
                <path strokeLinecap="round" strokeLinejoin="round" d="M12 3v1m0 16v1m9-9h-1M4 12H3m15.364 6.364l-.707-.707M6.343 6.343l-.707-.707m12.728 0l-.707.707M6.343 17.657l-.707.707M16 12a4 4 0 11-8 0 4 4 0 018 0z" />
              </svg>
            ) : (
              <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
                <path strokeLinecap="round" strokeLinejoin="round" d="M20.354 15.354A9 9 0 018.646 3.646 9.003 9.003 0 0012 21a9.003 9.003 0 008.354-5.646z" />
              </svg>
            )}
          </button>

          <button
            type="button"
            onClick={() => setView((v) => (v === "history" ? "workspace" : "history"))}
            aria-label="Open history"
            aria-pressed={view === "history"}
            title="Local OCR History"
            className={`relative w-8 h-8 flex items-center justify-center rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 ${
              view === "history"
                ? "bg-indigo-600 text-white shadow-sm"
                : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/70 dark:hover:bg-white/[0.08] hover:text-zinc-800 dark:hover:text-zinc-200"
            }`}
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
            {history.length > 0 && view !== "history" && (
              <span className="absolute top-1.5 right-1.5 w-1.5 h-1.5 rounded-full bg-indigo-500" />
            )}
          </button>

          <button
            type="button"
            onClick={() => setView((v) => (v === "help" ? "workspace" : "help"))}
            aria-label="Open help"
            aria-pressed={view === "help"}
            title="Help & Diagnostics"
            className={`w-8 h-8 flex items-center justify-center rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 ${
              view === "help"
                ? "bg-indigo-600 text-white shadow-sm"
                : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/70 dark:hover:bg-white/[0.08] hover:text-zinc-800 dark:hover:text-zinc-200"
            }`}
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M9.879 7.519c1.171-1.025 3.071-1.025 4.242 0 1.172 1.025 1.172 2.687 0 3.712-.203.179-.43.326-.67.442-.745.361-1.45.999-1.45 1.827v.75M12 18h.01" />
              <circle cx="12" cy="12" r="10" />
            </svg>
          </button>

          <button
            type="button"
            onClick={() => setView((v) => (v === "settings" ? "workspace" : "settings"))}
            aria-label="Open settings"
            aria-pressed={view === "settings"}
            title={`Settings (${settings.shortcuts.toggle_settings})`}
            className={`w-8 h-8 flex items-center justify-center rounded-lg transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 ${
              view === "settings"
                ? "bg-indigo-600 text-white shadow-sm"
                : "text-zinc-500 dark:text-zinc-400 hover:bg-zinc-200/70 dark:hover:bg-white/[0.08] hover:text-zinc-800 dark:hover:text-zinc-200"
            }`}
          >
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.066 2.573c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.573 1.066c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.066-2.573c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
              <path strokeLinecap="round" strokeLinejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
            </svg>
          </button>
        </div>
      </header>

      {/* Onboarding Consent Banner for GNOME Wayland */}
      {view === "workspace" && !bannerDismissed && (
        <OnboardingBanner
          status={shortcutStatus}
          onEnableGnomeShortcut={handleEnableGnome}
          onDismiss={() => setBannerDismissed(true)}
          busy={onboardingBusy}
        />
      )}

      {/* Main Content View */}
      {view === "settings" ? (
        <SettingsView
          settings={settings}
          platform={platform}
          languages={languages}
          modelCatalog={modelCatalog}
          shortcutStatus={shortcutStatus}
          onSaveSettings={handleSaveSettings}
          onEnableGnomeShortcut={handleEnableGnome}
          onDisableGlobalShortcuts={handleDisableShortcuts}
          onDownloadModel={async (code) => {
            const updated = await downloadLanguageModel(code);
            setModelCatalog(updated);
            setLanguages(await listLanguages());
          }}
          onDeleteModel={async (code) => {
            const updated = await deleteLanguageModel(code);
            setModelCatalog(updated);
            setLanguages(await listLanguages());
          }}
          onClearHistory={async () => {
            await clearHistory();
            setHistory([]);
          }}
          onRecordingChange={setIsRecordingShortcut}
          onClose={() => setView("workspace")}
          errorBanner={settingsError}
        />
      ) : view === "history" ? (
        <HistoryView
          enabled={settings.history_enabled}
          items={history}
          onCopy={copyText}
          onSelect={(item) => {
            setText(item.text);
            setError(null);
            setView("workspace");
          }}
          onDelete={deleteHistoryItem}
          onClearAll={async () => {
            await clearHistory();
            setHistory([]);
          }}
          onEnableHistory={async () => {
            await handleSaveSettings({ ...settings, history_enabled: true });
          }}
          onClose={() => setView("workspace")}
        />
      ) : view === "help" ? (
        <HelpView
          platform={platform}
          shortcuts={settings.shortcuts}
          shortcutStatus={shortcutStatus}
          onClose={() => setView("workspace")}
        />
      ) : (
        <>
          <TextPreview
            text={text}
            onChangeText={setText}
            outcome={outcome}
            error={error}
            showConfidence={settings.show_confidence}
            mode={settings.extraction_mode}
            shortcutLabel={settings.shortcuts.capture}
            onCopy={copyText}
            onClear={() => {
              setText("");
              setOutcome(null);
              setError(null);
            }}
            isDraggingFile={isDraggingFile}
          />

          <CaptureButton
            onCapture={() => void handleCapture()}
            onCaptureClipboard={() => void handleCaptureClipboard()}
            onOpenFile={() => void handleOpenFile()}
            disabled={loading}
            shortcutLabel={settings.shortcuts.capture}
          />

          {/* Compact Footer Status Bar */}
          <footer className="flex items-center justify-between text-[11px] text-zinc-500 dark:text-zinc-400 px-1 shrink-0">
            <div className="flex items-center gap-2 flex-wrap">
              <span className="inline-flex items-center gap-1.5">
                <span
                  className={`w-1.5 h-1.5 rounded-full ${
                    shortcutStatus.active ? "bg-emerald-500" : "bg-amber-500"
                  }`}
                />
                <span>
                  {shortcutStatus.active
                    ? `Global: ${shortcutStatus.registered_capture ?? settings.shortcuts.capture}`
                    : "Global shortcut inactive"}
                </span>
              </span>
              {settings.open_window_after_capture && (
                <span className="px-1.5 py-0.5 rounded-md bg-indigo-500/10 text-indigo-600 dark:text-indigo-400 font-medium text-[10.5px]">
                  Auto-open ON
                </span>
              )}
              {settings.additive_mode && (
                <span className="px-1.5 py-0.5 rounded-md bg-zinc-200/80 dark:bg-white/[0.07] text-zinc-700 dark:text-zinc-300 font-medium text-[10.5px]">
                  Append ON
                </span>
              )}
            </div>
            <span className="tabular-nums">
              {settings.auto_copy ? "Auto-copy ON" : "Auto-copy OFF"}
              {outcome ? ` · ${outcome.timestamp}` : " · Offline OCR"}
            </span>
          </footer>
        </>
      )}
    </div>
  );
}
