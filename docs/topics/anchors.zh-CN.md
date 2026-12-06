# 放置、几何锚点与路径定位

定位关系需要明确自身选哪个点、目标选哪个点、额外移动多少。默认九点属于布局框，圆角矩形和椭圆的框角通常不在轮廓上。需要轮廓点时使用 path 或 ink.boundary 查询并显式索引候选。

<!-- example:examples/manual/path-at.lay -->

```lay
# Minimal complete example: path.at
page=canvas(size=(100mm,75mm),background="#ffffff")
curve=page.add(path(commands=[move_to(0mm,0mm),cubic_to(0mm,0mm,0mm,35mm,50mm,35mm),cubic_to(65mm,35mm,70mm,0mm,75mm,0mm),line_to(82mm,12mm)],border_color="#0072b2",border_width=0.7mm),offset=(8mm,15mm))
route=curve.path.subpaths[0]
dot=ellipse(size=(2mm,2mm),fill="#e36b70")
point=route.at(fraction=0.5)
page.add(dot,anchor=center,target=point)
```

![path-at.lay 渲染结果](../../site/media/manual-path-at-960.webp)

源码 · [path-at.lay](../../examples/manual/path-at.lay)

<!-- /example -->

将曲线的弧长中点用作文字 target，并将 rotation 设置为该点的 tangent_angle。需要沿线与法线偏移时使用 offset_space=target；尖角先选择 incoming 或 outgoing。 线条和形状箭头可在 add 中用 start/end 连接物理坐标、数据点或锚点；start_offset/end_offset 分别微调两端，offset 平移整个实例。每端的 *_offset_space 可选 container 或 target。

<!-- example:examples/gallery/positioning/anchors.lay -->

```lay
# Gallery: positioning / anchors
page = canvas(name="Nine anchors", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Nine anchors", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
panel = rect(size=(72 mm, 45 mm), fill="#e6f2f3", border_color="#087f8c", border_width=0.5 mm)
placed = page.add(panel, target=page.top_left, offset=(24 mm, 26 mm))
dot = ellipse(size=(4 mm, 4 mm), fill="#df6e70")
page.add(dot, anchor=center, target=placed.top_left)
page.add(dot, anchor=center, target=placed.top_center)
page.add(dot, anchor=center, target=placed.top_right)
page.add(dot, anchor=center, target=placed.middle_left)
page.add(dot, anchor=center, target=placed.center)
page.add(dot, anchor=center, target=placed.middle_right)
page.add(dot, anchor=center, target=placed.bottom_left)
page.add(dot, anchor=center, target=placed.bottom_center)
page.add(dot, anchor=center, target=placed.bottom_right)
# END DEMO
```

![anchors.lay 渲染结果](../../site/media/gallery-positioning-anchors-960.webp)

源码 · [anchors.lay](../../examples/gallery/positioning/anchors.lay)

<!-- /example -->

候选集合不能直接传给 target。空集合索引报错；连续重合和无限个最近点不会被随意抽样。self 只在 anchor 中绑定，未放置的素材不能充当目标实例。 双端点适用于 line 和形状箭头，必须同时指定，且与显式 anchor/target/rotation/size 互斥；端点须属于同一容器，整体 offset_space 只接受 container。

## 双端点连接

`line()` 和 `arrow()` 可以先只定义样式，在 `add` 时决定起终点；`arrow.arc()` 的双端连接还须指定扫角或有符号半径。两端可混合使用当前容器中的物理坐标、实例锚点、`chart.data(...)` 和已索引的几何查询锚点。

<!-- example:examples/gallery/positioning/line-connections.lay -->

```lay
# Reusable line styles, box anchors, physical points and data anchors.
page=canvas(size=(150mm,110mm),background="#ffffff",font_family="serif",font_size=9pt)
pointer=line(line_color="#d55e00",line_width=0.55pt,end_head=head(shape=open,size=(1.5mm,1.1mm)))

# Each placement chooses its own geometry without changing the material.
a=page.add(rect(size=(30mm,12mm),fill="#e6f0ef",border_color="#087f8c",border_width=0.6pt),offset=(12mm,9mm))
b=page.add(rect(size=(30mm,12mm),fill="#e6f0ef",border_color="#087f8c",border_width=0.6pt),offset=(108mm,9mm))
page.add(text("Source"),anchor=center,target=a.center)
page.add(text("Destination"),anchor=center,target=b.center)
page.add(pointer,start=a.middle_right,end=b.middle_left,start_offset=(2mm,0mm),end_offset=(-2mm,0mm))

# Data mapping is resolved before the physical endpoint offset.
p=plot(size=(135mm,73mm),plot_area=box(offset=(18mm,6mm),size=(100mm,48mm)),
 x=axis(range=(2,6),label="Pair separation (Å)"),
 y=axis(range=(-1.3,0.3),label="Energy (eV)"))
p.hline(y=0,color="#777777",line_dash=[1pt,2pt],line_width=0.6pt)
p.scatter(x=[2.8,4.95,5.15],y=[0.174,0.073,-1.096],color="#c94c4c",marker=circle,marker_size=4.8pt)
chart=page.add(p,offset=(7mm,32mm))
peak=page.add(text("Shortest: +0.174",color="#d55e00"),offset=(54mm,34mm))
page.add(pointer,start=peak.bottom_left,end=chart.data(x=2.8,y=0.174),end_offset=(0mm,-1mm))
axial=page.add(text("Axial: -1.096",color="#d55e00"),offset=(38mm,67mm))
page.add(pointer,start=axial.bottom_left,end=chart.data(x=5.15,y=-1.096),end_offset=(-1mm,0mm))
page.add(pointer,start=(130mm,55mm),end=chart.data(x=4.95,y=0.073),line_color="#087f8c")
```

![line-connections.lay 渲染结果](../../site/media/gallery-positioning-line-connections-960.webp)

源码 · [line-connections.lay](../../examples/gallery/positioning/line-connections.lay)

<!-- /example -->

`start_offset/end_offset` 默认 `(0,0)`，裸值使用画布单位。`start_offset_space/end_offset_space` 默认 `"container"`；设为 `"target"` 时沿对应路径锚点的切线和左法线偏移，尖角须先选择 `with_side(...)`。数据锚点和普通布局锚点没有路径方向。

整体 `offset` 最后同时平移两端；双端点时整体 `offset_space` 只接受 `"container"`。最终端点为“解析位置 + 对应端点偏移 + 整体偏移”。偏移均是物理距离，不是数据增量。在组内构建的连接随整个组缩放、旋转，组重放重新解析锚点引用。

双端点必须同时指定，与显式 `anchor/target/rotation/size` 互斥。原有带 `dx/dy` 或 `length/angle` 的线条素材仍可复用，双端点只覆盖本次实例的几何；不传双端点时继续采用素材自身几何与原有单点定位。连接结果的 `.path.start/end` 和 `.start/end` 仍可供后续标注引用。最终两端重合时报错；需要零长度头部时继续使用 `line(length=0,angle=...)`。

构造 `line()` 不要求几何；放置 `page.add(line())` 时由于没有几何和双端点，错误定位到 `add`。跨容器、未放置素材、`self` 和未索引候选集合不能用作连接端点。

## 三种几何视图

| 视图 | 含义 | 用途 |
| --- | --- | --- |
| `bounds` | 原有布局框的轴对齐外接矩形，不计描边 | 排版、对齐与间距 |
| `path` | 闭合图形的边界或线条的逻辑中心线 | 连接、曲线标注与节点定位 |
| `ink` | 填充和描边形成的区域，包含端帽、虚线及箭头头部 | 贴住绘制边缘与计算占用范围 |

`placed.top_left` 等九点简写保留原语义，等同于 `placed.bounds.top_left`。`path.bounds` 和 `ink.bounds` 是对应几何的紧致外接框；**框角不保证位于图形上**。圆角矩形、椭圆的框角和边界点应分别选取：

```lay fragment
page.add(dot, anchor=center, target=placed.bounds.top_left)
page.add(dot, anchor=center,
         target=placed.path.nearest(to=placed.bounds.top_left)[0])
page.add(dot, anchor=center,
         target=placed.ink.boundary.nearest(to=placed.bounds.top_left)[0])
```

带箭头线条的 `path` 包含完整逻辑中心线，末端不会被箭头头部截短。形状箭头的 `path` 是闭合外轮廓，其逻辑路线通过 `centerline` 查询，`.centerline.length` 返回弧长；详见[形状箭头](arrows.zh-CN.md)。线条的 `path.bounds` 可以零高度，`ink.bounds` 计入线宽、端帽及箭头头部。本轮仅支持原生矢量几何；图片与文字继续使用 `bounds`，不提取像素或字形轮廓。

## 节点、曲线段与沿途选点

```lay fragment
route = curve.path.subpaths[0]
route.start
route.end
route.nodes[2]
route.segments[1].controls[0]  # 控制点可能不在曲线上，没有路径方向
route.at(fraction=0.5)         # 整条子路径的弧长一半
route.at(distance=10 mm)      # 从起点量出的弧长
route.segments[1].at(t=0.5)   # 原始曲线段参数，不等同于弧长一半
route.between(route.nodes[1], route.nodes[3]).at(fraction=0.5)
```

节点与段索引遵循原始几何定义，不随渲染细分数量改变；一个 `arc_to` 仍是一个逻辑段。多个子路径上的连续遍历操作须先选择 `subpaths[i]`。闭合路径保留起点与遍历方向，`start` 和 `end` 的坐标可以重合；跨闭合接缝必须显式写 `between(..., wrap=true)`。`between` 两端必须来自同一实例、同一几何路径和同一子路径，不能混用重合实例的点。

默认在当前容器中测量：不等比缩放会改变弧长、最近点及极值位置。`route.in_space("local")` 按原始局部几何测量，`in_space("parent")` 恢复容器测量；所有结果仍转换为当前容器中的锚点。直接访问外接框时，九点遵循所选测量空间的矩形。

## 搜索始终返回集合

```lay fragment
route.nearest(to=another.bounds.center)[0]
route.extrema(axis="y")[0]
route.inflections()[0]
route.corners()[0]
route.intersections(ray(origin=another.bounds.center, direction=(1, 0)))[0]
```

即使只有一个候选，也必须显式索引后才能传给 `target`。无结果返回空集合，索引越界报 `E_INDEX`；可用 `len(candidates)` 检查数量，或 `for point in candidates` 逐一放置。候选按子路径、原始段、段内参数排序；相邻段共享节点去重，自交处不同路径位置保留各自身份。连续重合、无限多个全局最近点报告 `E_GEOMETRY`，不会擅自采样成有限候选。

`extrema` 返回所选空间中的局部坐标极值，普通端点和常量区间不算孤立极值；`inflections` 返回曲率改变符号的平滑拐点；`corners` 返回方向不平滑的连接节点。射线只取正向部分，方向 `(dx,dy)` 在路径所选测量空间中解释，方向不能为零。

## 自身锚点、方向与偏移

```lay fragment
point = placed.path.at(fraction=0.5)
page.add(curve, anchor=self.path.start, target=point,
         offset=(2 mm, 3 mm), offset_space="target",
         rotation=point.tangent_angle)
```

`self` 是本次素材的符号根，仅在 `anchor` 中绑定，尺寸与变换完成后才解析；自身选择器不能依赖另一个实例。旧九点与 `anchor="start"/"end"` 保留原有变换语义。

路径锚点提供 `tangent`、`normal`（两个无单位分量）及 `tangent_angle`。正法线是沿遍历方向的左侧；在页面坐标中向右的切线对应向上的正法线。尖角或尖点方向不唯一时，用 `point.with_side("incoming")` 或 `with_side("outgoing")` 选择，未指定时方向查询报 `E_ANCHOR_DIRECTION`。`start/end` 分别采用出射/入射方向；单纯定位无需方向。

| 参数 | 含义 | 默认 |
| --- | --- | --- |
| `anchor` | 布局锚点名称或 `self` 几何选择器 | `top_left` |
| `target` | 同一容器中的已放置实例锚点 | 当前容器左上角 |
| `offset` | 两个物理长度分量 | `(0 mm, 0 mm)` |
| `offset_space` | `container` 为容器横纵方向；`target` 为目标切线、左法线方向 | `container` |
| `rotation` | 围绕实例中心旋转，也接受 `point.tangent_angle` | `0deg` |

## 图表内部部件

```lay fragment
chart.plot_area.bounds.top_left
chart.axes["x"].bounds.bottom_center   # 完整轴组件：轴线、刻度与标题
chart.axes["x"].spine.path.at(fraction=0.5)
chart.axes["x"].label.bounds.center
chart.axes["x"].min                    # 数值范围最小端
chart.axes["x"].max                    # 数值范围最大端
chart.data(x=2, y=1.8)
```

轴组件的九点简写对应完整组件布局框；轴线通过 `spine` 单独选择。横向、纵向和 top/bottom/left/right 侧的轴都使用同一模型。`min/max` 根据数值域而非页面方向命名，反向轴不会交换数值含义。断轴的 `spine.path` 有多条子路径，连续遍历需先选一条。旧 `plot_*` 与 `axis(name="x",anchor="center")` 写法保留原变换语义。

实例身份、部件与选点条件保存在引用中；组重放和图表重新排版后，会重新计算路径、部件、数据锚点及直接读取的 `tangent_angle` 等测量值。

[完整接口清单](interface-reference.zh-CN.md) · [单位与尺寸](units.zh-CN.md) · [旋转与图层](#transforms) · [组与复用](groups.zh-CN.md)

<a id="geometry-model"></a>

## 几何视图与测量空间

类型参考列出全部视图成员和方法，源码身份与测量空间规则见上文；复合路径连续遍历前先选 `.subpaths[i]`。

下例分别读取实例、布局框、真实路径及绘制区域；同一个九点接口也能用于图表区域、完整坐标轴、标签、刻度和指数标签。红点标记布局框，蓝点标记绘制边界，黄色点标记控制点和轴标签。控制点须通过 `.segments[i].controls[j]` 选取；它提供位置，但通常不在曲线上。

<!-- example:examples/manual/geometry-members.lay collapse -->

<details><summary>完整源码（70 行）</summary>

```lay
# Views retain their own meaning even though they share the nine-point API.
page=canvas(size=(145mm,120mm),background="#ffffff")
function mark_frame(view,color) {
    for location in [view.top_left,view.top_center,view.top_right,
                     view.middle_left,view.center,view.middle_right,
                     view.bottom_left,view.bottom_center,view.bottom_right] {
        page.add(ellipse(size=(1.5mm,1.5mm),fill=color),anchor=center,target=location)
    }
}
curve=page.add(path(commands=[move_to(0mm,20mm),
    cubic_to(15mm,-5mm,40mm,40mm,60mm,20mm)],
    border_color="#0072b2",border_width=1mm),offset=(15mm,12mm))
marked=mark_frame(curve,"#df6e70")
layout=curve.bounds
marked=mark_frame(layout,"#df6e70")
page.add(rect(size=(layout.width,layout.height),border_color="#df6e70",
              border_width=0.15mm),target=layout.top_left)
marked=mark_frame(curve.path,"#009e88")
marked=mark_frame(curve.path.bounds,"#009e88")
painted=curve.ink
marked=mark_frame(painted.bounds,"#287dc3")
boundary=painted.boundary
page.add(ellipse(size=(2mm,2mm),fill="#287dc3"),anchor=center,
         target=boundary.nearest(to=layout.top_left)[0])

# List indices refer to original subpaths, segments, nodes and controls.
route=curve.path.subpaths[0]
same_route=route.path
segment=route.segments[0]
node=route.nodes[1]
control=segment.controls[0]
all_controls=segment.controls
for location in [route.start,route.end,node,control,all_controls[1]] {
    page.add(ellipse(size=(2mm,2mm),fill="#e69f00"),anchor=center,target=location)
}
point=segment.at(t=0.5)
coordinate=(point.x,point.y)
page.add(text("t = 0.5",font_size=6pt),offset=(coordinate[0]+2mm,coordinate[1]-4mm))
direction=point.tangent
left_normal=point.normal
page.add(line(length=7mm,line_color="#009e88"),anchor=self.path.start,
         target=point,rotation=point.tangent_angle)
page.add(ellipse(size=(2mm,2mm),fill="#009e88"),anchor=center,
         target=point,offset=(left_normal[0]*5mm,left_normal[1]*5mm))
page.add(ellipse(size=(2mm,2mm),fill="#009e88"),anchor=center,
         target=point,offset=(direction[0]*5mm,direction[1]*5mm))
box_point=layout.top_left
page.add(text("Bounds / path / ink",font_size=9pt),
         offset=(box_point.x,box_point.y-5mm))

# Plot areas, complete axes, labels, ticks and exponent labels are components.
p=plot(size=(105mm,50mm),x=axis(range=(0,4000),notation=offset,
       exponent=3,label="Time"),y=axis(range=(0,5),label="Signal"))
p.line(x=[0,1000,2000,3000,4000],y=[1,2,4,3,4])
chart=page.add(p,offset=(15mm,65mm))
area=chart.plot_area
marked=mark_frame(area,"#df6e70")
marked=mark_frame(area.bounds,"#df6e70")
axes=chart.axes
horizontal=axes["x"]
marked=mark_frame(horizontal,"#009e88")
marked=mark_frame(horizontal.bounds,"#009e88")
marked=mark_frame(horizontal.label,"#e69f00")
marked=mark_frame(horizontal.exponent,"#e69f00")
tick=horizontal.ticks[0]
marked=mark_frame(tick,"#e69f00")
for location in [horizontal.min,horizontal.max,
                 horizontal.spine.path.at(fraction=0.5)] {
    page.add(ellipse(size=(2mm,2mm),fill="#287dc3"),anchor=center,target=location)
}
```

</details>

![geometry-members.lay 渲染结果](../../site/media/manual-geometry-members-960.webp)

源码 · [geometry-members.lay](../../examples/manual/geometry-members.lay)

<!-- /example -->

`point.x` 与 `point.y` 返回当前容器中的物理坐标；`point.tangent` 和 `point.normal` 返回两个无量纲分量，分别可用 `[0]` 和 `[1]` 读取。乘以物理长度可计算偏移，正法线始终在遍历方向左侧。`target=point` 保留锚点引用；数值二元组可用于 `offset`。重新放置后的依赖关系见[组合源码](../../examples/manual/geometry-composition.lay)。

[几何视图类型](interface-reference.zh-CN.md#几何视图类型)

<a id="transforms"></a>

## 旋转与图层

<!-- example:examples/gallery/positioning/rotation.lay static -->

```lay
# Gallery: positioning / rotation
page = canvas(name="Rotated instance", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Rotated instance", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
tile = rect(size=(47 mm, 24 mm), fill="#e4b65f", border_color="#965f32", border_width=0.6 mm)
page.add(tile, anchor=center, target=page.center, rotation=27 deg)
marker = ellipse(size=(3 mm, 3 mm), fill="#203864")
page.add(marker, anchor=center, target=page.center)
# END DEMO
```

![rotation.lay 渲染结果](../../site/media/gallery-positioning-rotation-960.webp)

源码 · [rotation.lay](../../examples/gallery/positioning/rotation.lay)

<!-- /example -->

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `rotation` | 旋转角 | 0 |
| `opacity` | 不透明度 | 1 |

### 常见用法

画布和布局使用物理尺寸。可用单位为 `mm`、`cm`、`in/inch`、`pt` 和 `px`；`px` 按画布的 `layout_dpi` 换算，默认值为 96。`--dpi` 决定位图导出的像素数，不改变 SVG、PDF 的物理尺寸或对象位置。例如 160 × 100 mm 的画布按 300 DPI 导出约为 1890 × 1181 px。

放置时，`anchor` 指当前实例的锚点，`target` 指画布、当前组或此前创建的实例的锚点；`offset` 在目标位置上增加偏移：

九个锚点是 `top_left`、`top_center`、`top_right`、`middle_left`、`center`、`middle_right`、`bottom_left`、`bottom_center`、`bottom_right`。相对定位只能引用同一坐标空间中已经创建的实例。`add` 顺序也是从底到顶的绘制顺序。实例可以设置 `rotation`、`opacity`；图片实例还可分别设置 `size`、`fit` 和 `crop`。同一张图片放置多次时，各实例的缩放和裁剪互不影响。

### 限制与相关主题

[单位与尺寸](units.zh-CN.md) · [放置与锚点](anchors.zh-CN.md) · [组与复用](groups.zh-CN.md)
