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

## PPTX delivery

Check `laymesh --help` for `--pptx-math-mode`. Older engines export outlines only. Set the mode per export or in the project with `{"export":{"pptx":{"math_mode":"auto"}}}`.

| User priority | Mode | Check |
| --- | --- | --- |
| Fixed equation appearance | `vector` (default) | Outlines remain independent of installed math fonts. |
| Edit supported expressions | `auto` | Review `W_PPTX_MATH` for equations kept as graphics. |
| All formulas must be editable | `omml` | Resolve unsupported constructs or transforms if export fails. |

For natural multiline input, use triple quotes. With a leading newline, Markdown removes the common indentation of nonblank lines.

```lay
page = canvas(size=(160mm,90mm))
body = md(
    '''
    # Results
    Review **evidence** before publication.
    ''',
    size=(120mm,auto)
)
page.add(body, offset=(10mm,10mm))
```

Set `font_width=80%` on text, Markdown or a span for deliberate narrow lettering at unchanged height. A ratio of `0.8` is equivalent. Inline math retains its proportions. Scaled runs are vector shapes in PPTX. Never use scaling as an automatic fix for overflow.

Use `formula(source=r"\frac{x_i}{2}", font_size=16pt)` or inline math. Office reflows equations using the target math font. Leave space around dense inline expressions. Test the result in the target application. Ordinary multiline text and Markdown use one editable box per supported text object. Office can reflow soft wraps. Explicit breaks become paragraphs. Inline equations, missing glyphs and transformed artwork may still produce separate objects. Verify by editing the first line. A grid drawn with rectangles and text has no native table semantics.

For portable editable text, check that the engine offers `--pptx-embed-fonts` and that the font license permits document embedding. Full static faces can make a CJK deck much larger. Review `W_PPTX_FONT` and inspect `p:embeddedFontLst` and `ppt/fonts/*.fntdata`. Test on a machine without the source fonts or use an isolated font configuration. Compare against an unembedded control and check the fonts in the resulting PDF. The receiving application chooses OMML math fonts.

For screenshot reproduction, compare the exported slide at the reference dimensions, check the longest paragraph and smallest labels, and disclose any cropped assets. Never infer native editability from a screenshot alone. Inspect `ppt/slides/slide*.xml` inside the PPTX for `p:bg` and `m:oMath`, then try editing an equation when the target application is available. For portability, pin font files where permitted and supply a PDF reference when exact appearance matters.

## Table themes

Declare the stylesheet and canvas before measuring a table. Its virtual hierarchy is `.table`, then `.table-header` or `.table-body`, then `.table-row`, then `.table-cell`. Body rows have `.table-odd` or `.table-even`. The outer columns have `.table-first-col` and `.table-last-col`. Set `line-width` and `line-color` on `.table-rule`.

~~~lay
from "@laymesh/table" import tabular, cell

style {
    .results .table-header { background: #174560; color: white; }
    .results .table-last-col { text-align: right; }
    .results .best { background: #d4f3e9; color: #006750; font-weight: 700; }
}

page = canvas(size=(160mm,90mm), background="#ffffff", font_family="DejaVu Sans")
rows = [["A", 42], ["B", cell(57, class="best")], ["C", 49]]
page.add(tabular(rows, header=["Sample","Score"], class="results table-striped",
    width=140mm), offset=(10mm,10mm))
~~~

Combine `table-striped` and `table-dark` with one border class (`table-bordered`, `table-three-line`, `table-borderless`) and one density class (`table-compact`, `table-spacious`). Explicit formatting parameters override corresponding theme values. Use `cell(value, align="right", markdown=true)` for individual overrides. Legacy `style="grid"`, `style="striped"` and `style="three-line"` remain supported.

Custom components can query `s = computed_style(class="item", parent=["panel","row"])` and read `s.get("padding_left", 2mm)`, `s.get("font_size", 10pt)` or `s.color` before placement. Custom properties such as `s["--accent"]` return strings.
