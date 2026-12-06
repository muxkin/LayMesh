# 扩散机理示意图

用两个有色方框、双端点连接和一条矢量公式表示一维扩散。改变两个浓度区的间距后，连接线和通量标注会随之移动。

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
