# Groups and reuse

group is a reusable container with local coordinates. Populate it, then place it on a page. Internal targets refer to existing instances in that group; placement replays these dependencies.

<!-- example:examples/manual/group.lay -->

```lay
# Minimal complete example: group
page=canvas(size=(100mm,75mm),background="#ffffff")
g=group()
a=g.add(rect(size=(35mm,20mm),fill="#e6f2f3"))
g.add(text("Reused"),target=a.center,anchor=center)
page.add(g,offset=(8mm,8mm))
page.add(g,offset=(55mm,38mm),rotation=15deg)
```

![group.lay preview](../../site/media/manual-group-960.webp)

Source · [group.lay](../../examples/manual/group.lay)

<!-- /example -->

Combine a panel, title and connector in a group, then reuse, rotate or resize it. fuse instead merges two already placed vector instances in the same container into a new outline; the inputs leave drawing and can no longer be referenced.

<!-- example:examples/gallery/containers/group-reuse.lay -->

```lay
# Gallery: containers / group-reuse
page = canvas(name="Reusable group", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Reusable group", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
card = group()
base = card.add(rect(size=(38 mm, 28 mm), border_radius=3 mm, fill="#d8f0ec",
                     border_color="#087f8c", border_width=0.5 mm), target=card.top_left)
card.add(ellipse(size=(10 mm, 10 mm), fill="#f2ab47"),
         anchor=center, target=base.center)
first = page.add(card, target=page.top_left, offset=(8 mm, 30 mm))
page.add(card,size=(52 mm, 38 mm), target=first.top_right,
         offset=(11 mm, -3 mm))
# END DEMO
```

![group-reuse.lay preview](../../site/media/gallery-containers-group-reuse-960.webp)

Source · [group-reuse.lay](../../examples/gallery/containers/group-reuse.lay)

<!-- /example -->

First placement seals a group. It cannot contain itself, and anchors from different containers cannot be mixed directly. fuse rejects images, text and groups and is not a public general-purpose Boolean API.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `width / height` | Group instance dimensions | Optional; scales children too |
| `target / offset` | Placement in the container | Use local coordinates inside a group |

## Common usage

Finish group contents before placing the group on a canvas. Groups can be reused and nested; group scaling also scales children, including text and strokes.

[Complete parameters and rules](../README.en.md)

## Limits and related topics

[Units and dimensions](units.en.md) · [Placement and anchors](anchors.en.md) · [Transforms and drawing order](anchors.en.md#transforms)

<a id="modules"></a>

## Functions and modules

function encapsulates computation or material composition. Component .lay files export variables/functions; the entry imports selected names with the recommended Python-style `from "./mod.lay" import a, b as c` (or parenthesized multi-line `from "./mod.lay" import (...)`), while JS-style `import { a, b as c } from "./mod.lay"` remains supported for compatibility.

Functions may accept sizes, titles or cap variables and return material or groups. Predefined variables also work in modules, with user/module bindings taking priority. Resource paths are relative to the module file.

<!-- example:examples/gallery/containers/module-import.lay -->

```lay
# Gallery: containers / module-import
from "./card-component.lay" import card
page = canvas(name="Imported component", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Imported component", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
first = page.add(card("A"), target=page.top_left, offset=(8 mm, 29 mm))
page.add(card("B"), target=first.top_right, offset=(13 mm, 0 mm))
# END DEMO
```

![module-import.lay preview](../../site/media/gallery-containers-module-import-960.webp)

Source · [module-import.lay](../../examples/gallery/containers/module-import.lay) · Dependencies · [card-component.lay](../../examples/gallery/containers/card-component.lay)

<!-- /example -->

Imports are read-only; cycles and missing exports error. Modules do not create or draw directly on the entry canvas. Create the entry canvas before using imported components.

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `from ... import ...` | Import local components (recommended) | Path relative to importing file; supports `as` aliases and parenthesized multi-line lists; JS-style `import { ... } from ...` remains supported |
| `function` | Define reusable functions | Components do not create an entry canvas |

### Common usage

Imports must be local relative `.lay` paths. Modules use `export` for constants, materials, groups, or functions and may import further modules; imported names are read-only. The entry canvas must exist before imported values are used. A component module cannot create or draw on the entry canvas. Missing exports and import cycles are errors. See [scripted.lay](../../examples/scripted.lay) and [card.lay](../../examples/components/card.lay).

### Limits and related topics

[Variables and expressions](../language-reference.en.md#values) · [Conditions and loops](../language-reference.en.md#control-flow)

[Library documentation comments](library-docs.en.md) explain how to attach function and parameter help to your reusable components.
