# 版本变更日志（Release Notes）

本页按版本号记录 LayMesh 引擎、桌面工作台、渲染导出、Python 集成与编辑器生态的重要新增能力、性能架构演进和兼容性变更。完整标签归档见 [GitHub Releases](https://github.com/muxkin/LayMesh/releases)。

<a id="compatibility"></a>

## 重要兼容性与行为变更速查

升级版本前可先核对以下影响输出或写法的历史变更：

| 版本 | 影响范围 | 变更摘要 | 迁移 / 参考 |
| --- | --- | --- | --- |
| `v0.12.0` | 模块和画布 | 移除花括号导入，隐式画布改用 96 DPI | [迁移说明](#v0-12-0) |
| `v0.9.0` | 原生与 Web 渲染后端 | 全面移除 C++ Skia、CanvasKit、`resvg`/`tiny-skia` 与旧 `svg2pdf` 依赖，统一迁移至纯 Rust `vello_cpu` + `krilla` PDF + WebGL2 4K 合成器 | [引擎架构](../architecture.zh-CN.md) · [导出矩阵](export.zh-CN.md#backend-matrix) |
| `v0.8.1` | 页面入口语法 | 允许省略 `canvas(...)` 直接调用顶层 `add(...)`（自动创建 `160 × 90 mm`、300 DPI 透明画布） | [基本概念](concepts.zh-CN.md) |
| `v0.7.2` | 渐变与配色表 | 渐变默认在现代颜色下使用 CSS Color 4 OKLab 插值；色图预设统一为 Matplotlib 3.11.2 原生颜色表（87 预设 / 174 含反向），旧 `cividis`/`RdBu` 输出可能有细微变化 | [填充渐变与边框](fills.zh-CN.md#gradients) · [颜色映射与预设](heatmaps.zh-CN.md#cmaps) |
| `v0.5.0` | 统一 API 与箭头 | 线条箭头统一迁至 `line(..., end_head=head(...))`，`arrow(...)` 改为闭合形状箭头；开放描边用 `line_*`、闭合轮廓用 `border_*` | [统一 API 迁移](migration.zh-CN.md) |

---

<a id="v0-13-1"></a>

## `v0.13.1` (2027-01-01)

修复了 Typst 文档引用不同目录下同名图稿时的 `Conflicting figure ID` 错误。可以直接使用 `lay("chapter-1/figure.lay")` 和 `lay("chapter-2/figure.lay")`，无需重命名图稿。

- 每个目录独立维护一份 `lay_cache_figure.pdf`。同一图稿在文中引用多次只渲染一次。指向同一个缓存文件的不同图稿仍会报错。
- PDF/A-2b 导出也按目录区分同名图。请将入口文件的导入更新为 `#import "@local/laymesh:0.13.1"`，再执行 `laymesh typst build main.typ`。

---

<a id="v0-13-0"></a>

## `v0.13.0` (2026-12-31)

在 Typst 文档中直接引用 `.lay` 图稿或写内联绘图代码。运行 `laymesh typst init main.typ` 创建示例，再运行 `laymesh typst build main.typ` 编译文档。需要单独安装 Typst CLI。

- 每幅图只生成一个同目录的 `lay_cache_<id>.pdf`。源代码、已记录的数据依赖、有效配置和渲染程序不变时，复用已有 PDF。
- VS Code 在受信任的工作区自动监听导入 LayMesh 的 Typst 入口。保存图稿或数据后更新相关图，Tinymist 可直接预览。
- `laymesh typst archive main.typ` 借助 Poppler 的 `pdftocairo` 输出 PDF/A-2b。

---

<a id="v0-12-2"></a>

## `v0.12.2` (2026-12-23)

修复了直角坐标图中实线坐标轴相交处的缺角。普通双轴、四边框和贴边的附加轴都使用同一套连接规则。已有图稿用新版重新导出即可，无需改动绘图代码。

- 样式相同的相邻实线共用一条路径，半透明线条在拐角处不会重复着色。不同线宽的平头实线按相邻轴线的实际宽度衔接。
- 保留断轴间隙、偏移轴的位置和虚线起点。独立端点保持原有端帽。

---

<a id="v0-12-1"></a>

## `v0.12.1` (2026-12-18)

0.12.1 包含 0.12.0 的全部功能。桌面模板测试改为独立编译三张学术幻灯片。Notebook 导出测试会校验同一可编辑段落的完整内容，允许不同字体将文字分成多个文本块。

---

<a id="v0-12-0"></a>

## `v0.12.0` (2026-12-18)

- **升级前请检查导入语法。** 将 `import {card} from "./lib.lay"` 改为 `from "./lib.lay" import card`。也可以写 `import "./lib.lay" as lib`，通过 `lib.card(...)` 调用。裸枚举词仅用于内置接口的枚举参数，其他位置请使用字符串。
- **检查旧图中的 px 尺寸。** 顶层 `add(...)` 创建的隐式画布现在与显式画布一样使用 96 DPI。依赖旧换算的图请显式创建 `canvas(size=(160mm,90mm), layout_dpi=300)`，并在该画布上放置素材。导出 DPI 仍独立控制。
- 列表和字典支持值语义更新、展开与推导式，赋值支持元组解包。新增 `@laymesh/table`、学术与深色演示模板，以及可供锚点布局使用的页面区域。
- 增加 Markdown、段落换行、分散对齐与字体宽度控制。PPTX 可选择将支持的公式导出为可编辑的 Office 公式。
- 命令行导出默认不限制总像素，可用 `--max-pixels` 设置预算。交互和库环境默认上限为 10 亿像素，文件格式和内存限制仍然适用。
- 语言服务改进跨文件重命名、模块补全和增量解析。离线 Skill 支持按中英文功能名、Matplotlib 术语或参数路径查找接口，附带环境诊断和论文图模板。

---

<a id="v0-11-2"></a>

## `v0.11.2` (2026-12-13)

修复了接近水平方向的线性渐变可能导致 PowerPoint 提示修复文件的问题。导出 PPTX 时，四舍五入后达到 360° 的角度会写为等价的 0°，渐变仍可编辑。

---

<a id="v0-11-1"></a>

## `v0.11.1`（2026-12-11）

**内置只读上下文 `ctx`、`.laydoc` `meta={...}` 透传、细粒度 `ctx` 增量缓存与 LSP 补全诊断**

- **内置只读上下文 `ctx`**：新增确定性、可遮蔽的 `ctx` 内置对象——包含词法模块入口判断 `ctx.is_main`（便于组件模块通过 `if ctx.is_main { ... }` 编写独立预览）、动态文档状态 `ctx.in_document`、自动页码与进度 `ctx.page.{number, index, total, progress, is_first, is_last, id, name, meta}` 及文档上下文 `ctx.doc.{name, meta}`。详见[多页文档 · 只读上下文 `ctx`](documents.zh-CN.md#ctx)。
- **`.laydoc` `meta={...}` 纯数据透传**：`document(..., meta={...})` 与 `page(..., meta={...})` 支持纯数据字典（保留 `IndexMap` 插入顺序与物理单位如 `12mm`），同时支持在 `.laydoc` 中读取 `doc.meta` / `p.meta`，并支持多个页面复用同一张 `.lay` 模板按页编译。
- **细粒度增量缓存、LSP 与桌面模板升级**：`CompileSession` 与 `WorkspaceCompiler` 均按实际读取到的 `ctx` 位掩码精确追踪依赖（追加新页或修改 `doc.meta` 仅失效真正读取对应字段的页面）；LSP 新增 `ctx.` / `ctx.page.` / `ctx.doc.` / `ctx.doc.meta.` 补全、双语悬停文档与未知属性 `E_NAME` 静态诊断；桌面工作台内置 `16:9 学术演讲文稿` 模板升级为通过共享 `slides/theme.lay` 演示自动页码、进度条与 `ctx.is_main` 自预览。

---

<a id="v0-10-0"></a>

## `v0.10.0`（2026-12-10）

**LayMesh Desktop 跨平台桌面工作台、`.lmpk` 项目包、`laymesh[desktop]`、强类型 `SceneNode` IR 与独立函数文档站**

### 桌面工作台与 Python 可选包

- **LayMesh Desktop 桌面工作台**：新增独立 Tauri v2 + Vue 3 跨平台原生工作室，进程内直连纯 Rust 核心（`laymesh-core`、`laymesh-render`、`laymesh-language`），支持 6 套内置启动模板、零弹窗即时模板草稿、`.lmpk` 影子自动保存与崩溃恢复，以及普通本地源码文件夹的纯 VS Code 语义。详见[桌面工作台与 `.lmpk` 项目包](desktop.zh-CN.md)。
- **`.lmpk` 单文件项目包（Schema v1）**：标准 ZIP 容器封装源码、资源与封面 `preview.png`，打开自动解包至独立会话目录、保存自动重打包并刷新缩略图。
- **双屏 4K 全屏演讲控制台**：演讲者主窗口与 4K 观众窗口均自动进入全屏（退出自动还原、`F11` 切换、主副屏一键同步互换），集成激光笔、同步荧光笔墨迹、演讲备注缩放、倒计时、缩略图胶片条与 60 Hz 显存 GLSL 125/125 页间转场。
- **Windows 安装包与 `laymesh[desktop]`**：提供免管理员权限的 Windows x64 NSIS 3 安装程序（可选 `.lay`/`.laydoc`/`.lmpk` 文件关联），以及 Python 可选扩展 `pip install "laymesh[desktop]"`、`laymesh desktop` CLI 入口与 `open_desktop`、`install_desktop_shortcuts`、`uninstall_desktop_shortcuts` 接口（见[Python API](python-reference.zh-CN.md)）。

### 核心引擎与性能优化

- **强类型 `SceneNode` IR 与写时复制值容器**：将 `Scene.nodes` 与 `NodeCache` 迁移至强类型 `SceneNode` 中间表示（支持无损 JSON 往返），并将 DSL `List`/`Dict` 升级为写时复制 `Shared<T>`。
- **编译、路径与合成缓存**：新增 CSS / 字形 / 动画多级缓存、并行 lowering、共享 `WorkspaceCompiler`（统一采用标准 `dunce` 跨平台路径规范化）与单上下文 `DirectWebGL2Transitions`。

### 文档、LSP 直链与工程门禁

- **MATLAB 风格独立函数参考页与 LSP 直链**：120 个公开接口拆分为中英双语 240 个独立页面（含语法签名、在线可编辑 WASM 示例、分组参数表与 See Also 互链），LSP 悬停文档、参数提示与诊断 `codeDescription` 直达精确锚点；网页实时编辑器与桌面端共享同一套 CodeMirror 6 语言扩展层。
- **符号级站内搜索引擎**：覆盖 120 函数、86 样式属性、64 诊断码、87 色图与主题示例，索引体积缩小约 70%，支持分类筛选与精确行锚点直达。
- **完整诊断手册与可视化速查目录**：补齐 64 个生产 `E_*`/`W_*` 诊断码参考、87 色图可视化色带目录、科研图型视觉选型矩阵与跨导出后端能力矩阵，并在 `check-docs.py` 中接入覆盖率与结构门禁。

---

<a id="v0-9-0"></a>

## `v0.9.0`（2026-12-08）

**纯 Rust `vello_cpu` + `krilla` PDF 管线与 WebGL2 4K 透视合成器**

- **渲染核心纯 Rust 化**：彻底移除 C++ Skia、SkPDF、CanvasKit、`resvg`/`tiny-skia` 与旧 `svg2pdf`，原生位图与浏览器 WASM 统一由纯 Rust `vello_cpu` 0.5.0（多线程 SIMD / WASM `simd128`）完成，实现跨端比特级一致。
- **纯 Rust 矢量 PDF（`krilla` 0.8.2）**：主体矢量与可选中文字/公式语义（`ActualText` + `Tr 3`）保持矢量精度，复杂特效与锥形/重复渐变经 `vello_cpu` 高 DPI 局部分块嵌入。
- **WebGL2 4K 硬件合成器与 125/125 转场**：在 `vello_cpu` 纹理层之上新增轻量化 WebGL2 透视合成器（4K 200+ FPS）与覆盖全部 125 个 GL Transitions 的独立 WebGL2 着色器。
- **离线包体积大幅收紧**：`.zip.html` 离线放映包仅需单个 `laymesh.wasm`（压缩约 1 MiB），彻底告别大体积 CanvasKit WASM。

---

<a id="v0-8-2"></a>

## `v0.8.2`（2026-11-16）

**VS Code 预览交互式选区与锚点可视化**

- **点击选中与重叠循环**：在 VS Code 静态预览中支持左击选中对象、同位置反复点击穿透选择重叠层、右击直接跳转对应放置源码（见[编辑器支持](editors.zh-CN.md)）。
- **全量几何与图表锚点透视**：选中对象后可视化显示九点布局锚点、线端 `start`/`end`、路径节点与贝塞尔控制点（`path.nodes[i]`、`controls[j]`）、`path.bounds`/`ink.bounds`，以及图表坐标轴 `min`/`max`、刻度标签外接框与指数锚点。

---

<a id="v0-8-1"></a>

## `v0.8.1`（2026-11-12）

**更简洁的页面放置语法**

- **隐式默认画布**：支持省略 `canvas(...)` 直接编写顶层 `add(...)`，自动创建 `160 × 90 mm`、300 DPI 的默认画布，并将隐式画布分配移出递归求值栈。
- **发布流水线升级**：迁移 macOS 发布 CI 至受支持的新版本 runner。

---

<a id="v0-8-0"></a>

## `v0.8.0`（2026-10-20）

**可组合 3D 对象特效、连贯缩放与驻留动画渲染**

- **可组合对象特效**：推出 `reflection`（倒影）、`soft_edge`（柔边）与 `three_d`（3D 表面光照与透视），与 `shadow`/`glow` 统一纳入 `effects=[...]` 列表，并新增交互式对象效果目录（见[艺术字、阴影与发光](art-effects.zh-CN.md)）。
- **显示列表 v3 与驻留动画管线**：升级 `RetainedScene` 与 `DisplayList v3`，支持连贯手势缩放和跨端 3D 表面光栅化。

---

<a id="v0-7-2"></a>

## `v0.7.2`（2026-10-19）

**完整 CSS 渐变模型与多层背景**

- **完整渐变与插值空间**：支持 `linear-gradient`、`radial-gradient`、`conic-gradient` 及其三种 `repeating-*` 形式、多层逗号分隔背景以及 CSS Color 4 `in <space>`（含 OKLab / OKLCH / Display P3 / Lab 等）插值（见[填充渐变与边框](fills.zh-CN.md#gradients)）。
- **Open Props 30 组渐变配方验证**：原样支持 Open Props 渐变变量并附带跨端回归对比画廊。

---

<a id="v0-7-0"></a>

## `v0.7.0` – `v0.7.1`（2026-10-18）

**原生音视频播放与内嵌媒体 PowerPoint 导出**

- **视频与音频素材**：新增 `video(...)`、`audio(...)` 与 `canvas.play` / `step.play` / `document.play` 时间轴调度，支持视频裁剪、封面帧与独立音轨（见[视频与音频](media.zh-CN.md)）。
- **PPTX 内嵌媒体**：多页 `.laydoc` 导出可编辑 `.pptx` 时直接内嵌原生视频与音频播放（不支持的附带特效通过 `W_PPTX_MEDIA` 告知并保留播放）。

---

<a id="v0-6-0"></a>

## `v0.6.0` – `v0.6.6`（2026-10-11 – 2026-10-18）

**多页演讲控制台、增量预览与离线 HTML 导出**

- **演讲者控制台与 125 种页间转场**：推出双窗口演讲者模式、独立三引号演讲备注、GL Transitions 1.74.0 全部 125 种页间转场与增量页面预览。
- **Universal `.zip.html` 离线放映与可编辑导出**：单文件离线包支持在浏览器中直接放映、编辑源码并二次导出 15 种静态格式。
- **有界内存 PDF 分块导出**：优化大尺寸与多页 PDF 的局部特效分块预算与跨端资源去重。

---

<a id="v0-5-0"></a>

## `v0.5.0` – `v0.5.1`（2026-10-07 – 2026-10-09）

**可编辑 DrawingML PPTX、统一 API 与原生格式化**

- **原生可编辑 PPTX 导出**：直接生成符合 OpenXML DrawingML 规范的 `.pptx`，保留可编辑文字、矢量形状与图表。
- **统一参数命名体系与原生格式化**：统一 `size`、`line_*`、`border_*` 与 `line(..., end_head=head(...))`；内置纯 Rust 代码格式化器与 VS Code 文件图标主题（见[统一 API 迁移](migration.zh-CN.md)）。

---

<a id="v0-4-0"></a>

## `v0.4.0`（2026-10-06）

**艺术字、沿路径文字与透明效果**

- **艺术字能力**：新增 `text_path`（沿路径文字）、`text_warp`（文字变形）、`text_extrude`（立体挤出）以及 `shadow`、`glow` 透明阴影发光效果。

---

<a id="v0-3-0"></a>

## `v0.3.0`（2026-10-04）

**PyPI 稳定版发布与全功能默认集成**

- **开箱即用的 Python 平台 Wheel**：一次 `python -m pip install laymesh` 默认包含原生 Rust CLI、公式字体、Python 桥接 API、Jupyter `%laymesh`/`%%laymesh` Magic、NumPy/pandas 数据绑定与 Matplotlib Figure 导入（见[安装与验证](install.zh-CN.md)）。

## 相关主题

[统一 API 迁移](migration.zh-CN.md) · [引擎架构](../architecture.zh-CN.md) · [公开接口参考](interface-reference.zh-CN.md) · [检查与警告](diagnostics.zh-CN.md)
