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
        success: { DEFAULT: "#16a34a" },
        warning: { DEFAULT: "#d97706" },
        error: { DEFAULT: "#dc2626" },
      },
    },
  },
  plugins: [],
};

export default config;
