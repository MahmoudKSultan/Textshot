import { useEffect } from "react";
import type { ThemePreference } from "@/shared/types/ipc";

export function useTheme(preference: ThemePreference) {
  useEffect(() => {
    const root = document.documentElement;
    const media = window.matchMedia?.("(prefers-color-scheme: dark)");

    const apply = () => {
      const isDark =
        preference === "dark" || (preference === "system" && Boolean(media?.matches));
      root.classList.toggle("dark", isDark);
    };

    apply();
    media?.addEventListener?.("change", apply);
    return () => media?.removeEventListener?.("change", apply);
  }, [preference]);
}
