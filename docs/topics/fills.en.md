# Fills, gradients and outlines

Colors are HEX strings or rgb/hsv/oklch values. HEX’s last two digits encode alpha: #ffffff90 is about 56.47% opacity. Color alpha multiplies object, stroke and ancestor-group opacity.

<!-- example:examples/manual/rgb.lay -->

```lay
# Minimal complete example: rgb
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(rect(size=(60mm,30mm),fill=rgb(255,80,40,alpha=0.6)),offset=(10mm,10mm))
```

![rgb.lay preview](../../site/media/manual-rgb-960.webp)

Source · [rgb.lay](../../examples/manual/rgb.lay)

<!-- /example -->

Use colors in fills, text, strokes, gradient stops and chart palettes. linear_gradient and radial_gradient use normalized layout-box coordinates. hatch uses physical spacing; image_fill fits an image inside a shape.

<!-- example:examples/gallery/shapes/linear-gradient.lay -->

```lay
# Gallery: shapes / linear-gradient
page = canvas(name="Linear gradient", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Linear gradient", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
paint = linear_gradient(start=(0, 0), end=(1, 1),
                        stops=[(0, "#f8cf7b"), (0.5, "#ed8770"), (1, "#8f5fa5")])
page.add(rect(size=(75 mm, 42 mm), border_radius=5 mm, fill=paint),
         target=page.top_left, offset=(22 mm, 27 mm))
# END DEMO
```

![linear-gradient.lay preview](../../site/media/gallery-shapes-linear-gradient-960.webp)

Source · [linear-gradient.lay](../../examples/gallery/shapes/linear-gradient.lay)

<!-- /example -->

RGB is 0–255; HSV S/V and OKLCH L are 0–1; C is nonnegative and alpha is 0–1. Invalid or nonfinite values error. Out-of-gamut OKLCH reduces chroma with a mapping notice. HSL/CMYK are not supported.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `fill` | Color or gradient | Also accepts none |
| `border_* / line_*` | Closed/open stroke settings | Defaults and choices in the shared reference |

## Common usage

fill accepts colors, none, gradients, hatch and image_fill paint. Use border_* for closed outlines and line_* for open strokes; LCSS classes reuse settings. outline(...) is removed. Gradient strokes are not implemented.

[Complete parameters and rules](../language-reference.en.md)

## Limits and related topics

[Image import and cropping](images.en.md) · [Text and fonts](fonts.en.md) · [Resource paths](images.en.md#resources) · [Mathematical formulas](formulas.en.md) · [Shapes and paths](shapes.en.md)

## RGB, HSV, OKLCH and alpha

Colors accept #RGB/#RGBA/#RRGGBB/#RRGGBBAA with trailing alpha, e.g. #ffffff90 means 144/255 alpha. DSL constructors include rgb(255,80,40,alpha=0.6), hsv(200deg,0.7,0.8,alpha=0.6), and oklch(0.7,0.15,200deg,alpha=0.6). Strings and LCSS accept space-separated functions with / alpha, e.g. oklch(0.7 0.15 200 / 0.6). HSV is a LayMesh extension; CMYK is not supported.

RGB channels range from 0 to 255; HSV saturation/value and OKLCH lightness range from 0 to 1. OKLCH chroma is nonnegative; alpha ranges from 0 to 1. Hue accepts deg/rad or unitless degrees. OKLCH retains source channels and uses deterministic constant-lightness/hue chroma reduction with 48 binary-search iterations to map to sRGB. The editor reports gamut mapping; CLI, WASM and exports use identical results.

Color alpha multiplies drawing opacity. Fills, strokes, text, gradients and color scales share the rule. Color lists retain linear RGB channel interpolation and interpolate alpha as well.

<a id="gradients"></a>

## CSS gradients and layered backgrounds

[Comparison gallery: original recipes, actual exports and reference differences](../benchmarks/gradients-2026-10-19/gallery.html)

[Paint constructors](fills.en.md) · [Open Props](style-open-props.en.md) · [Property reference](style-properties.en.md)

### Geometry and stops

`gradient(css="...")` and CSS paints accept `linear-gradient`, `radial-gradient`, `conic-gradient` and all three `repeating-*` forms. Geometry follows [CSS Images](https://www.w3.org/TR/css-images-4/#gradients). Linear directions include angles and `to top right`; radial shapes accept circles, ellipses, explicit dimensions and closest/farthest side/corner sizes. Centers can lie outside the object. Conic zero points upward and angles increase clockwise.

Linear/radial stops accept physical lengths and percentages. Conic stops accept percentages and `deg`, `rad`, `grad`, `turn`, including mixed `calc()` expressions. A color can have two positions; coincident positions preserve hard edges. Omitted positions are distributed after stop fixup. Midpoint hints use the standard power curve. Negative and greater-than-100% positions are retained until the final geometry is known. Repetition keeps the first-to-last stop interval and phase; zero-length repetitions use the specified average-color rule.

Lengths use `layout_dpi`, current/root font size and canvas dimensions. Export DPI never changes layout. `linear_gradient` and `radial_gradient` keep their existing normalized-coordinate API. `conic_gradient(stops=...,center=(0.5,0.5),angle=0deg)` adds the same reusable paint interface; use `gradient(css=...)` for the complete stop grammar.

### Color interpolation

The `in <space>` clause supports `srgb`, `srgb-linear`, `display-p3`, `display-p3-linear`, `a98-rgb`, `prophoto-rgb`, `rec2020`, `xyz`/`xyz-d65`, `xyz-d50`, `lab`, `lch`, `oklab`, `oklch`, `hsl` and `hwb`. Polar spaces accept `shorter`, `longer`, `increasing` and `decreasing hue`. Missing components and premultiplied alpha follow [CSS Color 4](https://www.w3.org/TR/css-color-4/#interpolation).

Source channels stay floating point through interpolation. Gamut mapping occurs afterwards, into the sRGB output surface. Legacy RGB/named/HSL/HWB colors default to sRGB interpolation; modern colors default to OKLab. Rust resolves colors and adaptively samples complex interpolation, preserving duplicate stops at hard edges. Native and browser WASM `vello_cpu` consume that same result. Custom color profiles and morphing between gradient paints are outside this interface.

### Layered backgrounds

```lcss
.card {
  background-color: #f8fafc;
  background-image: linear-gradient(90deg,#f008,transparent), url("texture.png");
  background-size: auto, cover;
  background-position: center, right bottom;
  background-repeat: no-repeat;
}
```

The first image is on top; the color is below all images. Image, position, size and repeat lists match by index, repeating shorter lists and ignoring unused values. A `none` image still occupies a layer. `background` resets its components and permits the color only in the final layer. Invalid declarations do not erase earlier valid declarations.

`background-size` supports one/two length-percentages, `auto`, `cover` and `contain`. `background-position` supports percentages, lengths, axis keywords and edge offsets. `background-repeat` supports `repeat`, `no-repeat`, `repeat-x`, `repeat-y`, `space`, `round` and separate axis values. The positioning area remains the LayMesh object's layout box; its path and rounded corners clip the layers. Object opacity, border and shadow apply once. Browser scrolling, attachment, padding/content-box positioning and clipping models are not introduced.

<!-- example:examples/manual/gradient-composition.lay -->

```lay
page=canvas(size=(160mm,105mm),background="#f1f5f9")
style {
 .card { background:radial-gradient(at 20% 20%,#ffffffcc,transparent),conic-gradient(from 45deg in oklab,#fb923c,#60a5fa,#a78bfa,#fb923c) #ffffff;border-radius:5mm;border:0.3mm solid #334155;box-shadow:1mm 2mm 2mm #0003; }
 .tiles { background:linear-gradient(45deg,#0ea5e9,#1e3a8a) center / 12mm 10mm space round #e2e8f0;border-radius:3mm; }
}
page.add(rect(size=(65mm,42mm),class="card"),offset=(10mm,10mm))
page.add(rect(size=(65mm,42mm),class="tiles"),offset=(85mm,10mm))
wheel=conic_gradient(stops=[(0,"#f97316"),(0.5,"#2563eb"),(1,"#f97316")])
page.add(ellipse(size=(30mm,30mm),fill=wheel,border_width=0),offset=(15mm,65mm))
ink=gradient(css="linear-gradient(to right in oklch longer hue,oklch(65% .15 30),oklch(65% .15 250))")
page.add(text("Gradient",font_family="DejaVu Sans",font_size=32pt,font_weight=700,text_fill=ink,text_stroke_color="#ffffff",text_stroke_width=0.3pt),offset=(58mm,70mm))
```

![gradient-composition.lay preview](../../site/media/manual-gradient-composition-960.webp)

Source · [gradient-composition.lay](../../examples/manual/gradient-composition.lay)

<!-- /example -->

### Preview and export

Native previews, VS Code, the website and offline HTML share the same pure-Rust `vello_cpu` gradient rasterization. Display-list version 2 introduced conic paints. The current version is 3 (object effects); readers still accept versions 1 and 2, and changing versions replaces the incremental baseline.

SVG/PDF/PPTX preserve representable vectors. Unsupported fills are rasterized locally at the selected export DPI; ordinary text and outlines retain their existing output paths. Normal fallback is silent. Raster regions are tiled under the existing memory budget; impossible dimensions and failed output remain errors. Technical raster details are kept in export jobs and PPTX object names rather than per-object warnings.

When a target cannot represent isolated opacity on overlapping fill and stroke, that object's composition is rasterized together to apply opacity once. Other objects remain independent. The offline playback PDF path checks the error of its PDF library's sampled shading functions and uses local fill fallback when they cannot preserve the resolved colors.

The verification harness is `scripts/test-gradient-parity.cjs`. It preserves original library CSS and records browser version, sRGB conditions, engine/library hashes, editable inputs and actual outputs. Browser approximations can differ from the standard formulas: Chromium's midpoint hints use nine inserted stops. Such differences must be reported separately from a passing pixel comparison.
