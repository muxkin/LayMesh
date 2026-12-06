# Positioning and layers

Build relationships with placement anchors; rotation, opacity, and add order then determine the final drawing.

Open an example to edit it in the browser. To reproduce it locally, keep the source and its relative assets together and run `laymesh render SOURCE -o figure.pdf`.

## Anchors and dependencies

<a id="anchors"></a>

### Nine-point anchors

Put a dot at each of a rectangle's nine anchors to show their actual positions.

![Nine-point anchors](../../site/media/gallery-positioning-anchors-960.webp)

[Source](../../examples/gallery/positioning/anchors.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-anchors.html)

<a id="relative"></a>

### Relative placement chain

Anchor each later block to an earlier placement so the chain follows changes.

![Relative placement chain](../../site/media/gallery-positioning-relative-960.webp)

[Source](../../examples/gallery/positioning/relative.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-relative.html)

<a id="dependent-size"></a>

### Size-dependent placement

Override the first placement's width and let a later object follow the new anchor position.

![Size-dependent placement](../../site/media/gallery-positioning-dependent-size-960.webp)

[Source](../../examples/gallery/positioning/dependent-size.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-dependent-size.html)

## Placement transforms

<a id="rotation"></a>

### Rotation

Rotate a rectangle around its center; a marker shows the rotation origin.

![Rotation](../../site/media/gallery-positioning-rotation-960.webp)

[Source](../../examples/gallery/positioning/rotation.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-rotation.html)

<a id="opacity"></a>

### Opacity

Overlap two rectangles; the foreground placement's opacity applies only to that placement.

![Opacity](../../site/media/gallery-positioning-opacity-960.webp)

[Source](../../examples/gallery/positioning/opacity.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-opacity.html)

<a id="drawing-order"></a>

### Drawing order

Later add calls paint on top, as visible where opaque blocks overlap.

![Drawing order](../../site/media/gallery-positioning-drawing-order-960.webp)

[Source](../../examples/gallery/positioning/drawing-order.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-drawing-order.html)

## Geometry queries

<a id="geometry-anchors"></a>

### Bounds, path and ink

Select layout-box corners, geometric paths and ink boundaries on rounded rectangles, ellipses and thick arrows.

![Bounds, path and ink](../../site/media/gallery-positioning-geometry-anchors-960.webp)

[Source](../../examples/gallery/positioning/geometry-anchors.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-geometry-anchors.html)

<a id="path-locations"></a>

### Path locations

Source nodes and controls, arc-length versus parameter points, intervals and tangent-frame offsets.

![Path locations](../../site/media/gallery-positioning-path-locations-960.webp)

[Source](../../examples/gallery/positioning/path-locations.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-path-locations.html)

<a id="chart-parts"></a>

### Chart components

Domain endpoints on a reversed axis, vertical spines, label bounds and data-coordinate anchors.

![Chart components](../../site/media/gallery-positioning-chart-parts-960.webp)

[Source](../../examples/gallery/positioning/chart-parts.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-chart-parts.html)

## Connections and annotations

<a id="line-connections"></a>

### Two-endpoint connections

Reuse line styles to connect physical positions, instance anchors and chart data points, with independent endpoint offsets.

![Two-endpoint connections](../../site/media/gallery-positioning-line-connections-960.webp)

[Source](../../examples/gallery/positioning/line-connections.lay) · [Open in editor](https://muxkin.github.io/LayMesh/en/examples/gallery-positioning-line-connections.html)

[Gallery index](README.en.md)
