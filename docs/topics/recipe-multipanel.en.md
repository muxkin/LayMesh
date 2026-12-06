# Four panels at journal width

Compare four time series on a 178 × 122 mm figure. Each point comes from one row of the sample CSV. All panels have the same axis ranges and data rectangle, so their slopes can be compared directly.

<!-- example:examples/recipes/multipanel/figure.lay -->

```lay
import { response, label } from "./panel.lay"

# Four illustrative time series, prepared at a double-column width.
page = canvas(name="Fraction versus holding time", size=(178 mm, 122 mm), background="#ffffff")
data = table(src="fraction.csv")
t = data["minute"]
blue = "#0072B2"
orange = "#B74D00"

# Gaps are measured between data rectangles on the finished page.
dx = 25 mm
dy = 23 mm
a = page.add(response(t, data["A"], blue), anchor=plot_top_left, offset=(18 mm, 11 mm))
b = page.add(response(t, data["B"], orange), anchor=plot_top_left,
             target=a.plot_top_right, offset=(dx, 0 mm))
c = page.add(response(t, data["C"], blue), anchor=plot_top_left,
             target=a.plot_bottom_left, offset=(0 mm, dy))
d = page.add(response(t, data["D"], orange), anchor=plot_top_left,
             target=c.plot_top_right, offset=(dx, 0 mm))

page.add(label("(a)  Condition A"), target=a.plot_top_left, offset=(0 mm, -6 mm))
page.add(label("(b)  Condition B"), target=b.plot_top_left, offset=(0 mm, -6 mm))
page.add(label("(c)  Condition C"), target=c.plot_top_left, offset=(0 mm, -6 mm))
page.add(label("(d)  Condition D"), target=d.plot_top_left, offset=(0 mm, -6 mm))
```

![figure.lay preview](../../site/media/recipes-multipanel-figure-960.webp)

Source · [figure.lay](../../examples/recipes/multipanel/figure.lay) · Dependencies · [fraction.csv](../../examples/recipes/multipanel/fraction.csv), [panel.lay](../../examples/recipes/multipanel/panel.lay)

<!-- /example -->

## Size the data rectangle before arranging panels

The entry file sets the layout, `panel.lay` defines the chart and label functions, and `fraction.csv` holds the four illustrative series. Keep the three files together. Changing a column updates its corresponding panel.

| Element | Size in this figure | What it controls |
| --- | --- | --- |
| Canvas | 178 × 122 mm | The whole figure on the printed page |
| Chart frame | 80 × 56 mm | Space for ticks, axis titles and the data rectangle |
| `plot_area` | 62 × 35 mm | The physical extent of 0–20 min and 0–1 fraction |
| Column and row gaps | 25 mm and 23 mm | Edge-to-edge spacing between data rectangles |

Place the `plot_top_left` anchor of (a) at (18 mm, 11 mm). Align that same anchor on (b) with `a.plot_top_right`, shifted one gap to the right. Establish the second row from `a.plot_bottom_left`. The rows retain a common left data edge when an axis title gets longer.

## Substitute your measurements

1. Replace the `minute` column with sampling times and pass the four response columns to `response()`. Time values are numeric minutes.
2. For a different physical quantity, change the axis title, units, limits and ticks together in the module. Each panel gets its settings from that function.
3. Adjust `dx` and `dy` to clear your longest axis title. The label function positions each panel letter just above the data origin.
4. Add series and legends inside `response()`, before placing the chart. A later attempt to modify a placed chart returns `E_PLOT`.

## Check the printed figure

Run these commands from the repository root. In the inspection JSON, check the 178 mm page width and four entries under `plots`. Open the PDF at the intended column width to judge tick text, point size and the gaps between panels.

```sh
laymesh inspect examples/recipes/multipanel/figure.lay --json
laymesh render examples/recipes/multipanel/figure.lay -o multipanel.pdf
```

[Data rectangles and margins](plot-area.en.md) · [Plot interface](interface-reference.en.md#plot)
