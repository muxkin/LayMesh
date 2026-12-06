# 插图与图像

输入格式、复用、裁剪与图片框适配。所有素材由仓库内的合成图生成，不依赖外部下载。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 输入格式

<a id="png"></a>

### PNG 位图

导入 PNG 素材并指定物理宽度；输出页内保留完整图片。

![PNG 位图](../../site/media/gallery-images-png-960.webp)

[源码](../../examples/gallery/images/png.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-png.html)

<a id="jpeg"></a>

### JPEG 位图

用相同布局导入 JPEG，观察有损编码素材进入页面后的实际效果。

![JPEG 位图](../../site/media/gallery-images-jpeg-960.webp)

[源码](../../examples/gallery/images/jpeg.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-jpeg.html)

<a id="svg"></a>

### SVG 矢量素材

导入安全 SVG 子集；图形在 SVG 和 PDF 导出时可继续保持矢量。

![SVG 矢量素材](../../site/media/gallery-images-svg-960.webp)

[源码](../../examples/gallery/images/svg.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-svg.html)

<a id="tiff-gray"></a>

### 8 位灰度 TIFF

演示单页、单通道 8 位 TIFF 输入；源图片由生成脚本确定。

![8 位灰度 TIFF](../../site/media/gallery-images-tiff-gray-960.webp)

[源码](../../examples/gallery/images/tiff-gray.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-tiff-gray.html)

<a id="tiff-rgb"></a>

### 8 位 RGB TIFF

演示单页、三通道 8 位 TIFF 输入。

![8 位 RGB TIFF](../../site/media/gallery-images-tiff-rgb-960.webp)

[源码](../../examples/gallery/images/tiff-rgb.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-tiff-rgb.html)

## 实例与裁剪

<a id="reuse"></a>

### 同一素材重复放置

同一 image 定义放在两个位置并使用不同显示宽度，实例互不影响。

![同一素材重复放置](../../site/media/gallery-images-reuse-960.webp)

[源码](../../examples/gallery/images/reuse.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-reuse.html)

<a id="crop"></a>

### 独立裁剪

右侧实例从源图裁取部分区域，左侧仍显示完整源图。

![独立裁剪](../../site/media/gallery-images-crop-960.webp)

[源码](../../examples/gallery/images/crop.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-crop.html)

## 适配模式

<a id="fit-contain"></a>

### contain 完整显示

图像等比缩放并完整落在框内，框中可能留空。

![contain 完整显示](../../site/media/gallery-images-fit-contain-960.webp)

[源码](../../examples/gallery/images/fit-contain.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-fit-contain.html)

<a id="fit-cover"></a>

### cover 填满并裁切

图像等比填满目标框，超出的部分由框裁掉。

![cover 填满并裁切](../../site/media/gallery-images-fit-cover-960.webp)

[源码](../../examples/gallery/images/fit-cover.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-fit-cover.html)

<a id="fit-stretch"></a>

### stretch 拉伸

图像按框的宽高分别缩放，便于观察非等比变形。

![stretch 拉伸](../../site/media/gallery-images-fit-stretch-960.webp)

[源码](../../examples/gallery/images/fit-stretch.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-images-fit-stretch.html)

[画廊目录](README.zh-CN.md)
