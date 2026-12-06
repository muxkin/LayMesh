# Scientific data plots

Cartesian, polar and radar plots with fixed physical data areas and manually placed panels and decorations.

Open an example to edit it in the browser. To reproduce it locally, keep the source and its relative assets together and run `laymesh render SOURCE -o figure.pdf`.

## Precise coordinates and statistics

<a id="multi-axes-breaks"></a>

### Multiple axes and independent gaps

Three vertical axes have different breaks and physical gaps; the horizontal axis is independently broken. Edit the fixed data rectangle and axis offsets directly.

![Multiple axes and independent gaps](../../site/media/plot-multi-axes-breaks-960.webp)

[Source](../../examples/plot/multi-axes-breaks.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-multi-axes-breaks.html)

<a id="statistics"></a>

### Layers and descriptive statistics

Explicit bar positions and stacking baselines, steps, histogram density, ECDF, boxes and violins. A constant violin sample intentionally shows its median and warns.

![Layers and descriptive statistics](../../site/media/plot-statistics-960.webp)

[Source](../../examples/plot/statistics.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-statistics.html)

<a id="shared-colors"></a>

### Shared colors and independent colorbar

Nonuniform heatmap cells, grid contours and per-point color/size/opacity share one centered diverging scale. The standalone horizontal colorbar is positioned manually.

![Shared colors and independent colorbar](../../site/media/plot-shared-colors-960.webp)

[Source](../../examples/plot/shared-colors.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-shared-colors.html)

<a id="inset"></a>

### Manual inset

Separate plots, an arrow and text are composed with existing anchors inside one group. The main symlog plot and the linear inset retain independent mappings.

![Manual inset](../../site/media/plot-inset-960.webp)

[Source](../../examples/plot/inset.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-inset.html)

## Polar and radar plots

<a id="polar-directions"></a>

### Directional curves and signed radii

Compare mathematical angles with north/clockwise orientation; negative radii produce an expected suppressible warning.

![Directional curves and signed radii](../../site/media/plot-polar-directions-960.webp)

[Source](../../examples/plot/polar-directions.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-polar-directions.html)

<a id="polar-errors"></a>

### Polar uncertainty and caps

Radial/angular errors, hollow markers and physical hatching in a fixed sector.

![Polar uncertainty and caps](../../site/media/plot-polar-errors-960.webp)

[Source](../../examples/plot/polar-errors.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-polar-errors.html)

<a id="polar-rose"></a>

### Angular histograms and annular bars

Periodic bins preserve counts; explicit baselines stack sectors around a physical inner hole.

![Angular histograms and annular bars](../../site/media/plot-polar-rose-960.webp)

[Source](../../examples/plot/polar-rose.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-polar-rose.html)

<a id="polar-field"></a>

### Polar cells and periodic contours

Nonuniform radial cells and periodic contour fields share an independent colorbar.

![Polar cells and periodic contours](../../site/media/plot-polar-field-960.webp)

[Source](../../examples/plot/polar-field.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-polar-field.html)

<a id="radar"></a>

### Radar charts in original units

Explicit indicator ranges retain signed raw units and anchors, alongside a common-scale example.

![Radar charts in original units](../../site/media/plot-radar-960.webp)

[Source](../../examples/plot/radar.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-radar.html)

<a id="polar-data"></a>

### Polar and radar data from Python

NumPy fields/radar arrays persist as hashed JSON; missing adjacent grid cells remain empty.

![Polar and radar data from Python](../../site/media/plot-polar-data-960.webp)

[Source](../../examples/plot/polar-data.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-polar-data.html)

## Data and colors

<a id="dictionary-series"></a>

### Dictionary series and color cycles

Store experimental series in a dictionary and plot them with a loop and a tab10 color cycle.

![Dictionary series and color cycles](../../site/media/plot-dictionary-series-960.webp)

[Source](../../examples/plot/dictionary-series.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-dictionary-series.html)

<a id="cmap-presets"></a>

### 87 colormap presets

Browse the complete Matplotlib 3.11.2 preset collection with native categorical colors.

![87 colormap presets](../../site/media/plot-cmap-presets-960.webp)

[Source](../../examples/plot/cmap-presets.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-cmap-presets.html)

<a id="cmap-scales"></a>

### Shared preset scale

Use one cmap handle for heatmap, filled contours, numeric scatter and colorbar.

![Shared preset scale](../../site/media/plot-cmap-scales-960.webp)

[Source](../../examples/plot/cmap-scales.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/plot-cmap-scales.html)

[Gallery index](README.en.md)
