# Export formats and resolution

Choose vector or raster formats, control resolution and package an offline presentation.

[Offline HTML / ZIP playback and editing](#web-export) · [Cross-backend capability matrix](#backend-matrix)

<a id="backend-matrix"></a>

## Cross-backend capability and fallback matrix

All export backends share the same Rust `Scene → DisplayList` pipeline. Use this matrix to compare vector preservation, selectable text, effects, media, and playback capabilities when choosing an output format:

| Capability | PDF (`krilla`) | SVG | PPTX (`DrawingML`) | Rasters (`PNG/TIFF/WebP/JPEG`) | Offline (`.zip.html`) | Video / GIF (`MP4/GIF`) | Desktop (`.lmpk`) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Vector geometry** | Native vectors | Editable vector paths | Native editable shapes | Rasterized at `--dpi` | WASM live viewport rendering | Rasterized per frame at `--width` | 4K WebGL2 live rendering |
| **Ordinary text** | Embedded fonts, selectable | Selectable `<text>` | Editable text boxes (optional embedding, `W_PPTX_FONT`) | Rasterized | Outlined glyphs (optional `--html-embed-fonts`) | Rasterized | Live system-font rendering |
| **LaTeX math formulas** | Vector glyphs + `ActualText` selectable semantics | Vector paths | Vector outlines or OMML | Rasterized | Vector outlines | Rasterized | Live vector rendering |
| **16-bit color & alpha** | Preserves 16-bit & alpha (configurable) | 8-bit sRGB + alpha | 8-bit sRGB + alpha | PNG/TIFF support 16-bit & alpha; JPEG opaque | 8-bit sRGB + alpha | Opaque matte (`--background`) | Live alpha compositing |
| **Shadow / glow / soft-edge / reflection / 3D** | Local high-DPI `vello_cpu` tiles; subject stays vector | Local high-DPI PNG; subject stays vector | Local high-DPI PNG fallback; subject stays editable | Native bit-exact `vello_cpu` | `vello_cpu` WASM + WebGL2 | Native frame-by-frame `vello_cpu` | Native `vello_cpu` + WebGL2 |
| **Conic / repeating gradients & layered backgrounds** | Exact high-DPI `vello_cpu` tiles | Local high-DPI PNG for complex gradients | Native linear gradients; local fallback for complex paints | Native exact rendering | Native exact rendering | Native exact rendering | Native exact rendering |
| **Multi-page `.laydoc`** | Native multi-page PDF | Requires `--page` or `--all-pages` | Native multi-slide deck | Requires `--page` or `--all-pages` | Full deck + 125 GL Transitions | Continuous multi-page + transitions | Full deck + 60 Hz VRAM GL Transitions |
| **Stepped animation & interactivity** | Static final state (or `--time`/`--step` PNG snapshot) | Static final state | Static slides | Static final state (PNG supports `--time`/`--step`) | Full stepped playback, presenter view & optional live editing | Continuous timeline export (needs FFmpeg) | Full live studio + dual-screen presenter console |
| **Video & audio media** | Static poster frame | Static poster frame | Native embedded media playback (`W_PPTX_MEDIA` if effects omitted) | Static poster frame | Native browser media sync | FFmpeg muxed video + audio tracks | Native media & dual-screen sync |
| **Recommended use** | Journal submission, print, archival | Post-editing in vector tools, web figures | Collaborator handoff in PowerPoint | Raster journal specs, thumbnails, microscopy | Zero-install sharing & interactive talks | Supplementary videos, social clips | Local authoring & live multi-monitor talks |

<!-- example:examples/export/pptx-editable.lay -->

```lay
# CLI trial: ordinary text and geometry remain editable in PowerPoint.
page = canvas(name="Editable PPTX trial", size=(180 mm, 120 mm), background="#ffffff")
page.add(text("LayMesh / PPTX", font_family="DejaVu Sans", font_size=20 pt,
              color="#203864"), offset=(10 mm, 8 mm))
page.add(text("可编辑文字与矢量公式", font_family="Noto Sans CJK SC", font_size=14 pt,
              color="#203864"), offset=(10 mm, 22 mm))
page.add(text(spans=[span("Regular ", color="#203864"),
                    span("bold", font_weight=700, color="#b24d26"),
                    span(" / italic", font_style=italic, color="#087f8c")],
              font_family="DejaVu Sans", font_size=12 pt), offset=(10 mm, 34 mm))
page.add(formula(source=r"\int_0^1 x^2\,dx=\frac{1}{3}", font_size=20 pt,
                 style=display), offset=(105 mm, 19 mm))

inner = group()
inner.add(ellipse(size=(16 mm, 16 mm), fill="#f2ab47", border_width=0))
outer = group()
plate = outer.add(rect(size=(45 mm, 24 mm), fill="#d8f0ec", border_color="#087f8c",
                       border_width=0.4 mm))
outer.add(inner, anchor=center, target=plate.center)
page.add(outer, size=(54 mm, 28.8 mm), rotation=-12 deg, offset=(12 mm, 55 mm))
page.add(line(dx=45 mm, dy=0 mm, line_dash=[2 mm, 1 mm], line_width=0.6 mm,
              line_color="#203864", end_head=head()), offset=(13 mm, 91 mm))
page.add(image(src="../effects/alpha-ring.png"), size=(24 mm, 24 mm),
         rotation=15 deg, opacity=0.65, offset=(80 mm, 56 mm))

# The linear gradient is native; only the shadow layer needs PNG fallback.
warm = linear_gradient(stops=[(0, "#fff0ce"), (1, "#ad3462")])
page.add(rect(size=(35 mm, 20 mm), fill=warm, border_width=0), offset=(127 mm, 53 mm))
page.add(rect(size=(35 mm, 14 mm), fill="#3782d6", border_width=0,
              effects=[shadow(blur=1 mm, offset=(1 mm, 1 mm))]), offset=(127 mm, 85 mm))
```

![pptx-editable.lay preview](../../site/media/export-pptx-editable-960.webp)

Source · [pptx-editable.lay](../../examples/export/pptx-editable.lay) · Dependencies · [alpha-ring.png](../../examples/effects/alpha-ring.png)

<!-- /example -->

## Export formats

The CLI, Python, Jupyter and VS Code share one native exporter. The file extension selects the format; `.jpg/.jpeg` and `.tif/.tiff` are equivalent. `.pnm` exports RGBA PAM.

```sh
laymesh render figure.lay -o figure.png --dpi 300 --compression best
laymesh render figure.lay -o figure.jpg --dpi 300 --quality 95 --background "#ffffff"
laymesh render figure.lay -o figure.tif --dpi 600 --compression deflate
laymesh render figure.lay -o figure.webp --dpi 300 --webp-lossless false --quality 90 --webp-method 6 --webp-alpha-quality 100
```

| Format | Options and defaults | Transparency and density |
| --- | --- | --- |
| SVG | No raster encoding options | Vector graphics, physical page size and transparency |
| PPTX | `dpi` controls local PNG fallback only; default 1200 | One slide or an equal-size document deck; embedded media and editable text boxes and vector shapes; optional full font embedding |
| PDF | `pdf_image_compression=auto`, `pdf_jpeg_quality=90`, `pdf_downsample=true` | Vector text/formulas; JPEG or lossless Flate images, never WebP |
| PNG | `compression=fast/default/best`, default `default` | RGBA; records DPI metadata |
| JPEG | `quality=1–100`, default 90; `background="#ffffff"` | Alpha is composited over the matte; records DPI metadata |
| TIFF | `compression=none/lzw/deflate/packbits`, default `lzw`; all lossless | Single-page RGBA, straight alpha; records DPI metadata |
| WebP | `webp_lossless=true`; `quality=0–100`; `webp_method=0–6`, default 4 | RGBA; quality/effort defaults to 100 for lossless, quality 90 for lossy; preserves alpha |
| BMP | No extra options | RGBA; records DPI metadata |
| GIF | `background="#ffffff"` | One frame, up to 256 colors; fully transparent pixels retained, partial alpha composited over matte |
| ICO, TGA | No extra options | RGBA; ICO dimensions up to 256 px; uncompressed TGA |
| PAM, PNM | No extra options | RGBA PAM, preserving alpha |
| PPM, PGM, PBM | `background="#ffffff"` | Composited RGB, grayscale or binary; PBM grayscale threshold 128 |

Every raster format accepts `--dpi`: a positive number up to 25400. CLI, Python/Jupyter and VS Code default to 1200 DPI when omitted. PDF accepts DPI as its image downsampling cap and gradient fallback resolution. SVG also accepts DPI for local gradient fallback; vector layout and paths retain their original dimensions. Each pixel dimension is `round(mm × DPI / 25.4)`, at least 1; the pixel budget is 100000000. DPI does not change layout, type sizes or `layout_dpi`. PNG/JPEG/TIFF/BMP record density metadata; other formats use DPI to set pixel dimensions. JPEG/GIF/TGA have a 65535 px per-axis limit, WebP 16383 px.

WebP also accepts `--webp-alpha-quality 0–100` (default 100; lowering requires lossy mode), and `--webp-near-lossless 0–100` (lossless mode only, default 100, fully lossless). Higher `method` spends more encoding time, usually reducing size; higher lossy `quality` improves visual quality. In lossless mode, `quality` controls compression effort. Near-lossless values below 100 permit approximate RGB samples while retaining alpha. See the [WebP encoder documentation](https://developers.google.com/speed/webp/docs/api).

Native raster exports are **8-bit sRGB RGB/RGBA**. Sixteen-bit inputs retain precision and their intensity range during decoding, ICC conversion, cropping and intermediate PNG generation; final page rasterization is 8-bit. TIFF output does not claim native 16-bit precision. Embedded SVG/PDF assets retain the existing color and alpha pipeline; see [image formats](images.en.md).

## Editable PPTX export

Basic PPTX export requires LayMesh 0.5.0 or later. For equation modes, check that `laymesh --help` lists `--pptx-math-mode`.

The canvas `background` becomes the slide background. Solid colors and supported gradients use native fills. Complex paints can become background images. Use an explicit rectangle only for a selectable overlay.

| `--pptx-math-mode` | Behavior |
| --- | --- |
| `vector` (default) | Preserve outlines and fixed equation appearance. |
| `auto` | Write supported expressions as Office Math. Keep other expressions as graphics and report `W_PPTX_MATH`. |
| `omml` | Require editable equations. Fail on unsupported constructs or effects. |

Each OMML object includes a single vector shape for compatible display. Apps using this fallback show the equation without exposing its math structure. Conversion handles common fractions, radicals, scripts, sums, integrals, matrices and cases as complete expressions. Some commands and nonuniform transformations are unsupported. Check inline spacing, limits and bounds in the receiving app because its local math font can change layout. Ordinary text boxes also depend on local fonts.

```sh
laymesh render examples/export/pptx-editable.lay -o equations.pptx --pptx-math-mode auto
```

Project defaults (`.laymesh.json`)

```json
{"export":{"pptx":{"math_mode":"auto"}}}
```

Python `render_file(..., pptx_math_mode="omml")` · VS Code `laymesh.export.pptx.mathMode`.

```sh
laymesh render examples/export/pptx-editable.lay -o figure.pptx
laymesh render figure.lay -o figure.pptx --dpi 300
```

Each source produces one slide with the original physical canvas dimensions, background and drawing order. Ordinary multiline text and Markdown with supported glyph runs share one editable box per text object. Explicit breaks create paragraphs. The receiving application can reflow soft wraps. Auto-fit stays off. Inline formulas, missing glyphs and transformed artwork may require separate objects. Formulas default to grouped vector outlines. Rectangles, rounded rectangles, ellipses and straight lines use native DrawingML presets. Representable custom paths share editable fill and line properties, including width, color, dash, join and symmetric cap styles. Anisotropic strokes, shifted dash patterns and decorated endpoints retain exact vector outlines. Explicit source groups and formula groups survive; layout/SVG wrapper groups are removed. Plots retain their constituent shapes and text rather than becoming native data charts.

PNG/JPEG assets stay independent picture resources, shared when reused. Rectangular crops, rounded shapes and arrows support image fills with `contain`, `cover` and `stretch`, rotation, scaling and reflection without raster fallback. A `contain` fill with empty margins uses an editable shape with image fill, preserving those margins in LibreOffice as well. Image fills also use the shape’s actual aspect ratio in native SVG/PDF/raster exports. Linear gradients with constant stop opacity map to editable gradient fills. Radial gradients, varying stop opacity, textures, complex clipping/masks, filters, overlapping group opacity, multi-contour even-odd fills and unrepresentable text/picture transforms rasterize only the smallest complete subtree as a transparent PNG. Normal raster fallback is silent; technical reasons are retained in exported object names. Effect lowering can preserve the subject as vectors while rasterizing only its shadow layer.

`--dpi` controls fallback pixels only, defaults to 1200 and supports `export.pptx.dpi` configuration. It never changes slide size. Fallback images follow the export pixel budget. `quality`, `compression`, `background`, `pdf_*` and `webp_*` options are rejected for PPTX. `--warnings hide` hides export warnings; failed exports preserve existing destination files.

Font embedding is off by default. Enable it with `laymesh render slides.laydoc -o slides.pptx --pptx-embed-fonts`, project setting `export.pptx.embed_fonts=true`, Python `pptx_embed_fonts=True` or VS Code `laymesh.export.pptx.embedFonts`. Check that the license permits distribution in documents. The writer checks OS/2 fsType for editable embedding and includes each used static face in full once per deck. CJK fonts can add tens of MB. Restricted, variable and unavailable fonts are skipped with `W_PPTX_FONT`. This covers ordinary editable text. The receiving application chooses OMML math fonts.

Missing glyphs on the exporting machine still retain their original editable text; the presentation application determines their display through font substitution. `W_PPTX_FONT` lists the required installed families; substitution may alter text layout. Slide width and height must be within 25.4–1422.4 mm (1–56 inches). Transparent canvases use the presentation application's default slide background. CLI, Python/Jupyter and the VS Code format picker all support PPTX. LibreOffice rendering and round-trip checks must be distinguished from native PowerPoint verification.

[Complete example source](../../examples/export/pptx-editable.lay) · [Native geometry and picture-fit fixture](../../examples/export/pptx-native.lay) · [Compound stroke fixture](../../examples/export/pptx-strokes.lay)

## Python and Jupyter

```python
from laymesh import render_file
render_file("figure.lay", output="figure.pptx")
render_file("figure.lay", output="figure.jpg", dpi=300, quality=95, background="#ffffff")
render_file("figure.lay", output="figure.tif", dpi=600, compression="lzw")
render_file("figure.lay", output="figure.webp", dpi=300, webp_lossless=True,
            quality=100, webp_method=6, webp_near_lossless=100)
```

`render_source` accepts the same keyword arguments; encoding options require `output`. Both `%laymesh` and `%%laymesh` accept the same CLI flags. The Python API retains its SVG result; Notebook magics display a Rust CPU JPEG preview while the export uses the chosen codec.

PPTX exports display the same Rust CPU JPEG Notebook preview: use `%laymesh figure.lay -o figure.pptx` or `%%laymesh -o figure.pptx`. `dpi` affects local fallback only and defaults to 1200.

## VS Code

Run **LayMesh: Export Figure** from a `.lay` editor, or click **Export** in live preview. Choose the format and destination, then export directly. Raster defaults to 1200 DPI and TIFF to LZW. Change parameters in `laymesh.export.*` settings; project/global configuration also applies. Old dialog choices are no longer used. Export uses the current unsaved entry and opened imported buffers. No Python, Rust or npm installation is required. In remote windows, output is saved on the extension host machine.

## Diagnostics

Invalid, inapplicable and unknown options are rejected. CLI usage errors exit 2; layout, resource or encoding errors exit 1. All commands accept `--warnings show|hide`, overriding `LAYMESH_WARNINGS`. Rendering completes before a temporary file replaces the destination, preserving existing output on ordinary failures. Resource diagnostics retain source locations. `inspect --json` retains all warnings.

[CLI options](cli.en.md#reference) · [Python API](python-reference.en.md) · [Editors](editors.en.md)

## PDF image policy

Automatic mode samples at most 128 × 128 pixels. Images with at most 32 colors, or at least 90% approximately equal adjacent pixels (each RGB channel differs by at most 2), use lossless Flate. Other opaque 8-bit images use JPEG quality 90. No JPEG/PNG size comparison or duplicate candidate encoding is performed. Transparent and 16-bit images retain lossless encoding by default. Suitable original JPEG bytes are embedded directly when normalization, orientation, crop and resolution permit; `pdf_recompress_jpeg=true` forces recompression.

| PDF option | Default | Meaning |
| --- | --- | --- |
| `pdf_image_compression` | `auto` | `auto`, `lossless`, or `jpeg` |
| `pdf_jpeg_quality` | `90` | 1–100, for newly encoded JPEG |
| `pdf_downsample` | `true` | Only shrink; account for physical size, fit, crop and group scaling |
| `pdf_recompress_jpeg` | `false` | Permit original JPEG passthrough |
| `pdf_preserve_16bit` | `true` | Set false to allow 8-bit conversion |
| `pdf_preserve_alpha` | `true` | Set false to flatten transparency before encoding |
| `pdf_alpha_background` | `#ffffff` | Matte used when alpha preservation is disabled |
| `pdf_auto_palette_limit` | `32` | 0–16384 sampled colors |
| `pdf_auto_flatness_threshold` | `0.9` | 0–1 adjacent pixel flatness ratio |

Forced JPEG still honors enabled depth/alpha preservation and reports `W_PDF_LOSSLESS`. To permit JPEG for a transparent 16-bit image, disable both preservation options. The original file is untouched. All options are available as Python keywords, CLI flags (`--pdf-preserve-16bit false`, etc.) and VS Code settings. Export always uses normalized source pixels, independently of preview JPEG/WebP resources.

## JSON configuration

The nearest `.laymesh.json` above the source file supplies project defaults. `--config PATH` (Python `config=PATH`) selects an explicit project configuration. Global defaults use `$XDG_CONFIG_HOME/laymesh/config.json` on Linux (fallback `~/.config/laymesh/config.json`), `%APPDATA%/laymesh/config.json` on Windows, or `~/Library/Application Support/laymesh/config.json` on macOS.

Precedence, highest first: one-shot API/CLI parameters; explicitly set VS Code folder/workspace values; project configuration; explicitly set VS Code user values; global configuration; built-in defaults. Missing VS Code values do not mask project/global defaults. Configuration changes apply to preview and the next export.

```json
{
  "export": {
    "dpi": 1200,
    "pdf": {"pdf_image_compression": "auto", "pdf_jpeg_quality": 90,
            "pdf_preserve_16bit": true, "pdf_preserve_alpha": true},
    "jpeg": {"quality": 90, "background": "#ffffff"},
    "png": {"compression": "fast"}
  },
  "preview": {"jpeg_quality": 90, "webp_quality": 90, "webp_method": 0}
}
```

SVG uses DPI only for local raster fallback; its vector geometry stays resolution-independent. Format groups use canonical names (`jpeg`, `tiff`, `webp`, etc.) and exporter keyword names. Raster exports keep the 100000000-pixel limit; increasing DPI beyond it fails before allocating a page buffer.

Media playback and its Windows acceptance boundary are documented in [Video and audio](media.en.md).

<a id="web-export"></a>

## Offline HTML / ZIP playback and editing

Universal ZIP-HTML packages precompiled scenes, timelines, images and the player into one `.zip.html` file. Open it directly in a desktop browser, or extract its ZIP entries. Plain `.html` uses the same container. CanvasKit draws vector outlines at the current viewport and device pixel ratio.

```sh
laymesh render examples/animation/presentation.laydoc -o presentation.zip.html
laymesh render examples/animation/presentation.laydoc -o editable.zip.html --html-editable
laymesh render examples/animation/presentation.laydoc -o presentation.zip
```

Documents export all pages by default; `--page N` selects one page. Extract standard ZIP packages and serve `index.html` over HTTP. Universal files need neither a server, extension nor CDN.

Playback exports contain the drawing runtime, animation controls and static exporters. Editable exports add the source dependency graph, CodeMirror, compiler, language services, font requirements and bundled stylesheets. Completion, hover, signatures, diagnostics and definition navigation work offline. Import files to replace assets or add fonts. Edits pause playback and prepare every page; compilation errors retain the previous successful scene. Downloads produce updated editable files, playback files, or standard ZIP packages.

ZIP Deflate compresses scenes, sources, fonts and WASM. Images default to WebP quality 85, preserving pixel dimensions and transparency; larger encodings are discarded. `--html-image-compression auto|original|lossless` and `--html-image-quality 0–100` control the policy. There is no user-configured size cap; browser memory and ZIP implementation limits still apply. Complete CJK fonts can dominate editable package size.

Editable packages retain original project image files and logical paths for recompilation; playback resources are optimized separately. Lossless exports preserve RGB values under fully transparent pixels. Browser downloads retain the original encoding when lossless WebP encoding is unavailable.

```json
{"export":{"html":{"html_image_compression":"auto","html_image_quality":85,"html_editable":false,"html_embed_fonts":false}}}
```

Python render functions accept `.html/.zip` and corresponding `html_*` keyword options. HTML/ZIP does not accept output DPI. VS Code provides playback/editable HTML and ZIP choices; other controls live in `laymesh.export.html.*` settings.

Before building native distributions, run `python scripts/build-web-export.py` with the Rust WASM target and matching wasm-bindgen CLI installed. Native binaries embed the runtime. `LAYMESH_WEB_RUNTIME` explicitly overrides its ZIP for development.

Run `node scripts/test-web-export.cjs` with Playwright Chromium, Firefox and WebKit installed to produce size/timing JSON and screenshots. `window.__LAYMESH_WEB.metrics` records container recovery, unzip, display preparation, editing compilation, drawing, runtime/compiler/CanvasKit heap sizes and estimated resident cache size. These do not measure total browser-process or GPU memory; GPU draw times measure submission.

Editable exports open a light workspace with a file tree, closable source/resource tabs and a separate preview. Imported images open immediately over a transparency checkerboard with dimensions, byte size, path/reference copying, fit, zoom and pan. Choose Replace or Keep Both for name conflicts. Project fonts always remain resources. Unreferenced added assets can be saved with the precompiled scenes.

System fonts are excluded by default. Opt in with `--html-embed-fonts`, Python `html_embed_fonts=True`, project `export.html.html_embed_fonts` or VS Code `laymesh.export.html.embedFonts`. The HTML export panel offers the same option. Clicking Connect local fonts requests Local Font Access permission in supporting secure desktop Chromium/Edge contexts; unsupported browsers or denied access can import fonts. Only required or selected font bytes are read. Missing fonts preserve the last successful scene and require import or an explicit, saved substitution before recompilation. Precompiled playback needs no font permission.

Preview starts with the complete layout, with real viewport zoom/pan, millimeter rulers and coordinates. Present opens the shared `Presentation` session used by VS Code and the site, starting at the document's first page; its floating controls, auto hide, shortcuts and Escape behavior are shared. Exit restores the workspace page, viewport, focus and playback state. Downloads retain the `.zip.html` filename and Universal ZIP-HTML container; `.html` remains accepted. `node scripts/test-web-workspace.cjs` covers offline workspace, font policy and round trips in Chromium, Firefox and WebKit.

The font dialog separates **Original font → Replace with**. Search by Chinese/English family aliases, system names, style and PostScript name. The bundled dictionary avoids reading unrelated fonts; only required or selected font bytes are loaded. Selections remain drafts until **Confirm and apply**, which loads the selected faces and prepares the document once. Closing preserves the drafts. An unavailable replacement remains unresolved even when a saved binding exists.

The preview shares unit conversion and rulers with VS Code. Native horizontal and vertical scrollbars appear when the page exceeds the viewport. Retained pixels move immediately; a bounded worker queue restores sharp DPR pixels. Pan, zoom and scroll do not reinstall scenes or compile source. `pageInstalls` and `compiles` stay unchanged during viewport interaction. The cross-engine `scripts/test-web-fonts-viewport.cjs` covers foreign/localized font catalogs and retained motion.

### Workspace files and fonts

Editable HTML uses Headless Tree for nested folders, multi-selection, drag-and-drop moves and inline renaming. The plus button and contextual menus expose creation, file/directory import, cut/copy/paste, downloads and undoable deletion. Folder downloads are ZIP archives; empty folders persist in editable exports. Operations affect the embedded workspace only.

Moves and renames update statically resolvable resource references and relative paths inside moved sources. Dynamic paths and incomplete sources are listed for manual checking. The entry can be renamed or moved, but cannot be deleted. Generated resources and bundled libraries remain read-only. File-operation undo is separate from text undo; undo subsequent text edits before undoing a file operation.

Contextual menus cover the tree, tabs, editor, preview, presentation and text inputs, including Shift+F10. Clipboard restrictions fall back to instructions for the normal keyboard shortcuts.

Font catalogs no longer scan every font file for localized names. A bundled dictionary supplies common Chinese/English family aliases. Connecting local fonts loads only faces needed by the document. Importing the original font automatically resolves its requirement; choosing a different family requires an explicit replacement. Embedded fonts work without local font permission.

### Browser image and document export

Choose Export, a format, current/all pages and a filename, then save. Editable files retain all 15 formats: PDF, SVG, PPTX, PNG, JPEG, TIFF, WebP, BMP, static GIF, ICO, PAM/PNM, PPM, PGM, PBM and TGA. Playback files carry PDF, SVG, PNG, JPEG and TIFF, plus PPTX when media is present. All pages produce one multi-page PDF with original page sizes or one PPTX with matching page sizes and embedded media; other formats produce a ZIP of numbered per-page files. Editable HTML, playback HTML and standard ZIP remain available in the same panel.

Defaults match the editor: **1200 DPI** and **TIFF LZW**. Open Settings to change resolution, TIFF compression, PNG compression in editable files, JPEG quality and opaque backgrounds; the work retains these settings. Exports use the complete layout, independently of zoom, scrolling and animation time. ICO dimensions above 256 pixels and raster exports above 100,000,000 pixels produce an actionable error instead of silently reducing resolution.

SVG/PDF retain vectors and outline text without silently embedding system font files; Editable PDF uses pinned svg2pdf 0.13.0. Playback PDF uses jsPDF 4.2.1 and svg2pdf.js 2.8.1; unsupported masks, opacity groups and gradient blending use local high-DPI images, with technical details retained in export diagnostics. Both reuse CanvasKit for effects, retaining surrounding vector geometry. PPTX shares the native DrawingML exporter and retains editable text and shapes, with silent local raster fallbacks for complex clipping, masks and effects. Browser WebP is lossless. Advanced PDF image optimization, lossy WebP controls and MP4/animated GIF encoding remain native CLI/VS Code features.

PDF effects are tiled at the requested DPI, with independent shadow bounds and filter-input overlap; each RGBA tile has a 64 MiB input budget. Playback PDF stores solid-color effects as a color plus a grayscale soft mask, skips transparent regions and deduplicates resources. Pages and compressed tiles are transferred with acknowledgements instead of retaining all SVG pages and decoded images. Simple shape opacity remains vector; export diagnostics identify the page, object and reason for local fallback; normal fallback adds no visible warning. The dialog reports preparation, effect processing and PDF writing, and supports cancellation and retry. Editable export retains the full Rust/WASM converter and original codecs. Native VSIX, CLI, Python and Jupyter formats, options and PDF text semantics are unchanged. Re-export older offline files to include the fix.

Raster rendering, PNG/TIFF encoding, SVG assembly and editable PDF/PPTX export run in a cancellable worker. Playback JPEG uses the owning browser window encoder to avoid WebKit file-origin Blob read failures. The lightweight playback PDF converter uses the browser DOM and yields between pages; cancellation is checked between page conversions. All codecs are bundled offline. Supported browsers offer a save-location picker; others use downloads. Prepared pages export without font authorization or recompilation. Edited sources must compile successfully before export, so an error cannot silently export a stale scene. Playback files support static export too. Older HTML packages without static export controls must be recreated with LayMesh 0.6.3 or later.

### Package size and license inventory

SVG/PDF are assembled on demand from the retained drawing commands and shared image resources; offline pages no longer duplicate geometry and images in stored SVG snapshots. PDF reuses CanvasKit for effect-only transparent layers while svg2pdf keeps the subjects as vectors. The separate resvg filter renderer is not bundled. Playback reuses CanvasKit PNG encoding and the browser JPEG encoder and carries a small TIFF encoder; the full encoder WASM is limited to editable files. Saving an editable file as playback prunes the full codecs and their licenses using the same runtime manifest as native export. `python scripts/check-web-export-budget.py` enforces a conservative 300 KiB compressed increment including applicable licenses. Only the export codecs use a size-oriented Rust build profile; interactive rendering and compilation retain their performance profile.

`licenses/manifest.json` in the offline ZIP maps each runtime component to complete, original UTF-8 license and attribution texts by SHA-256. Byte-identical texts are stored once, and playback copies omit editor-only dependencies. VSIX and Python packages also deduplicate identical license files, retaining their original filenames in the inventory and `aliases.json`. No license terms or copyright notices are abbreviated.

Media-bearing playback packages also include PPTX export and its full encoder/licenses. All-page PPTX creates one deck with matching slide sizes and embedded media; the lightweight playback budget applies to packages without media. See [media](media.en.md).
