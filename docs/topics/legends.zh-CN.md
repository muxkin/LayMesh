# 图例与共享色标

图例解释离散系列，色标解释数值颜色映射。图层 label 生成图例项目；color_scale 把同一数值规则共享给散点、热图、等高线和独立 colorbar。

<!-- example:examples/manual/color_scale.lay -->

```lay
# Minimal complete example: color_scale
page=canvas(size=(100mm,75mm),background="#ffffff")
s=color_scale(norm=linear,vmin=0,vmax=5,cmap=["#ffffff90","#087f8c"])
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.scatter(x=[0,1,2,3],y=[1,2,4,3],c=[0,2,4,5],color_scale=s)
page.add(p,offset=(7mm,6mm))
```

![color_scale.lay 渲染结果](../../site/media/manual-color_scale-960.webp)

源码 · [color_scale.lay](../../examples/manual/color_scale.lay)

<!-- /example -->

p.legend/p.colorbar 是图表内部装饰；legend(layers=...) 和 colorbar(scale=...) 是可独立放置的素材。共享色标需要显式范围与同一配置对象，不能只选同名配色。

<!-- example:examples/plot/shared-colors.lay -->

```lay
# BEGIN DEMO
# One physical color scale for nonuniform cells, contours and point colors.
page=canvas(size=(256 mm,132 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt)
colors=color_scale(norm= centered,vmin=-2,vmax=2,center=0,cmap=["#264b69","#f4f3ef","#a04725"])
a=plot(size=(82 mm,92 mm),plot_area=box(offset=(16 mm, 18 mm), size=(60 mm, 54 mm)),style=s,x=axis(label="x",range=(0,4),ticks=[0,2,4]),y=axis(label="y",range=(0,4),ticks=[0,2,4]))
a.heatmap(z=[[-2,-1,0,1],[-1,0,1,2],[0,1,2,1],[1,2,1,0]],x_edges=[0,0.5,1.5,3,4],y_edges=[0,1,2.5,3,4],color_scale=colors)
ca=page.add(a,offset=(2 mm,5 mm))
page.add(text(content="(a) Nonuniform cells",font_family="DejaVu Sans",font_size=9 pt),target=ca.plot_top_left,offset=(0 mm,-12 mm))
b=plot(size=(82 mm,92 mm),plot_area=box(offset=(16 mm, 18 mm), size=(60 mm, 54 mm)),style=s,x=axis(label="x",range=(0,4),ticks=[0,2,4]),y=axis(label="y",range=(0,4),ticks=[0,2,4]))
b.contourf(z=[[-2,-1,0,1,2],[-1,0,1,2,1],[0,1,2,1,0],[1,2,1,0,-1],[2,1,0,-1,-2]],x=[0,1,2,3,4],y=[0,1,2,3,4],levels=[-2,-1,0,1],color_scale=colors)
b.contour(z=[[-2,-1,0,1,2],[-1,0,1,2,1],[0,1,2,1,0],[1,2,1,0,-1],[2,1,0,-1,-2]],levels=[-1,0,1],color="#555555",line_width=0.3 pt)
cb=page.add(b,offset=(83 mm,5 mm))
page.add(text(content="(b) Grid contours",font_family="DejaVu Sans",font_size=9 pt),target=cb.plot_top_left,offset=(0 mm,-12 mm))
c=plot(size=(82 mm,92 mm),plot_area=box(offset=(16 mm, 18 mm), size=(60 mm, 54 mm)),style=s,x=axis(label="x",range=(0,4),ticks=[0,2,4]),y=axis(label="y",range=(0,4),ticks=[0,2,4]))
c.scatter(x=[0.5,1,1.5,2,2.5,3,3.5],y=[1,3,2,1,3,2,3],c=[-2,-1,0,1,2,1,-1],color_scale=colors,marker_size=[2 mm,3 mm,4 mm,5 mm,6 mm,4 mm,3 mm],opacity=[1,1,0.7,1,1,0.7,1],marker_border_color="#444444",marker_border_width=0.2 mm)
cc=page.add(c,offset=(164 mm,5 mm))
page.add(text(content="(c) Color, size, opacity",font_family="DejaVu Sans",font_size=9 pt),target=cc.plot_top_left,offset=(0 mm,-12 mm))
page.add(colorbar(scale=colors,orientation= horizontal,length=92 mm,ticks=[-2,-1,0,1,2],label=formula(source=r"\Delta E\;(\mathrm{eV})",font_size=9 pt),style=s),offset=(76 mm,101 mm))
# END DEMO
```

![shared-colors.lay 渲染结果](../../site/media/plot-shared-colors-960.webp)

源码 · [shared-colors.lay](../../examples/plot/shared-colors.lay)

<!-- /example -->

color_scale 与图层私有 cmap/vmin/vmax 不能同时指定。连续色标按 RGB 插值并处理 alpha。独立图例中的图层应来自当前作品的有效图表。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `color_scale` | 共享颜色映射 | 显式复用同一对象 |
| `orientation` | 色标方向 | vertical / horizontal |
| `length` | 色标物理长度 | 正长度 |

## 常见用法

`color_scale` 的连续模式为 `linear/log/symlog/centered`，必须指定有限递增的 `vmin/vmax`。log 的范围及有效颜色数据必须为正；symlog 接受正的 `constant`；centered 的 `center` 必须严格位于范围内。离散模式用 `norm="boundary",boundaries=[...]`，不用 vmin/vmax，边界值进入右侧区间，最终端点仍属于最后一段。

`cmap` 可为现有七种配色或至少两种 `#RGB/#RRGGBB` 组成的序列。连续序列使用 RGB 线性插值，离散序列按分段取色；缺失透明，范围外默认钳制，可用 `under/over` 指定颜色。热图、散点、等高线和色标复用同一个标尺。旧热图 `cmap/vmin/vmax` 仍使用图层私有线性标尺，与 `color_scale` 同时指定报错。

独立装饰是可重复放置的素材，支持 page/group.add 的锚点、物理偏移、旋转和缩放；不预留图表空间、不移动面板。图例按显式图层顺序排列，重复标签不合并，空标签及热图不列入图例。支持富文本 title、columns、font_size、background、frame、sample_width、sample_gap、gap、padding；可给 `style=plot_style(...)`，默认继承第一个图层的图表样式。

独立色标必须给 scale 和物理 length，默认 vertical、thickness=3 mm；支持 ticks/format/notation/exponent/exponent_offset/label/label_offset/style。其素材外框包含完整文字，add 的 top_left 对齐的是测量后的素材边界。普通字符串继承样式，明确设置的文字或公式样式保持不变。

局部 `p.legend(...)` 使用同样图例选项；`p.colorbar(layer,...)` 可以绑定本图热图或任何带颜色标尺的图层，每图仍最多一个。其四侧/手动位置规则保留，额外支持独立 `label_offset`。共享色标无需绑定图表；横向从左到右、纵向从下到上增加，刻度与颜色使用相同归一化。

## 限制与相关主题

[数据输入与缺失值](data.zh-CN.md) · [绘图区与物理尺寸](plot-area.zh-CN.md) · [坐标轴与刻度](axes.zh-CN.md) · [标签与科学计数法](axes.zh-CN.md#labels) · [数据锚点与标注](annotations.zh-CN.md)
