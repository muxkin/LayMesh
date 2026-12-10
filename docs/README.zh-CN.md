# LayMesh 文档

[English](README.en.md)

## 开始使用

安装引擎，认识素材与实例，完成第一张版面和数据图。

### 环境准备

- [安装与验证](topics/install.zh-CN.md) — 从 VS Code 或 Python 安装引擎，并用第一份文件验证渲染。
- [基本概念](topics/concepts.zh-CN.md) — 区分画布、可复用素材与已放置实例，理解锚点何时可用。
- [编辑器支持](topics/editors.zh-CN.md) — 在编辑器中运行实时预览、定位诊断并连接语言服务器。
- [桌面工作台与 .lmpk](topics/desktop.zh-CN.md) — 使用独立桌面客户端编辑、打包 .lmpk 单文件项目，并驱动多屏 4K 演讲台。

### 首次实践

- [第一张版面](topics/first-layout.zh-CN.md) — 把文字和图形放在指定物理位置，再从实例锚点继续排布。
- [第一张数据图](topics/first-plot.zh-CN.md) — 为一组测量值指定坐标轴、折线和图例，导出第一幅数据图。

## 版面与素材

在物理尺寸确定的画布上放置图像、矢量图形、文字与公式。

### 画布与定位

- [单位与尺寸](topics/units.zh-CN.md) — 换算 mm、pt 与 px，区分无量纲数据、布局分辨率与导出分辨率。
- [放置与锚点](topics/anchors.zh-CN.md) — 使用布局框、路径或绘制边界选点，连接端点并旋转实例。
- [组与复用](topics/groups.zh-CN.md) — 用容器锚点组织多件素材，再以函数和模块复用整组布局。

### 图像与矢量素材

- [图像导入与裁剪](topics/images.zh-CN.md) — 控制照片的尺寸与裁剪，解析跨模块图像资源及其相对路径。
- [形状与路径](topics/shapes.zh-CN.md) — 用原生线段、曲线与闭合路径绘图，设置描边和端帽。
- [形状箭头](topics/arrows.zh-CN.md) — 控制形状箭头的中心线、头部和弯折，并将两端连接到锚点。
- [填充渐变与边框](topics/fills.zh-CN.md) — 为封闭图形设置实色、纹理或渐变，并组合多层背景。
- [视频与音频](topics/media.zh-CN.md) — 裁剪视频、安排独立音轨，并导出包含媒体的演示。

### 文字与公式

- [文字与字体](topics/fonts.zh-CN.md) — 选择字体与回退顺序，控制换行、字重和片段样式。
- [数学公式](topics/formulas.zh-CN.md) — 排版独立及行内公式，检查数学字体与 PDF 文字提取。
- [艺术字、阴影与发光](topics/art-effects.zh-CN.md) — 组合字形描边、沿路径文字和立体效果，试用效果预设目录。

## 科研绘图

从数据域与坐标轴出发，控制科研图的物理尺寸、图层和标注。

### 绘图基础

- [绘图总览](topics/plot-reference.zh-CN.md) — 按数据层组织图表，查阅常用绘图方法及版面控制。
- [绘图区与物理尺寸](topics/plot-area.zh-CN.md) — 固定数据矩形的偏移与物理尺寸，使不同面板的坐标轴对齐。
- [坐标轴与刻度](topics/axes.zh-CN.md) — 设置坐标域、刻度和网格，排版标签、指数和科学计数法。
- [数据输入与缺失值](topics/data.zh-CN.md) — 从数组或表格列取数，处理缺失值和断开的绘图区域。
- [图例与共享色标](topics/legends.zh-CN.md) — 排布图例，让多个面板共享颜色映射和独立色标。
- [数据锚点与标注](topics/annotations.zh-CN.md) — 把文字与箭头连接到数据点，让标注随图表几何变化。

### 直角坐标图

- [折线与散点](topics/line-scatter.zh-CN.md) — 在相同坐标域中叠加散点、折线、误差棒与填充带。
- [柱图与阶梯](topics/bars.zh-CN.md) — 使用数据宽度绘制柱形，控制基线、分组与阶梯图层。
- [热图与等高线](topics/heatmaps.zh-CN.md) — 指定网格边界和等高线，使用色图与色标表达数值范围。
- [多轴与断轴](topics/multi-axes.zh-CN.md) — 将图层绑定到命名坐标轴，设置断轴并检查可见数据域。

### 统计分布

- [分布统计](topics/hist-ecdf.zh-CN.md) — 比较直方图、累积分布、箱线图与小提琴图的统计表达。

### 极坐标图

- [极坐标与雷达](topics/polar-projection.zh-CN.md) — 映射角度与半径，选择极坐标图层并布置雷达图。

## 图版配方

从完整项目入手，制作期刊多面板图、显微拼图、机理图和报告演示。

### 论文图版

- [双栏多面板图](topics/recipe-multipanel.zh-CN.md) — 对齐期刊双栏图的绘图区，并以共同布局规则放置面板标签。
- [显微照片拼图](topics/recipe-microscopy.zh-CN.md) — 拼接显微照片，为裁剪后的视野添加放大窗与矢量标尺。
- [机理示意图](topics/recipe-schematic.zh-CN.md) — 连接矢量形状、路径和公式，绘制可随节点移动的机理图。
- [Python 数据图版](topics/recipe-python-data.zh-CN.md) — 把 NumPy 或 pandas 数据带入图版，并保存可独立渲染的源码。

### 报告与演示

- [样式与动画综合案例](topics/style-animation-examples.zh-CN.md) — 从样式卡片、艺术海报到完整仪表板，比较主题组织与播放方式。
- [多页报告演示](topics/recipe-deck.zh-CN.md) — 用分离的页面文件编排组会报告，并输出多页演示。

## 样式与动画

使用共享样式表、关键帧和放映步骤，为版面添加一致的外观与运动。

### 样式手册

- [样式手册](topics/lcss.zh-CN.md) — 向画布导入样式表，分离主题、定位和数据。
- [选择器、变量与级联](topics/style-cascade.zh-CN.md) — 按选择器、重要性和声明顺序解析规则，使用变量复用外观。
- [外观属性与单位](topics/style-properties.zh-CN.md) — 按属性查询单位、继承、默认值及适用对象，并排查不兼容声明。
- [阴影与效果](topics/style-shadows.zh-CN.md) — 叠加内外阴影，只覆盖偏移或模糊半径等特定字段。
- [样式与动画库](topics/style-libraries.zh-CN.md) — 从内置库导入样式，把共用规则提取为主题，并接入第三方 CSS。

### 动画与多页文档

- [动画手册](topics/animation.zh-CN.md) — 在静态布局上添加第一段入场动作，安排点击或自动播放。
- [自定义关键帧](topics/animation-keyframes.zh-CN.md) — 将关键帧编排为带时长、延迟和重复次数的动作。
- [放映与多页演示](topics/animation-presentation.zh-CN.md) — 组织多页演示的播放步骤，使用演讲者视图和播放控制。
- [多页文档](topics/documents.zh-CN.md) — 把独立页面装配成文档，选择单页或完整文档导出。
- [页间转场](topics/page-transitions.zh-CN.md) — 选择页间转场、设置参数，查阅完整 GL 转场目录。
- [导出、兼容与排错](topics/animation-export.zh-CN.md) — 导出时间轴、视频和动图，检查快照、降级与诊断。

## 运行与集成

通过命令行或 Python 生成图版，检查诊断并导出所需格式。

### 运行与导出

- [CLI 使用](topics/cli.zh-CN.md) — 验证、检查和导出图版，查询 CLI 命令与常用选项。
- [导出格式与分辨率](topics/export.zh-CN.md) — 选择矢量或光栅输出，控制分辨率并打包离线演示。
- [检查与警告](topics/diagnostics.zh-CN.md) — 从源位置与检查结果定位布局警告、非法数据与导出问题。

### Python 与 Notebook

- [Python API](topics/python-reference.zh-CN.md) — 传入原生数组或 DataFrame，保存源码并独立重渲染。
- [Notebook Magic](topics/notebook.zh-CN.md) — 在单元格中预览、导出图版，并直接引用内核变量。
- [Matplotlib 导入](topics/matplotlib.zh-CN.md) — 将 Matplotlib Figure 转成可放置素材，决定矢量或栅格策略。

### 开发接口

- [库作者文档注释](topics/library-docs.zh-CN.md) — 给库函数编写双语文档注释，在补全和悬停中展示接口。
- [Rust / WASM API](topics/node.zh-CN.md) — 在 Rust 或 WASM 中编译和渲染，管理资源与诊断结果。

## 交互目录

逐条试用离线样式库与动画，查看支持状态并编辑实际示例。

### 样式库

- [Bootstrap](topics/style-bootstrap.zh-CN.md) — 检索 Bootstrap 类，预览支持的外观并调整参数。
- [Open Props](topics/style-open-props.zh-CN.md) — 检索 Open Props 变量，将颜色、渐变和阴影应用到对象。
- [Animate.css](topics/style-animate-library.zh-CN.md) — 检索 Animate.css 类和关键帧，检查动效库的兼容范围。

### 动画效果

- [97 个效果目录](topics/animation-catalog.zh-CN.md) — 在同一预览中切换 97 种动画，并按效果组查找类名。

## 示例库

按科研任务浏览精选示例、预览输出并打开可编辑源码。

### 分类画廊

- [画廊首页](gallery/README.zh-CN.md) — 按分类浏览精选源码与渲染结果。
- [定位与锚点](gallery/positioning.zh-CN.md) — 浏览定位与锚点的精选示例、源码和可编辑预览。
- [组与模块](gallery/containers.zh-CN.md) — 浏览组与模块的精选示例、源码和可编辑预览。
- [图像与裁剪](gallery/images.zh-CN.md) — 浏览图像与裁剪的精选示例、源码和可编辑预览。
- [形状与路径](gallery/shapes.zh-CN.md) — 浏览形状与路径的精选示例、源码和可编辑预览。
- [文字与公式](gallery/typography.zh-CN.md) — 浏览文字与公式的精选示例、源码和可编辑预览。
- [脚本与循环](gallery/scripting.zh-CN.md) — 浏览脚本与循环的精选示例、源码和可编辑预览。
- [主题与样式](gallery/styles.zh-CN.md) — 浏览主题与样式的精选示例、源码和可编辑预览。
- [科研绘图](gallery/plots.zh-CN.md) — 浏览科研绘图的精选示例、源码和可编辑预览。
- [Notebook 图版](gallery/notebook.zh-CN.md) — 浏览Notebook 图版的精选示例、源码和可编辑预览。
- [完整项目](gallery/comprehensive.zh-CN.md) — 浏览完整项目的精选示例、源码和可编辑预览。

## 参考与开发

查阅语言规则与参数签名，了解引擎架构、迁移和文档维护。

### 语言与接口

- [语言参考](language-reference.zh-CN.md) — 查询语言语法、数据类型、控制流和模块作用域。
- [公开参数参考](topics/interface-reference.zh-CN.md) — 逐项查阅注册接口的参数、类型、默认值、合法取值与最小示例。
- [统一 API 迁移](topics/migration.zh-CN.md) — 用统一的尺寸与外观参数替换旧写法，并核对导出结果。
- [版本变更日志](topics/release-notes.zh-CN.md) — 按版本号查阅新增功能、架构演进与重要兼容性变更。

### 实现与维护

- [引擎架构](architecture.zh-CN.md) — 理解解析、布局、渲染和导出后端之间的数据流。
- [文档站构建](../site/README.md) — 生成静态站、同步示例并检查浏览器工作区和公开链接。
- [播放实现与验证](topics/animation-internals.zh-CN.md) — 理解动画采样、描线与揭示效果的实现及验证范围。
