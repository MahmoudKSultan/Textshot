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

function confidenceBadgeClass(conf: number): string {
  if (conf >= 90) return "bg-ts-success-bg text-ts-success-ink";
  if (conf >= 70) return "bg-ts-warning-bg text-ts-warning-ink";
  return "bg-ts-error-bg text-ts-error";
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

  return (
    <section
      aria-label="OCR result"
      aria-live="polite"
      className={`
        relative flex flex-col flex-1 min-h-0 rounded-xl shadow-sm transition-colors duration-150 overflow-hidden
        ${
          isDraggingFile
            ? "border-2 border-dashed border-ts-primary bg-ts-secondary-bg/40"
            : "bg-ts-card border border-ts-border hover:border-ts-outline/60"
        }
      `}
    >
      {/* Top Card Toolbar (Stitch Extracted Text design) */}
      {text && !error && (
        <div className="px-4 py-2 border-b border-ts-border bg-ts-low flex items-center justify-between gap-2 shrink-0">
          <div className="flex items-center gap-2 flex-wrap">
            {showConfidence && outcome && (
              <span
                className={`font-mono text-xs font-medium px-2 py-0.5 rounded-md tabular-nums ${confidenceBadgeClass(outcome.confidence)}`}
                aria-label={`OCR confidence ${outcome.confidence.toFixed(0)} percent`}
              >
                {outcome.confidence.toFixed(0)}%
              </span>
            )}
            {outcome && (
              <>
                <span className="font-mono text-xs font-medium px-2 py-0.5 rounded-md bg-ts-card border border-ts-border text-ts-ink uppercase">
                  {outcome.language_used}
                </span>
                <span className="font-mono text-xs text-ts-muted tabular-nums">
                  {wordCount} words · {text.length} chars · {outcome.total_ms}ms
                </span>
                {outcome.copied_to_clipboard && (
                  <span className="inline-flex items-center gap-1 text-ts-success-ink text-xs font-medium">
                    <svg className="w-3.5 h-3.5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2.5}>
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
              className={`inline-flex items-center gap-1.5 px-3 py-1 text-xs font-medium rounded-lg transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary ${
                copiedJustNow
                  ? "bg-ts-success-dot text-white"
                  : "bg-ts-primary hover:bg-ts-primary-deep text-white"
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
              className="px-3 py-1 text-xs font-medium rounded-lg bg-ts-card border border-ts-border text-ts-muted hover:text-ts-ink hover:bg-ts-container transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary"
            >
              Clear
            </button>
          </div>
        </div>
      )}

      {/* Body */}
      {isDraggingFile ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-2">
          <div className="w-12 h-12 rounded-xl bg-ts-secondary-bg border border-ts-border text-ts-secondary-ink flex items-center justify-center">
            <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.8}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
            </svg>
          </div>
          <p className="text-[15px] font-semibold text-ts-ink">
            Drop image to extract text
          </p>
          <p className="text-xs text-ts-muted">
            PNG, JPEG, WebP, BMP, TIFF — processed 100% offline
          </p>
        </div>
      ) : error ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-2.5">
          <div
            className={`w-10 h-10 rounded-xl flex items-center justify-center ${
              error.code === "NO_TEXT_DETECTED"
                ? "bg-ts-warning-bg text-ts-warning-ink"
                : "bg-ts-error-bg text-ts-error"
            }`}
          >
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M12 9v3.75m9-.75a9 9 0 11-18 0 9 9 0 0118 0zm-9 3.75h.008v.008H12v-.008z" />
            </svg>
          </div>
          <p
            role="alert"
            className={`text-sm font-semibold ${
              error.code === "NO_TEXT_DETECTED" ? "text-ts-warning-ink" : "text-ts-error"
            }`}
          >
            {error.message}
          </p>
          {error.remediation && (
            <p className="text-xs text-ts-muted max-w-sm leading-relaxed">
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
            flex-1 w-full resize-none p-4 bg-transparent text-ts-ink
            leading-relaxed focus:outline-none bidi-plaintext
            ${useMono ? "font-mono text-[13px]" : "font-sans text-[14px]"}
          `}
        />
      ) : (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center">
          <div className="w-12 h-12 rounded-xl bg-ts-secondary-bg border border-ts-border flex items-center justify-center text-ts-secondary-ink mb-4">
            <svg className="w-6 h-6" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.9}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M4 8V6a2 2 0 012-2h2M4 16v2a2 2 0 002 2h2m8-16h2a2 2 0 012 2v2m-4 12h2a2 2 0 002-2v-2" />
              <circle cx="12" cy="12" r="2.25" />
            </svg>
          </div>
          <h2 className="text-[20px] font-semibold tracking-tight text-ts-ink mb-1">
            Ready to extract text
          </h2>
          <p className="text-[14px] text-ts-muted max-w-md mb-6 leading-relaxed">
            Capture any screen area, paste a screenshot from clipboard, or drop an image file here.
          </p>

          <div className="flex flex-wrap items-center justify-center gap-2">
            <span className="inline-flex items-center gap-2 px-3 py-1.5 rounded-lg bg-ts-low border border-ts-border text-xs">
              <kbd className="font-mono font-medium text-ts-primary-accent">
                {shortcutLabel || "Ctrl+Alt+S"}
              </kbd>
              <span className="text-ts-muted">Screen area</span>
            </span>
            <span className="inline-flex items-center gap-2 px-3 py-1.5 rounded-lg bg-ts-low border border-ts-border text-xs">
              <kbd className="font-mono font-medium text-ts-primary-accent">Ctrl+V</kbd>
              <span className="text-ts-muted">Clipboard image</span>
            </span>
            <span className="inline-flex items-center gap-2 px-3 py-1.5 rounded-lg bg-ts-low border border-ts-border text-xs">
              <kbd className="font-mono font-medium text-ts-primary-accent">Drop</kbd>
              <span className="text-ts-muted">PNG / JPG / WebP</span>
            </span>
          </div>
        </div>
      )}
    </section>
  );
}
