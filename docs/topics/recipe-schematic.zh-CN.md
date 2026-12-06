# 扩散机理示意图

用两个有色方框、双端点连接和一条矢量公式表示一维扩散。改变两个浓度区的间距后，连接线和通量标注会随之移动。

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

![figure.lay 渲染结果](../../site/media/recipes-schematic-figure-960.webp)

源码 · [figure.lay](../../examples/recipes/schematic/figure.lay) · 依赖 · [theme.lcss](../../examples/recipes/schematic/theme.lcss)

<!-- /example -->

## 从物理含义确定几何关系

坐标 x 由左向右增加。左侧浓度高于右侧，因此浓度沿 x 方向的梯度为负。对于正的扩散系数 D，公式中的负号使通量指向右方。若交换两个浓度区，应同时重新确定箭头起点和终点。

| 变量或对象 | 修改位置 | 用途 |
| --- | --- | --- |
| `width`、`height`、`gap` | 入口开头 | 两个状态框的尺寸和间距 |
| `state`、`sink` | `theme.lcss` | 两个浓度区的填充和边框 |
| `start`、`end` | 连接线的放置调用 | 选择两个已经放置的实例及出入边 |
| `source` | `formula()` | 以 LaTeX 形式排版通量方程 |

## 保持连接和标注同步

用 `high.middle_right` 与 `low.middle_left` 作为端点，以毫米偏移给边框和箭头留出间隙。这里连接的是矩形直边的中点。换成斜边、圆形或不规则轮廓时，到路径上选取实际接触点，可参阅[轮廓定位](anchors.zh-CN.md)。

把文字对齐到已放置连接线的中心。尝试将 `gap` 缩小 6 mm，确认两端仍停在各自边框外，文字仍位于中间。长标签需要足够的间距，运行预览时按最终出版尺寸检查。

## 保存矢量图

从仓库根目录运行以下命令。SVG 或 PDF 适合单独插入论文；调整字号和边框时，修改原文件即可重复导出。

```sh
laymesh validate examples/recipes/schematic/figure.lay
laymesh render examples/recipes/schematic/figure.lay -o diffusion.svg
```

[公式排版](formulas.zh-CN.md) · [线段接口](interface-reference.zh-CN.md#line)
