# Data input and missing values

Data values differ from physical dimensions: x/y are scalar axis values, while stroke widths and marker_size are physical lengths. Inline lists suit small samples; table reads CSV/column JSON and array reads JSON vectors/matrices.

<!-- example:examples/manual/table.lay -->

```lay
# Minimal complete example: table
page=canvas(size=(100mm,75mm),background="#ffffff")
d=table(src="../plot/first-plot.csv")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.line(x=d["time"],y=d["signal"])
page.add(p,offset=(7mm,6mm))
```

![table.lay preview](../../site/media/manual-table-960.webp)

Source · [table.lay](../../examples/manual/table.lay) · Dependencies · [first-plot.csv](../../examples/plot/first-plot.csv)

<!-- /example -->

Reuse table columns for lines, errors and bands. Python DataFrame binding creates data resources that a saved layout can read through the CLI. null retains missingness without automatic interpolation.

<!-- example:examples/plot/first-plot.lay -->

```lay
page = canvas(size=(120 mm, 90 mm), background="#ffffff")
d = table(src="first-plot.csv")
s = plot_style(font_family="DejaVu Sans", font_size=8 pt)
p = plot(size=(110 mm, 80 mm), plot_area=box(offset=(20 mm, 10 mm), size=(80 mm, 55 mm)),
         x=axis(label="Time (s)", range=(0, 4)),
         y=axis(label="Signal", range=(0, 5)), style=s)
p.line(x=d["time"], y=d["signal"], marker= circle, color="#0072B2", label="Experiment")
p.errorbar(x=d["time"], y=d["signal"], yerr=d["error"], color="#0072B2")
p.legend(position= top_left)
chart = page.add(p, offset=(5 mm, 5 mm))
```

![first-plot.lay preview](../../site/media/plot-first-plot-960.webp)

Source · [first-plot.lay](../../examples/plot/first-plot.lay) · Dependencies · [first-plot.csv](../../examples/plot/first-plot.csv)

<!-- /example -->

table requires unique nonempty names and equal column lengths. array does not accept values: write inline lists directly. Missing samples may break curves or skip markers and emit W_PLOT_MISSING.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `table(src=...)` | CSV/JSON table | Access by column name |
| `null` | Missing value | Diagnostics retained |

## Common usage

`table(src="results.csv")` reads a CSV with unique nonempty headers, or column-oriented JSON such as `{"x":[0,1],"y":[2,3],"sample":["A","B"]}`. Columns must be nonempty and equally long. String columns are retained, but plotting requires numeric columns. Use `d["column"]` to select a column. CSV quoting and UTF-8 BOM are supported; empty cells are missing, literal `NaN` strings are not.

`array(src="matrix.json")` reads a nonempty numeric vector or rectangular matrix. JSON `null` represents missing values. Booleans, non-finite values and integers outside the JavaScript safe-integer range are rejected. Paths resolve against the defining `.lay` file, including modules. Data is cached within one compilation and read again on the next compilation.

Missing rows break lines/bands, skip scatter/error bars, or become transparent heatmap cells, with a counted `W_PLOT_MISSING`. Length mismatches, empty valid data, negative uncertainty, invalid log values, ragged matrices and impossible layouts are located errors. Ordinary layers preserve data order without imputation or sampling; statistical methods explicitly calculate the documented summaries.

## Limits and related topics

[Plot area and physical size](plot-area.en.md) · [Axes and ticks](axes.en.md) · [Labels and scientific notation](axes.en.md#labels) · [Legends and shared colorbars](legends.en.md) · [Data anchors and annotations](annotations.en.md)

## Display tables

```lay
from "@laymesh/table" import tabular

page = canvas(size=(160mm,90mm))
rows = [["A", 25, 465], ["B", 200, 351], ["C", 300, null]]
report = tabular(rows, header=["ID", "T (°C)", "UTS (MPa)"],
    widths=[30mm,40mm,60mm], align=["left","right","right"],
    style="three-line")
page.add(report, offset=(15mm,10mm))
```

[tabular](../../examples/manual/tabular.lay) turns a list of rows into a placeable group. Use `table(src=...)` to read data. For a loaded dataset `d`, pass `zip(d["time"], d["signal"])` as the first argument.

Supply equal-length rows and an optional separate `header`. Null values display as blanks. Equal columns share a default total width of 120mm. Set `width` for a new total or pass physical column `widths` to override it. Set `align="center"` for all cells or supply a list of strings. Text wraps inside each column. Rows fit their tallest cell plus padding and center their contents vertically.

Choose `style="grid"`, `"striped"` or `"three-line"`. Customize `font_size`, `padding`, `color`, `header_fill`, `stripe_fill`, `rule_color` and `rule_width`. Plain text supports inline math. Set `markdown=true` for Markdown. PPTX keeps ordinary text and rules individually editable. Change rows or columns in the source and export again.

### Table themes

Combine presets and custom classes with `class`. Importing the module loads its scoped stylesheet. [Run the cell highlighting example](../../examples/manual/table-styles.lay).

```lay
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
```

| Choice | Classes | Behavior |
| --- | --- | --- |
| Borders | `table-bordered`, `table-borderless`, `table-three-line` | Pick one. The default is a full grid |
| Rows | `table-striped` | Alternate body row backgrounds. Alone it keeps only the outside horizontal rules and header separator |
| Density | `table-compact`, `table-spacious` | Pick one. Padding affects wrapping and row height |
| Dark theme | `table-dark` | Combine with other classes |

Selectors follow `.table` → `.table-header` or `.table-body` → `.table-row` → `.table-cell`. Body rows alternate `.table-odd` and `.table-even` starting at one. End cells also have `.table-first-col` and `.table-last-col`. Rules share `.table-rule` and carry one of `.table-top-rule`, `.table-bottom-rule`, `.table-row-rule` or `.table-column-rule`.

The module reads typography, color and `text-align` from these classes. Use `padding` on cells, `background` on the table, sections, rows or cells, and `line-width` and `line-color` on rules. Theme variables include `--table-header-fill`, `--table-stripe-fill`, `--table-rule-color` and `--table-borders` (`grid`, `horizontal`, `none` or `three-line`).

Explicit layout arguments override corresponding theme values. Use `cell(value, class="best", align="right", markdown=true)` for local alignment and Markdown overrides. Declare styles and the canvas before calling the table function so that measurements use the intended theme.

### Read styles in custom components

[Run the computed_style example](../../examples/manual/computed_style.lay). The call `computed_style(class="item", parent=["panel","row"], kind="group")` resolves a target under two virtual ancestor groups on the canvas. Read a declared property with `s.font_size` or supply a fallback with `s.get("font_size",10pt)`. Space-separated classes are available as `s.class_list`.

LCSS names use underscores in the result. When padding is specified, `s.padding` retains the scalar or list and `s.padding_left` and its counterparts give the four expanded lengths. Custom variables such as `s["--accent"]` are substituted strings. Queries return declared or inherited values without creating graphical objects.
