# TextShot — UI/UX & Accessibility Review

**Evaluation Lens:** Commercial-quality desktop productivity utility (comparable to TextSniper, Shottr, PowerToys Text Extractor, Raycast/CleanShot X).  
**Visual Evidence Reviewed:** Live isolated production screenshots [`01_main_window.png`](./evidence/01_main_window.png) through [`08b_after_restart_shortcuts.png`](./evidence/08b_after_restart_shortcuts.png).

---

## 1. Strengths of the Current UI

- **Clean, calm aesthetic:** Warm `stone` palette (`bg-stone-50`, `text-stone-900`, crisp card border) avoids visual clutter and feels modern.
- **Clear single primary action:** High-contrast full-width `Capture Screen & OCR` CTA button immediately communicates purpose.
- **Helpful conceptual documentation:** `HelpPanel` explains confidence scores and troubleshooting in plain language (even though some details are now stale).

---

## 2. Critical UX & Ergonomic Defects (Observed Live)

| Area | Finding | Evidence | Impact |
|---|---|---|---|
| **Main-Thread Freeze During Capture** | Clicking Capture freezes the window before the `"Processing OCR..."` spinner can paint. | `07_capture_state.png` (`TS-002`) | App feels hung/broken on every capture. |
| **Zero Shortcut Discoverability** | Neither the empty state nor the primary Capture button shows the keyboard shortcut (`Ctrl+Shift+2` / `Ctrl+Enter`). | `01_main_window.png` | Power users miss the fastest workflow. |
| **Missing Status Visibility** | No indicator for Global Shortcut status (`Active` / `Needs Setup`), active OCR language, or clipboard sync state — directly contradicting `docs/architecture.md` UX Rule 2. | `01_main_window.png` | Users don't know if global hotkeys or clipboard copy worked. |
| **No Copy / Clear / Edit Controls** | Output panel is a read-only `<pre>` with no Copy button (blocking Auto-copy OFF workflows!), no Clear button, and no quick inline editing before pasting. | `TextPreview.tsx` (`TS-023`) | Forces manual select-all + `Ctrl+C`. |
| **Silent Empty-Text State** | When OCR finds 0 characters, `TextPreview` reverts to `"Captured text will appear here"` with no feedback. | `TextPreview.tsx:20-39` (`TS-016`) | User thinks capture failed silently. |
| **Popover Overlaps Primary CTA** | Both Help (`02_help_panel.png`) and Settings (`03_settings_general.png`) drop down over the Capture button and require narrow scrolling inside a 320px box. | `02_help_panel.png`, `03_settings_general.png` (`TS-028`) | Feels cramped; obscures main action. |
| **Undersized Icon Hit Targets** | `?` (`17×17 px`) and `⚙` (`15×15 px`) have zero button padding. | `01_main_window.png` pixel audit (`TS-028`) | Fails desktop ergonomics & WCAG 2.2 Target Size (≥ 24×24 px; ideal 32×32 px). |
| **Fake / Broken Settings Controls** | `Save screenshot to Pictures` does nothing (`TS-009`); all 3 General toggles reset on restart (`TS-008`); custom Shortcuts do nothing (`TS-004`). | `04_settings_toggled.png` vs `08_after_restart_settings.png` | Erodes user trust immediately. |
| **Shortcut Recorder Bugs** | Pressing `Escape` while recording binds `"Escape"` AND closes Settings; pressing `Ctrl+Enter` triggers live capture; orange browser focus ring clashes with design system. | `06_shortcut_recorded.png`, `SettingsPanel.tsx:64-73` | Frustrating shortcut customization. |
| **Broken Arabic / RTL Display** | `<pre className="font-mono">` has no `dir="auto"`, causing Arabic and mixed RTL/LTR results to render left-aligned in poorly shaped monospace. | `TextPreview.tsx:29-31` (`TS-024`) | Poor experience for Arabic users. |
| **No Dark Theme** | `tailwind.config.ts` defines `surface.dark: "#1c1917"`, yet app is hardcoded light-only (`bg-stone-50`). | `01_main_window.png`, `index.css` | Blinding on dark-mode desktops (Ubuntu Dark / macOS Dark / Win11 Dark). |
| **No First-Run / Permission Onboarding** | Zero guidance for GNOME Wayland global shortcut setup, missing AppIndicator tray extension, macOS Screen Recording permission, or missing Tesseract packs. | Entire UI | High first-run drop-off. |
| **System Tray UX Gaps** | Tray menu has only 3 static items (`Take Screenshot`, `Show Window`, `Quit`); no recent capture re-copy, no language quick-switch, no mode switch (Code / Single-Line), no visual copy notification. | D-Bus tray layout (`MT-14`) | Misses the core "never open main window" desktop utility experience. |

---

## 3. Recommended Commercial UX Redesign (Lightweight & Focused)

1. **Silent-First Background Mode (Default):**
   - App starts quietly in the system tray (after a 1-step first-run onboarding card verifying Global Shortcut + Permissions).
   - Pressing global shortcut -> crosshair selection -> instant OCR -> auto-copy -> subtle native desktop notification (`"Copied 142 chars • 98%"`, optional sound). Main window **never pops up** unless requested.
2. **Upgraded Main Window (`640×520`, Dark + Light OS-adaptive):**
   - **Header bar:** App title + active **Language pill** (`EN` / `AR` / `EN+AR`) + **Mode pill** (`Auto` / `Code` / `Single Line`) + 32×32 px `?` & `⚙` buttons.
   - **Output toolbar:** Confidence badge (color-coded green/amber/red), character/word count, **Copy** button (with green `"Copied!"` check state), **Clear**, and **Drop/Paste Image** hint in empty state.
   - **Editable RTL-aware Output:** `<textarea dir="auto">` (sans-serif for prose, monospace in Code mode) so users can tweak 1 typo and copy immediately.
   - **Footer status strip:** `Global Shortcut: Ctrl+Shift+2 (Active)` | `Clipboard: Synced` | primary **Capture Screen & OCR** button showing the active shortcut `<kbd>` badge.
3. **Structured Settings Drawer/View (Replace Cramped Popover):**
   - **General:** Launch at startup, Start minimized to tray, Close button hides to tray, Theme (`System` / `Light` / `Dark`), Auto-copy, Desktop notification toggle (with privacy mask option), Save screenshot to folder.
   - **OCR:** Engine selector (Native OS / Tesseract Best), Active Languages multi-select (with installed status + verified download), Default mode (Auto / Code / Single-Line / Table).
   - **Shortcuts:** Live global shortcut status per compositor (GNOME Portal / GNOME Settings / X11 / Win / macOS), conflict detection, clean modal recorder (`Esc` cancels, `Backspace` clears).
   - **Privacy & History (Optional):** Opt-in local history toggle, retention window, "Clear History Now".
4. **Enriched System Tray Menu:**
   - `Capture Text (Ctrl+Shift+2)`
   - `Capture Code (Preserve Indent)`
   - `OCR from Clipboard Image`
   - `Language ▸` (`English`, `Arabic`, `English + Arabic`, ...)
   - `Recent Captures ▸` (if history enabled — click to re-copy!)
   - `Show Window` / `Settings...` / `Quit`
