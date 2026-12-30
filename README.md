# TextShot

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/MahmoudKSultan/textshot)](https://github.com/MahmoudKSultan/textshot/releases/latest)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-purple)](https://v2.tauri.app)
[![Offline OCR](https://img.shields.io/badge/OCR-100%25%20Offline-green)](#ocr-engine--accuracy)

> Capture any screen region → extract text locally via offline OCR → copy to clipboard instantly.

TextShot is a fast, privacy-first desktop OCR utility built with **Tauri v2**, **Rust**, **React**, and **TypeScript**. It runs silently in the background system tray, extracts English, Arabic RTL, mixed bidirectional text, programming code (preserving indentation), and tables 100% offline, and copies results straight to your clipboard.

<img src="public/favicon.svg" width="96" height="96" alt="TextShot Icon">

---

## Download & Install

Download the latest **`v0.2.1`** installer directly for your platform, or browse **[All GitHub Releases](https://github.com/MahmoudKSultan/Textshot/releases/latest)**:

| Platform | Package | Direct Download (`v0.2.1`) |
|---|---|---|
| **Ubuntu / Debian (x64)** | `.deb` *(Recommended)* | [`textshot_0.2.1_amd64.deb`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_amd64.deb) |
| **Fedora / RHEL / openSUSE (x64)** | `.rpm` | [`textshot-0.2.1-1.x86_64.rpm`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot-0.2.1-1.x86_64.rpm) |
| **Any Linux Distro (x64)** | `.AppImage` | [`textshot_0.2.1_amd64.AppImage`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_amd64.AppImage) |
| **Windows 10 / 11 (x64)** | `.exe` *(Recommended)* | [`textshot_0.2.1_x64-setup.exe`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_x64-setup.exe) |
| **Windows 10 / 11 (x64)** | `.msi` | [`textshot_0.2.1_x64_en-US.msi`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_x64_en-US.msi) |
| **macOS (Apple Silicon)** | `.dmg` | Build from source below *(prebuilt `.dmg` coming in next release)* |

### Linux

#### Ubuntu / Debian (`.deb`) — Recommended
1. Download [`textshot_0.2.1_amd64.deb`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_amd64.deb).
2. Install it (this also installs `tesseract-ocr` and English OCR automatically):
   ```bash
   sudo apt install ./textshot_0.2.1_amd64.deb
   ```
3. *(Optional)* Add Arabic or extra OCR language packs, or download high-accuracy `tessdata_best` models right inside **Settings → OCR & Models**:
   ```bash
   sudo apt install tesseract-ocr-ara   # Optional system Arabic pack
   ```
4. Launch **TextShot** from your app menu. On Ubuntu 24.04 / GNOME Wayland, click **Enable** on the top banner (or in **Settings → Shortcuts**) to register `Ctrl+Alt+S` globally (no root required).

#### Fedora / RHEL / openSUSE (`.rpm`)
1. Download [`textshot-0.2.1-1.x86_64.rpm`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot-0.2.1-1.x86_64.rpm).
2. Install it:
   ```bash
   sudo dnf install ./textshot-0.2.1-1.x86_64.rpm
   ```

#### Any Linux Distro (`.AppImage`)
1. Download [`textshot_0.2.1_amd64.AppImage`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_amd64.AppImage).
2. Ensure `tesseract-ocr` and `tesseract-ocr-eng` are installed via your distro's package manager.
3. Make it executable and run:
   ```bash
   chmod +x textshot_0.2.1_amd64.AppImage
   ./textshot_0.2.1_amd64.AppImage
   ```

### Windows 10 / 11

1. Download [`textshot_0.2.1_x64-setup.exe`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_x64-setup.exe) (recommended) or [`textshot_0.2.1_x64_en-US.msi`](https://github.com/MahmoudKSultan/Textshot/releases/download/v0.2.1/textshot_0.2.1_x64_en-US.msi).
2. Run the installer. *(Because community builds are currently unsigned, Windows SmartScreen may show a warning — click **More info → Run anyway**.)*
3. TextShot uses Windows' built-in `Windows.Media.Ocr` engine offline — no extra OCR dependencies required.

### macOS (Apple Silicon)

1. Once a `.dmg` is published (or after building locally with `npx tauri build --bundles dmg`), drag **TextShot** into **Applications**.
2. On first launch (unsigned build), right-click **TextShot → Open**, then grant **Screen Recording** permission in **System Settings → Privacy & Security → Screen Recording** when prompted. TextShot uses Apple's native Vision Framework offline.

---

## Key Features

- **Frictionless Background Workflow** — Runs quietly in the system tray (closing the window releases WebView memory while preserving state). Press `Ctrl+Alt+S` from any app, drag over text, get an instant clickable desktop notification showing accuracy %, and paste immediately — or toggle **Open app window after background capture** in Settings.
- **3-Tier Global Keyboard Shortcuts (Zero Root)** — Works across Linux Wayland & X11, Windows, and macOS:
  - **GNOME 48+ / KDE Plasma / Hyprland:** Native XDG `GlobalShortcuts` Portal (`ashpd`).
  - **Ubuntu 24.04 / GNOME 40–47 Wayland:** Official opt-in GNOME Custom Keybinding (`gsettings`) + single-instance CLI (`textshot --capture`) + instant 1-step crosshair capture.
  - **Linux X11 / Windows / macOS:** Native OS global hotkeys (`tauri-plugin-global-shortcut`).
  - **Sway / i3 / Niri:** One-line compositor binding (`textshot --capture`).
- **High-Accuracy Offline OCR** — Pure-Rust preprocessing (auto dark-mode inversion, autocontrast, adaptive 2–3× Lanczos upscaling, 300 DPI metadata, smart PSM selection), warm cached Tesseract worker, TSV bounding-box indentation reconstruction, and optional SHA-256-verified `tessdata_best` model downloads.
- **5 Extraction Modes** — `Auto`, `Prose`, `Code` (preserves indentation & symbols without hallucinated autocorrection), `Single-Line` (joins soft wraps), and `Table` (preserves columns).
- **Multiple Capture Sources** — Screen region capture (`Ctrl+Alt+S`), **Clipboard Image OCR** (`Ctrl+V` with native Wayland GTK3 image reading), and **Drag-and-Drop / Open Image File**.
- **First-Class Arabic & RTL Support** — Editable `dir="auto"` bidirectional output, stray BiDi control-character cleanup, and dedicated Arabic `tessdata_best` support.
- **Clean Light & Dark Desktop UI** — Minimal distraction-free workspace, grouped Settings, searchable Local OCR History cards (opt-in, disabled by default), and system-adaptive Light/Dark themes.
- **100% Offline & Privacy-Focused** — Zero external network calls (local bundled Inter font, strict offline CSP), private `0600`/`0700` temp & config files, and privacy-safe notifications by default.

---

## Default Keyboard Shortcuts

| Shortcut (Linux / Win) | Shortcut (macOS) | Scope | Action |
|---|---|---|---|
| `Ctrl+Alt+S` | `Cmd+Shift+2` | Global | Capture Screen Text |
| `Ctrl+Alt+C` | `Cmd+Shift+3` | Global | Capture Code (Preserve Indentation) |
| `Ctrl+Alt+V` | `Cmd+Shift+4` | In-App | OCR Image in Clipboard |
| `Ctrl+V` | `Cmd+V` | In-App | Paste & OCR Clipboard Image |
| `Ctrl+,` | `Cmd+,` | In-App | Toggle Settings |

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

## OCR Engine & Platform Support

TextShot uses a pluggable `OcrEngine` architecture:
- **Linux (Default):** Upgraded Tesseract 5 with pure-Rust preprocessing + warm worker + optional SHA-256-verified `tessdata_best` models.
- **Windows 10/11 (Platform Adapter):** Native `Windows.Media.Ocr` (with optional Tesseract fallback).
- **macOS 12.3+ (Platform Adapter):** Native Apple Vision (`VNRecognizeTextRequest`, language correction disabled to protect code/URLs/credentials).

| Platform | Compile & Tests | Packaging | Runtime Verification |
|---|---|---|---|
| **Linux (Ubuntu 24.04 Wayland/X11)** | Verified (GitHub Actions `ubuntu-24.04`) | `.deb`, `.rpm`, `.AppImage` | Live desktop verified |
| **Windows 10/11 (x64)** | Verified (GitHub Actions `windows-latest`) | `.msi`, `.exe` (NSIS) | Pending native hardware test |
| **macOS (Apple Silicon)** | Verified (GitHub Actions `macos-latest`) | `.dmg` | Pending native hardware test |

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
