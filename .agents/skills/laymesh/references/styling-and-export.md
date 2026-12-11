# Styles (LCSS), animation, Python integration and exports

Use a shared `.lcss` file or an inline `style { ... }` block when multiple plots, cards, or labels share appearance. Load stylesheets on `canvas(...)` with singular `stylesheet` (a single path or an ordered list). Four pinned libraries ship offline: `"@laymesh/bootstrap.css"`, `"@laymesh/open-props.css"`, `"@laymesh/animate.css"`, and `"@laymesh/effects.css"`.

Explicit `.lay` parameters ALWAYS override `.lcss` declarations—even `!important`. Omit the inline argument when a stylesheet class must own that property. Query `lookup_api.py --list css` before using a CSS property from another engine; draft `box-shadow-blur` / `box-shadow-offset` / `box-shadow-color` longhands allow partial shadow overrides.

## Animation and multi-page `.laydoc`

Schedule step animations with `s = page.step(...)` and `s.animate(inst, ...)` (using custom `@keyframes` or `"@laymesh/animate.css"` classes). Query `step` and `animate` for `start`, `duration`, `delay`, and `hold`.

The [research deck](../examples/deck.laydoc) sequences [question.lay](../examples/slides/question.lay) and [result.lay](../examples/slides/result.lay) using `document` and `page` (which belong only in `.laydoc`). Give all slides identical canvas dimensions when exporting multi-page PPTX.

Use the read-only built-in `ctx` inside `.lay` pages and reusable modules for automatic page numbering (`ctx.page.number`, `index`, `total`, `progress`, `is_first`, `is_last`, `id`, `name`, `meta`), document metadata (`ctx.doc.name`, `ctx.doc.meta`), and lexical self-preview guards (`if ctx.is_main { canvas(...); ... }` — `false` inside imported modules and functions defined in them). Pass pure-data metadata dictionaries from `.laydoc` via `document(..., meta={...})` and `page(..., meta={...})`.

## Python, Jupyter and CLI export

- **Python / Jupyter**: `from laymesh import render_file, render_source, render_document` binds `{{name}}` placeholders (outside string literals/comments) to Python scalars, NumPy arrays, pandas Series/DataFrame, or Matplotlib Figures. In Jupyter, run `%load_ext laymesh.ipython`, then `%laymesh` or `%%laymesh` (`--save-source` writes a standalone `.lay` + `.assets/` bundle).
- **Project config**: `.laymesh.json` (discovered upward, or passed via `--config`) sets default `export.dpi`, PDF image compression, and raster options.

```sh
laymesh validate examples/deck.laydoc --warnings show
laymesh render examples/deck.laydoc -o talk.pptx
laymesh render examples/deck.laydoc -o slide.png --page 2 --dpi 150
laymesh render examples/deck.laydoc -o deck.zip.html --html-editable
laymesh render examples/curve.lay -o figure.pdf
laymesh render examples/curve.lay -o figure.tiff --dpi 600 --compression lzw
```

Inspect timed sources with `render --time` or `render --step`, and export MP4/GIF with `laymesh animate` (requires FFmpeg: `laymesh ffmpeg status`).
