# Shapes and paths

Closed shapes use fill and border_*; open lines use line_*. path(commands=...) preserves source nodes and segments rather than render subdivisions. Shaft and heads affect ink, while the complete centerline reaches logical endpoints.

<!-- example:examples/manual/line.lay -->

```lay
# Minimal complete example: line
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(line(length=55mm,angle=20deg,start_cap=round,end_head=head(shape=triangle,size=(6mm,5mm)),line_width=2mm),offset=(12mm,15mm))
# Geometry-free material: its endpoints are supplied when placed.
wire=line(line_color="#087f8c",end_head=head(shape=open))
a=page.add(rect(size=(18mm,10mm),fill="#e0f1ef"),offset=(10mm,50mm))
b=page.add(rect(size=(18mm,10mm),fill="#e0f1ef"),offset=(70mm,55mm))
page.add(wire,start=a.middle_right,end=b.middle_left,start_offset=(2mm,0mm),end_offset=(-2mm,0mm))
```

![line.lay preview](../../site/media/manual-line-960.webp)

Source · [line.lay](../../examples/manual/line.lay)

<!-- /example -->

Use line() or style-only line(...) as material and supply start/end in add, or retain dx/dy or length/angle, never both. Construction may omit geometry; placement must determine it. start_head points opposite the start tangent and end_head along the end tangent. triangle/open/stealth locate their tip; dot/diamond/bar locate their center. Zero length plus an explicit angle creates standalone heads.

<!-- example:examples/gallery/shapes/path-commands.lay -->

```lay
# Gallery: shapes / path-commands
page = canvas(name="Path commands", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Path commands", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
curve = path(commands=[
    move_to(0 mm, 27 mm),
    line_to(12 mm, 5 mm),
    quad_to(23 mm, -5 mm, 35 mm, 10 mm),
    cubic_to(44 mm, 24 mm, 54 mm, 7 mm, 65 mm, 13 mm),
    arc_to(12 mm, 12 mm, 0 deg, false, true, 82 mm, 27 mm)
], fill="none", border_color="#087f8c", border_width=1.5 mm,
   border_cap=round, border_join=round)
page.add(curve, target=page.top_left, offset=(13 mm, 31 mm))
# END DEMO
```

![path-commands.lay preview](../../site/media/gallery-shapes-path-commands-960.webp)

Source · [path-commands.lay](../../examples/gallery/shapes/path-commands.lay)

<!-- /example -->

Closed subpaths reject heads; each open subpath receives its own endpoint styles. Short lines do not shrink heads. Zero-length layout retains cap/head dimension rules while path length remains zero. arrow(...) creates a filled shape; line arrows use line(...,end_head=head(...)). Missing material geometry without start/end is reported at add. Coincident connection endpoints error rather than creating a zero-length head.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `path` | Path commands and coordinates | Coordinates use length units |
| `fill_rule` | Fill rule | nonzero / evenodd |

## Common usage

Use rect, ellipse, polygon, polyline, path, line for vector materials. Path coordinates use physical units; fill rules control overlapping areas and holes. Fusion requires already placed vector instances in the same container.

[Complete parameters and rules](../language-reference.en.md)

## Limits and related topics

[Image import and cropping](images.en.md) · [Text and fonts](fonts.en.md) · [Resource paths](images.en.md#resources) · [Mathematical formulas](formulas.en.md) · [Fills, gradients and outlines](fills.en.md)

## Line direction and endpoint styles

Use `line(...,end_head=head(...))` for line heads and [arrow() and its templates](arrows.en.md) for filled arrows. Identifiable legacy line-arrow calls retain migration diagnostics.

```lay fragment
page.add(line(length=40mm,angle=30deg,line_width=1mm,
              start_cap="round",end_head=head(size=(5mm,4mm))),offset=(10mm,20mm))
page.add(line(length=0mm,angle=30deg,end_head=head(size=(5mm,4mm))),anchor=self.path.end,offset=(60mm,20mm))
```

Choose either dx/dy or length/angle. Length is nonnegative; nonzero length defaults to zero degrees, while zero length requires an explicit angle. Zero degrees points right and 90 degrees down. Angles accept deg/rad or unitless degrees.

line, polyline, open path and arc share start_head/end_head and start_cap/end_cap. Caps are butt/round/square and inherit line_cap for line/polyline/arc, or border_cap for path; internal dash caps retain that base setting. Head shapes are triangle/open/stealth/dot/diamond/bar. size gives longitudinal and transverse dimensions; dot is an ellipse and bar a rectangle. Triangular, open and stealth heads use their tip as the endpoint; other shapes use their center. Set fill, border_color, border_width and opacity independently.

Default head length is max(4×stroke width,1.5mm), and width is max(0.9×head length,stroke width). Closed heads inherit the line color without an outline; open heads inherit outline color and width, with no fill. Short and zero-length lines retain full head size; ink.bounds includes the actual region. Zero length has no shaft; without heads, round/square caps may draw a dot or square.

A zero-length line uses its head or cap geometry for its layout frame, independently of opacity. A headless butt cap reserves a stroke-width layout frame without producing ink. Start and end remain coincident, with zero arc length. Use `anchor=self.path.end` to align that point to the target and keep it fixed when changing head size.

The logical path retains its full centerline: pointed tips coincide with start/end, and the stroke enters the head interior. An endpoint envelope clips exposed stroke near each tip after constructing the complete stroke; the shaft is not shortened to its first centerline intersection. Dot, diamond and bar heads remain centered on the endpoint. Overlap uses the head paint, with equal paints unioned to prevent dark translucent seams. Closed hollow heads keep an empty interior; open V heads retain the interior shaft. Curve heads use one-sided endpoint tangents and diagnose undefined direction. Each open subpath receives the endpoint style; decorated paths containing closed subpaths are rejected.
