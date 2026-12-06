# Notebook 与 Matplotlib

查看 Python 生成的图形如何连同素材保存为可独立运行的 Lay 文件。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

<a id="vector"></a>

### Matplotlib 矢量曲线

将 Matplotlib 正弦和余弦曲线保存为 SVG，再在独立的 Lay 页面中添加图注。

![Matplotlib 矢量曲线](../../site/media/gallery-notebook-vector-960.webp)

[源码](../../examples/gallery/notebook/vector.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-notebook-vector.html)

<a id="heatmap"></a>

### Matplotlib 栅格热图

以 240 DPI 保存含 imshow 的图像素材，再用 LayMesh 指定整页的物理尺寸和导出 DPI。

![Matplotlib 栅格热图](../../site/media/gallery-notebook-heatmap-960.webp)

[源码](../../examples/gallery/notebook/heatmap.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-notebook-heatmap.html)

[画廊目录](README.zh-CN.md)
