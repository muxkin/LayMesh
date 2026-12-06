# Axes and ticks

axis configures domain, mapping, ticks and labels. The default primary axes are x/y. Explicit range makes charts comparable. linear, log and symlog are data transforms, not page rotations.

<!-- example:examples/manual/axis.lay -->

```lay
# Minimal complete example: axis
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4),ticks=[0,2,4],label="Time"),y=axis(range=(0,5),grid=major))
p.line(x=[0,1,2,3],y=[1,2,4,3])
page.add(p,offset=(7mm,6mm))
```

![axis.lay preview](../../site/media/manual-axis-960.webp)

Source · [axis.lay](../../examples/manual/axis.lay)

<!-- /example -->

Pair ticks with tick_text for category strings or formulas. minor_ticks and grid control subdivisions and background grids. Select chart.axes["x"].spine.path for the spine, or component bounds for title alignment.

<!-- example:examples/plot/multi-axes-breaks.lay -->

```lay
# BEGIN DEMO
# Independent axis gaps. Lengths are literal mm, not stretch factors.
page=canvas(size=(210 mm,128 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=8 pt)
p=plot(size=(195 mm,112 mm),plot_area=box(offset=(24 mm, 20 mm), size=(110 mm, 62 mm)),style=s,
 x=axis(label="Time (s)",range=(0,10),ticks=[0,1,2,8,9,10],breaks=[(2,8)],break_gap=3 mm,segment_lengths=[45 mm,62 mm],minor_ticks="auto"),
 y=axis(label="Signal (a.u.)",range=(0,100),ticks=[0,5,80,90,100],breaks=[(10,80)],break_gap=2 mm,segment_lengths=[20 mm,40 mm],line_color="#264b69"))
p.add_axis(name="temperature",side= right,offset=0 mm,
 axis=axis(label="Temperature (K)",range=(200,1000),ticks=[200,400,800,1000],breaks=[(400,800)],break_gap=4 mm,segment_lengths=[29 mm,29 mm],line_color="#a04725"))
p.add_axis(name="pressure",side= right,offset=29 mm,
 axis=axis(label="Pressure (MPa)",range=(0,100),ticks=[0,25,50,75,100],line_color="#34705a"))
a=p.line(x=[0,1,2,8,9,10],y=[1,5,9,84,92,98],marker= circle,color="#264b69",label="Signal")
b=p.line(x=[0,1,2,8,9,10],y=[220,300,380,830,910,980],y_axis="temperature",marker= diamond,color="#a04725",label="Temperature")
c=p.line(x=[0,1,2,8,9,10],y=[15,26,40,55,72,91],y_axis="pressure",line_dash=[2 mm,1 mm],color="#34705a",label="Pressure")
p.errorbar(x=[1,9],y=[5,91],yerr=[4,8],color="#264b69",cap_size=2 mm)
chart=page.add(p,offset=(6 mm,8 mm))
page.add(text(content="Independent gaps on three vertical axes",font_family="DejaVu Sans",font_size=10 pt),target=chart.plot_top_left,offset=(0 mm,-14 mm))
page.add(legend(layers=[a,b,c],columns=3,gap=3 mm,background="none"),target=chart.plot_bottom_left,offset=(0 mm,23 mm))
# This data anchor uses temperature values, including its independent break.
page.add(text(content="T",font_family="DejaVu Sans",font_size=8 pt,color="#a04725"),anchor=bottom_left,target=chart.data(x=9,y=910,y_axis="temperature"),offset=(2 mm,-2 mm))
# END DEMO
```

![multi-axes-breaks.lay preview](../../site/media/plot-multi-axes-breaks-960.webp)

Source · [multi-axes-breaks.lay](../../examples/plot/multi-axes-breaks.lay)

<!-- /example -->

log requires positive bounds and valid data. Explicit tick_text must match ticks. axis.min/max mean numerical domain endpoints, including on reversed axes.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `range` | Data range | May be explicit |
| `minor_ticks` | Minor ticks | []; explicitly enable auto |
| `reverse` | Reverse display | false |

## Common usage

The primary names are x/y. Added names must be nonempty and unique. `side="left|right|top|bottom"` defaults to right. `offset=0 mm` is measured outward from the corresponding data edge; negative values are allowed. Axes on the same side do not push one another apart. Every layer accepts `x_axis/y_axis` (defaults x/y), rejecting missing names and wrong directions. Each automatic domain uses only its own bound data; an unused axis needs an explicit range.

`chart.data(...)` uses original values with the selected axes' transforms, reversal and segments. `chart.axis(name=...,anchor="start|center|end")` uses the domain minimum/maximum for start/end even on a reversed axis. Center is the physical midpoint, possibly within a gap. Both kinds of anchors follow instance rotation and group scaling. Placement offsets use the surrounding page or group's coordinate system.

| Axis option | Behavior |
| --- | --- |
| `reverse=false` | Reverse display, preserving input data and statistics |
| `scale="symlog", constant=1` | Transform `sign(x)*log(1+abs(x)/constant)`; positive constant in original data units, allowing zero and negatives |
| `tick_text=[...]` | Strings, text or formula definitions; requires equally long explicit ticks, in input order |
| `tick_rotation=0 deg` | Rotate around each label center; placement measures rotated bounds |
| `tick_offset=(0 mm,0 mm)` | Local physical offset, right/down positive |
| `tick_font_size=...`, `tick_color="#..."` | Independent tick and multiplier styles; tick marks also use tick_color. Explicit text/formula asset styles remain intact |
| `line_color="#..."`, `line_width=...` | Axis line/default text color and physical stroke width; tick_color can override tick color |
| `spine=false` | Hide the spine and its break marks while retaining ticks and labels |
| `minor_ticks="auto"` | Opt in; subdivide numeric intervals into fifths for linear/symlog axes, or decimal 2–9 ticks for log axes. Original default remains an empty list |
| `grid="none|major|both"` | Per-axis grids behind the data; added axes default to none |

Existing label_offset/exponent_offset remain independent. Categories require explicit numeric positions and tick_text; neither category order nor axis selection is inferred.

## Limits and related topics

[Data input and missing values](data.en.md) · [Plot area and physical size](plot-area.en.md) · [Labels and scientific notation](#labels) · [Legends and shared colorbars](legends.en.md) · [Data anchors and annotations](annotations.en.md)

<a id="labels"></a>

## Labels and scientific notation

Labels and scientific notation change display, not source data. notation, format and exponent determine tick text; independent label_offset and exponent_offset control physical position.

Use text or formula material in tick_text for independent formatting. tick_rotation rotates about each label center; a fixed plot_area helps compare the occupied space before and after rotation.

<!-- example:examples/plot/scientific-labels.lay -->

```lay
# Two independently placed 76 x 52 mm data rectangles.
# Label and exponent offsets are independent chart-local physical lengths (right/down).
# The short x title shares the multiplier row; only default collisions add a title row.
page = canvas(size=(220 mm, 115 mm), background="#ffffff")
style = plot_style(font_family="DejaVu Sans", font_size=8 pt, colors=["#264b69"])
q_label = text(spans=[formula(source=r"q", font_size=9 pt), span(" ("),
                      formula(source=r"\mathrm{nm}^{-1}", font_size=9 pt), span(")")],
               font_family="DejaVu Sans", font_size=9 pt)
left = plot(size=(110 mm, 98 mm), plot_area=box(offset=(24 mm, 22 mm), size=(76 mm, 52 mm)), frame= box, style=style,
            x=axis(label=q_label, range=(-0.002, 0.002), ticks=[-0.002, 0, 0.002],
                   notation= scientific, format=".1e", tick_direction= in),
            y=axis(label=formula(source=r"I-I_0", font_size=10 pt), range=(-1000000, 1000000),
                   ticks=[-1000000, 0, 1000000], notation= offset, format=".1f", tick_direction= in))
left.hline(y=0, color="#bbbbbb", line_width=0.4 pt)
left.line(x=[-0.002, -0.001, 0, 0.001, 0.002], y=[-800000, -500000, 0, 500000, 800000],
          marker= circle, marker_size=2 mm, label=formula(source=r"\Delta I(q)", font_size=8 pt))
left.legend(position= top_left, background="none")
a = page.add(left, anchor= plot_top_left, offset=(30 mm, 32 mm))
page.add(text(content="(a) Scientific ticks", font_family="DejaVu Sans", font_size=10 pt),
         target=a.plot_top_left, offset=(0 mm, -24 mm))

right = plot(size=(110 mm, 98 mm), plot_area=box(offset=(24 mm, 22 mm), size=(76 mm, 52 mm)), frame= box, style=style,
             x=axis(label=formula(source=r"t\;(\mathrm{s})", font_size=9 pt), range=(0, 0.000003),
                    ticks=[0, 0.000001, 0.000002, 0.000003], notation= offset, exponent=-6,
                    format=".0f", exponent_offset=(0 mm, -0.5 mm),
                    label_offset=(0 mm, 0.5 mm), tick_direction= in),
             y=axis(label=formula(source=r"E\;(\mathrm{J})", font_size=9 pt), range=(0, 200000),
                    ticks=[0, 100000, 200000], notation= offset, format=".0f", tick_direction= in))
right.line(x=[0, 0.0000005, 0.000001, 0.0000015, 0.000002, 0.0000025, 0.000003],
           y=[20000, 40000, 65000, 100000, 125000, 158000, 190000], marker= diamond, marker_size=2 mm,
           label=text(spans=[span("Model "), formula(source=r"E(t)", font_size=8 pt)],
                      font_family="DejaVu Sans", font_size=8 pt))
right.legend(position= top_left, background="none")
b = page.add(right, anchor= plot_top_left, offset=(134 mm, 32 mm))
page.add(text(content="(b) Shared multipliers", font_family="DejaVu Sans", font_size=10 pt),
         target=b.plot_top_left, offset=(0 mm, -24 mm))
```

![scientific-labels.lay preview](../../site/media/plot-scientific-labels-960.webp)

Source · [scientific-labels.lay](../../examples/plot/scientific-labels.lay)

<!-- /example -->

Explicit text/formula styles remain intact rather than being fully replaced by axis defaults. Do not multiply a displayed scientific factor into the input again. Layout warnings indicate insufficient label space.

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `label` | Axis or legend label | String, text or formula |
| `tick_text` | Custom tick labels | Same length as ticks |

### Common usage

Axis, layer legend, and colorbar `label` values accept strings, `text(...)`, or `formula(...)`. Strings inherit the plot color and the relevant font size. Text/formula materials retain their own styling, explicit sizes, widths, and wrapping, without automatic scaling. Use existing `text(spans=[...])` for mixed content. Relative font paths still resolve against the material's defining `.lay` file.

Axes and `colorbar(...)` share these options:

| Option | Display rule |
| --- | --- |
| `notation="plain"` | Default, retaining existing number formatting. `format=".2e"` still produces ordinary `1.00e+6` text |
| `notation="scientific"` | Each nonzero tick becomes `a×10ⁿ` with a mathematical superscript. Default precision is `.2e`; explicit `format` must have exponential type `e`. Zero displays as `0`; rounding carries into the exponent |
| `notation="offset"` | One shared `×10ⁿ` multiplier. The default exponent is the decimal order of the maximum absolute domain endpoint. A zero exponent omits the multiplier |
| `exponent=6` | Explicit integer exponent, only for `offset`. Representable multipliers support `-323…308`; overflowing scaled ticks raise an error |
| `format=".1f"` | In `offset` mode formats the value divided by the multiplier; `1500000` with exponent `6` becomes `1.5` |
| `exponent_offset=(dx,dy)` | Only for `offset`; physical displacement, default `(0 mm,0 mm)`. Positive x goes right, positive y goes down; negatives are allowed |

The x-axis multiplier sits below the ticks at the right; the y-axis multiplier sits above the axis at the left. `tick_labels=false` hides the multiplier too. Measured labels and multipliers contribute to surrounding space requirements. Notation changes only display: data and `chart.data(...)` use original values, with unchanged linear/log mappings. Insufficient fixed margins or `plot_area` space produce warnings while retaining the data rectangle and all manually placed neighboring panels.

The centered x-axis title normally shares the row below the ticks with the right-aligned multiplier. Only an overlap between their measured default bounds places the title below the multiplier, separated by **1.2 mm**. Formula superscripts/subscripts, text widths and line breaks participate in measurement. Without an x-axis multiplier, the previous default title placement is retained.

`axis(label_offset=(dx,dy))` shifts the title independently; `exponent_offset` shifts the multiplier independently. Offsets are applied after default placement and collision handling, so moving either decoration does not reposition the other. Both use **chart-local physical coordinates**, with x right and y down, followed by chart rotation or containing-group scaling. Even the rotated y-axis title translates along those two local directions. Offset-induced title/multiplier overlaps and insufficient space produce `W_PLOT_LAYOUT` while retaining the requested settings. Automatic margins measure required space; a legacy title positioned at the frame edge can still be shifted outside that frame, in which case its position is retained with a warning. Use `plot_area` to reserve explicit surrounding space. Colorbars also accept independent `label_offset`, retaining their existing layout rules.

For more complex title layouts, use independent `page.add(text(...))` or `group.add(text(...))` placements targeting data-rectangle anchors.

[Editable source](../../examples/plot/scientific-labels.lay) · [SVG](../../examples/plot/scientific-labels.svg) · [PDF](../../examples/plot/scientific-labels.pdf). Both data rectangles are explicitly **76 × 52 mm**, with page top-left positions **(30,32) mm** and **(134,32) mm**. The right panel shifts its x-axis title down 0.5 mm and its multiplier up 0.5 mm while preserving the data rectangle.

### Limits and related topics

[Data input and missing values](data.en.md) · [Plot area and physical size](plot-area.en.md) · [Axes and ticks](axes.en.md) · [Legends and shared colorbars](legends.en.md) · [Data anchors and annotations](annotations.en.md)
