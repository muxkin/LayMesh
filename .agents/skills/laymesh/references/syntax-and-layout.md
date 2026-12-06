# Language and placement

A constructor creates material that can be reused. An `add` call positions it and returns the instance whose anchors can guide subsequent placements. The [reaction scheme](../examples/schematic.lay) builds two reusable groups, places them, then connects their facing sides. Assign a standalone constructor result to a variable or pass it directly to the container. A bare constructor expression can raise `E_STATEMENT`.

An explicit canvas defaults to 96 layout DPI. The shorthand that starts with a top-level placement creates a transparent 160 × 90 mm canvas at 300 layout DPI. Specify the layout DPI when the source uses pixel lengths and the conversion matters. Geometry defaults to mm and type sizes and line widths default to pt. Using explicit physical units makes the intended scale clear.

## Position and orientation

Choose the anchor on the new object and the target on an already placed instance in the same container. Rotation uses the instance center. The tangent angle on a path anchor can orient a label along the path. Use `python scripts/lookup_api.py add` for accepted placement options.

Use `bounds` for the layout box, `path` for the logical outline, and `ink` for rendered extent. A rotated box corner can lie outside the shape's actual outline. Query the path when a connector must touch the contour. Offsets in a path anchor's target frame follow its tangent and normal.

## Reuse

A function can return a group after adding its children, as in the [reaction scheme](../examples/schematic.lay). A group's bounds are derived from its children. Place the finished material as many times as the layout needs. Finish adding children or plot layers before the first placement.

Imports, table paths and image paths resolve relative to the source that declares them. Keep a module alongside its local assets when moving a figure. Functions and loops use braces. List append and dictionary update return values which can be reassigned.
