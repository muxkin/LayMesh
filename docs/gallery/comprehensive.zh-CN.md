# 综合应用

从组件、照片和数据出发，组合双栏图版、局部放大图、示意图和组会幻灯片。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。 导出多页文档中的一页时，加上 `--page 1`。

<a id="hello"></a>

### 第一张图

用矩形、文字和锚点创建简单页面。

![第一张图](../../site/media/hello-960.webp)

[源码](../../examples/hello.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/hello.html)

<a id="basic"></a>

### 素材拼版

一份素材定义在两个位置以不同宽度和裁剪参数复用。

![素材拼版](../../site/media/basic-960.webp)

[源码](../../examples/basic.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/basic.html)

<a id="functions"></a>

### 函数与控制流

用列表、单位、自定义函数和循环计算文字结果。

![函数与控制流](../../site/media/functions-960.webp)

[源码](../../examples/functions.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/functions.html)

<a id="scripted"></a>

### 组件卡片

导入本地组件，在循环中放置三张卡片。

![组件卡片](../../site/media/scripted-960.webp)

[源码](../../examples/scripted.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/scripted.html)

<a id="vector"></a>

### 矢量绘制

集中展示路径、渐变、镂空、虚线和轮廓融合。

![矢量绘制](../../site/media/vector-960.webp)

[源码](../../examples/vector.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/vector.html)

<a id="outlines"></a>

### 复合边框

单线、双线、三线以及虚线边框可重复使用。

![复合边框](../../site/media/outlines-960.webp)

[源码](../../examples/outlines.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/outlines.html)

<a id="typography"></a>

### 文字与公式

混合字体、彩色文字段、换行与公式排版。

![文字与公式](../../site/media/typography-960.webp)

[源码](../../examples/typography.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/typography.html)

<a id="showcase"></a>

### 科研复合图版总览

在 180 × 116 mm 双栏图版中组合机理示意图、显微局部放大与标尺、动力学误差棒拟合及二维自由能等高线。

![科研复合图版总览](../../site/media/showcase-960.webp)

[源码](../../examples/showcase.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/showcase.html)

<a id="recipe-multipanel"></a>

### 双栏四面板图

将 CSV 中四组时间序列放在同样大小的数据矩形内，按绘图区锚点对齐。

![双栏四面板图](../../site/media/recipes-multipanel-figure-960.webp)

[源码](../../examples/recipes/multipanel/figure.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/recipes-multipanel-figure.html)

<a id="recipe-microscopy"></a>

### 显微图与局部放大

在一幅合成显微图上标出取景区，分别由源图像素间距计算全图与放大图的矢量标尺。

![显微图与局部放大](../../site/media/recipes-microscopy-figure-960.webp)

[源码](../../examples/recipes/microscopy/figure.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/recipes-microscopy-figure.html)

<a id="recipe-schematic"></a>

### 扩散通量示意图

让箭头跟随两个浓度区的相对位置，用矢量公式说明通量的方向。

![扩散通量示意图](../../site/media/recipes-schematic-figure-960.webp)

[源码](../../examples/recipes/schematic/figure.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/recipes-schematic-figure.html)

<a id="recipe-python-data"></a>

### 重复测量的均值与标准差

用 pandas 和 NumPy 汇总每个时间点的三个示例值，保存可独立渲染的图版及数组。

![重复测量的均值与标准差](../../site/media/recipes-python-data-figure-960.webp)

[源码](../../examples/recipes/python-data/figure.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/recipes-python-data-figure.html)

<a id="recipe-deck"></a>

### 组会双页报告

用 .laydoc 组织研究问题和示例浓度曲线，两页保持相同的 16:9 比例。

![组会双页报告](../../site/media/recipes-deck-briefing-960.webp)

[源码](../../examples/recipes/deck/briefing.laydoc) · [在线编辑](https://muxkin.github.io/LayMesh/examples/recipes-deck-briefing.html)

[画廊目录](README.zh-CN.md)
