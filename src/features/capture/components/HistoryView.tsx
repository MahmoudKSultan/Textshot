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
    <div className="flex flex-col flex-1 min-h-0 rounded-2xl surface-card overflow-hidden">
      <div className="flex items-center justify-between px-4 py-3 border-b border-zinc-100 dark:border-white/[0.06] shrink-0">
        <div className="flex items-center gap-2">
          <h2 className="text-sm font-semibold text-zinc-900 dark:text-zinc-100">
            Local OCR History
          </h2>
          {items.length > 0 && (
            <span className="px-1.5 py-0.5 text-[10.5px] font-mono rounded-full bg-zinc-100 dark:bg-white/[0.07] text-zinc-600 dark:text-zinc-300">
              {items.length}
            </span>
          )}
        </div>
        <div className="flex items-center gap-1.5">
          {items.length > 0 && (
            <button
              type="button"
              onClick={onClearAll}
              className="px-2.5 py-1 text-xs font-medium text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-500/10 rounded-lg transition-colors"
            >
              Clear All
            </button>
          )}
          <button
            type="button"
            onClick={onClose}
            className="px-3 py-1 text-xs font-medium rounded-lg bg-zinc-100 dark:bg-white/[0.07] text-zinc-700 dark:text-zinc-200 hover:bg-zinc-200/70 dark:hover:bg-white/[0.12] transition-colors"
          >
            Done
          </button>
        </div>
      </div>

      {!enabled ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-3">
          <div className="w-11 h-11 rounded-2xl bg-zinc-100 dark:bg-white/[0.05] text-zinc-500 dark:text-zinc-400 flex items-center justify-center">
            <svg className="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={1.8}>
              <path strokeLinecap="round" strokeLinejoin="round" d="M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" />
            </svg>
          </div>
          <p className="text-sm font-semibold text-zinc-800 dark:text-zinc-100">
            Local history is disabled by default
          </p>
          <p className="text-xs text-zinc-500 dark:text-zinc-400 max-w-sm leading-relaxed">
            For maximum privacy, TextShot does not save captured text unless you opt in. History stays strictly local on your device.
          </p>
          <button
            type="button"
            onClick={onEnableHistory}
            className="mt-1 px-4 py-2 rounded-xl bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-medium shadow-sm transition-colors"
          >
            Enable Local History
          </button>
        </div>
      ) : (
        <>
          <div className="px-3.5 py-2.5 border-b border-zinc-100 dark:border-white/[0.06] shrink-0">
            <input
              type="search"
              placeholder="Search saved captures..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              className="w-full text-xs px-3 py-2 rounded-xl border border-zinc-200 dark:border-white/[0.08] bg-zinc-50 dark:bg-white/[0.03] text-zinc-800 dark:text-zinc-100 placeholder:text-zinc-400 focus:outline-none focus:ring-2 focus:ring-indigo-500/50"
            />
          </div>
          <div className="flex-1 overflow-y-auto divide-y divide-zinc-100 dark:divide-white/[0.05]">
            {filtered.length === 0 ? (
              <div className="p-10 text-center text-xs text-zinc-400 dark:text-zinc-500">
                No saved captures yet.
              </div>
            ) : (
              filtered.map((item) => (
                <div
                  key={item.id}
                  className="px-3.5 py-3 hover:bg-zinc-50/90 dark:hover:bg-white/[0.03] flex items-start justify-between gap-3 transition-colors"
                >
                  <button
                    type="button"
                    onClick={() => onSelect(item)}
                    className="flex-1 text-left min-w-0 group"
                  >
                    <p
                      dir="auto"
                      className="text-xs text-zinc-800 dark:text-zinc-200 group-hover:text-indigo-600 dark:group-hover:text-indigo-400 line-clamp-2 bidi-plaintext font-mono transition-colors"
                    >
                      {item.text}
                    </p>
                    <div className="flex items-center gap-1.5 text-[11px] text-zinc-400 dark:text-zinc-500 mt-1.5">
                      <span>{item.display_time}</span>
                      <span>·</span>
                      <span className="uppercase font-mono">{item.language_used}</span>
                      <span>·</span>
                      <span className="font-mono tabular-nums">{item.confidence.toFixed(0)}%</span>
                    </div>
                  </button>
                  <div className="flex items-center gap-1 shrink-0">
                    <button
                      type="button"
                      onClick={() => void handleCopyItem(item)}
                      className={`px-2.5 py-1 text-[11px] font-medium rounded-lg border transition-colors ${
                        copiedId === item.id
                          ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400"
                          : "border-zinc-200 dark:border-white/[0.09] text-zinc-600 dark:text-zinc-300 hover:bg-zinc-100 dark:hover:bg-white/[0.07]"
                      }`}
                    >
                      {copiedId === item.id ? "Copied" : "Copy"}
                    </button>
                    <button
                      type="button"
                      onClick={() => void onDelete(item.id)}
                      aria-label="Delete history entry"
                      className="w-7 h-7 flex items-center justify-center rounded-lg text-zinc-400 hover:text-rose-500 hover:bg-rose-50 dark:hover:bg-rose-500/10 transition-colors"
                    >
                      ×
                    </button>
                  </div>
                </div>
              ))
            )}
          </div>
        </>
      )}
    </div>
  );
}
