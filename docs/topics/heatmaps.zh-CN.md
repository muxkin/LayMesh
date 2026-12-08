# 热图与等高线

heatmap 表示单元格数值，contour 表示采样场等值线，contourf 填充等值区间。它们均要求规则的二维矩阵，但边缘坐标和采样坐标含义不同。

<!-- example:examples/manual/plot-heatmap.lay -->

```lay
# Minimal complete example: plot.heatmap
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.heatmap(z=[[1,2,3],[2,4,2],[1,3,1]],extent=(0,4,0,5),origin=lower)
page.add(p,offset=(7mm,6mm))
```

![plot-heatmap.lay 渲染结果](../../site/media/manual-plot-heatmap-960.webp)

源码 · [plot-heatmap.lay](../../examples/manual/plot-heatmap.lay)

<!-- /example -->

用共享 color_scale 让热图与等高线采用相同颜色规则。x_edges/y_edges 定义热图边缘，contour 的 x/y 定义采样坐标；非均匀轴或断轴采用矢量单元格保证映射。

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

levels 必须递增，等高线至少 2×2。矩阵缺失区域不自动插值，散点不自动变成网格。坐标列表与 extent 互斥；行长不一致报错。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `z` | 二维数据矩阵 | 等长行 |
| `x_edges / y_edges` | 单元格边界 | 严格递增；与 extent 二选一 |
| `levels` | 等高线级别 | 严格递增 |

## 常见用法

`color_scale` 的连续模式为 `linear/log/symlog/centered`，必须指定有限递增的 `vmin/vmax`。log 的范围及有效颜色数据必须为正；symlog 接受正的 `constant`；centered 的 `center` 必须严格位于范围内。离散模式用 `norm="boundary",boundaries=[...]`，不用 vmin/vmax，边界值进入右侧区间，最终端点仍属于最后一段。

`cmap` 可为全部 [Matplotlib 3.11.2 预设](#cmaps)、不可变的 `cmap(...)` 对象，或至少两种颜色组成的自定义序列。连续序列使用 RGB 线性插值，离散序列按分段取色；缺失透明，范围外默认钳制，可用 `under/over` 指定颜色。热图、散点、等高线和色标复用同一个标尺。旧热图 `cmap/vmin/vmax` 仍使用图层私有线性标尺，与 `color_scale` 同时指定报错。

散点 `c` 与 `marker_fill` 二选一，c 必须与 x/y 等长；`marker_size` 可为等长物理长度列表，opacity 可为等长的 0–1 数组。描边仍包含在每个标记最终外框内。逐点大小与透明度在图例中用图层的标量默认样本表示；数值颜色对应的含义用色标表达。

热图 `x_edges/y_edges` 是严格递增的单元格边界，长度分别为列数加一/行数加一，与 `extent` 冲突。未指定的方向仍采用默认均匀边界。非线性空间轴、独立断轴或非均匀边界使用逐格矢量几何保证准确映射；原有均匀线性热图保留 raster 默认输出路径。

`contour/contourf` 接受至少 2×2 的规则矩阵和显式递增 `levels`。x/y 是与列/行等长的采样点坐标；省略时默认 `0..列数-1`、`0..行数-1`，或使用 `extent` 的采样点端点。x/y 与 extent 二选一。采用 [D3 contour](https://d3js.org/d3-contour/contour) 并把 `(i+0.5,j+0.5)` 校正到实际采样坐标，支持非均匀采样间距。含缺失顶点的网格单元留空，不对散乱点插值。

填充级别定义区间的下限：小于首级别的区域空缺，最高级别向上延伸。相邻超水平集合相减形成互不叠加的色带，透明度不会因嵌套区域重复累积。contourf 未给标尺时按有限数据范围创建私有 viridis 标尺；contour 未给标尺时用图层单色。

## 限制与相关主题

[折线与散点](line-scatter.zh-CN.md) · [误差棒与填充带](line-scatter.zh-CN.md#uncertainty) · [柱图与阶梯](bars.zh-CN.md) · [多轴与断轴](multi-axes.zh-CN.md)

<a id="cmaps"></a>

## 颜色映射与预设

cmap 是不可变命名配色对象，palette 返回可直接用于循环或 plot_style 的颜色列表。预设使用 Matplotlib 3.11.2 原生颜色表，普通运行无需 Matplotlib。

<!-- example:examples/manual/cmaps.lay -->

```lay
# Preset discovery, sampling, colors and immutable reversal.
page=canvas(size=(100mm,60mm),background="#ffffff")
cm=cmap("viridis")
names=cmap_names(category="sequential")
colors=cm.colors(8)
reverse=cm.reversed()
accent=cm.sample(0.5)
cycle=palette("tab10",8)
for i,color in enumerate(colors) {
 page.add(rect(size=(10mm,12mm),fill=color),offset=(10mm+i*10mm,8mm))
 page.add(rect(size=(10mm,12mm),fill=reverse.sample(i/7)),offset=(10mm+i*10mm,24mm))
 page.add(rect(size=(10mm,8mm),fill=cycle[i]),offset=(10mm+i*10mm,40mm))
}
```

![cmaps.lay 渲染结果](../../site/media/manual-cmaps-960.webp)

源码 · [cmaps.lay](../../examples/manual/cmaps.lay)

<!-- /example -->

按 cmap_names() 遍历全部预设；分类配色按原始顺序取色，连续配色均匀采样，循环配色避开重复端点。共享 color_scale 保持数据图层和色标一致。

名称区分大小写，支持原生别名与 _r；rdbu 是 RdBu 的兼容别名。n 为 0–10,000 的整数，位置 t 必须有限，范围外钳制。原有配色已统一为 Matplotlib 颜色，部分旧输出会变化。

名称区分大小写，接受 Matplotlib 原生别名和 `_r` 名称；`rdbu` 对应 `RdBu`。`cmap_names()` 返回 87 种独立预设，`reversed=true` 返回 174 个独立及反向名称；全部上游注册别名仍可直接使用。

`cmap("viridis")` 返回不可变配色对象，`.sample(t)` 将有限位置钳制到 0–1，`.colors(n)` 返回保留颜色类型的列表，`.reversed()` 返回独立反向对象。`palette("tab10")` 等价于 `cmap("tab10").colors()`。

连续与发散配色均匀采样，单色取中点；循环配色采样 `[0, 1)`，避免重复端点。分类配色按原始颜色顺序取色，数量超过原始长度后轮换。省略或传入 null 的 n 使用原生颜色表长度，n=0 返回空列表，其他 n 须为 0–10,000 的整数。

```lay fragment
cm = cmap("coolwarm")
scale = color_scale(norm="centered", vmin=-2, vmax=2, center=0, cmap=cm)
style = plot_style(colors=palette("tab10"))
```

同一个 color_scale 可供热图、填充等高线、数值散点和色标共享。原有自定义颜色列表仍按 RGB 和透明度插值；图层显式颜色优先于样式颜色轮换。

[字典循环绘图](../../examples/plot/dictionary-series.lay) · [共享色标](../../examples/plot/cmap-scales.lay) · [完整配色总览](../../examples/plot/cmap-presets.lay)

### 预设目录

| 类别 | 预设 |
| --- | --- |
| `sequential` | `magma`, `inferno`, `plasma`, `viridis`, `cividis`, `Blues`, `BuGn`, `BuPu`, `GnBu`, `Greens`, `Greys`, `OrRd`, `Oranges`, `PuBu`, `PuBuGn`, `PuRd`, `Purples`, `RdPu`, `Reds`, `Wistia`, `YlGn`, `YlGnBu`, `YlOrBr`, `YlOrRd`, `afmhot`, `autumn`, `bone`, `cool`, `copper`, `gist_heat`, `gray`, `hot`, `pink`, `spring`, `summer`, `winter` |
| `diverging` | `berlin`, `managua`, `vanimo`, `BrBG`, `PRGn`, `PiYG`, `PuOr`, `RdBu`, `RdGy`, `RdYlBu`, `RdYlGn`, `Spectral`, `bwr`, `coolwarm`, `seismic` |
| `cyclic` | `twilight`, `twilight_shifted`, `hsv` |
| `qualitative` | `Accent`, `okabe_ito`, `Dark2`, `Paired`, `Pastel1`, `Pastel2`, `Set1`, `Set2`, `Set3`, `tab10`, `tab20`, `tab20b`, `tab20c` |
| `misc` | `turbo`, `CMRmap`, `binary`, `brg`, `cubehelix`, `flag`, `gist_earth`, `gist_gray`, `gist_ncar`, `gist_rainbow`, `gist_stern`, `gist_yarg`, `gnuplot`, `gnuplot2`, `jet`, `nipy_spectral`, `ocean`, `prism`, `rainbow`, `terrain` |

### 兼容性与复现

颜色统一为 Matplotlib 3.11.2 的原生颜色表及反向表，并量化为 8 位 RGB；旧 cividis/RdBu 等输出可能变化。数据与上游源码哈希已保存，普通原生/WASM 构建无需 Python 或 Matplotlib。重新生成或校验时，安装可选的 `packaging/cmap-requirements.txt`，运行 `python scripts/build-cmaps.py`，校验时追加 `--check`。发行说明包含来源及 Matplotlib 许可证。
