---
name: laymesh
description: Authors and edits LayMesh .lay, .laydoc and .lcss files for scientific plots, paper figure reproduction, image plates and presentations. Use for LayMesh compiler diagnostics and figure or deck export to PDF, SVG, PNG, PPTX or MP4.
---

# LayMesh figures and presentations

## Find the engine

Run `laymesh --version`. If the executable is missing, try `python -m laymesh --version`. When neither is available, install the Python distribution in the project's environment with `python -m pip install laymesh`. The VS Code extension includes its own preview engine.

Run `python scripts/lookup_api.py --version` from this skill directory. If the installed engine predates the index, check the installed version's support before using newer calls. The lookup tool works offline with Python's standard library. Query individual symbols instead of opening `references/api-index.json`, the machine-readable inventory.

```sh
python scripts/lookup_api.py plot.bar
python scripts/lookup_api.py --zh add
python scripts/lookup_api.py --search shadow
```

## Build a figure

1. Set the final canvas dimensions from top-level layout variables. Typical journal widths are 85–90 mm (single column), 120–140 mm (1.5 column), and 170–180 mm (double column); 160 × 90 mm is 16:9 slide aspect. Derive composite canvas size from panel sizes and gaps so changing one dimension reflows the whole figure.
2. Start from the closest verified template below. Copy its assets and preserve relative paths. Replace synthetic data, axis labels, and calibration with real measurements while keeping per-panel crops, ranges, and labels easy to edit.
3. Align every panel, label, scale bar, and connector through anchors on placed instances. For multi-panel plots that share a data rectangle, give every plot the same `plot_area` dimensions and chain them via `plot_top_right` / `plot_bottom_left`.
4. Look up unfamiliar signatures with `scripts/lookup_api.py` instead of guessing parameter names. Finish every `group()` and `plot()` before placing it (`E_GROUP` / `E_PLOT` on later mutation).

| Starting point | Implementation notes |
| --- | --- |
| [Single-column curve](examples/curve.lay), [aligned 2 × 2 grid](examples/grid.lay), [CSV bars with error bars](examples/bars.lay) | [Plot geometry, data and typography](references/plotting-recipes.md) |
| [Synthetic microscopy plate](examples/microscopy.lay), [reaction scheme](examples/schematic.lay) | [Crops, scale bars, 3D and media](references/figures-and-media.md) |
| [Two-page research deck](examples/deck.laydoc) | [Styles, animation, Python and export](references/styling-and-export.md) |
| Syntax, modules, placement and reuse | [Language and layout](references/syntax-and-layout.md) |
| Unexpected compiler output | [Diagnostic messages and fixes](references/diagnostics.md) |

## Hard rules (prevent bad `.lay` code)

- **Helper functions return materials (`group()` / `plot()` / `text()`), never call `page.add(...)` inside a helper.** Place the returned material with `page.add(helper(...), anchor=..., target=...)`. Calling a user function as a bare statement raises `E_STATEMENT`, and dummy assignments like `unused = helper(page, ...)` are an anti-pattern.
- **No hardcoded coordinates or magic aspect fractions.** Derive heights from `source_px_h / source_px_w`, position neighbors via instance anchors (`target=a.plot_top_right`, `target=field.bottom_left`), and prefer semantic legend positions (`position=top_left`) over magic offsets.
- **Keep plot data unitless.** Never attach `mm` or `pt` to `range`, `ticks`, `positions`, `values`, `data_width`, `baseline`, or `chart.data(...)`. Use `frame=box` for 4-sided borders with ticks on bottom/left only.
- **Explicit vs. implicit canvas DPI.** Explicit `canvas(...)` defaults to `layout_dpi=96`; omitting `canvas(...)` and calling top-level `add(...)` creates a transparent `160 × 90 mm` canvas at `layout_dpi=300`.
- **Math bolding.** `font_weight=700` bolds surrounding plain text only—never math glyphs. Inside math, use `\bm{...}` (bold italic) and `\mathbf{...}` (bold upright). Do not wrap `\mathrm{Cu}` inside `\bm{...}`; write `\bm{x}_{\mathbf{Cu}}`.
- **Prefer Python-style module imports.** Declare exports with `export function ...` (or `export name = ...`) and import with `from "./file.lay" import name, other as alias` (or parenthesized multi-line `from "./file.lay" import (...)`). JS-style `import { name } from "./file.lay"` also remains supported for compatibility.
- **Immutable collections.** `append(xs, item)` and `d.update({...})` return new values; always reassign the result.
- **LCSS precedence.** Explicit `.lay` parameters always override `.lcss` rules (even `!important`). Omit the inline parameter when a class should own it; load stylesheets with singular `stylesheet="..."` (or a list, including `"@laymesh/bootstrap.css"` etc.).

## Check the actual output

```sh
laymesh validate figure.lay --warnings show
laymesh render figure.lay -o /tmp/preview.png --dpi 150 --warnings show
laymesh inspect figure.lay --json
```

Open the PNG and inspect axes, legends, missing-glyph boxes, clipped strokes, panel alignment, and readability at final print size. Verify reported page width/height against the brief and resolve unintended `W_PLOT_LAYOUT` warnings before final export. For `.laydoc` decks, render pages with `--page N` or `--all-pages`.

Export vector figures as PDF or SVG, and rasters at the journal's requested DPI (typically 600–1200 DPI TIFF or PNG). Export `--dpi` controls raster sampling only and never alters physical layout dimensions.

The bundled skill and its templates are distributed under the [MIT License](LICENSE).
