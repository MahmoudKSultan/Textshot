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
  const filtered = query.trim()
    ? items.filter((i) => i.text.toLowerCase().includes(query.toLowerCase()))
    : items;

  return (
    <div className="flex flex-col flex-1 min-h-0 rounded-xl border border-stone-200 dark:border-stone-800 bg-white dark:bg-stone-900 shadow-sm overflow-hidden">
      <div className="flex items-center justify-between px-4 py-2.5 border-b border-stone-200 dark:border-stone-800 shrink-0">
        <h2 className="text-sm font-semibold text-stone-900 dark:text-stone-100">
          Local OCR History
        </h2>
        <div className="flex items-center gap-2">
          {items.length > 0 && (
            <button
              type="button"
              onClick={onClearAll}
              className="px-2 py-1 text-xs text-red-600 dark:text-red-400 hover:bg-red-50 dark:hover:bg-red-950/40 rounded-lg"
            >
              Clear All
            </button>
          )}
          <button
            type="button"
            onClick={onClose}
            className="px-2.5 py-1 text-xs font-medium rounded-lg text-stone-600 dark:text-stone-300 hover:bg-stone-100 dark:hover:bg-stone-800"
          >
            Done
          </button>
        </div>
      </div>

      {!enabled ? (
        <div className="flex-1 flex flex-col items-center justify-center p-6 text-center gap-3">
          <p className="text-sm font-medium text-stone-700 dark:text-stone-200">
            Local history is disabled by default
          </p>
          <p className="text-xs text-stone-500 dark:text-stone-400 max-w-sm">
            For maximum privacy, TextShot does not save captured text unless you opt in. History stays strictly local on your device.
          </p>
          <button
            type="button"
            onClick={onEnableHistory}
            className="px-3.5 py-2 rounded-lg bg-stone-900 dark:bg-stone-100 text-white dark:text-stone-950 text-xs font-medium"
          >
            Enable Local History
          </button>
        </div>
      ) : (
        <>
          <div className="px-3 py-2 border-b border-stone-100 dark:border-stone-800 shrink-0">
            <input
              type="search"
              placeholder="Filter captures..."
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              className="w-full text-xs px-3 py-1.5 rounded-lg border border-stone-200 dark:border-stone-700 bg-stone-50 dark:bg-stone-950 text-stone-800 dark:text-stone-100"
            />
          </div>
          <div className="flex-1 overflow-y-auto divide-y divide-stone-100 dark:divide-stone-800">
            {filtered.length === 0 ? (
              <div className="p-8 text-center text-xs text-stone-400">No saved captures yet.</div>
            ) : (
              filtered.map((item) => (
                <div key={item.id} className="p-3 hover:bg-stone-50 dark:hover:bg-stone-800/40 flex items-start justify-between gap-3">
                  <button
                    type="button"
                    onClick={() => onSelect(item)}
                    className="flex-1 text-left min-w-0"
                  >
                    <p dir="auto" className="text-xs text-stone-800 dark:text-stone-200 line-clamp-2 bidi-plaintext font-mono">
                      {item.text}
                    </p>
                    <p className="text-[11px] text-stone-400 mt-1">
                      {item.display_time} · {item.language_used} · {item.confidence.toFixed(0)}%
                    </p>
                  </button>
                  <div className="flex items-center gap-1 shrink-0">
                    <button
                      type="button"
                      onClick={() => void onCopy(item.text)}
                      className="px-2 py-1 text-[11px] rounded border border-stone-200 dark:border-stone-700 hover:bg-stone-100 dark:hover:bg-stone-800"
                    >
                      Copy
                    </button>
                    <button
                      type="button"
                      onClick={() => void onDelete(item.id)}
                      aria-label="Delete history entry"
                      className="px-2 py-1 text-[11px] rounded text-stone-400 hover:text-red-500"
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
