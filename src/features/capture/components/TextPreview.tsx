import { useState } from "react";
import type { CaptureOutcome, ErrorPayload, ExtractionMode } from "@/shared/types/ipc";

interface TextPreviewProps {
  text: string;
  onChangeText: (next: string) => void;
  outcome: CaptureOutcome | null;
  error: ErrorPayload | null;
  showConfidence: boolean;
  mode: ExtractionMode;
  shortcutLabel: string;
  onCopy: (text: string) => Promise<void>;
  onClear: () => void;
  isDraggingFile: boolean;
}

function confidenceStyle(conf: number): { badge: string; dot: string } {
  if (conf >= 90) {
    return {
      badge: "text-emerald-700 dark:text-emerald-400 bg-emerald-500/10 border-emerald-500/20",
      dot: "bg-emerald-500",
    };
  }
  if (conf >= 70) {
    return {
      badge: "text-amber-700 dark:text-amber-400 bg-amber-500/10 border-amber-500/20",
      dot: "bg-amber-500",
    };
  }
  return {
    badge: "text-rose-700 dark:text-rose-400 bg-rose-500/10 border-rose-500/20",
    dot: "bg-rose-500",
  };
}

export function TextPreview({
  text,
  onChangeText,
  outcome,
  error,
  showConfidence,
  mode,
  shortcutLabel,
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

  const useMono =
    mode === "code" ||
    mode === "table" ||
    outcome?.mode === "code" ||
    outcome?.mode === "table";

  const wordCount = text.trim() ? text.trim().split(/\s+/).length : 0;
  const confStyle = outcome ? confidenceStyle(outcome.confidence) : null;

  return (
    <div
      role="region"
      aria-label="OCR result"
      aria-live="polite"
      className={`
        relative flex flex-col flex-1 min-h-0 rounded-2xl transition-all overflow-hidden
        ${
          isDraggingFile
            ? "border-2 border-dashed border-indigo-500 bg-indigo-50/70 dark:bg-indigo-950/30 shadow-inner"
            : "surface-card"
        }
      `}
    >
      {/* Result Metadata & Actions Toolbar */}
      {text && !error && (
        <div className="flex items-center justify-between gap-2 px-3.5 py-2 border-b border-zinc-100 dark:border-white/[0.06] bg-zinc-50/80 dark:bg-white/[0.02] shrink-0">
          <div className="flex items-center gap-1.5 flex-wrap text-[11px] text-zinc-500 dark:text-zinc-400">
            {showConfidence && outcome && confStyle && (
              <span
                className={`inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full border font-mono tabular-nums font-medium ${confStyle.badge}`}
                aria-label={`OCR confidence ${outcome.confidence.toFixed(0)} percent`}
              >
                <span className={`w-1.5 h-1.5 rounded-full ${confStyle.dot}`} />
                {outcome.confidence.toFixed(0)}%
              </span>
            )}
            {outcome && (
              <>
                <span className="px-1.5 py-0.5 rounded-md bg-zinc-200/60 dark:bg-white/[0.06] font-mono text-[10.5px] text-zinc-700 dark:text-zinc-300 uppercase">
                  {outcome.language_used}
                </span>
                <span className="tabular-nums">{wordCount} words</span>
                <span className="opacity-40">·</span>
                <span className="tabular-nums">{text.length} chars</span>
                <span className="opacity-40">·</span>
                <span className="font-mono tabular-nums">{outcome.total_ms}ms</span>
                {outcome.copied_to_clipboard && (
                  <span className="inline-flex items-center gap-1 text-emerald-600 dark:text-emerald-400 font-medium ml-0.5">
                    <svg className="w-3 h-3" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2.5}>
                      <path strokeLinecap="round" strokeLinejoin="round" d="M5 13l4 4L19 7" />
                    </svg>
                    {outcome.appended_to_clipboard ? "Appended" : "Copied"}
                  </span>
                )}
              </>
            )}
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <button
              type="button"
              onClick={handleCopy}
              aria-label="Copy extracted text"
              className={`inline-flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium rounded-lg transition-all focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 ${
                copiedJustNow
                  ? "bg-emerald-600 text-white"
                  : "bg-indigo-600 hover:bg-indigo-500 text-white shadow-sm"
              }`}
            >
              {copiedJustNow ? (
                <>
                  <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2.5}>
                    <path strokeLinecap="round" strokeLinejoin="round" d="M5 13l4 4L19 7" />
                  </svg>
                  <span>Copied!</span>
                </>
              ) : (
                <>
                  <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
                    <path strokeLinecap="round" strokeLinejoin="round" d="M8 16H6a2 2 0 01-2-2V6a2 2 0 012-2h8a2 2 0 012 2v2m-6 12h8a2 2 0 002-2v-8a2 2 0 00-2-2h-8a2 2 0 00-2 2v8a2 2 0 002 2z" />
                  </svg>
                  <span>Copy</span>
                </>
              )}
            </button>
            <button
              type="button"
              onClick={onClear}
              aria-label="Clear extracted text"
              className="px-2 py-1 text-xs font-medium rounded-lg text-zinc-500 dark:text-zinc-400 hover:text-zinc-800 dark:hover:text-zinc-200 hover:bg-zinc-200/70 dark:hover:bg-white/[0.07] transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500"
            >
              Clear
            </button>
          </div>
        </div>
      )}

      {/* Body */}
      {isDraggingFile ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-2">
          <div className="w-12 h-12 rounded-2xl bg-indigo-500/15 text-indigo-600 dark:text-indigo-400 flex items-center justify-center">
            <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.8}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
            </svg>
          </div>
          <p className="text-sm font-semibold text-indigo-900 dark:text-indigo-200">
            Drop image to extract text
          </p>
          <p className="text-xs text-indigo-700/75 dark:text-indigo-300/75">
            PNG, JPEG, WebP, BMP, TIFF — processed 100% offline
          </p>
        </div>
      ) : error ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-2.5">
          <div
            className={`w-10 h-10 rounded-xl flex items-center justify-center ${
              error.code === "NO_TEXT_DETECTED"
                ? "bg-amber-500/12 text-amber-600 dark:text-amber-400"
                : "bg-rose-500/12 text-rose-600 dark:text-rose-400"
            }`}
          >
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m9-.75a9 9 0 11-18 0 9 9 0 0118 0zm-9 3.75h.008v.008H12v-.008z" />
            </svg>
          </div>
          <p
            role="alert"
            className={`text-sm font-semibold ${
              error.code === "NO_TEXT_DETECTED"
                ? "text-amber-700 dark:text-amber-400"
                : "text-rose-600 dark:text-rose-400"
            }`}
          >
            {error.message}
          </p>
          {error.remediation && (
            <p className="text-xs text-zinc-500 dark:text-zinc-400 max-w-sm leading-relaxed">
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
            flex-1 w-full resize-none px-4 py-3.5 bg-transparent text-zinc-800 dark:text-zinc-100
            leading-relaxed focus:outline-none bidi-plaintext
            ${useMono ? "font-mono text-[13px]" : "font-sans text-[14px]"}
          `}
        />
      ) : (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center">
          <div className="w-12 h-12 rounded-2xl bg-gradient-to-br from-indigo-500/15 to-violet-500/10 dark:from-indigo-500/20 dark:to-violet-500/10 border border-indigo-500/20 flex items-center justify-center text-indigo-600 dark:text-indigo-400 mb-3.5">
            <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.75}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M4 8V6a2 2 0 012-2h2M4 16v2a2 2 0 002 2h2m8-16h2a2 2 0 012 2v2m-4 12h2a2 2 0 002-2v-2M8 10h8M8 14h5" />
            </svg>
          </div>
          <p className="text-[14px] font-semibold text-zinc-800 dark:text-zinc-100">
            Ready to extract text
          </p>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 mt-1 max-w-sm leading-relaxed">
            Capture any screen area, paste a screenshot from clipboard, or drop an image file here.
          </p>

          <div className="flex flex-wrap items-center justify-center gap-2 mt-5">
            <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg surface-subtle text-[11px] text-zinc-600 dark:text-zinc-300">
              <kbd className="font-mono font-semibold text-indigo-600 dark:text-indigo-400">
                {shortcutLabel || "Ctrl+Alt+S"}
              </kbd>
              <span>Screen area</span>
            </span>
            <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg surface-subtle text-[11px] text-zinc-600 dark:text-zinc-300">
              <kbd className="font-mono font-semibold text-indigo-600 dark:text-indigo-400">Ctrl+V</kbd>
              <span>Clipboard image</span>
            </span>
            <span className="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-lg surface-subtle text-[11px] text-zinc-600 dark:text-zinc-300">
              <span className="font-semibold text-indigo-600 dark:text-indigo-400">Drop</span>
              <span>PNG / JPG / WebP</span>
            </span>
          </div>
        </div>
      )}
    </div>
  );
}
