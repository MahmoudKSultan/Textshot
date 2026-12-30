import type { PlatformInfo, ShortcutBackendStatus, ShortcutBindings } from "@/shared/types/ipc";

interface HelpViewProps {
  platform: PlatformInfo;
  shortcuts: ShortcutBindings;
  shortcutStatus: ShortcutBackendStatus;
  onClose: () => void;
}

export function HelpView({ platform, shortcuts, shortcutStatus, onClose }: HelpViewProps) {
  return (
    <div className="flex flex-col flex-1 min-h-0 rounded-xl border border-stone-200 dark:border-stone-800 bg-white dark:bg-stone-900 shadow-sm overflow-hidden">
      <div className="flex items-center justify-between px-4 py-2.5 border-b border-stone-200 dark:border-stone-800 shrink-0">
        <h2 className="text-sm font-semibold text-stone-900 dark:text-stone-100">Help &amp; Guide</h2>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close help"
          className="px-2.5 py-1 text-xs font-medium rounded-lg text-stone-600 dark:text-stone-300 hover:bg-stone-100 dark:hover:bg-stone-800"
        >
          Done
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-4 text-xs text-stone-600 dark:text-stone-300 leading-relaxed">
        <section>
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-stone-900 dark:text-stone-100 mb-1">
            Fast Workflow
          </h3>
          <ol className="list-decimal list-inside space-y-1">
            <li>
              Press <kbd className="px-1.5 py-0.5 rounded bg-stone-100 dark:bg-stone-800 font-mono text-[11px]">{shortcuts.capture || "your shortcut"}</kbd> from any app — TextShot runs silently in the tray.
            </li>
            <li>Select any region on screen containing English, Arabic, code, or tables.</li>
            <li>Extracted text is copied automatically to your clipboard with a privacy-safe notification.</li>
          </ol>
        </section>

        <section>
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-stone-900 dark:text-stone-100 mb-1">
            Extraction Modes
          </h3>
          <ul className="space-y-1">
            <li><strong className="text-stone-800 dark:text-stone-100">Auto:</strong> Smart defaults with automatic code indentation detection.</li>
            <li><strong className="text-stone-800 dark:text-stone-100">Code:</strong> Preserves indentation, punctuation, and symbols without autocorrect hallucinations.</li>
            <li><strong className="text-stone-800 dark:text-stone-100">Single Line:</strong> Joins soft line wraps into clean paragraphs.</li>
            <li><strong className="text-stone-800 dark:text-stone-100">Table:</strong> Keeps column spacing intact for spreadsheets and terminals.</li>
          </ul>
        </section>

        <section>
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-stone-900 dark:text-stone-100 mb-1">
            High-Accuracy Offline OCR
          </h3>
          <p>
            TextShot runs 100% locally with zero telemetry. Open <strong>Settings → OCR &amp; Models</strong> to choose specific languages or download SHA-256-verified <code className="px-1 rounded bg-stone-100 dark:bg-stone-800">tessdata_best</code> models for higher English and Arabic accuracy.
          </p>
        </section>

        <section>
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-stone-900 dark:text-stone-100 mb-1">
            System Diagnostics
          </h3>
          <div className="p-2.5 rounded-lg bg-stone-50 dark:bg-stone-950 font-mono text-[11px] space-y-0.5 text-stone-500 dark:text-stone-400">
            <div>Version: TextShot v{platform.app_version}</div>
            <div>Environment: {platform.os} / {platform.display_server} / {platform.desktop_environment}</div>
            <div>Default OCR Engine: {platform.default_engine}</div>
            <div>Shortcut Tier: {shortcutStatus.tier} ({shortcutStatus.active ? "active" : "inactive"})</div>
          </div>
        </section>
      </div>
    </div>
  );
}
