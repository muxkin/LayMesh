# Shapes and drawing

Basic shapes, paths, fills, dashes, compound outlines, and visible-outline fusion.

Open an example to edit it in the browser. To reproduce it locally, keep the source and its relative assets together and run `laymesh render SOURCE -o figure.pdf`.

## Basic shapes

<a id="rect"></a>

### Rounded rectangle

Set corner radius, fill, and stroke independently on a rectangle.

![Rounded rectangle](../../site/media/gallery-shapes-rect-960.webp)

[Source](../../examples/gallery/shapes/rect.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-rect.html)

<a id="ellipse"></a>

### Ellipse

Use different width and height to show the fill, stroke, and bounding box.

![Ellipse](../../site/media/gallery-shapes-ellipse-960.webp)

[Source](../../examples/gallery/shapes/ellipse.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-ellipse.html)

<a id="line-arrow"></a>

### Line and arrow

Draw a straight line and a diagonal arrow in the same coordinate system.

![Line and arrow](../../site/media/gallery-shapes-line-arrow-960.webp)

[Source](../../examples/gallery/shapes/line-arrow.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-line-arrow.html)

## Preset shapes

<a id="polygon-polyline"></a>

### Polygon and polyline

A polygon closes automatically; a polyline follows only the supplied points.

![Polygon and polyline](../../site/media/gallery-shapes-polygon-polyline-960.webp)

[Source](../../examples/gallery/shapes/polygon-polyline.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-polygon-polyline.html)

<a id="arc-sector"></a>

### Arc and sector

Compare an open arc with a closed sector at the same radius.

![Arc and sector](../../site/media/gallery-shapes-arc-sector-960.webp)

[Source](../../examples/gallery/shapes/arc-sector.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-arc-sector.html)

<a id="star-ring"></a>

### Star and ring

Inner and outer radii shape the star; the ring keeps its central hole transparent.

![Star and ring](../../site/media/gallery-shapes-star-ring-960.webp)

[Source](../../examples/gallery/shapes/star-ring.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-star-ring.html)

## Paths and fills

<a id="path-commands"></a>

### Path commands

Join straight, quadratic, cubic, and elliptical-arc segments into one path.

![Path commands](../../site/media/gallery-shapes-path-commands-960.webp)

[Source](../../examples/gallery/shapes/path-commands.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-path-commands.html)

<a id="evenodd-hole"></a>

### Even-odd hole

Outer and inner subpaths use even-odd fill to leave a transparent hole.

![Even-odd hole](../../site/media/gallery-shapes-evenodd-hole-960.webp)

[Source](../../examples/gallery/shapes/evenodd-hole.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-evenodd-hole.html)

<a id="linear-gradient"></a>

### Linear gradient

Fill a rectangle diagonally with multiple color stops.

![Linear gradient](../../site/media/gallery-shapes-linear-gradient-960.webp)

[Source](../../examples/gallery/shapes/linear-gradient.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-linear-gradient.html)

<a id="radial-gradient"></a>

### Radial gradient

Control the transition inside an ellipse with a center and radius.

![Radial gradient](../../site/media/gallery-shapes-radial-gradient-960.webp)

[Source](../../examples/gallery/shapes/radial-gradient.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-radial-gradient.html)

## Strokes and composition

<a id="dashes"></a>

### Custom dashes

Compare one and multiple dash-gap length pairs on two lines.

![Custom dashes](../../site/media/gallery-shapes-dashes-960.webp)

[Source](../../examples/gallery/shapes/dashes.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-dashes.html)

<a id="outlines"></a>

### Reusable outlines

Create single, double, and triple outlines from the same color and line width.

![Reusable outlines](../../site/media/gallery-shapes-outlines-960.webp)

[Source](../../examples/gallery/shapes/outlines.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-outlines.html)

<a id="fuse"></a>

### Visible-outline fusion

Join the visible outlines of a rectangle and line into a new vector path.

![Visible-outline fusion](../../site/media/gallery-shapes-fuse-960.webp)

[Source](../../examples/gallery/shapes/fuse.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-fuse.html)

<a id="fuse-angled"></a>

### Angled line on a straight edge

Join lines sloping up and down to rectangle edges and inspect both continuous fillets.

![Angled line on a straight edge](../../site/media/gallery-shapes-fuse-angled-960.webp)

[Source](../../examples/gallery/shapes/fuse-angled.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-fuse-angled.html)

<a id="fuse-curved"></a>

### Angled line on a curved edge

Join lines to an ellipse and a free Bézier curve, inspecting the curved seams.

![Angled line on a curved edge](../../site/media/gallery-shapes-fuse-curved-960.webp)

[Source](../../examples/gallery/shapes/fuse-curved.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-fuse-curved.html)

<a id="fuse-outline-edge"></a>

### Line joined to a hollow edge

Join a diagonal line at the midpoint of a hollow rectangle's right edge while preserving its hole.

![Line joined to a hollow edge](../../site/media/gallery-shapes-fuse-outline-edge-960.webp)

[Source](../../examples/gallery/shapes/fuse-outline-edge.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-fuse-outline-edge.html)

<a id="fuse-outline-corner"></a>

### Line joined to a hollow corner

Join a diagonal line at a hollow rectangle's upper-right corner and preserve both contours.

![Line joined to a hollow corner](../../site/media/gallery-shapes-fuse-outline-corner-960.webp)

[Source](../../examples/gallery/shapes/fuse-outline-corner.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-fuse-outline-corner.html)

## Lines and endpoints

<a id="line-endpoints"></a>

### Line endpoints and standalone heads

Six head shapes, zero-length heads, translucent junctions and curve direction.

![Line endpoints and standalone heads](../../site/media/gallery-shapes-line-endpoints-960.webp)

[Source](../../examples/gallery/shapes/line-endpoints.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-line-endpoints.html)

## Fills and colors

<a id="colors-alpha"></a>

### Color spaces and alpha

HEX, RGB, HSV and OKLCH share alpha and export rules.

![Color spaces and alpha](../../site/media/gallery-shapes-colors-alpha-960.webp)

[Source](../../examples/gallery/shapes/colors-alpha.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-colors-alpha.html)

## Filled arrows

<a id="arrows"></a>

### Shape arrow templates

Straight, arc, bent, U-turn, chevron and variable-width custom-path arrows share one closed outline and shape styling.

![Shape arrow templates](../../site/media/gallery-shapes-arrows-960.webp)

[Source](../../examples/gallery/shapes/arrows.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-arrows.html)

<a id="arrow-connections"></a>

### Arrows between anchors

Reusable shape arrows connect anchors with signed sweeps or radii and expose their logical centerline.

![Arrows between anchors](../../site/media/gallery-shapes-arrow-connections-960.webp)

[Source](../../examples/gallery/shapes/arrow-connections.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-arrow-connections.html)

<a id="arrow-effects"></a>

### Arrow fills and effects

Unified arrow outlines support gradients, white borders, transparency, shadows and glow.

![Arrow fills and effects](../../site/media/gallery-shapes-arrow-effects-960.webp)

[Source](../../examples/gallery/shapes/arrow-effects.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-shapes-arrow-effects.html)

[Gallery index](README.en.md)
