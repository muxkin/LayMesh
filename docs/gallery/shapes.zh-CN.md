# 形状与绘制

从基础图形到路径、填充、虚线、复合边框和轮廓融合。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 基础形状

<a id="rect"></a>

### 圆角矩形

矩形以 radius 设置圆角，并独立设置填充与描边。

![圆角矩形](../../site/media/gallery-shapes-rect-960.webp)

[源码](../../examples/gallery/shapes/rect.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-rect.html)

<a id="ellipse"></a>

### 椭圆

椭圆使用不同的宽和高，展示填充、描边与外接框。

![椭圆](../../site/media/gallery-shapes-ellipse-960.webp)

[源码](../../examples/gallery/shapes/ellipse.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-ellipse.html)

<a id="line-arrow"></a>

### 线与箭头

一条直线和一条带箭头的斜线使用同一坐标体系。

![线与箭头](../../site/media/gallery-shapes-line-arrow-960.webp)

[源码](../../examples/gallery/shapes/line-arrow.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-line-arrow.html)

## 预设图形

<a id="polygon-polyline"></a>

### 多边形与折线

多边形自动闭合；折线只沿所给点绘制。

![多边形与折线](../../site/media/gallery-shapes-polygon-polyline-960.webp)

[源码](../../examples/gallery/shapes/polygon-polyline.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-polygon-polyline.html)

<a id="arc-sector"></a>

### 圆弧与扇形

相同半径下对比开放圆弧与闭合扇形。

![圆弧与扇形](../../site/media/gallery-shapes-arc-sector-960.webp)

[源码](../../examples/gallery/shapes/arc-sector.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-arc-sector.html)

<a id="star-ring"></a>

### 星形与环形

星形由内外半径确定，环形保留透明内孔。

![星形与环形](../../site/media/gallery-shapes-star-ring-960.webp)

[源码](../../examples/gallery/shapes/star-ring.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-star-ring.html)

## 路径与填充

<a id="path-commands"></a>

### 路径命令

直线、二次/三次贝塞尔曲线和椭圆弧连接成单条路径。

![路径命令](../../site/media/gallery-shapes-path-commands-960.webp)

[源码](../../examples/gallery/shapes/path-commands.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-path-commands.html)

<a id="evenodd-hole"></a>

### 偶奇填充孔洞

同一路径中的内外子路径用 evenodd 留出透明孔。

![偶奇填充孔洞](../../site/media/gallery-shapes-evenodd-hole-960.webp)

[源码](../../examples/gallery/shapes/evenodd-hole.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-evenodd-hole.html)

<a id="linear-gradient"></a>

### 线性渐变

用多个色标沿对角线为矩形填充。

![线性渐变](../../site/media/gallery-shapes-linear-gradient-960.webp)

[源码](../../examples/gallery/shapes/linear-gradient.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-linear-gradient.html)

<a id="radial-gradient"></a>

### 径向渐变

用中心和半径控制椭圆内的径向色彩过渡。

![径向渐变](../../site/media/gallery-shapes-radial-gradient-960.webp)

[源码](../../examples/gallery/shapes/radial-gradient.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-radial-gradient.html)

## 描边与组合

<a id="dashes"></a>

### 自定义虚线

两条线分别使用一组及多组绘制/间隔长度。

![自定义虚线](../../site/media/gallery-shapes-dashes-960.webp)

[源码](../../examples/gallery/shapes/dashes.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-dashes.html)

<a id="outlines"></a>

### 可复用边框

同一颜色和线宽生成单线、双线、三线轮廓。

![可复用边框](../../site/media/gallery-shapes-outlines-960.webp)

[源码](../../examples/gallery/shapes/outlines.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-outlines.html)

<a id="fuse"></a>

### 实例轮廓融合

连接矩形和线条的可见轮廓，生成一个新的矢量路径。

![实例轮廓融合](../../site/media/gallery-shapes-fuse-960.webp)

[源码](../../examples/gallery/shapes/fuse.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-fuse.html)

<a id="fuse-angled"></a>

### 斜线接入平面边界

向上和向下倾斜的线条分别接入矩形边界，检查两侧圆角与连接段连续。

![斜线接入平面边界](../../site/media/gallery-shapes-fuse-angled-960.webp)

[源码](../../examples/gallery/shapes/fuse-angled.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-fuse-angled.html)

<a id="fuse-curved"></a>

### 斜线接入曲线边界

斜线分别接入椭圆和自由贝塞尔曲线，检查曲线处的圆角接缝。

![斜线接入曲线边界](../../site/media/gallery-shapes-fuse-curved-960.webp)

[源码](../../examples/gallery/shapes/fuse-curved.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-fuse-curved.html)

<a id="fuse-outline-edge"></a>

### 空心矩形右边接斜线

空心矩形的右边中点接入斜线，保持矩形内孔和圆角接点。

![空心矩形右边接斜线](../../site/media/gallery-shapes-fuse-outline-edge-960.webp)

[源码](../../examples/gallery/shapes/fuse-outline-edge.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-fuse-outline-edge.html)

<a id="fuse-outline-corner"></a>

### 空心矩形右上角接斜线

空心矩形的右上角接入斜线，检查外轮廓与内孔连续。

![空心矩形右上角接斜线](../../site/media/gallery-shapes-fuse-outline-corner-960.webp)

[源码](../../examples/gallery/shapes/fuse-outline-corner.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-fuse-outline-corner.html)

## 线与端点

<a id="line-endpoints"></a>

### 线条端点与独立头部

六种头部、零长度头部、透明接缝和曲线方向。

![线条端点与独立头部](../../site/media/gallery-shapes-line-endpoints-960.webp)

[源码](../../examples/gallery/shapes/line-endpoints.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-line-endpoints.html)

## 填充与颜色

<a id="colors-alpha"></a>

### 颜色空间与透明度

HEX、RGB、HSV、OKLCH 颜色共用透明度与导出规则。

![颜色空间与透明度](../../site/media/gallery-shapes-colors-alpha-960.webp)

[源码](../../examples/gallery/shapes/colors-alpha.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-colors-alpha.html)

## 形状箭头

<a id="arrows"></a>

### 形状箭头模板

直箭头、弧形、折弯、回转、燕尾和自由路径共享一体式轮廓。

![形状箭头模板](../../site/media/gallery-shapes-arrows-960.webp)

[源码](../../examples/gallery/shapes/arrows.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-arrows.html)

<a id="arrow-connections"></a>

### 箭头与锚点连接

使用两端锚点加扫角或有符号半径，端点与中心线可再次查询。

![箭头与锚点连接](../../site/media/gallery-shapes-arrow-connections-960.webp)

[源码](../../examples/gallery/shapes/arrow-connections.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-arrow-connections.html)

<a id="arrow-effects"></a>

### 箭头样式与特效

渐变、白色描边、半透明、阴影和发光应用于完整形状。

![箭头样式与特效](../../site/media/gallery-shapes-arrow-effects-960.webp)

[源码](../../examples/gallery/shapes/arrow-effects.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-shapes-arrow-effects.html)

[画廊目录](README.zh-CN.md)
