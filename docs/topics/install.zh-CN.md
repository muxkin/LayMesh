# 安装与验证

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

## VS Code 安装（推荐）

安装 [LayMesh 扩展](https://marketplace.visualstudio.com/items?itemName=Hyacine.laymesh-language)或[平台 VSIX](https://github.com/muxkin/LayMesh/releases/latest)，打开工作文件夹和 .lay 文件，执行“LayMesh：打开预览”。平台包内置原生引擎；Remote SSH 选择远程宿主平台。无需额外安装 Python、Rust 或 npm。

## 桌面工作台（LayMesh Desktop）

需要独立桌面界面、多屏 4K 演讲台或 `.lmpk` 单文件项目打包时，可安装 **LayMesh Desktop**：

- **Python 可选安装**：`python -m pip install "laymesh[desktop]"`（安装后可直接运行 `laymesh desktop` 或调用 `install_desktop_shortcuts()` 注册开始菜单/桌面快捷方式）。
- **Windows 安装包与源码构建**：Windows 提供免管理员权限的 NSIS x64 安装程序（可选 `.lay`/`.laydoc`/`.lmpk` 文件关联）；Linux / macOS 亦支持源码构建与 `cargo tauri build`。

详见[桌面工作台与 `.lmpk` 项目包](desktop.zh-CN.md)。

## 安装平台 wheel

要求 Python 3.10+。从 [PyPI](https://pypi.org/project/laymesh/) 安装对应平台的发行包；使用 `--version` 核对实际版本：

```sh
python -m pip install laymesh
python -m laymesh --version
```

也可按[发布流程](../../packaging/README.zh-CN.md)构建 wheel，再使用 `python -m pip install /path/to/laymesh-<version>-<tags>.whl` 安装生成的具体文件。请选择匹配操作系统、架构及 Linux glibc 版本的包。[画廊](../gallery/README.zh-CN.md)中的仓库示例需要另行获取，pip 不安装示例目录。

一次安装包含 CLI、原生图表、Python API、Jupyter Magic、NumPy/pandas 数据绑定和 Matplotlib Figure 导入。NumPy、pandas、Matplotlib 与 IPython 都是默认依赖。

请安装到 Notebook 内核使用的 Python 环境。在 Notebook 中可用 `%pip install laymesh` 指定当前内核环境。JupyterLab 等 Notebook 应用需另行安装。

## 平台与字体

| 构建目标 | 要求 |
| --- | --- |
| Windows x64 | 64 位 Windows 与 x64 Python |
| macOS Intel / Apple Silicon | macOS 14+，Python 架构匹配 |
| Linux x64 / arm64 | glibc 不低于 wheel 的 `manylinux_2_XX` 标签 |

发行流程为以上五个平台构建 wheel，并分别检查 Python 3.10、3.13、3.14 的安装与使用。Linux 标签依据引擎实际 GLIBC 符号要求生成；请检查下载文件名中的 `manylinux_2_XX`，不要按旧版本包推断兼容性。完整验证见[发布工作流](https://github.com/muxkin/LayMesh/actions/workflows/publish-pypi.yml)。当前没有 Alpine/musl、32 位系统和 Windows ARM64 wheel。

wheel 包含一个 Rust 原生程序、公式字体及依赖许可。绘图时不下载引擎或字体，无需额外安装 Rust、Node.js 或 TeX。正文使用系统或用户字体；缺字会警告并显示方框。共享可复现图件时请提供明确的字体文件。文档网页预览单独提供自己的字体。

## 首次运行

将下列源码保存为 `figure.lay`：

```lay
page = canvas(size=(120 mm, 90 mm), background="#ffffff")
p = plot(size=(110 mm, 80 mm),
         x=axis(label="Time (s)"), y=axis(label="Signal"))
p.line(x=[0, 1, 2, 3], y=[1, 3, 2, 4], label="Experiment")
p.legend(position="top_left")
page.add(p, offset=(5 mm, 5 mm))
```

```sh
python -m laymesh validate figure.lay
python -m laymesh inspect figure.lay --json
python -m laymesh render figure.lay -o figure.pdf
python -m laymesh render figure.lay -o figure.png --dpi 300
```

`laymesh` 与 `python -m laymesh` 调用同一引擎。`validate` 检查源码和素材；`render` 检查后生成文件。错误返回非零状态，并说明文件、行、列及原因。`inspect --json` 输出尺寸、坐标映射、变换和诊断。使用 `--warnings show|hide` 或 `LAYMESH_WARNINGS` 控制警告；隐藏警告仍保留错误和检查 JSON 中的诊断。

## 源码开发

需要 Rust 1.93.1；构建脚本需要 Python 3.11+。在仓库根目录运行：

```sh
cargo build --release --locked -p laymesh-cli
python -m pip install -e './python'
python -m laymesh render examples/basic.lay -o basic.pdf
```

直接运行原生程序时使用 `target/release/laymesh`（Windows 为 `target/release/laymesh.exe`），或 `cargo run --release --locked -p laymesh-cli --`。可编辑安装使用仓库中的引擎，不内置它。开发时可用 `LAYMESH_CLI` 指定其他原生程序。

[基本概念](concepts.zh-CN.md) · [第一张布局](first-layout.zh-CN.md) · [Python API](python-reference.zh-CN.md) · [Notebook](notebook.zh-CN.md)
