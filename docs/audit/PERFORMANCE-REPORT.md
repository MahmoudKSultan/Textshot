# TextShot — Performance, Resource & Build-Cache Report

**Measurement Date:** 2026-12-30  
**Hardware:** 20-thread x86_64 CPU (AVX2/FMA), 15 GiB RAM, NVMe SSD (`/dev/nvme0n1p8`, 77 GB partition), Ubuntu 24.04.3 LTS, GNOME 46 Wayland.

---

## 1. Empirical Runtime Benchmarks

| Metric | Measured Baseline (v0.1.3) | Target (Commercial Quality) | Status |
|---|---:|---:|---|
| **Cold Startup (Native Window Ready, Wayland)** | `258.9 ms` | `< 300 ms` | ✅ Meets target |
| **Warm Startup (3-run Median, Wayland)** | `163.4 ms` (`163.1 / 172.9 / 163.4 ms`) | `< 200 ms` | ✅ Meets target |
| **Idle CPU Usage (5s Settled, All Processes)** | `0.20%` | `< 0.5%` | ✅ Meets target |
| **Idle RAM (Wayland, Window Open, 3-run Mean)** | `392.9 MB` RSS | `< 150 MB` (open) | ⚠️ High (WebKitGTK) |
| **Idle RAM (X11 Production Launch)** | `411.1 MB` RSS | `< 150 MB` (open) | ⚠️ High (WebKitGTK) |
| **Idle RAM (Hidden in Background Tray)** | `~393 MB` (cannot hide; Close quits!) | **`< 35 MB`** (destroy WebView on hide) | ❌ **Fails** (`TS-018`) |
| **OCR Latency — Mean (20-fixture suite, current quad)** | `437.7 ms` | `< 250 ms` | ❌ Slow (`TS-010`) |
| **OCR Latency — Worst Case (Dark Terminal/Code)** | `1,005.1 ms` | `< 400 ms` | ❌ Very slow (`TS-010`) |
| **OCR Latency — 10× Repeated (Current Quad, 1 card)** | `243.2 ms` mean (`231–264 ms`) | `< 160 ms` | ⚠️ Suboptimal |
| **OCR Latency — 10× Repeated (Targeted `eng` PSM 6)** | `153.4 ms` mean (`141–163 ms`) | `< 160 ms` | ✅ Meets target |
| **OCR Latency — Mean (Preproc v2 + `tessdata_best`)** | `267.2 ms` (1.64× faster & 4.6× more accurate!) | `< 250 ms` (with cached `LepTess`) | ✅ Near target |
| **OCR Peak RAM (Tesseract Quad vs Single Best)** | `69.5 MB` (quad) / `59.5 MB` (`eng` best) | `< 80 MB` | ✅ Meets target |
| **Shortcut-to-Selection Latency (Global)** | **N/A (Broken — `TS-001`)** | `< 80 ms` | ❌ Broken |
| **End-to-End Capture-to-Clipboard (Post-Selection)** | `~450–1,050 ms` (portal read + quad OCR + clipboard) | `< 300 ms` | ❌ Slow |

### Breakdown of Idle RAM (`411.1 MB` Production X11 / `392.9 MB` Wayland)
| Process | Measured RSS (Wayland) | Measured RSS (X11) | Role |
|---|---:|---:|---|
| `textshot` (Rust + GTK3 + libtesseract) | `158.3 MB` | `155.5 MB` | Tauri host + WebKitGTK host |
| `WebKitWebProcess` | `160.4 MB` | `194.3 MB` | JS/DOM renderer |
| `WebKitNetworkProcess` | `53.7 MB` | `61.3 MB` | Network stack (including Google Fonts!) |
| **Total** | **`372.4–393.1 MB`** | **`411.1 MB`** | |

**Key Memory Optimization Insight:** Because TextShot is a background tray utility used 95% of the time via global shortcut without ever viewing the main window, **destroying the `main` WebView window when closed to tray** (keeping only the Tauri Rust app + tray icon + global shortcut listener alive) frees both `WebKitWebProcess` (~194 MB) and `WebKitNetworkProcess` (~61 MB) plus GTK WebView surfaces (~120 MB), dropping background RAM from **~395 MB to ~20–30 MB (> 92% reduction)**! Re-opening the window lazily takes ~170–220 ms.

---

## 2. Binary, Package & Frontend Bundle Sizes

| Artifact | Measured Size | Assessment |
|---|---:|---|
| Stripped Release Binary (`textshot`, LTO + `strip = true`) | `7.8 MB` | ✅ Lean |
| Debian Package (`textshot_0.1.3_amd64.deb`) | `3.2 MB` (`Installed-Size: 7,978 KB`) | ✅ Lean |
| Frontend `dist/` Total | `176.2 KB` (`index.js` 159.7 KB / 50.6 KB gzip; `index.css` 16.0 KB / 3.7 KB gzip) | ✅ Very lean |
| System `tessdata_fast` (4 languages + `osd`) | `19 MB` (`ara` 1.4 MB, `eng` 4.0 MB, `fra` 1.1 MB, `spa` 2.2 MB, `osd` 11 MB) | System package |
| Recommended `tessdata_best` (`eng` + `ara`) | `27 MB` (`eng` 15 MB, `ara` 13 MB) | Downloadable / optional bundle |

---

## 3. Root-Cause Investigation: Historical Excessive Rust Build-Cache Usage (`TS-019`)

**Reproduced Live During This Audit:** Running `cargo test && cargo clippy --all-targets` in `src-tauri/` inflated `src-tauri/target/` to **4.2 GB** and triggered **`No space left on device (os error 28)`** on the 77 GB root partition!

### Measured Disk Breakdown of `src-tauri/target/`
| Directory | Measured Size | Root Cause |
|---|---:|---|
| `target/debug/deps` | **`3.5 GB`** | Full DWARF debug symbols (`debug = 2`) for **540 transitive crates** (`webkit2gtk`, `gtk`, `tauri`, `zbus`, `ashpd`, `tokio`, etc.) + duplicated `.rmeta` artifacts between `cargo test` and `cargo clippy` |
| `target/debug/build` | **`504 MB`** | `leptess` -> `tesseract-sys` + `leptonica-sys` invoke `bindgen` (`clang-sys`) at build time |
| `target/debug/incremental` | **`238 MB`** | Unbounded incremental compilation cache |
| `target/release` (measured separately in tmpfs) | **`1.6 GB`** | Release LTO artifacts |
| **Combined `debug` + `release`** | **`~5.8 GB`** | Exhausts typical developer laptops if both profiles exist! |
| `node_modules/` | `~125 MB` | Includes unused `zod`, `zustand` |
| `~/.cargo` (host cache) | `424 MB` | Registry sources + index |

### Concrete Fixes to Reduce `target/` by ~65%
1. **Remove unnecessary mobile crate types in `src-tauri/Cargo.toml:10`:**
   Change `crate-type = ["lib", "cdylib", "staticlib"]` -> `crate-type = ["lib"]` (unless mobile is targeted). Eliminates archiving all 540 crates into a huge `libtextshot_lib.a` staticlib.
2. **Disable full DWARF debuginfo for third-party dependencies in dev builds:**
   ```toml
   [profile.dev]
   debug = "line-tables-only"

   [profile.dev.package."*"]
   debug = false
   ```
   Keeps stack traces and local debugging intact for TextShot's own code while cutting `target/debug/deps` from ~3.5 GB down to **~1.1–1.4 GB** and speeding up link times dramatically.
3. **Remove unused dependencies:** Drop unused `sha2` crate (and `zod`/`zustand` on frontend if not used).
4. **Eliminate `bindgen` overhead (long-term):** Native OS OCR (`Apple Vision` / `Windows OCR`) or pre-generated FFI bindings avoid compiling `bindgen` + `clang-sys` on every clean build.
5. **Developer & CI Hygiene:** Document `cargo sweep --time 7` / `sccache`, and configure GitHub Actions `Swatinem/rust-cache` with `cache-on-failure: false` and `shared-key` pruning.

---

## 4. Additional Runtime Performance Bottlenecks Found

1. **Tesseract Re-Initialization on Every Capture (`tesseract_provider.rs:19`):** `LepTess::new(None, &self.language)` loads all LSTM weights from disk on every single capture (~60–120 ms wasted per shot). Caching a warm `LepTess` instance inside a dedicated OCR worker thread eliminates repeated model loads!
2. **Duplicate Tokio Runtime (`screenshots_provider.rs:8-14`):** Spawns a second multi-threaded Tokio runtime inside `OnceLock` instead of using Tauri's existing async runtime, adding idle OS threads and memory overhead.
3. **Unbounded Thread Spawning (`lib.rs:51`):** Tray clicks spawn new OS threads without a capture semaphore/guard.
4. **Synchronous IPC Command (`TS-002`):** Freezes main thread for the entire screenshot + OCR duration instead of running on `spawn_blocking`.
