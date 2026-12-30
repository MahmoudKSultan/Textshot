# TextShot

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-purple)](https://v2.tauri.app)
[![Offline OCR](https://img.shields.io/badge/OCR-100%25%20Offline-green)](#ocr-engine--accuracy)

> Capture any screen region → extract text locally via offline OCR → copy to clipboard instantly.

TextShot is a fast, privacy-first desktop OCR utility built with **Tauri v2**, **Rust**, **React**, and **TypeScript**. It runs silently in the background tray, extracts English, Arabic, mixed bidirectional text, programming code (preserving indentation), and tables 100% offline, and copies results straight to your clipboard.

<img src="src-tauri/icons/128x128.png" width="128" height="128" alt="TextShot Icon">

---

## Key Features

- **Frictionless Background Workflow** — Runs quietly in the system tray (closing the window hides to tray and releases WebView memory). Trigger capture from any app, get a privacy-safe desktop notification, and paste immediately without opening TextShot.
- **3-Tier Global Keyboard Shortcuts** — Works across Linux Wayland & X11, Windows, and macOS with zero root privileges:
  - **GNOME 48+ / KDE Plasma / Hyprland:** Native XDG `GlobalShortcuts` Portal (`ashpd`).
  - **Ubuntu 24.04 / GNOME 40–47 Wayland:** Official opt-in GNOME Custom Keybinding (`gsettings`) + single-instance CLI (`textshot --capture`).
  - **Linux X11 / Windows / macOS:** Native OS global hotkeys (`tauri-plugin-global-shortcut`).
  - **Sway / i3 / Niri:** One-line compositor binding (`textshot --capture`).
- **High-Accuracy Offline OCR** — Pure-Rust image preprocessing (auto dark-mode inversion, autocontrast, adaptive 2–3× Lanczos upscaling, 300 DPI metadata, smart PSM selection), warm cached Tesseract worker, TSV bounding-box indentation reconstruction, and optional SHA-256-verified `tessdata_best` model downloads.
- **Extraction Modes** — `Auto`, `Code` (preserves indentation & symbols without hallucinated autocorrection), `Single Line` (joins soft wraps), `Table` (preserves columns), and `Prose`.
- **Multiple Capture Sources** — Screen region capture, **Clipboard Image OCR** (`Ctrl+V` or Tray), and **Drag-and-Drop / Open Image File**.
- **First-Class Arabic & RTL Support** — Editable `dir="auto"` bidirectional output, stray BiDi control-character cleanup, and dedicated Arabic `tessdata_best` support.
- **100% Offline & Privacy-Focused** — Zero external network calls (local bundled fonts, strict offline CSP), private `0600`/`0700` temp & config files, opt-in local OCR history (disabled by default), and privacy-masked notifications.
- **System-Adaptive Dark & Light Themes** — Follows OS appearance automatically or manually in Settings.

---

## Default Keyboard Shortcuts

| Shortcut (Linux / Win) | Shortcut (macOS) | Scope | Action |
|---|---|---|---|
| `Ctrl+Shift+2` | `Cmd+Shift+2` | Global | Capture Screen Text |
| `Ctrl+Shift+3` | `Cmd+Shift+3` | Global | Capture Code (Preserve Indentation) |
| `Ctrl+Shift+4` | `Cmd+Shift+4` | In-App | OCR Image in Clipboard |
| `Ctrl+,` | `Cmd+,` | In-App | Toggle Settings |
| `Ctrl+V` | `Cmd+V` | In-App | Paste & OCR Clipboard Image |

All shortcuts are customizable in **Settings → Shortcuts**.

---

## CLI Triggers (Single-Instance IPC)

When TextShot is already running in the tray, invoking any CLI flag signals the background daemon in `< 70 ms` without opening a window:

```bash
textshot --capture            # Interactive region OCR -> clipboard
textshot --capture-code       # Code mode (preserves indentation)
textshot --capture-clipboard  # OCR image currently in clipboard
textshot --hidden             # Launch silently in tray (used by autostart)
textshot --show               # Bring main window to front
```

---

## OCR Engine & Accuracy

TextShot uses a pluggable `OcrEngine` architecture:
- **Linux (Default):** Upgraded Tesseract 5 with pure-Rust preprocessing + warm worker + optional SHA-256-verified `tessdata_best` models.
- **Windows 10/11 (Platform Adapter):** Native `Windows.Media.Ocr` (with optional Tesseract fallback).
- **macOS 12.3+ (Platform Adapter):** Native Apple Vision (`VNRecognizeTextRequest`, language correction disabled to protect code/URLs/credentials).

*(Platform verification status: Linux x86_64 is compiled, `.deb`-packaged, and runtime-verified; Windows and macOS adapters are implemented and wired into GitHub Actions CI pending hosted runner / native hardware verification.)*

---

## Development & Testing

### Prerequisites (Ubuntu 24.04 / Debian)

```bash
sudo apt install \
  libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev patchelf \
  libclang-dev libleptonica-dev libtesseract-dev \
  tesseract-ocr tesseract-ocr-eng tesseract-ocr-ara
```

### Build & Run

```bash
npm install
npm run tauri dev          # Development mode
npx tauri build            # Production packages (.deb, .rpm, .AppImage / .msi / .dmg)
```

### Automated Quality Gates & Benchmarks

```bash
npm run lint               # ESLint v9 (zero warnings)
npm run typecheck          # TypeScript strict check
npm test                   # Vitest + React Testing Library suite
node scripts/bump-version.mjs --check

cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --all-targets   # Unit tests + security/persistence IT + 30-fixture OCR regression
cargo run --release --example ocr_bench   # Production Rust OCR benchmark
```

---

## License

MIT — see [LICENSE](LICENSE).
