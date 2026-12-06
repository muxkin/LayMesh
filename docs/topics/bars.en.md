# Bars and steps

bar positions, values, baseline and data_width use data units. step uses pre/mid/post to locate transitions; area fills between a curve and baseline.

<!-- example:examples/manual/plot-bar.lay -->

```lay
# Minimal complete example: plot.bar
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.bar(positions=[1,2,3],values=[1,4,2],data_width=0.6)
page.add(p,offset=(7mm,6mm))
```

![plot-bar.lay preview](../../site/media/manual-plot-bar-960.webp)

Source · [plot-bar.lay](../../examples/manual/plot-bar.lay)

<!-- /example -->

Use explicit positions for grouped bars and per-point baseline for stacked bars. Combine a zero hline, a step curve and translucent area to compare discrete/continuous representations.

<!-- example:examples/plot/statistics.lay -->

```lay
# BEGIN DEMO
# Statistics are evaluated in original data units. Positions preserve input order.
page=canvas(size=(274 mm,128 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt)
a=plot(size=(88 mm,91 mm),plot_area=box(offset=(16 mm, 15 mm), size=(62 mm, 55 mm)),style=s,
 x=axis(range=(0,5),ticks=[1,2,3,4],tick_text=["A","B","C","D"]),y=axis(label="Change",range=(-2,7),ticks=[-2,0,2,4,6]))
bar=a.bar(positions=[1,2,3,4],values=[2,-1,4,3],data_width=0.65,fill="#e0e6eb",border_color="#264b69",hatch="slash",hatch_spacing=1.5 mm,label="Change")
a.bar(positions=[1,3,4],values=[1,1,2],baseline=[2,4,3],data_width=0.65,fill="none",border_color="#a04725",hatch="cross",label="Stack")
a.hline(y=0,color="#777777",line_width=0.3 pt)
a.step(x=[0.5,1.5,2.5,3.5,4.5],y=[1,2,1,3,4],where= post,color="#a04725")
ca=page.add(a,offset=(4 mm,10 mm))
page.add(text(content="(a) Bars, stacks and steps",font_family="DejaVu Sans",font_size=9 pt),target=ca.plot_top_left,offset=(0 mm,-12 mm))

b=plot(size=(104 mm,91 mm),plot_area=box(offset=(16 mm, 15 mm), size=(62 mm, 55 mm)),style=s,
 x=axis(label="Observation",range=(0,6),ticks=[0,2,4,6]),y=axis(label="Density",range=(0,0.5),ticks=[0,0.2,0.4]))
b.add_axis(name="cumulative",side= right,axis=axis(label="ECDF",range=(0,1),ticks=[0,0.5,1],line_color="#a04725"))
hist=b.hist(values=[0.4,0.8,1.1,1.2,1.6,2.2,2.3,2.8,3.1,3.8,4.1,5.4],bins=[0,1,2,3,4,6],stat= density,fill="#d9e5dd",border_color="#34705a",label="Density")
ecdf=b.ecdf(values=[0.4,0.8,1.1,1.2,1.6,2.2,2.3,2.8,3.1,3.8,4.1,5.4],y_axis="cumulative",color="#a04725",label="ECDF")
cb=page.add(b,offset=(90 mm,10 mm))
page.add(text(content="(b) Histogram and ECDF",font_family="DejaVu Sans",font_size=9 pt),target=cb.plot_top_left,offset=(0 mm,-12 mm))

c=plot(size=(88 mm,91 mm),plot_area=box(offset=(20 mm, 15 mm), size=(62 mm, 55 mm)),style=s,
 x=axis(range=(0,4),ticks=[1,2,3],tick_text=["Box","KDE","Constant"]),y=axis(label="Observation",range=(0,11),ticks=[0,5,10]))
box=c.boxplot(values=[1,2,2,3,3,4,5,10],position=1,data_width=0.65,fill="#e0e6eb",border_color="#264b69",label="R-7 / 1.5 IQR")
violin=c.violin(values=[1,1.5,2,2.2,2.4,3,3.5,4.8,5],position=2,data_width=0.75,fill="#e8d8d1",border_color="#a04725",label="Gaussian KDE")
c.violin(values=[3,3,3],position=3,data_width=0.65,color="#34705a")
cc=page.add(c,offset=(179 mm,10 mm))
page.add(text(content="(c) Box and violin",font_family="DejaVu Sans",font_size=9 pt),target=cc.plot_top_left,offset=(0 mm,-12 mm))
page.add(legend(layers=[bar,hist,ecdf,box,violin],columns=5,gap=3 mm,background="none",sample_width=5 mm,sample_gap=2 mm),offset=(25 mm,105 mm))
# END DEMO
```

![statistics.lay preview](../../site/media/plot-statistics-960.webp)

Source · [statistics.lay](../../examples/plot/statistics.lay)

<!-- /example -->

Bar width is not mm and differs from physical stroke width. Category positions, sorting and stacking are not inferred. Negative values can fall below baseline; log axes still require positive values.

## Parameters

| Parameter | Purpose | Default or requirement |
| --- | --- | --- |
| `data_width` | Bar width in data units | 0.8 |
| `baseline` | Bar baseline | 0 |
| `where` | Step placement | post |

## Common usage

Bar positions, width and baseline use data units. Group bars with explicit positions and stack them using baseline. step uses pre/mid/post placement and preserves input order.

[Complete parameters and rules](plot-reference.en.md)

## Read a signed stack

In the left panel of the composition, positions 1 through 4 stand for A through D. A has base height 2 and an additional layer of height 1. Its upper layer therefore spans y = 2 to 3. B has a single value of −1 and extends below the zero line. To omit B from the upper layer, omit its entry from all three lists in that layer: `positions`, `values` and `baseline`. The remaining entries stay paired by position.

For two bars side by side, place their centers at `x − 0.2` and `x + 0.2` around each category tick `x`. With `data_width=0.35`, the bars leave a gap of 0.05 data units. Resizing the data rectangle changes the physical width of both the bars and the gap through the horizontal axis mapping.

## Limits and related topics

[Lines and scatter](line-scatter.en.md) · [Error bars and bands](line-scatter.en.md#uncertainty) · [Heatmaps and contours](heatmaps.en.md) · [Multiple axes and breaks](multi-axes.en.md)
