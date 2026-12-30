# TextShot — CI/CD & Release Readiness Assessment

**Audit Date:** 2026-12-30  
**Release Verdict:** **NO-GO**

---

## 1. Current Release Readiness Scorecard

| Gate | Status | Verified Evidence |
|---|---|---|
| Core Capture & UI Responsiveness | ❌ **FAIL** | Sync `capture_screen` freezes UI (`TS-002`); Portal cancel double-dialog (`TS-005`); Tray disconnected (`TS-003`). |
| Global Shortcuts & Background Mode | ❌ **FAIL** | No global shortcuts (`TS-001`); Custom shortcuts broken (`TS-004`); Window Close exits app (`TS-007`). |
| OCR Accuracy Quality Bar (`CER < 3%`) | ❌ **FAIL** | Baseline CER is **8.24%** (76.78% on tables, 33.54% on colored banners, 24.51% on mixed Arabic/English). |
| Privacy & Security Hygiene | ❌ **FAIL** | Google Fonts outbound HTTPS (`TS-012`); `/tmp` race (`TS-013`); No CSP (`TS-020`); 10 npm advisories (`TS-021`). |
| Automated Tests & Linting | ❌ **FAIL** | 0 Rust tests, 0 JS tests, `npm run lint` exits with code 2 (`TS-017`). |
| Packaging & Metadata Hygiene | ❌ **FAIL** | Version mismatch across 5 files (`0.1.0`/`0.1.1`/`0.1.2`/`0.1.3`); `.deb` `Description: (none)` & invalid `Maintainer` (`TS-026`). |
| Build Cache & Git Hygiene | ⚠️ **WARN** | `.gitignore` properly excludes `node_modules/`, `dist/`, `src-tauri/target/`, but `target/` bloats to 4.2 GB (`TS-019`) and 2 unmerged branches remain (`TS-030`). |
| Cross-Platform Build & Signing | ❌ **FAIL** | Linux-only; zero `.github/workflows/`; no code signing, notarization, or auto-updater. |

---

## 2. Proposed GitHub Actions CI/CD Architecture

Create two workflows in `.github/workflows/`:

### 2.1 `ci.yml` (Runs on every Push & Pull Request)
1. **`frontend-quality` (`ubuntu-latest`):**
   - `npm ci` -> `npm run lint` (ESLint v9 `--max-warnings 0`) -> `npx tsc --noEmit` -> `npm test` (Vitest) -> `npm audit --audit-level=high`.
2. **`rust-quality` (`ubuntu-24.04`):**
   - `cargo fmt --check` -> `cargo clippy --all-targets -- -D warnings` -> `cargo test` -> `cargo audit` (via `rustsec/audit-check`).
   - Uses `Swatinem/rust-cache@v2` (`workspaces: src-tauri`, `cache-on-failure: false`).
3. **`ocr-regression` (`ubuntu-24.04`):**
   - Installs `tesseract-ocr` + `tessdata_best` fixtures (cached) -> runs `cargo test --test ocr_regression` + `tests/ocr-benchmark/run_benchmark.py` -> uploads CER/latency report artifact and **fails PR if mean CER > 2.5% or English CER > 1.0%**.
4. **`cross-platform-build` (Matrix: `ubuntu-24.04`, `windows-latest`, `macos-14` [arm64], `macos-13` [x64]):**
   - Compiles release binary + runs OS unit tests on all 4 runners (after Phase 4 platform adapters land).

### 2.2 `release.yml` (Triggered on `v*.*.*` Semantic Version Tags)
1. **Version Consistency Gate:** Fails immediately if `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and the Git tag do not match identically!
2. **Signed Multi-OS Builds (via `tauri-apps/tauri-action`):**
   - **Linux (`ubuntu-24.04`):** `.deb`, `.rpm`, `.AppImage` + `sha256sums.txt` + `lintian` check.
   - **Windows (`windows-latest`):** `.msi` (WiX) + `.exe` (NSIS), signed via Azure Trusted Signing / Authenticode (`TAURI_SIGNING_PRIVATE_KEY` for updater).
   - **macOS (`macos-14` Universal or arm64 + x64):** `.dmg` + `.app.tar.gz`, signed with `Developer ID Application` cert and notarized via `APPLE_ID` / `APPLE_API_KEY` + `notarytool` + stapled.
3. **Updater Manifest (`latest.json`):** Auto-generated with Ed25519 minisign signatures for `tauri-plugin-updater` (with explicit user opt-in / "Check for updates" — never silent unsolicited downloads if user enables strict offline mode).
4. **Automated Release Notes:** Generated from Conventional Commits (`git-cliff` or GitHub Release Drafter) grouped by Fixes, Accuracy Improvements, Security, and Breaking Changes.

---

## 3. Version Control & Hygiene Verification

- **Verified `.gitignore`:** Properly excludes `node_modules/`, `dist/`, `src-tauri/target/`, `.env*`, `.vscode/`, `.idea/`, `*.log`.
- **Minor repo hygiene items to fix:**
  - `dist/` existed locally on disk (untracked/ignored) — fine, keep excluded from Git.
  - `src-tauri/gen/schemas/` IS tracked in Git (standard for Tauri v2, ensure regenerated cleanly when permissions change).
  - Resolve/prune stale branches `fix/confidence-score` and `fix/error-handling` after incorporating error-handling improvements in Phase 1.
  - Add `scripts/bump-version.mjs` to update `package.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, and `src-tauri/tauri.conf.json` atomically.

---

## 4. Mandatory GO / NO-GO Release Criteria

### To Reach **GO for v0.2.0 (Linux Beta)**
- [ ] All Linux P0 bugs closed (`TS-002`, `TS-003`, `TS-004`, `TS-005`).
- [ ] Window close hides to tray (`TS-007`), settings persist (`TS-008`), fake toggle fixed or removed (`TS-009`).
- [ ] Zero outbound network traffic (`TS-012`), strict CSP (`TS-020`), secure temp files (`TS-013`), `npm audit` clean (`TS-021`).
- [ ] `npm run lint`, `cargo clippy -- -D warnings`, and baseline unit tests green in GitHub Actions.
- [ ] All manifest versions synced and `.deb` metadata valid (`TS-026`).

### To Reach **GO for v1.0.0 (Commercial Cross-Platform Release)**
- [ ] Global shortcuts verified live (unfocused/minimized) on GNOME 46 Wayland, GNOME 48+ / KDE Wayland, X11, Windows 10/11, and macOS (`TS-001`).
- [ ] Background idle RAM ≤ 35 MB when hidden to tray (`TS-018`).
- [ ] OCR benchmark suite passes with Mean CER ≤ 2.5%, English CER ≤ 1.0%, Mean Latency ≤ 250 ms (`TS-010`, `TS-011`).
- [ ] Windows and macOS pass all 4 cross-platform graduation gates (compile, signed/notarized package, smoke install, real hardware manual QA).
- [ ] Automated test coverage ≥ 75% on core Rust & React logic with CI OCR regression gate active.
