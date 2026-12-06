# 双栏四面板图

在同一张 178 × 122 mm 图版上比较四种条件的时间序列。每个点都来自示例 CSV 的一行。四个面板使用相同的数据范围和绘图矩形，曲线的斜率可以直接比较。

<!-- example:examples/recipes/multipanel/figure.lay -->

```lay
from "./panel.lay" import response, label, badge

# Four illustrative isothermal series, prepared at a double-column width (178 × 122 mm).
page = canvas(name="Fraction versus holding time", size=(178 mm, 122 mm), background="#ffffff")
data = table(src="fraction.csv")
t = data["minute"]
blue = "#0072B2"
orange = "#C84B11"
teal = "#008B74"
purple = "#5B4B8A"

# Gaps are measured between data rectangles (62 × 35 mm) on the finished page.
dx = 25 mm
dy = 23 mm
a = page.add(response(t, data["A"], data["A_sd"], blue), anchor=plot_top_left, offset=(18 mm, 11 mm))
b = page.add(response(t, data["B"], data["B_sd"], orange), anchor=plot_top_left,
             target=a.plot_top_right, offset=(dx, 0 mm))
c = page.add(response(t, data["C"], data["C_sd"], teal), anchor=plot_top_left,
             target=a.plot_bottom_left, offset=(0 mm, dy))
d = page.add(response(t, data["D"], data["D_sd"], purple), anchor=plot_top_left,
             target=c.plot_top_right, offset=(dx, 0 mm))

page.add(label("(a)  Condition A (600 K)"), anchor=bottom_left, target=a.plot_top_left, offset=(0 mm, -2 mm))
page.add(label("(b)  Condition B (640 K)"), anchor=bottom_left, target=b.plot_top_left, offset=(0 mm, -2 mm))
page.add(label("(c)  Condition C (680 K)"), anchor=bottom_left, target=c.plot_top_left, offset=(0 mm, -2 mm))
page.add(label("(d)  Condition D (720 K)"), anchor=bottom_left, target=d.plot_top_left, offset=(0 mm, -2 mm))

page.add(badge("$t_{1/2} = 15.6\ \mathrm{min}$"), anchor=top_left, target=a.plot_top_left, offset=(2 mm, 1.8 mm))
page.add(badge("$t_{1/2} = 9.3\ \mathrm{min}$"), anchor=top_left, target=b.plot_top_left, offset=(2 mm, 1.8 mm))
page.add(badge("$t_{1/2} = 6.4\ \mathrm{min}$"), anchor=top_left, target=c.plot_top_left, offset=(2 mm, 1.8 mm))
page.add(badge("$t_{1/2} = 4.3\ \mathrm{min}$"), anchor=bottom_right, target=d.plot_bottom_right, offset=(-2 mm, -1.8 mm))
```

![figure.lay 渲染结果](../../site/media/recipes-multipanel-figure-960.webp)

源码 · [figure.lay](../../examples/recipes/multipanel/figure.lay) · 依赖 · [fraction.csv](../../examples/recipes/multipanel/fraction.csv), [panel.lay](../../examples/recipes/multipanel/panel.lay)

<!-- /example -->

## 先定数据区域，再放置面板

这个项目有三份输入。入口文件决定版面，`panel.lay` 定义 `response()` 和标签函数，`fraction.csv` 保存四组示例数据。将整组文件放在一个目录，修改一列数据就能更新对应面板。

| 项目 | 本例尺寸 | 影响范围 |
| --- | --- | --- |
| 画布 | 178 × 122 mm | 论文中的整张图 |
| 单个图表外框 | 80 × 56 mm | 刻度、轴标题和数据矩形的可用空间 |
| `plot_area` | 62 × 35 mm | 从 0 至 20 min、从 0 至 1 的数据域 |
| 列间距、行间距 | 25 mm、23 mm | 相邻数据矩形的边缘距离 |

先把 (a) 的 `plot_top_left` 放在页面的 (18 mm, 11 mm) 处。再将 (b) 的同一锚点放到 (a) 的 `plot_top_right` 右侧。第二行同理，以 (a) 的 `plot_bottom_left` 为基准向下排。更改横轴标题长度后，上下两行仍共享数据区域的左边界。

## 改成自己的实验

1. 以采样时间替换 `minute` 列，将对应的四个响应列传给 `response()`。时间是以 min 表示的数值。
2. 如果改用其他物理量，在模块中一起更改轴标题、单位、范围和刻度。四张图从同一个函数取得这些值。
3. 调整 `dx` 和 `dy`，为最长的轴标题留出空间。标签函数统一把面板字母放在数据区左上方。
4. 把数据系列和图例加到 `response()` 中，再放置图表。已放置的图表会对后续系列修改返回 `E_PLOT`。

## 核对成稿尺寸

从仓库根目录运行以下命令。检查 JSON 的 `page` 和 `plots`，确认页面宽度为 178 mm、包含四个图表。打开 PDF，按期刊的实际栏宽查看数字、标记和面板间的留白。

```sh
laymesh inspect examples/recipes/multipanel/figure.lay --json
laymesh render examples/recipes/multipanel/figure.lay -o multipanel.pdf
```

[绘图区与边距](plot-area.zh-CN.md) · [绘图接口](interface-reference.zh-CN.md#plot)
