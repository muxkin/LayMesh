# Basic concepts

Create a page, define material, then use add to create instances. Material holds reusable content and default style; an instance holds this placement’s dimensions, transform and position. A definition alone draws nothing. Instance anchors have container coordinates.

<!-- example:examples/manual/canvas.lay -->

```lay
# Minimal complete example: canvas
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(text("Physical page",font_size=12pt),offset=(5mm,5mm))
```

![canvas.lay preview](../../site/media/manual-canvas-960.webp)

Source · [canvas.lay](../../examples/manual/canvas.lay)

<!-- /example -->

Place one material repeatedly. Save the return from add so later instances can target its bounds or path. Changing a definition does not retroactively edit completed placements.

<!-- example:examples/hello.lay -->

```lay
page = canvas(size=(160 mm, 100 mm), background="#ffffff")

card = rect(size=(60 mm, 30 mm),
            fill="#e7f4fa", border_color="#28618a", border_width=0.4 mm)
left = page.add(card, target=page.top_left, offset=(12 mm, 15 mm))
page.add(card, target=left.top_right, offset=(8 mm, 0 mm))

title = text(content="Hello LayMesh", font_size=14 pt, color="#203864")
page.add(title, anchor=center, target=left.center)
```

![hello.lay preview](../../site/media/hello-960.webp)

Source · [hello.lay](../../examples/hello.lay)

<!-- /example -->

Do not query page anchors on rect(...) itself: first use placed=page.add(material). An entry has one canvas; modules provide material and functions.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `canvas` | Create the entry canvas | One entry canvas |
| `add` | Create a placed instance | Drawn in insertion order |

## Common usage

Material definitions are reusable; add creates placed instances. A canvas is a page, a group is a local coordinate container, and a plot is a placeable material. Name an instance when later placement needs to reference it.

[Complete parameters and rules](../language-reference.en.md)

## Watch two anchors respond to a width change

In the card example, change the width of `card` from 60 mm to 70 mm and run it. The left edge stays 12 mm from the page edge. The right card follows `left.top_right` by 10 mm and keeps its 8 mm gap. The title is centered on `left.center`, so it moves only 5 mm. The page still measures 160 × 100 mm.

To attach the title to the other card, save the instance returned by the second `page.add(card, ...)` and use its `.center` as the title's `target`. Both cards share one material definition. Each returned instance identifies a particular placement.

## Limits and related topics

[Installation and validation](install.en.md)
