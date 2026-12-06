# 柱图与阶梯

bar 的 positions、values、baseline 和 data_width 都是数据单位。step 使用 pre/mid/post 定义阶跃出现的位置；area 把曲线与基线之间的区域填充。

<!-- example:examples/manual/plot-bar.lay -->

```lay
# Minimal complete example: plot.bar
page=canvas(size=(100mm,75mm),background="#ffffff")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.bar(positions=[1,2,3],values=[1,4,2],data_width=0.6)
page.add(p,offset=(7mm,6mm))
```

![plot-bar.lay 渲染结果](../../site/media/manual-plot-bar-960.webp)

源码 · [plot-bar.lay](../../examples/manual/plot-bar.lay)

<!-- /example -->

用不同 positions 手工形成分组柱，使用逐点 baseline 形成堆叠柱。将 hline 的零线、step 曲线和带透明度 area 组合，可比较离散与连续表达。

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

柱宽不是 mm；不得与物理线宽混淆。不会自动决定类别位置、排序或堆叠。负 values 可以落在基线另一侧，log 轴仍受正值要求约束。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `data_width` | 柱宽，数据单位 | 0.8 |
| `baseline` | 柱基线 | 0 |
| `where` | 阶梯位置 | post |

## 常见用法

柱位置、宽度和 baseline 使用数据单位。分组通过显式位置实现，堆叠通过 baseline 实现。step 的 pre/mid/post 控制阶梯位置，保留输入顺序。

[完整参数与规则](plot-reference.zh-CN.md)

## 正负值与堆叠的读法

组合示例左图用位置 1、2、3、4 表示 A 至 D。将 A 的基底高度 2 与叠加层高度 1 对照，可以看到第二层从纵坐标 2 延伸到 3。B 只有值为 −1 的底层，因此跨到零线以下。省略 B 的叠加层时，同时从第二组的 `positions`、`values` 与 `baseline` 中移除对应项，余下的三组数按位置一一配对。

需要并列对照时，可以将每个类别的中心记作 `x`，把两根柱放在 `x − 0.2` 和 `x + 0.2`，各用 `data_width=0.35`。横轴主刻度仍放在 `x`。这样两柱之间留出 0.05 个数据单位；调整绘图区的物理宽度时，柱间距和柱宽都会随横轴比例改变。

## 限制与相关主题

[折线与散点](line-scatter.zh-CN.md) · [误差棒与填充带](line-scatter.zh-CN.md#uncertainty) · [热图与等高线](heatmaps.zh-CN.md) · [多轴与断轴](multi-axes.zh-CN.md)
