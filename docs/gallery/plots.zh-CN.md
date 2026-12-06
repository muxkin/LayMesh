# 科研数据绘图

直角坐标、极坐标与雷达图；物理绘图区保持固定，所有面板和共享装饰手动定位。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 精确坐标与统计

<a id="multi-axes-breaks"></a>

### 多轴与独立断口

三条纵轴使用不同的断区和物理间距；横轴也独立断开。固定绘图区的宽高和所有轴间距都可直接编辑。

![多轴与独立断口](../../site/media/plot-multi-axes-breaks-960.webp)

[源码](../../examples/plot/multi-axes-breaks.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-multi-axes-breaks.html)

<a id="statistics"></a>

### 基础图层与描述统计

明确的柱位置与堆叠基线、阶梯、加权规则一致的直方图、ECDF、箱线及小提琴图。常量小提琴样本保留中位数并给出预期警告。

![基础图层与描述统计](../../site/media/plot-statistics-960.webp)

[源码](../../examples/plot/statistics.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-statistics.html)

<a id="shared-colors"></a>

### 共享颜色与独立色标

非均匀热图、规则网格等高线、逐点颜色/大小/透明度共用一个中心发散标尺。独立水平色标手动放置。

![共享颜色与独立色标](../../site/media/plot-shared-colors-960.webp)

[源码](../../examples/plot/shared-colors.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-shared-colors.html)

<a id="inset"></a>

### 手动局部放大图

独立绘图区、箭头和文字通过已有锚点组合到组内；主图采用 symlog，局部放大图仍使用自己的线性映射。

![手动局部放大图](../../site/media/plot-inset-960.webp)

[源码](../../examples/plot/inset.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-inset.html)

## 极坐标与雷达图

<a id="polar-directions"></a>

### 方向曲线、跨零度与负半径

比较数学角与北向顺时针；负半径给出可隐藏的预期警告。

![方向曲线、跨零度与负半径](../../site/media/plot-polar-directions-960.webp)

[源码](../../examples/plot/polar-directions.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-polar-directions.html)

<a id="polar-errors"></a>

### 极坐标误差带与端帽

局部扇区中的径向/角向误差、空心标记和物理斜线纹理。

![极坐标误差带与端帽](../../site/media/plot-polar-errors-960.webp)

[源码](../../examples/plot/polar-errors.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-polar-errors.html)

<a id="polar-rose"></a>

### 角度直方图与扇环堆叠

周期分箱保留原始计数；逐柱基线实现手动堆叠，内孔使用 mm。

![角度直方图与扇环堆叠](../../site/media/plot-polar-rose-960.webp)

[源码](../../examples/plot/polar-rose.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-polar-rose.html)

<a id="polar-field"></a>

### 极坐标热图与周期等高线

非均匀径向网格与周期场共用独立色标，填色接缝不重复叠加。

![极坐标热图与周期等高线](../../site/media/plot-polar-field-960.webp)

[源码](../../examples/plot/polar-field.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-polar-field.html)

<a id="radar"></a>

### 原始量纲雷达图

明确每个指标范围，保留负温度单位和原始数值锚点；提供共同尺度对照。

![原始量纲雷达图](../../site/media/plot-radar-960.webp)

[源码](../../examples/plot/radar.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-radar.html)

<a id="polar-data"></a>

### Python 极坐标数据与缺失区域

NumPy 场与雷达数组保存为哈希 JSON，缺失邻接单元格保持空缺。

![Python 极坐标数据与缺失区域](../../site/media/plot-polar-data-960.webp)

[源码](../../examples/plot/polar-data.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-polar-data.html)

## 数据与配色

<a id="dictionary-series"></a>

### 字典循环绘图

用字典保存实验系列，通过循环绘制曲线并自动轮换 tab10 颜色。

![字典循环绘图](../../site/media/plot-dictionary-series-960.webp)

[源码](../../examples/plot/dictionary-series.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-dictionary-series.html)

<a id="cmap-presets"></a>

### 87 种预设配色总览

按类别查看 Matplotlib 3.11.2 完整配色集合，分类配色保留原色。

![87 种预设配色总览](../../site/media/plot-cmap-presets-960.webp)

[源码](../../examples/plot/cmap-presets.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-cmap-presets.html)

<a id="cmap-scales"></a>

### 共享预设颜色标尺

同一个 cmap 对象用于热图、填充等高线、数值散点和色标。

![共享预设颜色标尺](../../site/media/plot-cmap-scales-960.webp)

[源码](../../examples/plot/cmap-scales.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/plot-cmap-scales.html)

[画廊目录](README.zh-CN.md)
