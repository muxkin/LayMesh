# LayMesh

**Draw publication-grade scientific figures with readable code and physical dimensions.** Compose native data plots, microscopy/photo panels, vector shapes, typography, LaTeX math, and audio/video in one editable project, then export to vector PDF/SVG, high-DPI rasters, editable PPTX, offline HTML decks, or video.

[Online Docs](https://muxkin.github.io/LayMesh/en/) · [Quickstart](docs/topics/install.en.md) · [Language reference](docs/language-reference.en.md) · [中文](README.md)

![LayMesh showcase](site/media/showcase-1920.webp)

[View showcase source](examples/showcase.lay)

<a id="quick-start"></a>

## 1-Minute Quickstart

Install the [VS Code extension](https://marketplace.visualstudio.com/items?itemName=Hyacine.laymesh-language) (or download a platform VSIX from [Releases](https://github.com/muxkin/LayMesh/releases/latest); each package bundles the native Rust engine with no Python/Rust/npm required). Save the following as `figure.lay` and run **LayMesh: Open Preview**:

```lay
canvas(size=(120 mm, 90 mm), background="#ffffff")

p = plot(
    size=(110 mm, 80 mm),
    frame=box,
    x=axis(label="Time (s)", range=(0, 3)),
    y=axis(label="Signal (a.u.)", range=(0, 5)),
)
p.line(x=[0, 1, 2, 3], y=[1, 3, 2, 4], marker=circle, color="#0072B2", label="Experiment")
p.legend(position=top_left)
add(p, offset=(5 mm, 5 mm))
```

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

## Documentation map

| Section | Guides |
| --- | --- |
| First steps | [Installation](docs/topics/install.en.md) · [First layout](docs/topics/first-layout.en.md) · [First plot](docs/topics/first-plot.en.md) |
| Layout and plots | [Placement and anchors](docs/topics/anchors.en.md) · [Plotting overview](docs/topics/plot-reference.en.md) · [Align data rectangles](docs/topics/plot-area.en.md) |
| Figure recipes | [Multipanel figures](docs/topics/recipe-multipanel.en.md) · [Microscopy plates](docs/topics/recipe-microscopy.en.md) · [Schematics](docs/topics/recipe-schematic.en.md) · [Python data](docs/topics/recipe-python-data.en.md) · [Presentations](docs/topics/recipe-deck.en.md) |
| Gallery | [All categories](docs/gallery/README.en.md) · [Scientific plots](docs/gallery/plots.en.md) · [Complete projects](docs/gallery/comprehensive.en.md) |
| Interactive catalogs | [Style libraries](docs/topics/style-libraries.en.md) · [97 animations](docs/topics/animation-catalog.en.md) · [Object effects](docs/topics/art-effects.en.md) · [Gradient comparison gallery](https://muxkin.github.io/LayMesh/gradient-gallery.html) |
| Reference | [Language](docs/language-reference.en.md) · [API and parameters](docs/topics/interface-reference.en.md) · [Export](docs/topics/export.en.md) · [Documentation index](docs/README.en.md) |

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

LayMesh is released under the [MIT License](LICENSE). Third-party dependency, font, and palette licenses are listed in [THIRD_PARTY_NOTICES.md](release/THIRD_PARTY_NOTICES.md).
