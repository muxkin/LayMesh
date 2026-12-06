# 图像导入与裁剪

image 定义外部图片素材，add 决定实例尺寸、裁剪和适配。crop 的 box 使用 0–1 归一化图片坐标，先裁剪，再按目标 size 适配。

<!-- example:examples/manual/image.lay -->

```lay
# Minimal complete example: image
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(image(src="../assets/photo.png"),size=(55mm,auto),offset=(8mm,8mm))
```

![image.lay 渲染结果](../../site/media/manual-image-960.webp)

源码 · [image.lay](../../examples/manual/image.lay) · 依赖 · [photo.png](../../examples/assets/photo.png)

<!-- /example -->

同一图片分别放置完整版本和局部细节。contain 保留全部内容，cover 覆盖目标框并裁掉溢出，stretch 直接拉伸；单边 size 配 auto 可保持裁剪后的比例。

<!-- example:examples/gallery/images/crop.lay -->

```lay
# Gallery: images / crop
page = canvas(name="Independent crop", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Independent crop", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
picture = image(src="../assets/sample.png")
first = page.add(picture,size=(53 mm, auto), target=page.top_left, offset=(7 mm, 26 mm))
page.add(picture,size=(44 mm, auto), crop=box(offset=(0.4, 0), size=(0.6, 1)),
         target=first.top_right, offset=(9 mm, 0 mm))
# END DEMO
```

![crop.lay 渲染结果](../../site/media/gallery-images-crop-960.webp)

源码 · [crop.lay](../../examples/gallery/images/crop.lay) · 依赖 · [sample.png](../../examples/gallery/assets/sample.png)

<!-- /example -->

SVG 内容先经过安全白名单；不支持 SVG crop。TIFF 支持单页无符号 8/16 位灰度或 RGB，可带 Alpha；多页、带符号和浮点 TIFF 不支持。GIF 和动态 WebP 取首帧；16 位强度不自动拉伸。图片只有布局框，不根据像素提取 path 或 ink。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `src` | 图片路径 | 必填 |
| `fit` | 图片框适配 | contain / cover / stretch |
| `crop` | 源图裁剪 | 可选 |

## 常见用法

支持 PNG、JPEG、BMP、WebP、GIF、ICO、PNM（PBM/PGM/PPM/PAM）、TGA、安全 SVG，以及单页无符号 8/16 位灰度或 RGB TIFF（可带 Alpha）。GIF 和动态 WebP 只取首帧，ICO 使用解码器默认主图。crop 在源图中裁剪；contain 保持完整、cover 填满并裁切、stretch 分别缩放宽高。同一素材的实例互不影响。

[完整参数与规则](../README.zh-CN.md)

## 限制与相关主题

[文字与字体](fonts.zh-CN.md) · [资源路径](#resources) · [数学公式](formulas.zh-CN.md) · [形状与路径](shapes.zh-CN.md) · [填充渐变与边框](fills.zh-CN.md)

## 透明度与 16 位强度

支持格式的透明和半透明像素在图片素材、图片填充及裁剪中保留；TIFF 的预乘 Alpha 在色彩转换前还原。16 位图片及裁剪结果在中间 PNG 中保留位深，ICC 转换使用 16 位路径。显示和 8 位导出按完整强度范围量化，不按每张图的最小、最大值增强对比度。SVG、PNG 和 PDF 中的透明度与底层图形正常叠加。

<a id="resources"></a>

## 资源路径

资源路径相对于定义资源的文件，而不是运行命令时的工作目录。素材定义、模块、独立 LCSS 各保留自己的资源来源；CLI 使用入口路径组织这些依赖。

将图片、字体和组件放在作品旁，使用相对路径。Python save_source 把绑定数据和图像写进同名 .assets 目录；分享时保留源文件与资源的相对位置。

<!-- example:examples/gallery/containers/module-import.lay -->

```lay
# Gallery: containers / module-import
import { card } from "./card-component.lay"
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

WASM 的虚拟文件映射需要提供完整依赖；不能依靠浏览器任意读取本机文件。资源加载错误会带定义文件的位置，字体名称的解析依赖运行环境。

### 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `src` | 图片或数据路径 | 相对定义文件 |
| `font_family` | 字体名称或文件 | 可选；受系统字体影响 |

### 目录关系

```text
examples/
├── assets/
│   └── Custom.ttf
└── plot/
    ├── figure.lay
    └── results.csv
```

`font_family="../assets/Custom.ttf"` 从 `plot/figure.lay` 指向上一级的字体目录；`table(src="results.csv")` 指向同目录的数据。assets 可以改名，只要同步修改相对路径。组件内部的路径相对于组件文件，而不是入口文件。

若系统已安装 DejaVu Sans，可用 `font_family="DejaVu Sans"`；上述路径用于用户提供的自定义字体。程序不携带正文字体，找不到字体时警告并画方框。

### 限制与相关主题

[图像导入与裁剪](images.zh-CN.md) · [文字与字体](fonts.zh-CN.md) · [数学公式](formulas.zh-CN.md) · [形状与路径](shapes.zh-CN.md) · [填充渐变与边框](fills.zh-CN.md)
