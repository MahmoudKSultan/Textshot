interface CaptureButtonProps {
  onCapture: () => void;
  onCaptureClipboard: () => void;
  onOpenFile: () => void;
  disabled: boolean;
  shortcutLabel: string;
}

export function CaptureButton({
  onCapture,
  onCaptureClipboard,
  onOpenFile,
  disabled,
  shortcutLabel,
}: CaptureButtonProps) {
  return (
    <div className="grid grid-cols-12 gap-2 shrink-0">
      <button
        type="button"
        onClick={onCapture}
        disabled={disabled}
        aria-label="Capture screen region and run OCR"
        aria-busy={disabled}
        className={`
          col-span-6 inline-flex items-center justify-center gap-2 px-4 py-2.5 rounded-xl
          text-[13.5px] font-medium shadow-sm transition-colors duration-150
          focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary focus-visible:ring-offset-2
          ${
            disabled
              ? "bg-ts-container text-ts-muted cursor-not-allowed border border-ts-border"
              : "bg-ts-primary hover:bg-ts-primary-deep text-white cursor-pointer"
          }
        `}
      >
        {disabled ? (
          <>
            <span className="inline-block w-3.5 h-3.5 border-2 border-current border-t-transparent rounded-full animate-spin" />
            <span>Extracting text...</span>
          </>
        ) : (
          <>
            <svg
              className="w-4 h-4 shrink-0"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              strokeWidth={2}
            >
              <path
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M4 8V6a2 2 0 012-2h2M4 16v2a2 2 0 002 2h2m8-16h2a2 2 0 012 2v2m-4 12h2a2 2 0 002-2v-2M9 12h6m-3-3v6"
              />
            </svg>
            <span>Capture Screen</span>
            {shortcutLabel && (
              <kbd className="px-2 py-0.5 text-[11.5px] font-mono font-medium rounded-md bg-ts-primary-deep/80 border border-white/25 text-white">
                {shortcutLabel}
              </kbd>
            )}
          </>
        )}
      </button>

      <button
        type="button"
        onClick={onCaptureClipboard}
        disabled={disabled}
        title="Extract text from image in clipboard (Ctrl+V)"
        aria-label="OCR clipboard image"
        className="col-span-3 inline-flex items-center justify-center gap-2 px-3 py-2.5 rounded-xl bg-ts-card border border-ts-border text-ts-ink hover:bg-ts-container shadow-sm disabled:opacity-40 transition-colors duration-150 text-[13.5px] font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary"
      >
        <svg className="w-4 h-4 text-ts-muted shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.9}>
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"
          />
        </svg>
        <span>Clipboard</span>
      </button>

      <button
        type="button"
        onClick={onOpenFile}
        disabled={disabled}
        title="Open image file for OCR"
        aria-label="Open image file"
        className="col-span-3 inline-flex items-center justify-center gap-2 px-3 py-2.5 rounded-xl bg-ts-card border border-ts-border text-ts-ink hover:bg-ts-container shadow-sm disabled:opacity-40 transition-colors duration-150 text-[13.5px] font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ts-primary"
      >
        <svg className="w-4 h-4 text-ts-muted shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.9}>
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z"
          />
        </svg>
        <span>Image</span>
      </button>
    </div>
  );
}
