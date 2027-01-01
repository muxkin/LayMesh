# Release Notes

This page tracks major new features, rendering and architecture milestones, and compatibility changes across the LayMesh engine, Desktop studio, exporters, Python integration, and editor ecosystem. For full tagged archives, see [GitHub Releases](https://github.com/muxkin/LayMesh/releases).

<a id="compatibility"></a>

## Key compatibility and behavior changes

Review these breaking or output-affecting changes when upgrading across versions:

| Version | Area | Summary | Migration / Reference |
| --- | --- | --- | --- |
| `v0.12.0` | Modules and canvases | Brace imports removed. Implicit canvases now use 96 DPI. | [Migration notes](#v0-12-0) |
| `v0.9.0` | Native & web rendering | Removed C++ Skia, CanvasKit, `resvg`/`tiny-skia`, and legacy `svg2pdf`; unified on pure-Rust `vello_cpu` + `krilla` PDF + WebGL2 4K compositor | [Engine architecture](../architecture.en.md) · [Export matrix](export.en.md#backend-matrix) |
| `v0.8.1` | Entry page syntax | `canvas(...)` may be omitted in favor of top-level `add(...)` (auto-creates a `160 × 90 mm`, 300 DPI transparent canvas) | [Basic concepts](concepts.en.md) |
| `v0.7.2` | Gradients & colormaps | Modern gradients default to CSS Color 4 OKLab interpolation; colormap presets standardized on Matplotlib 3.11.2 LUTs (87 canonical / 174 with `_r`), which may subtly alter legacy `cividis`/`RdBu` output | [Fills and gradients](fills.en.md#gradients) · [Colormap presets](heatmaps.en.md#cmaps) |
| `v0.5.0` | Unified API & arrows | Line arrows moved to `line(..., end_head=head(...))` while `arrow(...)` creates filled shape arrows; open strokes use `line_*` and closed contours use `border_*` | [Unified API migration](migration.en.md) |

---

<a id="v0-13-1"></a>

## `v0.13.1` (2027-01-01)

Fixed a `Conflicting figure ID` error when a Typst document references files with the same name in different directories. Use `lay("chapter-1/figure.lay")` and `lay("chapter-2/figure.lay")` without renaming either source.

- Each directory keeps its own `lay_cache_figure.pdf`. Repeated references to one source render once. Distinct figures targeting the same cache file still raise an error.
- PDF/A-2b export also keeps these figures separate. Update the entry file to `#import "@local/laymesh:0.13.1"` and run `laymesh typst build main.typ`.

---

<a id="v0-13-0"></a>

## `v0.13.0` (2026-12-31)

Reference a `.lay` file or write inline figure code in a Typst document. Run `laymesh typst init main.typ` to create an example and `laymesh typst build main.typ` to compile it. Install the Typst CLI separately.

- Each figure produces one adjacent `lay_cache_<id>.pdf`. The builder reuses the PDF when the source, recorded dependencies, effective settings and renderer are unchanged.
- In trusted workspaces, VS Code watches Typst entry files that import LayMesh. Saving a figure or dataset updates the affected figures for previews such as Tinymist.
- `laymesh typst archive main.typ` exports PDF/A-2b using Poppler’s `pdftocairo`.

---

<a id="v0-12-2"></a>

## `v0.12.2` (2026-12-23)

Fixed small notches where solid Cartesian axes meet. The same join rules apply to default axes, boxed plots and additional axes on the plot boundary. Re-export existing figures with this version. No source changes are required.

- Adjacent solid lines with matching styles share one path, so translucent corners are painted once. Flat-ended solid lines of different widths meet at the outer edge of the adjoining stroke.
- Axis breaks, offset axes, dash origins and free endpoint caps are preserved.

---

<a id="v0-12-1"></a>

## `v0.12.1` (2026-12-18)

0.12.1 includes all features from 0.12.0. Desktop tests now compile all three academic slides independently. The notebook export test checks the full text of one editable paragraph across font-dependent PowerPoint runs.

---

<a id="v0-12-0"></a>

## `v0.12.0` (2026-12-18)

- **Migrate brace imports.** Replace `import {card} from "./lib.lay"` with `from "./lib.lay" import card`. Alternatively, write `import "./lib.lay" as lib` and call `lib.card(...)`. Quote enum strings outside built-in enum argument positions.
- **Check pixel-based layouts.** Implicit canvases created by top-level `add(...)` now use 96 DPI, matching explicit canvases. To retain the earlier conversion, create `canvas(size=(160mm,90mm), layout_dpi=300)` and place materials on it. Export DPI remains independent.
- Lists and dictionaries support value-based updates, spread and comprehensions. Assignments support tuple unpacking. New standard modules provide tables, academic and dark slide templates, and layout slots.
- Add Markdown, paragraph line breaking, distributed alignment and font width controls. PPTX export can emit supported equations as editable Office Math.
- CLI exports have no default total pixel cap. Set a budget with `--max-pixels`. Interactive and library contexts default to one billion pixels. Format and memory limits still apply.
- Improve cross-file rename, module completion and incremental parsing. The offline skill adds bilingual task search, Matplotlib aliases, parameter paths, engine diagnostics and publication figure templates.

---

<a id="v0-11-2"></a>

## `v0.11.2` (2026-12-13)

Fixed a PowerPoint repair prompt for PPTX files containing nearly horizontal linear gradients. The exporter now writes angles that round to 360° as 0° and keeps the gradients editable.

---

<a id="v0-11-1"></a>

## `v0.11.1` (2026-12-11)

**Read-only built-in `ctx` context, `.laydoc` `meta={...}` passthrough, fine-grained `ctx` incremental caching, and LSP support**

- **Read-only built-in `ctx` context**: Added the deterministic, shadowable `ctx` built-in object with lexical entry detection (`ctx.is_main`, enabling `if ctx.is_main { ... }` self-previews inside reusable component modules), `ctx.in_document`, automatic page numbering and progress (`ctx.page.{number, index, total, progress, is_first, is_last, id, name, meta}`), and document context (`ctx.doc.{name, meta}`). See [Multi-page documents · `ctx`](documents.en.md#ctx).
- **`.laydoc` `meta={...}` pure-data passthrough**: `document(..., meta={...})` and `page(..., meta={...})` accept pure-data dictionaries (preserving insertion order and physical units such as `12mm`), expose `doc.meta` / `p.meta` inside `.laydoc`, and allow reusing a single `.lay` template across multiple pages with per-page numbering and metadata.
- **Fine-grained incremental caching, LSP, and Desktop template**: Both `CompileSession` and `WorkspaceCompiler` track exact `ctx` field read masks so appending slides or editing `doc.meta` only invalidates pages that observe those fields; LSP adds completions, bilingual hover docs, and static `E_NAME` diagnostics for `ctx.*`; Desktop's built-in `16:9 Academic Deck` template now demonstrates shared `slides/theme.lay` auto page numbering, progress bars, metadata, and `ctx.is_main` self-preview.

---

<a id="v0-10-0"></a>

## `v0.10.0` (2026-12-10)

**LayMesh Desktop cross-platform studio, `.lmpk` packages, `laymesh[desktop]`, strongly-typed `SceneNode` IR, and per-function documentation**

### Desktop studio and Python extra

- **LayMesh Desktop**: Added a standalone cross-platform Tauri v2 + Vue 3 studio linked directly in-process to `laymesh-core`, `laymesh-render`, and `laymesh-language`, with 6 built-in starter templates, zero-dialog instant template drafts, `.lmpk` shadow autosave & crash recovery, and clean VS Code semantics for local source folders. See [Desktop studio and `.lmpk` packages](desktop.en.md).
- **`.lmpk` single-file project container (Schema v1)**: Standard ZIP package bundling source files, assets, and a stored `preview.png` cover thumbnail with automatic session extraction and auto-repack on save.
- **Dual-screen 4K fullscreen presenter console**: Both the presenter console and 4K audience window enter fullscreen cleanly (auto-restoring on exit, `F11` toggle, one-click dual-screen swap) with laser pointer, synced highlighter ink, zoomable speaker notes, countdown bar, slide thumbnail filmstrip, and 60 Hz VRAM GLSL 125/125 page transitions.
- **Windows installer & `laymesh[desktop]`**: Per-user Windows x64 NSIS 3 installer with optional `.lay`/`.laydoc`/`.lmpk` file associations, plus `pip install "laymesh[desktop]"`, `laymesh desktop`, and `open_desktop`, `install_desktop_shortcuts`, and `uninstall_desktop_shortcuts` in [Python API](python-reference.en.md).

### Core engine and performance

- **Strongly-typed `SceneNode` IR & copy-on-write containers**: Migrated `Scene.nodes` and `NodeCache` to a strongly-typed `SceneNode` IR with lossless JSON round-trip, and converted DSL `List`/`Dict` values to copy-on-write `Shared<T>`.
- **Compilation, path normalization & compositing caches**: Added CSS, glyph, and animation caches, parallel lowering, shared `WorkspaceCompiler` (standardized on `dunce` cross-platform path normalization), and single-context `DirectWebGL2Transitions`.

### Documentation, LSP help links and drift gates

- **MATLAB-style per-function reference pages & LSP help links**: Expanded all 120 public APIs into 240 dedicated bilingual pages with direct LSP hover, parameter, and diagnostic `codeDescription` links; unified the CodeMirror 6 language extension layer across the web live editor and Desktop.
- **Symbol-level search engine**: Indexed 120 APIs, 86 CSS properties, 64 diagnostic codes, 87 colormaps, topics, and examples with ~70% smaller payloads, category filter tabs, and direct `#anchor` jumps.
- **Complete diagnostics & visual quick-reference catalogs**: Documented all 64 production `E_*`/`W_*` codes, added the visual 87-colormap swatch catalog, Plot Types selection gallery, and cross-backend export capability matrix, enforced by automated drift checks in `check-docs.py`.

---

<a id="v0-9-0"></a>

## `v0.9.0` (2026-12-08)

**Pure-Rust `vello_cpu` + `krilla` PDF pipeline and WebGL2 4K projective compositor**

- **Pure-Rust raster & PDF core**: Replaced C++ Skia, SkPDF, CanvasKit, `resvg`/`tiny-skia`, and legacy `svg2pdf` with pure-Rust `vello_cpu` 0.5.0 (multi-threaded SIMD on native, `simd128` on WASM) for bit-exact parity across native and browser targets.
- **Pure-Rust vector PDF (`krilla` 0.8.2)**: Keeps vectors, embedded text, and selectable math semantics (`ActualText` + `Tr 3`) crisp while locally tiling complex effects and conic/repeating gradients via `vello_cpu`.
- **WebGL2 4K hardware compositor & 125/125 transitions**: Added a lightweight WebGL2 projective layer compositor (4K 200+ FPS) and standalone WebGL2 shaders covering all 125 GL Transitions.
- **Compact offline runtime**: `.zip.html` playback bundles now ship a single `laymesh.wasm` (~1 MiB compressed) without CanvasKit.

---

<a id="v0-8-2"></a>

## `v0.8.2` (2026-11-16)

**Interactive object selection and anchor inspection in VS Code preview**

- **Selection & overlap cycling**: Click objects in VS Code static preview to highlight and inspect them, click repeatedly to cycle through overlapping layers, and right-click to jump straight to placement source (see [Editor support](editors.en.md)).
- **Complete geometry & chart anchor overlays**: Reveals 9-point layout anchors, line `start`/`end`, path nodes and Bézier control points (`path.nodes[i]`, `controls[j]`), `path.bounds`/`ink.bounds`, and Cartesian chart axis `min`/`max`, tick label boxes, and exponent anchors.

---

<a id="v0-8-1"></a>

## `v0.8.1` (2026-11-12)

**Simpler page placement syntax**

- **Implicit default canvas**: Top-level `add(...)` can omit `canvas(...)`, automatically creating a `160 × 90 mm`, 300 DPI canvas while keeping implicit canvas allocation off the recursive evaluation stack.
- **Release CI updates**: Migrated macOS release builds off retired runner images.

---

<a id="v0-8-0"></a>

## `v0.8.0` (2026-10-20)

**Composable 3D object effects, coherent zoom, and retained animation rendering**

- **Composable object effects**: Introduced `reflection`, `soft_edge`, and `three_d` (3D surface geometry and lighting) alongside `shadow` and `glow` in `effects=[...]`, plus an interactive effects preset catalog (see [Artistic text, shadows and glow](art-effects.en.md)).
- **Display-list v3 & retained animation pipeline**: Upgraded `RetainedScene` and `DisplayList v3` for coherent wheel zoom and cross-platform 3D surface rasterization.

---

<a id="v0-7-2"></a>

## `v0.7.2` (2026-10-19)

**Full CSS gradient model and layered backgrounds**

- **Complete gradients & color spaces**: Added `linear-gradient`, `radial-gradient`, `conic-gradient`, all three `repeating-*` forms, comma-separated layered backgrounds, and CSS Color 4 `in <space>` interpolation including OKLab, OKLCH, Display P3, and Lab (see [Fills and gradients](fills.en.md#gradients)).
- **Open Props gradient parity**: Verified all 30 bundled Open Props gradient recipes with a cross-backend comparison gallery.

---

<a id="v0-7-0"></a>

## `v0.7.0` – `v0.7.1` (2026-10-18)

**Native media playback and embedded PowerPoint export**

- **Video and audio materials**: Added `video(...)`, `audio(...)`, and `canvas.play` / `step.play` / `document.play` timeline cues with trimming, poster frames, and independent audio tracks (see [Video and audio](media.en.md)).
- **Embedded media in PPTX**: Multi-page `.laydoc` exports to editable `.pptx` now embed native video and audio playback directly (emitting `W_PPTX_MEDIA` when unsupported effects are omitted to preserve playback).

---

<a id="v0-6-0"></a>

## `v0.6.0` – `v0.6.6` (2026-10-11 – 2026-10-18)

**Presenter console, incremental previews, and offline HTML packages**

- **Presenter view & 125 page transitions**: Added dual-window presenter mode, standalone triple-quoted speaker notes, all 125 GL Transitions 1.74.0 effects, and incremental page previews.
- **Universal `.zip.html` offline packages**: Single-file browser bundles supporting offline playback, optional live editing, and in-browser export to 15 static formats.
- **Bounded-memory tiled PDF export**: Improved high-DPI effect tiling budgets and resource deduplication across multi-page PDF exports.

---

<a id="v0-5-0"></a>

## `v0.5.0` – `v0.5.1` (2026-10-07 – 2026-10-09)

**Editable DrawingML PPTX, unified API, and native formatter**

- **Native editable PPTX exporter**: Generates OpenXML DrawingML `.pptx` slides directly with editable text, vector shapes, and charts.
- **Unified parameter model & formatter**: Standardized `size`, `line_*`, `border_*`, and `line(..., end_head=head(...))`, along with a pure-Rust formatter and VS Code file icons (see [Unified API migration](migration.en.md)).

---

<a id="v0-4-0"></a>

## `v0.4.0` (2026-10-06)

**Artistic text, text on path, and alpha effects**

- **Artistic typography**: Added `text_path`, `text_warp`, `text_extrude`, and alpha-aware `shadow` and `glow` effects.

---

<a id="v0-3-0"></a>

## `v0.3.0` (2026-10-04)

**Stable PyPI wheels with all Python features bundled**

- **All-in-one Python wheels**: `python -m pip install laymesh` ships the native Rust CLI, bundled math fonts, Python bridge API, Jupyter `%laymesh`/`%%laymesh` magics, NumPy/pandas bindings, and Matplotlib Figure import out of the box (see [Installation and validation](install.en.md)).

## Related topics

[Unified API migration](migration.en.md) · [Engine architecture](../architecture.en.md) · [Public API reference](interface-reference.en.md) · [Inspection and warnings](diagnostics.en.md)
