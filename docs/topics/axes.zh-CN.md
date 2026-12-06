# 坐标轴与刻度

axis 配置数据范围、映射、刻度和标签。默认主轴是 x/y；显式 range 保证不同图表使用同样数值范围。linear、log、symlog 是不同数据映射，不是页面旋转。

<!-- example:examples/manual/axis.lay -->

```lay
# Minimal complete example: axis
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4),ticks=[0,2,4],label="Time"),y=axis(range=(0,5),grid=major))
p.line(x=[0,1,2,3],y=[1,2,4,3])
page.add(p,offset=(7mm,6mm))
```

![axis.lay 渲染结果](../../site/media/manual-axis-960.webp)

源码 · [axis.lay](../../examples/manual/axis.lay)

<!-- /example -->

ticks 配 tick_text 可显示分类文字或公式；minor_ticks 和 grid 控制细分刻度与背景网格。通过 chart.axes["x"].spine.path 选轴线，通过完整组件 bounds 对齐标题区域。

<!-- example:examples/plot/multi-axes-breaks.lay -->

```lay
# BEGIN DEMO
# Independent axis gaps. Lengths are literal mm, not stretch factors.
page=canvas(size=(210 mm,128 mm),background="#ffffff")
s=plot_style(font_family="DejaVu Sans",font_size=8 pt)
p=plot(size=(195 mm,112 mm),plot_area=box(offset=(24 mm, 20 mm), size=(110 mm, 62 mm)),style=s,
 x=axis(label="Time (s)",range=(0,10),ticks=[0,1,2,8,9,10],breaks=[(2,8)],break_gap=3 mm,segment_lengths=[45 mm,62 mm],minor_ticks="auto"),
 y=axis(label="Signal (a.u.)",range=(0,100),ticks=[0,5,80,90,100],breaks=[(10,80)],break_gap=2 mm,segment_lengths=[20 mm,40 mm],line_color="#264b69"))
p.add_axis(name="temperature",side= right,offset=0 mm,
 axis=axis(label="Temperature (K)",range=(200,1000),ticks=[200,400,800,1000],breaks=[(400,800)],break_gap=4 mm,segment_lengths=[29 mm,29 mm],line_color="#a04725"))
p.add_axis(name="pressure",side= right,offset=29 mm,
 axis=axis(label="Pressure (MPa)",range=(0,100),ticks=[0,25,50,75,100],line_color="#34705a"))
a=p.line(x=[0,1,2,8,9,10],y=[1,5,9,84,92,98],marker= circle,color="#264b69",label="Signal")
b=p.line(x=[0,1,2,8,9,10],y=[220,300,380,830,910,980],y_axis="temperature",marker= diamond,color="#a04725",label="Temperature")
c=p.line(x=[0,1,2,8,9,10],y=[15,26,40,55,72,91],y_axis="pressure",line_dash=[2 mm,1 mm],color="#34705a",label="Pressure")
p.errorbar(x=[1,9],y=[5,91],yerr=[4,8],color="#264b69",cap_size=2 mm)
chart=page.add(p,offset=(6 mm,8 mm))
page.add(text(content="Independent gaps on three vertical axes",font_family="DejaVu Sans",font_size=10 pt),target=chart.plot_top_left,offset=(0 mm,-14 mm))
page.add(legend(layers=[a,b,c],columns=3,gap=3 mm,background="none"),target=chart.plot_bottom_left,offset=(0 mm,23 mm))
# This data anchor uses temperature values, including its independent break.
page.add(text(content="T",font_family="DejaVu Sans",font_size=8 pt,color="#a04725"),anchor=bottom_left,target=chart.data(x=9,y=910,y_axis="temperature"),offset=(2 mm,-2 mm))
# END DEMO
```

![multi-axes-breaks.lay 渲染结果](../../site/media/plot-multi-axes-breaks-960.webp)

源码 · [multi-axes-breaks.lay](../../examples/plot/multi-axes-breaks.lay)

<!-- /example -->

log 范围和有效数据必须为正。刻度文字与显式 ticks 长度要一致。axis.min/max 表示数值范围端点，反向轴也不改变它们的数值含义。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `range` | 数据范围 | 可显式指定 |
| `minor_ticks` | 次刻度 | []；auto 显式启用 |
| `reverse` | 反向显示 | false |

## 常见用法

`x/y` 是主轴名称。每个新名称须非空且唯一；`side="left|right|top|bottom"`，默认 `right`。`offset=0 mm` 从绘图区对应边向外量，允许负值。同侧多轴不会自动推开；根据文字宽度自行留空间。每个图层都接受 `x_axis/y_axis`，默认 `x/y`；方向不匹配或名称不存在时报错。自动范围只统计绑定该轴的数据，未使用的轴应给出显式 `range`。

`chart.data(...)` 使用原始数值，遵循所选轴的变换、反向和分段。`chart.axis(name=...,anchor="start|center|end")` 的 start/end 对应范围最小/最大值；reverse 不改变这个含义，center 是轴的物理中点，可能位于断口。两类锚点都随实例旋转、所在组缩放。`page.add` 的 offset 在页面坐标中，`group.add` 的 offset 在组坐标中。

| 轴参数 | 规则 |
| --- | --- |
| `reverse=false` | 翻转显示方向，不修改数据或统计结果 |
| `scale="symlog", constant=1` | 使用 `sign(x) × log(1+abs(x)/constant)`；constant 是正的原始数据单位数值，支持负数和零 |
| `tick_text=[...]` | 与显式 `ticks` 等长；字符串、`text(...)`、`formula(...)`，输入顺序保留 |
| `tick_rotation=0 deg` | 围绕刻度文字中心旋转；先测量旋转后的边界，再定位 |
| `tick_offset=(0 mm,0 mm)` | 图表局部坐标中的文字位移，x 向右、y 向下 |
| `tick_font_size=...`, `tick_color="#..."` | 刻度文字及倍率的独立样式；刻度杆也使用 tick_color，素材明确指定的文字/公式样式保留 |
| `line_color="#..."`, `line_width=...` | 该轴的线条、默认文字颜色和线宽；tick_color 可单独覆盖刻度颜色 |
| `spine=false` | 隐藏该轴轴线及断口符号，保留刻度与标签 |
| `minor_ticks="auto"` | 显式启用自动次刻度；线性/对称对数显示的数值刻度区间五等分，对数轴生成每个十进制数量级的 2–9 次刻度；原默认仍为 `[]` |
| `grid="none|major|both"` | 每条轴分别启用；附加轴默认无网格。网格位于数据图层后方 |

标题、倍率的 `label_offset/exponent_offset` 继续独立生效。显示顺序、轴名和类别不是自动推断的；分类图请明确给出数值位置及 `tick_text`。

## 限制与相关主题

[数据输入与缺失值](data.zh-CN.md) · [绘图区与物理尺寸](plot-area.zh-CN.md) · [标签与科学计数法](#labels) · [图例与共享色标](legends.zh-CN.md) · [数据锚点与标注](annotations.zh-CN.md)

<a id="labels"></a>

## 标签与科学计数法

标签和科学计数法只改变显示，不改原始数据。notation、format 和 exponent 决定刻度文本，独立 label_offset 与 exponent_offset 控制物理位置。

用 text 或 formula 素材作为 tick_text，可以给不同刻度单独排版。tick_rotation 按标签中心旋转；用固定 plot_area 比较旋转前后的占用空间。

<!-- example:examples/plot/scientific-labels.lay -->

```lay
# Two independently placed 76 x 52 mm data rectangles.
# Label and exponent offsets are independent chart-local physical lengths (right/down).
# The short x title shares the multiplier row; only default collisions add a title row.
page = canvas(size=(220 mm, 115 mm), background="#ffffff")
style = plot_style(font_family="DejaVu Sans", font_size=8 pt, colors=["#264b69"])
q_label = text(spans=[formula(source=r"q", font_size=9 pt), span(" ("),
                      formula(source=r"\mathrm{nm}^{-1}", font_size=9 pt), span(")")],
               font_family="DejaVu Sans", font_size=9 pt)
left = plot(size=(110 mm, 98 mm), plot_area=box(offset=(24 mm, 22 mm), size=(76 mm, 52 mm)), frame= box, style=style,
            x=axis(label=q_label, range=(-0.002, 0.002), ticks=[-0.002, 0, 0.002],
                   notation= scientific, format=".1e", tick_direction= in),
            y=axis(label=formula(source=r"I-I_0", font_size=10 pt), range=(-1000000, 1000000),
                   ticks=[-1000000, 0, 1000000], notation= offset, format=".1f", tick_direction= in))
left.hline(y=0, color="#bbbbbb", line_width=0.4 pt)
left.line(x=[-0.002, -0.001, 0, 0.001, 0.002], y=[-800000, -500000, 0, 500000, 800000],
          marker= circle, marker_size=2 mm, label=formula(source=r"\Delta I(q)", font_size=8 pt))
left.legend(position= top_left, background="none")
a = page.add(left, anchor= plot_top_left, offset=(30 mm, 32 mm))
page.add(text(content="(a) Scientific ticks", font_family="DejaVu Sans", font_size=10 pt),
         target=a.plot_top_left, offset=(0 mm, -24 mm))

right = plot(size=(110 mm, 98 mm), plot_area=box(offset=(24 mm, 22 mm), size=(76 mm, 52 mm)), frame= box, style=style,
             x=axis(label=formula(source=r"t\;(\mathrm{s})", font_size=9 pt), range=(0, 0.000003),
                    ticks=[0, 0.000001, 0.000002, 0.000003], notation= offset, exponent=-6,
                    format=".0f", exponent_offset=(0 mm, -0.5 mm),
                    label_offset=(0 mm, 0.5 mm), tick_direction= in),
             y=axis(label=formula(source=r"E\;(\mathrm{J})", font_size=9 pt), range=(0, 200000),
                    ticks=[0, 100000, 200000], notation= offset, format=".0f", tick_direction= in))
right.line(x=[0, 0.0000005, 0.000001, 0.0000015, 0.000002, 0.0000025, 0.000003],
           y=[20000, 40000, 65000, 100000, 125000, 158000, 190000], marker= diamond, marker_size=2 mm,
           label=text(spans=[span("Model "), formula(source=r"E(t)", font_size=8 pt)],
                      font_family="DejaVu Sans", font_size=8 pt))
right.legend(position= top_left, background="none")
b = page.add(right, anchor= plot_top_left, offset=(134 mm, 32 mm))
page.add(text(content="(b) Shared multipliers", font_family="DejaVu Sans", font_size=10 pt),
         target=b.plot_top_left, offset=(0 mm, -24 mm))
```

![scientific-labels.lay 渲染结果](../../site/media/plot-scientific-labels-960.webp)

源码 · [scientific-labels.lay](../../examples/plot/scientific-labels.lay)

<!-- /example -->

显式 text/formula 的样式保留，不会被轴默认字体完全覆盖。科学乘数不应再次乘进输入数据；布局警告说明标签空间不足。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `label` | 轴或图例标题 | 字符串、text 或 formula |
| `tick_text` | 自定义刻度文字 | 与 ticks 等长 |

### 常见用法

轴、图层图例和色标的 `label` 接受字符串、`text(...)` 或 `formula(...)`。字符串继承图表颜色和对应字号；文字／公式素材使用自身样式，保留指定字号、宽度和换行，不自动缩放。混排使用现有 `text(spans=[...])`；相对字体路径仍按定义素材的 `.lay` 文件解析。

坐标轴和 `colorbar(...)` 共用下列参数：

| 选项 | 显示规则 |
| --- | --- |
| `notation="plain"` | 默认，保持现有数字格式；如需原来的 `1.00e+6` 文本，可用 `format=".2e"` |
| `notation="scientific"` | 每个非零刻度显示 `a×10ⁿ`，指数为数学上标；默认精度 `.2e`，显式 `format` 必须为指数类型 `e`。零始终显示 `0`，进位后同步更新指数 |
| `notation="offset"` | 全轴共用 `×10ⁿ`；自动指数由原始范围最大绝对值的十进制数量级确定；指数为零时省略倍率 |
| `exponent=6` | 仅用于 `offset`，显式指定整数指数；支持可表示的倍率范围 `-323…308`，刻度换算溢出时报告错误 |
| `format=".1f"` | 在 `offset` 中作用于除以倍率后的刻度；例如原值 `1500000`、指数 `6` 显示 `1.5` |
| `exponent_offset=(dx,dy)` | 仅用于 `offset`，默认 `(0 mm,0 mm)`；倍率的物理位移，x 向右、y 向下，可为负值 |

横轴倍率默认放在刻度下方靠右，纵轴倍率在上方靠左；`tick_labels=false` 也隐藏倍率。倍率和标签的实际尺寸参与外围空间测量。`notation/format/exponent` 只改变显示，数据及 `chart.data(...)` 均使用原始数值，线性／对数映射不变。固定留白或 `plot_area` 不足时只警告，不重排数据区域；手动多面板的位置保持不变。

横轴标题默认居中，与横轴倍率共用刻度下方的一行。只有两者在默认位置的实测边界重叠时，才把标题放到倍率下方，间隔 **1.2 mm**；公式上下标、文字宽度及换行均参与测量。没有横轴统一倍率时保留原有默认标题位置。

`axis(label_offset=(dx,dy))` 独立微调轴标题，`exponent_offset` 独立微调倍率。先完成默认定位和上述碰撞处理，再施加偏移；移动倍率不会带动标题，移动标题也不会带动倍率。偏移沿**图表局部物理坐标**，x 向右、y 向下，随后随图表旋转或所在组缩放。纵轴标题旋转 90° 后仍按这两个局部方向平移。偏移造成标题与倍率重叠或空间不足时报告 `W_PLOT_LAYOUT`，保留用户设置。自动留白会测量所需空间；原有贴外框边缘的标题若被手动移到外框之外，也会保留位置并警告，可用 `plot_area` 明确预留空间。色标继续使用原有布局规则，也支持独立 `label_offset`。

更复杂的标题布局可使用独立的 `page.add(text(...))` 或 `group.add(text(...))`，并以绘图区锚点定位。

[可编辑源码](../../examples/plot/scientific-labels.lay) · [SVG](../../examples/plot/scientific-labels.svg) · [PDF](../../examples/plot/scientific-labels.pdf)。两个绘图区明确设为 **76 × 52 mm**，页面左上角分别是 **(30,32) mm** 和 **(134,32) mm**；右图横轴标题向下 0.5 mm、倍率向上 0.5 mm，数据区域保持不变。

### 限制与相关主题

[数据输入与缺失值](data.zh-CN.md) · [绘图区与物理尺寸](plot-area.zh-CN.md) · [坐标轴与刻度](axes.zh-CN.md) · [图例与共享色标](legends.zh-CN.md) · [数据锚点与标注](annotations.zh-CN.md)
