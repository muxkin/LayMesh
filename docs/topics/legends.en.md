# Legends and shared colorbars

Legends explain discrete series; colorbars explain numeric color mappings. Layer label supplies legend entries. color_scale shares one numeric rule among scatter, heatmaps, contours and standalone colorbars.

<!-- example:examples/manual/color_scale.lay -->

```lay
# Minimal complete example: color_scale
page=canvas(size=(100mm,75mm),background="#ffffff")
s=color_scale(norm=linear,vmin=0,vmax=5,cmap=["#ffffff90","#087f8c"])
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.scatter(x=[0,1,2,3],y=[1,2,4,3],c=[0,2,4,5],color_scale=s)
page.add(p,offset=(7mm,6mm))
```

![color_scale.lay preview](../../site/media/manual-color_scale-960.webp)

Source · [color_scale.lay](../../examples/manual/color_scale.lay)

<!-- /example -->

p.legend/p.colorbar decorate a chart. legend(layers=...) and colorbar(scale=...) are independently placed material. Shared mapping requires an explicit domain and the same configuration object, not merely the same palette name.

<!-- example:examples/plot/shared-colors.lay -->

```lay
# BEGIN DEMO
# One physical color scale for nonuniform cells, contours and point colors.
page=canvas(size=(256 mm,132 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt)
colors=color_scale(norm= centered,vmin=-2,vmax=2,center=0,cmap=["#264b69","#f4f3ef","#a04725"])
a=plot(size=(82 mm,92 mm),plot_area=box(offset=(16 mm, 18 mm), size=(60 mm, 54 mm)),style=s,x=axis(label="x",range=(0,4),ticks=[0,2,4]),y=axis(label="y",range=(0,4),ticks=[0,2,4]))
a.heatmap(z=[[-2,-1,0,1],[-1,0,1,2],[0,1,2,1],[1,2,1,0]],x_edges=[0,0.5,1.5,3,4],y_edges=[0,1,2.5,3,4],color_scale=colors)
ca=page.add(a,offset=(2 mm,5 mm))
page.add(text(content="(a) Nonuniform cells",font_family="DejaVu Sans",font_size=9 pt),target=ca.plot_top_left,offset=(0 mm,-12 mm))
b=plot(size=(82 mm,92 mm),plot_area=box(offset=(16 mm, 18 mm), size=(60 mm, 54 mm)),style=s,x=axis(label="x",range=(0,4),ticks=[0,2,4]),y=axis(label="y",range=(0,4),ticks=[0,2,4]))
b.contourf(z=[[-2,-1,0,1,2],[-1,0,1,2,1],[0,1,2,1,0],[1,2,1,0,-1],[2,1,0,-1,-2]],x=[0,1,2,3,4],y=[0,1,2,3,4],levels=[-2,-1,0,1],color_scale=colors)
b.contour(z=[[-2,-1,0,1,2],[-1,0,1,2,1],[0,1,2,1,0],[1,2,1,0,-1],[2,1,0,-1,-2]],levels=[-1,0,1],color="#555555",line_width=0.3 pt)
cb=page.add(b,offset=(83 mm,5 mm))
page.add(text(content="(b) Grid contours",font_family="DejaVu Sans",font_size=9 pt),target=cb.plot_top_left,offset=(0 mm,-12 mm))
c=plot(size=(82 mm,92 mm),plot_area=box(offset=(16 mm, 18 mm), size=(60 mm, 54 mm)),style=s,x=axis(label="x",range=(0,4),ticks=[0,2,4]),y=axis(label="y",range=(0,4),ticks=[0,2,4]))
c.scatter(x=[0.5,1,1.5,2,2.5,3,3.5],y=[1,3,2,1,3,2,3],c=[-2,-1,0,1,2,1,-1],color_scale=colors,marker_size=[2 mm,3 mm,4 mm,5 mm,6 mm,4 mm,3 mm],opacity=[1,1,0.7,1,1,0.7,1],marker_border_color="#444444",marker_border_width=0.2 mm)
cc=page.add(c,offset=(164 mm,5 mm))
page.add(text(content="(c) Color, size, opacity",font_family="DejaVu Sans",font_size=9 pt),target=cc.plot_top_left,offset=(0 mm,-12 mm))
page.add(colorbar(scale=colors,orientation= horizontal,length=92 mm,ticks=[-2,-1,0,1,2],label=formula(source=r"\Delta E\;(\mathrm{eV})",font_size=9 pt),style=s),offset=(76 mm,101 mm))
# END DEMO
```

![shared-colors.lay preview](../../site/media/plot-shared-colors-960.webp)

Source · [shared-colors.lay](../../examples/plot/shared-colors.lay)

<!-- /example -->

color_scale cannot be combined with a layer’s private cmap/vmin/vmax. Continuous scales interpolate RGB and alpha. Standalone legend layers must belong to valid charts in the current work.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `color_scale` | Shared color mapping | Explicitly reuse the same object |
| `orientation` | Colorbar direction | vertical / horizontal |
| `length` | Physical colorbar length | Positive length |

## Common usage

Continuous norms linear/log/symlog/centered require explicit finite increasing vmin/vmax. Log requires positive bounds and valid data. Symlog accepts positive constant; centered requires center strictly inside the range. Discrete scales use `norm="boundary",boundaries=[...]` instead of vmin/vmax. An internal boundary belongs to the interval on its right; the maximum belongs to the last interval.

cmap accepts the seven existing palettes or at least two #RGB/#RRGGBB colors. Continuous sequences interpolate linearly in RGB; discrete sequences select interval colors. Missing data is transparent. Outside values clamp by default, with optional under/over colors. Heatmaps, points, contours and colorbars reuse the exact mapping. Legacy heatmap cmap/vmin/vmax retain a private linear mapping; combining them with color_scale errors.

Scatter c and marker_fill are mutually exclusive. c must match x/y length. marker_size accepts a matching list of physical lengths, opacity a matching array in 0–1. Each stroke stays within its marker's final outer box. Legends use the layer's scalar default sample for per-point size/opacity; a colorbar explains numerical point colors.

Heatmap x_edges/y_edges are increasing cell boundaries, with columns+1/rows+1 entries. They conflict with extent; an unspecified dimension retains default uniform boundaries. Nonlinear axes, broken axes and nonuniform cells use vector cell geometry for accurate mapping. Original uniform linear heatmaps retain their default raster path.

contour/contourf require at least a 2×2 rectangular matrix and explicit increasing levels. x/y specify grid sample coordinates; defaults are `0..columns-1`/`0..rows-1`, or sample endpoints from extent. x/y and extent are mutually exclusive. [D3 contour](https://d3js.org/d3-contour/contour) coordinates `(i+0.5,j+0.5)` are corrected to actual samples, including nonuniform spacing. Cells adjacent to missing samples remain empty; scattered points are never interpolated automatically.

Independent decorations are reusable materials, placed through page/group.add with anchors, physical offsets, rotation and scaling. They never reserve plot margins or move panels. Legends preserve the explicit layer order without merging duplicate labels; empty labels and heatmaps are omitted. Options include rich title, columns, font_size, background, frame, sample_width, sample_gap, gap and padding. Optional style accepts plot_style; legends otherwise inherit the first layer's plot style.

A standalone colorbar requires scale and physical length; defaults are vertical and thickness=3 mm. It accepts ticks/format/notation/exponent/exponent_offset/label/label_offset/style. Its measured material bounds include all text, so add's top_left refers to that full boundary. Plain strings inherit styles; explicitly styled text/formula assets retain their formatting.

Local p.legend uses the same options. p.colorbar(layer,...) accepts a same-plot heatmap or any layer with a color scale; still at most one per plot. Existing side/manual positioning remains, with independent label_offset added. Standalone bars need no plot. Values increase left-to-right horizontally and bottom-to-top vertically, using the same normalization as their layers.

## Limits and related topics

[Data input and missing values](data.en.md) · [Plot area and physical size](plot-area.en.md) · [Axes and ticks](axes.en.md) · [Labels and scientific notation](axes.en.md#labels) · [Data anchors and annotations](annotations.en.md)
