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
    <div className="flex items-center gap-2 shrink-0">
      <button
        type="button"
        onClick={onCapture}
        disabled={disabled}
        aria-label="Capture screen region and run OCR"
        aria-busy={disabled}
        className={`
          group relative flex-1 h-11 px-4 text-[13.5px] font-semibold rounded-xl
          transition-all duration-150 active:scale-[0.99]
          focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500 focus-visible:ring-offset-2 dark:focus-visible:ring-offset-[#0b0d12]
          ${
            disabled
              ? "bg-zinc-200 dark:bg-white/[0.07] text-zinc-400 dark:text-zinc-500 cursor-not-allowed"
              : "bg-gradient-to-b from-indigo-500 to-indigo-600 hover:from-indigo-400 hover:to-indigo-500 text-white shadow-[0_1px_2px_rgba(79,70,229,0.35),0_4px_14px_rgba(79,70,229,0.25)] hover:shadow-[0_2px_16px_rgba(99,102,241,0.4)] cursor-pointer border border-indigo-400/30"
          }
        `}
      >
        {disabled ? (
          <span className="flex items-center justify-center gap-2.5">
            <span className="inline-block w-3.5 h-3.5 border-2 border-current border-t-transparent rounded-full animate-spin" />
            <span>Extracting text...</span>
          </span>
        ) : (
          <span className="flex items-center justify-center gap-2.5">
            <svg
              className="w-4 h-4 opacity-90 shrink-0"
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
              <kbd className="px-1.5 py-0.5 text-[11px] font-mono font-medium rounded-md bg-white/15 border border-white/20 text-white/95">
                {shortcutLabel}
              </kbd>
            )}
          </span>
        )}
      </button>

      <button
        type="button"
        onClick={onCaptureClipboard}
        disabled={disabled}
        title="Extract text from image in clipboard (Ctrl+V)"
        aria-label="OCR clipboard image"
        className="h-11 px-3.5 rounded-xl surface-card text-zinc-700 dark:text-zinc-200 hover:bg-zinc-50 dark:hover:bg-[#1a1e29] hover:border-zinc-300 dark:hover:border-white/[0.14] disabled:opacity-40 transition-all text-xs font-medium inline-flex items-center gap-1.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500"
      >
        <svg className="w-3.5 h-3.5 text-zinc-500 dark:text-zinc-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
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
        className="h-11 px-3.5 rounded-xl surface-card text-zinc-700 dark:text-zinc-200 hover:bg-zinc-50 dark:hover:bg-[#1a1e29] hover:border-zinc-300 dark:hover:border-white/[0.14] disabled:opacity-40 transition-all text-xs font-medium inline-flex items-center gap-1.5 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-indigo-500"
      >
        <svg className="w-3.5 h-3.5 text-zinc-500 dark:text-zinc-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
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
