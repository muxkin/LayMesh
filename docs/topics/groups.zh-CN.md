# 组与复用

group 是带局部坐标的可复用容器。先向组添加实例，再把整个组放入页面。组内 target 引用同一组内已经存在的实例，组的放置会重放这些关系。

<!-- example:examples/manual/group.lay -->

```lay
# Minimal complete example: group
page=canvas(size=(100mm,75mm),background="#ffffff")
g=group()
a=g.add(rect(size=(35mm,20mm),fill="#e6f2f3"))
g.add(text("Reused"),target=a.center,anchor=center)
page.add(g,offset=(8mm,8mm))
page.add(g,offset=(55mm,38mm),rotation=15deg)
```

![group.lay 渲染结果](../../site/media/manual-group-960.webp)

源码 · [group.lay](../../examples/manual/group.lay)

<!-- /example -->

用组组合底板、标题和连接线，可以多次放置、旋转或缩放。fuse 是另一项操作：把同容器中已放置的两个矢量实例合并成一个新轮廓，原实例退出绘制和引用。

<!-- example:examples/gallery/containers/group-reuse.lay -->

```lay
# Gallery: containers / group-reuse
page = canvas(name="Reusable group", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Reusable group", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
card = group()
base = card.add(rect(size=(38 mm, 28 mm), border_radius=3 mm, fill="#d8f0ec",
                     border_color="#087f8c", border_width=0.5 mm), target=card.top_left)
card.add(ellipse(size=(10 mm, 10 mm), fill="#f2ab47"),
         anchor=center, target=base.center)
first = page.add(card, target=page.top_left, offset=(8 mm, 30 mm))
page.add(card,size=(52 mm, 38 mm), target=first.top_right,
         offset=(11 mm, -3 mm))
# END DEMO
```

![group-reuse.lay 渲染结果](../../site/media/gallery-containers-group-reuse-960.webp)

源码 · [group-reuse.lay](../../examples/gallery/containers/group-reuse.lay)

<!-- /example -->

第一次放置封存组，之后不能添加子项。组不能包含自身；不同容器的锚点不能直接混用。fuse 不接受图片、文字或组，也不公开通用布尔运算。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `width / height` | 组实例缩放尺寸 | 可选；连同子元素缩放 |
| `target / offset` | 容器中的位置 | 组内使用局部坐标 |

## 常见用法

先完成组内放置，再把组加入画布。组可复用和嵌套；缩放组会同时缩放其子元素，包括文字与线宽。

[完整参数与规则](../README.zh-CN.md)

## 限制与相关主题

[单位与尺寸](units.zh-CN.md) · [放置与锚点](anchors.zh-CN.md) · [旋转与图层](anchors.zh-CN.md#transforms)

<a id="modules"></a>

## 函数与模块

function 把计算或素材组合封装为可复用逻辑；组件 .lay 文件用 export 暴露变量和函数，入口文件推荐用 Python 风格的 `from "./mod.lay" import a, b as c`（多行可用括号 `from "./mod.lay" import (...)`）选择名称并可重命名，同时也兼容 `import { a, b as c } from "./mod.lay"`。

函数可接受尺寸、标题或端帽变量并返回素材或组。预定义变量在模块中同样可用，用户或模块自己的同名变量优先；模块中的资源路径相对于模块文件。

<!-- example:examples/gallery/containers/module-import.lay -->

```lay
# Gallery: containers / module-import
from "./card-component.lay" import card
page = canvas(name="Imported component", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Imported component", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
first = page.add(card("A"), target=page.top_left, offset=(8 mm, 29 mm))
page.add(card("B"), target=first.top_right, offset=(13 mm, 0 mm))
# END DEMO
```

![module-import.lay 渲染结果](../../site/media/gallery-containers-module-import-960.webp)

源码 · [module-import.lay](../../examples/gallery/containers/module-import.lay) · 依赖 · [card-component.lay](../../examples/gallery/containers/card-component.lay)

<!-- /example -->

导入名只读，循环导入与缺失导出报错。模块不创建或直接绘制入口 canvas；主文件应先建立 canvas 再使用导入组件。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `from ... import ...` | 导入本地组件（推荐） | 路径相对导入文件；支持 `as` 别名与括号多行，兼容 `import { ... } from ...` |
| `function` | 定义可复用函数 | 组件模块不创建入口画布 |

### 常见用法

模块路径只允许本地相对 `.lay` 文件。模块用 `export` 导出常量、素材、组或函数；可继续导入其他模块，导入名只读。入口画布须在使用导入值前建立，组件模块不能创建或直接绘制入口画布。缺失导出、循环导入均报错。完整例子见[scripted.lay](../../examples/scripted.lay)与[card.lay](../../examples/components/card.lay)。

### 限制与相关主题

[变量与表达式](../language-reference.zh-CN.md#values) · [条件与循环](../language-reference.zh-CN.md#control-flow)

使用[库作者文档注释](library-docs.zh-CN.md)为可复用组件提供函数、参数和导出变量说明。
