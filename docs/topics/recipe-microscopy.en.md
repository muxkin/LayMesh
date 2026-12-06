# A microscopy field and enlarged detail

Show the full field beside an enlargement of the marked region. The outline and detail share a crop, while each scale bar uses the number of source pixels visible in its own panel.

<!-- example:examples/recipes/microscopy/figure.lay -->

```lay
# Synthetic image. The teaching calibration is 0.25 µm per source pixel.
source_px_w = 480
source_px_h = 320
um_per_px = 0.25

field_w = 84 mm
field_h = field_w * source_px_h / source_px_w
detail_w = 63 mm
gap = 12 mm
pad_x = 5.5 mm
top_pad = 10 mm
bottom_pad = 7 mm

fraction = 0.5
roi_x = 0.25
roi_y = 0.25

page = canvas(name="Field and detail",
              size=(field_w + gap + detail_w + pad_x * 2, top_pad + field_h + bottom_pad),
              background="#ffffff", font_family="DejaVu Sans", font_size=9 pt)
photo = image(src="phantom.webp")

# Return a reusable vector scale bar group so callers position it via anchors.
function scale_bar(width, pixels, microns, caption) {
  length = width * microns / (pixels * um_per_px)
  g = group()
  strip = g.add(rect(size=(length + 3 mm, 7 mm), fill="#222222"))
  bar = g.add(rect(size=(length, 0.65 mm), fill="#ffffff"),
              anchor=bottom_left, target=strip.bottom_left, offset=(1.5 mm, -1 mm))
  g.add(text(caption, font_size=7 pt, color="#ffffff"),
        anchor=bottom_left, target=bar.top_left, offset=(0 mm, -0.6 mm))
  return g
}

field = page.add(photo, size=(field_w, auto), offset=(pad_x, top_pad))
page.add(text("(a)  Synthetic field"), target=field.top_left, offset=(0 mm, -7 mm))
# Both axes use the same crop fraction so the aspect ratio matches source_px_w:source_px_h.
page.add(rect(size=(field_w * fraction, field_h * fraction), fill="none",
              border_color="#ffffff", border_width=0.7 pt),
         target=field.top_left, offset=(field_w * roi_x, field_h * roi_y))
page.add(scale_bar(field_w, source_px_w, 20, "20 µm"),
         anchor=bottom_left, target=field.bottom_left, offset=(2 mm, -2 mm))

detail = page.add(image(src="phantom.webp",
                        effects=[shadow(offset=(0.8 mm, 1.0 mm), blur=1 mm, opacity=0.3)]),
                  crop=box(offset=(roi_x, roi_y), size=(fraction, fraction)),
                  size=(detail_w, auto), target=field.middle_right,
                  anchor=middle_left, offset=(gap, 0 mm))
page.add(text("(b)  Detail"), target=detail.top_left, offset=(0 mm, -7 mm))
page.add(scale_bar(detail_w, source_px_w * fraction, 10, "10 µm"),
         anchor=bottom_left, target=detail.bottom_left, offset=(2 mm, -2 mm))
```

![figure.lay preview](../../site/media/recipes-microscopy-figure-960.webp)

Source · [figure.lay](../../examples/recipes/microscopy/figure.lay) · Dependencies · [phantom.webp](../../examples/recipes/microscopy/phantom.webp)

<!-- /example -->

## Calibrate against source pixels

The synthetic grain image is 480 × 320 px, with a teaching calibration of 0.25 µm/px. For a real micrograph, obtain pixel spacing from the instrument metadata or a calibration at the same magnification. When replacing the image, update source width, aspect ratio and spacing together.

Printed bar width equals printed image width multiplied by the bar's physical length and divided by the physical width of the visible field. Check both scales in this example.

| View | Field width | Printed image width | Distance represented | Printed bar width |
| --- | --- | --- | --- | --- |
| Full field | 480 × 0.25 = 120 µm | 84 mm | 20 µm | 14 mm |
| Detail | 240 × 0.25 = 60 µm | 63 mm | 10 µm | 10.5 mm |

## Connect the outline to the crop

`roi_x` and `roi_y` locate the upper left corner relative to the source. The crop starts at (0.25, 0.25) and spans half the width and height, giving a central 240 × 160 px region. The white outline multiplies those fractions by the printed dimensions of the field. The detail applies the same fractions through `crop` and retains the 3:2 aspect ratio.

Keep the offset plus crop fraction within 1 along both axes when moving the region. Resampling the source changes the physical distance represented by a pixel. Changing export DPI alone changes the output pixel count while preserving the printed dimensions.

## Export the overlaid annotations

Each scale line is a rectangle measured in millimetres. The labels and frame are separate vector objects. A soft shadow on the detail distinguishes its edge from the white margin. The project retains the unmarked image.

Run these commands from the repository root. Inspect the PDF at high zoom and match the grain boundaries inside the frame to the detail. The [image generator](../../examples/recipes/microscopy/phantom.py) uses a fixed seed to reconstruct the source.

```sh
laymesh validate examples/recipes/microscopy/figure.lay
laymesh render examples/recipes/microscopy/figure.lay -o micrograph.pdf
```

[Image cropping](images.en.md) · [Image interface](interface-reference.en.md#image)
