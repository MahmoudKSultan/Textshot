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
      className="shrink-0 rounded-xl border border-ts-border bg-ts-secondary-bg/60 px-3.5 py-2.5 flex items-center justify-between gap-3"
    >
      <div className="flex items-start gap-2.5 min-w-0">
        <div className="w-7 h-7 rounded-lg bg-ts-primary/15 text-ts-primary-accent flex items-center justify-center shrink-0 mt-0.5">
          <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" strokeWidth={2}>
            <path strokeLinecap="round" strokeLinejoin="round" d="M13 10V3L4 14h7v7l9-11h-7z" />
          </svg>
        </div>
        <div className="min-w-0">
          <p className="text-xs font-semibold text-ts-ink">
            Enable Background Global Shortcut (GNOME Wayland)
          </p>
          <p className="text-[11.5px] text-ts-muted mt-0.5 leading-snug">
            Register an official GNOME Keyboard custom shortcut (no root) so you can capture text from any app while TextShot stays hidden.
          </p>
        </div>
      </div>
      <div className="flex items-center gap-1.5 shrink-0">
        <button
          type="button"
          disabled={busy}
          onClick={onEnableGnomeShortcut}
          className="px-3 py-1.5 rounded-lg bg-ts-primary hover:bg-ts-primary-deep text-white text-xs font-medium shadow-sm transition-colors disabled:opacity-50"
        >
          {busy ? "Enabling..." : "Enable"}
        </button>
        <button
          type="button"
          onClick={onDismiss}
          aria-label="Dismiss shortcut setup banner"
          className="px-2 py-1.5 rounded-lg text-xs text-ts-muted hover:text-ts-ink hover:bg-ts-container transition-colors"
        >
          Later
        </button>
      </div>
    </div>
  );
}
