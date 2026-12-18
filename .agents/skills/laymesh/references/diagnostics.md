# Compiler diagnostics

Representative messages from the LayMesh engine. Braces mark values inserted at runtime.

| Code | Example message | What to check |
| --- | --- | --- |
| `E_STATEMENT` | 独立语句只能调用画布/模板构造函数、add 或容器动作方法 | Assign material to a name or place it on a page. |
| `E_ARG` | {name} 不支持参数 {k} | Look up the constructor or method before choosing its arguments. |
| `E_PLOT` | 已经放置的图表不能再修改 | Add layers and the legend before placing the plot. |
| `E_GROUP` | 组合放置后不能修改 | Add all children before placing the group. |
| `E_UNIT` | 需要有限的无单位数值 | Separate numeric data values from physical lengths. |
| `E_ASSET` | 图片像素数超过上限 | Check the image dimensions and source file. |
| `E_NAME` | 未知名称 {root} | Check spelling, declaration order and module scope. |
| `E_CALL` | 未知构造器 {name} | Check the callable name and owning object. |
| `E_DOCUMENT` | .laydoc 入口需要一个 document | Use a document in a .laydoc and add pages with relative sources. |
| `E_ANCHOR` | target 需要锚点 | Pass an anchor from the container or a placed instance. |
| `E_INDEX` | 索引超出范围 | Check zero-based or negative indices against the collection size. |
| `W_TEXT_OVERFLOW` | 文字宽度溢出：指定 {width:.3} mm，实际 {widest:.3} mm，超出 {:.3} mm | Inspect measured overflow. The original content, font size and frame are preserved. |
| `W_PLOT_LAYOUT` | 图例超出绘图区；已保留完整内容 | Make room for the legend or shorten its labels. |
| `W_FONT` | 公式缺少字形 {}，使用矢量方框替代 | Choose a math font that covers the reported code point. |
