# Heatmaps and contours

heatmap represents cell values, contour represents sampled-field isolines and contourf fills level intervals. All require rectangular matrices, but cell edges differ from sample coordinates.

<!-- example:examples/manual/plot-heatmap.lay -->

```lay
# Minimal complete example: plot.heatmap
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.heatmap(z=[[1,2,3],[2,4,2],[1,3,1]],extent=(0,4,0,5),origin=lower)
page.add(p,offset=(7mm,6mm))
```

![plot-heatmap.lay preview](../../site/media/manual-plot-heatmap-960.webp)

Source · [plot-heatmap.lay](../../examples/manual/plot-heatmap.lay)

<!-- /example -->

Share color_scale across heatmaps and contours. x_edges/y_edges are heatmap boundaries; contour x/y are sample coordinates. Nonuniform or broken axes use vector cells for accurate mapping.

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

levels must increase and contours need at least 2×2 samples. Missing regions are not interpolated and scattered observations do not become a grid automatically. Coordinates and extent are exclusive; ragged rows error.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `z` | 2D data matrix | Equal-length rows |
| `x_edges / y_edges` | Cell edges | Strictly increasing; exclusive with extent |
| `levels` | Contour levels | Strictly increasing |

## Common usage

Continuous norms linear/log/symlog/centered require explicit finite increasing vmin/vmax. Log requires positive bounds and valid data. Symlog accepts positive constant; centered requires center strictly inside the range. Discrete scales use `norm="boundary",boundaries=[...]` instead of vmin/vmax. An internal boundary belongs to the interval on its right; the maximum belongs to the last interval.

cmap accepts all [Matplotlib 3.11.2 presets](#cmaps), an immutable cmap(...) handle, or at least two custom colors. Continuous sequences interpolate linearly in RGB; discrete sequences select interval colors. Missing data is transparent. Outside values clamp by default, with optional under/over colors. Heatmaps, points, contours and colorbars reuse the exact mapping. Legacy heatmap cmap/vmin/vmax retain a private linear mapping; combining them with color_scale errors.

Scatter c and marker_fill are mutually exclusive. c must match x/y length. marker_size accepts a matching list of physical lengths, opacity a matching array in 0–1. Each stroke stays within its marker's final outer box. Legends use the layer's scalar default sample for per-point size/opacity; a colorbar explains numerical point colors.

Heatmap x_edges/y_edges are increasing cell boundaries, with columns+1/rows+1 entries. They conflict with extent; an unspecified dimension retains default uniform boundaries. Nonlinear axes, broken axes and nonuniform cells use vector cell geometry for accurate mapping. Original uniform linear heatmaps retain their default raster path.

contour/contourf require at least a 2×2 rectangular matrix and explicit increasing levels. x/y specify grid sample coordinates; defaults are `0..columns-1`/`0..rows-1`, or sample endpoints from extent. x/y and extent are mutually exclusive. [D3 contour](https://d3js.org/d3-contour/contour) coordinates `(i+0.5,j+0.5)` are corrected to actual samples, including nonuniform spacing. Cells adjacent to missing samples remain empty; scattered points are never interpolated automatically.

Filled levels define interval lower bounds: regions below the first are empty, the highest extends upward. Subtracting adjacent nested superlevel sets produces disjoint bands, preserving translucent opacity. Without a scale, contourf creates a private viridis mapping from finite data, while contour uses the layer's single color.

## Limits and related topics

[Lines and scatter](line-scatter.en.md) · [Error bars and bands](line-scatter.en.md#uncertainty) · [Bars and steps](bars.en.md) · [Multiple axes and breaks](multi-axes.en.md)

<a id="cmaps"></a>

## Colormap presets

cmap is an immutable named colormap; palette returns a color list for loops or plot_style. Presets use Matplotlib 3.11.2 native LUTs without a runtime Matplotlib dependency.

<!-- example:examples/manual/cmaps.lay -->

```lay
# Preset discovery, sampling, colors and immutable reversal.
page=canvas(size=(100mm,60mm),background="#ffffff")
cm=cmap("viridis")
names=cmap_names(category="sequential")
colors=cm.colors(8)
reverse=cm.reversed()
accent=cm.sample(0.5)
cycle=palette("tab10",8)
for i,color in enumerate(colors) {
 page.add(rect(size=(10mm,12mm),fill=color),offset=(10mm+i*10mm,8mm))
 page.add(rect(size=(10mm,12mm),fill=reverse.sample(i/7)),offset=(10mm+i*10mm,24mm))
 page.add(rect(size=(10mm,8mm),fill=cycle[i]),offset=(10mm+i*10mm,40mm))
}
```

![cmaps.lay preview](../../site/media/manual-cmaps-960.webp)

Source · [cmaps.lay](../../examples/manual/cmaps.lay)

<!-- /example -->

Iterate over cmap_names() to explore every preset. Categorical colors retain native order, sequential maps sample evenly and cyclic maps omit the repeated endpoint. Shared color_scale keeps layers and colorbars consistent.

Names are case-sensitive and support native aliases and _r; rdbu aliases RdBu. n is an integer from 0 to 10,000; t must be finite and is clamped outside the domain. Existing names now use Matplotlib colors, changing some previous output.

Names are case-sensitive. Native Matplotlib aliases and `_r` names are accepted; `rdbu` aliases `RdBu`. `cmap_names()` lists 87 canonical presets; `reversed=true` lists 174 canonical names. All registered upstream aliases remain usable.

`cmap("viridis")` returns an immutable handle; `.sample(t)` clamps finite positions to 0–1, `.colors(n)` returns typed colors, and `.reversed()` creates an independent reversed handle. `palette("tab10")` is a shortcut for `cmap("tab10").colors()`.

Sequential and diverging palettes use evenly spaced positions, with one sample at the midpoint. Cyclic palettes sample `[0, 1)` to avoid a repeated endpoint. Qualitative palettes select original colors in order and wrap when `n` exceeds their size. Omitted/null `n` uses the native LUT size; `n=0` is empty, and integers outside 0–10,000 are rejected.

```lay fragment
cm = cmap("coolwarm")
scale = color_scale(norm="centered", vmin=-2, vmax=2, center=0, cmap=cm)
style = plot_style(colors=palette("tab10"))
```

The same color_scale can be shared by heatmap, contourf, numeric scatter and colorbar. Custom color lists retain RGB/alpha interpolation. Explicit layer colors override the style cycle.

[Dictionary series](../../examples/plot/dictionary-series.lay) · [Shared scale](../../examples/plot/cmap-scales.lay) · [Full catalogue](../../examples/plot/cmap-presets.lay)

### Preset catalogue

| Category | Presets |
| --- | --- |
| `sequential` | `magma`, `inferno`, `plasma`, `viridis`, `cividis`, `Blues`, `BuGn`, `BuPu`, `GnBu`, `Greens`, `Greys`, `OrRd`, `Oranges`, `PuBu`, `PuBuGn`, `PuRd`, `Purples`, `RdPu`, `Reds`, `Wistia`, `YlGn`, `YlGnBu`, `YlOrBr`, `YlOrRd`, `afmhot`, `autumn`, `bone`, `cool`, `copper`, `gist_heat`, `gray`, `hot`, `pink`, `spring`, `summer`, `winter` |
| `diverging` | `berlin`, `managua`, `vanimo`, `BrBG`, `PRGn`, `PiYG`, `PuOr`, `RdBu`, `RdGy`, `RdYlBu`, `RdYlGn`, `Spectral`, `bwr`, `coolwarm`, `seismic` |
| `cyclic` | `twilight`, `twilight_shifted`, `hsv` |
| `qualitative` | `Accent`, `okabe_ito`, `Dark2`, `Paired`, `Pastel1`, `Pastel2`, `Set1`, `Set2`, `Set3`, `tab10`, `tab20`, `tab20b`, `tab20c` |
| `misc` | `turbo`, `CMRmap`, `binary`, `brg`, `cubehelix`, `flag`, `gist_earth`, `gist_gray`, `gist_ncar`, `gist_rainbow`, `gist_stern`, `gist_yarg`, `gnuplot`, `gnuplot2`, `jet`, `nipy_spectral`, `ocean`, `prism`, `rainbow`, `terrain` |

### Compatibility and reproduction

Colors now follow Matplotlib 3.11.2, including native reversed LUTs and 8-bit RGB quantization. Older cividis/RdBu output can change. Data and source hashes are committed; ordinary native/WASM builds do not require Python or Matplotlib. To regenerate or verify, install the optional `packaging/cmap-requirements.txt` and run `python scripts/build-cmaps.py` or append `--check`. Source attribution and the Matplotlib license are included in release notices.
