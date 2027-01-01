# Using the CLI

Validate, inspect and export figures and look up command options.

Use `--pptx-math-mode vector|auto|omml` to choose equation handling and `--pptx-embed-fonts` to include eligible static text fonts. `--max-pixels N` configures the raster pixel limit. CLI default `0` disables this limit.

<!-- example:examples/basic.lay -->

```lay
# One reusable image, placed twice with independent size and crop.
page = canvas(name="LayMesh basic", size=(180 mm, 120 mm), layout_dpi=96, background="#ffffff")

photo = image(src="assets/photo.png")
left = page.add(photo,size=(76 mm, auto), target=page.top_left, offset=(10 mm, 25 mm))
right = page.add(photo,size=(55 mm, auto), crop=box(offset=(0.5, 0), size=(0.5, 1)), target=left.top_right, offset=(9 mm, 0 mm))

label = text(content="One image, two placements", font_family="DejaVu Sans", font_size=12 pt)
page.add(label, target=page.top_left, offset=(10 mm, 8 mm))

frame = rect(size=(76 mm, 38 mm), fill="none", border_color="#202020", border_width=0.4 mm)
page.add(frame, target=left.top_left)

icon = image(src="assets/icon.svg")
icon_on_page = page.add(icon,size=(28 mm, auto), target=page.bottom_left, offset=(10 mm, -38 mm))

g = group()
dot = ellipse(size=(8 mm, 8 mm), fill="#00aa88")
dot_1 = g.add(dot, target=g.top_left)
g.add(dot, target=dot_1.top_right, offset=(3 mm, 0 mm))
page.add(g, target=icon_on_page.top_right, offset=(10 mm, 0 mm))

pointer = line(end_head=head(), dx=18 mm, dy=12 mm, line_width=0.6 mm, line_color="#202020")
page.add(pointer, target=right.bottom_left, offset=(2 mm, 5 mm))
```

![basic.lay preview](../../site/media/basic-960.webp)

Source · [basic.lay](../../examples/basic.lay) · Dependencies · [icon.svg](../../examples/assets/icon.svg), [photo.png](../../examples/assets/photo.png)

<!-- /example -->

## Workflow

Install a platform wheel following [installation](install.en.md). Run `python -m pip install laymesh` to install all features, or install a local wheel. Save the complete example in [installation](install.en.md) as `figure.lay`, then run:

```sh
laymesh validate figure.lay
laymesh render figure.lay -o figure.pdf
```

The main figure commands are:

```text
laymesh validate <file.lay|file.laydoc>
laymesh animate <file.lay|file.laydoc> -o <output.mp4|gif>
laymesh inspect <file.lay|file.laydoc> --json
laymesh render <file.lay|file.laydoc> -o <output.svg|pdf|pptx|png|jpg|tif|webp|bmp|gif|ico|pnm|pbm|pgm|ppm|pam|tga> [--dpi <number>]
```

`python -m laymesh` invokes the same CLI. Source developers build with `cargo build --release --locked -p laymesh-cli` and invoke `target/release/laymesh` (`laymesh.exe` on Windows), or prefix commands with `cargo run --release --locked -p laymesh-cli --`. `validate` checks source and assets without writing an output file. `render` performs the same checks and then writes the requested file. Errors return a nonzero status and include the source file, line, column, and reason.

`inspect --json` reports data rectangles, axis mappings, transforms and warnings. validate, inspect and static render support `--warnings show|hide`; the explicit flag overrides `LAYMESH_WARNINGS`, which defaults to `show`. Hiding warnings does not suppress errors or remove diagnostics from inspection JSON.

## Limits and related topics

[Export formats and resolution](export.en.md) · [Inspection and warnings](diagnostics.en.md)

## Animation and documents

.laydoc supports complete PDF, selected pages and numbered exports; non-PDF output requires --page or --all-pages. animate exports a continuous MP4/GIF timeline and needs FFmpeg. --time/--step currently export PNG snapshots only. See [Documents](documents.en.md) and [Animation export](animation-export.en.md).

<a id="cli-reference"></a>
<a id="reference"></a>

## Complete CLI option reference

The [CLI entry point](../../crates/laymesh-cli/src/main.rs) provides 7 subcommands covering validation, inspection, static/web export, animation export, FFmpeg management, and editor services:

```text
laymesh validate <file.lay|file.laydoc> [--page N] [--config FILE] [--warnings show|hide]
laymesh inspect <file.lay|file.laydoc> --json [--page N] [--config FILE] [--warnings show|hide]
laymesh render <file.lay|file.laydoc> -o <output.svg|pdf|pptx|png|jpg|tif|webp|bmp|gif|ico|pnm|pbm|pgm|ppm|pam|tga|zip.html|zip> [options...]
laymesh render <file.lay|file.laydoc> -o frame.png --time SECONDS|--step N [--width N] [--page N]
laymesh animate <file.lay|file.laydoc> -o <output.mp4|gif> [animation options...]
laymesh ffmpeg status|install [--file SOURCE] [--config FILE] [--format mp4|gif] [--json] [--yes]
laymesh lsp --stdio
laymesh preview --stdio
laymesh desktop [PATH]                                   # requires laymesh[desktop]
laymesh --version | --help
```

Use `cargo run --release --locked -p laymesh-cli --` as the prefix in this workspace. `-o` and `--output` are equivalent; the output extension selects the format. Successful validation prints canvas dimensions and the **top-level** placement count; successful rendering prints the output path. Warnings go to stderr with exit code `0`; source/render errors exit `1`, usage errors exit `2`. Output is written via a temporary file and renamed atomically to avoid partial files on failure. See [actual stdout](../gallery/README.en.md).

### General and multi-page options

| Option | Commands | Meaning and values |
| --- | --- | --- |
| `-o`, `--output <PATH>` | `render`, `animate` | Destination path; file extension determines the output format |
| `--config <FILE>` | `validate`, `inspect`, `render`, `animate`, `ffmpeg` | Project JSON export config path, overriding automatic discovery |
| `--warnings <show\|hide>` | `validate`, `inspect`, `render`, `animate` | Show or hide warnings (defaults to `LAYMESH_WARNINGS`, then `show`); `inspect --json` always retains full diagnostics |
| `--page <N>` | `validate`, `inspect`, `render`, `animate` | 1-based page number for `.laydoc` (single-page `.lay` accepts only `1`) |
| `--all-pages` | `render` | Export every page of a `.laydoc` as numbered files |

### Raster and common encoding options (`render`)

| Option | Formats | Meaning and values |
| --- | --- | --- |
| `--dpi <number>` | All rasters, PDF image cap, SVG/PPTX local fallbacks | Positive export DPI (default `1200`) |
| `--quality <number>` | JPEG (`1–100`), WebP (`0–100`) | Encoding quality |
| `--compression <mode>` | PNG (`fast\|default\|best`), TIFF (`none\|lzw\|deflate\|packbits`) | Lossless compression preset |
| `--background <#RRGGBB>` | Opaque or matted raster outputs | Background matte color |
| `--webp-lossless <true\|false>` | WebP | Enable lossless WebP encoding |
| `--webp-method <0–6>` | WebP | Compression effort level (higher is slower and smaller) |
| `--webp-alpha-quality <0–100>` | WebP | Alpha plane quality |
| `--webp-near-lossless <0–100>` | WebP | Near-lossless preprocessing level |

### PDF image policy options (`render`)

| Option | Values / default | Meaning |
| --- | --- | --- |
| `--pdf-image-compression` | `auto\|lossless\|jpeg` | Embedded PDF raster image compression policy |
| `--pdf-jpeg-quality` | `1–100` | JPEG quality when recompressing PDF images |
| `--pdf-downsample` | `true\|false` | Downsample high-resolution rasters to the `--dpi` cap |
| `--pdf-recompress-jpeg` | `true\|false` | Allow re-encoding source JPEG streams |
| `--pdf-preserve-16bit` | `true\|false` | Preserve 16-bit color precision where supported |
| `--pdf-preserve-alpha` | `true\|false` | Preserve image alpha channels in PDF |
| `--pdf-alpha-background` | `#RRGGBB` | Matte color when alpha preservation is disabled |
| `--pdf-auto-palette-limit` | `0–16384` | Unique-color cap used by `auto` mode to classify graphics for lossless encoding |
| `--pdf-auto-flatness-threshold` | `0–1` | Flat-pixel ratio threshold used by `auto` mode to select lossless encoding |

### Offline HTML / ZIP presentation options (`render`)

| Option | Values | Meaning |
| --- | --- | --- |
| `--html-editable` | Flag | Include the interactive editor workspace and source files in `.zip.html` / `.zip` |
| `--html-embed-fonts` | Flag | Embed used font files into the offline package |
| `--html-image-compression` | `auto\|original\|lossless` | Image compression policy inside the web package |
| `--html-image-quality` | `1–100` (default `85`) | Lossy image quality inside the web package |

### JPEG preview sidecar options (`render`)

| Option | Values | Meaning |
| --- | --- | --- |
| `--preview-output <preview.jpg>` | File path | Write a JPEG preview from the same native compilation (can be used without `-o`) |
| `--preview-dpi <number>` | Positive number | Preview DPI (Notebook default `192`) |
| `--preview-quality <1–100>` | `1–100` | Preview JPEG quality |
| `--preview-background <#RRGGBB>` | `#RRGGBB` | Preview matte color for transparent regions |
| `--preview-page <N>` | 1-based page number | Select which `.laydoc` page is rendered to `--preview-output` |

### Animation export and snapshot options (`animate` / `render --time|--step`)

| Option | Commands | Meaning and values |
| --- | --- | --- |
| `--time <SECONDS>` / `--step <N>` | `render` | Export a single-frame PNG snapshot at the given timeline time or step |
| `--width <2–8192>` | `animate`, `render --time\|--step` | Output pixel width (MP4 default `1920`, GIF default `960`) |
| `--fps <0–120>` | `animate` | Frame rate (MP4 default `30`, GIF default `20`) |
| `--reduced-motion <reduce\|no-preference>` | `animate` | Simulate CSS `prefers-reduced-motion` preference |
| `--media <screen\|print>` | `animate` | Simulate CSS media type (default `screen`) |
| `--crf <0–51>` | `animate` (MP4) | H.264 Constant Rate Factor (default `18`; lower is higher quality) |
| `--preset <ultrafast\|...\|veryslow>` | `animate` (MP4) | Encoder speed preset (default `medium`) |
| `--background <#RRGGBB>` | `animate` | Background matte color for frames (default `#ffffff`) |
| `--yes` | `animate`, `ffmpeg install` | Non-interactive consent for managed FFmpeg installation |

### FFmpeg management and editor services (`ffmpeg` / `lsp` / `preview`)

| Command / option | Purpose |
| --- | --- |
| `laymesh ffmpeg status [--file SOURCE] [--config FILE] [--format mp4\|gif] [--json]` | Offline probe for available FFmpeg path, version and platform download metadata |
| `laymesh ffmpeg install [--file SOURCE] [--config FILE] [--format mp4\|gif] [--json] [--yes]` | Download and verify the pinned managed FFmpeg build; frontend integrations also accept `--progress-json`, `--cancel-file`, and `--settings-stdin` |
| `laymesh lsp --stdio` | Long-lived JSON-RPC language server on stdin/stdout (completion, hover, diagnostics, navigation, rename) |
| `laymesh preview --stdio` | Native incremental preview and export protocol server for VS Code and editors (stdout reserved for protocol frames) |
| `laymesh desktop [PATH]` | Launch native [LayMesh Desktop](desktop.en.md) via the Python CLI (requires `laymesh[desktop]`; run `laymesh-desktop --install-shortcut [--register-files]` or `--uninstall-shortcut` to manage shortcuts and file associations) |
| `laymesh --version` (`-V`) / `--help` (`-h`) | Print version or CLI usage |

See [Export formats and encoding options](export.en.md) for JSON configuration precedence and format-specific constraints.

### Limits and related topics

[Language reference](../language-reference.en.md) · [Plot objects and methods](plot-reference.en.md) · [Rust/WASM API](node.en.md#node-reference) · [Python API](python-reference.en.md) · [Inspection and warnings](diagnostics.en.md)

## Figures in Typst

Install the Typst CLI on PATH (tested with 0.14.2). Run `laymesh typst init main.typ` for a standalone inline example. It refuses to replace an existing document. All commands install `@local/laymesh:0.13.1` in the user package directory as needed. You can also run `laymesh typst install` explicitly.

Define `lay` in the entry file to resolve paths from its directory. This example references `figs/curve.lay` and `plots/bars.lay`, then plots an inline figure.

````typ
#import "@local/laymesh:0.13.1"
#let lay = laymesh.bind(file => read(file, encoding: none))
#set page(width: 200mm, height: auto, margin: 12mm)
#set text(size: 10pt)
= LayMesh figures in Typst
#grid(columns: (85mm, 85mm), gutter: 6mm,
  figure(lay("curve"), caption: [Fitted response.]),
  figure(lay("plots/bars.lay"), caption: [Group means from CSV.]),
)
#v(6mm)
#figure(lay("inline", body: ```lay
p = canvas(size=(85mm, 42mm), font_family="DejaVu Sans")
g = plot(size=(85mm, 42mm), x=axis(label="Time (s)"), y=axis(label="Signal"))
g.line(x=[0,1,2,3,4], y=[1,3,2,5,4], color="#0072B2", line_width=1.3pt)
p.add(g)
```), caption: [Inline LayMesh source.])
````

- `laymesh typst sync main.typ` updates figures only. Use `watch` to track saved Typst files, figure sources and recorded dependencies alongside Tinymist or `typst watch`.
- `laymesh typst build main.typ` updates figures and compiles `main.pdf`. Only one writer can run per directory. Stop the terminal or VS Code watcher first, or use the extension’s build command.
- `laymesh typst rebuild main.typ` forces a redraw before compiling. Use it after replacing system fonts.
- `laymesh typst archive main.typ` uses `pdftocairo` to stage temporary SVGs and Typst to export `main-a2b.pdf`. Figure text may become outlines.

Each `lay_cache_<id>.pdf` sits beside the external source or the entry document for inline code. XMP stores relative dependency paths and checksums. Direct `typst compile` checks the source and recorded data for accidental changes. Use `build` to check the native engine and settings and regenerate stale figures. Run `sync` to replace missing PDFs. Move unrelated files out of the way first. You can manually remove unused PDFs.

Use 1–70 ASCII letters, digits, hyphens or underscores per ID. External IDs come from the filename without `.lay`. You can reference both `a/figure.lay` and `b/figure.lay`. Each produces `lay_cache_figure.pdf` in its own directory. IDs must be unique (ignoring case) only for distinct figures that write to the same directory. Repeated references to one file render once. Entry files in one directory should reserve different IDs for different inline figures. Keep sources and assets under the entry directory and use forward slashes. Discovery uses placeholder images, so avoid choosing figures based on final image dimensions or page numbers.
