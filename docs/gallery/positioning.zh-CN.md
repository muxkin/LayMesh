# 定位与图层

以实例锚点建立关系，再用旋转、透明度和调用顺序决定最终画面。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 锚点与依赖

<a id="anchors"></a>

### 九点锚点

同一矩形的九个锚点各放一个圆点，直接展示目标位置。

![九点锚点](../../site/media/gallery-positioning-anchors-960.webp)

[源码](../../examples/gallery/positioning/anchors.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-anchors.html)

<a id="relative"></a>

### 相对定位链

后一个方块以先前实例的锚点为目标，形成可跟随的链。

![相对定位链](../../site/media/gallery-positioning-relative-960.webp)

[源码](../../examples/gallery/positioning/relative.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-relative.html)

<a id="dependent-size"></a>

### 尺寸改变带动定位

第一个实例的宽度在放置时覆盖；后续对象依据新宽度自动定位。

![尺寸改变带动定位](../../site/media/gallery-positioning-dependent-size-960.webp)

[源码](../../examples/gallery/positioning/dependent-size.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-dependent-size.html)

## 实例变换

<a id="rotation"></a>

### 旋转

围绕实例中心旋转矩形，中心标记显示旋转基点。

![旋转](../../site/media/gallery-positioning-rotation-960.webp)

[源码](../../examples/gallery/positioning/rotation.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-rotation.html)

<a id="opacity"></a>

### 透明度

两个矩形重叠，前景的实例透明度只影响本次放置。

![透明度](../../site/media/gallery-positioning-opacity-960.webp)

[源码](../../examples/gallery/positioning/opacity.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-opacity.html)

<a id="drawing-order"></a>

### 绘制顺序

后执行的 add 调用绘在前面，用不透明重叠块显示层次。

![绘制顺序](../../site/media/gallery-positioning-drawing-order-960.webp)

[源码](../../examples/gallery/positioning/drawing-order.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-drawing-order.html)

## 几何定位

<a id="geometry-anchors"></a>

### 框、路径与绘制边界

在圆角矩形、椭圆和粗箭头上分别选择布局框、几何路径及绘制边缘。

![框、路径与绘制边界](../../site/media/gallery-positioning-geometry-anchors-960.webp)

[源码](../../examples/gallery/positioning/geometry-anchors.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-geometry-anchors.html)

<a id="path-locations"></a>

### 曲线路径定位

原始节点与控制点、弧长和参数取点、区间查询与切线法线偏移。

![曲线路径定位](../../site/media/gallery-positioning-path-locations-960.webp)

[源码](../../examples/gallery/positioning/path-locations.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-path-locations.html)

<a id="chart-parts"></a>

### 图表内部部件

反向轴的数值端点、纵向轴线、标题布局框及数据坐标锚点。

![图表内部部件](../../site/media/gallery-positioning-chart-parts-960.webp)

[源码](../../examples/gallery/positioning/chart-parts.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-chart-parts.html)

## 连接与标注

<a id="line-connections"></a>

### 双端点连接

复用线条样式，在放置时连接物理位置、实例锚点和图表数据点，并独立微调端点。

![双端点连接](../../site/media/gallery-positioning-line-connections-960.webp)

[源码](../../examples/gallery/positioning/line-connections.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-positioning-line-connections.html)

[画廊目录](README.zh-CN.md)
