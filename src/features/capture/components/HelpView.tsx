import type { PlatformInfo, ShortcutBackendStatus, ShortcutBindings } from "@/shared/types/ipc";

interface HelpViewProps {
  platform: PlatformInfo;
  shortcuts: ShortcutBindings;
  shortcutStatus: ShortcutBackendStatus;
  onClose: () => void;
}

export function HelpView({ platform, shortcuts, shortcutStatus, onClose }: HelpViewProps) {
  return (
    <div className="flex flex-col flex-1 min-h-0">
      {/* Flush Subheader */}
      <div className="px-4 py-3 border-b border-ts-border bg-ts-card flex items-center justify-between shrink-0">
        <h2 className="text-[16px] font-semibold tracking-tight text-ts-ink">Help &amp; Guide</h2>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close help"
          className="px-3 py-1 text-xs font-medium rounded-lg bg-ts-card border border-ts-border text-ts-ink hover:bg-ts-container transition-colors"
        >
          Done
        </button>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-4 text-xs text-ts-muted leading-relaxed">
        <section className="space-y-1.5">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-ts-muted px-1">
            Fast Workflow
          </h3>
          <div className="rounded-xl bg-ts-card border border-ts-border shadow-sm p-3.5">
            <ol className="list-decimal list-inside space-y-1.5">
              <li>
                Press{" "}
                <kbd className="px-1.5 py-0.5 rounded-md bg-ts-low border border-ts-border font-mono text-[11px] text-ts-primary-accent">
                  {shortcuts.capture || "your shortcut"}
                </kbd>{" "}
                from any app — TextShot runs silently in the tray.
              </li>
              <li>Drag a rectangle over English, Arabic, code, or tables.</li>
              <li>Text is extracted offline, copied automatically, and confirmed by a clickable notification.</li>
            </ol>
          </div>
        </section>

        <section className="space-y-1.5">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-ts-muted px-1">
            Extraction Modes
          </h3>
          <div className="grid grid-cols-2 gap-2">
            <div className="p-3 rounded-xl bg-ts-card border border-ts-border shadow-sm">
              <p className="font-semibold text-ts-ink">Auto</p>
              <p className="text-[11.5px] text-ts-muted mt-0.5">Smart layout &amp; code indentation detection.</p>
            </div>
            <div className="p-3 rounded-xl bg-ts-card border border-ts-border shadow-sm">
              <p className="font-semibold text-ts-ink">Code</p>
              <p className="text-[11.5px] text-ts-muted mt-0.5">Preserves indentation &amp; symbols faithfully.</p>
            </div>
            <div className="p-3 rounded-xl bg-ts-card border border-ts-border shadow-sm">
              <p className="font-semibold text-ts-ink">Single Line</p>
              <p className="text-[11.5px] text-ts-muted mt-0.5">Joins soft line wraps into clean prose.</p>
            </div>
            <div className="p-3 rounded-xl bg-ts-card border border-ts-border shadow-sm">
              <p className="font-semibold text-ts-ink">Table</p>
              <p className="text-[11.5px] text-ts-muted mt-0.5">Preserves column spacing for data &amp; terminals.</p>
            </div>
          </div>
        </section>

        <section className="space-y-1.5">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-ts-muted px-1">
            High-Accuracy Offline OCR
          </h3>
          <div className="rounded-xl bg-ts-card border border-ts-border shadow-sm p-3.5">
            <p>
              TextShot runs 100% locally with zero telemetry. Open{" "}
              <strong className="text-ts-ink">Settings → OCR &amp; Models</strong> to download
              SHA-256-verified{" "}
              <code className="px-1.5 py-0.5 rounded bg-ts-low border border-ts-border font-mono text-[11px] text-ts-ink">
                tessdata_best
              </code>{" "}
              models for higher English and Arabic accuracy.
            </p>
          </div>
        </section>

        <section className="space-y-1.5">
          <h3 className="text-[11px] font-semibold uppercase tracking-wider text-ts-muted px-1">
            System Diagnostics
          </h3>
          <div className="p-3.5 rounded-xl bg-ts-low border border-ts-border font-mono text-[11.5px] space-y-1 text-ts-muted">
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
