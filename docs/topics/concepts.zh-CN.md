# 基本概念

先建立页面，再定义素材，最后用 add 建立实例。素材保存可复用的内容和默认样式；实例保存本次尺寸、变换和位置。仅定义素材不会产生绘制，实例的锚点才具有容器坐标。

<!-- example:examples/manual/canvas.lay -->

```lay
# Minimal complete example: canvas
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(text("Physical page",font_size=12pt),offset=(5mm,5mm))
```

![canvas.lay 渲染结果](../../site/media/manual-canvas-960.webp)

源码 · [canvas.lay](../../examples/manual/canvas.lay)

<!-- /example -->

同一素材可放置多次。保存 add 的返回值，后续实例就能通过它的 bounds 或 path 建立相对定位。改变素材的默认尺寸不会追溯修改已完成的放置。

<!-- example:examples/hello.lay -->

```lay
page = canvas(size=(160 mm, 100 mm), background="#ffffff")

card = rect(size=(60 mm, 30 mm),
            fill="#e7f4fa", border_color="#28618a", border_width=0.4 mm)
left = page.add(card, target=page.top_left, offset=(12 mm, 15 mm))
page.add(card, target=left.top_right, offset=(8 mm, 0 mm))

title = text(content="Hello LayMesh", font_size=14 pt, color="#203864")
page.add(title, anchor=center, target=left.center)
```

![hello.lay 渲染结果](../../site/media/hello-960.webp)

源码 · [hello.lay](../../examples/hello.lay)

<!-- /example -->

不要把 rect(...) 的结果当作页面实例查询 top_left；先使用 placed=page.add(material)。入口只允许一个 canvas，模块负责提供素材和函数。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `canvas` | 创建入口画布 | 单一入口画布 |
| `add` | 创建放置实例 | 按添加顺序绘制 |

## 常见用法

素材定义可以复用；add 创建放置实例。画布是页面，组是局部坐标容器，图表是可放置的素材。只有需要后续引用的实例才必须命名。

[完整参数与规则](../language-reference.zh-CN.md)

## 限制与相关主题

[安装与验证](install.zh-CN.md)
