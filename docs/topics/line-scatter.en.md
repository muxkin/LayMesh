# Lines and scatter

line connects valid points; scatter draws markers only. Both retain input order. line’s marker can expose samples, and physical style sizes are independent of data domains.

<!-- example:examples/manual/plot-line.lay -->

```lay
# Minimal complete example: plot.line
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.line(x=[0,1,2,3],y=[1,2,4,3],marker=circle)
page.add(p,offset=(7mm,6mm))
```

![plot-line.lay preview](../../site/media/manual-plot-line-960.webp)

Source · [plot-line.lay](../../examples/manual/plot-line.lay)

<!-- /example -->

Connect x/y with a light line and emphasize points with markers. scatter’s c plus color_scale shows a third variable; marker_size and opacity can be arrays matching data length.

<!-- example:examples/plot/line-scatter.lay -->

```lay
page = canvas(size=(220 mm, 68 mm), background="#ffffff")
style = plot_style(font_family="DejaVu Sans", font_size=9 pt)
# BEGIN DEMO
p = plot(size=(210 mm, 58 mm), plot_area=box(offset=(18 mm, 6 mm), size=(185 mm, 39 mm)),
         x=axis(label="Time (s)", range=(-0.15, 3.15), ticks=[0, 1, 2, 3]),
         y=axis(label="Signal", range=(0, 5)), style=style)
p.line(x=[0, 1, 2, 3], y=[1, 3, 2, 4], color="#1683e8", label="Experiment")
p.scatter(x=[0, 1, 2, 3], y=[1, 3, 2, 4], color="#1683e8", marker_size=2.4 mm)
p.legend(position= top_left)
page.add(p, offset=(5 mm, 5 mm))
# END DEMO
```

![line-scatter.lay preview](../../site/media/plot-line-scatter-960.webp)

Source · [line-scatter.lay](../../examples/plot/line-scatter.lay)

<!-- /example -->

x is not automatically sorted. c and marker_fill are exclusive; per-point arrays must match. Missing samples break lines or skip markers. Supported markers are circle/square/triangle/triangle_down/diamond/none.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `x / y` | Equal-length data sequences | Required |
| `marker_size` | Physical marker size | Example: 2.4 mm |
| `label` | Legend text | Optional |

## Common usage

line connects data in input order without sorting; scatter draws individual observations. Overlay them using the same axes and color. Lines break at missing values and scatter skips them.

[Complete parameters and rules](plot-reference.en.md)

## Limits and related topics

[Error bars and bands](#uncertainty) · [Bars and steps](bars.en.md) · [Heatmaps and contours](heatmaps.en.md) · [Multiple axes and breaks](multi-axes.en.md)

<a id="uncertainty"></a>

## Error bars and bands

errorbar draws xerr/yerr at samples; band fills between lower/upper at x positions. Errors use data units, while cap_size and stroke width are physical lengths.

<!-- example:examples/manual/plot-errorbar.lay -->

```lay
# Minimal complete example: plot.errorbar
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.errorbar(x=[1,2,3],y=[1,3,2],yerr=[0.2,0.4,0.3])
page.add(p,offset=(7mm,6mm))
```

![plot-errorbar.lay preview](../../site/media/manual-plot-errorbar-960.webp)

Source · [plot-errorbar.lay](../../examples/manual/plot-errorbar.lay)

<!-- /example -->

Combine a translucent band, central line and point errors for one experiment. Errors may be symmetric or separately specify lower/upper sides, with corresponding sample positions.

<!-- example:examples/plot/scientific.lay -->

```lay
page = canvas(size=(180 mm, 82 mm), background="#ffffff")
d = table(src="results.csv")
style = plot_style(font_family="DejaVu Sans", font_size=8 pt, line_width=0.6 pt)
p = plot(size=(80 mm, 65 mm), x=axis(label="Time (s)"), y=axis(label="Intensity"), style=style)
p.band(x=d["time"], lower=d["lower"], upper=d["upper"], color="#0072B2")
p.line(x=d["time"], y=d["signal"], color="#0072B2", label="Experiment")
p.scatter(x=d["time"], y=d["signal"], color="#0072B2", marker_size=3 pt)
p.errorbar(x=d["time"], y=d["signal"], yerr=d["error"], color="#0072B2")
p.hline(y=2, color="#777777", line_dash=[2 pt, 2 pt], label="Reference")
p.legend(position= top_left)
left = page.add(p, target=page.top_left, offset=(7 mm, 6 mm))
h = plot(size=(80 mm, 65 mm), x=axis(label="x"), y=axis(label="y"), style=style)
heat = h.heatmap(z=[[1,2,3,4],[2,4,6,5],[3,6,9,6],[4,5,6,4]], extent=(0,4,0,4), origin= lower, cmap="viridis")
h.colorbar(heat, label="Value")
right = page.add(h, target=left.top_right, offset=(6 mm, 0 mm))
page.add(text(content="(a)", font_family="DejaVu Sans", font_size=9 pt), target=left.top_left)
page.add(text(content="(b)", font_family="DejaVu Sans", font_size=9 pt), target=right.top_left)
```

![scientific.lay preview](../../site/media/plot-scientific-960.webp)

Source · [scientific.lay](../../examples/plot/scientific.lay) · Dependencies · [results.csv](../../examples/plot/results.csv)

<!-- /example -->

Errors cannot be negative and arrays must match. Broken-axis/projection clipping does not invent error caps. Missing inputs retain diagnostics. Bounds are not error magnitudes.

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `yerr / xerr` | Error ranges | Match observations |
| `lower / upper` | Band boundaries | Same length as x |

### Common usage

Error bars express uncertainty per observation; band uses lower/upper bounds for intervals. The left panel combines lines, points, bands, error bars and a reference line; the right panel shows a heatmap.

[Complete parameters and rules](plot-reference.en.md)

### Limits and related topics

[Lines and scatter](line-scatter.en.md) · [Bars and steps](bars.en.md) · [Heatmaps and contours](heatmaps.en.md) · [Multiple axes and breaks](multi-axes.en.md)
