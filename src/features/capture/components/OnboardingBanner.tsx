import type { ShortcutBackendStatus } from "@/shared/types/ipc";

interface OnboardingBannerProps {
  status: ShortcutBackendStatus;
  onEnableGnomeShortcut: () => Promise<void>;
  onDismiss: () => void;
  busy: boolean;
}

export function OnboardingBanner({
  status,
  onEnableGnomeShortcut,
  onDismiss,
  busy,
}: OnboardingBannerProps) {
  if (!status.needs_user_consent) return null;

  return (
    <div
      role="region"
      aria-label="Global shortcut setup"
      className="shrink-0 rounded-xl border border-indigo-200/90 dark:border-indigo-500/25 bg-indigo-50/80 dark:bg-indigo-950/30 px-3.5 py-2.5 flex items-center justify-between gap-3"
    >
      <div className="flex items-start gap-2.5 min-w-0">
        <div className="w-7 h-7 rounded-lg bg-indigo-100 dark:bg-indigo-500/20 text-indigo-600 dark:text-indigo-400 flex items-center justify-center shrink-0 mt-0.5">
          <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
            <path strokeLinecap="round" strokeLinejoin="round" d="M13 10V3L4 14h7v7l9-11h-7z" />
          </svg>
        </div>
        <div className="min-w-0">
          <p className="text-xs font-semibold text-indigo-950 dark:text-indigo-200">
            Enable Background Global Shortcut (GNOME Wayland)
          </p>
          <p className="text-[11px] text-indigo-800/80 dark:text-indigo-300/80 mt-0.5 leading-snug">
            Register an official GNOME Keyboard custom shortcut (no root) so you can capture text from any app while TextShot stays hidden.
          </p>
        </div>
      </div>
      <div className="flex items-center gap-1.5 shrink-0">
        <button
          type="button"
          disabled={busy}
          onClick={onEnableGnomeShortcut}
          className="px-3 py-1.5 rounded-lg bg-indigo-600 hover:bg-indigo-500 text-white text-xs font-medium shadow-sm transition-colors disabled:opacity-50"
        >
          {busy ? "Enabling..." : "Enable"}
        </button>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Dismiss shortcut setup banner"
          className="px-2 py-1.5 rounded-lg text-xs text-indigo-700 dark:text-indigo-300 hover:bg-indigo-100 dark:hover:bg-indigo-500/15 transition-colors"
        >
          Later
        </button>
      </div>
    </div>
  );
}
