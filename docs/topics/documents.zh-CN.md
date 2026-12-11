# 多页文档

`.lay` 描述独立页面，`.laydoc` 使用同一种 Lay 语法编排页面。每个页面保留自己的 `canvas`，仍可单独预览和导出。

<a id="document"></a>

<!-- example:examples/document/report.laydoc -->

```laydoc
# Each page remains an ordinary, independently renderable .lay file.
doc = document(name="LayMesh multi-page report")
pages = [
    page(src="./pages/cover.lay", id="cover", name="封面 / Cover"),
    page(src="./pages/results.lay", id="results", name="结果 / Results"),
    page(src="./pages/summary.lay", id="summary", name="总结 / Summary"),
]

# Move entries in the list to reorder the document.
for p in pages {
    doc.add(p)
}
```

![report.laydoc 渲染结果](../../site/media/document-report-960.webp)

源码 · [report.laydoc](../../examples/document/report.laydoc) · 依赖 · [cover.lay](../../examples/document/pages/cover.lay), [results.lay](../../examples/document/pages/results.lay), [summary.lay](../../examples/document/pages/summary.lay)

<!-- /example -->

## 创建多页文档

上例使用 `for p in pages { doc.add(p) }`，依次将页面引用装入文档。

一个编排入口创建一个文档。`name` 默认为 `Untitled`；`doc.pages` 返回按加入顺序排列的页面引用列表。

<a id="page"></a>

## 声明独立页面

```lay fragment
cover = page(src="./pages/cover.lay", id="cover", name="封面", meta={"section": "概览"})
```

`src` 是相对于调用所在文件的本地 `.lay` 路径，包括导入模块或函数所在文件。`id` 是文档内唯一的稳定标识，默认为文件名去掉后缀；`name` 默认为 `id`；可选 `meta` 接受纯数据字典（字符串、数值、布尔、`null`、颜色、列表与嵌套字典），透传给页面内的 `ctx.page.meta`。在 `.laydoc` 内可读取 `cover.id`、`cover.name`、`cover.src`、`cover.meta` 与 `doc.meta`。

页面引用按需加载。各页的变量、单位、布局 DPI 和样式独立；页面内的资源仍相对于原 `.lay` 文件。完整文档编译时，同一源文件且转场配置与实际读取到的 `ctx` 字段相同的重复引用共用编译结果，各引用使用不同的 `id`；当页面读取了 `ctx.page.number` 或 `ctx.page.meta` 时会自动按页分别编译，方便复用同一张模板 `.lay`。

<a id="ctx"></a>

## 自动页码与只读上下文（`ctx`）

每个 `.lay` 页面和导入模块都可以访问只读内置对象 `ctx`（所有字段均确定性可复现，不含时钟、随机数或宿主机绝对路径；若用户自行绑定同名变量 `ctx = ...` 会按普通作用域遮蔽）：

| 属性 | 类型 | 说明 | 独立编译 `.lay` 默认值 |
| --- | --- | --- | --- |
| `ctx.is_main` | `bool` | 词法模块入口判断：入口文件及其函数内为 `true`，被 `import` 导入的模块及其内部函数恒为 `false` | `true`（导入模块为 `false`） |
| `ctx.in_document` | `bool` | 是否作为 `.laydoc` 文档页面编译 | `false` |
| `ctx.page.number` | `number` | 从 1 开始的页码 | `1` |
| `ctx.page.index` | `number` | 从 0 开始的页面索引 | `0` |
| `ctx.page.total` | `number` | 文档总页数 | `1` |
| `ctx.page.progress` | `number` | 归一化进度 `0.0..=1.0`（`total > 1` 时为 `index / (total - 1)`，否则 `1.0`） | `1.0` |
| `ctx.page.is_first` / `ctx.page.is_last` | `bool` | 是否为首页 / 末页 | `true` / `true` |
| `ctx.page.id` / `ctx.page.name` | `string` | `.laydoc` 中 `page(id=..., name=...)` 的值 | `""` / `""` |
| `ctx.page.meta` | `dict` | `.laydoc` 中 `page(meta={...})` 透传的纯数据字典 | `{}` |
| `ctx.doc.name` / `ctx.doc.meta` | `string` / `dict` | `.laydoc` 中 `document(name=..., meta={...})` 的名称与元信息字典 | `""` / `{}` |

在共享组件模块中编写页脚函数时，`ctx.is_main` 遵循词法归属（始终为 `false`），而 `ctx.page.*` / `ctx.doc.*` 遵循调用页面的动态上下文：

```lay fragment
# theme.lay —— 既可被 slide 导入，也可单独打开预览组件
export function footer() {
    author = ctx.doc.meta.get("author", "")
    return text(f"{author}  {ctx.page.number} / {ctx.page.total}", font_size=8pt)
}

if ctx.is_main {
    p = canvas(size=(120mm, 24mm))
    p.add(footer(), target=p.center, anchor=center)
}
```

多页增量编译会按页精确追踪读取过的 `ctx` 字段：追加新页时，未读取 `ctx.page.total` / `is_last` / `progress` 的已有页面直接命中缓存，不会触发整本重编。

<a id="document.add"></a>

## 装配页面

```lay fragment
pages = [cover, page(src="./pages/results.lay", id="results")]
for p in pages {
    doc.add(p)
}
```

执行 `doc.add` 的顺序决定页序。可以使用普通 Lay 函数、条件、循环及 `import` 管理编排。移动列表元素即可调序，增删元素即可增删页。文档至少有一页，最多 10,000 页；重复 `id`、缺失文件、页面编译错误均明确报错。`document()` 可设置默认 `transition`，`page()` 可逐页覆盖；`transition="none"` 明确关闭。配置与示例见[页间转场](page-transitions.zh-CN.md#transition)。

## 导出与预览

```sh
laymesh validate examples/document/report.laydoc
laymesh inspect examples/document/report.laydoc --json
laymesh render examples/document/report.laydoc -o report.pdf
laymesh render examples/document/report.laydoc -o results.png --page 2
laymesh render examples/document/report.laydoc -o page.png --all-pages
```

页码从 1 开始。PDF 默认输出所有页，各页保留自己的物理尺寸和矢量内容。PPTX 默认导出整本文档，要求每页画布尺寸一致，并内嵌可播放媒体。其它格式须指定 `--page N` 或 `--all-pages`；PPTX 也保留编号单页批量输出。

VS Code 打开 `.laydoc` 后可选择页面、打开对应页面源码、导出当前页或整本 PDF。网页使用相同 Rust/WASM 编排接口，按选中页绘制。预览中的选中页使用稳定 `id`，调整页序后继续显示该页；当前页被删除时明确报错。

```python
from laymesh import render_document

result = render_document("examples/document/report.laydoc", output="report.pdf")
result = render_document("examples/document/report.laydoc", output="results.png", page=2)
```

Python 返回包含 `output`、`page` 和 `preview_jpeg` 的 `DocumentResult`。Notebook 可直接显示结果，或运行 `%laymesh report.laydoc --page 2`；预览继续使用 Rust CPU 的 192 DPI、质量 95、4:4:4 JPEG。`preview_page=2` 只选择预览页，保留整本 PDF 导出。

完整示例：[report.laydoc](../../examples/document/report.laydoc)。

PPTX 默认将整个 `.laydoc` 打包为一份文件，要求各页画布尺寸一致。`--page N` 选择单页，`--all-pages` 保留编号单页输出。可播放媒体规则与 Windows 待验收项见[视频与音频](media.zh-CN.md)。
