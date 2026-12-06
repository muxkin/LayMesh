# A diffusive flux diagram

Represent one-dimensional diffusion with two reservoirs, a connector attached at both ends, and a typeset equation. Change the reservoir spacing and the connector and its flux label move with the boxes.

<!-- example:examples/recipes/schematic/figure.lay -->

```lay
# One-dimensional diffusion between two reservoirs at fixed concentrations.
page = canvas(name="Diffusive flux", size=(152 mm, 66 mm), background="#ffffff",
              stylesheet="theme.lcss")
width = 43 mm
height = 19 mm
gap = 43 mm

high = page.add(rect(size=(width, height), class="state"), offset=(11 mm, 13 mm))
low = page.add(rect(size=(width, height), class="sink"),
               target=high.top_right, offset=(gap, 0 mm))
page.add(text("High concentration", font_size=10 pt), anchor=center, target=high.center)
page.add(text("Low concentration", font_size=10 pt), anchor=center, target=low.center)

# A single material takes its endpoints from the placed rectangles.
flux = line(line_color="#264c60", line_width=1 pt,
            end_head=head(shape=triangle, size=(3 mm, 2 mm)))
connector = page.add(flux, start=high.middle_right, end=low.middle_left,
                     start_offset=(2 mm, 0 mm), end_offset=(-2 mm, 0 mm))
page.add(text("Net flux", class="caption"), anchor=bottom_center,
         target=connector.center, offset=(0 mm, -2 mm))
equation = page.add(formula(source=r"J_x=-D\frac{\partial c}{\partial x}", font_size=16 pt),
                    anchor=center, target=page.center, offset=(0 mm, 12 mm))
page.add(text("Coordinate x increases from left to right.", class="caption"),
         anchor=top_center, target=equation.bottom_center, offset=(0 mm, 2 mm))
```

![figure.lay preview](../../site/media/recipes-schematic-figure-960.webp)

Source · [figure.lay](../../examples/recipes/schematic/figure.lay) · Dependencies · [theme.lcss](../../examples/recipes/schematic/theme.lcss)

<!-- /example -->

## Derive the geometry from the physical model

Coordinate x increases to the right. The reservoir on the left has higher concentration, giving a negative concentration gradient along x. For positive diffusivity D, the minus sign in the equation gives a flux to the right. If you swap the reservoir concentrations, reconsider the start and end of the arrow as well.

| Setting | Where to edit | What it controls |
| --- | --- | --- |
| `width`, `height`, `gap` | Beginning of the entry file | Reservoir dimensions and spacing |
| `state`, `sink` | `theme.lcss` | Fill and border of each reservoir |
| `start`, `end` | Connector placement | The two placed instances and their attachment sides |
| `source` | `formula()` | LaTeX for the flux equation |

## Keep the arrow and its label attached

Use `high.middle_right` and `low.middle_left` as endpoints, with millimetre offsets to clear the borders. These anchors lie on the straight sides of the rectangles. For a sloping edge, circle or irregular outline, select contact points on its path as described in [Geometry and anchors](anchors.en.md).

Align the label to the centre of the placed connector. Reduce `gap` by 6 mm to see how the arrow clears both borders and the label stays centred. Allow enough separation for long labels and check the result at its intended printed size.

## Export the vector diagram

Run these commands from the repository root. SVG and PDF can be placed directly in a manuscript. To revise the typography or edges, edit the project and repeat the export.

```sh
laymesh validate examples/recipes/schematic/figure.lay
laymesh render examples/recipes/schematic/figure.lay -o diffusion.svg
```

[Typesetting formulas](formulas.en.md) · [Line interface](interface-reference.en.md#line)
