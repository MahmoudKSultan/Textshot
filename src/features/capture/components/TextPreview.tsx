import { useState } from "react";
import type { CaptureOutcome, ErrorPayload, ExtractionMode } from "@/shared/types/ipc";

interface TextPreviewProps {
  text: string;
  onChangeText: (next: string) => void;
  outcome: CaptureOutcome | null;
  error: ErrorPayload | null;
  showConfidence: boolean;
  mode: ExtractionMode;
  onCopy: (text: string) => Promise<void>;
  onClear: () => void;
  isDraggingFile: boolean;
}

function confidenceBadgeStyle(conf: number): string {
  if (conf >= 90) return "text-emerald-700 dark:text-emerald-400 bg-emerald-50 dark:bg-emerald-950/60";
  if (conf >= 70) return "text-amber-700 dark:text-amber-400 bg-amber-50 dark:bg-amber-950/60";
  return "text-red-700 dark:text-red-400 bg-red-50 dark:bg-red-950/60";
}

export function TextPreview({
  text,
  onChangeText,
  outcome,
  error,
  showConfidence,
  mode,
  onCopy,
  onClear,
  isDraggingFile,
}: TextPreviewProps) {
  const [copiedJustNow, setCopiedJustNow] = useState(false);

  const handleCopy = async () => {
    if (!text) return;
    await onCopy(text);
    setCopiedJustNow(true);
    window.setTimeout(() => setCopiedJustNow(false), 1600);
  };

  const useMono = mode === "code" || mode === "table" || outcome?.mode === "code" || outcome?.mode === "table";

  return (
    <div
      role="region"
      aria-label="OCR result"
      aria-live="polite"
      className={`
        relative flex flex-col flex-1 min-h-0 rounded-xl border transition-colors shadow-sm overflow-hidden
        ${
          isDraggingFile
            ? "border-stone-900 dark:border-stone-100 border-dashed bg-stone-100 dark:bg-stone-900"
            : "border-stone-200 dark:border-stone-800 bg-white dark:bg-stone-900"
        }
      `}
    >
      {/* Toolbar when text is present */}
      {text && !error && (
        <div className="flex items-center justify-between gap-2 px-3 py-2 border-b border-stone-100 dark:border-stone-800 bg-stone-50/70 dark:bg-stone-900/80 shrink-0">
          <div className="flex items-center gap-2 flex-wrap text-[11px] text-stone-500 dark:text-stone-400">
            {showConfidence && outcome && (
              <span
                className={`px-1.5 py-0.5 rounded font-mono tabular-nums font-medium ${confidenceBadgeStyle(outcome.confidence)}`}
                aria-label={`OCR confidence ${outcome.confidence.toFixed(0)} percent`}
              >
                {outcome.confidence.toFixed(0)}%
              </span>
            )}
            {outcome && (
              <>
                <span className="font-mono">{outcome.language_used}</span>
                <span>·</span>
                <span>{text.length} chars</span>
                <span>·</span>
                <span className="font-mono">{outcome.total_ms}ms</span>
                {outcome.copied_to_clipboard && (
                  <span className="text-emerald-600 dark:text-emerald-400 font-medium">
                    · {outcome.appended_to_clipboard ? "Appended" : "Copied"}
                  </span>
                )}
              </>
            )}
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={handleCopy}
              aria-label="Copy extracted text"
              className="px-2.5 py-1 text-xs font-medium rounded-md bg-stone-900 dark:bg-stone-100 text-white dark:text-stone-900 hover:bg-stone-800 dark:hover:bg-white transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500"
            >
              {copiedJustNow ? "Copied!" : "Copy"}
            </button>
            <button
              type="button"
              onClick={onClear}
              aria-label="Clear extracted text"
              className="px-2 py-1 text-xs font-medium rounded-md text-stone-500 dark:text-stone-400 hover:bg-stone-200/70 dark:hover:bg-stone-800 transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500"
            >
              Clear
            </button>
          </div>
        </div>
      )}

      {/* Body */}
      {isDraggingFile ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center">
          <p className="text-sm font-medium text-stone-800 dark:text-stone-200">
            Drop an image here to extract text
          </p>
          <p className="text-xs text-stone-500 dark:text-stone-400 mt-1">
            PNG, JPEG, WebP, BMP, TIFF — processed 100% offline
          </p>
        </div>
      ) : error ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-2">
          <p
            role="alert"
            className={`text-sm font-medium ${
              error.code === "NO_TEXT_DETECTED"
                ? "text-amber-600 dark:text-amber-400"
                : "text-red-600 dark:text-red-400"
            }`}
          >
            {error.message}
          </p>
          {error.remediation && (
            <p className="text-xs text-stone-500 dark:text-stone-400 max-w-sm leading-relaxed">
              {error.remediation}
            </p>
          )}
        </div>
      ) : text ? (
        <textarea
          aria-label="Extracted text editor"
          dir="auto"
          value={text}
          onChange={(e) => onChangeText(e.target.value)}
          spellCheck={false}
          className={`
            flex-1 w-full resize-none p-4 bg-transparent text-stone-800 dark:text-stone-100
            leading-relaxed focus:outline-none bidi-plaintext
            ${useMono ? "font-mono text-[13px]" : "font-sans text-[14px]"}
          `}
        />
      ) : (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-1.5">
          <p className="text-sm font-medium text-stone-500 dark:text-stone-400">
            Captured text will appear here
          </p>
          <p className="text-xs text-stone-400 dark:text-stone-500">
            Select a screen region, press <kbd className="px-1 py-0.5 rounded bg-stone-100 dark:bg-stone-800 font-mono text-[11px]">Ctrl+V</kbd> to OCR a clipboard image, or drop an image file.
          </p>
        </div>
      )}
    </div>
  );
}
