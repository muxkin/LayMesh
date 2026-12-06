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
