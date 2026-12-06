---
name: laymesh
description: Authors and edits LayMesh .lay, .laydoc and .lcss files for scientific plots, paper figure reproduction, image plates and presentations. Use for LayMesh compiler diagnostics and figure or deck export to PDF, SVG, PNG, PPTX or MP4.
---

# LayMesh figures and presentations

## Find the engine

Run `laymesh --version`. If the executable is missing, try `python -m laymesh --version`. When neither is available, install the Python distribution in the project's environment with `python -m pip install laymesh`. The VS Code extension includes its own preview engine.

Run `python scripts/lookup_api.py --version` from this skill directory. If the installed engine predates the index, check the installed version's support before using the newer calls. The lookup tool works offline with Python's standard library. Query individual symbols instead of opening `references/api-index.json`, the machine-readable inventory.

```sh
python scripts/lookup_api.py plot.bar
python scripts/lookup_api.py --zh add
python scripts/lookup_api.py --search shadow
```

## Build a figure

1. Set the final canvas dimensions. A single column is often 85–90 mm wide, an intermediate figure 120–140 mm, and a double column 170–180 mm. Use the venue's actual dimensions when supplied. A 160 × 90 mm canvas has a 16:9 slide aspect ratio.
2. Choose the matching editable example below. Copy its assets and preserve relative paths. Replace the synthetic measurements, axis labels and calibration with the user's values. Keep per-panel crops, axis ranges and labels editable.
3. Decide which physical points must align. Attach labels, connectors and subsequent panels to anchors on placed instances. For plots sharing a data rectangle, set the same explicit `plot_area` dimensions. Different tick labels may need different outer margins.
4. Look up unfamiliar signatures with the bundled tool. Finish every group's children and every plot's layers before placing it. Later mutation raises `E_GROUP` or `E_PLOT`.

| Starting point | Implementation notes |
| --- | --- |
| [Single-column curve](examples/curve.lay), [aligned 2 × 2 grid](examples/grid.lay), [CSV bars with error bars](examples/bars.lay) | [Plot geometry, data and typography](references/plotting-recipes.md) |
| [Synthetic microscopy plate](examples/microscopy.lay), [reaction scheme](examples/schematic.lay) | [Crops, scale bars and connectors](references/figures-and-media.md) |
| [Two-page research deck](examples/deck.laydoc) | [Styles, presentation and export](references/styling-and-export.md) |
| Reusable modules, placement and transforms | [Language and layout](references/syntax-and-layout.md) |
| Unexpected compiler output | [Diagnostic messages and fixes](references/diagnostics.md) |

## Check the actual output

```sh
laymesh validate figure.lay --warnings show
laymesh render figure.lay -o /tmp/preview.png --dpi 150 --warnings show
laymesh inspect figure.lay --json
```

Open the PNG. Inspect axes and legends for overlap, missing glyph boxes, clipped strokes, panel alignment and readable labels at the final figure size. Compare the reported page width and height with the brief. Inspect geometry and resolve unintended `W_PLOT_LAYOUT` warnings before final export. For a deck, render each page using `--page N` or `--all-pages`.

Use SVG or PDF for vector figures, and the journal's requested DPI for TIFF or PNG (often 600–1200 DPI for line art). Export DPI controls raster sampling. It does not change the measured canvas size.

The bundled skill and its templates are distributed under the [MIT License](LICENSE).
