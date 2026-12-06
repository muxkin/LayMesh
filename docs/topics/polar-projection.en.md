# Polar and radar plots

polar uses theta/r. Its default zero points right and positive direction is counterclockwise, unlike page line angles with downward y. angle_unit determines data-angle units.

<!-- example:examples/manual/plot.lay -->

```lay
# Minimal complete example: plot
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.line(x=[0,1,2,3],y=[1,2,4,3],label="Signal")
page.add(p,offset=(7mm,6mm))
```

![plot.lay preview](../../site/media/manual-plot-960.webp)

Source · [plot.lay](../../examples/manual/plot.lay)

<!-- /example -->

theta_zero, theta_direction and inner_radius create gauges/rings. wrap=shortest crosses periods along the shortest route, while raw keeps angular differences. interpolation=polar/chord connects in data/page coordinates.

<!-- example:examples/plot/polar-directions.lay -->

```lay
# BEGIN DEMO
page=canvas(size=(205 mm,120 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt,grid_color="#dddddd")
p=plot(projection= polar,size=(98 mm,100 mm),plot_area=box(offset=(18 mm, 18 mm), size=(62 mm, 62 mm)),style=s,
       theta=axis(ticks=[0,90,180,270],grid= major),r=axis(range=(0,5),ticks=[1,3,5],grid= major,tick_font_size=6 pt))
a=p.line(theta=[0,45,90,135,180,225,270,315],r=[4.5,3,1.6,2.5,4,2.8,1.3,3.4],closed=true,marker= diamond,marker_size=1.7 mm,color="#264b69",label="Response")
p.line(theta=[350,10],r=[4,4],color="#b65337",line_width=0.6 mm,label="350 to 10 degrees")
p.scatter(theta=[180],r=[-4.5],marker= circle,marker_size=3 mm,marker_fill="none",marker_border_color="#b65337",marker_border_width=0.3 mm)
c=page.add(p,offset=(3 mm,4 mm))
page.add(text(content="(a) Directional response",font_family="DejaVu Sans",font_size=9 pt),target=c.plot_top_left,offset=(-4 mm,-15 mm))
page.add(text(content="Peak",font_family="DejaVu Sans",font_size=7 pt),target=c.data(theta=0,r=4.5),offset=(-12 mm,-6 mm))
q=plot(projection= polar,size=(98 mm,100 mm),plot_area=box(offset=(18 mm, 18 mm), size=(62 mm, 62 mm)),style=s,theta_zero=90 deg,theta_direction="cw",
       theta=axis(ticks=[0,90,180,270],tick_text=["N","E","S","W"],grid= major),r=axis(range=(0,5),ticks=[1,3,5],grid= major,tick_font_size=6 pt))
q.line(theta=[0,45,90,135,180,225,270,315],r=[4.5,3,1.6,2.5,4,2.8,1.3,3.4],closed=true,marker= diamond,marker_size=1.7 mm,color="#264b69")
d=page.add(q,offset=(103 mm,4 mm))
page.add(text(content="(b) North / clockwise",font_family="DejaVu Sans",font_size=9 pt),target=d.plot_top_left,offset=(-4 mm,-15 mm))
page.add(legend(layers=[a],style=s),offset=(12 mm,103 mm))
page.add(text(content="Negative radius: same point after a half-turn (warning can be hidden).",font_family="DejaVu Sans",font_size=7 pt),offset=(53 mm,107 mm))
# END DEMO
```

![polar-directions.lay preview](../../site/media/plot-polar-directions-960.webp)

Source · [polar-directions.lay](../../examples/plot/polar-directions.lay)

<!-- /example -->

Negative radii add half a turn and use their magnitude with a warning; logarithmic radial axes require positive values. plot_* still denotes the projection rectangle; query an axis spine for its actual curve.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `plot_area` | Projection rectangle | Center at rectangle center |
| `theta / r` | Angular and radial axes | Original data units |

## Common usage

[Editable source](../../examples/plot/polar-directions.lay). The right panel uses a north zero and clockwise angles. The hollow point in the left panel uses a negative radius, producing an expected, suppressible warning.

| Option | Default and behavior |
| --- | --- |
| `projection` | `cartesian`; new values `polar` and `radar` |
| `angle_unit` | `deg` or `rad`, default deg; applies to scalar data, ranges, ticks, angular errors and bar widths |
| `theta_zero` | `0 deg`, measured counterclockwise from the right; `90 deg` points up |
| `theta_direction` | `ccw` or `cw`, default ccw |
| `theta=axis(...)` | Linear angular axis; full circle by default. Increasing ranges span at most one turn; use `(300,420)` for a sector across zero |
| `r=axis(...)` | linear/log/symlog, reversal, rich labels, notation and physical offsets; nonnegative range, strictly positive for log |
| `r_label_angle` | `22.5 deg`, following the chosen zero and direction |
| `inner_radius` | `0 mm`; physical hole smaller than the outer radius; radial range maps between these radii |
| `wrap` | `shortest` connects 350→10 across zero; half-turn ties retain the original sign. `raw` preserves angular differences and multiple turns |
| `interpolation` | `polar` interpolates theta/r before projection; `chord` connects projected endpoints directly |
| `closed` | false for ordinary curves; true explicitly joins last and first |

Angular axis ranges/ticks and layer data are scalar numbers interpreted by `angle_unit`. The orientation options use the existing degree syntax. Degree tick labels include °; radian ticks show numbers, with `tick_text` available for custom π formulas. Automatic linear radial ranges start at zero; logarithmic ranges use positive magnitudes.

`a.data(theta=...,r=...)` accepts original values and rejects anchors outside the radial range or sector. `a.plot_*` still refers to the specified rectangle. `a.axis(name="theta|r",anchor="start|center|end")` references the outer angular arc or radial ray; center means the physical midpoint along that arc/ray. Instance rotation and group scaling are applied afterwards.

Negative radii project as `(theta + half turn, abs(r))` and produce `W_POLAR_NEGATIVE_RADIUS`. Inputs are not modified. Continuous paths split at raw radius zero before projection. Error caps occur only at visible original endpoints. Actual zero radii are invalid on a logarithmic scale; synthetic zero baselines and crossing error intervals are clipped before logarithms. Curve tessellation is bounded by 0.001 mm locally; anchors use analytical coordinates.

## Limits and related topics

[Polar layers](#polar-layers) · [Radar charts](#radar)

<a id="polar-layers"></a>

## Polar layers

Polar layers reuse line, scatter, errors, bars and field APIs, with x/y interpreted as theta/r. Error and bar widths use angular/radial data units; stroke widths remain physical.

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

Compare polar interpolation and chord lines on one page, then add angular/radial errors. Sector cells and contours can share a color scale.

<!-- example:examples/plot/polar-errors.lay -->

```lay
# BEGIN DEMO
page=canvas(size=(128 mm,112 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=8 pt)
p=plot(projection= polar,size=(118 mm,100 mm),plot_area=box(offset=(23 mm, 20 mm), size=(72 mm, 72 mm)),style=s,
       theta=axis(range=(0,240),ticks=[0,60,120,180,240],grid= major),r=axis(range=(0,8),ticks=[2,4,6,8],grid= major,tick_font_size=6 pt))
b=p.band(theta=[10,45,90,135,180,225],lower=[3,4,3,2,3,2],upper=[5,6,5,4,5,4],fill="#b3c5ce",hatch="slash",hatch_spacing=2 mm,hatch_width=0.1 mm,opacity=0.45,label="Uncertainty")
e=p.errorbar(theta=[10,45,90,135,180,225],r=[4,5,4,3,4,3],thetaerr=6,rerr=0.5,marker= diamond,marker_size=2 mm,marker_fill="none",marker_border_color="#264b69",color="#264b69",cap_size=2 mm,label="Measurements")
c=page.add(p,offset=(4 mm,2 mm))
page.add(text(spans=[span("Signal "),formula(source=r"I(\theta)",font_size=10 pt)],font_family="DejaVu Sans",font_size=10 pt),offset=(30 mm,5 mm))
page.add(legend(layers=[b,e],columns=2,style=s),offset=(20 mm,99 mm))
# END DEMO
```

![polar-errors.lay preview](../../site/media/plot-polar-errors-960.webp)

Source · [polar-errors.lay](../../examples/plot/polar-errors.lay)

<!-- /example -->

Projection handles visibility on original geometry; zero crossings and missing points can split paths. Do not use length units in angular data arrays; angle-configuration parameters support angle-unit syntax.

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `theta / r` | Angular and radial data | Matching sequence lengths |
| `plot_area` | Physical plot area | Does not shrink when explicitly fixed |

### Common usage

| Method | Polar parameters |
| --- | --- |
| `line/scatter/step` | `theta/r`; step retains pre/mid/post; scatter supports per-point color, physical size and opacity |
| `errorbar` | `theta/r` with `thetaerr/rerr`; scalar, per-point or asymmetric two-row errors; angular errors are arcs |
| `area/band` | `theta/r/baseline` or `theta/lower/upper`; baselines can be arrays |
| `bar` | `positions/values/width/baseline`; angle positions/width, signed radial increments; default width 20° or its radian equivalent |
| `hist` | `values/bins/weights/stat`; wrap angles into one turn, default 10 bins over the current angular range |
| `heatmap` | Required `z/theta_edges/r_edges`; rows are radial, columns angular; cells are annular sectors |
| `contour/contourf` | Required `z/theta/r/levels`; increasing, optionally nonuniform grids; compute in original grid units then project |

Histogram probability uses included total weight; density also divides by bin width in the chosen angle unit. Radial height represents the statistic directly, without square-root area normalization. Observations outside a partial sector are excluded with a warning.

Contours use `periodic=true` explicitly for full-circle grids, with increasing theta samples that do not repeat the endpoint. The last sample connects to the first. Default false does not infer periodicity. Cells adjacent to missing samples remain empty. Seam handling does not accumulate fill opacity. Negative radial grids use the same half-turn reflection.

[Field source](../../examples/plot/polar-field.lay) · [Errors and hatching](../../examples/plot/polar-errors.lay) · [Angular histogram and stacking](../../examples/plot/polar-rose.lay). Reuse existing color scales, local/standalone legends and colorbars, and physical hatches. Local colorbars follow the data rectangle sides; overlap warns without moving anything.

Polar plots currently have one angular and one radial axis. Additional axes, breaks, and polar box/violin layers are rejected explicitly.

### Limits and related topics

[Projection and radial axes](polar-projection.en.md) · [Radar charts](#radar)

<a id="radar"></a>

## Radar charts

radar assigns each category an angle and its own domain, normalizing values into a common physical radius. It compares multi-metric shapes without implying that different units have equal meaning.

Match categories with ranges and use closed=true line or area to join endpoints. Original-data anchors accept category/value; labels use categories or separate text.

<!-- example:examples/plot/radar.lay static -->

```lay
# BEGIN DEMO
page=canvas(size=(238 mm,126 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt)
p=plot(projection= radar,size=(115 mm,110 mm),plot_area=box(offset=(25 mm, 25 mm), size=(64 mm, 64 mm)),style=s,
       categories=["Strength","Density","Cost","Temperature","Life"],
       category_labels=["Strength (MPa)","Density", "Cost", "Temperature (C)","Life"],
       ranges=[(0,1000),(0,10),(0,100),(-50,150),(0,100)],r=axis(ticks=[0.5,1],grid= major,tick_font_size=5 pt))
a=p.area(values=[800,6,40,70,80],fill="#264b69",color="#264b69",opacity=0.18,label="Material A")
b=p.area(values=[600,4,70,120,65],fill="#b46c50",color="#b46c50",opacity=0.18,label="Material B")
p.line(values=[800,6,40,70,80],marker= diamond,marker_size=1.5 mm,color="#264b69")
p.line(values=[600,4,70,120,65],marker= triangle,marker_size=1.5 mm,color="#b46c50")
c=page.add(p,offset=(2 mm,0 mm))
page.add(text(content="(a) Explicit ranges, original units",font_family="DejaVu Sans",font_size=9 pt),offset=(12 mm,5 mm))
q=plot(projection= radar,size=(115 mm,110 mm),plot_area=box(offset=(25 mm, 25 mm), size=(64 mm, 64 mm)),style=s,categories=["A","B","C","D","E"],radar_frame="circle",r=axis(range=(0,1),ticks=[0.5,1],grid= major,tick_font_size=5 pt))
q.area(values=[0.8,0.6,0.4,0.6,0.8],fill="#264b69",opacity=0.18)
q.line(values=[0.8,0.6,0.4,0.6,0.8],marker= diamond,marker_size=1.5 mm,color="#264b69")
d=page.add(q,offset=(120 mm,0 mm))
page.add(text(content="(b) Common scale / circular frame",font_family="DejaVu Sans",font_size=9 pt),offset=(128 mm,5 mm))
page.add(legend(layers=[a,b],columns=2,style=s),offset=(78 mm,108 mm))
# END DEMO
```

![radar.lay preview](../../site/media/plot-radar-960.webp)

Source · [radar.lay](../../examples/plot/radar.lay)

<!-- /example -->

Category order is not inferred. Each series must match category count with valid domains and visible values. Continuous polar theta selection is not a category index.

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `categories` | Categories and order | Explicitly specified |
| `range` | Radial data range | Linear and non-reversed |

### Common usage

At least three unique categories retain input order, equally spaced, starting at the top clockwise by default. `category_labels` accepts matching rich labels. `radar_frame="polygon|circle"` defaults to polygon with aligned grid vertices. `line/scatter/area(values=...)` accept matching arrays; lines and areas close by default and use straight edges.

Without `ranges`, every category shares `r.range`, or one automatic range computed across all series. Explicit `ranges` normalizes each indicator linearly and conflicts with a common `r.range`. In this mode r.ticks specifies common 0–1 positions while displayed values use each indicator's original units. With offset notation and independent ranges, each spoke displays its own multiplier. Negative original values inside their ranges keep their category direction. Out-of-range values error; missing values break lines and suppress the affected series' closed area.

`a.data(category=...,value=...)` uses raw units; `a.axis(name=category,anchor=...)` references a spoke. Radar uses linear, non-reversed scales, with no theta axis, inner hole or breaks.

### Limits and related topics

[Projection and radial axes](polar-projection.en.md) · [Polar layers](#polar-layers)
