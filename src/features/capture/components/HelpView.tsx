import type { PlatformInfo, ShortcutBackendStatus, ShortcutBindings } from "@/shared/types/ipc";

interface HelpViewProps {
  platform: PlatformInfo;
  shortcuts: ShortcutBindings;
  shortcutStatus: ShortcutBackendStatus;
  onClose: () => void;
}

export function HelpView({ platform, shortcuts, shortcutStatus, onClose }: HelpViewProps) {
  return (
    <div className="flex flex-col flex-1 min-h-0 rounded-2xl surface-card overflow-hidden">
      <div className="flex items-center justify-between px-4 py-3 border-b border-zinc-100 dark:border-white/[0.06] shrink-0">
        <h2 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">Help &amp; Guide</h2>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close help"
          className="px-3 py-1 text-xs font-medium rounded-lg bg-zinc-100 dark:bg-white/[0.07] text-zinc-700 dark:text-zinc-200 hover:bg-zinc-200/70 dark:hover:bg-white/[0.12] transition-colors"
        >
          Done
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-4 text-xs text-zinc-600 dark:text-zinc-300 leading-relaxed">
        <section className="rounded-xl surface-subtle p-3.5 space-y-2">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-indigo-600 dark:text-indigo-400">
            Fast Workflow
          </h3>
          <ol className="list-decimal list-inside space-y-1.5">
            <li>
              Press{" "}
              <kbd className="px-1.5 py-0.5 rounded-md bg-white dark:bg-white/[0.08] border border-zinc-200 dark:border-white/[0.1] font-mono text-[11px] text-zinc-800 dark:text-zinc-100">
                {shortcuts.capture || "your shortcut"}
              </kbd>{" "}
              from any app — TextShot runs silently in the tray.
            </li>
            <li>Drag a rectangle over English, Arabic, code, or tables.</li>
            <li>Text is extracted offline, copied automatically, and confirmed by a clickable notification.</li>
          </ol>
        </section>

        <section className="rounded-xl surface-subtle p-3.5 space-y-2">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-indigo-600 dark:text-indigo-400">
            Extraction Modes
          </h3>
          <div className="grid grid-cols-2 gap-2">
            <div className="p-2.5 rounded-lg bg-white/80 dark:bg-white/[0.03] border border-zinc-200/60 dark:border-white/[0.06]">
              <p className="font-semibold text-zinc-800 dark:text-zinc-100">Auto</p>
              <p className="text-[11px] text-zinc-500 dark:text-zinc-400 mt-0.5">Smart layout &amp; code indentation detection.</p>
            </div>
            <div className="p-2.5 rounded-lg bg-white/80 dark:bg-white/[0.03] border border-zinc-200/60 dark:border-white/[0.06]">
              <p className="font-semibold text-zinc-800 dark:text-zinc-100">Code</p>
              <p className="text-[11px] text-zinc-500 dark:text-zinc-400 mt-0.5">Preserves indentation &amp; symbols faithfully.</p>
            </div>
            <div className="p-2.5 rounded-lg bg-white/80 dark:bg-white/[0.03] border border-zinc-200/60 dark:border-white/[0.06]">
              <p className="font-semibold text-zinc-800 dark:text-zinc-100">Single Line</p>
              <p className="text-[11px] text-zinc-500 dark:text-zinc-400 mt-0.5">Joins soft line wraps into clean prose.</p>
            </div>
            <div className="p-2.5 rounded-lg bg-white/80 dark:bg-white/[0.03] border border-zinc-200/60 dark:border-white/[0.06]">
              <p className="font-semibold text-zinc-800 dark:text-zinc-100">Table</p>
              <p className="text-[11px] text-zinc-500 dark:text-zinc-400 mt-0.5">Preserves column spacing for data &amp; terminals.</p>
            </div>
          </div>
        </section>

        <section className="rounded-xl surface-subtle p-3.5 space-y-1.5">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-indigo-600 dark:text-indigo-400">
            High-Accuracy Offline OCR
          </h3>
          <p>
            TextShot runs 100% locally with zero telemetry. Open{" "}
            <strong className="text-zinc-800 dark:text-zinc-100">Settings → OCR &amp; Models</strong> to
            download SHA-256-verified{" "}
            <code className="px-1 py-0.5 rounded bg-white dark:bg-white/[0.08] font-mono text-[11px]">
              tessdata_best
            </code>{" "}
            models for higher English and Arabic accuracy.
          </p>
        </section>

        <section>
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-zinc-500 dark:text-zinc-400 mb-1.5 px-0.5">
            System Diagnostics
          </h3>
          <div className="p-3 rounded-xl bg-zinc-100/80 dark:bg-black/30 border border-zinc-200/70 dark:border-white/[0.06] font-mono text-[11px] space-y-1 text-zinc-600 dark:text-zinc-400">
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
