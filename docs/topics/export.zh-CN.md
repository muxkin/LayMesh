# 导出格式与分辨率

选择矢量或光栅输出，控制分辨率并打包离线演示。

[离线 HTML / ZIP 放映与编辑](#web-export) · [跨导出后端能力矩阵](#backend-matrix)

<a id="backend-matrix"></a>

## 跨导出后端能力与降级矩阵

所有后端共用同一套 Rust `Scene → DisplayList` 管线。下表总结各导出格式对矢量、文字、特效、媒体与动画的支持边界，便于按投稿或演示场景选型：

| 特性 / 能力 | PDF (`krilla`) | SVG | PPTX (`DrawingML`) | 位图 (`PNG/TIFF/WebP/JPEG`) | 离线包 (`.zip.html`) | 视频 / 动图 (`MP4/GIF`) | Desktop (`.lmpk`) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **矢量图形与路径** | 原生矢量 | 原生可编辑路径 | 原生可编辑形状 | 按 `--dpi` 光栅化 | WASM 实时按视口渲染 | 按 `--width` 逐帧光栅化 | 4K WebGL2 实时渲染 |
| **普通文字** | 嵌入字体、可选中 | `<text>` 可选中 | 可编辑文本框（可选嵌入，未嵌入时触发 `W_PPTX_FONT`） | 光栅化 | 矢量轮廓（可选 `--html-embed-fonts`） | 光栅化 | 系统字体实时渲染 |
| **LaTeX 数学公式** | 矢量字形 + `ActualText` 可选中语义 | 矢量路径 | 矢量轮廓或 OMML | 光栅化 | 矢量轮廓 | 光栅化 | 实时矢量渲染 |
| **16-bit 颜色与透明** | 保留原始 16-bit / Alpha（可配置） | 8-bit sRGB + Alpha | 8-bit sRGB + Alpha | PNG/TIFF 支持 16-bit 与 Alpha；JPEG 不透明 | 8-bit sRGB + Alpha | 不透明合成（`--background`） | 实时透明合成 |
| **阴影 / 发光 / 柔边 / 倒影 / 3D** | `vello_cpu` 高 DPI 局部分块嵌入，主体保矢量 | 局部嵌入高 DPI PNG，主体保矢量 | 局部高 DPI PNG 回退，主体保可编辑 | `vello_cpu` 全原生逐像素一致 | `vello_cpu` WASM + WebGL2 合成 | `vello_cpu` 逐帧原生渲染 | `vello_cpu` + WebGL2 原生渲染 |
| **锥形 / 重复渐变与多层背景** | `vello_cpu` 高 DPI 分块精确还原 | 复杂渐变局部高 DPI PNG 回退 | 线性渐变原生；复杂渐变局部回退 | 全原生精确还原 | 全原生精确还原 | 全原生精确还原 | 全原生精确还原 |
| **多页文档（`.laydoc`）** | 原生多页 PDF | 需 `--page` 或 `--all-pages` | 原生多页幻灯片 | 需 `--page` 或 `--all-pages` | 完整多页 + 125 种 GL 转场 | 连续多页 + 转场时间轴 | 多页 + 60 Hz 显存 GL 转场 |
| **分步动画与交互** | 静态终态（或 `--time`/`--step` 快照） | 静态终态 | 静态幻灯片 | 静态终态（PNG 支持 `--time`/`--step`） | 完整分步放映、演讲台与可选源码编辑 | 连续时间轴渲染（需 FFmpeg） | 完整交互编辑 + 双屏演讲控制台 |
| **嵌入视频 / 音频** | 封面帧静态展示 | 封面帧静态展示 | 原生内嵌媒体播放（忽略不支持特效，`W_PPTX_MEDIA`） | 封面帧静态展示 | 原生浏览器音视频同步播放 | FFmpeg 合成完整视频与音轨 | 原生音视频与多屏同步播放 |
| **推荐场景** | 期刊投稿、打印、归档 | 矢量二次编辑、网页插图 | 合作者 PowerPoint 修改 | 期刊位图要求、缩略图、显微大图 | 零依赖分享演示、在线交互 | 论文补充视频、社交媒体展示 | 本地全功能创作与学术会议双屏演讲 |

<!-- example:examples/export/pptx-editable.lay -->

```lay
# CLI trial: ordinary text and geometry remain editable in PowerPoint.
page = canvas(name="Editable PPTX trial", size=(180 mm, 120 mm), background="#ffffff")
page.add(text("LayMesh / PPTX", font_family="DejaVu Sans", font_size=20 pt,
              color="#203864"), offset=(10 mm, 8 mm))
page.add(text("可编辑文字与矢量公式", font_family="Noto Sans CJK SC", font_size=14 pt,
              color="#203864"), offset=(10 mm, 22 mm))
page.add(text(spans=[span("Regular ", color="#203864"),
                    span("bold", font_weight=700, color="#b24d26"),
                    span(" / italic", font_style=italic, color="#087f8c")],
              font_family="DejaVu Sans", font_size=12 pt), offset=(10 mm, 34 mm))
page.add(formula(source=r"\int_0^1 x^2\,dx=\frac{1}{3}", font_size=20 pt,
                 style=display), offset=(105 mm, 19 mm))

inner = group()
inner.add(ellipse(size=(16 mm, 16 mm), fill="#f2ab47", border_width=0))
outer = group()
plate = outer.add(rect(size=(45 mm, 24 mm), fill="#d8f0ec", border_color="#087f8c",
                       border_width=0.4 mm))
outer.add(inner, anchor=center, target=plate.center)
page.add(outer, size=(54 mm, 28.8 mm), rotation=-12 deg, offset=(12 mm, 55 mm))
page.add(line(dx=45 mm, dy=0 mm, line_dash=[2 mm, 1 mm], line_width=0.6 mm,
              line_color="#203864", end_head=head()), offset=(13 mm, 91 mm))
page.add(image(src="../effects/alpha-ring.png"), size=(24 mm, 24 mm),
         rotation=15 deg, opacity=0.65, offset=(80 mm, 56 mm))

# The linear gradient is native; only the shadow layer needs PNG fallback.
warm = linear_gradient(stops=[(0, "#fff0ce"), (1, "#ad3462")])
page.add(rect(size=(35 mm, 20 mm), fill=warm, border_width=0), offset=(127 mm, 53 mm))
page.add(rect(size=(35 mm, 14 mm), fill="#3782d6", border_width=0,
              effects=[shadow(blur=1 mm, offset=(1 mm, 1 mm))]), offset=(127 mm, 85 mm))
```

![pptx-editable.lay 渲染结果](../../site/media/export-pptx-editable-960.webp)

源码 · [pptx-editable.lay](../../examples/export/pptx-editable.lay) · 依赖 · [alpha-ring.png](../../examples/effects/alpha-ring.png)

<!-- /example -->

## 导出格式

CLI、Python、Jupyter 和 VS Code 使用同一原生导出器。扩展名选择格式，`.jpg/.jpeg`、`.tif/.tiff` 等价；`.pnm` 导出 RGBA PAM。

```sh
laymesh render figure.lay -o figure.png --dpi 300 --compression best
laymesh render figure.lay -o figure.jpg --dpi 300 --quality 95 --background "#ffffff"
laymesh render figure.lay -o figure.tif --dpi 600 --compression deflate
laymesh render figure.lay -o figure.webp --dpi 300 --webp-lossless false --quality 90 --webp-method 6 --webp-alpha-quality 100
```

| 格式 | 编码参数及默认值 | 透明度与分辨率 |
| --- | --- | --- |
| SVG | 不接受位图编码参数 | 保留矢量图形、物理页面尺寸及透明度 |
| PPTX | `dpi` 仅控制局部 PNG 回退，默认 1200 | 单页或同尺寸多页文档，内嵌媒体；文字为文本框，公式可选矢量轮廓或 OMML，几何为可编辑形状；可选完整字体嵌入 |
| PDF | `pdf_image_compression=auto`、`pdf_jpeg_quality=90`、`pdf_downsample=true` | 文字和公式保持矢量；位图采用 JPEG 或无损 Flate，不采用 WebP |
| PNG | `compression=fast/default/best`，默认 `default` | RGBA；写入 DPI 元数据 |
| JPEG | `quality=1–100`，默认 90；`background="#ffffff"` | 不支持 Alpha；先与底色合成；写入 DPI 元数据 |
| TIFF | `compression=none/lzw/deflate/packbits`，默认 `lzw`，均无损 | 单页 RGBA，非预乘 Alpha；写入 DPI 元数据 |
| WebP | `webp_lossless=true`；`quality=0–100`；`webp_method=0–6`，默认 4 | RGBA；无损默认质量/压缩力度 100，有损默认质量 90；保留 Alpha |
| BMP | 无额外编码参数 | RGBA；写入 DPI 元数据 |
| GIF | `background="#ffffff"` | 单帧、最多 256 色；保留完全透明像素，半透明与底色合成 |
| ICO、TGA | 无额外编码参数 | RGBA；ICO 宽高最多 256 px；TGA 使用无压缩编码 |
| PAM、PNM | 无额外编码参数 | RGBA PAM，保留 Alpha |
| PPM、PGM、PBM | `background="#ffffff"` | 先与底色合成；RGB、灰度、黑白二值；PBM 灰度阈值 128 |

所有位图支持 `--dpi`：正数，最多 25400；CLI、Python/Jupyter 与 VS Code 省略时默认 1200 DPI。PDF 也接受 DPI，作为内嵌图片降采样上限及渐变局部回退分辨率。SVG 同样接受 DPI 控制渐变局部回退，矢量布局和路径尺寸保持不变。每轴像素数为 `round(毫米尺寸 × DPI / 25.4)`，最少 1；总像素上限为 100000000。DPI 不改变布局尺寸、字号或 `layout_dpi`。仅 PNG/JPEG/TIFF/BMP 写入密度元数据；其他格式的 DPI 控制像素尺寸。JPEG/GIF/TGA 每轴最多 65535 px，WebP 为 16383 px。

WebP 还支持 `--webp-alpha-quality 0–100`（默认 100；降低需使用有损模式）、`--webp-near-lossless 0–100`（仅无损模式，默认 100，100 完全无损）。`method` 越高编码越慢，通常文件越小；有损 `quality` 越高视觉质量越高。无损模式的 `quality` 控制压缩力度。近无损值小于 100 允许 RGB 样本近似，Alpha 仍保留。参数说明依据 [WebP 编码器文档](https://developers.google.com/speed/webp/docs/api)。

原生栅格导出使用 **8 位 sRGB RGB/RGBA**。16 位输入在解码、ICC 转换、裁剪及中间 PNG 中保留精度和原始强度范围；最终页面栅格化到 8 位。TIFF 输出不会声称提供原生 16 位精度。SVG/PDF 中的图像素材仍走现有颜色与透明度链路，详见[图片格式](images.zh-CN.md)。

## PPTX 可编辑导出

基础 PPTX 导出需要 LayMesh 0.5.0 或更新版本。公式模式请以当前引擎的 `laymesh --help` 是否列出 `--pptx-math-mode` 为准。

画布的 `background` 写入幻灯片背景属性，不占用可选中的图形。纯色和可表达的渐变使用原生填充，复杂背景可回退为背景图片。需要能拖动的底板时才显式放置矩形。

| `--pptx-math-mode` | 适用场景 |
| --- | --- |
| `vector`（默认） | 固定公式外观，保留轮廓，不能直接改写公式 |
| `auto` | 可转换的公式写成 Office 数学对象，其他公式沿用图形导出并提示 `W_PPTX_MATH` |
| `omml` | 要求公式可编辑。遇到不支持的结构或效果时终止导出 |

OMML 对象附带单个矢量形状作为兼容版本。只读取兼容版本的应用可以显示公式，但无法编辑数学结构。支持常见分式、根式、上下标、求和、积分、矩阵与分段函数。按整个表达式转换，部分命令和非等比变换不支持。Office 可能按本机数学字体重新排版，交付前请检查行内间距、上下限和边界。普通文本框也依赖目标机器的字体。

```sh
laymesh render examples/export/pptx-editable.lay -o equations.pptx --pptx-math-mode auto
```

项目配置 (`.laymesh.json`)

```json
{"export":{"pptx":{"math_mode":"auto"}}}
```

Python `render_file(..., pptx_math_mode="omml")` · VS Code `laymesh.export.pptx.mathMode`.

```sh
laymesh render examples/export/pptx-editable.lay -o figure.pptx
laymesh render figure.lay -o figure.pptx --dpi 300
```

每份源码生成一张幻灯片，保留画布物理尺寸、背景和绘制顺序。普通多行文字和支持的 Markdown 富文本按对象合并成可编辑文本框，显式断行保留为段落，自动换行由接收软件重排。关闭自动缩放。行内公式、缺字或艺术变换可能需要分开导出。默认公式为可解组的矢量轮廓。矩形、圆角矩形、椭圆和直线使用 DrawingML 原生预设；可表达的自定义路径合并填充与描边，保留可编辑的线宽、颜色、虚线、连接和对称端帽。非均匀缩放的描边、偏移虚线及装饰端点保留精确矢量轮廓。源码显式分组与公式分组保留，布局及 SVG 包装分组去除。图表保留组成它的形状与文字，不生成原生数据图表。

PNG/JPEG 图片作为独立资源嵌入并复用。矩形裁剪、圆角形状及箭头的图片填充支持 `contain/cover/stretch`、旋转、缩放、镜像和透明度，无需新增栅格回退。带留白的 `contain` 填充导出为带图片填充的可编辑形状，在 LibreOffice 中也保留留白。原生 SVG/PDF/位图的图片填充同样按形状实际宽高比适配。色标透明度一致的线性渐变保留为可编辑渐变填充；径向渐变、色标透明度变化、纹理、复杂裁剪或蒙版、滤镜、重叠对象的组透明度、多轮廓奇偶填充以及无法精确表示的文字或图片变换按最小完整子树转为透明 PNG；其他对象继续保持可编辑。正常栅格回退保持静默；技术原因保留在导出对象名称中。效果流程允许只回退阴影层，保留主体为矢量。

`--dpi` 只控制局部回退图片的像素尺寸，沿用默认 1200，支持项目配置 `export.pptx.dpi`；不改变幻灯片大小。回退图片遵循导出像素预算。`quality`、`compression`、`background`、`pdf_*`、`webp_*` 不适用于 PPTX。`--warnings hide` 可隐藏导出警告，失败仍保留原目标文件。

默认不嵌入字体。可用 `laymesh render slides.laydoc -o slides.pptx --pptx-embed-fonts`，项目配置 `export.pptx.embed_fonts=true`，Python `pptx_embed_fonts=True` 或 VS Code `laymesh.export.pptx.embedFonts` 开启。请确认字体许可允许随文档分发。导出器按 OS/2 的 fsType 检查可编辑嵌入权限，保存实际使用的完整静态字面，跨页去重。中文字体可能使文件增大数十 MB。受限字体、可变字体和缺失资源会跳过并提示 `W_PPTX_FONT`。此选项适用于普通可编辑文字，OMML 数学字体仍由目标软件决定。

导出机缺少字形时仍保留原始可编辑文字；目标软件的字体替换决定其显示。`W_PPTX_FONT` 列出目标机器所需字体，字体替换可能改变文字排版。幻灯片宽高须在 25.4–1422.4 mm（1–56 英寸）之间；透明画布在演示软件中使用默认幻灯片底色。CLI、Python/Jupyter 和 VS Code 均可导出 PPTX；兼容性验证须区分 LibreOffice 打开、往返保存与 PowerPoint 实机检查。

[完整示例源码](../../examples/export/pptx-editable.lay) · [原生几何和图片适配验收例](../../examples/export/pptx-native.lay) · [复合描边验收例](../../examples/export/pptx-strokes.lay)

## Python 和 Jupyter

```python
from laymesh import render_file
render_file("figure.lay", output="figure.pptx")
render_file("figure.lay", output="figure.jpg", dpi=300, quality=95, background="#ffffff")
render_file("figure.lay", output="figure.tif", dpi=600, compression="lzw")
render_file("figure.lay", output="figure.webp", dpi=300, webp_lossless=True,
            quality=100, webp_method=6, webp_near_lossless=100)
```

`render_source` 接受相同关键字参数；`output=None` 时不能指定编码参数。`%laymesh` 和 `%%laymesh` 接受上面示例中的同名 CLI 参数。Python API 保留 SVG 返回值；Notebook Magic 使用 Rust CPU JPEG 预览，导出文件使用所选编码。

PPTX 也使用 Rust CPU JPEG Notebook 预览，`%laymesh figure.lay -o figure.pptx` 或 `%%laymesh -o figure.pptx` 可直接导出；`dpi` 仅调节局部回退，默认 1200。

## VS Code

在 `.lay` 编辑器执行 **LayMesh：导出图形**，或点击实时预览的 **导出**。选择格式和目标文件后直接导出，不再询问编码参数。图片默认 1200 DPI，TIFF 默认 LZW 无损压缩。参数在 `laymesh.export.*` 设置中调整，也支持项目/全局配置；不再使用旧对话框记忆值。导出使用当前未保存的入口及已打开导入文件；无需安装 Python、Rust 或 npm。远程窗口的目标文件位于扩展宿主所在机器。

## 诊断

不合法、格式不适用或未知参数会被拒绝。CLI 参数错误退出 2；布局、资源或编码错误退出 1。所有命令支持 `--warnings show|hide`，优先于 `LAYMESH_WARNINGS`。先完成渲染再通过临时文件替换目标，正常失败保留已有文件；资源诊断保留源码位置。`inspect --json` 保留全部警告。

[CLI 参数](cli.zh-CN.md#reference) · [Python API](python-reference.zh-CN.md) · [编辑器](editors.zh-CN.md)

## PDF 位图压缩

自动模式最多采样 128 × 128 像素。颜色数不超过 32，或相邻像素近似相同的比例达到 90%（RGB 各通道差不超过 2），采用无损 Flate；其余不透明 8 位图片采用 JPEG 90。不再分别编码 JPEG/PNG 比较大小。透明和 16 位图片默认保持无损。满足颜色、方向、裁剪及分辨率条件的原始 JPEG 直接嵌入；`pdf_recompress_jpeg=true` 强制重编码。

| PDF 参数 | 默认值 | 含义 |
| --- | --- | --- |
| `pdf_image_compression` | `auto` | `auto`、`lossless` 或 `jpeg` |
| `pdf_jpeg_quality` | `90` | 新编码 JPEG 的质量，1–100 |
| `pdf_downsample` | `true` | 只缩小；考虑物理尺寸、适配方式、裁剪和组缩放 |
| `pdf_recompress_jpeg` | `false` | 允许 JPEG 原始字节直接嵌入 |
| `pdf_preserve_16bit` | `true` | 关闭后允许转成 8 位 |
| `pdf_preserve_alpha` | `true` | 关闭后先将透明区域合成到背景 |
| `pdf_alpha_background` | `#ffffff` | 关闭透明度保留时的背景色 |
| `pdf_auto_palette_limit` | `32` | 采样颜色数阈值，0–16384 |
| `pdf_auto_flatness_threshold` | `0.9` | 相邻像素平坦比例，0–1 |

强制 JPEG 仍遵守开启的精度和透明度保留选项，并返回 `W_PDF_LOSSLESS` 原因。要允许透明 16 位图使用 JPEG，需同时关闭两项保留设置。源文件不修改。全部参数支持 Python 关键字、CLI 选项（如 `--pdf-preserve-16bit false`）与 VS Code 设置。文字、公式和标尺保持矢量，PDF 不嵌入 WebP；导出独立使用规范化源像素。

## JSON 配置

项目采用源文件向上查找的最近 `.laymesh.json`；CLI 的 `--config PATH`（Python 的 `config=PATH`）可指定项目配置。全局配置路径：Linux 为 `$XDG_CONFIG_HOME/laymesh/config.json`，省略或为空时为 `~/.config/laymesh/config.json`；Windows 为 `%APPDATA%/laymesh/config.json`；macOS 为 `~/Library/Application Support/laymesh/config.json`。

优先级从高到低为：单次 API/CLI 参数、VS Code 文件夹或工作区显式设置、项目配置、VS Code 用户显式设置、全局配置、内置默认。未显式设置的 VS Code 默认值不会覆盖项目配置。配置变化应用于预览和下一次导出。

```json
{
  "export": {
    "dpi": 1200,
    "pdf": {"pdf_image_compression": "auto", "pdf_jpeg_quality": 90,
            "pdf_preserve_16bit": true, "pdf_preserve_alpha": true},
    "jpeg": {"quality": 90, "background": "#ffffff"},
    "png": {"compression": "fast"}
  },
  "preview": {"jpeg_quality": 90, "webp_quality": 90, "webp_method": 0}
}
```

SVG 的 DPI 只控制局部栅格回退，矢量几何仍与分辨率无关。各格式配置使用标准名称（`jpeg`、`tiff`、`webp` 等），参数名与 Python 导出关键字一致。位图导出保留 100000000 像素上限；过高 DPI 会在页面缓冲区分配前失败。

可播放媒体规则与 Windows 验收边界见[视频与音频](media.zh-CN.md)。

<a id="web-export"></a>

## 离线 HTML / ZIP 放映与编辑

导出 Universal ZIP-HTML，将预编译场景、动画轨道、图片和播放器保存在同一个 `.zip.html` 文件中。桌面浏览器可直接打开；整个文件也能用 ZIP 工具提取。普通 `.html` 后缀使用相同容器。播放使用 CanvasKit，文字与公式为矢量轮廓，显示缓冲区随视口和设备像素比更新。

```sh
laymesh render examples/animation/presentation.laydoc -o presentation.zip.html
laymesh render examples/animation/presentation.laydoc -o editable.zip.html --html-editable
laymesh render examples/animation/presentation.laydoc -o presentation.zip
laymesh render examples/animation/presentation.laydoc -o with-fonts.zip.html --html-editable --html-embed-fonts
laymesh render examples/animation/first.lay -o original.html --html-image-compression original
```

`.laydoc` 默认打包全本，`--page N` 选择页面。标准 ZIP 将资源保留为独立文件，解压后通过静态 HTTP 服务打开 `index.html`。直接离线打开请使用 Universal 文件；不需要浏览器扩展或 CDN。

播放版包含绘制、动画采样、播放控件和静态导出。可编辑版还包含实际源码依赖、CodeMirror、编译器、语言服务、字体需求和内置样式库。编辑器支持补全、悬停说明、参数提示、诊断和定义跳转；内置库只读。默认不额外收集系统字体，项目自带及手动导入的字体始终保留。`--html-embed-fonts` 显式包含实际使用的完整系统字体。

源码编辑会暂停播放，准备当前文档全部页面；错误时显示诊断并保留上次成功画面。播放和翻页使用已准备场景。可下载更新后的可编辑文件、播放版或标准 ZIP；浏览器通过下载保存副本。

可编辑文件打开即显示浅色文件工作区：左侧文件树、中间可关闭的源码／资源标签页、右侧预览。关闭源码标签保留编辑缓冲区及撤销历史；内置样式库只读。文件选择或拖放将资源导入选中的项目目录，同名文件可替换或保留两份。导入图片立即打开透明棋盘预览，显示原始尺寸、体积和逻辑路径；复制引用后可在源码中使用。仅添加未引用资源时，保存沿用预编译场景，无需重新编译。TIFF 等由项目解码器预览；不支持的资源可下载原文件。

预览默认显示完整排版；播放与放映进入动画。适应、缩放、平移、页面单位标尺及坐标读数使用真实渲染视口。Ctrl／⌘ + 滚轮缩放，空格 + 拖动或中键平移；页面放大后显示横向及纵向滚动条。视口立即移动已有像素，再由 Worker 合并补绘清晰画面；缩放、平移与滚动不安装页面、不准备动画、不编译源码。放映使用与 VS Code／网页预览相同的独立 `Presentation` 画布、浮动控制栏、菜单和快捷键，从文档首页开始；Esc 退出并恢复工作区页面、视口、焦点和播放状态。

打开可编辑文件后会显示非阻塞字体提示。点击“连接本机字体”才请求浏览器授权；支持 Local Font Access 的安全上下文（桌面 Chromium／Edge，包括支持的本地文件环境）只枚举字体元数据，通过内置常用别名支持中英文搜索；仅读取作品需要或用户选中的字体，不再全量扫描命名表。Firefox／Safari、不安全的 HTTP 页面、拒绝授权等情况可导入字体。字体面板明确区分“原字体”和“替换为”，两处选择器均可搜索中文名、英文名、样式及 PostScript 名。选项先保存为草稿，点击底部“确认并应用”统一加载并重新准备全部场景；关闭或“暂不处理”保留草稿，重新打开可继续。加载失败保留面板和上次成功画面，显示具体错误并允许重试；替代关系随项目保存，映射存在但目标字节缺失仍显示待补齐。授权得到的系统字体默认不随副本打包，可在 HTML 导出面板中开启“包含使用的系统字体”。初次播放和翻页均不需要字体授权。

ZIP Deflate 压缩源码、场景、字体及 WASM。图片默认尝试质量 85 的 WebP，保留像素尺寸和透明度，编码较大时保留原编码；`auto/original/lossless` 可配置。选择包含系统字体时，中文字体通常是主要体积来源。不设置用户文件体积上限；浏览器内存及 ZIP 实现仍有平台限制。

可编辑包保留项目图片的原文件与逻辑路径，播放场景中的图片单独优化，以保证重新编译和资源替换可用。无损导出保留透明像素下的 RGB 值。浏览器再次下载时，平台不支持无损 WebP 编码则保留原编码。

```json
{"export":{"html":{"html_image_compression":"auto","html_image_quality":85,"html_editable":false,"html_embed_fonts":false}}}
```

Python 的 `render_file`、`render_source`、`render_document` 接受 `.html/.zip` 输出及 `html_editable`、`html_embed_fonts`、`html_image_compression`、`html_image_quality`。HTML/ZIP 不接受输出 DPI。

```python
from laymesh import render_file, render_document
render_file("figure.lay", output="figure.zip.html", html_editable=True)
render_document("report.laydoc", output="report.zip")
```

VS Code 的导出格式中提供 HTML/ZIP 的播放版和可编辑版。只选择格式和路径，图片策略在 `laymesh.export.html.*` 设置中调整。`laymesh.export.html.embedFonts` 默认为 `false`，仅控制额外收集的系统字体。

开发者在构建原生发行包前运行 `python scripts/build-web-export.py`，需要 Rust WASM target 和匹配的 wasm-bindgen CLI。运行时被嵌入原生程序；`LAYMESH_WEB_RUNTIME` 可显式覆盖运行时 ZIP，便于开发验证。

自动验证使用 `node scripts/test-web-export.cjs` 、`node scripts/test-web-workspace.cjs` 和 `node scripts/test-web-fonts-viewport.cjs`（需 Playwright 的 Chromium、Firefox、WebKit），输出体积和耗时 JSON 及截图。`window.__LAYMESH_WEB.metrics` 包含恢复、解压、显示准备、编辑编译和绘制耗时，播放 WASM、CanvasKit 与编译器堆内存，以及驻留缓存估算；这些数值不等于浏览器进程或 GPU 的总内存。GPU 绘制耗时为提交耗时。`pageInstalls` 统计实际安装，视口交互应保持该数值与 `compiles` 不变；交互布局延迟、绘制提交和绘制确认分别记录，不把布局帧率当作最终显示帧率。

### 从浏览器导出图片与文档

点击“导出”，选择格式、当前页／全部页面和文件名，然后保存。可编辑版保留全部 15 种格式：PDF、SVG、PPTX、PNG、JPEG、TIFF、WebP、BMP、静态 GIF、ICO、PAM／PNM、PPM、PGM、PBM 和 TGA。放映版提供 PDF、SVG、PNG、JPEG、TIFF，含视频／音频时另提供 PPTX。PDF 的“全部页面”生成多页文件，保留每页原尺寸；PPTX 生成一份同尺寸多页文件，内嵌媒体；其他格式生成包含编号文件的 ZIP。HTML 可编辑版、播放版与标准 ZIP 保留为同一面板中的快捷操作。

图片默认 **1200 DPI**，TIFF 默认 **LZW**；分辨率、TIFF 压缩、JPEG 质量和不透明背景在“设置”中修改，并随作品保存；可编辑版还可调整 PNG 压缩。导出使用完整页面，不受预览缩放、滚动或动画进度影响。ICO 宽高最大 256 像素，超限会提示调整 DPI，不会静默降低分辨率。超过 100,000,000 像素也会明确报错。

SVG 与 PDF 保留矢量内容，文字使用轮廓，作品未选择嵌入字体时不会额外保存系统字体文件；可编辑版 PDF 复用固定版本 svg2pdf 0.13.0，放映版 PDF 使用 jsPDF 4.2.1 与 svg2pdf.js 2.8.1。放映版不支持矢量表示的蒙版、透明组和渐变混合按指定 DPI 转为局部图片，技术记录留在导出诊断中；阴影、发光等局部效果由现有 CanvasKit 生成透明图片，主体仍为矢量，不再携带另一套滤镜渲染器。PPTX 复用原生 DrawingML 导出器，保留可编辑文字、形状和图片，仅对复杂裁剪、蒙版或特效生成局部图片，正常回退保持静默。浏览器 WebP 使用无损编码。PDF 的图像优化细项、WebP 有损参数及 MP4／动画 GIF 编码仍由原生 CLI／VS Code 提供；不会将静态 GIF 冒充动画导出。

PDF 的局部效果按独立阴影边界分块，保留滤镜需要的重叠输入，单块 RGBA 输入预算为 64 MiB，仍按设置的 DPI 渲染。播放版将单色阴影保存为颜色与灰度透明蒙版，透明区域跳过、相同资源复用；页面和压缩分块逐项传输并等待消费确认，避免把全部页面及其解码后的图片同时留在内存中。普通单个图形的透明度保持矢量；局部回退的页码、对象和原因记入导出诊断，正常回退不新增可见警告。面板依次显示准备、效果处理、PDF 写入，可取消后重试。可编辑版继续使用完整 Rust/WASM 转换与原编码器；VSIX、CLI、Python、Jupyter 的原生格式、参数与 PDF 文本语义不变。旧离线文件需要重新导出才能获得修复。

位图渲染、PNG／TIFF 编码、SVG 组装及可编辑版 PDF／PPTX 在独立 Worker 中运行，可取消。放映版 JPEG 使用浏览器主窗口的异步编码器，兼容 WebKit 的本地文件 Blob 读取限制。放映版的轻量 PDF 转换需要浏览器 DOM，在页面之间让出执行并检查取消状态；浏览器支持保存文件选择器时直接选择保存位置，其他环境使用浏览器下载。原有画面已准备完成时无需字体授权或重新编译；修改源码后必须先编译成功，错误时不会导出旧画面。播放版也能导出静态格式。各版本需要的编解码器随作品携带，无 CDN 或服务器依赖。放映版复用 CanvasKit 的 PNG 编码和浏览器的 JPEG 编码，仅额外携带轻量 TIFF 编码器和 PDF 模块；从可编辑版另存为放映版时，会按同一依赖清单裁掉完整编码器和对应许可证。含媒体的放映版另携带完整 PPTX 编码器及对应许可证。`python scripts/check-web-export-budget.py` 检查无媒体放映版导出增量（含许可文本）不超过 300 KiB。SVG/PDF 在导出时直接从已有绘制数据组装，不再为每页保存重复的 SVG 快照；多页共用的图片在作品中只保存一份。

浏览器许可清单位于 ZIP 中的 `licenses/manifest.json`，保留各组件名称、版本、原始署名和完整许可文本，按 SHA-256 引用相同原文，并区分编辑版／播放版的实际依赖。VSIX 和 Python 安装包也将完全相同的许可文件合并；`licenses/manifest.json` 和 `aliases.json` 记录对应关系，原始许可条款不删节。旧 HTML 若没有静态导出入口，需用新版 LayMesh 重新导出作品。

### 文件工作区与字体

可编辑 HTML 使用 Headless Tree 管理真实目录。资源管理器的“＋”和右键菜单可新建文件／文件夹、导入文件或整个目录；支持多选、拖动移动、重命名、剪切／复制／粘贴、下载和可撤销删除。文件夹下载为 ZIP。操作影响当前作品，保存可编辑 HTML 后保留目录层级与空目录。

移动或重命名会更新可静态解析的页面、样式、图片和纹理引用，同时重算文件内部的相对路径。动态拼接路径或语法不完整的文件会列出待检查项。入口可以移动／重命名，不能直接删除；生成资源与内置库保持只读。文件操作的撤销与文本撤销分开；若随后继续编辑文本，先撤销文本编辑再撤销文件操作。

文件树、标签页、编辑器、预览、放映和弹窗输入框都有对应的右键菜单，可用 Shift+F10 或菜单键打开。剪贴板受到浏览器限制时，使用 Ctrl / ⌘ + C、V。

字体面板不再扫描全部字体文件的中文名称。常用字体通过内置中英文别名匹配，未知字体使用系统名称。连接授权后，作品所需的同款字体会自动加载；导入原字体后自动恢复编辑，无需设置替代。只有换用其他字体时才需要明确设置替代关系。随作品保存的字体直接可用，未获得本机字体授权不影响已有画面的播放。
