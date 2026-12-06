# Using the CLI

Validate, inspect and export figures and look up command options.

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

## CLI options

### Workflow

The [CLI entry point](../../crates/laymesh-cli/src/main.rs) has three document commands and a language-server command:

```text
laymesh validate <file.lay|file.laydoc> [--warnings show|hide]
laymesh animate <file.lay|file.laydoc> -o <output.mp4|gif>
laymesh inspect <file.lay|file.laydoc> --json [--warnings show|hide]
laymesh render <file.lay|file.laydoc> -o <output.svg|pdf|pptx|png|jpg|tif|webp|bmp|gif|ico|pnm|pbm|pgm|ppm|pam|tga> [--dpi <positive-number>] [--warnings show|hide]
```

Use `cargo run --release --locked -p laymesh-cli --` as the prefix in this workspace. `-o` and `--output` are equivalent; the extension selects the format; `--dpi` applies to raster exports, the PDF image cap and SVG/PDF/PPTX local image fallback (default 1200). `--config PATH` overrides project configuration; `--pdf-*` controls PDF image compression and preservation. See [export configuration](export.en.md). Successful validation prints dimensions and the **top-level** placement count. Successful rendering prints the output path. Warnings go to stderr without changing a success exit code of 0. Source/render errors exit 1, usage errors exit 2. The CLI renders to a temporary file before renaming to the destination, avoiding partial outputs on ordinary failures. See [actual stdout](../gallery/README.en.md).

### Limits and related topics

[dsl-reference](../language-reference.en.md) · [Plot objects and methods](plot-reference.en.md) · [Rust/WASM API](node.en.md#node-reference) · [Python API](python-reference.en.md)

### LSP / version / help

```sh
laymesh lsp --stdio
laymesh --version
laymesh --help
```

lsp runs a long-lived JSON-RPC server on stdin/stdout. Keep stdout reserved for protocol messages. --version/-V and --help/-h are standalone commands. --warnings show|hide overrides LAYMESH_WARNINGS; inspect retains all diagnostic data even if display is hidden.

Raster formats include PNG, JPEG, TIFF, WebP, BMP, GIF, ICO, PNM and TGA. See [Export formats and encoding options](export.en.md) for quality, compression, matte and WebP mode options.

### Animation and documents

.laydoc supports complete PDF, selected pages and numbered exports; non-PDF output requires --page or --all-pages. animate exports a continuous MP4/GIF timeline and needs FFmpeg. --time/--step currently export PNG snapshots only. See [Documents](documents.en.md) and [Animation export](animation-export.en.md).
