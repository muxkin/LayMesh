# LayMesh

**Draw publication-grade scientific figures with readable code and physical dimensions.** Compose native data plots, microscopy/photo panels, vector shapes, typography, LaTeX math, and audio/video in one editable project, then export to vector PDF/SVG, high-DPI rasters, editable PPTX, offline HTML decks, or video.

[Online Docs](https://muxkin.github.io/LayMesh/en/) · [Quickstart](docs/topics/install.en.md) · [Language reference](docs/language-reference.en.md) · [中文](README.md)

![LayMesh composite scientific figure](site/media/showcase-1920.webp)

[View double-column composite figure source](examples/showcase.lay) (180 × 116 mm: mechanism schematic · calibrated micrograph zoom · kinetics with confidence bands · 2D free-energy contours)

<a id="quick-start"></a>

## 1-Minute Quickstart

Install the [VS Code extension](https://marketplace.visualstudio.com/items?itemName=Hyacine.laymesh-language) (or download a platform VSIX from [Releases](https://github.com/muxkin/LayMesh/releases/latest); each package bundles the native Rust engine with no Python/Rust/npm required). Save the following as `figure.lay` and run **LayMesh: Open Preview**:

<!-- example:examples/quickstart.lay static -->

```lay
canvas(size=(88 mm, 62 mm), background="#ffffff", font_family="DejaVu Sans")

t_fit = [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4, 4.5, 5, 5.5, 6]
y_fit = [0.00, 0.21, 0.38, 0.51, 0.61, 0.70, 0.76, 0.81, 0.85, 0.88, 0.91, 0.93, 0.94]
y_lo  = [0.00, 0.16, 0.32, 0.45, 0.55, 0.64, 0.71, 0.76, 0.80, 0.84, 0.87, 0.89, 0.91]
y_hi  = [0.03, 0.26, 0.44, 0.57, 0.67, 0.76, 0.81, 0.86, 0.90, 0.92, 0.95, 0.97, 0.97]
t_exp = [0, 1, 2, 3, 4, 5, 6]
y_exp = [0.02, 0.36, 0.63, 0.74, 0.87, 0.90, 0.95]
y_err = [0.03, 0.05, 0.05, 0.04, 0.04, 0.03, 0.03]

p = plot(
  size=(86 mm, 59 mm),
  plot_area=box(offset=(14 mm, 5 mm), size=(68 mm, 41 mm)),
  frame=box,
  style=plot_style(font_size=7.5 pt, tick_font_size=7 pt, label_font_size=8 pt, grid_color="#e2e8f0"),
  x=axis(label="Time $t$ (s)", range=(-0.3, 6.3), ticks=[0, 1, 2, 3, 4, 5, 6], grid=major),
  y=axis(label="Normalized signal $I/I_0$", range=(-0.06, 1.08), ticks=[0, 0.2, 0.4, 0.6, 0.8, 1.0], grid=major),
)
p.band(x=t_fit, lower=y_lo, upper=y_hi, fill="#0072B2", opacity=0.16)
p.line(x=t_fit, y=y_fit, color="#0072B2", line_width=1.1 pt, label="Exponential fit")
p.errorbar(x=t_exp, y=y_exp, yerr=y_err, color="#162d42", line_width=0.6 pt)
p.scatter(x=t_exp, y=y_exp, color="#ffffff", marker=circle, marker_size=3 pt,
          marker_border_color="#162d42", marker_border_width=0.8 pt, label="Experiment")
p.legend(position=bottom_right, font_size=7 pt, background="#ffffff",
         border_color="#dbe4ee", border_width=0.45 pt, padding=1.3 mm)

chart = add(p, offset=(1 mm, 1.5 mm))
add(text("$I(t) = 1 - e^{-t/\tau},\ \tau = 2.1\,\mathrm{s}$", font_size=7.2 pt, color="#162d42"),
    anchor=top_left, target=chart.plot_top_left, offset=(2.5 mm, 2 mm))
```

![quickstart.lay preview](site/media/quickstart-960.webp)

Source · [quickstart.lay](examples/quickstart.lay)

<!-- /example -->

You can also omit `canvas(...)` and call `add(...)` directly (auto-creating a transparent `160 × 90 mm`, 300 DPI canvas), or name it via `page = canvas(...)` + `page.add(...)`. Bare geometry values default to `mm`; font sizes and stroke widths default to `pt`. Export DPI is independent of `layout_dpi`.

## CLI, Python & Jupyter

Requires Python 3.10+; platform wheels bundle the native Rust engine and math fonts:

```sh
python -m pip install laymesh
laymesh validate figure.lay
laymesh render figure.lay -o figure.pdf
laymesh render figure.lay -o figure.png --dpi 300
```

```python
from laymesh import render_file

render_file("figure.lay", output="figure.pdf")
```

In Jupyter Notebook, run `%load_ext laymesh.ipython` to use `%laymesh` and `%%laymesh` with direct NumPy/pandas data binding and Matplotlib Figure import.

<a id="what-you-can-make"></a>
<a id="image-cropping"></a>
<a id="anchors"></a>
<a id="paths-and-fusion"></a>
<a id="formulas-and-notebook-output"></a>
<a id="native-scientific-plots"></a>
<a id="current-scope"></a>

## Figures in Typst

Install the Typst CLI and run these commands in an empty directory. You get a document with an inline plot, its `lay_cache_inline.pdf` and the compiled `main.pdf`.

```sh
laymesh typst init main.typ
laymesh typst build main.typ
```

To include `figs/curve.lay` in an existing `main.typ`, add this snippet and run the build command above.

```typ
#import "@local/laymesh:0.13.1"
#let lay = laymesh.bind(file => read(file, encoding: none))
#figure(lay("curve", width: 85mm), caption: [Response])
```

Run `laymesh typst watch main.typ` for updates on save. The VS Code extension starts a watcher automatically in trusted workspaces. See the [full example](examples/typst/main.typ) and [CLI guide](docs/topics/cli.en.md).

## Documentation map

| Section | Guides |
| --- | --- |
| First steps | [Installation](docs/topics/install.en.md) · [Desktop studio](docs/topics/desktop.en.md) · [First layout](docs/topics/first-layout.en.md) · [First plot](docs/topics/first-plot.en.md) |
| Layout and plots | [Placement and anchors](docs/topics/anchors.en.md) · [Plotting overview](docs/topics/plot-reference.en.md) · [Align data rectangles](docs/topics/plot-area.en.md) |
| Figure recipes | [Multipanel figures](docs/topics/recipe-multipanel.en.md) · [Microscopy plates](docs/topics/recipe-microscopy.en.md) · [Schematics](docs/topics/recipe-schematic.en.md) · [Python data](docs/topics/recipe-python-data.en.md) · [Presentations](docs/topics/recipe-deck.en.md) |
| Gallery | [All categories](docs/gallery/README.en.md) · [Scientific plots](docs/gallery/plots.en.md) · [Complete projects](docs/gallery/comprehensive.en.md) |
| Interactive catalogs | [Style libraries](docs/topics/style-libraries.en.md) · [97 animations](docs/topics/animation-catalog.en.md) · [Object effects](docs/topics/art-effects.en.md) · [Gradient comparison gallery](https://muxkin.github.io/LayMesh/gradient-gallery.html) |
| Reference | [Language](docs/language-reference.en.md) · [API and parameters](docs/topics/interface-reference.en.md) · [Export](docs/topics/export.en.md) · [Release notes](docs/topics/release-notes.en.md) · [Documentation index](docs/README.en.md) |

## Coding agent skill

The [LayMesh skill](.agents/skills/laymesh/SKILL.md) includes complete figure templates, a diagnostic reference and an offline API lookup tool. For another project, copy the complete `.agents/skills/laymesh/` directory into that project's `.agents/skills/` for Codex, `.claude/skills/` for Claude Code, or `.cursor/skills/` for Cursor. Run the lookup from the copied directory:

```sh
python scripts/lookup_api.py plot.bar
```

## Building from Source

Requires **Rust 1.93.1** and Python 3.11+:

```sh
cargo build --release --locked -p laymesh-cli
python -m pip install -e './python'
cargo test --workspace --locked
python -m unittest discover -s python/tests -v
```

Docs verification and static site build: `python scripts/check-docs.py` and `python scripts/build-docs.py` (see [site/README.en.md](site/README.en.md)).

LayMesh is released under the [MIT License](LICENSE). Third-party dependency, font, and palette licenses are listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
