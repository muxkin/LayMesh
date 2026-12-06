# Image import and cropping

image defines external picture material; add determines size, crop and fit. A crop box uses normalized 0–1 image coordinates. Cropping occurs before fitting to size.

<!-- example:examples/manual/image.lay -->

```lay
# Minimal complete example: image
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(image(src="../assets/photo.png"),size=(55mm,auto),offset=(8mm,8mm))
```

![image.lay preview](../../site/media/manual-image-960.webp)

Source · [image.lay](../../examples/manual/image.lay) · Dependencies · [photo.png](../../examples/assets/photo.png)

<!-- /example -->

Place a full image and a detail from the same definition. contain keeps all content, cover fills the box and clips overflow, and stretch changes aspect ratio. One size dimension plus auto preserves the cropped aspect.

<!-- example:examples/gallery/images/crop.lay -->

```lay
# Gallery: images / crop
page = canvas(name="Independent crop", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Independent crop", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
picture = image(src="../assets/sample.png")
first = page.add(picture,size=(53 mm, auto), target=page.top_left, offset=(7 mm, 26 mm))
page.add(picture,size=(44 mm, auto), crop=box(offset=(0.4, 0), size=(0.6, 1)),
         target=first.top_right, offset=(9 mm, 0 mm))
# END DEMO
```

![crop.lay preview](../../site/media/gallery-images-crop-960.webp)

Source · [crop.lay](../../examples/gallery/images/crop.lay) · Dependencies · [sample.png](../../examples/gallery/assets/sample.png)

<!-- /example -->

SVG input is allowlisted, and SVG crop is unsupported. TIFF accepts single-page unsigned 8/16-bit grayscale or RGB, with optional alpha; multipage, signed and floating-point TIFF are unsupported. GIF and animated WebP use the first frame; 16-bit intensities are not stretched. Pictures provide bounds without pixel-derived path or ink.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `src` | Image path | Required |
| `fit` | Image frame fit | contain / cover / stretch |
| `crop` | Source crop | Optional |

## Common usage

Supported inputs are PNG, JPEG, BMP, WebP, GIF, ICO, PNM (PBM/PGM/PPM/PAM), TGA, safe SVG, and single-page unsigned 8/16-bit grayscale or RGB TIFF with optional alpha. GIF and animated WebP use the first frame; ICO uses the decoder-selected primary image. crop selects source content; contain preserves the full image, cover fills and crops, and stretch scales each dimension independently. Instances remain independent.

[Complete parameters and rules](../README.en.md)

## Limits and related topics

[Text and fonts](fonts.en.md) · [Resource paths](#resources) · [Mathematical formulas](formulas.en.md) · [Shapes and paths](shapes.en.md) · [Fills, gradients and outlines](fills.en.md)

## Alpha and 16-bit intensity

Transparent and partially transparent pixels survive image import, image paint and cropping when supported by the source format. Associated TIFF alpha is made straight before color conversion. Intermediate PNGs and crops retain 16-bit depth, including a 16-bit ICC conversion path. Display and 8-bit exports quantize the full intensity range without per-image contrast stretching. Alpha composites with underlying shapes in SVG, PNG and PDF.

<a id="resources"></a>

## Resource paths

Resource paths are relative to the defining file, not the shell working directory. Material, modules and standalone LCSS retain their own resource origin; the entry path organizes dependencies.

Keep pictures, fonts and components beside the work and use relative paths. Python save_source writes bound data/images to a sibling .assets directory; preserve relative locations when sharing.

<!-- example:examples/gallery/containers/module-import.lay -->

```lay
# Gallery: containers / module-import
import { card } from "./card-component.lay"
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

WASM’s virtual file map must contain every dependency; a browser cannot freely read local files. Resource errors locate the defining file, and font-name resolution depends on the runtime.

### Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `src` | Image or data path | Relative to defining file |
| `font_family` | Font family or file | Optional; depends on installed fonts |

### Directory relationships

```text
examples/
├── assets/
│   └── Custom.ttf
└── plot/
    ├── figure.lay
    └── results.csv
```

`font_family="../assets/Custom.ttf"` resolves from `plot/figure.lay` to the sibling font directory; `table(src="results.csv")` refers to data beside the source. Rename assets if you also update paths. Resources inside components resolve relative to the component file, not the entry file.

Use `font_family="DejaVu Sans"` only if that family is installed on the system. The path above selects a user-provided font. No body fonts are bundled; unavailable glyphs warn and render as vector boxes.

### Limits and related topics

[Image import and cropping](images.en.md) · [Text and fonts](fonts.en.md) · [Mathematical formulas](formulas.en.md) · [Shapes and paths](shapes.en.md) · [Fills, gradients and outlines](fills.en.md)
