import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AppSettings,
  AppSnapshot,
  CaptureOutcome,
  ErrorPayload,
  ExtractionMode,
  LanguageInfo,
  ModelCatalogEntry,
  OcrHistoryItem,
  ShortcutBackendStatus,
} from "@/shared/types/ipc";

export const EVENTS = {
  OCR_STARTED: "ocr-started",
  OCR_RESULT: "ocr-result",
  OCR_ERROR: "ocr-error",
  CAPTURE_CANCELLED: "capture-cancelled",
  SETTINGS_UPDATED: "settings-updated",
  SHORTCUT_STATUS: "shortcut-status",
  HISTORY_UPDATED: "history-updated",
  SHOW_WORKSPACE: "show-workspace",
} as const;

export function parseIpcError(err: unknown): ErrorPayload {
  if (err && typeof err === "object") {
    const rec = err as Record<string, unknown>;
    if (typeof rec.code === "string" && typeof rec.message === "string") {
      return {
        code: rec.code,
        message: rec.message,
        remediation: typeof rec.remediation === "string" ? rec.remediation : null,
      };
    }
    if (err instanceof Error) {
      return { code: "UNKNOWN_ERROR", message: err.message, remediation: null };
    }
  }
  if (typeof err === "string") {
    try {
      const parsed = JSON.parse(err) as Partial<ErrorPayload>;
      if (parsed.code && parsed.message) {
        return {
          code: parsed.code,
          message: parsed.message,
          remediation: parsed.remediation ?? null,
        };
      }
    } catch {
      // plain string
    }
    return { code: "UNKNOWN_ERROR", message: err, remediation: null };
  }
  return {
    code: "UNKNOWN_ERROR",
    message: "An unexpected error occurred.",
    remediation: null,
  };
}

export async function getSnapshot(): Promise<AppSnapshot> {
  return invoke<AppSnapshot>("get_snapshot");
}

export async function captureScreen(opts?: {
  language?: string | null;
  mode?: ExtractionMode | null;
  autoCopy?: boolean | null;
  additive?: boolean | null;
}): Promise<CaptureOutcome> {
  return invoke<CaptureOutcome>("capture_screen", {
    language: opts?.language ?? null,
    mode: opts?.mode ?? null,
    autoCopy: opts?.autoCopy ?? null,
    additive: opts?.additive ?? null,
  });
}

export async function captureClipboardImage(opts?: {
  language?: string | null;
  mode?: ExtractionMode | null;
}): Promise<CaptureOutcome> {
  return invoke<CaptureOutcome>("capture_clipboard_image", {
    language: opts?.language ?? null,
    mode: opts?.mode ?? null,
  });
}

export async function ocrImageFile(
  path: string,
  opts?: { language?: string | null; mode?: ExtractionMode | null },
): Promise<CaptureOutcome> {
  return invoke<CaptureOutcome>("ocr_image_file", {
    path,
    language: opts?.language ?? null,
    mode: opts?.mode ?? null,
  });
}

export async function ocrImageBytes(
  bytes: Uint8Array,
  opts?: { language?: string | null; mode?: ExtractionMode | null },
): Promise<CaptureOutcome> {
  return invoke<CaptureOutcome>("ocr_image_bytes", {
    bytes: Array.from(bytes),
    language: opts?.language ?? null,
    mode: opts?.mode ?? null,
  });
}

export async function getSettings(): Promise<AppSettings> {
  return invoke<AppSettings>("get_settings");
}

export async function updateSettings(settings: AppSettings): Promise<AppSettings> {
  return invoke<AppSettings>("update_settings", { settings });
}

export async function enableGnomeGlobalShortcut(): Promise<ShortcutBackendStatus> {
  return invoke<ShortcutBackendStatus>("enable_gnome_global_shortcut");
}

export async function disableGlobalShortcuts(): Promise<ShortcutBackendStatus> {
  return invoke<ShortcutBackendStatus>("disable_global_shortcuts");
}

export async function listLanguages(): Promise<LanguageInfo[]> {
  return invoke<LanguageInfo[]>("list_languages");
}

export async function getModelCatalog(): Promise<ModelCatalogEntry[]> {
  return invoke<ModelCatalogEntry[]>("get_model_catalog");
}

export async function downloadLanguageModel(code: string): Promise<ModelCatalogEntry[]> {
  return invoke<ModelCatalogEntry[]>("download_language_model", { code });
}

export async function deleteLanguageModel(code: string): Promise<ModelCatalogEntry[]> {
  return invoke<ModelCatalogEntry[]>("delete_language_model", { code });
}

export async function clearHistory(): Promise<void> {
  return invoke<void>("clear_history");
}

export async function deleteHistoryItem(id: string): Promise<void> {
  return invoke<void>("delete_history_item", { id });
}

export async function copyText(text: string): Promise<void> {
  return invoke<void>("copy_text", { text });
}

export function subscribeEvents(handlers: {
  onOcrStarted?: () => void;
  onOcrResult?: (outcome: CaptureOutcome) => void;
  onOcrError?: (error: ErrorPayload) => void;
  onCaptureCancelled?: () => void;
  onSettingsUpdated?: (settings: AppSettings) => void;
  onShortcutStatus?: (status: ShortcutBackendStatus) => void;
  onHistoryUpdated?: (history: OcrHistoryItem[]) => void;
  onShowWorkspace?: () => void;
}): Promise<UnlistenFn[]> {
  const subs: Promise<UnlistenFn>[] = [];
  if (handlers.onOcrStarted) {
    subs.push(listen(EVENTS.OCR_STARTED, () => handlers.onOcrStarted?.()));
  }
  if (handlers.onOcrResult) {
    subs.push(
      listen<CaptureOutcome>(EVENTS.OCR_RESULT, (e) => handlers.onOcrResult?.(e.payload)),
    );
  }
  if (handlers.onOcrError) {
    subs.push(
      listen<ErrorPayload>(EVENTS.OCR_ERROR, (e) => handlers.onOcrError?.(e.payload)),
    );
  }
  if (handlers.onCaptureCancelled) {
    subs.push(listen(EVENTS.CAPTURE_CANCELLED, () => handlers.onCaptureCancelled?.()));
  }
  if (handlers.onSettingsUpdated) {
    subs.push(
      listen<AppSettings>(EVENTS.SETTINGS_UPDATED, (e) =>
        handlers.onSettingsUpdated?.(e.payload),
      ),
    );
  }
  if (handlers.onShortcutStatus) {
    subs.push(
      listen<ShortcutBackendStatus>(EVENTS.SHORTCUT_STATUS, (e) =>
        handlers.onShortcutStatus?.(e.payload),
      ),
    );
  }
  if (handlers.onHistoryUpdated) {
    subs.push(
      listen<OcrHistoryItem[]>(EVENTS.HISTORY_UPDATED, (e) =>
        handlers.onHistoryUpdated?.(e.payload),
      ),
    );
  }
  if (handlers.onShowWorkspace) {
    subs.push(listen(EVENTS.SHOW_WORKSPACE, () => handlers.onShowWorkspace?.()));
  }
  return Promise.all(subs);
}
