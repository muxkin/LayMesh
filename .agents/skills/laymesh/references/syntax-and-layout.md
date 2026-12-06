# Language and placement

A constructor creates reusable material. An `add` call positions it and returns a placed instance whose anchors guide subsequent placements. The [reaction scheme](../examples/schematic.lay) builds two reusable `group()` materials, places them, and connects their facing sides. Assign standalone constructor results to a variable or pass them directly to `add` / `page.add`; bare expressions raise `E_STATEMENT`.

An explicit `canvas(...)` defaults to `layout_dpi=96`. Starting directly with a top-level `add(...)` creates a transparent 160 × 90 mm canvas at `layout_dpi=300`. Set `layout_dpi` explicitly whenever the source uses `px` lengths. Geometry defaults to `mm`, while typography and stroke widths default to `pt`.

## Position, anchors and orientation

Place new instances by pairing `anchor` on the new object (default `top_left`) with `target` on the container or an earlier placed instance in the same container (9 standard anchors: `top_left`, `top_center`, `top_right`, `middle_left`, `center`, `middle_right`, `bottom_left`, `bottom_center`, `bottom_right`). `rotation` rotates clockwise about the instance center; a path anchor's tangent angle can orient labels along curves. Query `python scripts/lookup_api.py add` for all placement options.

Use `bounds` for the layout box, `path` for the logical outline, and `ink` for rendered extent. A rotated box corner can lie outside the shape's contour; query `path` when connectors must meet the actual outline. Offsets in a path anchor's `target` frame follow its tangent and left normal.

## Reuse, control flow and modules

Write helper functions so they build and return a reusable `group()`, `plot()`, or `text()` material—then place the result with `page.add(helper(...), ...)`. A `group()` takes no `size` parameter; its bounds come from its children. Finish adding all children or plot layers before the first placement (`E_GROUP` / `E_PLOT`).

Control flow uses braces (`function f(x) { return x }`, `for i, v in enumerate(xs) { ... }`, `if cond { ... } else { ... }`). Built-ins include `range`, `len`, `enumerate`, `zip`, `dict`, `append`. `append(xs, item)` and `d.update({...})` are immutable and return new collections—always reassign the result.

Inside normal strings `"..."`, `$...$` renders inline LaTeX math and preserves single backslashes directly (write `"Phase $\alpha$"`, `"$\Delta E$ (eV)"`, never double-escaped `\\alpha`); raw strings `r"..."` disable `$...$` parsing and are only for literal `$` text or `formula(source=r"...")`.

Modules declare exports with `export` and prefer Python-style `from "..." import ...` (single-line or parenthesized multi-line; JS-style `import { ... } from "..."` also remains supported for compatibility):

```lay fragment
# panel.lay
export function tag(label) { return text(label, font_weight=700) }
export gap = 4 mm

# figure.lay
from "./panel.lay" import tag as panel_tag
from "./panel.lay" import (
  tag,
  gap as spacing,
)
```

Imports, `table`, `array`, `image`, and font paths resolve relative to the `.lay` file that declares them.
