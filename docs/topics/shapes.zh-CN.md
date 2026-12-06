# 形状与路径

闭合形状用 fill 填充内部、border_* 描边；开放线条用 line_* 描边。path(commands=...) 保留源码节点和曲线段，不以渲染细分点代替几何身份。线身与头部只影响 ink，完整中心线仍到达逻辑端点。

<!-- example:examples/manual/line.lay -->

```lay
# Minimal complete example: line
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(line(length=55mm,angle=20deg,start_cap=round,end_head=head(shape=triangle,size=(6mm,5mm)),line_width=2mm),offset=(12mm,15mm))
# Geometry-free material: its endpoints are supplied when placed.
wire=line(line_color="#087f8c",end_head=head(shape=open))
a=page.add(rect(size=(18mm,10mm),fill="#e0f1ef"),offset=(10mm,50mm))
b=page.add(rect(size=(18mm,10mm),fill="#e0f1ef"),offset=(70mm,55mm))
page.add(wire,start=a.middle_right,end=b.middle_left,start_offset=(2mm,0mm),end_offset=(-2mm,0mm))
```

![line.lay 渲染结果](../../site/media/manual-line-960.webp)

源码 · [line.lay](../../examples/manual/line.lay)

<!-- /example -->

line() 或只带样式的 line(...) 可作为未指定几何的素材，在 add 中用 start/end 连接两点；也可沿用 dx/dy 或 length/angle 定义，二者互斥。构造可省略几何，放置必须能确定几何。start_head 反向沿起点切线，end_head 沿终点切线；triangle/open/stealth 以尖定位，dot/diamond/bar 以中心定位。零长度显式 angle 可生成独立头部。

<!-- example:examples/gallery/shapes/path-commands.lay -->

```lay
# Gallery: shapes / path-commands
page = canvas(name="Path commands", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Path commands", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
curve = path(commands=[
    move_to(0 mm, 27 mm),
    line_to(12 mm, 5 mm),
    quad_to(23 mm, -5 mm, 35 mm, 10 mm),
    cubic_to(44 mm, 24 mm, 54 mm, 7 mm, 65 mm, 13 mm),
    arc_to(12 mm, 12 mm, 0 deg, false, true, 82 mm, 27 mm)
], fill="none", border_color="#087f8c", border_width=1.5 mm,
   border_cap=round, border_join=round)
page.add(curve, target=page.top_left, offset=(13 mm, 31 mm))
# END DEMO
```

![path-commands.lay 渲染结果](../../site/media/gallery-shapes-path-commands-960.webp)

源码 · [path-commands.lay](../../examples/gallery/shapes/path-commands.lay)

<!-- /example -->

闭合子路径不接受头部；多条开放子路径各自设置端部。头部不会因短线缩小。零长度布局框沿用端帽或头部尺寸规则，path 弧长仍为零。arrow(...) 创建闭合形状箭头；线条箭头仍使用 line(...,end_head=head(...))。 未定义几何且未提供 start/end 时，错误定位到 add；两端重合的连接报错，不会自动变成零长度头部。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `path` | 路径命令与坐标 | 坐标使用长度单位 |
| `fill_rule` | 填充规则 | nonzero / evenodd |

## 常见用法

使用 rect、ellipse、polygon、polyline、path、line 创建矢量素材。路径坐标以物理单位定义；填充规则控制重叠区域和孔洞。融合只支持同一容器中已经放置的矢量实例。

[完整参数与规则](../language-reference.zh-CN.md)

## 限制与相关主题

[图像导入与裁剪](images.zh-CN.md) · [文字与字体](fonts.zh-CN.md) · [资源路径](images.zh-CN.md#resources) · [数学公式](formulas.zh-CN.md) · [填充渐变与边框](fills.zh-CN.md)

## 线段方向与端点样式

使用 `line(...,end_head=head(...))` 创建带头部的线条；使用 [arrow() 与各模板](arrows.zh-CN.md) 创建一体式形状箭头。含线条专属参数的旧 arrow 调用提供迁移提示。

```lay fragment
page.add(line(length=40mm,angle=30deg,line_width=1mm,
              start_cap="round",
              end_head=head(shape="triangle",size=(5mm,4mm))),offset=(10mm,20mm))
page.add(line(length=0mm,angle=30deg,
              end_head=head(shape="triangle",size=(5mm,4mm))),anchor=self.path.end,offset=(60mm,20mm))
```

`dx/dy` 与 `length/angle` 互斥。长度非负；非零长度默认角度为零，零长度必须显式指定角度。`0deg` 朝右，`90deg` 朝下，支持 `deg/rad`。省略角度单位按度解释。

`line`、`polyline`、开放 `path` 和 `arc` 共用 `start_head/end_head` 和 `start_cap/end_cap`。端帽为 `butt/round/square`；line/polyline/arc 继承 `line_cap`，path 继承 `border_cap`，虚线内部保留对应的基础端帽。头部形状为 `triangle/open/stealth/dot/diamond/bar`，可独立设置 `size`、`fill`、`border_color`、`border_width` 和 `opacity`。三角、V 形、内凹头部以尖端定位；圆点、菱形、横杠以中心定位。size 是沿头部朝向和横向的物理尺寸，dot 使用椭圆轮廓，bar 使用矩形轮廓。

头部默认纵向尺寸为 `max(4×线宽,1.5mm)`，横向尺寸为 `max(0.9×纵向尺寸,线宽)`。闭合头部默认继承线色且无描边；open 默认无填充，描边继承线色和线宽。头部尺寸不随线长缩小，短线可只有头部，`ink.bounds` 反映实际占用。零长度没有线身；无头部时 round/square 端帽可画点或方块。

零长度线的布局框按头部或端帽的几何占用计算，与透明度无关；无头部的 butt 端帽保留线宽大小的布局框，但不产生绘制区域。起点与终点仍然重合，弧长为零。用 `anchor=self.path.end` 将这个点对齐到目标，调整头部尺寸时该点保持不变。

逻辑 `path` 保留完整原始中心线，尖头的尖与 `path.start/end` 重合，线条的描边可以进入头部内部。完整描边生成后，端部裁剪包络约束尖端附近外露的描边，避免按中心线交点提前截短。圆点、菱形和横杠的中心与端点重合。重叠区域使用头部属性，同样式区域合并后绘制，防止半透明颜色叠加；闭合空心头部内部留空，开放 V 形内部保留线条。曲线头部按端点一侧切线定向，方向无法确定时报错。多子路径分别使用端点样式，带头部的素材不能包含闭合子路径。

```lcss
.pointer {
  start-cap: round;
  end-head: head(shape="triangle",size=(5mm,4mm),fill="#0072b2");
  line-color: hsv(200 0.7 0.8 / 0.6);
}
```
