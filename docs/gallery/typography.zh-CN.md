# 文字与公式

文字、换行、彩色文字段和两种公式排版形式。

点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 `laymesh render 源文件 -o figure.pdf` 即可导出。

## 文字

<a id="font"></a>

### 字体名称与回退

通过已安装的系统字体或字体文件及有序回退列表排版中英文，保持三个导出后端一致。

![字体名称与回退](../../site/media/gallery-typography-font-960.webp)

[源码](../../examples/gallery/typography/font.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-typography-font.html)

<a id="wrap-align"></a>

### 宽度、换行和对齐

同一段文字以两种实例宽度居中排版，行数随宽度改变。

![宽度、换行和对齐](../../site/media/gallery-typography-wrap-align-960.webp)

[源码](../../examples/gallery/typography/wrap-align.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-typography-wrap-align.html)

<a id="spans"></a>

### 彩色文字段

同一行内的 span 分别覆盖颜色和字号。

![彩色文字段](../../site/media/gallery-typography-spans-960.webp)

[源码](../../examples/gallery/typography/spans.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-typography-spans.html)

## 公式

<a id="inline-formula"></a>

### 行内公式

公式作为 text 中的一段与普通文字共用一行。

![行内公式](../../site/media/gallery-typography-inline-formula-960.webp)

[源码](../../examples/gallery/typography/inline-formula.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-typography-inline-formula.html)

<a id="display-formula"></a>

### 独立公式

独立公式按页面中心锚点放置，PDF 保留原始 LaTeX 源码。

![独立公式](../../site/media/gallery-typography-display-formula-960.webp)

[源码](../../examples/gallery/typography/display-formula.lay) · [在线编辑](https://muxkin.github.io/LayMesh/examples/gallery-typography-display-formula.html)

[画廊目录](README.zh-CN.md)
