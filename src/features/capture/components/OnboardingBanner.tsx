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
      className="shrink-0 rounded-xl border border-amber-300/70 dark:border-amber-700/60 bg-amber-50/90 dark:bg-amber-950/40 px-3.5 py-2.5 flex items-center justify-between gap-3"
    >
      <div className="min-w-0">
        <p className="text-xs font-semibold text-amber-900 dark:text-amber-200">
          Enable Background Global Shortcut (GNOME Wayland)
        </p>
        <p className="text-[11px] text-amber-800/90 dark:text-amber-300/90 mt-0.5 leading-snug">
          Register an official GNOME Keyboard custom shortcut (no root) so you can capture text from any app while TextShot stays hidden.
        </p>
      </div>
      <div className="flex items-center gap-1.5 shrink-0">
        <button
          type="button"
          disabled={busy}
          onClick={onEnableGnomeShortcut}
          className="px-2.5 py-1.5 rounded-lg bg-amber-900 dark:bg-amber-200 text-white dark:text-stone-950 text-xs font-medium hover:opacity-90 disabled:opacity-50"
        >
          {busy ? "Enabling..." : "Enable"}
        </button>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Dismiss shortcut setup banner"
          className="px-2 py-1.5 rounded-lg text-xs text-amber-800 dark:text-amber-300 hover:bg-amber-200/50 dark:hover:bg-amber-900/50"
        >
          Later
        </button>
      </div>
    </div>
  );
}
