# A diffusive flux diagram

Represent one-dimensional diffusion with two reservoirs, a connector attached at both ends, and a typeset equation. Change the reservoir spacing and the connector and its flux label move with the boxes.

<!-- example:examples/recipes/schematic/figure.lay -->

```lay
# One-dimensional steady-state diffusion between two reservoirs at fixed concentrations.
page = canvas(name="Diffusive flux", size=(156 mm, 82 mm), background="#ffffff",
              stylesheet="theme.lcss")
width = 38 mm
height = 24 mm
gap = 56 mm

blue = "#0072B2"
vermilion = "#C84B11"
ink = "#162d42"

# Outer schematic frame and three spatial regions
frame = page.add(rect(size=(146 mm, 48 mm), class="frame"), offset=(5 mm, 6 mm))
z_left = page.add(rect(size=(44 mm, 44 mm), fill="#eef6fb"),
                  anchor=top_left, target=frame.top_left, offset=(2 mm, 2 mm))
z_mid = page.add(rect(size=(54 mm, 44 mm), fill="#fef8ef"),
                 anchor=top_left, target=z_left.top_right)
z_right = page.add(rect(size=(44 mm, 44 mm), fill="#fdf1ea"),
                   anchor=top_left, target=z_mid.top_right)
page.add(line(dx=0 mm, dy=44 mm, line_color="#94a3b8", line_width=0.5 pt, line_style=dashed),
         anchor=top_left, target=z_left.top_right)
page.add(line(dx=0 mm, dy=44 mm, line_color="#94a3b8", line_width=0.5 pt, line_style=dashed),
         anchor=top_left, target=z_mid.top_right)

page.add(text("Donor ($x < 0$)", font_size=7 pt, font_weight=700, color=blue),
         anchor=top_center, target=z_left.top_center, offset=(0 mm, 2 mm))
page.add(text("Diffusion barrier ($0 \le x \le L$)", font_size=7 pt, font_weight=700, color="#9a4b12"),
         anchor=top_center, target=z_mid.top_center, offset=(0 mm, 2 mm))
page.add(text("Sink ($x > L$)", font_size=7 pt, font_weight=700, color=vermilion),
         anchor=top_center, target=z_right.top_center, offset=(0 mm, 2 mm))

# Two anchored reservoir cards; moving gap updates the flux connector and gradient automatically.
high = page.add(
  rect(size=(width, height), class="state",
       fill=linear_gradient(start=(0, 0), end=(0, 1), stops=[(0, "#e4f2fb"), (0.45, "#ffffff"), (1, "#ffffff")]),
       effects=[shadow(offset=(0.4 mm, 0.6 mm), blur=0.8 mm, opacity=0.12)]),
  anchor=center, target=z_left.center, offset=(0 mm, 2.5 mm),
)
page.add(text("High concentration", font_size=8.5 pt, font_weight=700),
         anchor=center, target=high.center, offset=(0 mm, -4.5 mm))
page.add(line(dx=width - 8 mm, dy=0 mm, line_color=blue, line_width=0.45 pt, line_opacity=0.45),
         anchor=center, target=high.center, offset=(0 mm, 0.2 mm))
page.add(text("$c(0) = c_1$", font_size=8.5 pt, color=blue),
         anchor=center, target=high.center, offset=(0 mm, 5.0 mm))

low = page.add(
  rect(size=(width, height), class="sink",
       fill=linear_gradient(start=(0, 0), end=(0, 1), stops=[(0, "#fdeee3"), (0.45, "#ffffff"), (1, "#ffffff")]),
       effects=[shadow(offset=(0.4 mm, 0.6 mm), blur=0.8 mm, opacity=0.12)]),
  anchor=top_left, target=high.top_right, offset=(gap, 0 mm),
)
page.add(text("Low concentration", font_size=8.5 pt, font_weight=700),
         anchor=center, target=low.center, offset=(0 mm, -4.5 mm))
page.add(line(dx=width - 8 mm, dy=0 mm, line_color=vermilion, line_width=0.45 pt, line_opacity=0.45),
         anchor=center, target=low.center, offset=(0 mm, 0.2 mm))
page.add(text("$c(L) = c_2$", font_size=8.5 pt, color=vermilion),
         anchor=center, target=low.center, offset=(0 mm, 5.0 mm))

# Anchored net-flux arrow + linear concentration gradient profile across the barrier
flux = line(line_color=ink, line_width=1.1 pt,
            end_head=head(shape=triangle, size=(2.6 mm, 1.8 mm)))
connector = page.add(flux, start=high.middle_right, end=low.middle_left,
                     start_offset=(4 mm, -4 mm), end_offset=(-4 mm, -4 mm))
page.add(text("Net flux $J_x$", font_size=8 pt, font_weight=700, color=ink),
         anchor=bottom_center, target=connector.center, offset=(0 mm, -1.4 mm))

grad = line(line_color="#64748b", line_width=0.85 pt, line_style=dashed)
slope = page.add(grad, start=high.middle_right, end=low.middle_left,
                 start_offset=(4 mm, 2 mm), end_offset=(-4 mm, 9 mm))
page.add(text("$\partial c / \partial x < 0$", class="caption"),
         anchor=top_center, target=slope.center, offset=(0 mm, 1.8 mm))

# Bottom framed Fick's law equation and x-axis direction
eq_card = page.add(rect(size=(84 mm, 15 mm), class="eqbox"),
                   anchor=top_center, target=frame.bottom_center, offset=(0 mm, 4 mm))
equation = page.add(formula(source=r"J_x = -D\,\frac{\partial c}{\partial x}", font_size=13 pt, color=ink),
                    anchor=center, target=eq_card.center)
axis_arrow = page.add(
  line(dx=146 mm, dy=0 mm, line_color="#64748b", line_width=0.65 pt,
       end_head=head(shape=triangle, size=(2 mm, 1.4 mm))),
  anchor=top_left, target=frame.bottom_left, offset=(0 mm, 21.5 mm),
)
page.add(text("Coordinate $x$ increases from left to right ($c_1 > c_2$)", class="caption"),
         anchor=top_center, target=eq_card.bottom_center, offset=(0 mm, 3.5 mm))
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
