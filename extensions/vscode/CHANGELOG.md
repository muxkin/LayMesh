# 0.13.1

Fixed a `Conflicting figure ID` error when a Typst document references files with the same name in different directories. Use `lay("chapter-1/figure.lay")` and `lay("chapter-2/figure.lay")` without renaming either source.

- Each directory keeps its own `lay_cache_figure.pdf`. Repeated references to one source render once. Distinct figures targeting the same cache file still raise an error.
- PDF/A-2b export also keeps these figures separate. Update the entry file to `#import "@local/laymesh:0.13.1"` and run `laymesh typst build main.typ`.

# 0.13.0

Reference a `.lay` file or write inline figure code in a Typst document. Run `laymesh typst init main.typ` to create an example and `laymesh typst build main.typ` to compile it. Install the Typst CLI separately.

- Each figure produces one adjacent `lay_cache_<id>.pdf`. The builder reuses the PDF when the source, recorded dependencies, effective settings and renderer are unchanged.
- In trusted workspaces, VS Code watches Typst entry files that import LayMesh. Saving a figure or dataset updates the affected figures for previews such as Tinymist.
- `laymesh typst archive main.typ` exports PDF/A-2b using Poppler’s `pdftocairo`.

# 0.12.2

Fixed small notches where solid Cartesian axes meet. The same join rules apply to default axes, boxed plots and additional axes on the plot boundary. Re-export existing figures with this version. No source changes are required.

- Adjacent solid lines with matching styles share one path, so translucent corners are painted once. Flat-ended solid lines of different widths meet at the outer edge of the adjoining stroke.
- Axis breaks, offset axes, dash origins and free endpoint caps are preserved.

# 0.12.1

0.12.1 includes all features from 0.12.0. Desktop tests now compile all three academic slides independently. The notebook export test checks the full text of one editable paragraph across font-dependent PowerPoint runs.

# 0.12.0

- **Migrate brace imports.** Replace `import {card} from "./lib.lay"` with `from "./lib.lay" import card`. Alternatively, write `import "./lib.lay" as lib` and call `lib.card(...)`. Quote enum strings outside built-in enum argument positions.
- **Check pixel-based layouts.** Implicit canvases created by top-level `add(...)` now use 96 DPI, matching explicit canvases. To retain the earlier conversion, create `canvas(size=(160mm,90mm), layout_dpi=300)` and place materials on it. Export DPI remains independent.
- Lists and dictionaries support value-based updates, spread and comprehensions. Assignments support tuple unpacking. New standard modules provide tables, academic and dark slide templates, and layout slots.
- Add Markdown, paragraph line breaking, distributed alignment and font width controls. PPTX export can emit supported equations as editable Office Math.
- CLI exports have no default total pixel cap. Set a budget with `--max-pixels`. Interactive and library contexts default to one billion pixels. Format and memory limits still apply.
- Improve cross-file rename, module completion and incremental parsing. The offline skill adds bilingual task search, Matplotlib aliases, parameter paths, engine diagnostics and publication figure templates.

# 0.11.2

- Fixed a PowerPoint repair prompt for PPTX files containing nearly horizontal linear gradients. The exporter now writes angles that round to 360° as 0° and keeps the gradients editable.

# 0.11.1

- Add the read-only deterministic built-in `ctx` object (`ctx.is_main`, `ctx.in_document`, `ctx.page.*`, `ctx.doc.*`) and pure-data `meta={...}` passthrough on `document(...)` and `page(...)` in `.laydoc`.
- Add LSP completions, bilingual hover docs, and static `E_NAME` property validation for `ctx`, `ctx.page`, `ctx.doc`, and `ctx.doc.meta`.
- Track fine-grained `ctx` read bitmasks in `CompileSession` and `WorkspaceCompiler` so appending pages or editing `doc.meta` only recompiles affected pages.

# 0.10.0

- Migrate `Scene.nodes` and `NodeCache` to a strongly-typed `SceneNode` IR with copy-on-write DSL `List`/`Dict` containers, multi-tier CSS/glyph/animation caches, parallel lowering, and standard `dunce` cross-platform path normalization.
- Link LSP hover docs, parameter help, and diagnostic `codeDescription.href` directly to the new per-function API reference pages and exact `E_*`/`W_*` diagnostic anchors.
- Release alongside the new standalone LayMesh Desktop studio, `.lmpk` project packages, and optional `laymesh[desktop]` Python extra.

# 0.9.0

- Unify native, browser WASM, offline `.zip.html`, and VS Code rendering onto pure-Rust `vello_cpu` and `krilla` PDF, removing C++ Skia, CanvasKit, `resvg`/`tiny-skia`, and `svg2pdf`.
- Add a lightweight WebGL2 hardware projective compositor over Rust-rasterized layer textures for smooth 4K 3D playback, plus full 125/125 WebGL2 GL Transitions.
- Add a unified Rust multi-tier `LayerCache` (`EffectCache`, `StaticRunCache`, `NodeLayerCache`) and native-parity Krilla PDF export in offline web bundles.
- Reduce Linux runtime dependencies to `libc`/`libm`/`libgcc_s` only (zero `libstdc++` or system font/Skia libraries) and move packaging metadata out of `release/` into `packaging/` and root `THIRD_PARTY_NOTICES.md`.

# 0.8.2

- Select overlapping objects in VS Code preview, see their names and anchors, and right-click to jump to source.
- Reveal tick and label anchors for the axis near the pointer while keeping the plot-area anchors and axis endpoints visible.

# 0.8.1

- Place material with top-level `add(...)` and declare a canvas without assigning it.
- Default to a transparent 160 × 90 mm canvas with a layout DPI of 300 when the canvas is omitted.

# 0.8.0

- Add object-level 3D, reflection, soft edges and 30 editable effect presets.
- Fix rounded 3D side color stripes and stale or mixed-resolution zoom frames.
- Prepare pages in a separate renderer Worker with GPU support and cooperative cancellation.
- Reuse immutable content for transforms and opacity; stop repainting authored static holds.
- Accelerate software presentation composition without reducing resolution or imposing new resource quotas.
- Preserve older display lists and editable offline projects. Existing offline HTML files require re-export.

# 0.7.2

- Avoid same-millisecond file timestamp false positives during media preview preparation.

- Complete CSS gradients and layered backgrounds, including conic/repeating gradients, color interpolation and retained background colors.
- Add `gradient(css=...)` and `conic_gradient(...)` paint completion.
- Share display list v2 across previews, retain v1 compatibility, and keep normal local export fallbacks silent.
- Fix offline multi-page PDF gradient resources, export DPI and translucent PPTX fill/stroke composition.
- Add the public [gradient comparison gallery](https://muxkin.github.io/LayMesh/gradient-gallery.html).

# 0.7.1

- Add independent video playback, seeking, volume/mute controls, page audio and continuous document music in preview and presentations.
- Refresh native/WASM previews correctly after media or background-music edits, share media data and release page playback resources on navigation.
- Export complete equal-size `.laydoc` decks to one editable PPTX with embedded media and playback timing; keep the current-page export command.
- Include media in offline HTML/ZIP and mix video sound, page audio and document music in MP4 exports.
- Windows Microsoft 365 PowerPoint playback and save/reopen remain pending actual-device verification.

# 0.6.6

- Remove diagnostic warning overlays from windowed, fullscreen and presenter audience playback, including offline HTML/ZIP exports.
- Preserve editor and command-line diagnostics, exported diagnostic data, and presentation loading error recovery.

# 0.6.4

- Start presentations from the current preview page; keep ordinary fullscreen as the default and restore the preview on exit.
- Add an optional presenter console in the external browser, with speaker notes, bitmap mirroring, timers, thumbnails and playback controls. Windows and displays are arranged manually.
- Read page speaker notes from independent top-level triple-quoted strings in `.lay` files.
- Preserve arrow centerlines for draw animations, restore the exact static end frame and warn without blocking on inapplicable draw effects.
- Show 100% animation progress when the final step finishes, keeping automatic page holds separate.
- Add a resizable thumbnail sidebar to playback exports and reduce portable playback overhead while retaining full editable exports.

# 0.6.3

- Add editable/playback offline HTML and ZIP export with bundled runtime and browser image/document exports.
- Add GL Transitions to preview and presentation, including `.laydoc` document defaults and page overrides.
- Add Headless Tree workspace folders, transactional file operations, app context menus and automatic same-font matching in editable exports.
- Fix editor color widget sizing; retain native export defaults and settings.

# 0.6.2

- Resolve bundled `@laymesh/animate.css`, Bootstrap and Open Props in the native engine, and identify outdated configured engines clearly.
- Keep preview controls on one line with Refresh, Fit/zoom, page navigation and joined Present/options; move animation step/play buttons into the footer and settings into More.
- Fix shared control stylesheet loading and menu positioning, preserving presentation controls and shortcuts.
- Share FFmpeg discovery and consent-aware installation across VS Code, CLI and Python, with China mirror selection, fallback, pinned integrity checks, progress and cancellation.

# 0.6.1

- Load preview and presentation WASM in the owning webview and transfer the bytes to Canvas workers, avoiding VS Code local-resource HTTP 408 errors and worker timeouts on Windows and Linux.
- Load drawing resources through the same webview and report resource/render failures separately from source errors.

# 0.6.0

- Add `.laydoc` multipage documents and complete presentation playback, with first-page startup, background preparation and editing-preview priority.
- Support all 97 Animate.css 4.1.1 effects, CSS keyframes, linked steps/actions and persistent exit/movement states.
- Use shared offline CanvasKit/Skia drawing at the requested resolution; retain resources during playback and avoid per-frame RGBA transfer.
- Add embedded/browser fullscreen presentation, wheel/keyboard navigation, hidden controls summoned by Tab, and three right-click display modes.
- Export MP4/GIF through FFmpeg and PNG time/step snapshots; static exports keep complete layouts.
- Use Skia CPU for native rasters and SkPDF with 16-bit image/ActualText compatibility; retain editable SVG/PPTX adapters.
- Keep diagnostics in fixed-layout popovers; preserve the previous successful preview on errors and make exit/reopen responsive.

# 0.5.1

- Add reusable filled arrows: `arrow()`, `arrow.arc()`, `arrow.bent()`, `arrow.uturn()`, `arrow.chevron()` and `arrow.path()` with namespace completion, signatures and hover.
- Connect arrows to layout, data and selected path anchors; retain independent head dimensions, shaft-width profiles and reusable group placement.
- Center tangent heads on curved shafts and preserve one silhouette for fills, outlines, opacity and effects.
- Preserve `contain` image-fill margins in LibreOffice PPTX exports while retaining editable geometry and the original image resource.
- Improve OpenType math fonts, multilingual formula text, chemical bonds, nested math alphabets and visible missing-glyph placeholders using the pinned RaTeX fork.
- `arrow()` now constructs a filled shape. Migrate legacy line arrows to `line(..., end_head=head(...))`; only calls identified by line-only parameters receive an automatic migration.

# 0.5.0

- Add editable PowerPoint (PPTX) export using the current unsaved entry and imported buffers.
- Preserve native text, shapes, strokes, groups and image resources; rasterize unsupported effects locally with diagnostics.
- Retain editable text when the source font lacks glyphs; presentation applications resolve installed fonts.
- Add distinct light/dark SVG file icons for LayMesh and LCSS.
- Add native document and selection formatting for both languages and embedded styles.
- Wrap long calls and collections at a configurable 100-column default; respect editor indentation and save-time formatting settings.
- Preserve source spelling and verify parse equivalence before returning edits.

# 0.4.0

- Add glyph paint and outlines, path text, arc/wave/perspective warps and vector extrusion.
- Add inner/outer shadows and glow across text, shapes, transparent images and groups.
- Preserve vector PDF subjects; rasterize only effect layers at configured DPI.
- Build five stable platform packages automatically; publish extensions manually.
- Publish PyPI and GitHub Release from reviewed stable version tags.

# 0.3.9

- Connect reusable lines with `start` and `end`, including physical coordinates, instance anchors, chart data points and selected path anchors.
- Allow geometry-free `line()` materials; diagnose missing geometry at placement and support per-end physical offsets.
- Synchronize the extension, Python package and native engine at 0.3.9; build Windows x64, Linux x64/ARM64 and macOS Intel/Apple Silicon packages.

# 0.3.8

- Export directly after choosing the format and destination; move all encoding options to Settings.
- Raster defaults remain 1200 DPI; TIFF defaults to lossless LZW compression.

# 0.3.7

- Cache preview image hashes and font fallback rankings to reduce refresh latency.
- Default preview debounce to 100 ms; add a command to configure 0–5000 ms.
- Bundle LayMesh 0.3.2 for Linux and Windows.

# Changelog

## 0.3.6

- Export SVG/PDF and PNG/JPEG/TIFF/WebP/BMP/GIF/ICO/PNM/TGA from the preview toolbar and editor commands.
- Configure DPI, JPEG quality and matte, TIFF compression, PNG compression, and WebP mode, quality, method, alpha quality and near-lossless fidelity.
- Export the current unsaved entry and imported buffers with the bundled 0.3.1 engine; retain options by workspace and format.
- Rebuild Windows x64 and Linux x64 packages with a statically linked WebP encoder.

## 0.3.5 — Marketplace prerelease

- Import BMP, WebP, GIF, ICO, PNM and TGA; use the first GIF/animated WebP frame.
- Support single-page unsigned 8/16-bit grayscale/RGB TIFF with alpha, preserve intensity range and crop precision, and normalize associated alpha before 16-bit ICC conversion.
- Show inferred variable types and correct binding definitions; add workspace references, read/write highlights and version-checked rename, including import aliases and user function parameters.
- Index unopened files across workspace folders while preserving unsaved buffers and excluding generated/dependency directories.
- Put the standalone VS Code workflow first in both repository READMEs.

## 0.3.4 — Marketplace prerelease

- Add a live SVG preview beside the editor with unit-aware rulers, crosshairs, canvas coordinates, and Cartesian, polar and radar data coordinates.
- Preserve zoom and pan while refreshing unsaved sources and dependencies; retain the last successful figure on errors and restart the isolated renderer on timeout.
- Support English and Simplified Chinese preview controls, coordinate labels, status, commands and Settings descriptions.
- Retain native language completion, hover, signature help, diagnostics, source navigation and color editing.
- Provide Windows x64 and Linux x64 Marketplace packages under the `Hyacine` publisher with bundled native services, a PNG icon, documentation links and dependency licenses.
- Package the extension license as `LICENSE.txt` and audit asset content types to fix Marketplace upload validation.

本次预发布提供实时预览、标尺、鼠标坐标、中英文界面及错误恢复，沿用原有语言服务和选色器；商店包支持 Windows x64 和 Linux x64。
