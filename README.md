# LayMesh

**用可读代码绘制科研图，按物理尺寸组织版面。** 一个可编辑项目即可组合原生数据图表、显微/实验照片、矢量图形、文字、LaTeX 公式与音视频，导出出版级矢量 PDF/SVG、高分辨率位图、可编辑 PPTX、离线 HTML 放映包或动画视频。

[在线文档](https://muxkin.github.io/LayMesh/) · [快速上手](docs/topics/install.zh-CN.md) · [语言参考](docs/language-reference.zh-CN.md) · [视频教程（Bilibili）](https://www.bilibili.com/video/BV1gpHn6eE4V) · [English](README.en.md)

![LayMesh 科研复合图版](site/media/showcase-1920.webp)

[查看双栏复合图版源码](examples/showcase.lay)（180 × 116 mm：机理示意图 · 显微标尺与局部放大 · 动力学误差棒拟合 · 二维自由能等高线）

<a id="三分钟上手"></a>
<a id="english-quick-start"></a>

## 1 分钟体验

安装 [VS Code 扩展](https://marketplace.visualstudio.com/items?itemName=Hyacine.laymesh-language)（或从 [Releases](https://github.com/muxkin/LayMesh/releases/latest) 下载平台 VSIX，内置原生 Rust 引擎，无需 Python/Rust/npm），保存以下内容为 `figure.lay` 并运行 **LayMesh：打开预览**：

<!-- example:examples/quickstart.lay static -->

```lay
canvas(size=(88 mm, 62 mm), background="#ffffff", font_family="DejaVu Sans")

t_fit = [0, 0.5, 1, 1.5, 2, 2.5, 3, 3.5, 4, 4.5, 5, 5.5, 6]
y_fit = [0.00, 0.21, 0.38, 0.51, 0.61, 0.70, 0.76, 0.81, 0.85, 0.88, 0.91, 0.93, 0.94]
y_lo  = [0.00, 0.16, 0.32, 0.45, 0.55, 0.64, 0.71, 0.76, 0.80, 0.84, 0.87, 0.89, 0.91]
y_hi  = [0.03, 0.26, 0.44, 0.57, 0.67, 0.76, 0.81, 0.86, 0.90, 0.92, 0.95, 0.97, 0.97]
t_exp = [0, 1, 2, 3, 4, 5, 6]
y_exp = [0.02, 0.36, 0.63, 0.74, 0.87, 0.90, 0.95]
y_err = [0.03, 0.05, 0.05, 0.04, 0.04, 0.03, 0.03]

p = plot(
  size=(86 mm, 59 mm),
  plot_area=box(offset=(14 mm, 5 mm), size=(68 mm, 41 mm)),
  frame=box,
  style=plot_style(font_size=7.5 pt, tick_font_size=7 pt, label_font_size=8 pt, grid_color="#e2e8f0"),
  x=axis(label="Time $t$ (s)", range=(-0.3, 6.3), ticks=[0, 1, 2, 3, 4, 5, 6], grid=major),
  y=axis(label="Normalized signal $I/I_0$", range=(-0.06, 1.08), ticks=[0, 0.2, 0.4, 0.6, 0.8, 1.0], grid=major),
)
p.band(x=t_fit, lower=y_lo, upper=y_hi, fill="#0072B2", opacity=0.16)
p.line(x=t_fit, y=y_fit, color="#0072B2", line_width=1.1 pt, label="Exponential fit")
p.errorbar(x=t_exp, y=y_exp, yerr=y_err, color="#162d42", line_width=0.6 pt)
p.scatter(x=t_exp, y=y_exp, color="#ffffff", marker=circle, marker_size=3 pt,
          marker_border_color="#162d42", marker_border_width=0.8 pt, label="Experiment")
p.legend(position=bottom_right, font_size=7 pt, background="#ffffff",
         border_color="#dbe4ee", border_width=0.45 pt, padding=1.3 mm)

chart = add(p, offset=(1 mm, 1.5 mm))
add(text("$I(t) = 1 - e^{-t/\tau},\ \tau = 2.1\,\mathrm{s}$", font_size=7.2 pt, color="#162d42"),
    anchor=top_left, target=chart.plot_top_left, offset=(2.5 mm, 2 mm))
```

![quickstart.lay 渲染结果](site/media/quickstart-960.webp)

源码 · [quickstart.lay](examples/quickstart.lay)

<!-- /example -->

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

## 在 Typst 里插图

安装 Typst CLI 后，在空目录执行以下命令，得到带内联图的 `main.typ`、`lay_cache_inline.pdf` 和编译好的 `main.pdf`。

```sh
laymesh typst init main.typ
laymesh typst build main.typ
```

要在已有文档引用 `figs/curve.lay`，把下面的代码写入 `main.typ`，再执行上面的 `build` 命令。

```typ
#import "@local/laymesh:0.13.1"
#let lay = laymesh.bind(file => read(file, encoding: none))
#figure(lay("curve", width: 85mm), caption: [Response])
```

保存后可用 `laymesh typst watch main.typ` 自动更新图。VS Code 扩展在受信任的工作区默认自动监听，无需重复启动。参见[完整示例](examples/typst/main.typ)和 [CLI 用法](docs/topics/cli.zh-CN.md)。

## 文档导航

| 分类 | 入口 |
| --- | --- |
| 开始使用 | [安装](docs/topics/install.zh-CN.md) · [桌面工作台](docs/topics/desktop.zh-CN.md) · [第一张版面](docs/topics/first-layout.zh-CN.md) · [第一张数据图](docs/topics/first-plot.zh-CN.md) |
| 版面与绘图 | [放置与锚点](docs/topics/anchors.zh-CN.md) · [绘图总览](docs/topics/plot-reference.zh-CN.md) · [对齐绘图区](docs/topics/plot-area.zh-CN.md) |
| 图版配方 | [双栏多面板](docs/topics/recipe-multipanel.zh-CN.md) · [显微拼图](docs/topics/recipe-microscopy.zh-CN.md) · [机理图](docs/topics/recipe-schematic.zh-CN.md) · [Python 数据](docs/topics/recipe-python-data.zh-CN.md) · [多页报告](docs/topics/recipe-deck.zh-CN.md) |
| 示例画廊 | [全部分类](docs/gallery/README.zh-CN.md) · [科研绘图](docs/gallery/plots.zh-CN.md) · [完整项目](docs/gallery/comprehensive.zh-CN.md) |
| 交互目录 | [样式库](docs/topics/style-libraries.zh-CN.md) · [97 种动画](docs/topics/animation-catalog.zh-CN.md) · [对象效果](docs/topics/art-effects.zh-CN.md) · [渐变对照画廊](https://muxkin.github.io/LayMesh/gradient-gallery.html) |
| 参考 | [语言语法](docs/language-reference.zh-CN.md) · [接口与参数](docs/topics/interface-reference.zh-CN.md) · [导出](docs/topics/export.zh-CN.md) · [变更日志](docs/topics/release-notes.zh-CN.md) · [文档总目录](docs/README.zh-CN.md) |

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

LayMesh 采用 [MIT 许可证](LICENSE)；原生依赖、字体和配色许可见 [第三方声明](THIRD_PARTY_NOTICES.md)。
