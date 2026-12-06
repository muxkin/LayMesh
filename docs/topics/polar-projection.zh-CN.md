# 极坐标与雷达

polar 用角度 theta 和半径 r 表示数据。它的默认 0° 朝右、正方向逆时针，与页面线段 angle 的顺时针 y 向下约定不同；angle_unit 决定数据角度单位。

<!-- example:examples/manual/plot.lay -->

```lay
# Minimal complete example: plot
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.line(x=[0,1,2,3],y=[1,2,4,3],label="Signal")
page.add(p,offset=(7mm,6mm))
```

![plot.lay 渲染结果](../../site/media/manual-plot-960.webp)

源码 · [plot.lay](../../examples/manual/plot.lay)

<!-- /example -->

设置 theta_zero、theta_direction、inner_radius 可形成仪表或环形图。wrap=shortest 跨周期走最短方向，raw 保留角度差；interpolation=polar 与 chord 分别在数据与页面中连接。

<!-- example:examples/plot/polar-directions.lay -->

```lay
# BEGIN DEMO
page=canvas(size=(205 mm,120 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt,grid_color="#dddddd")
p=plot(projection= polar,size=(98 mm,100 mm),plot_area=box(offset=(18 mm, 18 mm), size=(62 mm, 62 mm)),style=s,
       theta=axis(ticks=[0,90,180,270],grid= major),r=axis(range=(0,5),ticks=[1,3,5],grid= major,tick_font_size=6 pt))
a=p.line(theta=[0,45,90,135,180,225,270,315],r=[4.5,3,1.6,2.5,4,2.8,1.3,3.4],closed=true,marker= diamond,marker_size=1.7 mm,color="#264b69",label="Response")
p.line(theta=[350,10],r=[4,4],color="#b65337",line_width=0.6 mm,label="350 to 10 degrees")
p.scatter(theta=[180],r=[-4.5],marker= circle,marker_size=3 mm,marker_fill="none",marker_border_color="#b65337",marker_border_width=0.3 mm)
c=page.add(p,offset=(3 mm,4 mm))
page.add(text(content="(a) Directional response",font_family="DejaVu Sans",font_size=9 pt),target=c.plot_top_left,offset=(-4 mm,-15 mm))
page.add(text(content="Peak",font_family="DejaVu Sans",font_size=7 pt),target=c.data(theta=0,r=4.5),offset=(-12 mm,-6 mm))
q=plot(projection= polar,size=(98 mm,100 mm),plot_area=box(offset=(18 mm, 18 mm), size=(62 mm, 62 mm)),style=s,theta_zero=90 deg,theta_direction="cw",
       theta=axis(ticks=[0,90,180,270],tick_text=["N","E","S","W"],grid= major),r=axis(range=(0,5),ticks=[1,3,5],grid= major,tick_font_size=6 pt))
q.line(theta=[0,45,90,135,180,225,270,315],r=[4.5,3,1.6,2.5,4,2.8,1.3,3.4],closed=true,marker= diamond,marker_size=1.7 mm,color="#264b69")
d=page.add(q,offset=(103 mm,4 mm))
page.add(text(content="(b) North / clockwise",font_family="DejaVu Sans",font_size=9 pt),target=d.plot_top_left,offset=(-4 mm,-15 mm))
page.add(legend(layers=[a],style=s),offset=(12 mm,103 mm))
page.add(text(content="Negative radius: same point after a half-turn (warning can be hidden).",font_family="DejaVu Sans",font_size=7 pt),offset=(53 mm,107 mm))
# END DEMO
```

![polar-directions.lay 渲染结果](../../site/media/plot-polar-directions-960.webp)

源码 · [polar-directions.lay](../../examples/plot/polar-directions.lay)

<!-- /example -->

负半径按角度加半圈后取绝对值，并发出警告；对数径向轴要求正值。plot_* 仍指投影矩形，实际角度轴线应通过 axes 的 spine 查询。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `plot_area` | 投影所在矩形 | 圆心在矩形中心 |
| `theta / r` | 角度与半径轴 | 原始数据单位 |

## 常见用法

[完整源码](../../examples/plot/polar-directions.lay)。右图采用北向零度、顺时针方向；左图圆圈使用负半径，与反向半周的正半径点重合，产生可隐藏的预期警告。

| 设置 | 默认及行为 |
| --- | --- |
| `projection` | `cartesian`；新增 `polar` 和 `radar` |
| `angle_unit` | `deg`；可选 `rad`，控制无单位角数据、范围、刻度、误差和柱宽 |
| `theta_zero` | `0 deg`，从页面向右方向逆时针旋转的角度；例如 `90 deg` 指向上方 |
| `theta_direction` | `ccw`；可选 `cw` |
| `theta=axis(...)` | 线性角轴，默认整圆；显式递增范围不超过一周，跨零度扇区写作 `(300,420)` |
| `r=axis(...)` | 线性、log 或 symlog，支持反向、字号、颜色、富文本、科学计数法及独立偏移；范围非负，log 范围为正 |
| `r_label_angle` | `22.5 deg`，径向轴及其刻度所在角方向，跟随零度位置和方向 |
| `inner_radius` | `0 mm`；可设物理内孔，须小于外半径；径向范围映射到内外半径之间 |
| `wrap` | 曲线默认 `shortest`；350→10 沿短角路径，恰好半周保留原差值方向；`raw` 保留数值角度差，适用于多圈 |
| `interpolation` | 默认 `polar`，在角度/半径空间插值后投影；`chord` 直接连接投影端点 |
| `closed` | 普通曲线默认 false；设 true 连接末端与起点 |

`theta/r` 的 range、ticks 和数据使用无单位数值，单位由 `angle_unit` 解释；`theta_zero/r_label_angle` 使用现有 `deg` 物理角度语法。角刻度默认显示度数，弧度显示数值；需要 π 分数可用 `tick_text` 配合公式。未指定径向范围时线性尺度从零开始，log 使用有效半径的正值范围。

`a.data(theta=...,r=...)` 使用原始值，超出扇区或径向范围时报错。`a.plot_*` 九个锚点仍引用绘图区矩形；`a.axis(name="theta|r",anchor="start|center|end")` 引用外圆弧或径向射线，center 为物理弧长/径向长度的中点。随后再执行图表旋转、组缩放和容器偏移。

负半径按 `(theta+半周, abs(r))` 投影，发出 `W_POLAR_NEGATIVE_RADIUS`；不修改输入数组。连续路径在原始半径过零处切分，误差端帽只画在真实且可见的端点。对数半径不接受实际零值；零基线和跨零误差区间先裁剪再取对数。圆弧和投影曲线的局部细分误差上限为 0.001 mm，锚点使用解析坐标。

## 限制与相关主题

[极坐标图层](#polar-layers) · [雷达图](#radar)

<a id="polar-layers"></a>

## 极坐标图层

极坐标图层沿用折线、散点、误差、柱图与场图 API，x/y 对应 theta/r。误差和柱宽仍以角度或半径数据单位解释，描边宽度仍是物理尺寸。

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

同页对比极坐标 line 的 polar 插值和 chord 弦连接，再叠加角向误差与径向误差。分扇区色块与等值线可共享色标。

<!-- example:examples/plot/polar-errors.lay -->

```lay
# BEGIN DEMO
page=canvas(size=(128 mm,112 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=8 pt)
p=plot(projection= polar,size=(118 mm,100 mm),plot_area=box(offset=(23 mm, 20 mm), size=(72 mm, 72 mm)),style=s,
       theta=axis(range=(0,240),ticks=[0,60,120,180,240],grid= major),r=axis(range=(0,8),ticks=[2,4,6,8],grid= major,tick_font_size=6 pt))
b=p.band(theta=[10,45,90,135,180,225],lower=[3,4,3,2,3,2],upper=[5,6,5,4,5,4],fill="#b3c5ce",hatch="slash",hatch_spacing=2 mm,hatch_width=0.1 mm,opacity=0.45,label="Uncertainty")
e=p.errorbar(theta=[10,45,90,135,180,225],r=[4,5,4,3,4,3],thetaerr=6,rerr=0.5,marker= diamond,marker_size=2 mm,marker_fill="none",marker_border_color="#264b69",color="#264b69",cap_size=2 mm,label="Measurements")
c=page.add(p,offset=(4 mm,2 mm))
page.add(text(spans=[span("Signal "),formula(source=r"I(\theta)",font_size=10 pt)],font_family="DejaVu Sans",font_size=10 pt),offset=(30 mm,5 mm))
page.add(legend(layers=[b,e],columns=2,style=s),offset=(20 mm,99 mm))
# END DEMO
```

![polar-errors.lay 渲染结果](../../site/media/plot-polar-errors-960.webp)

源码 · [polar-errors.lay](../../examples/plot/polar-errors.lay)

<!-- /example -->

投影在原始几何上处理可见区域；跨零与缺失点会分断路径。数据角度数组不要写带单位长度；仅角度配置参数支持角度单位语法。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `theta / r` | 角度与半径数据 | 等长序列 |
| `plot_area` | 物理绘图区 | 显式固定时不自动挤压 |

### 常见用法

| 方法 | 极坐标参数 |
| --- | --- |
| `line/scatter/step` | `theta/r`；step 保留 `where="pre|mid|post"`，散点支持颜色、物理尺寸和透明度数组 |
| `errorbar` | `theta/r` 和 `thetaerr/rerr`；误差支持标量、等长数组、非对称两行数组；角误差是圆弧 |
| `area` | `theta/r/baseline`；baseline 是标量或等长数组 |
| `band` | `theta/lower/upper`，表示原始径向上下界 |
| `bar` | `positions/values/width/baseline`；positions 与 width 是角度，values 是径向增量；默认角宽 20°或其弧度等价值 |
| `hist` | `values/bins/weights/stat`；角度先归入一周，默认 10 箱覆盖当前角范围；支持 count/probability/density |
| `heatmap` | 必须提供 `z/theta_edges/r_edges`；z 的行对应径向、列对应角向，单元格为扇环 |
| `contour/contourf` | 必须提供 `z/theta/r/levels`；网格递增，可非均匀，使用原始网格计算再投影 |

角度直方图的概率按纳入总权重归一化，密度再除以所选角度单位的箱宽；柱的径向高度表示统计数值，不自动按扇形面积开平方。局部扇区之外的样本排除并警告。所有统计都在原始数据单位进行。

等高线 `periodic=true` 仅用于整圆，theta 必须是一周内递增、不重复末端的采样；最后一列与第一列相连。默认 false，不推断周期性。缺失采样点的邻接网格单元留空；跨接缝不会重复叠加透明度。热图和等高线的负径向网格使用相同的半周翻转规则。

[场图源码](../../examples/plot/polar-field.lay) · [误差带与物理纹理](../../examples/plot/polar-errors.lay) · [角度直方图及显式堆叠](../../examples/plot/polar-rose.lay)。现有 `color_scale`、局部/独立图例、色标和斜线纹理均可复用。局部色标按绘图区矩形四侧定位；重叠只警告，使用 gap、手动坐标或独立素材自行调整。

本轮极坐标只支持一条角轴、一条径向轴，不支持附加轴、断轴或将箱线/小提琴图直接投影到极坐标；不支持的调用明确报错。

### 限制与相关主题

[投影与径向轴](polar-projection.zh-CN.md) · [雷达图](#radar)

<a id="radar"></a>

## 雷达图

radar 为每个类别指定角度和各自的数值范围，再将各项归一化到共同物理半径。它适合比较多指标形状，不保证不同量纲具有相同意义。

categories 与 ranges 显式匹配，使用 closed=true 的 line 或 area 连接首尾。原始数据锚点可选 category/value，标签用 categories 或独立文本。

<!-- example:examples/plot/radar.lay static -->

```lay
# BEGIN DEMO
page=canvas(size=(238 mm,126 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=7 pt)
p=plot(projection= radar,size=(115 mm,110 mm),plot_area=box(offset=(25 mm, 25 mm), size=(64 mm, 64 mm)),style=s,
       categories=["Strength","Density","Cost","Temperature","Life"],
       category_labels=["Strength (MPa)","Density", "Cost", "Temperature (C)","Life"],
       ranges=[(0,1000),(0,10),(0,100),(-50,150),(0,100)],r=axis(ticks=[0.5,1],grid= major,tick_font_size=5 pt))
a=p.area(values=[800,6,40,70,80],fill="#264b69",color="#264b69",opacity=0.18,label="Material A")
b=p.area(values=[600,4,70,120,65],fill="#b46c50",color="#b46c50",opacity=0.18,label="Material B")
p.line(values=[800,6,40,70,80],marker= diamond,marker_size=1.5 mm,color="#264b69")
p.line(values=[600,4,70,120,65],marker= triangle,marker_size=1.5 mm,color="#b46c50")
c=page.add(p,offset=(2 mm,0 mm))
page.add(text(content="(a) Explicit ranges, original units",font_family="DejaVu Sans",font_size=9 pt),offset=(12 mm,5 mm))
q=plot(projection= radar,size=(115 mm,110 mm),plot_area=box(offset=(25 mm, 25 mm), size=(64 mm, 64 mm)),style=s,categories=["A","B","C","D","E"],radar_frame="circle",r=axis(range=(0,1),ticks=[0.5,1],grid= major,tick_font_size=5 pt))
q.area(values=[0.8,0.6,0.4,0.6,0.8],fill="#264b69",opacity=0.18)
q.line(values=[0.8,0.6,0.4,0.6,0.8],marker= diamond,marker_size=1.5 mm,color="#264b69")
d=page.add(q,offset=(120 mm,0 mm))
page.add(text(content="(b) Common scale / circular frame",font_family="DejaVu Sans",font_size=9 pt),offset=(128 mm,5 mm))
page.add(legend(layers=[a,b],columns=2,style=s),offset=(78 mm,108 mm))
# END DEMO
```

![radar.lay 渲染结果](../../site/media/plot-radar-960.webp)

源码 · [radar.lay](../../examples/plot/radar.lay)

<!-- /example -->

类别顺序不会自动重排。每条数据数量必须与类别数量一致，范围须有效且值在可见范围内。不要把极坐标连续 theta 查询当作类别索引。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `categories` | 类别及顺序 | 显式指定 |
| `range` | 径向数据范围 | 线性、非反向 |

### 常见用法

至少三个唯一类别按输入顺序等角排列，默认上方开始、顺时针；`category_labels` 可提供等长的字符串/文字/公式。`radar_frame="polygon|circle"` 默认为 polygon，网格与类别射线对齐。支持 `line/scatter/area(values=...)`，线和面积默认闭合，类别间采用直线。

省略 `ranges` 时所有类别共用 `r.range`，未指定时由全部系列共同确定；不会分别归一化每个系列。显式 `ranges` 与共同 `r.range` 二选一，按每个指标的原始范围线性归一化；此时 r.ticks 使用 0–1 的共同位置，但文字显示各指标的原始值。独立范围下使用 offset 时，每条指标射线显示自己的倍率。原始负值在有效范围内正常显示，不翻转类别方向。超出显式范围时报错；缺失值断线，并取消该系列封闭面积。

`a.data(category=...,value=...)` 使用原始值；`a.axis(name=类别,anchor=...)` 引用对应射线。雷达图使用线性、非反向尺度，不使用 theta 轴、内孔或断轴。

### 限制与相关主题

[投影与径向轴](polar-projection.zh-CN.md) · [极坐标图层](#polar-layers)
