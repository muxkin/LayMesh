# 折线与散点

line 连续连接有效点，scatter 只绘制标记。二者保留输入顺序，line 的 marker 可同时显示采样点；样式尺寸使用物理单位，与数据范围独立。

<!-- example:examples/manual/plot-line.lay -->

```lay
# Minimal complete example: plot.line
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.line(x=[0,1,2,3],y=[1,2,4,3],marker=circle)
page.add(p,offset=(7mm,6mm))
```

![plot-line.lay 渲染结果](../../site/media/manual-plot-line-960.webp)

源码 · [plot-line.lay](../../examples/manual/plot-line.lay)

<!-- /example -->

同一 x/y 可用浅色线连接并用不同标记强调点。scatter 的 c 配 color_scale 显示第三变量，marker_size 和 opacity 可以是与数据长度相同的列表。

<!-- example:examples/plot/line-scatter.lay -->

```lay
page = canvas(size=(220 mm, 68 mm), background="#ffffff")
style = plot_style(font_family="DejaVu Sans", font_size=9 pt)
# BEGIN DEMO
p = plot(size=(210 mm, 58 mm), plot_area=box(offset=(18 mm, 6 mm), size=(185 mm, 39 mm)),
         x=axis(label="Time (s)", range=(-0.15, 3.15), ticks=[0, 1, 2, 3]),
         y=axis(label="Signal", range=(0, 5)), style=style)
p.line(x=[0, 1, 2, 3], y=[1, 3, 2, 4], color="#1683e8", label="Experiment")
p.scatter(x=[0, 1, 2, 3], y=[1, 3, 2, 4], color="#1683e8", marker_size=2.4 mm)
p.legend(position= top_left)
page.add(p, offset=(5 mm, 5 mm))
# END DEMO
```

![line-scatter.lay 渲染结果](../../site/media/plot-line-scatter-960.webp)

源码 · [line-scatter.lay](../../examples/plot/line-scatter.lay)

<!-- /example -->

不自动排序 x。c 与 marker_fill 互斥，逐点数组长度须匹配；缺失点分断折线或跳过标记。marker 可用 circle/square/triangle/triangle_down/diamond/none。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `x / y` | 等长数据序列 | 必填 |
| `marker_size` | 标记物理尺寸 | 示例：2.4 mm |
| `label` | 图例文字 | 可选 |

## 常见用法

line 按输入顺序连接数据，不自动排序；scatter 单独绘制每个观测。两者可以叠加，使用相同坐标轴和颜色；缺失处折线断开，散点跳过。

[完整参数与规则](plot-reference.zh-CN.md)

## 限制与相关主题

[误差棒与填充带](#uncertainty) · [柱图与阶梯](bars.zh-CN.md) · [热图与等高线](heatmaps.zh-CN.md) · [多轴与断轴](multi-axes.zh-CN.md)

<a id="uncertainty"></a>

## 误差棒与填充带

errorbar 在采样点绘制 xerr/yerr 不确定度，band 在 x 对应的 lower/upper 之间填充。误差是数据单位，cap_size 和线宽是物理长度。

<!-- example:examples/manual/plot-errorbar.lay -->

```lay
# Minimal complete example: plot.errorbar
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.errorbar(x=[1,2,3],y=[1,3,2],yerr=[0.2,0.4,0.3])
page.add(p,offset=(7mm,6mm))
```

![plot-errorbar.lay 渲染结果](../../site/media/manual-plot-errorbar-960.webp)

源码 · [plot-errorbar.lay](../../examples/manual/plot-errorbar.lay)

<!-- /example -->

同一实验数据可组合半透明 band、中心折线及点误差。误差可对称或分别指定上下误差；上下界须与采样位置对应。

<!-- example:examples/plot/scientific.lay -->

```lay
page = canvas(size=(180 mm, 82 mm), background="#ffffff")
d = table(src="results.csv")
style = plot_style(font_family="DejaVu Sans", font_size=8 pt, line_width=0.6 pt)
p = plot(size=(80 mm, 65 mm), x=axis(label="Time (s)"), y=axis(label="Intensity"), style=style)
p.band(x=d["time"], lower=d["lower"], upper=d["upper"], color="#0072B2")
p.line(x=d["time"], y=d["signal"], color="#0072B2", label="Experiment")
p.scatter(x=d["time"], y=d["signal"], color="#0072B2", marker_size=3 pt)
p.errorbar(x=d["time"], y=d["signal"], yerr=d["error"], color="#0072B2")
p.hline(y=2, color="#777777", line_dash=[2 pt, 2 pt], label="Reference")
p.legend(position= top_left)
left = page.add(p, target=page.top_left, offset=(7 mm, 6 mm))
h = plot(size=(80 mm, 65 mm), x=axis(label="x"), y=axis(label="y"), style=style)
heat = h.heatmap(z=[[1,2,3,4],[2,4,6,5],[3,6,9,6],[4,5,6,4]], extent=(0,4,0,4), origin= lower, cmap="viridis")
h.colorbar(heat, label="Value")
right = page.add(h, target=left.top_right, offset=(6 mm, 0 mm))
page.add(text(content="(a)", font_family="DejaVu Sans", font_size=9 pt), target=left.top_left)
page.add(text(content="(b)", font_family="DejaVu Sans", font_size=9 pt), target=right.top_left)
```

![scientific.lay 渲染结果](../../site/media/plot-scientific-960.webp)

源码 · [scientific.lay](../../examples/plot/scientific.lay) · 依赖 · [results.csv](../../examples/plot/results.csv)

<!-- /example -->

误差不能为负，数组长度必须相同。断轴或投影裁剪不会制造新的误差端帽；缺失输入保留诊断。不要把上下界误传成误差幅度。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `yerr / xerr` | 误差范围 | 与观测匹配 |
| `lower / upper` | 填充上下界 | 与 x 等长 |

### 常见用法

误差棒表达每个观测的不确定度；band 用 lower/upper 表达连续区间。示例左侧同时包含折线、散点、填充带、误差棒和参考线，右侧展示热图。

[完整参数与规则](plot-reference.zh-CN.md)

### 限制与相关主题

[折线与散点](line-scatter.zh-CN.md) · [柱图与阶梯](bars.zh-CN.md) · [热图与等高线](heatmaps.zh-CN.md) · [多轴与断轴](multi-axes.zh-CN.md)
