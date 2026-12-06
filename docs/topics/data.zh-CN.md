# 数据输入与缺失值

数据数值与物理尺寸不同：x/y 是轴范围中的无单位数，线宽和 marker_size 是物理长度。内联列表适合小样本，table 读取 CSV/列式 JSON，array 读取 JSON 向量或矩阵。

<!-- example:examples/manual/table.lay -->

```lay
# Minimal complete example: table
page=canvas(size=(100mm,75mm),background="#ffffff")
d=table(src="../plot/first-plot.csv")
p=plot(size=(86mm,62mm),x=axis(range=(0,4)),y=axis(range=(0,5)))
p.line(x=d["time"],y=d["signal"])
page.add(p,offset=(7mm,6mm))
```

![table.lay 渲染结果](../../site/media/manual-table-960.webp)

源码 · [table.lay](../../examples/manual/table.lay) · 依赖 · [first-plot.csv](../../examples/plot/first-plot.csv)

<!-- /example -->

同一个 table 的列可用于折线、误差棒与填充带。Python 绑定 DataFrame 会生成数据资源，保存源码后可由 CLI 独立读取。null 保留缺失信息，不会自动插值。

<!-- example:examples/plot/first-plot.lay -->

```lay
page = canvas(size=(120 mm, 90 mm), background="#ffffff")
d = table(src="first-plot.csv")
s = plot_style(font_family="DejaVu Sans", font_size=8 pt)
p = plot(size=(110 mm, 80 mm), plot_area=box(offset=(20 mm, 10 mm), size=(80 mm, 55 mm)),
         x=axis(label="Time (s)", range=(0, 4)),
         y=axis(label="Signal", range=(0, 5)), style=s)
p.line(x=d["time"], y=d["signal"], marker= circle, color="#0072B2", label="Experiment")
p.errorbar(x=d["time"], y=d["signal"], yerr=d["error"], color="#0072B2")
p.legend(position= top_left)
chart = page.add(p, offset=(5 mm, 5 mm))
```

![first-plot.lay 渲染结果](../../site/media/plot-first-plot-960.webp)

源码 · [first-plot.lay](../../examples/plot/first-plot.lay) · 依赖 · [first-plot.csv](../../examples/plot/first-plot.csv)

<!-- /example -->

table 的列名非空且唯一，列长相同；array 不接受 values 参数，内联数据直接写列表。缺失点可能分断曲线或跳过标记，并产生 W_PLOT_MISSING。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `table(src=...)` | CSV/JSON 表格 | 列名访问 |
| `null` | 缺失值 | 保留诊断 |

## 常见用法

`table` 接受带唯一非空表头的 CSV，或按列组织的 JSON：`{"x":[0,1],"y":[2,3],"sample":["A","B"]}`。各列必须等长且非空；允许保留字符串列，但传给绘图方法的列必须为数值。CSV 支持引号、列名中的逗号和 UTF-8 BOM；空单元格视为缺失，文字 `NaN` 不会自动当作缺失。

`array` 接受一维或二维数值 JSON。外部 JSON 使用 `null` 表示缺失；不接受 JSON `NaN`、`Infinity`、复数或布尔数组。数据采用 JavaScript number；超出安全整数范围的整数会拒绝。相对路径依据**定义该数据的 `.lay` 文件**解析，可用于组件模块。文件按单次编译缓存，下次编译会重新读取修改后的内容。

缺失数据触发带源码位置及数量的 `W_PLOT_MISSING`：折线和填充带在缺失行断开，散点和误差棒跳过缺失行，热图缺失单元格透明。长度不匹配、无有效点、负误差、非法对数值、不规则矩阵和非有限范围报错。普通数据图层不排序或补点；统计方法按明确规则计算描述统计，不修改输入数组。

## 限制与相关主题

[绘图区与物理尺寸](plot-area.zh-CN.md) · [坐标轴与刻度](axes.zh-CN.md) · [标签与科学计数法](axes.zh-CN.md#labels) · [图例与共享色标](legends.zh-CN.md) · [数据锚点与标注](annotations.zh-CN.md)
