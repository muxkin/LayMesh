# CLI 使用

验证、检查和导出图版，查询 CLI 命令与常用选项。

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

## CLI 参数

### 操作流程

[main.rs](../../crates/laymesh-cli/src/main.rs) 中的命令行入口提供以下子命令：

```text
laymesh validate <file.lay|file.laydoc> [--warnings show|hide]
laymesh animate <file.lay|file.laydoc> -o <output.mp4|gif>
laymesh inspect <file.lay|file.laydoc> --json [--warnings show|hide]
laymesh render <file.lay|file.laydoc> -o <output.svg|pdf|pptx|png|jpg|tif|webp|bmp|gif|ico|pnm|pbm|pgm|ppm|pam|tga> [--dpi <positive-number>] [--warnings show|hide]
```

在当前 workspace 中以 `cargo run --release --locked -p laymesh-cli --` 为前缀。`-o` 与 `--output` 等价；扩展名决定格式；`--dpi` 用于所有位图输出、PDF 图片上限与 SVG/PDF/PPTX 局部图片回退，默认 1200；`--config PATH` 指定项目配置，`--pdf-*` 调节 PDF 压缩、精度和透明度保留。[完整参数与配置](export.zh-CN.md)。成功的 `validate` 打印尺寸与**顶层**实例数；成功的 `render` 打印输出路径。警告写 stderr，成功仍退出 0；源文件/渲染错误退出 1，参数用法错误退出 2。CLI 先渲染再经临时文件改名到目标路径，防止正常错误留下半成品。

### 限制与相关主题

[dsl-reference](../language-reference.zh-CN.md) · [绘图对象与方法](plot-reference.zh-CN.md) · [Rust/WASM API](node.zh-CN.md#node-reference) · [Python API](python-reference.zh-CN.md)

### LSP / version / help

```sh
laymesh lsp --stdio
laymesh --version
laymesh --help
```

lsp 在标准输入/输出上运行持续的 JSON-RPC 服务，标准输出专供协议。--version/-V 与 --help/-h 是独立命令。--warnings show|hide 覆盖 LAYMESH_WARNINGS；inspect 即使隐藏显示也保留诊断数据。

位图格式包括 PNG、JPEG、TIFF、WebP、BMP、GIF、ICO、PNM 和 TGA；可设置质量、压缩、底色及 WebP 模式。完整选项、默认值及限制见[导出格式与编码参数](export.zh-CN.md)。

### 动画与多页

.laydoc 支持整本 PDF、单页及编号批量导出；非 PDF 需 --page 或 --all-pages。animate 使用连续时间线导出 MP4/GIF，需 FFmpeg。--time/--step 当前只输出 PNG 快照。详见[文档](documents.zh-CN.md)与[动画导出](animation-export.zh-CN.md)。
