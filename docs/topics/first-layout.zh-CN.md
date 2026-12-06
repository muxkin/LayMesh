# 第一张版面

从一个页面、两个卡片和标题开始，观察绝对偏移与相对定位的差异。页面大小采用物理长度，坐标原点在左上，x 向右、y 向下。

<!-- example:examples/manual/add.lay -->

```lay
# Minimal complete example: add
page=canvas(size=(100mm,75mm),background="#ffffff")
material=rect(size=(25mm,18mm),fill="#087f8c")
a=page.add(material,offset=(10mm,10mm))
page.add(material,anchor=top_left,target=a.bottom_right,offset=(3mm,3mm))
```

![add.lay 渲染结果](../../site/media/manual-add-960.webp)

源码 · [add.lay](../../examples/manual/add.lay)

<!-- /example -->

上图用 `target=a.bottom_right` 和 `offset=(3mm,3mm)` 放置第二个实例；下图用 `target=left.top_right` 横向拼接两张卡片，并将标题的 `anchor=center` 对齐到 `left.center`，因此字号变化时仍保持居中。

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

add 的默认 anchor 是 top_left，offset 沿容器方向。页面不会自动增大，超出页面的对象可能在导出时被裁切。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `size` | 画布物理尺寸 | 示例：160 × 100 mm |
| `anchor` | 实例定位点 | top_left |

## 素材与实例

`card` 定义可复用的图形，两个 `page.add(card, ...)` 创建两个实例。`left.center` 用于把标题放在第一个实例中心。完整源码可直接在源码标签中查看和复制。

## 导出与检查

```sh
laymesh validate examples/hello.lay
laymesh render examples/hello.lay -o hello.svg
laymesh render examples/hello.lay -o hello.pdf
laymesh render examples/hello.lay -o hello.png --dpi 300
```

## 限制与相关主题

[第一张数据图](first-plot.zh-CN.md)
