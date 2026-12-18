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

## 排版表格

```lay
from "@laymesh/table" import tabular

page = canvas(size=(160mm,90mm))
rows = [["A", 25, 465], ["B", 200, 351], ["C", 300, null]]
report = tabular(rows, header=["ID", "T (°C)", "UTS (MPa)"],
    widths=[30mm,40mm,60mm], align=["left","right","right"],
    style="three-line")
page.add(report, offset=(15mm,10mm))
```

用 [tabular](../../examples/manual/tabular.lay) 把二维列表排成可放置的组合。`table(src=...)` 仍负责读取数据。例如已有数据表 `d` 时，可将 `zip(d["time"], d["signal"])` 作为第一个参数传入。

每行列数必须相同。`header` 单独提供，`null` 留空。默认总宽 120mm，各列等宽。用 `width` 改总宽，或用 `widths` 指定各列物理宽度，后者优先。`align="center"` 统一居中，也可传逐列字符串列表。单元格按可用宽度换行，每行按最高单元格加上下内边距确定高度，内容垂直居中。

`style` 支持网格 `"grid"`、斑马纹 `"striped"`、三线表 `"three-line"`。可设置 `font_size`、`padding`、`color`、`header_fill`、`stripe_fill`、`rule_color` 和 `rule_width`。默认使用普通文字和行内公式，传 `markdown=true` 可用 Markdown。导出 PPTX 后，普通文字和线框可分别编辑。插入行列请修改源数据后重导。

### 表格主题

用 `class` 组合预设或自定义主题。导入标准库时会自动加载默认样式。可以直接运行[单元格高亮示例](../../examples/manual/table-styles.lay)。

```lay
from "@laymesh/table" import tabular, cell

style {
    .results .table-header { background: #174560; color: white; }
    .results .table-last-col { text-align: right; }
    .results .best { background: #d4f3e9; color: #006750; font-weight: 700; }
}

page = canvas(size=(160mm,90mm), background="#ffffff", font_family="DejaVu Sans")
rows = [["A", 42], ["B", cell(57, class="best")], ["C", 49]]
page.add(tabular(rows, header=["Sample","Score"], class="results table-striped",
    width=140mm), offset=(10mm,10mm))
```

| 选择 | 类名 | 说明 |
| --- | --- | --- |
| 边框 | `table-bordered`、`table-borderless`、`table-three-line` | 三选一。默认显示完整网格 |
| 行底色 | `table-striped` | 正文偶数行加底色，单独使用时只保留表格上下线与表头线 |
| 密度 | `table-compact`、`table-spacious` | 二选一。影响可用列宽、换行及行高 |
| 深色 | `table-dark` | 可与其他类叠加 |

选择器按 `.table` → `.table-header` 或 `.table-body` → `.table-row` → `.table-cell` 的顺序匹配。正文从第一行开始轮流标记 `.table-odd`、`.table-even`。首列和末列的单元格另有 `.table-first-col`、`.table-last-col`。表格线共用 `.table-rule`，可分别指定 `.table-top-rule`、`.table-bottom-rule`、`.table-row-rule` 和 `.table-column-rule`。

这些类用于标准库计算布局。文字读取字号、字体、字重、字形、行高、颜色和 `text-align`。在单元格上设置 `padding`，在表格、分区、行或单元格上设置 `background`，在表格线上设置 `line-width`、`line-color`。还可覆盖 `--table-header-fill`、`--table-stripe-fill`、`--table-rule-color` 和 `--table-borders`（`grid`、`horizontal`、`none` 或 `three-line`）。

显式传入的排版参数优先于对应的主题值。`cell(value, class="best", align="right", markdown=true)` 可覆盖单个值的对齐及 Markdown 开关。表格按调用时的画布和主题计算尺寸，请先声明样式和画布。

### 自定义组件读取样式

[computed_style 示例](../../examples/manual/computed_style.lay)展示如何在放置前查询样式。`computed_style(class="item", parent=["panel","row"], kind="group")` 按画布、两个虚拟父组和目标元素的顺序计算样式，返回字典。用 `s.font_size` 读取已有属性，用 `s.get("font_size",10pt)` 提供缺省值。复合类名以空格分隔，`s.class_list` 给出拆分结果。

LCSS 名称转成下划线形式。设置内边距后，`s.padding` 保留原有单值或列表，`s.padding_left` 等四个字段给出展开后的物理长度。自定义变量如 `s["--accent"]` 保留替换后的字符串。查询只返回已声明或继承的样式，不创建绘图对象。
