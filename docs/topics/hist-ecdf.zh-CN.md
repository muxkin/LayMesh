# 分布统计

hist 把原始观测按 bins 分箱；ECDF 在排序观测处计算累计比例。统计基于原始数据，与轴的显示变换无关。stat=count/probability/density 决定柱高含义。

<!-- example:examples/manual/plot-hist.lay -->

```lay
# Minimal complete example: plot.hist
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.hist(values=[0.2,0.8,1.1,1.2,2.4,3.1],bins=[0,1,2,3,4])
page.add(p,offset=(7mm,6mm))
```

![plot-hist.lay 渲染结果](../../site/media/manual-plot-hist-960.webp)

源码 · [plot-hist.lay](../../examples/manual/plot-hist.lay)

<!-- /example -->

显式 bins 可处理不等宽区间，density 的归一化按区间宽度计算。将 ECDF 绑定到范围为 0–1 的副轴，可以与频数或密度柱图同页比较。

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

![statistics.lay 渲染结果](../../site/media/plot-statistics-960.webp)

源码 · [statistics.lay](../../examples/plot/statistics.lay)

<!-- /example -->

weights 必须非负且与观测数量匹配。密度柱高并非单个区间概率，要乘区间宽度。自动分箱和加权统计规则见详细参数说明。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `bins` | 箱数或递增边界 | 10 |
| `stat` | 统计量 | count |
| `weights` | 非负等长权重 | 可选 |

## 常见用法

直方图支持 count、probability 和 density；箱边界严格递增，最后一箱含右端点。ECDF 排序并合并重复值，使用右连续曲线。统计在原始数据单位中计算。

[完整参数与规则](plot-reference.zh-CN.md)

## 限制与相关主题

[箱线图与小提琴图](#box-violin)

<a id="box-violin"></a>

## 箱线图与小提琴图

boxplot 概括分位数、须和离群点；violin 用核密度估计展示分布。它们读取原始观测而不是已经汇总的五数值。

<!-- example:examples/manual/plot-boxplot.lay -->

```lay
# Minimal complete example: plot.boxplot
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.boxplot(values=[1,2,2,3,4,4],position=2)
page.add(p,offset=(7mm,6mm))
```

![plot-boxplot.lay 渲染结果](../../site/media/manual-plot-boxplot-960.webp)

源码 · [plot-boxplot.lay](../../examples/manual/plot-boxplot.lay)

<!-- /example -->

把同一批观测放在相邻位置的 boxplot 和 violin 中，使用显式 data_width 保持可比较宽度。R-7 分位数、1.5 IQR 默认须和 Scott 带宽说明统计口径。

单点或常量样本的小提琴不能形成常规密度轮廓，会显示中位数并告警。points 是估计采样数，不是原始样本量；不要用它改变数据。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `whisker` | 箱线须的 IQR 倍数 | 1.5 |
| `bandwidth` | 核密度带宽 | scott |
| `points` | 小提琴采样点数 | 128 |

### 常见用法

箱线图使用 R-7 分位数，默认须线到 1.5 IQR 内最远观测。小提琴图使用高斯核和 Scott 带宽；常量或单点样本仅显示中位数并警告。

[完整参数与规则](plot-reference.zh-CN.md)

### 限制与相关主题

[直方图与 ECDF](hist-ecdf.zh-CN.md)
