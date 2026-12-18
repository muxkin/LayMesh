# Language and placement

A constructor creates reusable material. An `add` call positions it and returns a placed instance whose anchors guide subsequent placements. The [reaction scheme](../examples/schematic.lay) builds two reusable `group()` materials, places them, and connects their facing sides. Assign standalone constructor results to a variable or pass them directly to `add` / `page.add`; bare expressions raise `E_STATEMENT`.

An explicit `canvas(...)` and top-level shorthand `add(...)` (which creates a transparent 160 × 90 mm canvas) both default to `layout_dpi=96`. Set `layout_dpi` explicitly whenever the source uses `px` lengths at a custom density. Geometry defaults to `mm`, while typography and stroke widths default to `pt`. Canvas, group, and placed instances expose `.width`, `.height`, and `.size` (`(width, height)`).

## Position, anchors and orientation

Place new instances by pairing `anchor` on the new object (default `top_left`) with `target` on the container or an earlier placed instance in the same container (9 standard anchors: `top_left`, `top_center`, `top_right`, `middle_left`, `center`, `middle_right`, `bottom_left`, `bottom_center`, `bottom_right`). `rotation` rotates clockwise about the instance center; a path anchor's tangent angle can orient labels along curves. Query `python scripts/lookup_api.py add` for all placement options.

Use `bounds` for the layout box, `path` for the logical outline, and `ink` for rendered extent. A rotated box corner can lie outside the shape's contour; query `path` when connectors must meet the actual outline. Offsets in a path anchor's `target` frame follow its tangent and left normal.

## Reuse, control flow and modules

Write helper functions so they build and return a reusable `group()`, `plot()`, or `text()` material—then place the result with `page.add(helper(...), ...)`. A `group()` takes no `size` parameter; its bounds come from its children. Finish adding all children or plot layers before the first placement (`E_GROUP` / `E_PLOT`).

For repeating paragraphs, expose the dimensions that vary and derive dependent values inside the helper. Defaults resolve in the defining scope, so a later parameter default cannot depend on an earlier argument. Use LCSS classes for shared styling. Dictionary spread works inside dictionaries. Pass named options explicitly in calls.

```lay
function paragraph(body, width=92mm, sz=15pt) {
    return text(body, size=(width, auto), font_size=sz, line_height=sz * 1.4)
}
page = canvas(size=(120mm, 60mm))
page.add(paragraph("Review the source evidence."), offset=(10mm, 10mm))
```

Control flow uses braces (`function f(x) { return x }`, `for i, v in enumerate(xs) { ... }`, `if cond { ... } else { ... }`). Tuple unpacking works in bindings (`w, h = p.size`), loops, and comprehensions. Lists and dicts follow pure value semantics: methods (`xs.append(item)`, `xs.set(i, v)`, `d.set(k, v)`, `d.update({...})`), `+` / `*` and `+=` / `-=` / `*=` / `/=`, spread (`[0, ...xs]`, `{...base, "k": v}`), negative indexing and slices (`xs[-1]`, `xs[1:4:2]`, `s[:-1]`), comprehensions (`[f(x) for x in xs if cond]`, `{k: v for k, v in pairs}`), and local copy-on-write subscript rebinding (`d["a"]["x"] = 1`, `xs[0] += 5`, which rebinds the local root variable without mutating shared aliases); `in` / `not in` works on lists, dicts, tables, and strings. Functions isolate writes to their own local frame and never overwrite outer module variables.

Inside normal strings `"..."`, `$...$` renders inline LaTeX math and preserves single backslashes directly (write `"Phase $\alpha$"`, `"$\Delta E$ (eV)"`, never double-escaped `\\alpha`); raw strings `r"..."` disable `$...$` parsing and are only for literal `$` text or `formula(source=r"...")`.

Modules declare exports with `export` and use either `from "..." import ...` (single-line or parenthesized multi-line) or namespace `import "..." as alias` (including built-in `@laymesh/ppt/academic` and `@laymesh/ppt/modern_dark` slide templates built with `region(size=...)` and functional `p.slots(...)`):

```lay fragment
# panel.lay
export function tag(label) { return text(label, font_weight=700) }
export gap = 4 mm

# slide.lay
import "@laymesh/ppt/academic" as academic
from "./panel.lay" import tag as panel_tag, gap as spacing

p = academic.two_col(title="Results", ratio=0.45)
p.add(panel_tag("A"), target=p.left.top_left, offset=(spacing, 0mm))
```

Imports, `table`, `array`, `image`, and font paths resolve relative to the `.lay` file that declares them.
