# Desktop studio and `.lmpk` project packages

LayMesh Desktop is a cross-platform native desktop studio and multi-monitor presentation client built with Tauri v2 and Vue 3. It links directly in-process to the pure-Rust core (`laymesh-core`, `laymesh-render`, and `laymesh-language`), providing system font discovery, sub-millisecond completion and hover help, 4K WebGL2 compositing, a dual-screen presenter console, and portable `.lmpk` single-file project packages without requiring Python, Node.js, or an external language server.

## Core workflow

Launch LayMesh Desktop to open a local `.lay`, `.laydoc`, workspace directory, or `.lmpk` package directly, browse recent projects with cover thumbnails in the Welcome Hub, or click any of the 6 built-in templates to open an **instant zero-dialog draft** right away:

| Template ID | Title | Best for |
| --- | --- | --- |
| `nature-figure` | Nature-style scientific figure | Single/two-column journal plots with fixed physical plot areas |
| `research-plate` | Multi-panel academic plate | Multi-panel composition, aligned labels and shared styles |
| `academic-deck` | 16:9 academic slide deck | Multi-page `.laydoc` research talks and seminar decks |
| `live-dashboard` | Live data dashboard | Themed layouts combined with stepped animations |
| `vector-poster` | Vector concept poster | Vector paths, gradients, formulas and poster typography |
| `blank-canvas` | Blank millimeter canvas | Starting from an empty physical-unit canvas |

The editor embeds offline CodeMirror 6 backed by the same static language engine used in VS Code and the web workspace: completion, hover docs, parameter signatures, color editing, formatting, system fonts, bundled style libraries, and all 125 GL Transitions. Preview frames transfer in a single packed binary IPC call (`render_frame_packed`) into the 4K WebGL2 layer compositor.

<a id="lmpk"></a>

## `.lmpk` single-file package format

`.lmpk` (LayMesh Project Package) is a standard ZIP container designed for sharing figures and presentations as a single self-contained file—bundling source files, `.lcss` stylesheets, data tables, images/media, and a cover thumbnail so relative assets are never lost.

### Archive layout (Schema v1)

```text
project.lmpk (standard ZIP)
├── manifest.json       # Deflate: project metadata and entry path
├── preview.png         # STORE (uncompressed): page-1 cover thumbnail for instant Welcome Hub reads
└── <relative paths...> # Source files, modules, stylesheets, data, and media assets
```

- **Compression policy**: Text, JSON, `.lay`, `.laydoc`, and `.lcss` files use `Deflate`. `preview.png` and already-compressed media (`png`, `jpg`, `jpeg`, `webp`, `gif`, `mp4`, `webm`, `mp3`, `woff2`, `zip`, `lmpk`) use `STORE` for fast open/save cycles.
- **Exclusions and path safety**: Packing skips hidden entries (starting with `.`), `target`, `node_modules`, `__pycache__`, `.git`, `dist`, and nested `*.lmpk` files. Unpacking rejects absolute paths and `..` traversal components.
- **Instant drafts, shadow autosave, and crash recovery**:
  - **Template drafts**: Clicking a Welcome Hub template opens immediately in the app data `drafts/` workspace with no upfront Save dialog. Edits auto-save every 1.5 seconds, and pressing `Ctrl+S` promotes the draft to a `.lmpk` archive or folder whenever you are ready.
  - **`.lmpk` shadow sessions and power-loss recovery**: Opening a `.lmpk` extracts it into an isolated `lmpk-sessions/` workspace. Routine edits auto-save to the shadow session every 1.5 seconds without repacking the ZIP on every keystroke; explicit saves and normal exit refresh `preview.png` and write back to `.lmpk`. After a crash or power loss, reopening the `.lmpk` shows a recovery banner to restore unsaved edits or discard the shadow session.
  - **Local source folders (VS Code semantics)**: Opening an ordinary local folder or `.lay`/`.laydoc` file never creates a shadow recovery area or touches Git history, matching standard editor workflows for version-controlled repositories.
  - **Pack and unpack**: Pack any workspace folder into `.lmpk` or unpack a `.lmpk` back to an ordinary folder for CLI or Git workflows at any time.

### `manifest.json` fields

| Field | Type | Meaning |
| --- | --- | --- |
| `schemaVersion` | integer | Container schema version (currently `1`) |
| `appVersion` | string | LayMesh Desktop version that wrote the archive |
| `title` | string | Display title of the project |
| `entry` | string | Relative path to the `.lay` or `.laydoc` entry file |
| `isDocument` | boolean | Whether the entry is a multi-page `.laydoc` |
| `pageCount` | integer | Total number of pages |
| `widthMm` / `heightMm` | number | Page-1 physical dimensions in millimeters |
| `updatedUnix` | integer | Last saved Unix timestamp (seconds) |
| `thumbnail` | string \| null | Relative cover thumbnail path (default `"preview.png"`) |
| `desktopState` | object | Optional desktop UI state snapshot |

<a id="presenter"></a>

## Multi-monitor presenter console and 4K audience window

Clicking **Start presentation** enters the fullscreen Presenter Console on the presenter display (`F11` toggles fullscreen at any time and exiting presentation automatically restores the previous window state) while opening an independent 4K fullscreen Audience window on the target display:

- **Presenter Console**: Current and next slide previews, laser pointer and synchronized highlighter ink annotations, target countdown progress bar, zoomable speaker notes (from top-level standalone triple-quoted strings), real slide thumbnail filmstrip, and monitor identification / one-click screen swap (re-entering fullscreen on both swapped displays).
- **Audience Window**: Single-context VRAM WebGL2 pipeline running all 125 GLSL page transitions locked to 60 Hz VSync, a `G`-key frosted slide grid overview, and an auto-fading stage control pill.

See [Presentation and multi-page decks](animation-presentation.en.md) and [Page transitions](page-transitions.en.md) for deck authoring, speaker notes syntax, and transition parameters.

## Built-in native export

LayMesh Desktop invokes the in-process Rust export pipeline directly (with progress reporting, cancellation, and reveal-in-file-manager support) with no external CLI setup:

- **Vector & office documents**: PDF, PPTX, SVG
- **High-resolution rasters**: PNG, JPEG, WebP, TIFF
- **Continuous timeline animation**: MP4, GIF (sharing the unified FFmpeg probe/installer)
- **Project archive**: Pack / unpack `.lmpk`

Encoding options and precision guarantees match the CLI; see [Export formats and resolution](export.en.md) and [Animation export](animation-export.en.md).

<a id="desktop-install"></a>

## Installation, launching and building from source

### Optional Python installation (`laymesh[desktop]`)

Python users can install LayMesh Desktop via the optional extra, launch it from the CLI or Python API, and register per-user shortcuts or file associations (see [Python API](python-reference.en.md)):

```sh
python -m pip install "laymesh[desktop]"
laymesh desktop project.lmpk
laymesh-desktop --install-shortcut --register-files
laymesh-desktop --uninstall-shortcut
```

```python
from laymesh import open_desktop, install_desktop_shortcuts
install_desktop_shortcuts(desktop=True, start_menu=True, file_associations=True)
open_desktop("project.lmpk")
```

Shortcut installation supports cross-platform per-user integration (Windows Start Menu and Desktop shortcuts, Linux XDG `.desktop` launchers, and macOS `~/Applications` `.app` bundles). At runtime it uses the platform WebView: WebView2 on Windows, system WebKit on macOS, and system `GTK3` + `WebKitGTK 4.1` on Linux (unlike the self-contained `manylinux` core `laymesh` wheel).

### Windows x64 installer

Windows distributes a per-user NSIS 3 installer (`LayMesh-Desktop-<version>-x64-setup.exe`, MUI2 + Solid LZMA):

- Installs to `%LOCALAPPDATA%\Programs\LayMesh Desktop` without administrator privileges, with English and Simplified Chinese installer UI.
- Optionally registers `.lay`, `.laydoc`, and `.lmpk` file associations so double-clicking opens files directly in LayMesh Desktop, and removes associations cleanly on uninstall.
- Also accepts a file or folder argument on the command line:

```sh
laymesh-desktop.exe path/to/project.lmpk
```

### Building and verifying from source

The desktop app lives in an isolated Cargo & Vue 3 workspace under `desktop/`, keeping root CLI / PyPI / VSIX / WASM builds fast and Node-free. Building requires Rust, Node.js 20+, and platform WebView libraries (GTK3 / WebKitGTK 4.1 + GStreamer plugins on Linux, Xcode Command Line Tools on macOS 12+, MSVC + WebView2 on Windows 10/11):

```sh
# 1. Stage offline CodeMirror 6 and shared site/live modules
python3 scripts/stage-desktop-frontend.py

# 2. Build the Vue 3 frontend into desktop/frontend/
npm --prefix desktop/ui ci
npm --prefix desktop/ui run build

# 3. Build the release binary
cargo build --release --manifest-path desktop/Cargo.toml

# 4. Launch LayMesh Desktop (optionally passing a .lmpk / .lay / .laydoc / folder path)
./desktop/target/release/laymesh-desktop examples/animation/complex-dashboard.lay
```

Build native installers with `cargo tauri build` inside `desktop/`, or generate the Windows NSIS installer with `makensis -DVERSION=<version> desktop/nsis/installer.nsi`. Built-in automated verification flags (`--verify-m1` through `--verify-m4`) validate the Studio UI, language services and transitions, multi-monitor presenter sync, and all export formats plus `.lmpk` packing; see [desktop/README.md](../../desktop/README.md).

## Limits and related topics

[Installation and validation](install.en.md) · [Editor support](editors.en.md) · [Documents](documents.en.md) · [Presentation and multi-page decks](animation-presentation.en.md) · [Export formats and resolution](export.en.md)
