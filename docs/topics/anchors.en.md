# Placement, geometric anchors and path locations

Placement states which source point meets which target point and how much offset to add. Nine-point defaults belong to layout bounds. Rounded-rectangle and ellipse box corners often lie off the outline; use path or ink.boundary queries and explicitly index candidates.

<!-- example:examples/manual/path-at.lay -->

```lay
# Minimal complete example: path.at
page=canvas(size=(100mm,75mm),background="#ffffff")
curve=page.add(path(commands=[move_to(0mm,0mm),cubic_to(0mm,0mm,0mm,35mm,50mm,35mm),cubic_to(65mm,35mm,70mm,0mm,75mm,0mm),line_to(82mm,12mm)],border_color="#0072b2",border_width=0.7mm),offset=(8mm,15mm))
route=curve.path.subpaths[0]
dot=ellipse(size=(2mm,2mm),fill="#e36b70")
point=route.at(fraction=0.5)
page.add(dot,anchor=center,target=point)
```

![path-at.lay preview](../../site/media/manual-path-at-960.webp)

Source · [path-at.lay](../../examples/manual/path-at.lay)

<!-- /example -->

Target a curve’s arc-length midpoint with text and use its tangent_angle for rotation. offset_space=target applies tangent/normal offsets; choose incoming or outgoing at a corner first. Connect physical coordinates, data points or anchors with start/end in add. start_offset/end_offset adjust each endpoint, while offset translates the whole instance. Each endpoint frame may be container or target.

<!-- example:examples/gallery/positioning/anchors.lay -->

```lay
# Gallery: positioning / anchors
page = canvas(name="Nine anchors", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Nine anchors", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
panel = rect(size=(72 mm, 45 mm), fill="#e6f2f3", border_color="#087f8c", border_width=0.5 mm)
placed = page.add(panel, target=page.top_left, offset=(24 mm, 26 mm))
dot = ellipse(size=(4 mm, 4 mm), fill="#df6e70")
page.add(dot, anchor=center, target=placed.top_left)
page.add(dot, anchor=center, target=placed.top_center)
page.add(dot, anchor=center, target=placed.top_right)
page.add(dot, anchor=center, target=placed.middle_left)
page.add(dot, anchor=center, target=placed.center)
page.add(dot, anchor=center, target=placed.middle_right)
page.add(dot, anchor=center, target=placed.bottom_left)
page.add(dot, anchor=center, target=placed.bottom_center)
page.add(dot, anchor=center, target=placed.bottom_right)
# END DEMO
```

![anchors.lay preview](../../site/media/gallery-positioning-anchors-960.webp)

Source · [anchors.lay](../../examples/gallery/positioning/anchors.lay)

<!-- /example -->

A candidate collection cannot be passed directly to target. Indexing an empty collection errors; continuous overlap and infinitely many nearest points are not arbitrarily sampled. self binds only in anchor, and unplaced material cannot serve as a target. Connections require line or filled-arrow material and both endpoints, exclusive with explicit anchor/target/rotation/size. Endpoints belong to the same container; overall offset_space accepts container only.

## Two-endpoint connections

Define reusable styling with `line()` or `arrow()` and choose endpoints in `add`. Connecting `arrow.arc()` also requires a sweep angle or signed radius. Mix physical coordinate pairs, instance anchors, `chart.data(...)` and explicitly indexed geometry-query anchors in the current container.

<!-- example:examples/gallery/positioning/line-connections.lay -->

```lay
# Reusable line styles, box anchors, physical points and data anchors.
page=canvas(size=(150mm,110mm),background="#ffffff",font_family="serif",font_size=9pt)
pointer=line(line_color="#d55e00",line_width=0.55pt,end_head=head(shape=open,size=(1.5mm,1.1mm)))

# Each placement chooses its own geometry without changing the material.
a=page.add(rect(size=(30mm,12mm),fill="#e6f0ef",border_color="#087f8c",border_width=0.6pt),offset=(12mm,9mm))
b=page.add(rect(size=(30mm,12mm),fill="#e6f0ef",border_color="#087f8c",border_width=0.6pt),offset=(108mm,9mm))
page.add(text("Source"),anchor=center,target=a.center)
page.add(text("Destination"),anchor=center,target=b.center)
page.add(pointer,start=a.middle_right,end=b.middle_left,start_offset=(2mm,0mm),end_offset=(-2mm,0mm))

# Data mapping is resolved before the physical endpoint offset.
p=plot(size=(135mm,73mm),plot_area=box(offset=(18mm,6mm),size=(100mm,48mm)),
 x=axis(range=(2,6),label="Pair separation (Å)"),
 y=axis(range=(-1.3,0.3),label="Energy (eV)"))
p.hline(y=0,color="#777777",line_dash=[1pt,2pt],line_width=0.6pt)
p.scatter(x=[2.8,4.95,5.15],y=[0.174,0.073,-1.096],color="#c94c4c",marker=circle,marker_size=4.8pt)
chart=page.add(p,offset=(7mm,32mm))
peak=page.add(text("Shortest: +0.174",color="#d55e00"),offset=(54mm,34mm))
page.add(pointer,start=peak.bottom_left,end=chart.data(x=2.8,y=0.174),end_offset=(0mm,-1mm))
axial=page.add(text("Axial: -1.096",color="#d55e00"),offset=(38mm,67mm))
page.add(pointer,start=axial.bottom_left,end=chart.data(x=5.15,y=-1.096),end_offset=(-1mm,0mm))
page.add(pointer,start=(130mm,55mm),end=chart.data(x=4.95,y=0.073),line_color="#087f8c")
```

![line-connections.lay preview](../../site/media/gallery-positioning-line-connections-960.webp)

Source · [line-connections.lay](../../examples/gallery/positioning/line-connections.lay)

<!-- /example -->

`start_offset/end_offset` default to `(0,0)`; unitless values use the canvas unit. `start_offset_space/end_offset_space` default to `"container"`. Select `"target"` for the corresponding path anchor's tangent and left normal; corners require `with_side(...)`. Data and ordinary layout anchors have no path direction.

The overall `offset` translates both endpoints last. Connections only accept `"container"` as their overall `offset_space`. Each final endpoint is its resolved position plus its endpoint offset plus the overall offset. Offsets are physical distances, not data increments. Connections built inside a group follow its scaling and rotation; group replay resolves anchor references again.

Both endpoints are required, exclusive with explicit `anchor/target/rotation/size`. Existing `dx/dy` and `length/angle` line material remains reusable: endpoints override geometry for this placement only. Without endpoints, retain the material geometry and ordinary single-point placement. The resulting `.path.start/end` and `.start/end` remain available for subsequent annotations. Coincident final endpoints error; continue to use `line(length=0,angle=...)` for standalone zero-length heads.

Constructing `line()` requires no geometry. Placing `page.add(line())` without endpoints or geometry reports an error at `add`. Foreign-container anchors, unplaced material, `self` and unindexed candidate collections cannot be connection endpoints.

## Three geometry views

| View | Meaning | Use |
| --- | --- | --- |
| `bounds` | Existing axis-aligned layout box, excluding stroke | Layout, alignment and spacing |
| `path` | Closed shape outline or logical line centerline | Connections, curve annotations and nodes |
| `ink` | Fill and stroke region, including caps, dashes and arrowheads | Drawing-edge placement and occupied bounds |

The nine shortcuts such as `placed.top_left` retain their meaning and equal `placed.bounds.top_left`. `path.bounds` and `ink.bounds` tightly enclose their respective geometry. **Box corners need not lie on the shape.** Select a box corner and a rounded rectangle or ellipse boundary separately:

```lay fragment
page.add(dot, anchor=center, target=placed.bounds.top_left)
page.add(dot, anchor=center,
         target=placed.path.nearest(to=placed.bounds.top_left)[0])
page.add(dot, anchor=center,
         target=placed.ink.boundary.nearest(to=placed.bounds.top_left)[0])
```

A line with arrowheads keeps its complete logical centerline in `path`, including the portion under its head. A filled arrow uses `path` for its closed outline and `centerline` for its logical route; `.centerline.length` returns arc length. See [shape arrows](arrows.en.md). A line's `path.bounds` may have zero height; `ink.bounds` includes width, caps and the head. These views cover native vector geometry. Images and text retain `bounds`; no pixel or glyph outlines are extracted.

## Nodes, segments and points along a route

```lay fragment
route = curve.path.subpaths[0]
route.start
route.end
route.nodes[2]
route.segments[1].controls[0]  # May lie off the curve; has no path direction
route.at(fraction=0.5)         # Half the subpath's arc length
route.at(distance=10 mm)      # Arc length from the start
route.segments[1].at(t=0.5)   # Original curve parameter, not arc-length fraction
route.between(route.nodes[1], route.nodes[3]).at(fraction=0.5)
```

Nodes and segment indices follow original geometry rather than rendering subdivisions. One `arc_to` remains one logical segment. Continuous traversal across multiple subpaths requires selecting `subpaths[i]` first. Closed paths preserve their start and traversal direction; `start` and `end` can coincide. Crossing the closed seam requires `between(..., wrap=true)`. Interval endpoints must belong to the same instance, geometric path and subpath; coincident instances cannot exchange endpoints.

The default measurement space is the current container: nonuniform resizing changes lengths, nearest points and extrema. `route.in_space("local")` measures original local geometry; `in_space("parent")` restores container measurements. Results always become anchors in the current container. Bounds shortcuts use the rectangle in the selected measurement space.

## Searches always return collections

```lay fragment
route.nearest(to=another.bounds.center)[0]
route.extrema(axis="y")[0]
route.inflections()[0]
route.corners()[0]
route.intersections(ray(origin=another.bounds.center, direction=(1, 0)))[0]
```

Explicit indexing is required before passing a collection to `target`, even for one candidate. No matches produce an empty collection; invalid indices report `E_INDEX`. Check `len(candidates)` or iterate with `for point in candidates`. Candidates sort by subpath, original segment and parameter. Shared joining nodes are deduplicated; distinct path positions at a self-intersection remain distinct. Continuous overlap and infinitely many globally nearest points report `E_GEOMETRY` rather than inventing a finite sample.

`extrema` finds local coordinate extrema in the selected space, excluding ordinary endpoints and constant intervals. `inflections` finds smooth signed-curvature changes; `corners` finds nonsmooth joining nodes. Rays select their forward half only. Their nonzero direction is interpreted in the path's selected measurement space.

## Source selectors, direction and offsets

```lay fragment
point = placed.path.at(fraction=0.5)
page.add(curve, anchor=self.path.start, target=point,
         offset=(2 mm, 3 mm), offset_space="target",
         rotation=point.tangent_angle)
```

`self` is a symbolic source root, bound only in `anchor` after sizing and transforms. Source selectors cannot depend on another instance. Existing nine-point names and `anchor="start"/"end"` preserve their transform semantics.

Path anchors expose `tangent`, `normal` (two dimensionless components), and `tangent_angle`. The positive normal is the left side along traversal: a rightward tangent has an upward normal in page coordinates. Ambiguous corner or cusp directions require `point.with_side("incoming")` or `with_side("outgoing")`; unspecified direction queries report `E_ANCHOR_DIRECTION`. `start/end` use outgoing/incoming direction respectively. Position alone requires no direction.

| Parameter | Meaning | Default |
| --- | --- | --- |
| `anchor` | Layout anchor name or `self` geometry selector | `top_left` |
| `target` | Placed-instance anchor in the same container | Container top left |
| `offset` | Two physical-length components | `(0 mm, 0 mm)` |
| `offset_space` | `container`: container axes; `target`: target tangent and left normal | `container` |
| `rotation` | Rotation about the instance center, including `point.tangent_angle` | `0deg` |

## Chart components

```lay fragment
chart.plot_area.bounds.top_left
chart.axes["x"].bounds.bottom_center   # Complete spine, ticks and title component
chart.axes["x"].spine.path.at(fraction=0.5)
chart.axes["x"].label.bounds.center
chart.axes["x"].min                    # Numeric domain minimum
chart.axes["x"].max                    # Numeric domain maximum
chart.data(x=2, y=1.8)
```

Axis shortcuts select the complete component layout box; select `spine` for the axis line alone. Horizontal, vertical and top/bottom/left/right axes share this model. `min/max` name numerical domain endpoints and preserve their meaning on reversed axes. A broken spine has multiple subpaths, so select one before continuous traversal. Existing `plot_*` and `axis(name="x",anchor="center")` syntax preserves its transform semantics.

References retain instance identity, component and selection conditions. Group replay and chart reflow recompute paths, components, data anchors and directly read measurements such as `tangent_angle`.

[Complete interface](interface-reference.en.md) · [Units and sizes](units.en.md) · [Transforms](#transforms) · [Groups](groups.en.md)

<a id="geometry-model"></a>

## Geometry views and measurement spaces

The reference lists every view member and method. Original identity and measurement rules are described above; select `.subpaths[i]` before continuously traversing a compound path.

The example below reads the instance, layout box, original path and painted region separately. The same nine-point interface also works on plot areas, complete axes, labels, ticks and exponent labels. Red dots mark layout frames, blue dots mark the painted boundary, and yellow dots mark control points and axis labels. Select controls with `.segments[i].controls[j]`; they provide positions and usually lie off the curve.

<!-- example:examples/manual/geometry-members.lay collapse -->

<details><summary>Full source (70 lines)</summary>

```lay
# Views retain their own meaning even though they share the nine-point API.
page=canvas(size=(145mm,120mm),background="#ffffff")
function mark_frame(view,color) {
    for location in [view.top_left,view.top_center,view.top_right,
                     view.middle_left,view.center,view.middle_right,
                     view.bottom_left,view.bottom_center,view.bottom_right] {
        page.add(ellipse(size=(1.5mm,1.5mm),fill=color),anchor=center,target=location)
    }
}
curve=page.add(path(commands=[move_to(0mm,20mm),
    cubic_to(15mm,-5mm,40mm,40mm,60mm,20mm)],
    border_color="#0072b2",border_width=1mm),offset=(15mm,12mm))
marked=mark_frame(curve,"#df6e70")
layout=curve.bounds
marked=mark_frame(layout,"#df6e70")
page.add(rect(size=(layout.width,layout.height),border_color="#df6e70",
              border_width=0.15mm),target=layout.top_left)
marked=mark_frame(curve.path,"#009e88")
marked=mark_frame(curve.path.bounds,"#009e88")
painted=curve.ink
marked=mark_frame(painted.bounds,"#287dc3")
boundary=painted.boundary
page.add(ellipse(size=(2mm,2mm),fill="#287dc3"),anchor=center,
         target=boundary.nearest(to=layout.top_left)[0])

# List indices refer to original subpaths, segments, nodes and controls.
route=curve.path.subpaths[0]
same_route=route.path
segment=route.segments[0]
node=route.nodes[1]
control=segment.controls[0]
all_controls=segment.controls
for location in [route.start,route.end,node,control,all_controls[1]] {
    page.add(ellipse(size=(2mm,2mm),fill="#e69f00"),anchor=center,target=location)
}
point=segment.at(t=0.5)
coordinate=(point.x,point.y)
page.add(text("t = 0.5",font_size=6pt),offset=(coordinate[0]+2mm,coordinate[1]-4mm))
direction=point.tangent
left_normal=point.normal
page.add(line(length=7mm,line_color="#009e88"),anchor=self.path.start,
         target=point,rotation=point.tangent_angle)
page.add(ellipse(size=(2mm,2mm),fill="#009e88"),anchor=center,
         target=point,offset=(left_normal[0]*5mm,left_normal[1]*5mm))
page.add(ellipse(size=(2mm,2mm),fill="#009e88"),anchor=center,
         target=point,offset=(direction[0]*5mm,direction[1]*5mm))
box_point=layout.top_left
page.add(text("Bounds / path / ink",font_size=9pt),
         offset=(box_point.x,box_point.y-5mm))

# Plot areas, complete axes, labels, ticks and exponent labels are components.
p=plot(size=(105mm,50mm),x=axis(range=(0,4000),notation=offset,
       exponent=3,label="Time"),y=axis(range=(0,5),label="Signal"))
p.line(x=[0,1000,2000,3000,4000],y=[1,2,4,3,4])
chart=page.add(p,offset=(15mm,65mm))
area=chart.plot_area
marked=mark_frame(area,"#df6e70")
marked=mark_frame(area.bounds,"#df6e70")
axes=chart.axes
horizontal=axes["x"]
marked=mark_frame(horizontal,"#009e88")
marked=mark_frame(horizontal.bounds,"#009e88")
marked=mark_frame(horizontal.label,"#e69f00")
marked=mark_frame(horizontal.exponent,"#e69f00")
tick=horizontal.ticks[0]
marked=mark_frame(tick,"#e69f00")
for location in [horizontal.min,horizontal.max,
                 horizontal.spine.path.at(fraction=0.5)] {
    page.add(ellipse(size=(2mm,2mm),fill="#287dc3"),anchor=center,target=location)
}
```

</details>

![geometry-members.lay preview](../../site/media/manual-geometry-members-960.webp)

Source · [geometry-members.lay](../../examples/manual/geometry-members.lay)

<!-- /example -->

`point.x` and `point.y` return physical coordinates in the current container. `point.tangent` and `point.normal` return two dimensionless components, accessible with `[0]` and `[1]`. Multiply by a physical length to compute an offset; the positive normal follows the left side of traversal. `target=point` retains the anchor reference; numeric pairs can be used for `offset`. See the [composition source](../../examples/manual/geometry-composition.lay) for dependent placement.

[Geometry view types](interface-reference.en.md#geometry-view-types)

<a id="transforms"></a>

## Transforms and drawing order

<!-- example:examples/gallery/positioning/rotation.lay static -->

```lay
# Gallery: positioning / rotation
page = canvas(name="Rotated instance", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Rotated instance", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
tile = rect(size=(47 mm, 24 mm), fill="#e4b65f", border_color="#965f32", border_width=0.6 mm)
page.add(tile, anchor=center, target=page.center, rotation=27 deg)
marker = ellipse(size=(3 mm, 3 mm), fill="#203864")
page.add(marker, anchor=center, target=page.center)
# END DEMO
```

![rotation.lay preview](../../site/media/gallery-positioning-rotation-960.webp)

Source · [rotation.lay](../../examples/gallery/positioning/rotation.lay)

<!-- /example -->

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `rotation` | Rotation angle | 0 |
| `opacity` | Opacity | 1 |

### Common usage

The canvas and layout use physical dimensions: `mm`, `cm`, `in/inch`, `pt`, or `px`. Layout `px` is converted using `canvas(layout_dpi=96)` by default. Export `--dpi` changes raster pixel dimensions. For example, 160 × 100 mm at 300 DPI gives about 1890 × 1181 px, with the same SVG/PDF page geometry.

On placement, `anchor` belongs to the new instance, `target` belongs to the canvas, current group, or an earlier instance, and `offset` shifts the alignment point:

The nine anchors are `top_left`, `top_center`, `top_right`, `middle_left`, `center`, `middle_right`, `bottom_left`, `bottom_center`, and `bottom_right`. Relative targets must already exist in the same coordinate space. Later `add` calls paint over earlier ones. Each placement may set `rotation` and `opacity`; image placements can also override `size`, `fit`, and `crop` independently.

### Limits and related topics

[Units and dimensions](units.en.md) · [Placement and anchors](anchors.en.md) · [Groups and reuse](groups.en.md)
