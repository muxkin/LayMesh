---
name: laymesh
description: Authors and edits LayMesh .lay, .laydoc and .lcss files for scientific plots, paper figure reproduction, image plates and presentations. Use for LayMesh compiler diagnostics and figure or deck export to PDF, SVG, PNG, PPTX or MP4.
---

# LayMesh figures and presentations

## Find the engine

From the skill directory run `python scripts/doctor.py` to compare the index fingerprint, PATH and installed VS Code engines. Pass `--engine /trusted/path/to/laymesh` for a project build. Add `--check-example paper_grid` to test a bundled figure across engines. A pass covers only that template. Use the intended binary consistently for validation, rendering and inspection. Development snapshots can share a release number.

Run `laymesh --version`. If the executable is missing, try `python -m laymesh --version`. When neither is available, install the Python distribution in the project's environment with `python -m pip install laymesh`. The VS Code extension includes its own preview engine.

Run `python scripts/lookup_api.py --version` from this skill directory. If the installed engine predates the index, check the installed version's support before using newer calls. The lookup tool works offline with Python's standard library. Query individual symbols instead of opening `references/api-index.json`, the machine-readable inventory.

```sh
python scripts/lookup_api.py plot.bar
python scripts/lookup_api.py --zh add
python scripts/lookup_api.py --search shadow
```

## Find a native plotting feature first

Before drawing grids, legends, ticks, error bars, reference lines or colorbars by hand, search by task, English/Chinese term, or Matplotlib name. Prefer the native component. Use primitives for details the native API cannot express.

```sh
python scripts/lookup_api.py --zh 网格
python scripts/lookup_api.py axis.grid
python scripts/lookup_api.py xlim --brief
python scripts/lookup_api.py errorbar --examples
python scripts/lookup_api.py --search 图例 --json --limit 5
```

Dotted parameter names are lookup paths. Write `axis(grid=major)` on each desired axis, then pass `style=plot_style(grid_line_width=0.3pt)` to the plot. Use `axis(minor_ticks=auto, grid=both)` for secondary lines. Configure the chart before placing it.

| Task / Matplotlib | LayMesh |
| --- | --- |
| xlim / ylim, xticks / yticks | `axis(range=..., ticks=...)` |
| legend, errorbar | `chart.legend(position=top_right)`, `chart.errorbar(...)` |
| axhline / axvline, fill_between | `chart.hline(...)`, `chart.vline(...)`, `chart.band(...)` |
| subplots, shared geometry | `plot_area` and plot anchors in [grid](examples/grid.lay) |

Copy a self-contained style starter for [paper](examples/paper.lay), [paper with grid](examples/paper_grid.lay) or [slides](examples/presentation.lay). These are editable templates. Keep data analysis in Python and load the derived CSV as in [bars](examples/bars.lay).

## Build a figure

1. Set the final canvas dimensions from top-level layout variables. Typical journal widths are 85–90 mm (single column), 120–140 mm (1.5 column), and 170–180 mm (double column); 160 × 90 mm is 16:9 slide aspect. Derive composite canvas size from panel sizes and gaps so changing one dimension reflows the whole figure.
2. Start from the closest verified template below. Copy its assets and preserve relative paths. Replace synthetic data, axis labels, and calibration with real measurements while keeping per-panel crops, ranges, and labels easy to edit.
3. Use anchors for relationships that should survive resizing. For multi-panel plots that share a data rectangle, give every plot the same `plot_area` dimensions and chain them via `plot_top_right` / `plot_bottom_left`.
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
- **Prefer relative layout.** For screenshot reconstruction, measured positions are valid. Use one coordinate system and keep repeated spacing editable. Derive heights from `source_px_h / source_px_w`, position neighbors via instance anchors (`target=a.plot_top_right`, `target=field.bottom_left`), and prefer semantic legend positions (`position=top_left`) over magic offsets.
- **Visible tables.** Use `from "@laymesh/table" import tabular, cell` then `page.add(tabular(rows, header=["ID","Score"], widths=[30mm,50mm], align=["left","right"], class="table-striped table-compact"))`. Use `width=80mm` for equal columns, `cell(57, class="best")` to style one value and `markdown=true` for rich text. See [table themes](references/styling-and-export.md#table-themes). Use `table(src=...)` to load data and `zip(d["id"], d["value"])` as rows. PPTX keeps editable components without native table semantics.
- **Keep plot data unitless.** Never attach `mm` or `pt` to `range`, `ticks`, `positions`, `values`, `data_width`, `baseline`, or `chart.data(...)`. Use `frame=box` for 4-sided borders with ticks on bottom/left only.
- **Consistent canvas DPI.** Both explicit `canvas(...)` and implicit top-level `add(...)` (which creates a transparent `160 × 90 mm` canvas) default to `layout_dpi=96`. Set `layout_dpi` explicitly whenever `px` lengths target another density.
- **Math bolding.** `font_weight=700` bolds surrounding plain text only—never math glyphs. Inside math, use `\bm{...}` (bold italic) and `\mathbf{...}` (bold upright). Do not wrap `\mathrm{Cu}` inside `\bm{...}`; write `\bm{x}_{\mathbf{Cu}}`.
- **Unified module imports & `@laymesh/ppt` stdlib.** Declare exports with `export function ...` (or `export name = ...`), import specific symbols with `from "./file.lay" import name, other as alias`, or import a module namespace with `import "@laymesh/ppt/academic" as academic` (legacy JS `import { ... } from` is removed). For slides, prefer `@laymesh/ppt/academic` or `@laymesh/ppt/modern_dark` (`cover`, `section`, `slide`, `two_col`, `grid_2x2`, `ending`) and place content using their zero-ink region slots (`p.body`, `p.left`, `p.right`, `p.a`..`p.d`) and `.size`.
- **Value-semantic collections & tuple unpacking.** Lists and dicts have pure value semantics (copy-on-write, never shared-reference mutation): methods (`xs.append(item)`, `xs.set(i, v)`, `d.set(k, v)`, `d.update({...})`), operators (`xs + ys`, `xs * 3`, `d1 + d2`, `+=` / `-=` / `*=` / `/=`), literal spread (`[0, ...xs]`, `{...base, "k": v}`), negative indexing and slices (`xs[-1]`, `xs[1:4]`, `xs[::-1]`, `s[1:4]`), comprehensions (`[x * 2 for x in xs if x > 0]`, `{k: v for k, v in d.items()}`), and value-semantic subscript rebinding (`d["a"]["x"] = 4`, `xs[-1] += 2`, which rebinds local variable `d`/`xs` without mutating aliases). Tuple unpacking (`w, h = p.body.size`) works in bindings, `for` loops, and comprehensions. Bare enum words (`anchor=center`, `size=(80mm, auto)`) are only recognized inside built-in enum/keyword parameter positions; use strings elsewhere.
- **LCSS precedence.** Explicit `.lay` parameters always override `.lcss` rules (even `!important`). Omit the inline parameter when a class should own it; load stylesheets with singular `stylesheet="..."` (or a list, including `"@laymesh/bootstrap.css"` etc.).

## Slides and screenshot reconstruction

- Use `canvas(background=...)` for the slide surface. Reserve full-page rectangles for intentional editable overlays.
- Keep each paragraph in one `text(..., size=(width, auto), line_height=...)`. For headings, lists or emphasis, write multiline Markdown directly inside `md('''…''')`. Start with a newline to strip common indentation. Use `linebreak=optimized` to balance lines, and `align=justify` for legal CJK spacing. Use independent objects for independent labels.
- To spread a short label over an exact line width, use `text("Title", size=(80mm, auto), align=distributed)`. This adds spacing even on the last line. PPTX records fixed tracking and line breaks. Re-export after changing the character count to restore the target width.
- Use `font_width=80%` on `text`, `md` or `span` only for deliberate horizontal scaling. Set `size=(80mm, auto)` for wrapping. Keep natural width when PPTX text editability matters. Scaled runs export as vector outlines.
- Treat `W_TEXT_OVERFLOW` as a warning. Check the measured excess and the intended design. Preserve the requested type size and all content. Never automatically shrink, truncate or add ellipses to make a frame fit.
- Match the requested output. Keep formulas as LaTeX in the source. For editable Office equations or pixel-sensitive delivery, read [PPTX choices and checks](references/styling-and-export.md#pptx-delivery). Verify the installed CLI supports the option before using it.

## Check the actual output

```sh
laymesh validate figure.lay --warnings show
laymesh render figure.lay -o /tmp/preview.png --dpi 150 --warnings show
laymesh inspect figure.lay --json
```

Open the PNG and inspect axes, legends, missing-glyph boxes, clipped strokes, panel alignment, and readability at final print size. Verify reported page width/height against the brief and resolve unintended `W_PLOT_LAYOUT` warnings before final export. For `.laydoc` decks, render pages with `--page N` or `--all-pages`.

Export vector figures as PDF or SVG, and rasters at the journal's requested DPI (typically 600–1200 DPI TIFF or PNG). Export `--dpi` controls raster sampling only and never alters physical layout dimensions.

The bundled skill and its templates are distributed under the [MIT License](LICENSE).
