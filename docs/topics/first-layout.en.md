# Your first layout

Start with a page, cards and a title to see absolute offsets and relative placement. Page size uses physical lengths; the origin is top left, x points right and y points down.

<!-- example:examples/manual/add.lay -->

```lay
# Minimal complete example: add
page=canvas(size=(100mm,75mm),background="#ffffff")
material=rect(size=(25mm,18mm),fill="#087f8c")
a=page.add(material,offset=(10mm,10mm))
page.add(material,anchor=top_left,target=a.bottom_right,offset=(3mm,3mm))
```

![add.lay preview](../../site/media/manual-add-960.webp)

Source · [add.lay](../../examples/manual/add.lay)

<!-- /example -->

The example above places the second instance at `target=a.bottom_right` with `offset=(3mm,3mm)`; the example below aligns a second card to `left.top_right` and centers the title on `left.center` so font changes preserve the relationship.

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

The default add anchor is top_left, with offsets along container axes. Pages do not grow automatically; objects outside the page can be clipped during export.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `size` | Physical canvas size | Example: 160 × 100 mm |
| `anchor` | Instance anchor | top_left |

## Materials and instances

`card` defines a reusable shape; two `page.add(card, ...)` calls create separate instances. `left.center` positions the title at the first instance center. Read and copy the complete source in the source tab.

## Export and inspect

```sh
laymesh validate examples/hello.lay
laymesh render examples/hello.lay -o hello.svg
laymesh render examples/hello.lay -o hello.pdf
laymesh render examples/hello.lay -o hello.png --dpi 300
```

## Limits and related topics

[Your first data plot](first-plot.en.md)
