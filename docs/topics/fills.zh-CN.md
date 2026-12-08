# 填充渐变与边框

颜色可以是十六进制字符串或 rgb/hsv/oklch 构造值。HEX 的最后两位是 alpha，#ffffff90 约为 56.47% 不透明度。颜色 alpha 与对象、描边及祖先组的不透明度相乘。

<!-- example:examples/manual/rgb.lay -->

```lay
# Minimal complete example: rgb
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(rect(size=(60mm,30mm),fill=rgb(255,80,40,alpha=0.6)),offset=(10mm,10mm))
```

![rgb.lay 渲染结果](../../site/media/manual-rgb-960.webp)

源码 · [rgb.lay](../../examples/manual/rgb.lay)

<!-- /example -->

将颜色用于填充、文字、描边、渐变 stop 和图表配色。linear_gradient 与 radial_gradient 使用布局框的归一化坐标；hatch 是物理间距图案，image_fill 将图片适配到形状内部。

<!-- example:examples/gallery/shapes/linear-gradient.lay -->

```lay
# Gallery: shapes / linear-gradient
page = canvas(name="Linear gradient", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Linear gradient", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
paint = linear_gradient(start=(0, 0), end=(1, 1),
                        stops=[(0, "#f8cf7b"), (0.5, "#ed8770"), (1, "#8f5fa5")])
page.add(rect(size=(75 mm, 42 mm), border_radius=5 mm, fill=paint),
         target=page.top_left, offset=(22 mm, 27 mm))
# END DEMO
```

![linear-gradient.lay 渲染结果](../../site/media/gallery-shapes-linear-gradient-960.webp)

源码 · [linear-gradient.lay](../../examples/gallery/shapes/linear-gradient.lay)

<!-- /example -->

RGB 为 0–255，HSV 的 S/V 和 OKLCH 的 L 为 0–1，C 非负，alpha 为 0–1；非法或非有限值报错。OKLCH 超色域压缩色度并提示映射。当前不提供 HSL/CMYK。

## 参数

| 参数 | 用途 | 默认或要求 |
| --- | --- | --- |
| `fill` | 颜色或渐变 | 也接受 none |
| `border_* / line_*` | 闭合与开放描边设置 | 默认值与选项见共享参考 |

## 常见用法

fill 支持颜色、none、渐变、hatch 与 image_fill。闭合轮廓使用 border_*，开放描边使用 line_*，LCSS 类可复用设置。outline(...) 已移除；渐变描边尚未实现。

[完整参数与规则](../language-reference.zh-CN.md)

## 限制与相关主题

[图像导入与裁剪](images.zh-CN.md) · [文字与字体](fonts.zh-CN.md) · [资源路径](images.zh-CN.md#resources) · [数学公式](formulas.zh-CN.md) · [形状与路径](shapes.zh-CN.md)

## RGB、HSV、OKLCH 与透明度

支持 `#RGB/#RGBA/#RRGGBB/#RRGGBBAA`，最后一组是透明度，例如 `#ffffff90` 的透明度为 144/255。也可用 `rgb(255,80,40,alpha=0.6)`、`hsv(200deg,0.7,0.8,alpha=0.6)`、`oklch(0.7,0.15,200deg,alpha=0.6)`。颜色字符串与 LCSS 使用 `rgb(255 80 40 / 0.6)`、`hsv(200 0.7 0.8 / 0.6)`、`oklch(0.7 0.15 200 / 0.6)`。HSV 是 LayMesh 扩展；CMYK 暂不支持。

RGB 通道为 0–255，HSV 饱和度和明度为 0–1，OKLCH 明度为 0–1、色度非负，透明度为 0–1。色相支持 deg/rad，默认度数。OKLCH 保留源通道，使用恒定明度和色相、二分降低色度的固定算法映射到 sRGB（48 次迭代）。面板显示映射提示，CLI、WASM 与三种导出使用相同结果。

颜色透明度与绘制 opacity 相乘。填充、描边、文字、渐变和色标共用规则；颜色列表继续按 RGB 通道线性插值，同时插值透明度。

<a id="gradients"></a>

## CSS 渐变与多层背景

[对照画廊：原始配方、跨端输出与差异说明](../benchmarks/gradients-2026-10-19/gallery.html)

[填充构造器](fills.zh-CN.md) · [Open Props](style-open-props.zh-CN.md) · [属性参考](style-properties.zh-CN.md)

### 几何与色标

`gradient(css="...")` 和 CSS 填充支持 `linear-gradient`、`radial-gradient`、`conic-gradient` 及三种 `repeating-*` 形式。几何遵循 [CSS Images](https://www.w3.org/TR/css-images-4/#gradients)：线性方向支持角度和 `to top right`；径向支持圆、椭圆、显式尺寸及最近／最远边或角。中心可位于对象框外。圆锥渐变的零度指向正上方，顺时针增加。

线性／径向色标支持物理长度和百分比；圆锥色标支持百分比及 `deg`、`rad`、`grad`、`turn`，也可使用混合 `calc()`。一个颜色可有两个位置，相同位置保留硬边。缺省位置在色标修正后分配，中点提示使用标准幂函数。负值和超过 100% 的位置保留到最终几何计算。重复渐变保留首末色标的周期与相位；零长度周期使用标准平均颜色规则。

长度根据 `layout_dpi`、当前／根字体和画布尺寸计算；导出 DPI 不改变布局。`linear_gradient`、`radial_gradient` 保持已有归一化坐标接口；`conic_gradient(stops=...,center=(0.5,0.5),angle=0deg)` 提供同类可复用 paint。完整色标语法使用 `gradient(css=...)`。

### 颜色插值

`in <space>` 支持 `srgb`、`srgb-linear`、`display-p3`、`display-p3-linear`、`a98-rgb`、`prophoto-rgb`、`rec2020`、`xyz`／`xyz-d65`、`xyz-d50`、`lab`、`lch`、`oklab`、`oklch`、`hsl`、`hwb`。极坐标空间支持 `shorter`、`longer`、`increasing`、`decreasing hue` 四条色相路径。缺失分量和透明度预乘遵循 [CSS Color 4](https://www.w3.org/TR/css-color-4/#interpolation)。

源通道保持浮点精度，插值完成后再映射到输出 sRGB。传统 RGB／命名色／HSL／HWB 默认使用 sRGB 插值，现代颜色默认使用 OKLab。Rust 统一完成颜色计算，对复杂插值按误差细分色标，并保留硬边的重复位置。原生与浏览器 WASM 侧的 `vello_cpu` 消费相同结果。本接口不包含自定义颜色配置文件或渐变之间的形变动画。

### 多层背景

```lcss
.card {
  background-color: #f8fafc;
  background-image: linear-gradient(90deg,#f008,transparent), url("texture.png");
  background-size: auto, cover;
  background-position: center, right bottom;
  background-repeat: no-repeat;
}
```

第一张图在最上层，底色位于全部图层下方。图像、位置、尺寸、平铺列表按序匹配，较短列表重复，超出部分忽略；`none` 仍占一层。`background` 简写重置各分项，底色仅允许写在最后一层。非法声明不会抹掉前面的有效声明。

`background-size` 支持一或两个长度／百分比、`auto`、`cover`、`contain`。`background-position` 支持百分比、长度、方向关键字和边缘偏移。`background-repeat` 支持 `repeat`、`no-repeat`、`repeat-x`、`repeat-y`、`space`、`round` 和双轴配置。定位区域仍为 LayMesh 对象布局框，图层按对象路径和圆角裁切；对象透明度、边框和阴影只施加一次。不引入浏览器滚动、attachment 或 padding/content-box 定位和裁切模型。

<!-- example:examples/manual/gradient-composition.lay -->

```lay
page=canvas(size=(160mm,105mm),background="#f1f5f9")
style {
 .card { background:radial-gradient(at 20% 20%,#ffffffcc,transparent),conic-gradient(from 45deg in oklab,#fb923c,#60a5fa,#a78bfa,#fb923c) #ffffff;border-radius:5mm;border:0.3mm solid #334155;box-shadow:1mm 2mm 2mm #0003; }
 .tiles { background:linear-gradient(45deg,#0ea5e9,#1e3a8a) center / 12mm 10mm space round #e2e8f0;border-radius:3mm; }
}
page.add(rect(size=(65mm,42mm),class="card"),offset=(10mm,10mm))
page.add(rect(size=(65mm,42mm),class="tiles"),offset=(85mm,10mm))
wheel=conic_gradient(stops=[(0,"#f97316"),(0.5,"#2563eb"),(1,"#f97316")])
page.add(ellipse(size=(30mm,30mm),fill=wheel,border_width=0),offset=(15mm,65mm))
ink=gradient(css="linear-gradient(to right in oklch longer hue,oklch(65% .15 30),oklch(65% .15 250))")
page.add(text("Gradient",font_family="DejaVu Sans",font_size=32pt,font_weight=700,text_fill=ink,text_stroke_color="#ffffff",text_stroke_width=0.3pt),offset=(58mm,70mm))
```

![gradient-composition.lay 渲染结果](../../site/media/manual-gradient-composition-960.webp)

源码 · [gradient-composition.lay](../../examples/manual/gradient-composition.lay)

<!-- /example -->

### 预览与导出

原生预览、VS Code、网站与离线 HTML 共用同一套纯 Rust `vello_cpu` 渐变光栅化。显示列表版本 2 引入圆锥填充；当前版本 3 增加对象效果，读取端仍接受版本 1、2，跨版本增量更新会替换完整基线。

SVG／PDF／PPTX 保留可表达的矢量，必要时按所选导出 DPI 仅将填充区域转为局部位图，其他文字、描边继续使用已有输出路径。正常兜底静默完成；栅格区域沿用分块内存预算，尺寸无法满足或输出失败仍报错。技术记录放在导出任务和 PPTX 对象名称中，不逐对象弹出警告。

目标格式无法表达重叠填充与描边的隔离透明度时，将该对象局部合成后再施加一次透明度，其他对象不受影响。离线放映版 PDF 会检查导出库采样函数的颜色误差，仅在无法保留已解析颜色时对填充使用局部兜底。

验证脚本为 `scripts/test-gradient-parity.cjs`，保留原始库 CSS，记录浏览器版本、sRGB 条件、引擎／库哈希、可编辑输入与实际输出。浏览器近似可能与标准公式不同，例如 Chromium 用九个插入色标近似中点提示；这类差异必须单独报告，不能计作像素对照通过。
