# TextShot — Security & Privacy Audit

**Audit Date:** 2026-12-30  
**Scope:** Tauri v2 capabilities & permissions, IPC surface, CSP, filesystem & temp file handling, shell execution, network traffic, clipboard & OCR text privacy, model downloads, dependency vulnerabilities, and updater integrity.

---

## 1. Security Posture Summary

| Domain | Status | Risk Level | Finding IDs |
|---|---|---|---|
| **Network Privacy / Offline Guarantee** | ❌ **FAIL** | **High (P1)** | `TS-012` — Active outbound HTTPS to Google (`172.217.20.106:443`) on every launch |
| **Temp Screenshot File Handling** | ❌ **FAIL** | **High (P1)** | `TS-013` — Predictable `/tmp/textshot_<pid>.png` TOCTOU/symlink & permission risk |
| **Content Security Policy (CSP)** | ❌ **FAIL** | **Medium (P2)** | `TS-020` — No CSP configured in `tauri.conf.json` |
| **npm Dependency Advisories** | ❌ **FAIL** | **Medium–High (P2)** | `TS-021` — 10 known vulns (1 critical, 5 high, 4 moderate) |
| **Tauri Capabilities & IPC Surface** | ✅ **GOOD** | Low | Minimal permissions (`core:default`, `clipboard-manager:default`), 2 IPC commands |
| **Shell Command Execution** | ⚠️ **MODERATE** | Low–Medium | Uses `Command::new(tool).arg(...)` (no shell injection), but resolves tools via unvalidated `$PATH` |
| **Sensitive Text Logging** | ✅ **GOOD** | Low | Logs only character count & lang (`text.len()`), never logs raw extracted text |
| **Temporary Screenshot Retention** | ⚠️ **MODERATE** | Low–Medium | Portal files deleted after read, but CLI fallback lacks RAII drop cleanup on panic/crash |
| **Clipboard Privacy** | ⚠️ **MODERATE** | Low | No option to auto-clear clipboard or mask notification previews for passwords/secrets |
| **Update & Model Download Integrity** | ⚠️ **NOT IMPLEMENTED** | Medium (Future) | No updater signing or SHA-256 verification for downloadable OCR models yet |

---

## 2. Detailed Security & Privacy Findings

### 2.1 Silent Outbound Network Request on Launch (`TS-012` — P1)
- **Verified Live Evidence:** `ss -tunap` during production execution captured:
  ```text
  tcp ESTAB 0 0 192.168.1.145:57494 172.217.20.106:443 users:(("WebKitNetworkPr",pid=40624,fd=25))
  ```
- **Cause:** `src/index.css:1` executes `@import url("https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap");`.
- **Impact:** Leaks user IP address, launch timestamps, and WebKit user-agent to Google on every startup; breaks offline environments and contradicts a privacy-focused local OCR app.
- **Remediation:** Bundle `@fontsource/inter` (or use system UI fonts) locally and enforce an offline CSP.

### 2.2 Predictable `/tmp/textshot_<pid>.png` Temp File Vulnerability (`TS-013` — P1)
- **Location:** `src-tauri/src/infrastructure/capture/screenshots_provider.rs:16-48`.
- **Flaw:** Constructs `/tmp/textshot_<pid>.png` in world-writable `/tmp`, passes it to `gnome-screenshot`/`mate-screenshot`/`xfce4-screenshooter`, reads it, and removes it without RAII.
- **Risks:**
  1. **Symlink / Pre-creation Attack:** On shared Linux hosts, an unprivileged local attacker can pre-create `/tmp/textshot_<pid>.png` or race creation to read or hijack screenshots (which often contain passwords, API keys, bank details, or private chats).
  2. **Permissive Umask:** Default `0644` permissions make captured screenshots world-readable while on disk.
  3. **Crash/Panic Retention:** If `std::fs::read` or a panic occurs before `remove_file`, the user's screenshot remains in `/tmp`.
  4. **Concurrent Overwrite:** Two simultaneous captures overwrite the same file.
- **Remediation:** Create screenshots exclusively inside `$XDG_RUNTIME_DIR/textshot/` (mode `0700`, tmpfs RAM-backed on systemd Linux — never even hits persistent SSD!) using `tempfile::Builder` with randomized filenames (`0600`) and RAII `Drop` deletion, plus zeroing sensitive image buffers if desired.

### 2.3 Missing Content Security Policy (`TS-020` — P2)
- **Location:** `src-tauri/tauri.conf.json` has no `app.security.csp` entry.
- **Remediation:** Configure a strict, offline-only CSP:
  ```json
  "security": {
    "csp": "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self'; connect-src ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"
  }
  ```

### 2.4 Tauri Capabilities & IPC Exposure Review
- **File:** `src-tauri/capabilities/default.json`
  ```json
  { "windows": ["main"], "permissions": ["core:default", "clipboard-manager:default"] }
  ```
- **Assessment:** Appropriately scoped to `"main"` window only. No `fs`, `shell`, or `http` plugin permissions are exposed to the frontend.
- **Hardening Recommendation:**
  - Validate `language` parameter in Rust against an allowlist regex `^[a-zA-Z0-9_+-]{2,64}$` before passing to Tesseract (defense-in-depth against path traversal or flag injection via `lang` strings).
  - Do NOT grant `shell:allow-execute` to the frontend when adding global shortcuts or autostart — keep all OS calls strictly inside validated Rust commands.

### 2.5 Subprocess Execution Review (`screenshots_provider.rs:28-33`)
- Uses `std::process::Command::new(tool).arg(args[0]).arg(&file_flag)` — **not vulnerable to shell metacharacter injection** (does not invoke `sh -c`).
- **Minor hardening:** Resolve absolute paths in standard system dirs (`/usr/bin`, `/bin`) or check binary ownership to reduce `$PATH` hijacking risk; enforce a process timeout so a hung screenshot binary cannot wedge capture permanently.

### 2.6 Dependency Vulnerability Audit (`TS-021` — P2)
- **npm (`npm audit`):** 10 vulnerabilities (1 critical, 5 high, 4 moderate):
  - `zod < 4.6.6` (**High**, `GHSA-mrhx-c7xc-m3w5` — unused dependency!)
  - `browserslist <= 4.28.6` (**High**, OOM / prototype write)
  - `postcss <= 8.5.22` (**High**, sourceMappingURL path traversal)
  - `nanoid <= 3.3.17` (**High**, infinite loop)
  - `source-map-js 1.0.0–1.2.1` (**High**, DoS)
  - `esbuild <= 0.24.2` via `vite 5.4.21` (**Moderate**, dev server cross-origin read)
  - `postcss-selector-parser`, `semver`, `baseline-browser-mapping` (**Moderate**)
- **Rust (`Cargo.lock`, 540 crates):** `cargo-audit` is not installed locally; manual inspection of key crates (`tauri 2.11.2`, `tokio 1.52.3`, `ashpd 0.10.3`, `zbus 5.16.0`, `arboard 3.6.1`, `leptess 0.14.0`) shows modern versions, though `leptess` wraps native C++ `libtesseract`/`libleptonica` (image parser attack surface — keep OS packages patched and reject oversized/malformed image buffers > 50 MB). Add `cargo-audit` and `cargo-deny` to CI.

### 2.7 Privacy Guardrails for OCR Content, Notifications, History & Model Downloads
1. **Extracted Text Logging:** Confirmed `capture.rs:33` logs ONLY `text.len()` and `lang` — good practice! Enforce a rule in code review & lints: **never log OCR text, clipboard contents, or screenshot paths containing user data**.
2. **Notifications Privacy:** When implementing desktop notifications (`TS-023`), default to non-sensitive summaries (`"Copied 84 characters to clipboard"`) rather than displaying extracted text on lock screens/shared screens (offer an opt-in toggle for text preview).
3. **Optional Local History (Future):** Must be **opt-in** (disabled by default), stored with `0600` permissions, support auto-expiry (e.g. 24h/7d) and one-click "Clear All History" + "Incognito/Pause History" mode.
4. **OCR Model Downloads (Future):** Must be explicit user-initiated actions over HTTPS with **hardcoded SHA-256 checksum verification** against pinned release URLs before activating any `.traineddata` or `.onnx` file.
5. **Updater Integrity (Future):** Use `tauri-plugin-updater` with Ed25519 minisign signature verification over HTTPS only.
6. **Crash Reports:** Never enable silent telemetry or crash uploads; if crash reporting is ever added, strip memory dumps and require explicit per-report user review.
