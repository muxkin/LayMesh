# Plot geometry and data

[Curve with measurement uncertainties](../examples/curve.lay) keeps the model line, raw points and measurement errors in separate layers. Its marker outline and line pattern remain legible in grayscale. Okabe–Ito blue and vermilion are useful contrasting series colors. For more categories, query the `palette` symbol and try the `tab10` palette with the required count.

[CSV means and uncertainties](../examples/bars.lay) reads [counts.csv](../examples/assets/counts.csv) by column name. Keep axis coordinates, bar widths in data units, measurements and errors unitless in the DSL. Put their scientific units in the axis labels. Marker size is a physical diameter or side length. It is independent of the data scale.

[Four aligned panels](../examples/grid.lay) builds every data rectangle from one box and places subsequent panels by their data-area anchors. Equal outer plot sizes alone do not align spines when tick labels or axis titles differ. Use either an explicit data rectangle or outer margins. Leave room outside the axes for the longest labels.

## Scientific labels

Use a font family list such as `["DejaVu Sans", "Noto Sans CJK SC"]` when a figure mixes Latin and Chinese labels. Supply the fonts on the machine that renders the figure. Inline math in a normal text string uses dollar delimiters. A raw text string keeps these delimiters literal. A formula constructor accepts raw LaTeX. Use `\bm` for bold math variables and `\mathbf` for upright bold letters. Text font weight controls surrounding ordinary text.

Use the offline lookup for exact axis, series and error bar signatures. Review both the native PNG and the final journal-size vector output.
