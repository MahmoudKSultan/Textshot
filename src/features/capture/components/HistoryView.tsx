import { useState } from "react";
import type { OcrHistoryItem } from "@/shared/types/ipc";

interface HistoryViewProps {
  enabled: boolean;
  items: OcrHistoryItem[];
  onCopy: (text: string) => Promise<void>;
  onSelect: (item: OcrHistoryItem) => void;
  onDelete: (id: string) => Promise<void>;
  onClearAll: () => Promise<void>;
  onEnableHistory: () => Promise<void>;
  onClose: () => void;
}

function historyConfClass(conf: number): string {
  if (conf >= 90) return "bg-ts-success-bg text-ts-success-ink";
  if (conf >= 70) return "bg-ts-warning-bg text-ts-warning-ink";
  return "bg-ts-error-bg text-ts-error";
}

export function HistoryView({
  enabled,
  items,
  onCopy,
  onSelect,
  onDelete,
  onClearAll,
  onEnableHistory,
  onClose,
}: HistoryViewProps) {
  const [query, setQuery] = useState("");
  const [copiedId, setCopiedId] = useState<string | null>(null);

  const filtered = query.trim()
    ? items.filter((i) => i.text.toLowerCase().includes(query.toLowerCase()))
    : items;

  const handleCopyItem = async (item: OcrHistoryItem) => {
    await onCopy(item.text);
    setCopiedId(item.id);
    window.setTimeout(() => setCopiedId((cur) => (cur === item.id ? null : cur)), 1400);
  };

  return (
    <div className="flex flex-col flex-1 min-h-0">
      {/* Stitch Flush Subheader */}
      <div className="px-4 py-3 border-b border-ts-border bg-ts-card flex items-center justify-between shrink-0">
        <div className="flex items-center gap-2">
          <h2 className="text-[16px] font-semibold tracking-tight text-ts-ink">
            Local OCR History
          </h2>
          {items.length > 0 && (
            <span className="font-mono text-xs font-medium px-2 py-0.5 rounded-full bg-ts-container border border-ts-border text-ts-muted tabular-nums">
              {items.length}
            </span>
          )}
        </div>
        <div className="flex items-center gap-2">
          {items.length > 0 && (
            <button
              type="button"
              onClick={onClearAll}
              className="px-2.5 py-1 text-xs font-medium rounded-lg text-ts-error hover:bg-ts-error-bg/60 transition-colors"
            >
              Clear All
            </button>
          )}
          <button
            type="button"
            onClick={onClose}
            className="px-3 py-1 text-xs font-medium rounded-lg bg-ts-card border border-ts-border text-ts-ink hover:bg-ts-container transition-colors"
          >
            Done
          </button>
        </div>
      </div>

      {!enabled ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-3">
          <div className="w-12 h-12 rounded-xl bg-ts-secondary-bg border border-ts-border text-ts-secondary-ink flex items-center justify-center">
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.9}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <p className="text-sm font-semibold text-ts-ink">
            Local history is disabled by default
          </p>
          <p className="text-xs text-ts-muted max-w-sm leading-relaxed">
            For maximum privacy, TextShot does not save captured text unless you opt in. History stays strictly local on your device.
          </p>
          <button
            type="button"
            onClick={onEnableHistory}
            className="mt-1 px-4 py-2 rounded-xl bg-ts-primary hover:bg-ts-primary-deep text-white text-xs font-medium shadow-sm transition-colors"
          >
            Enable Local History
          </button>
        </div>
      ) : (
        <div className="flex-1 flex flex-col min-h-0 p-4 gap-3">
          {/* Search Bar with leading icon */}
          <div className="relative shrink-0">
            <svg
              className="w-4 h-4 text-ts-muted absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none"
              fill="none"
              viewBox="0 0 24 24"
              stroke="currentColor"
              strokeWidth={2}
            >
              <path strokeLinecap="round" strokeLinejoin="round" d="M21 21l-4.35-4.35m0 0A7.5 7.5 0 1010.5 18a7.5 7.5 0 006.15-3.35z" />
            </svg>
            <input
              type="search"
              aria-label="Search saved captures"
              placeholder="Search saved captures..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              className="w-full pl-9 pr-3 py-2 rounded-xl bg-ts-card border border-ts-border text-ts-ink placeholder:text-ts-muted text-[13.5px] focus:outline-none focus:border-ts-primary focus:ring-1 focus:ring-ts-primary"
            />
          </div>

          {/* Floating Capture Cards */}
          <div className="flex-1 overflow-y-auto space-y-2 pr-0.5">
            {filtered.length === 0 ? (
              <div className="p-10 text-center text-xs text-ts-muted">
                No saved captures yet.
              </div>
            ) : (
              filtered.map((item) => (
                <article
                  key={item.id}
                  className="group rounded-xl bg-ts-card border border-ts-border shadow-sm hover:border-ts-outline/70 p-3 flex items-center justify-between gap-3 transition-colors duration-150"
                >
                  <button
                    type="button"
                    onClick={() => onSelect(item)}
                    className="flex-1 text-left min-w-0 space-y-1.5"
                  >
                    <p
                      dir="auto"
                      className="font-mono text-[13px] text-ts-ink group-hover:text-ts-primary-accent line-clamp-2 bidi-plaintext transition-colors"
                    >
                      {item.text}
                    </p>
                    <div className="flex items-center gap-2">
                      <span className="font-mono text-xs text-ts-muted tabular-nums">
                        {item.display_time}
                      </span>
                      <span className="font-mono text-[11px] font-medium px-1.5 py-0.5 rounded-md bg-ts-container border border-ts-border text-ts-muted uppercase">
                        {item.language_used}
                      </span>
                      <span
                        className={`font-mono text-[11px] font-medium px-1.5 py-0.5 rounded-md tabular-nums ${historyConfClass(item.confidence)}`}
                      >
                        {item.confidence.toFixed(0)}%
                      </span>
                    </div>
                  </button>
                  <div className="flex items-center gap-1 shrink-0">
                    <button
                      type="button"
                      onClick={() => void handleCopyItem(item)}
                      className={`px-3 py-1.5 text-xs font-medium rounded-lg border transition-colors duration-150 ${
                        copiedId === item.id
                          ? "bg-ts-success-bg border-transparent text-ts-success-ink"
                          : "bg-ts-low border-ts-border text-ts-ink hover:bg-ts-primary hover:text-white hover:border-ts-primary"
                      }`}
                    >
                      {copiedId === item.id ? "Copied" : "Copy"}
                    </button>
                    <button
                      type="button"
                      onClick={() => void onDelete(item.id)}
                      aria-label="Delete history entry"
                      className="w-8 h-8 rounded-lg inline-flex items-center justify-center text-ts-muted hover:bg-ts-error-bg hover:text-ts-error transition-colors"
                    >
                      <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
                        <path strokeLinecap="round" strokeLinejoin="round" d="M6 18L18 6M6 6l12 12" />
                      </svg>
                    </button>
                  </div>
                </article>
              ))
            )}
          </div>
        </div>
      )}
    </div>
  );
}
