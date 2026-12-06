# 形状箭头

形状箭头是一体式闭合轮廓；构造素材后通过 add 放置。默认 arrow() 为直箭头，各模板使用 arrow.arc() 等独立入口，共享填充、边框与特效。

<!-- example:examples/manual/arrow.lay -->

```lay
page=canvas(size=(85mm,70mm),background="#ffffff")
a=page.add(arrow(length=50mm,shaft_width=(2mm,5mm),fill="#087f8c"),offset=(10mm,10mm))
page.add(ellipse(size=(1mm,1mm),fill="#ee784b"),anchor=center,target=a.centerline.end)
centerline_length = a.centerline.length
```

![arrow.lay 渲染结果](../../site/media/manual-arrow-960.webp)

源码 · [arrow.lay](../../examples/manual/arrow.lay)

<!-- /example -->

弧形和自由路径在箭身末端沿切线接出居中的三角头。自由路径保留完整曲线，弧形从总扫角中扣除头部占角。在 add 中用 start/end 将最终箭尖或无头端连接锚点；shaft_width 按箭身弧长插值。

<!-- example:examples/gallery/shapes/arrows.lay -->

```lay
page=canvas(size=(240mm,160mm),background="#f4f7fc")
style {
  text { font-family:"DejaVu Sans"; font-size:10pt; color:#24324b; }
  arrow { fill:#087f8c; border-color:#ffffff; border-width:0.45mm; }
  arrow.orange { fill:#ee784b; }
}
page.add(text("Filled arrows",font_size=23pt,font_weight=700),offset=(10,8))
page.add(text("One silhouette. Reusable materials. Independent shaft and heads.",font_size=10pt),offset=(10,20))
for x in [8,86,164] { for y in [30,88] {
  page.add(rect(size=(68,52),fill="#ffffff",border_radius=3mm),offset=(x,y))
}}
page.add(text("arrow()",font_weight=700),offset=(12,34))
page.add(arrow(length=55,shaft_width=5,head_size=(11,13)),offset=(14,45))
page.add(arrow(length=55,shaft_width=3,heads=both,head_size=(9,9),class="orange"),offset=(14,65))
page.add(text("arrow.arc()",font_weight=700),offset=(90,34))
page.add(arrow.arc(radius=15,start_angle=160deg,sweep_angle=250deg,shaft_width=4,head_size=(8,10)),offset=(100,44))
page.add(text("arrow.bent()",font_weight=700),offset=(168,34))
page.add(arrow.bent(span=(43,24),corner_radius=8,shaft_width=4,head_size=(9,11),class="orange"),offset=(176,45))
page.add(text("arrow.uturn()",font_weight=700),offset=(12,92))
page.add(arrow.uturn(span=(39,25),corner_radius=9,shaft_width=4,heads=both,head_size=(8,10)),offset=(22,103))
page.add(text("arrow.chevron()",font_weight=700),offset=(90,92))
page.add(arrow.chevron(length=54,shaft_width=(5,8),head_size=(14,17),notch_depth=5,class="orange"),offset=(93,110))
page.add(text("arrow.path()",font_weight=700),offset=(168,92))
curve=path(commands=[move_to(0,20),cubic_to(18,20,10,0,28,0),cubic_to(44,0,36,20,54,20)])
page.add(arrow.path(path=curve,shaft_width=[(0,2mm),(0.5,6mm),(1,3mm)],head_size=(8,10)),offset=(168,105))
page.add(text("All arrows use fill, border_* and effects. Shape paths and centerlines remain separate."),offset=(10,149))
```

![arrows.lay 渲染结果](../../site/media/gallery-shapes-arrows-960.webp)

源码 · [arrows.lay](../../examples/gallery/shapes/arrows.lay)

<!-- /example -->

圆弧半径、总扫角、头部尺寸与端点距离必须一致；没有正箭身解、端点重合、整圈扫角、非法宽度或自交轮廓报错。centerline 包含头部轴线，path 是闭合轮廓。

## 几何与放置

`arrow()` 创建直箭头，其他模板通过 `arrow.arc()`、`arrow.bent()`、`arrow.uturn()`、`arrow.chevron()`、`arrow.path()` 构造。它们都返回可复用的闭合形状素材，使用 `fill`、`border_*` 和 `effects`。线条上的头部仍使用 `line(..., end_head=head(...))`。

```lay
page=canvas(size=(160mm,110mm))
a=page.add(rect(size=(20mm,14mm),fill="#dde5f2"),offset=(10mm,60mm))
b=page.add(rect(size=(20mm,14mm),fill="#dde5f2"),offset=(120mm,60mm))
page.add(arrow(shaft_width=(2mm,5mm),fill="#087f8c"),start=a.middle_right,end=b.middle_left)
page.add(arrow.arc(sweep_angle=90deg,fill="#ee784b"),start=a.top_center,end=b.top_center)
page.add(arrow.arc(radius=-80mm,fill="#5273c5"),start=a.bottom_center,end=b.bottom_center)
```

本地圆弧使用正 `radius`、`start_angle`（默认 0°）和有符号 `sweep_angle`。`radius` 是圆弧箭身中心线的半径；`start_angle` 是最终逻辑起点相对圆心的极角；`sweep_angle` 是包含两端头部的总极角扫角。页面角度 0° 朝右、90° 朝下，正扫角顺时针，大弧使用绝对值超过 180°、小于 360° 的扫角。

三角头从箭身端点沿切线向外接出，底边中心与颈部重合。头部长为 `L`、箭身半径为 `R` 时，头部占角为 `atan(L/R)`。系统从总扫角中扣除两端头部占角，计算圆弧箭身长度；未设置头部的一端按 `L=0` 计算。剩余箭身扫角必须为正。

连接两个端点时，只给扫角会自动求半径与圆心；只给有符号半径时，正值选择顺时针小弧，负值选择逆时针小弧。求解按追加头部后的真实端点计算：两端到圆心的距离分别为 `sqrt(R²+L_start²)` 与 `sqrt(R²+L_end²)`，小弧的半圆边界距离为二者之和，不再使用纯圆弧的半弦限制。若同时指定半径和扫角，半径必须为正，并校验包含头部后的实际端点距离；不会静默修改约束。扫角求半径存在多个正箭身解时，固定选择较大半径，再检查轮廓。连接放置重新决定起始朝向，同一素材可重复使用。

`bent` 的中心线依次经过 `(0,h)`、`(0,0)`、`(w,0)`；`uturn` 再延伸到 `(w,h)`。`span=(w,h)` 默认 `(30mm,20mm)`，`corner_radius` 默认较小跨度的四分之一，0 表示尖角。燕尾的 `notch_depth` 默认为尾端箭身宽度。自由路径接受单条开放的 `line/arc/path/polyline` 素材，只读取几何，不继承其填充、线色或头部。完整原路径用作箭身；其端点成为颈部，末端头沿终点切线向外追加，起始头沿起点切线反方向追加。头部不截短原曲线，因此需为追加长度留出布局空间。

直箭头的双端连接重算长度与方向，圆弧使用上述约束求解。其他模板和自由路径连接两端时，对箭身中心线做平移、旋转和等比调整，箭身宽度、头部尺寸保持物理长度。自由路径的连接方程计入两端追加头部长；多个正缩放解固定选择较大者。`start/end` 对应最终箭尖或无头端。普通 `add(size=...)` 则按现有形状缩放整个几何。直箭头、折弯、U 形及燕尾的原有尺寸语义不变。

双端连接沿用 `start_offset/end_offset`、每端的 `*_offset_space` 与整体 `offset`。它与显式 `anchor/target/rotation/size` 互斥。端点必须属于同一容器；组重放重新解析锚点。详见[锚点与定位](anchors.zh-CN.md#双端点连接)。

## 变宽与头部

`shaft_width=3mm` 表示等宽；`shaft_width=(2mm,5mm)` 表示首尾线性渐变；`shaft_width=[(0,2mm),(0.5,6mm),(1,3mm)]` 表示多处宽度控制。位置是扣除头部后箭身弧长的比例，必须从 0 到 1 严格递增，各区间线性插值。

`heads` 为 `end`（默认）、`start` 或 `both`，燕尾只支持单头。`head_size=(纵向长度,横向宽度)` 为两端共用尺寸，`start_head_size/end_head_size` 分别覆盖；未指定时，两项均为对应颈部宽度的两倍。头部宽度不得小于颈部宽度。箭头尖端保持在逻辑端点，方向沿端点切线；头部与箭身生成单一闭合轮廓。弧形和自由路径的头部底边以颈部为中心，与箭身末端切线垂直；两侧肩部对称，不再将弯曲箭身截到偏离曲线的头部底边。

过短路径、无法确定方向的尖点、非法宽度和自交轮廓会产生错误。不会通过缩小头部或改变用户宽度掩盖无效几何。

<a id="centerline"></a>

## 沿箭头中心线取点

实例 `.start/.end` 是逻辑起终点。`.centerline` 保留生成箭头的开放中心线，支持现有路径查询，如 `.at(fraction=0.5)`、`.segments`、`.length` 和切线查询；弧形和自由路径的 `.centerline` 包含箭身及追加的直线头部轴线，所以 `.length` 计入头部长，端点及切线与最终箭尖一致。自由路径保留原始曲线段；有起始头时这些段的索引顺延一位，末端头轴线位于最后一段。原始路径段不会变成渲染采样点。`.path` 是闭合形状轮廓，`.ink` 是填充和描边区域，`.bounds` 是布局框。

[锚点连接示例](../../examples/gallery/shapes/arrow-connections.lay)使用中心线中点定位扫角说明文字。

## LCSS arrow styles

所有模板在 LCSS 中共享 `arrow` 类型选择器。`arrow.demo` 表示带 `demo` 类的箭头，不表示 `arrow.demo()` 构造器。可设置 `shaft-width`、`heads`、`head-size`、`start-head-size`、`end-head-size`，以及现有填充、边框和特效。尺寸对可写为 `8mm 10mm`，宽度控制点沿用列表形式。

<!-- example:examples/manual/arrow-style.lay -->

```lay
page=canvas(size=(100mm,65mm),background="#eef3f9")
style {
 arrow.demo {
  fill:#087f8c; border-color:#ffffff; border-width:0.5mm;
  shaft-width:[(0,2mm),(0.5,5mm),(1,3mm)]; heads:both;
  head-size:8mm 9mm; start-head-size:7mm 8mm; end-head-size:9mm 10mm;
  effects:[shadow(blur=1mm,offset=(1mm,1mm))];
 }
}
page.add(arrow(length=75mm,class="demo"),offset=(10mm,25mm))
```

![arrow-style.lay 渲染结果](../../site/media/manual-arrow-style-960.webp)

源码 · [arrow-style.lay](../../examples/manual/arrow-style.lay)

<!-- /example -->

## 导出与兼容

SVG/PDF 中箭头主体保持矢量；模糊阴影与发光沿用现有特效处理。普通 PPTX 箭头为可编辑的自定义矢量几何，特殊效果可能触发 `W_PPTX_RASTER` 局部栅格回退；不承诺 PowerPoint 预设箭头的黄色调节柄。

`arrow()` 现在表示形状箭头。含 `line_*`、线条端帽或 `start_head/end_head` 的旧调用可识别为线条箭头；仅当参数全部适用于 `line` 时提供安全迁移修复。只有 `length/angle` 或 `dx/dy` 的旧写法与新接口无法自动区分，按新形状语义解释。迁移工具不改写新的命名空间构造器或用户自定义同名函数。

[模板展示](../../examples/gallery/shapes/arrows.lay) · [样式与效果](../../examples/gallery/shapes/arrow-effects.lay)
