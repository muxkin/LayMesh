# CLI 使用

验证、检查和导出图版，查询 CLI 命令与常用选项。

`--pptx-math-mode vector|auto|omml` 选择公式模式，`--pptx-embed-fonts` 嵌入允许编辑嵌入的静态字体。`--max-pixels N` 设置光栅像素上限，CLI 默认值 `0` 表示不设上限。

<!-- example:examples/basic.lay -->

```lay
# One reusable image, placed twice with independent size and crop.
page = canvas(name="LayMesh basic", size=(180 mm, 120 mm), layout_dpi=96, background="#ffffff")

photo = image(src="assets/photo.png")
left = page.add(photo,size=(76 mm, auto), target=page.top_left, offset=(10 mm, 25 mm))
right = page.add(photo,size=(55 mm, auto), crop=box(offset=(0.5, 0), size=(0.5, 1)), target=left.top_right, offset=(9 mm, 0 mm))

label = text(content="One image, two placements", font_family="DejaVu Sans", font_size=12 pt)
page.add(label, target=page.top_left, offset=(10 mm, 8 mm))

frame = rect(size=(76 mm, 38 mm), fill="none", border_color="#202020", border_width=0.4 mm)
page.add(frame, target=left.top_left)

icon = image(src="assets/icon.svg")
icon_on_page = page.add(icon,size=(28 mm, auto), target=page.bottom_left, offset=(10 mm, -38 mm))

g = group()
dot = ellipse(size=(8 mm, 8 mm), fill="#00aa88")
dot_1 = g.add(dot, target=g.top_left)
g.add(dot, target=dot_1.top_right, offset=(3 mm, 0 mm))
page.add(g, target=icon_on_page.top_right, offset=(10 mm, 0 mm))

pointer = line(end_head=head(), dx=18 mm, dy=12 mm, line_width=0.6 mm, line_color="#202020")
page.add(pointer, target=right.bottom_left, offset=(2 mm, 5 mm))
```

![basic.lay 渲染结果](../../site/media/basic-960.webp)

源码 · [basic.lay](../../examples/basic.lay) · 依赖 · [icon.svg](../../examples/assets/icon.svg), [photo.png](../../examples/assets/photo.png)

<!-- /example -->

## 操作流程

按[安装说明](install.zh-CN.md)安装平台 wheel。运行 `python -m pip install laymesh` 即可安装全部功能，也可安装本地 wheel。将[安装页](install.zh-CN.md)的完整示例保存为 `figure.lay` 后运行：

```sh
laymesh validate figure.lay
laymesh render figure.lay -o figure.pdf
```

CLI 提供验证、检查、静态导出、动画导出及语言服务：

```text
laymesh validate <file.lay|file.laydoc>
laymesh animate <file.lay|file.laydoc> -o <output.mp4|gif>
laymesh inspect <file.lay|file.laydoc> --json
laymesh render <file.lay|file.laydoc> -o <output.svg|pdf|pptx|png|jpg|tif|webp|bmp|gif|ico|pnm|pbm|pgm|ppm|pam|tga> [--dpi <number>]
```

`python -m laymesh` 与 `laymesh` 等价。源码开发时先运行 `cargo build --release --locked -p laymesh-cli`，再调用 `target/release/laymesh`（Windows 为 `laymesh.exe`），或用 `cargo run --release --locked -p laymesh-cli --` 作为命令开头。`validate` 只检查源文件和素材；`render` 在检查通过后生成文件。出错时命令返回非零状态，并给出文件、行、列及原因。

`inspect --json` 输出绘图区、坐标轴映射、变换和警告。validate、inspect 和静态 render 支持 `--warnings show|hide`；显式选项优先于环境变量 `LAYMESH_WARNINGS`，默认 `show`。隐藏警告不会隐藏错误，也不会删除检查 JSON 中的诊断。

## 限制与相关主题

[导出格式与分辨率](export.zh-CN.md) · [检查与警告](diagnostics.zh-CN.md)

## 动画与多页

.laydoc 支持整本 PDF、单页及编号批量导出；非 PDF 需 --page 或 --all-pages。animate 使用连续时间线导出 MP4/GIF，需 FFmpeg。--time/--step 当前只输出 PNG 快照。详见[文档](documents.zh-CN.md)与[动画导出](animation-export.zh-CN.md)。

<a id="cli-reference"></a>
<a id="reference"></a>

## CLI 完整参数参考

[main.rs](../../crates/laymesh-cli/src/main.rs) 中的命令行入口提供验证、检查、静态/离线网页导出、动画导出、FFmpeg 管理与编辑器服务共 7 个子命令：

```text
laymesh validate <file.lay|file.laydoc> [--page N] [--config FILE] [--warnings show|hide]
laymesh inspect <file.lay|file.laydoc> --json [--page N] [--config FILE] [--warnings show|hide]
laymesh render <file.lay|file.laydoc> -o <output.svg|pdf|pptx|png|jpg|tif|webp|bmp|gif|ico|pnm|pbm|pgm|ppm|pam|tga|zip.html|zip> [选项...]
laymesh render <file.lay|file.laydoc> -o frame.png --time SECONDS|--step N [--width N] [--page N]
laymesh animate <file.lay|file.laydoc> -o <output.mp4|gif> [动画选项...]
laymesh ffmpeg status|install [--file SOURCE] [--config FILE] [--format mp4|gif] [--json] [--yes]
laymesh lsp --stdio
laymesh preview --stdio
laymesh desktop [PATH]                                   # 需安装 laymesh[desktop]
laymesh --version | --help
```

在当前 workspace 中以 `cargo run --release --locked -p laymesh-cli --` 为前缀。`-o` 与 `--output` 等价；输出扩展名决定导出格式。成功的 `validate` 打印尺寸与**顶层**实例数；成功的 `render` 打印输出路径。警告写 stderr，成功仍退出 `0`；源文件/渲染错误退出 `1`，参数用法错误退出 `2`。CLI 先渲染再经临时文件原子改名到目标路径，防止错误留下半成品。

### 通用与多页文档选项

| 选项 | 适用子命令 | 含义与取值 |
| --- | --- | --- |
| `-o`, `--output <PATH>` | `render`, `animate` | 输出路径，扩展名决定目标格式 |
| `--config <FILE>` | `validate`, `inspect`, `render`, `animate`, `ffmpeg` | 指定项目 JSON 导出配置文件，覆盖默认发现 |
| `--warnings <show\|hide>` | `validate`, `inspect`, `render`, `animate` | 显示或隐藏警告（默认读取环境变量 `LAYMESH_WARNINGS`，否则 `show`）；不影响 `inspect --json` 中的诊断数据 |
| `--page <N>` | `validate`, `inspect`, `render`, `animate` | 指定 `.laydoc` 的 1 基页码（单页 `.lay` 仅允许 `1`） |
| `--all-pages` | `render` | 将 `.laydoc` 每一页按编号分别导出为目标格式（非 PDF/PPTX/HTML 多页批量导出） |

### 位图与通用编码选项（`render`）

| 选项 | 适用格式 | 含义与取值 |
| --- | --- | --- |
| `--dpi <number>` | 全部位图、PDF、SVG/PPTX 局部回退 | 导出分辨率，正数，默认 `1200` |
| `--quality <number>` | JPEG (`1–100`), WebP (`0–100`) | 压缩质量 |
| `--compression <mode>` | PNG (`fast\|default\|best`), TIFF (`none\|lzw\|deflate\|packbits`) | 无损压缩策略 |
| `--background <#RRGGBB>` | 不支持透明底或需合成底色的位图 | 合成背景色 |
| `--webp-lossless <true\|false>` | WebP | 是否启用无损 WebP |
| `--webp-method <0–6>` | WebP | 编码努力级别（越大越慢、体积越小） |
| `--webp-alpha-quality <0–100>` | WebP | Alpha 通道编码质量 |
| `--webp-near-lossless <0–100>` | WebP | 近无损预处理强度 |

### PDF 图像策略选项（`render`）

| 选项 | 取值范围 / 默认 | 含义 |
| --- | --- | --- |
| `--pdf-image-compression` | `auto\|lossless\|jpeg` | PDF 内嵌图像压缩模式 |
| `--pdf-jpeg-quality` | `1–100` | PDF 中 JPEG 重压缩质量 |
| `--pdf-downsample` | `true\|false` | 是否按 `--dpi` 上限降采样高分辨率栅格图 |
| `--pdf-recompress-jpeg` | `true\|false` | 是否对源 JPEG 重新编码 |
| `--pdf-preserve-16bit` | `true\|false` | 是否保留 16 位颜色精度 |
| `--pdf-preserve-alpha` | `true\|false` | 是否保留图像透明通道 |
| `--pdf-alpha-background` | `#RRGGBB` | 关闭透明度保留时的合成底色 |
| `--pdf-auto-palette-limit` | `0–16384` | `auto` 模式下判定适合无损编码的唯一颜色数阈值 |
| `--pdf-auto-flatness-threshold` | `0–1` | `auto` 模式下判定平面图形（适合无损）的平坦像素比例阈值 |

### 离线 HTML / ZIP 放映包选项（`render`）

| 选项 | 取值范围 | 含义 |
| --- | --- | --- |
| `--html-editable` | 标志开关 | 在 `.zip.html` / `.zip` 中包含可编辑工作区与源码 |
| `--html-embed-fonts` | 标志开关 | 将所用字体嵌入离线包（默认仅使用矢量轮廓或外部字体） |
| `--html-image-compression` | `auto\|original\|lossless` | 离线包内图像压缩策略 |
| `--html-image-quality` | `1–100`（默认 `85`） | 离线包有损图像编码质量 |

### JPEG 预览副产物选项（`render`）

| 选项 | 取值范围 | 含义 |
| --- | --- | --- |
| `--preview-output <preview.jpg>` | 文件路径 | 在同一轮原生编译中额外写出 JPEG 预览图（可不带 `-o` 单独使用） |
| `--preview-dpi <number>` | 正数 | 预览图分辨率（Notebook 默认 `192`） |
| `--preview-quality <1–100>` | `1–100` | 预览 JPEG 质量 |
| `--preview-background <#RRGGBB>` | `#RRGGBB` | 预览透明区域合成底色 |
| `--preview-page <N>` | 1 基页码 | 导出 `.laydoc` 时指定生成 JPEG 预览的页码 |

### 动画导出与时间轴快照选项（`animate` / `render --time|--step`）

| 选项 | 适用子命令 | 含义与取值 |
| --- | --- | --- |
| `--time <SECONDS>` / `--step <N>` | `render` | 按指定时间点或放映步骤导出单帧 PNG 快照 |
| `--width <2–8192>` | `animate`, `render --time\|--step` | 输出像素宽度（MP4 默认 `1920`，GIF 默认 `960`） |
| `--fps <0–120>` | `animate` | 帧率（MP4 默认 `30`，GIF 默认 `20`） |
| `--reduced-motion <reduce\|no-preference>` | `animate` | 模拟 `prefers-reduced-motion` 媒体偏好 |
| `--media <screen\|print>` | `animate` | 模拟 CSS 媒体类型（默认 `screen`） |
| `--crf <0–51>` | `animate`（MP4） | H.264 恒定质量因子（默认 `18`，越小画质越高） |
| `--preset <ultrafast\|...\|veryslow>` | `animate`（MP4） | 编码速度预设（默认 `medium`） |
| `--background <#RRGGBB>` | `animate` | 动画帧透明底合成颜色（默认 `#ffffff`） |
| `--yes` | `animate`, `ffmpeg install` | 非交互式确认托管 FFmpeg 下载安装 |

### FFmpeg 管理与编辑器服务（`ffmpeg` / `lsp` / `preview`）

| 命令 / 选项 | 用途 |
| --- | --- |
| `laymesh ffmpeg status [--file SOURCE] [--config FILE] [--format mp4\|gif] [--json]` | 无网络探测当前可用的 FFmpeg 路径、版本与平台下载信息 |
| `laymesh ffmpeg install [--file SOURCE] [--config FILE] [--format mp4\|gif] [--json] [--yes]` | 下载并校验锁定版本的托管 FFmpeg；面向前端集成还支持 `--progress-json`、`--cancel-file` 与 `--settings-stdin` |
| `laymesh lsp --stdio` | 在标准输入/输出上运行持久 JSON-RPC 语言服务器（补全、悬停、诊断、跳转与重构） |
| `laymesh preview --stdio` | 供 VS Code 等编辑器调用的原生增量预览与导出协议服务（stdout 专供协议消息） |
| `laymesh desktop [PATH]` | 通过 Python 包启动原生 [LayMesh Desktop](desktop.zh-CN.md) 桌面工作台（需安装 `laymesh[desktop]`；直接运行 `laymesh-desktop --install-shortcut [--register-files]` 或 `--uninstall-shortcut` 可管理快捷方式与文件关联） |
| `laymesh --version` (`-V`) / `--help` (`-h`) | 打印版本号或命令行帮助 |

完整编码参数、JSON 配置优先级与各格式限制见[导出格式与编码参数](export.zh-CN.md)。

### 限制与相关主题

[语言参考](../language-reference.zh-CN.md) · [绘图对象与方法](plot-reference.zh-CN.md) · [Rust/WASM API](node.zh-CN.md#node-reference) · [Python API](python-reference.zh-CN.md) · [检查与警告](diagnostics.zh-CN.md)

## Typst 文档插图

需要能在命令行运行的 Typst（已测试 0.14.2）。用 `laymesh typst init main.typ` 创建一份独立的内联图示例，已有同名文件时会退出。所有子命令都会检查用户包目录并按需安装 `@local/laymesh:0.13.1`，也可以单独运行 `laymesh typst install`。

在入口文件中定义 `lay`，让文件读取路径以入口所在目录为基准。下例依次引用 `figs/curve.lay`、`plots/bars.lay`，再绘制一幅内联图。

````typ
#import "@local/laymesh:0.13.1"
#let lay = laymesh.bind(file => read(file, encoding: none))
#set page(width: 200mm, height: auto, margin: 12mm)
#set text(size: 10pt)
= LayMesh figures in Typst
#grid(columns: (85mm, 85mm), gutter: 6mm,
  figure(lay("curve"), caption: [Fitted response.]),
  figure(lay("plots/bars.lay"), caption: [Group means from CSV.]),
)
#v(6mm)
#figure(lay("inline", body: ```lay
p = canvas(size=(85mm, 42mm), font_family="DejaVu Sans")
g = plot(size=(85mm, 42mm), x=axis(label="Time (s)"), y=axis(label="Signal"))
g.line(x=[0,1,2,3,4], y=[1,3,2,5,4], color="#0072B2", line_width=1.3pt)
p.add(g)
```), caption: [Inline LayMesh source.])
````

- `laymesh typst sync main.typ` 只更新插图。`watch` 监听已保存的 Typst 文件、图稿和记录的数据依赖，适合配合 Tinymist 或 `typst watch`。
- `laymesh typst build main.typ` 先更新图，再编译 `main.pdf`。同目录只允许一个写入进程，请先停止终端或 VS Code 监听，或直接使用扩展的构建命令。
- `laymesh typst rebuild main.typ` 强制重绘并编译。换系统字体后建议运行一次。
- `laymesh typst archive main.typ` 借助 `pdftocairo` 临时转成 SVG，再由 Typst 生成 `main-a2b.pdf`。图中文字可能变成轮廓。

外部图的 `lay_cache_<id>.pdf` 紧邻源文件，内联图的 PDF 紧邻入口文件。校验信息存放在 PDF 的 XMP 中，包含相对依赖路径与摘要。直接执行 `typst compile` 只检查图稿和已记录依赖的校验值，无法重绘或检测本地引擎和配置变化。正式输出请使用 `build`。丢失缓存时执行 `sync`，无关的同名文件需要先移开。删除图后可手动移除对应 PDF。

ID 使用 1 至 70 个 ASCII 字母、数字、下划线或连字符，外部图取文件名去掉 `.lay`。可以同时引用 `a/figure.lay` 和 `b/figure.lay`，两张图各自生成同目录的 `lay_cache_figure.pdf`。只有写入同一目录的不同图需要使用不同 ID，ID 忽略大小写。重复引用同一图稿只渲染一次。同目录的入口文件请避免复用不同内容的内联 ID。图稿和依赖须在入口目录内，路径用 `/` 分隔。首次收集图请求时使用占位图，请避免按最终图尺寸或页码决定是否插图。
