# Units and sizes

Unitless geometry uses canvas.unit, initially mm; unitless font sizes and stroke widths use pt. Explicit units are easiest to read and reproduce across themes. Layout px uses layout_dpi; Raster output DPI determines final pixel count.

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

Multiplying a length by a scalar retains length; dividing compatible lengths yields a ratio. size=(40mm,auto) often preserves image aspect or natural text height; auto support depends on material.

<!-- example:examples/gallery/positioning/dependent-size.lay -->

```lay
# Gallery: positioning / dependent-size
page = canvas(name="Size moves followers", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Size moves followers", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
box = rect(size=(20 mm, 23 mm), fill="#087f8c")
first = page.add(box,size=(47 mm, auto), target=page.top_left, offset=(10 mm, 28 mm))
follower = page.add(box, target=first.top_right, offset=(6 mm, 0 mm))
page.add(text(content="47 mm", font_family=font, font_size=9 pt, color="#ffffff"),
         anchor=center, target=first.center)
page.add(text(content="next", font_family=font, font_size=9 pt, color="#ffffff"),
         anchor=center, target=follower.center)
# END DEMO
```

![dependent-size.lay preview](../../site/media/gallery-positioning-dependent-size-960.webp)

Source · [dependent-size.lay](../../examples/gallery/positioning/dependent-size.lay)

<!-- /example -->

Page dimensions must be positive and cannot use auto. Angles cannot be added to lengths. line(angle=...) accepts deg/rad or unitless degrees; polar data angles use angle_unit.

## Physical lengths and scalars

```lay
page = canvas(size=(150, 100), unit="mm")
panel = rect(size=(40, 25), fill="#eef5f2", border_color="#245447", border_width=0.6)
page.add(panel, offset=(2cm, 35))
```

Sizes, positions, gaps, geometric radii and padding use the canvas unit. Bare font sizes, line heights, border widths, line widths and dash lengths use pt. Explicit units take precedence: `2cm`, `2 cm`, `2inch` and `2in` are supported. `layout_dpi=96` controls conversion from px; PNG `--dpi` independently controls exported pixel density.

Data, opacity, ratios, counts and axis domains remain scalars. Bare numbers are converted only at physical parameter boundaries: `2mm + 3` is invalid, while `2mm + 3cm` is valid.

A unit belongs to the adjacent number. Multiplication and division follow normal precedence and evaluate left to right. Write a proportional length as `160mm*100/90` or `(160*100/90)*1mm`. Writing `160*100/90mm` means `(160*100)/(90mm)`, an inverse length that cannot be used as a size. Dividing two lengths, such as `100mm/90mm`, produces a scalar ratio.

Dimensional errors retain `E_UNIT` and the operator's source position. For `160*100/90mm`, the diagnostic explains that `mm` belongs to `90`, displays `(160*100)/(90mm)`, and offers the validated alternatives `160mm*100/90` and `(160*100/90)*1mm`. Other literals and units generate corresponding suggestions. Complex expressions involving variables or functions receive a reason and general guidance, without rewriting source. `1+2mm` stays invalid; `10mm/2mm` yields scalar 5, which becomes 5cm only when consumed by a size parameter using cm.

## Automatic dimensions

For images, `size=(80, auto)` fixes the width and preserves the source aspect ratio. For text it sets a wrapping width and derives the height. `page.add(plot, size=(120, 90))` lays out the plot again; a fixed plot area retains its physical size.

```lay fragment
photo = image(src="sample.png")
page.add(photo, size=(2inch, auto), offset=(2cm, 35))
```

Instance `.width` and `.height` remain read-only measurements. Constructor and placement arguments `width=` and `height=` are removed.

## Named regions

Use `plot_area=box(offset=(20, 10), size=(80, 55))`. Image cropping uses `crop=box(offset=(0.1, 0.1), size=(0.8, 0.8))`; crop coordinates remain normalized scalars from 0 to 1.

[All parameters](interface-reference.en.md) · [Math](formulas.en.md) · [LCSS](lcss.en.md)

LCSS and animation share these project units and `layout_dpi`, including `inch`, `deg/rad` and `s/ms`. CSS also accepts relative lengths and typed `calc/min/max/clamp` expressions; see [CSS units](lcss.en.md#css-units).
