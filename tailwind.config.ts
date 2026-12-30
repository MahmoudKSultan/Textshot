import type { Config } from "tailwindcss";

const config: Config = {
  darkMode: "class",
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      fontFamily: {
        sans: ["Inter", "Noto Sans", "Noto Sans Arabic", "system-ui", "sans-serif"],
        mono: ["JetBrains Mono", "DejaVu Sans Mono", "ui-monospace", "monospace"],
      },
      colors: {
        ts: {
          surface: "var(--ts-surface)",
          card: "var(--ts-card)",
          low: "var(--ts-low)",
          container: "var(--ts-container)",
          "container-high": "var(--ts-container-high)",
          border: "var(--ts-border)",
          outline: "var(--ts-outline)",
          ink: "var(--ts-ink)",
          muted: "var(--ts-muted)",
          primary: "var(--ts-primary)",
          "primary-deep": "var(--ts-primary-deep)",
          "primary-accent": "var(--ts-primary-accent)",
          "secondary-bg": "var(--ts-secondary-bg)",
          "secondary-ink": "var(--ts-secondary-ink)",
          "success-dot": "var(--ts-success-dot)",
          "success-bg": "var(--ts-success-bg)",
          "success-ink": "var(--ts-success-ink)",
          "warning-bg": "var(--ts-warning-bg)",
          "warning-ink": "var(--ts-warning-ink)",
          error: "var(--ts-error)",
          "error-bg": "var(--ts-error-bg)",
        },
      },
    },
  },
  plugins: [],
};

export default config;
