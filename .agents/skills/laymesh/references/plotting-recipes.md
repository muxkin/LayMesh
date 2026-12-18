# Plot geometry, layers and scientific typography

**Grid lines.** Use `x=axis(grid=major)` and `y=axis(grid=major)` independently. Use `grid=none` to hide lines and `axis(minor_ticks=auto, grid=both)` for both tick levels. Configure appearance with `plot_style(grid_color="#dddddd", grid_line_width=0.3pt, grid_line_dash=[1pt, 2pt])` passed as the plot style. See [paper](../examples/paper.lay) and [paper with grid](../examples/paper_grid.lay).

[Curve with measurement uncertainties](../examples/curve.lay) separates the model line, open markers, and error bars into distinct layers with `frame=box` (full 4-sided border, ticks on bottom/left only) and semantic legend placement (`position=bottom_right`). Okabe–Ito blue (`#0072b2`) and vermilion (`#d55e00`) stay distinguishable in grayscale; for more series, query `palette` or `cmap`.

[CSV means and uncertainties](../examples/bars.lay) reads [counts.csv](../examples/assets/counts.csv) via `table(src=...)` by column name. Keep axis ranges, ticks, `positions`, `values`, `data_width`, `baseline`, and `chart.data(...)` coordinates unitless in the DSL and put scientific units in axis labels. `marker_size` is a physical bounding-box diameter or side length, never area.

[Four aligned panels](../examples/grid.lay) assigns every subplot the same `plot_area=box(...)` and aligns neighbors through `plot_top_right` and `plot_bottom_left`. Never rely on equal outer `plot` sizes alone when tick-label widths vary. `margins` and `plot_area` are mutually exclusive.

## Advanced plot layers (look up exact args via `lookup_api.py`)

- **Secondary axes & breaks**: Add named axes with `p.add_axis(...)` and bind series with `x_axis` / `y_axis`. Use `breaks` + `break_gap` + `segment_lengths` on `axis(...)` for broken axes.
- **Scientific notation & log scales**: Query `axis` for `scale` (`linear` / `log` / `symlog`), `minor_ticks`, `notation` (`plain` / `scientific` / `offset`), `exponent`, `format`, `exponent_offset`, and `label_offset`.
- **Heatmaps, contours & shared colorbars**: Combine `color_scale`, `p.heatmap`, `p.contour`, `p.contourf`, and standalone `colorbar` or `legend` materials placed with `page.add(...)`.
- **Distributions, polar & radar**: Query `plot.hist`, `plot.boxplot`, `plot.violin`, `plot.ecdf`, `plot.step`, `plot.area`, and `plot` (`projection` for `polar` / `radar`).
- **Data-coordinate annotations**: Place callouts after `chart = page.add(p, ...)` using `target=chart.data(x=..., y=...)`.

## Scientific labels and math bolding

Use an ordered `font_family` fallback such as `["DejaVu Sans", "Noto Sans CJK SC"]` when mixing Latin and CJK text (ensure the fonts exist on the rendering host). In normal strings `"..."`, `$...$` renders inline LaTeX math (and preserves backslashes inside `$...$`); `r"..."` on `text(...)` disables auto math, whereas `formula(r"...")` always renders LaTeX.

Outer `font_weight=700` bolds surrounding plain text only—never math glyphs. Inside math, use `\bm{...}` for bold italic variables and `\mathbf{...}` for bold upright letters/subscripts. Wrapping `\mathrm{Cu}` inside `\bm{...}` stays regular weight; write:

```lay fragment
# Outer font_weight bolds "(eV/atom)"; \bm and \mathbf bold the math symbols
lbl = text("$\bm{E}^{\bm{f},\mathbf{DFT}}$ (eV/atom)", font_weight=700)
```
