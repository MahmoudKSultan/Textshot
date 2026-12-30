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
          flex-1 py-3 px-4 text-sm font-semibold rounded-xl shadow-sm
          transition-all duration-150 active:scale-[0.99]
          focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500 focus-visible:ring-offset-2 dark:focus-visible:ring-offset-stone-950
          ${
            disabled
              ? "bg-stone-200 dark:bg-stone-800 text-stone-400 dark:text-stone-500 cursor-not-allowed"
              : "bg-stone-900 dark:bg-stone-100 text-white dark:text-stone-950 hover:bg-stone-800 dark:hover:bg-white cursor-pointer"
          }
        `}
      >
        {disabled ? (
          <span className="flex items-center justify-center gap-2">
            <span className="inline-block w-3.5 h-3.5 border-2 border-stone-400 border-t-transparent rounded-full animate-spin" />
            <span>Processing OCR...</span>
          </span>
        ) : (
          <span className="flex items-center justify-center gap-2.5">
            <span>Capture Screen &amp; OCR</span>
            {shortcutLabel && (
              <kbd className="px-1.5 py-0.5 text-[11px] font-mono rounded bg-white/15 dark:bg-stone-900/15 border border-white/20 dark:border-stone-900/20">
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
        title="Extract text from image in clipboard"
        aria-label="OCR clipboard image"
        className="h-11 px-3 rounded-xl border border-stone-200 dark:border-stone-800 bg-white dark:bg-stone-900 text-stone-700 dark:text-stone-200 hover:bg-stone-100 dark:hover:bg-stone-800 disabled:opacity-40 transition-colors text-xs font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500"
      >
        Clipboard
      </button>

      <button
        type="button"
        onClick={onOpenFile}
        disabled={disabled}
        title="Open image file for OCR"
        aria-label="Open image file"
        className="h-11 px-3 rounded-xl border border-stone-200 dark:border-stone-800 bg-white dark:bg-stone-900 text-stone-700 dark:text-stone-200 hover:bg-stone-100 dark:hover:bg-stone-800 disabled:opacity-40 transition-colors text-xs font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-stone-500"
      >
        File
      </button>
    </div>
  );
}
