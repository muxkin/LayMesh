# LayMesh Desktop (Tauri v2 + Vue 3)

Cross-platform desktop studio and multi-monitor presentation client for LayMesh, kept as an **isolated Cargo & Vue workspace** inside `desktop/` so the root CLI / PyPI / VSIX / WASM builds stay fast and Node-free.

## Architecture Highlights

- **Pure-Rust Native Core**: Links directly in-process to `laymesh-core` (`system-fonts`), `laymesh-render` (`vello_cpu` + `krilla` PDF + PPTX + SVG + PNG/JPEG/WebP/TIFF), and `laymesh-language` (sub-millisecond completions, hover docs, signatures, definitions, colors, formatting).
- **Vue 3 SFC Frontend (`desktop/ui/`)**: Built with Vue 3 `<template>` + `<script setup>` + Vite, reusing pre-vendored offline CodeMirror 6 (`site/vendor/`) and shared rendering/transition modules (`site/live/`) staged via `scripts/stage-desktop-frontend.py`.
- **Dedicated `.lmpk` Single-File Container**: Standard ZIP package (`manifest.json`, `preview.png` cover thumbnail, full source & assets) with `STORE` for pre-compressed media and `Deflate` for text. Opening a `.lmpk` auto-extracts to an isolated session directory and saving automatically repacks it with a refreshed cover thumbnail.
- **4K WebGL2 + Single-Context VRAM Transitions**: Single-round-trip binary frame transfer (`render_frame_packed`) paired with `WebGL2LayerCompositor` and single-context VRAM `FastWebGL2Transitions` (125 GLSL shaders locked at 60 Hz VSync).
- **Multi-Monitor Presenter Mode**: Clicking **开始演讲** switches the main window into an integrated Presenter Console (current/next slide, laser pointer + synced highlighter ink annotations, target countdown progress bar, speaker notes with zoom, real slide thumbnail filmstrip, screen identify & swap) while launching an independent 4K fullscreen Audience window on the chosen monitor via `set_fullscreen_on_monitor` (plus `G`-key frosted slide grid overview and auto-fade stage control pill).

## Prerequisites

### Linux
Install GTK3 / WebKitGTK 4.1 development libraries (and GStreamer plugins for `<video>` MP4 playback) plus Node.js 20+:

- **Arch Linux**:
  ```bash
  sudo pacman -S webkit2gtk-4.1 gtk3 libayatana-appindicator librsvg gst-plugins-good gst-libav nodejs npm
  ```
- **Debian / Ubuntu**:
  ```bash
  sudo apt install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev gstreamer1.0-plugins-good gstreamer1.0-libav nodejs npm
  ```

### macOS & Windows
- macOS 12+ (Xcode Command Line Tools) + Node.js 20+
- Windows 10/11 (MSVC toolchain + WebView2 runtime, preinstalled on Windows 11) + Node.js 20+

## Build & Run

```bash
# 1. Stage offline CodeMirror 6 + shared site/live modules
python3 scripts/stage-desktop-frontend.py

# 2. Install & build Vue 3 frontend into desktop/frontend/
cd desktop/ui
npm ci
npm run build

# 3. Build release binary (inside isolated desktop/ Cargo workspace)
cd ..
cargo build --release

# 4. Launch LayMesh Desktop (optionally passing a .lmpk / .lay / .laydoc / folder path)
./target/release/laymesh-desktop ../examples/animation/complex-dashboard.lay
```

## Build Installers (with `cargo-tauri`)

```bash
cargo install tauri-cli --version "^2" --locked
python3 scripts/stage-desktop-frontend.py
npm --prefix desktop/ui ci && npm --prefix desktop/ui run build
cd desktop
cargo tauri build
```

## Automated Live Verification Suites

```bash
./desktop/target/release/laymesh-desktop --verify-m1  # Vue 3 Studio, CM6, 4K packed IPC, WebGL2 canvas
./desktop/target/release/laymesh-desktop --verify-m2  # Completions, hover, colors, format, system fonts, style libs, 125 transitions
./desktop/target/release/laymesh-desktop --verify-m3  # Presenter console, 4K fullscreen audience, 60Hz VRAM GL transitions, ink sync
./desktop/target/release/laymesh-desktop --verify-m4  # PDF, PPTX, SVG, PNG, JPEG, WebP, TIFF, MP4, GIF + .lmpk live pack
```
