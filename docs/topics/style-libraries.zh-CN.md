# 样式与动画库：从导入到组合

## 从这里开始

本章先运行，再查目录和调参。内置库随引擎提供，但默认没有启用任何一套；使用哪一套，就显式导入哪一套。`.lcss` 文件不是必需的，单个 `.lay` 文件也可以组合样式与动画。

## 三套库分别是什么

| 库 | 固定版本 / MIT | 上游项目与官方文档 | 内置导入路径 | 提供什么 |
| --- | --- | --- | --- | --- |
| Bootstrap | 5.3.8 | [项目](https://github.com/twbs/bootstrap) · [文档](https://getbootstrap.com/docs/5.3/) | `@laymesh/bootstrap.css` | 现成外观工具类与组件样式；LayMesh 使用受支持的外观部分 |
| Open Props | 1.7.23 | [项目](https://github.com/argyleink/open-props) · [文档](https://open-props.style/) | `@laymesh/open-props.css` | 配色、渐变、圆角、阴影、字体、缓动及动画变量 |
| Animate.css | 4.1.1 | [项目](https://github.com/animate-css/animate.css) · [文档](https://animate.style/) | `@laymesh/animate.css` | 基础类、97 个效果、速度/延迟/重复工具类和关键帧 |

三套原始 CSS、版本、许可证和 SHA-256 由[资源清单](../../crates/laymesh-core/assets/styles/manifest.json)固定。[许可证文件](../../release/THIRD_PARTY_NOTICES.md)随项目保留。`@laymesh/` 是引擎资源名，不是需要自己创建的磁盘目录。

## 读懂最少的五个名字

| 名称 | 写在哪里 | 用途 |
| --- | --- | --- |
| `stylesheet` | `canvas()` 参数 | 导入一个文件或有序文件列表 |
| `class` | 素材、实例或 `animate()` 参数 | 引用类名；多个类以空格分隔，不带选择器的点号 |
| `style { ... }` | `.lay` 文件 | 内嵌 CSS 声明，避免单独主题文件 |
| `var(--name)` | 样式属性值 | 使用已导入或自定义的变量 |
| `@keyframes` | `style` 或样式文件 | 定义自定义动画；由 `animate()` 执行动作 |

Open Props 提供变量，需要把变量用于属性；Bootstrap 常用工具类可以直接套用；Animate.css 的效果类需与 `animate__animated` 基础类一起使用。

## 先分别运行三个库

[Bootstrap 用法与目录](style-bootstrap.zh-CN.md) · [Open Props 用法与目录](style-open-props.zh-CN.md) · [Animate.css 用法与目录](style-animate-library.zh-CN.md) · [对象效果预设](art-effects.zh-CN.md)

下面分别只有一个库，源码可直接运行。

<!-- example:examples/libraries/bootstrap.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/bootstrap.css",background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),class="bg-primary rounded shadow"),anchor=center,target=page.center)
page.add(text("Bootstrap: classes",class="text-primary"),anchor=top_center,target=card.bottom_center,offset=(0mm,8mm))
```

![bootstrap.lay 渲染结果](../../site/media/libraries-bootstrap-960.webp)

源码 · [bootstrap.lay](../../examples/libraries/bootstrap.lay)

<!-- /example -->

<!-- example:examples/libraries/open-props.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/open-props.css",background="#f6f7fb")
style {
 .card { background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3); }
 .label { color:var(--blue-9);font-size:4mm; }
}
card=page.add(rect(size=(40mm,25mm),class="card"),anchor=center,target=page.center)
page.add(text("Open Props: variables",class="label"),anchor=top_center,target=card.bottom_center,offset=(0mm,8mm))
```

![open-props.lay 渲染结果](../../site/media/libraries-open-props-960.webp)

源码 · [open-props.lay](../../examples/libraries/open-props.lay)

<!-- /example -->

<!-- example:examples/libraries/animate.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/animate.css",background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),fill="#0d6efd",border_radius=2mm),anchor=center,target=page.center)
s=page.step(name="Entrance",start="after-previous",hold=1s)
s.animate(card,class="animate__animated animate__fadeInUp",duration=800ms)
```

![animate.lay 渲染结果](../../site/media/libraries-animate-960.webp)

源码 · [animate.lay](../../examples/libraries/animate.lay)

<!-- /example -->

## Bootstrap 加动画：无需自写 CSS

<!-- example:examples/libraries/bootstrap-animate.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet=["@laymesh/bootstrap.css","@laymesh/animate.css"],background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),class="bg-primary rounded shadow"),anchor=center,target=page.center)
s=page.step(name="Styled entrance",start="after-previous",hold=1s)
s.animate(card,class="animate__animated animate__fadeInUp",duration=800ms)
```

![bootstrap-animate.lay 渲染结果](../../site/media/libraries-bootstrap-animate-960.webp)

源码 · [bootstrap-animate.lay](../../examples/libraries/bootstrap-animate.lay)

<!-- /example -->

外观由 `bg-primary rounded shadow` 提供，动作使用 `animate__animated animate__fadeInUp`。步骤设置 `after-previous`，进入放映后自动开始；省略时默认等待点击。

## Open Props 加动画：少量内嵌样式

<!-- example:examples/libraries/open-props-animate.lay static -->

```lay
page=canvas(size=(100mm,65mm),stylesheet=["@laymesh/open-props.css","@laymesh/animate.css"],background="#f6f7fb")
style { .card { background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3); } }
card=page.add(rect(size=(40mm,25mm),class="card"),anchor=center,target=page.center)
s=page.step(name="Gradient entrance",start="after-previous",hold=1s)
s.animate(card,class="animate__animated animate__fadeInUp",duration=800ms)
```

![open-props-animate.lay 渲染结果](../../site/media/libraries-open-props-animate-960.webp)

源码 · [open-props-animate.lay](../../examples/libraries/open-props-animate.lay)

<!-- /example -->

`--gradient-7`、`--radius-3`、`--shadow-3` 作用于外观，Animate.css 处理入场。这份项目仍只有一个 `.lay` 文件。

## 组合三个库并局部覆盖

<!-- example:examples/libraries/all-three.lay static -->

```lay
page=canvas(size=(140mm,80mm),stylesheet=["@laymesh/bootstrap.css","@laymesh/open-props.css","@laymesh/animate.css"],background="#f6f7fb")
style {
 .ocean {background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3);}
 .shadow.custom {box-shadow-blur:2mm !important;}
 .caption {font-size:3mm;color:var(--blue-9);}
}
records=[("bg-primary rounded shadow custom","Bootstrap + 2mm blur"),("ocean","Open Props gradient")]
items=[]
for appearance,label in records {
 target=page.top_left
 gap=(15mm,25mm)
 if len(items)>0 { target=items[len(items)-1].top_right
 gap=(20mm,0mm) }
 item=page.add(rect(size=(45mm,28mm),class=appearance),target=target,offset=gap)
 items=append(items,item)
 page.add(text(label,class="caption"),target=item.bottom_left,offset=(0mm,5mm))
}
s=page.step(name="Stagger",start="after-previous",hold=1s)
for i,item in enumerate(items) {s.animate(item,class="animate__animated animate__fadeInUp",duration=800ms,delay=i*200ms)}
```

![all-three.lay 渲染结果](../../site/media/libraries-all-three-960.webp)

源码 · [all-three.lay](../../examples/libraries/all-three.lay)

<!-- /example -->

只改 Bootstrap 阴影模糊为 `2mm`，保留其他字段。`!important` 与更具体的选择器对应库的阴影声明。循环保存实例并计算延迟，卡片和标签通过锚点排列。

## 下一步：调参、复用、第三方库

1. [选择器与覆盖](style-cascade.zh-CN.md)：显式 `.lay` 参数优先，CSS 之间再比较重要性、具体程度与顺序。
2. [属性与单位](style-properties.zh-CN.md)、[阴影](style-shadows.zh-CN.md)：先改颜色、圆角、模糊，再学相对单位和计算表达式。
3. [动作参数](animation-keyframes.zh-CN.md#animation-timing)：修改时长、延迟、重复和衔接。
4. [共享主题与第三方 CSS](#style-third-party)：只有跨文件重复时才抽出主题。
5. [综合项目](style-animation-examples.zh-CN.md)：再阅读艺术字与复杂仪表板。

## 版本与兼容范围

完整上游 CSS 可以加载，外观按 LayMesh 支持范围生效。库不会提供 HTML 组件行为，尺寸、定位和数据继续用 `.lay` 与锚点；未知内容集中提示，详见[兼容与排错](style-properties.zh-CN.md#style-compatibility)。

<a id="style-third-party"></a>

## 本地第三方 CSS 与共享主题

[样式与动画库](style-libraries.zh-CN.md)

### 原样保存外部 CSS

第三方库通常是标准 `.css`。直接导入它，不用改名为 `.lcss`。下载到项目目录，并一起保留许可证及相对依赖；当前编译器不从 URL/CDN 自动下载。下面使用原样保存的 [Milligram](https://milligram.io/) 1.4.1 CSS（MIT），[清单](../../examples/libraries/third-party/vendor/manifest.json)记录固定源和 SHA-256。它是此示例的项目依赖，不是新增的内置库。

### 完整项目结构

```text
third-party/
  direct.lay
  main.lay
  theme.css
  palette.css
  assets/pattern.svg
  vendor/milligram.css
  vendor/LICENSE.txt
  vendor/manifest.json
```

[源码和资源目录](../../examples/libraries/third-party/main.lay)在完整源码标签中逐个提供；图片、主题和依赖跟随项目保存。

### 方法一：直接 stylesheet

<!-- example:examples/libraries/third-party/direct.lay static -->

```lay
page=canvas(size=(140mm,80mm),stylesheet=["vendor/milligram.css","palette.css"],background="#f6f7fb")
items=[]
for appearance,label in [("button","Milligram filled"),("button button-outline","Milligram outlined")] {
 target=page.top_left
 gap=(15mm,20mm)
 if len(items)>0 {target=items[len(items)-1].top_right
 gap=(25mm,0mm)}
 item=page.add(rect(size=(40mm,25mm),class=appearance),target=target,offset=gap)
 items=append(items,item)
 page.add(text(label,class="caption"),target=item.bottom_left,offset=(0mm,8mm))
}
```

![direct.lay 渲染结果](../../site/media/libraries-third-party-direct-960.webp)

源码 · [direct.lay](../../examples/libraries/third-party/direct.lay) · 依赖 · [palette.css](../../examples/libraries/third-party/palette.css), [milligram.css](../../examples/libraries/third-party/vendor/milligram.css)

<!-- /example -->

单文件用 `stylesheet="vendor/milligram.css"`；多个文件按列表顺序加载。示例后加载项目 palette，统一标签外观。来源于库的 button 类只提供可实现的外观。

### 方法二：字符串和 url 导入

<!-- example:examples/libraries/third-party/main.lay static -->

```lay
page=canvas(size=(140mm,80mm),stylesheet="theme.css",background="#f6f7fb")
button=page.add(rect(size=(40mm,25mm),class="button"),target=page.top_left,offset=(15mm,20mm))
pattern=page.add(rect(size=(40mm,25mm),class="tile"),target=button.top_right,offset=(25mm,0mm))
for item,label in [(button,"Milligram appearance"),(pattern,"Relative SVG resource")] {
 page.add(text(label,class="caption"),target=item.bottom_left,offset=(0mm,8mm))
}
```

![main.lay 渲染结果](../../site/media/libraries-third-party-main-960.webp)

源码 · [main.lay](../../examples/libraries/third-party/main.lay) · 依赖 · [pattern.svg](../../examples/libraries/third-party/assets/pattern.svg), [palette.css](../../examples/libraries/third-party/palette.css), [theme.css](../../examples/libraries/third-party/theme.css), [milligram.css](../../examples/libraries/third-party/vendor/milligram.css)

<!-- /example -->

`theme.css` 使用 `@import "vendor/milligram.css";` 和 `@import url("palette.css");`。同样写法也可以放进 `.lay` 的 `style` 块。导入路径相对声明导入的文件，背景 SVG 相对声明 `url()` 的样式文件；不是相对终端当前目录。

### 再把主题共享到多页

<!-- example:examples/libraries/shared.laydoc static -->

```laydoc
report=document(name="Shared library theme")
report.add(page(src="shared-page-1.lay",name="First"))
report.add(page(src="shared-page-2.lay",name="Second"))
```

![shared.laydoc 渲染结果](../../site/media/libraries-shared-960.webp)

源码 · [shared.laydoc](../../examples/libraries/shared.laydoc) · 依赖 · [shared-page-1.lay](../../examples/libraries/shared-page-1.lay), [shared-page-2.lay](../../examples/libraries/shared-page-2.lay), [shared-theme.lcss](../../examples/libraries/shared-theme.lcss)

<!-- /example -->

两个 `.lay` 页面共同导入 `shared-theme.lcss`。自己写的共享主题也可以命名为 `.css`；`.lcss` 便于编辑器识别 LayMesh 样式及扩展。只有需要跨文件复用时才引入独立主题。

### 兼容、覆盖与编辑支持

导入完整 CSS 不代表全部网页功能可用。有效颜色、字体、边框、圆角、阴影等继续生效，不支持的选择器、属性和规则集中为 W_CSS；参见[兼容手册](style-properties.zh-CN.md#style-compatibility)。文件缺失和导入循环仍报错。

同重要性及具体程度时后声明覆盖前声明；显式 `.lay` 参数始终优先。库的阴影分项覆盖见[阴影手册](style-shadows.zh-CN.md)。

VS Code 中外部 `.css` 保持原生 CSS 编辑服务。LayMesh 只将它作为依赖索引，在 `.lay` 和 `.lcss` 中提供已导入类、变量、关键帧的补全、悬停和跳转；未保存修改也会更新索引。网页编辑器和 Python 查询使用同一语言服务。
