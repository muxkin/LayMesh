# 数据锚点与标注

数据锚点把原始数据数值转换到实例坐标。chart.data(x=...,y=...) 可以定位文字和连接线，跟随轴变换、实例旋转和组缩放。hline/vline 则在数据区内画参考线。

<!-- example:examples/manual/instance-data.lay -->

```lay
# Minimal complete example: instance.data
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.scatter(x=[1,2,3],y=[1,3,2])
chart=page.add(p,offset=(7mm,6mm))
page.add(text("Peak"),target=chart.data(x=2,y=3),anchor=bottom_center,offset=(0mm,-2mm))
```

![instance-data.lay 渲染结果](../../site/media/manual-instance-data-960.webp)

源码 · [instance-data.lay](../../examples/manual/instance-data.lay)

<!-- /example -->

把文字自身 bottom_center 对齐数据点，再使用物理 offset 留空。命名轴数据锚点可指定 x_axis/y_axis，适合将副轴曲线与注释一起复用。

<!-- example:examples/plot/annotations.lay -->

```lay
# The data rectangle stays 88 x 55 mm, with its top-left corner at (26, 20) mm.
page = canvas(size=(135 mm, 100 mm), background="#ffffff")
style = plot_style(font_family="DejaVu Sans", font_size=8 pt, line_width=0.6 pt)
p = plot(size=(120 mm, 84 mm), plot_area=box(offset=(18 mm, 8 mm), size=(88 mm, 55 mm)),
         x=axis(label="Time (s)", range=(0, 10)),
         y=axis(label="Intensity (a.u.)", range=(0, 1.2), format=".1f"), style=style)
p.line(x=[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
       y=[0.15, 0.2, 0.35, 0.68, 0.95, 0.78, 0.48, 0.3, 0.22, 0.18, 0.15])
p.scatter(x=[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
          y=[0.15, 0.2, 0.35, 0.68, 0.95, 0.78, 0.48, 0.3, 0.22, 0.18, 0.15],
          color="#0072B2", marker_size=3 pt)
p.hline(y=0.5, color="#999999", line_dash=[2 pt, 2 pt])

# Outer dimensions may change; this placement pins the data origin on the page.
chart = page.add(p, anchor= plot_top_left, target=page.top_left, offset=(26 mm, 20 mm))

# Only this coordinate depends on the data. The arrow and label offsets use mm.
peak = chart.data(x=4, y=0.95)
pointer = page.add(line(end_head=head(), dx=-12 mm, dy=10 mm, line_color="#333333", line_width=0.5 pt),
                   anchor= end, target=peak)
page.add(text(content="Peak", font_family="DejaVu Sans", font_size=8 pt),
         anchor=bottom_left, target=pointer.start, offset=(1 mm, -1 mm))
page.add(text(content="Threshold", font_family="DejaVu Sans", font_size=7 pt, color="#666666"),
         anchor=bottom_right, target=chart.data(x=10, y=0.5), offset=(-2 mm, -1 mm))
page.add(text(content="Fixed data area, editable annotations", font_family="DejaVu Sans", font_size=10 pt),
         target=chart.plot_top_left, offset=(0 mm, -13 mm))
```

![annotations.lay 渲染结果](../../site/media/plot-annotations-960.webp)

源码 · [annotations.lay](../../examples/plot/annotations.lay)

<!-- /example -->

普通素材 p 不是已放置图表；应使用 chart=page.add(p) 的返回值。断轴隐藏区的数据锚点报错，越界不会被偷偷夹到边缘。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `data(x=..., y=...)` | 数据坐标定位 | 使用原始数据单位 |
| `plot_*` | 绘图区九点锚点 | 随实例变换 |

## 常见用法

`plot_area=box(offset=(左,上), size=(宽,高))` 的四个值都是物理长度，相对于图表外框。左、上非负，宽、高为正，边界须为有限值；超出 `size` 时给出警告并保留设置。它与固定四边 `margins` 的区别是：覆盖外框 `size=(width, height)` 时，绘图区位置和尺寸仍固定，只有外围空间改变。字号、刻度、轴标签、图例或色标的修改也不会挤压绘图区；空间不足会报带源码位置的 `W_PLOT_LAYOUT` 并继续出图。锁定模式下，轴标签和色标标签随各自坐标轴定位，不会漂到扩大的外框边缘。

- `chart.data(x=..., y=...)` 返回已放置图表实例的数据锚点。x/y 是有限、无单位的数值，支持线性轴、正值对数轴和自动范围。锚点按该实例最终绘图区计算，不改变数据范围；修改轴范围并重新编译后，标注仍对应同一数据值。端点允许使用，超出轴范围报错，不静默钳制。
- 标注的 `offset` 是同一容器中的物理位移。可以把文字移到绘图区外；文字、箭头等是独立页面元素，不受数据层裁剪，也不自动避让或计入图表外框。
- 图表实例有九个绘图区锚点：`plot_top_left/plot_top_center/plot_top_right`、`plot_middle_left/plot_center/plot_middle_right`、`plot_bottom_left/plot_bottom_center/plot_bottom_right`。可作为 `target=chart.plot_top_left`，也可用字符串 `anchor="plot_top_left"` 将数据区域直接定位到页面。
- `anchor="start"/"end"` 可定位线段和箭头端点；`pointer.start/end` 可继续放置文字。绘图区和端点锚点随实例旋转；原有九个外框锚点仍取旋转后的轴对齐外接框。新增锚点名须在 `anchor` 中加引号，没有新增保留字。
- 目标与标注必须位于同一画布或组内。图表及标注一同放入 group 后，整体缩放和旋转会同步作用于两者；此时物理尺寸也按已有 group 规则缩放。每个图表实例均可单独定位和微调。

数据值、绘图区锚点和物理偏移可以直接组合。`anchor` 指所放元素自身的对齐点，`target` 指目标位置；示例中的位移沿页面坐标方向，而非图表旋转后的局部方向。

[可编辑源码](../../examples/plot/annotations.lay) · [SVG](../../examples/plot/annotations.svg) · [PDF](../../examples/plot/annotations.pdf)。示例绘图区为 **88 × 55 mm**，左上角固定在页面 **(26, 20) mm**；峰值箭头、阈值文字和标题分别放置。

## 将峰值标签与测量点一起移动

最小示例中的标签使用 `chart.data(x=2,y=3)` 作为目标。它的底边中心对齐该位置，随后沿页面竖直方向上移 2 mm。坐标范围改变时，数据位置按新轴域重新映射，而这段间距仍为 2 mm。

替换观测数组时，把标注的 x、y 值也从同一行测量记录读取。单独修改散点数组不会寻找新的最大值。若图中还显示另一纵轴，可从本页的命名轴和数据锚点写法查选定轴，并在定位前检查该点处于可见数据域。

## 限制与相关主题

[数据输入与缺失值](data.zh-CN.md) · [绘图区与物理尺寸](plot-area.zh-CN.md) · [坐标轴与刻度](axes.zh-CN.md) · [标签与科学计数法](axes.zh-CN.md#labels) · [图例与共享色标](legends.zh-CN.md)
