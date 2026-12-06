# LayMesh

**用可读代码绘制科研图，按物理尺寸组织版面。** 一个可编辑项目即可组合原生数据图表、显微/实验照片、矢量图形、文字、LaTeX 公式与音视频，导出出版级矢量 PDF/SVG、高分辨率位图、可编辑 PPTX、离线 HTML 放映包或动画视频。

[在线文档](https://muxkin.github.io/LayMesh/) · [快速上手](docs/topics/install.zh-CN.md) · [语言参考](docs/language-reference.zh-CN.md) · [视频教程（Bilibili）](https://www.bilibili.com/video/BV1gpHn6eE4V) · [English](README.en.md)

![LayMesh 综合展示](site/media/showcase-1920.webp)

[查看展示图源码](examples/showcase.lay)

<a id="三分钟上手"></a>
<a id="english-quick-start"></a>

## 1 分钟体验

安装 [VS Code 扩展](https://marketplace.visualstudio.com/items?itemName=Hyacine.laymesh-language)（或从 [Releases](https://github.com/muxkin/LayMesh/releases/latest) 下载平台 VSIX，内置原生 Rust 引擎，无需 Python/Rust/npm），保存以下内容为 `figure.lay` 并运行 **LayMesh：打开预览**：

```lay
canvas(size=(120 mm, 90 mm), background="#ffffff")

p = plot(
    size=(110 mm, 80 mm),
    frame=box,
    x=axis(label="Time (s)", range=(0, 3)),
    y=axis(label="Signal (a.u.)", range=(0, 5)),
)
p.line(x=[0, 1, 2, 3], y=[1, 3, 2, 4], marker=circle, color="#0072B2", label="Experiment")
p.legend(position=top_left)
add(p, offset=(5 mm, 5 mm))
```

也可以完全省略 `canvas(...)` 直接写 `add(...)`（自动创建 `160 × 90 mm`、300 DPI 透明画布），或用 `page = canvas(...)` + `page.add(...)`。几何尺寸默认 `mm`，字号和线宽默认 `pt`；导出 DPI 与布局 `layout_dpi` 相互独立。

## CLI、Python 与 Jupyter

要求 Python 3.10+，平台 wheel 已内置原生 Rust 引擎和公式字体：

```sh
python -m pip install laymesh
laymesh validate figure.lay
laymesh render figure.lay -o figure.pdf
laymesh render figure.lay -o figure.png --dpi 300
```

```python
from laymesh import render_file

render_file("figure.lay", output="figure.pdf")
```

在 Jupyter Notebook 中运行 `%load_ext laymesh.ipython`，即可使用 `%laymesh` / `%%laymesh`，直接绑定 NumPy/pandas 数据或导入 Matplotlib Figure。

<a id="可以做什么"></a>
<a id="第一版的边界"></a>

## 文档导航

| 分类 | 入口 |
| --- | --- |
| 开始使用 | [安装](docs/topics/install.zh-CN.md) · [第一张版面](docs/topics/first-layout.zh-CN.md) · [第一张数据图](docs/topics/first-plot.zh-CN.md) |
| 版面与绘图 | [放置与锚点](docs/topics/anchors.zh-CN.md) · [绘图总览](docs/topics/plot-reference.zh-CN.md) · [对齐绘图区](docs/topics/plot-area.zh-CN.md) |
| 图版配方 | [双栏多面板](docs/topics/recipe-multipanel.zh-CN.md) · [显微拼图](docs/topics/recipe-microscopy.zh-CN.md) · [机理图](docs/topics/recipe-schematic.zh-CN.md) · [Python 数据](docs/topics/recipe-python-data.zh-CN.md) · [多页报告](docs/topics/recipe-deck.zh-CN.md) |
| 示例画廊 | [全部分类](docs/gallery/README.zh-CN.md) · [科研绘图](docs/gallery/plots.zh-CN.md) · [完整项目](docs/gallery/comprehensive.zh-CN.md) |
| 交互目录 | [样式库](docs/topics/style-libraries.zh-CN.md) · [97 种动画](docs/topics/animation-catalog.zh-CN.md) · [对象效果](docs/topics/art-effects.zh-CN.md) · [渐变对照画廊](https://muxkin.github.io/LayMesh/gradient-gallery.html) |
| 参考 | [语言语法](docs/language-reference.zh-CN.md) · [接口与参数](docs/topics/interface-reference.zh-CN.md) · [导出](docs/topics/export.zh-CN.md) · [文档总目录](docs/README.zh-CN.md) |

## 编程 Agent Skill

[LayMesh Skill](.agents/skills/laymesh/SKILL.md) 提供完整图版模板、诊断参考和离线接口查询。用于其他项目时，将整个 `.agents/skills/laymesh/` 目录复制到目标项目的技能目录。Codex 使用 `.agents/skills/`，Claude Code 使用 `.claude/skills/`，Cursor 使用 `.cursor/skills/`。在复制后的 `laymesh/` 目录中查询接口：

```sh
python scripts/lookup_api.py plot.bar
```

## 从源码构建

需要 **Rust 1.93.1** 与 Python 3.11+：

```sh
cargo build --release --locked -p laymesh-cli
python -m pip install -e './python'
cargo test --workspace --locked
python -m unittest discover -s python/tests -v
```

文档站与健康检查：`python scripts/check-docs.py` · `python scripts/build-docs.py`（详见 [site/README.md](site/README.md)）。

LayMesh 采用 [MIT 许可证](LICENSE)；原生依赖、字体和配色许可见 [第三方声明](release/THIRD_PARTY_NOTICES.md)。
