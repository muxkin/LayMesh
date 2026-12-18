# 公开接口参考

编译器、参数补全和语言服务器悬停共用本页的接口登记表。各函数的示例链接指向可运行程序。

<!-- api-filter -->

<!-- api-directory -->

## 预定义字符串变量

下列名称是无需声明的普通字符串变量。用户绑定优先，对应字符串写法继续合法。场景含义放在参数说明中，而不是变量悬停中。

| 变量 | 类型 | 字符串值 |
| --- | --- | --- |
| `arc` | `string` | `"arc"` |
| `auto` | `string` | `"auto"` |
| `axes` | `string` | `"axes"` |
| `bar` | `string` | `"bar"` |
| `bevel` | `string` | `"bevel"` |
| `both` | `string` | `"both"` |
| `bottom` | `string` | `"bottom"` |
| `bottom_center` | `string` | `"bottom_center"` |
| `bottom_left` | `string` | `"bottom_left"` |
| `bottom_right` | `string` | `"bottom_right"` |
| `boundary` | `string` | `"boundary"` |
| `box` | `string` | `"box"` |
| `butt` | `string` | `"butt"` |
| `cartesian` | `string` | `"cartesian"` |
| `center` | `string` | `"center"` |
| `centered` | `string` | `"centered"` |
| `chord` | `string` | `"chord"` |
| `circle` | `string` | `"circle"` |
| `cm` | `string` | `"cm"` |
| `contain` | `string` | `"contain"` |
| `container` | `string` | `"container"` |
| `content` | `string` | `"content"` |
| `count` | `string` | `"count"` |
| `cover` | `string` | `"cover"` |
| `cross` | `string` | `"cross"` |
| `dash` | `string` | `"dash"` |
| `dash_dot` | `string` | `"dash_dot"` |
| `dashed` | `string` | `"dashed"` |
| `deg` | `string` | `"deg"` |
| `density` | `string` | `"density"` |
| `diamond` | `string` | `"diamond"` |
| `display` | `string` | `"display"` |
| `distributed` | `string` | `"distributed"` |
| `dot` | `string` | `"dot"` |
| `dots` | `string` | `"dots"` |
| `dotted` | `string` | `"dotted"` |
| `double` | `string` | `"double"` |
| `end` | `string` | `"end"` |
| `evenodd` | `string` | `"evenodd"` |
| `greedy` | `string` | `"greedy"` |
| `horizontal` | `string` | `"horizontal"` |
| `in` | `string` | `"in"` |
| `inch` | `string` | `"inch"` |
| `incoming` | `string` | `"incoming"` |
| `inline` | `string` | `"inline"` |
| `inner` | `string` | `"inner"` |
| `inout` | `string` | `"inout"` |
| `italic` | `string` | `"italic"` |
| `justify` | `string` | `"justify"` |
| `left` | `string` | `"left"` |
| `linear` | `string` | `"linear"` |
| `local` | `string` | `"local"` |
| `log` | `string` | `"log"` |
| `long_dash` | `string` | `"long_dash"` |
| `lower` | `string` | `"lower"` |
| `major` | `string` | `"major"` |
| `mathjax_newcm` | `string` | `"mathjax-newcm"` |
| `mathjax_tex` | `string` | `"mathjax-tex"` |
| `mid` | `string` | `"mid"` |
| `middle_left` | `string` | `"middle_left"` |
| `middle_right` | `string` | `"middle_right"` |
| `miter` | `string` | `"miter"` |
| `mm` | `string` | `"mm"` |
| `none` | `string` | `"none"` |
| `nonzero` | `string` | `"nonzero"` |
| `normal` | `string` | `"normal"` |
| `object` | `string` | `"object"` |
| `offset` | `string` | `"offset"` |
| `open` | `string` | `"open"` |
| `optimized` | `string` | `"optimized"` |
| `out` | `string` | `"out"` |
| `outer` | `string` | `"outer"` |
| `outgoing` | `string` | `"outgoing"` |
| `parent` | `string` | `"parent"` |
| `perspective` | `string` | `"perspective"` |
| `plain` | `string` | `"plain"` |
| `plot_bottom_center` | `string` | `"plot_bottom_center"` |
| `plot_bottom_left` | `string` | `"plot_bottom_left"` |
| `plot_bottom_right` | `string` | `"plot_bottom_right"` |
| `plot_center` | `string` | `"plot_center"` |
| `plot_middle_left` | `string` | `"plot_middle_left"` |
| `plot_middle_right` | `string` | `"plot_middle_right"` |
| `plot_top_center` | `string` | `"plot_top_center"` |
| `plot_top_left` | `string` | `"plot_top_left"` |
| `plot_top_right` | `string` | `"plot_top_right"` |
| `polar` | `string` | `"polar"` |
| `post` | `string` | `"post"` |
| `pre` | `string` | `"pre"` |
| `probability` | `string` | `"probability"` |
| `pt` | `string` | `"pt"` |
| `px` | `string` | `"px"` |
| `rad` | `string` | `"rad"` |
| `radar` | `string` | `"radar"` |
| `raster` | `string` | `"raster"` |
| `ratex_katex` | `string` | `"ratex-katex"` |
| `raw` | `string` | `"raw"` |
| `right` | `string` | `"right"` |
| `round` | `string` | `"round"` |
| `scientific` | `string` | `"scientific"` |
| `shortest` | `string` | `"shortest"` |
| `single` | `string` | `"single"` |
| `slash` | `string` | `"slash"` |
| `solid` | `string` | `"solid"` |
| `square` | `string` | `"square"` |
| `start` | `string` | `"start"` |
| `stealth` | `string` | `"stealth"` |
| `stretch` | `string` | `"stretch"` |
| `symlog` | `string` | `"symlog"` |
| `target` | `string` | `"target"` |
| `top` | `string` | `"top"` |
| `top_center` | `string` | `"top_center"` |
| `top_left` | `string` | `"top_left"` |
| `top_right` | `string` | `"top_right"` |
| `triangle` | `string` | `"triangle"` |
| `triangle_down` | `string` | `"triangle_down"` |
| `triple` | `string` | `"triple"` |
| `upper` | `string` | `"upper"` |
| `vector` | `string` | `"vector"` |
| `vertical` | `string` | `"vertical"` |
| `wave` | `string` | `"wave"` |
| `x` | `string` | `"x"` |
| `y` | `string` | `"y"` |

<section class="api-entry" data-search="document 创建 .laydoc 编排文档；通过 doc.add(page) 确定页面顺序。 name transition meta">

<a id="document"></a>

## `document`

<!-- api-page:document -->

创建 .laydoc 编排文档；通过 doc.add(page) 确定页面顺序。

返回：用于通过 doc.add(page) 编排页面顺序的文档句柄。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 文档名称 | "Untitled" |
| `transition` | transition\|string | 进入页面的转场；页面覆盖文档默认值，none 关闭，省略继承 LCSS | — |
| `meta` | dict | 传递给所有页面 ctx.doc.meta 的纯数据元信息字典（字符串、数值、布尔、null、颜色、列表与嵌套字典） | — |

可运行示例 · [document.laydoc](../../examples/manual/document.laydoc)

</section>

<section class="api-entry" data-search="page 引用独立 .lay 页面；页面独立编译，资源路径相对于原页面。 src id name transition meta">

<a id="page"></a>

## `page`

<!-- api-page:page -->

引用独立 .lay 页面；页面独立编译，资源路径相对于原页面。

返回：可传给 document.add(page) 的独立页面引用。

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于调用所在文件的本地 .lay 路径 | — |
| `id` | string | 稳定且唯一的页面标识；默认文件名 | — |
| `name` | string | 显示名称；默认 id | — |
| `transition` | transition\|string | 进入页面的转场；页面覆盖文档默认值，none 关闭，省略继承 LCSS | — |
| `meta` | dict | 传递给该页 ctx.page.meta 的纯数据元信息字典（字符串、数值、布尔、null、颜色、列表与嵌套字典） | — |

可运行示例 · [page.laydoc](../../examples/manual/page.laydoc)

</section>

<section class="api-entry" data-search="transition 配置 GL Transitions 页间转场，纹理路径相对于声明文件。 name duration easing params textures">

<a id="transition"></a>

## `transition`

<!-- api-page:transition -->

配置 GL Transitions 页间转场，纹理路径相对于声明文件。

返回：可复用的页间转场描述，用于 document 或 page 的 transition 参数。

必需：`name`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 效果名称或 none | — |
| `duration` | time | 转场时长，使用 ms 或 s 单位 | 700ms |
| `easing` | string | 缓动函数 | "ease-in-out" |
| `params` | dict | 效果参数，使用 kebab-case 名称 | {} |
| `textures` | dict | 额外纹理相对路径 | {} |

可运行示例 · [transition.laydoc](../../examples/manual/transition.laydoc)

</section>

<section class="api-entry" data-search="document.add 追加页面引用；同一文档中 id 必须唯一。转场通过 document/page 的 transition 参数设置。 page">

<a id="document-add"></a>

## `document.add`

<!-- api-page:document.add -->

追加页面引用；同一文档中 id 必须唯一。转场通过 document/page 的 transition 参数设置。

返回：已追加到文档中的页面引用。

位置参数：`page`.

必需：`page`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `page` | page | 独立页面引用 | — |

可运行示例 · [document-add.laydoc](../../examples/manual/document-add.laydoc)

</section>

<section class="api-entry" data-search="canvas 创建页面并设置页面物理尺寸、背景和默认几何单位。通过 add 放置素材；不带单位的几何长度默认使用 mm，字号和线宽默认使用 pt。 name size unit layout_dpi stylesheet class background font_family math_font math_text_fallback font_size font_weight font_style color line_height">

<a id="canvas"></a>

## `canvas`

<!-- api-page:canvas -->

创建页面并设置页面物理尺寸、背景和默认几何单位。通过 add 放置素材；不带单位的几何长度默认使用 mm，字号和线宽默认使用 pt。

返回：用于接收素材的页面。

必需：`size`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 画布标题或命名坐标轴的唯一名称 | "Untitled" |
| `size` | (length, length) / 画布单位 | 页面 (宽,高)，两个长度必须为正；不支持 auto | — |
| `unit` | "mm" \| "cm" \| "in" \| "inch" \| "pt" \| "px" | 裸几何长度的默认单位；不影响数据或字号<br>`mm`: 毫米<br>`cm`: 厘米<br>`in`: 英寸<br>`inch`: 英寸<br>`pt`: 印刷点，1/72 英寸<br>`px`: 布局像素，按 layout_dpi 换算 | mm |
| `layout_dpi` | number | px 与物理长度的换算率，独立于导出 DPI | 96 |
| `stylesheet` | string \| string[] | .lcss 文件路径或有序路径列表 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex (inherit) |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |

可运行示例 · [canvas.lay](../../examples/manual/canvas.lay)

</section>

<section class="api-entry" data-search="image 从本地文件定义可重复放置的图片素材。尺寸、crop 与 contain/cover/stretch 适配在 add 中确定，路径相对于素材定义文件。 支持 PNG、JPEG、BMP、WebP、GIF、ICO、PNM、TGA、安全 SVG，以及单页无符号 8/16 位灰度/RGB TIFF（可带 Alpha）。GIF 和动态 WebP 取首帧；16 位强度不自动拉伸。 src size class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="image"></a>

## `image`

<!-- api-page:image -->

从本地文件定义可重复放置的图片素材。尺寸、crop 与 contain/cover/stretch 适配在 add 中确定，路径相对于素材定义文件。 支持 PNG、JPEG、BMP、WebP、GIF、ICO、PNM、TGA、安全 SVG，以及单页无符号 8/16 位灰度/RGB TIFF（可带 Alpha）。GIF 和动态 WebP 取首帧；16 位强度不自动拉伸。

返回：material

位置参数：`src`.

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于定义文件的本地资源路径 | — |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [image.lay](../../examples/manual/image.lay)

</section>

<section class="api-entry" data-search="text 创建文字素材，自动识别普通字符串中的行内公式；可设置字体回退、字号、颜色与底框。size 可限定换行宽度，原始字符串关闭自动公式解析。 content spans size class font_family math_font math_text_fallback font_size font_width font_weight font_style color line_height align linebreak background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity text_fill text_stroke_color text_stroke_width path warp extrude effects three_d">

<a id="text"></a>

## `text`

<!-- api-page:text -->

创建文字素材，自动识别普通字符串中的行内公式；可设置字体回退、字号、颜色与底框。size 可限定换行宽度，原始字符串关闭自动公式解析。

返回：可重复放置的文字素材。

位置参数：`content`.

必需：`content / spans`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `content` | string | 文字内容；支持 $…$ 公式，r 字符串禁用自动解析 | — |
| `spans` | (span \| formula)[] | 按顺序排版的 span(...) 与 formula(...) 列表 | — |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex (inherit) |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 10pt |
| `font_width` | number | 字形水平缩放，正比例。80% 等于 0.8，字高和行内公式不变。 | 100% |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `align` | "left" \| "center" \| "right" \| "justify" \| "distributed" | 文字在排版框中的水平对齐方式<br>`left`: 左侧或左对齐，依参数用途<br>`center`: 中心对齐<br>`right`: 右侧或右对齐，依参数用途<br>`justify`: 两端对齐，段尾保留自然间距<br>`distributed`: 分散对齐，在字素间均分剩余宽度，含单行和段尾。用 size=(80mm, auto) 指定行宽。 | left |
| `linebreak` | "greedy" \| "optimized" | 按段落选择断行算法，不改变字号<br>`greedy`: 依次填满每行<br>`optimized`: 按整段最小化行尾空白平方和 | greedy |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `text_fill` | paint | 字形填充 / Glyph paint; defaults to color | — |
| `text_stroke_color` | color | 字形描边颜色 / Glyph stroke color | none |
| `text_stroke_width` | length / pt | 字形描边宽度 / Glyph stroke width | 0 |
| `path` | text_path | 沿路径排字 / Text path configuration | — |
| `warp` | text_warp | 字形变形 / Text warp configuration | — |
| `extrude` | text_extrude | 二维矢量挤出 / Vector extrusion | — |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [text.lay](../../examples/manual/text.lay)

</section>

<section class="api-entry" data-search="md 将 Markdown 标题、段落、列表、强调、代码与公式排成原生文字素材。 content size class font_family math_font math_text_fallback font_size font_width font_weight font_style color line_height align linebreak background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity text_fill text_stroke_color text_stroke_width effects">

<a id="md"></a>

## `md`

<!-- api-page:md -->

将 Markdown 标题、段落、列表、强调、代码与公式排成原生文字素材。

返回：可重复放置的文字素材。

位置参数：`content`.

必需：`content`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `content` | string | Markdown 源字符串，支持 $…$ 和 $$…$$ 数学公式 | — |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex (inherit) |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 10pt |
| `font_width` | number | 字形水平缩放，正比例。80% 等于 0.8，字高和行内公式不变。 | 100% |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `align` | "left" \| "center" \| "right" \| "justify" \| "distributed" | 文字在排版框中的水平对齐方式<br>`left`: 左侧或左对齐，依参数用途<br>`center`: 中心对齐<br>`right`: 右侧或右对齐，依参数用途<br>`justify`: 两端对齐，段尾保留自然间距<br>`distributed`: 分散对齐，在字素间均分剩余宽度，含单行和段尾。用 size=(80mm, auto) 指定行宽。 | left |
| `linebreak` | "greedy" \| "optimized" | 按段落选择断行算法，不改变字号<br>`greedy`: 依次填满每行<br>`optimized`: 按整段最小化行尾空白平方和 | greedy |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `text_fill` | paint | 字形填充 / Glyph paint; defaults to color | — |
| `text_stroke_color` | color | 字形描边颜色 / Glyph stroke color | none |
| `text_stroke_width` | length / pt | 字形描边宽度 / Glyph stroke width | 0 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |

可运行示例 · [md.lay](../../examples/manual/md.lay)

</section>

<section class="api-entry" data-search="span 定义 text(spans=[...]) 内的一段文字及局部字体或颜色覆盖。span 本身不是可以独立放置的素材。 content class font_family math_font math_text_fallback font_size font_width font_weight font_style color text_fill text_stroke_color text_stroke_width">

<a id="span"></a>

## `span`

<!-- api-page:span -->

定义 text(spans=[...]) 内的一段文字及局部字体或颜色覆盖。span 本身不是可以独立放置的素材。

返回：value

位置参数：`content`.

必需：`content`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `content` | string | 文字内容；支持 $…$ 公式，r 字符串禁用自动解析 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex (inherit) |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `font_width` | number | 字形水平缩放，正比例。80% 等于 0.8，字高和行内公式不变。 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `text_fill` | paint | 字形填充 / Glyph paint; defaults to color | — |
| `text_stroke_color` | color | 字形描边颜色 / Glyph stroke color | none |
| `text_stroke_width` | length / pt | 字形描边宽度 / Glyph stroke width | 0 |

可运行示例 · [span.lay](../../examples/manual/span.lay)

</section>

<section class="api-entry" data-search="formula 用不带美元定界符的 LaTeX 创建公式素材，或作为 text 的行内片段。raw 字符串保留反斜杠，style 控制 inline/display 排版。 source class font_size color math_font math_text_fallback style background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects font_family font_weight font_style three_d">

<a id="formula"></a>

## `formula`

<!-- api-page:formula -->

用不带美元定界符的 LaTeX 创建公式素材，或作为 text 的行内片段。raw 字符串保留反斜杠，style 控制 inline/display 排版。

返回：material

位置参数：`source`.

必需：`source`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `source` | string | 公式 LaTeX 源码；不需要美元定界符 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 10pt (inherit in text) |
| `color` | color | 文字颜色或数据系列基础配色 | #000000 |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `style` | "inline" \| "display" | 对象的样式配置；plot 使用 plot_style，公式使用 inline/display<br>`inline`: 行内公式排版<br>`display`: 独立公式排版 | — |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `font_family` | string \| string[] | 公式中的文本字体名称、路径或有序回退列表；数学符号由 math_font 控制。 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 继承 / inherit |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | 继承 / inherit |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [formula.lay](../../examples/manual/formula.lay)

</section>

<section class="api-entry" data-search="rect 创建矩形素材；size 指定物理尺寸，fill 设置内部填充，border_* 设置边框，border_radius 设置圆角。调用 add 后才放置到页面。 size class fill fill_rule background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="rect"></a>

## `rect`

<!-- api-page:rect -->

创建矩形素材；size 指定物理尺寸，fill 设置内部填充，border_* 设置边框，border_radius 设置圆角。调用 add 后才放置到页面。

返回：可重复放置的矩形素材。

必需：`size`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | 0.3mm (if border_color is set) |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [rect.lay](../../examples/manual/rect.lay)

</section>

<section class="api-entry" data-search="ellipse 由 size=(宽,高) 定义椭圆素材。fill 与 border_* 分别控制内部与描边；布局框角点不一定在椭圆上。 size class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="ellipse"></a>

## `ellipse`

<!-- api-page:ellipse -->

由 size=(宽,高) 定义椭圆素材。fill 与 border_* 分别控制内部与描边；布局框角点不一定在椭圆上。

返回：material

必需：`size`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | 0.3mm (if border_color is set) |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [ellipse.lay](../../examples/manual/ellipse.lay)

</section>

<section class="api-entry" data-search="line 创建可复用线条素材，可省略几何并在 add 中指定 start/end；也可用 dx/dy 或 length/angle 定义。放置时必须能确定几何，零长度需要显式 angle，支持独立端帽和头部。 length angle dx dy class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity start_head end_head start_cap end_cap effects three_d">

<a id="line"></a>

## `line`

<!-- api-page:line -->

创建可复用线条素材，可省略几何并在 add 中指定 start/end；也可用 dx/dy 或 length/angle 定义。放置时必须能确定几何，零长度需要显式 angle，支持独立端帽和头部。

返回：material

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `length` | length / 画布单位 | 线段非负长度，与 dx/dy 互斥 | — |
| `angle` | angle / deg | 局部方向；0 朝右，90 朝下；零长度必须显式指定 | 0deg |
| `dx` | length / 画布单位 | 线段水平位移；与 dy 同时指定，与 length/angle 互斥 | — |
| `dy` | length / 画布单位 | 线段竖直位移；与 dx 同时指定，与 length/angle 互斥 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | #000000 |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | 0.3pt |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `start_head` | head | 起始端头部配置，默认无 | — |
| `end_head` | head | 结束端头部配置，默认无 | — |
| `start_cap` | "butt" \| "round" \| "square" | 独立端帽，默认继承 line_cap<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 line_cap |
| `end_cap` | "butt" \| "round" \| "square" | 独立端帽，默认继承 line_cap<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 line_cap |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [line.lay](../../examples/manual/line.lay)

</section>

<section class="api-entry" data-search="group 创建带局部坐标的复用容器。先添加子实例再放置整个组；第一次放置封存内容，重复放置重放内部定位关系。 class font_family font_size font_weight font_style color line_height background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects">

<a id="group"></a>

## `group`

<!-- api-page:group -->

创建带局部坐标的复用容器。先添加子实例再放置整个组；第一次放置封存内容，重复放置重放内部定位关系。

返回：material

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |

可运行示例 · [group.lay](../../examples/manual/group.lay)

</section>

<section class="api-entry" data-search="path 由原始 move_to/line_to/quad_to/cubic_to/arc_to/close 指令定义路径。可含多个子路径；开放子路径支持端帽与头部。 commands class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity start_head end_head start_cap end_cap effects three_d">

<a id="path"></a>

## `path`

<!-- api-page:path -->

由原始 move_to/line_to/quad_to/cubic_to/arc_to/close 指令定义路径。可含多个子路径；开放子路径支持端帽与头部。

返回：material

必需：`commands`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `commands` | path-command[] | 从 move_to 开始的有序路径命令列表 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `start_head` | head | 起始端头部配置，默认无 | — |
| `end_head` | head | 结束端头部配置，默认无 | — |
| `start_cap` | "butt" \| "round" \| "square" | 路径独立端帽，默认继承 border_cap；虚线内部端帽不受此项影响<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 border_cap |
| `end_cap` | "butt" \| "round" \| "square" | 路径独立端帽，默认继承 border_cap；虚线内部端帽不受此项影响<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 border_cap |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [path.lay](../../examples/manual/path.lay)

</section>

<section class="api-entry" data-search="polygon 用至少三个 points 定义自动闭合的多边形。节点顺序决定边界遍历方向，fill_rule 控制自交填充。 points class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="polygon"></a>

## `polygon`

<!-- api-page:polygon -->

用至少三个 points 定义自动闭合的多边形。节点顺序决定边界遍历方向，fill_rule 控制自交填充。

返回：material

必需：`points`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `points` | value | 点列表；star 为整数角数，violin 为 KDE 采样点数 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [polygon.lay](../../examples/manual/polygon.lay)

</section>

<section class="api-entry" data-search="polyline 用至少两个 points 定义开放折线。line_* 控制描边，start_head/end_head 在逻辑端点定位，转角由 line_join 决定。 points class fill fill_rule line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity start_head end_head start_cap end_cap effects three_d">

<a id="polyline"></a>

## `polyline`

<!-- api-page:polyline -->

用至少两个 points 定义开放折线。line_* 控制描边，start_head/end_head 在逻辑端点定位，转角由 line_join 决定。

返回：material

必需：`points`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `points` | value | 点列表；star 为整数角数，violin 为 KDE 采样点数 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `start_head` | head | 起始端头部配置，默认无 | — |
| `end_head` | head | 结束端头部配置，默认无 | — |
| `start_cap` | "butt" \| "round" \| "square" | 独立端帽，默认继承 line_cap<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 line_cap |
| `end_cap` | "butt" \| "round" \| "square" | 独立端帽，默认继承 line_cap<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 line_cap |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [polyline.lay](../../examples/manual/polyline.lay)

</section>

<section class="api-entry" data-search="arc 定义 radius、start、end 指定的开放圆弧。页面角度 0 朝右、90 朝下；可设置端帽和头部，不自动封闭成扇形。 radius start end class fill fill_rule line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity start_head end_head start_cap end_cap effects three_d">

<a id="arc"></a>

## `arc`

<!-- api-page:arc -->

定义 radius、start、end 指定的开放圆弧。页面角度 0 朝右、90 朝下；可设置端帽和头部，不自动封闭成扇形。

返回：material

必需：`radius`, `start`, `end`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `radius` | length / 画布单位 | 几何半径；radial_gradient 中为归一化标量 | — |
| `start` | value | 圆弧起始角；线性渐变中为归一化起点 | — |
| `end` | value | 圆弧终止角；线性渐变中为归一化终点 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `start_head` | head | 起始端头部配置，默认无 | — |
| `end_head` | head | 结束端头部配置，默认无 | — |
| `start_cap` | "butt" \| "round" \| "square" | 独立端帽，默认继承 line_cap<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 line_cap |
| `end_cap` | "butt" \| "round" \| "square" | 独立端帽，默认继承 line_cap<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | 继承 line_cap |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arc.lay](../../examples/manual/arc.lay)

</section>

<section class="api-entry" data-search="sector 由半径和起止角定义闭合扇形。填充包括圆心与圆弧之间的区域，描边使用 border_*。 radius start end class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="sector"></a>

## `sector`

<!-- api-page:sector -->

由半径和起止角定义闭合扇形。填充包括圆心与圆弧之间的区域，描边使用 border_*。

返回：material

必需：`radius`, `start`, `end`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `radius` | length / 画布单位 | 几何半径；radial_gradient 中为归一化标量 | — |
| `start` | value | 圆弧起始角；线性渐变中为归一化起点 | — |
| `end` | value | 圆弧终止角；线性渐变中为归一化终点 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [sector.lay](../../examples/manual/sector.lay)

</section>

<section class="api-entry" data-search="star 由尖数、外半径和内半径定义闭合星形。inner_radius 小于 outer_radius，rotation 决定初始方向。 points outer_radius inner_radius rotation class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="star"></a>

## `star`

<!-- api-page:star -->

由尖数、外半径和内半径定义闭合星形。inner_radius 小于 outer_radius，rotation 决定初始方向。

返回：material

必需：`points`, `outer_radius`, `inner_radius`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `points` | value | 点列表；star 为整数角数，violin 为 KDE 采样点数 | — |
| `outer_radius` | length / 画布单位 | 外轮廓的几何半径 | — |
| `inner_radius` | length / 画布单位 | 内轮廓几何半径；极坐标中为物理内孔半径 | 0 |
| `rotation` | value | 围绕实例中心旋转的角度 | 0deg |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [star.lay](../../examples/manual/star.lay)

</section>

<section class="api-entry" data-search="ring 定义带透明内孔的圆环。inner_radius 小于 outer_radius，孔不以背景色遮盖，可透出底下的绘制。 outer_radius inner_radius class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="ring"></a>

## `ring`

<!-- api-page:ring -->

定义带透明内孔的圆环。inner_radius 小于 outer_radius，孔不以背景色遮盖，可透出底下的绘制。

返回：material

必需：`outer_radius`, `inner_radius`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `outer_radius` | length / 画布单位 | 外轮廓的几何半径 | — |
| `inner_radius` | length / 画布单位 | 内轮廓几何半径；极坐标中为物理内孔半径 | 0 |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [ring.lay](../../examples/manual/ring.lay)

</section>

<section class="api-entry" data-search="box 建立矩形区域配置，供 plot_area 或 crop 使用。box 自身不绘制；单位由使用场景决定，crop 为 0–1 归一化坐标。 offset size">

<a id="box"></a>

## `box`

<!-- api-page:box -->

建立矩形区域配置，供 plot_area 或 crop 使用。box 自身不绘制；单位由使用场景决定，crop 为 0–1 归一化坐标。

返回：box

必需：`size`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `offset` | (length, length) / 画布单位 | 相对目标的 (横向, 纵向) 偏移 | (0, 0) |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |

可运行示例 · [box.lay](../../examples/manual/box.lay)

</section>

<section class="api-entry" data-search="instance.data 在已放置图表中选择原始数据坐标点。轴变换、断轴、实例变换及组重放都重新解析此引用；点必须处于有效可见数据域。 x y x_axis y_axis theta r category value">

<a id="instance-data"></a>

## `instance.data`

<!-- api-page:instance.data -->

在已放置图表中选择原始数据坐标点。轴变换、断轴、实例变换及组重放都重新解析此引用；点必须处于有效可见数据域。

返回：anchor

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `category` | value | 雷达图类别名称 | — |
| `value` | value | 待处理的标量、字符串或列表元素 | — |

可运行示例 · [instance-data.lay](../../examples/manual/instance-data.lay)

</section>

<section class="api-entry" data-search="instance.axis 按名称选择图表轴的数值起端、物理中点或数值终端。保留旧变换语义；新几何查询可通过 axes[name].spine.path 选轴线。 name anchor">

<a id="instance-axis"></a>

## `instance.axis`

<!-- api-page:instance.axis -->

按名称选择图表轴的数值起端、物理中点或数值终端。保留旧变换语义；新几何查询可通过 axes[name].spine.path 选轴线。

返回：anchor

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 画布标题或命名坐标轴的唯一名称 | — |
| `anchor` | "start" \| "center" \| "end" | 当前实例用于对齐的锚点<br>`start`: 轴线遍历起端<br>`center`: 轴线中点<br>`end`: 轴线遍历末端 | top_left |

可运行示例 · [instance-axis.lay](../../examples/manual/instance-axis.lay)

</section>

<section class="api-entry" data-search="add 将素材放置到画布或组合中；使用 anchor/target 单点定位，或为 line 与形状箭头指定 start/end 双端点连接。offset 平移整个实例，同一素材可重复放置并独立覆盖样式。 size fit crop anchor target offset rotation opacity class font_family font_size font_weight font_style color line_height background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity offset_space start end start_offset end_offset start_offset_space end_offset_space effects shaft_width heads head_size start_head_size end_head_size three_d">

<a id="add"></a>

## `add`

<!-- api-page:add -->

将素材放置到画布或组合中；使用 anchor/target 单点定位，或为 line 与形状箭头指定 start/end 双端点连接。offset 平移整个实例，同一素材可重复放置并独立覆盖样式。

返回：已放置实例；可读取测量尺寸并引用其锚点继续定位。

位置参数：`material`.

必需：`material`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `fit` | "contain" \| "cover" \| "stretch" | contain 完整显示，cover 填满裁剪，stretch 拉伸<br>`contain`: 保持比例完整显示，容器可能留空<br>`cover`: 保持比例填满，超出容器的部分裁剪<br>`stretch`: 独立缩放宽高以填满目标尺寸 | contain |
| `crop` | box (normalized 0–1) | 原图中的归一化裁剪区域；各坐标为 0–1 | — |
| `anchor` | "top_left" \| "top_center" \| "top_right" \| "middle_left" \| "center" \| "middle_right" \| "bottom_left" \| "bottom_center" \| "bottom_right" \| "start" \| "end" \| "plot_top_left" \| "plot_top_center" \| "plot_top_right" \| "plot_middle_left" \| "plot_center" \| "plot_middle_right" \| "plot_bottom_left" \| "plot_bottom_center" \| "plot_bottom_right" \| self selector | 自身布局框九点名称、线段 start/end、图表 plot_*，或 self 几何选择器；target 必须来自同一容器中已放置实例<br>`top_left`: 左上角，对应布局框<br>`top_center`: 上边中点，对应布局框<br>`top_right`: 右上角，对应布局框<br>`middle_left`: 左边中点，对应布局框<br>`center`: 中心，对应布局框<br>`middle_right`: 右边中点，对应布局框<br>`bottom_left`: 左下角，对应布局框<br>`bottom_center`: 下边中点，对应布局框<br>`bottom_right`: 右下角，对应布局框<br>`start`: 旧端点锚点：只适用于具有端点的素材；保留旧变换语义<br>`end`: 旧端点锚点：只适用于具有端点的素材；保留旧变换语义<br>`plot_top_left`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_top_center`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_top_right`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_middle_left`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_center`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_middle_right`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_bottom_left`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_bottom_center`: 图表绘图区九点锚点；只适用于图表素材，随实例变换<br>`plot_bottom_right`: 图表绘图区九点锚点；只适用于图表素材，随实例变换 | top_left |
| `target` | anchor | 同一容器中已放置实例的锚点；候选集合须显式索引 | parent.top_left |
| `offset` | (length, length) / 画布单位 | 相对目标的 (横向, 纵向) 偏移；双端点连接时同时平移两端 | (0, 0) |
| `rotation` | angle | 围绕实例中心旋转，可使用路径锚点的 tangent_angle | 0deg |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `offset_space` | "container" \| "target" | offset 的方向：容器坐标，或目标路径的切线与左法线；双端点连接时只接受 container，两端方向分别用 start_offset_space/end_offset_space<br>`container`: 偏移沿当前容器的横纵方向<br>`target`: 偏移沿目标切线与左法线方向 | container |
| `start` | anchor \| (length, length) | line/arrow 双端点连接的坐标或锚点 | — |
| `end` | anchor \| (length, length) | line/arrow 双端点连接的坐标或锚点 | — |
| `start_offset` | (length, length) / 画布单位 | 连接起点的独立物理偏移，随后叠加整体 offset | (0, 0) |
| `end_offset` | (length, length) / 画布单位 | 连接终点的独立物理偏移，随后叠加整体 offset | (0, 0) |
| `start_offset_space` | "container" \| "target" | 起点偏移的方向；target 需要路径锚点及明确切线方向<br>`container`: 沿当前容器的横纵方向<br>`target`: 沿对应路径锚点的切线与左法线 | container |
| `end_offset_space` | "container" \| "target" | 终点偏移的方向；target 需要路径锚点及明确切线方向<br>`container`: 沿当前容器的横纵方向<br>`target`: 沿对应路径锚点的切线与左法线 | container |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [add.lay](../../examples/manual/add.lay)

</section>

<section class="api-entry" data-search="fuse 融合同容器中两个已放置矢量实例的可见轮廓，原实例退出绘制与引用。间隔连接需要正 bridge_width；images/text/groups 不支持。 points bridge_width junction radius fill fill_rule opacity border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="fuse"></a>

## `fuse`

<!-- api-page:fuse -->

融合同容器中两个已放置矢量实例的可见轮廓，原实例退出绘制与引用。间隔连接需要正 bridge_width；images/text/groups 不支持。

返回：instance

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `points` | value | 点列表；star 为整数角数，violin 为 KDE 采样点数 | — |
| `bridge_width` | length / 画布单位 | 连接桥的物理宽度 | — |
| `junction` | "miter" \| "bevel" \| "round" | 融合连接方式 miter/bevel/round<br>`miter`: 尖角连接<br>`bevel`: 斜角连接<br>`round`: 圆角连接 | miter |
| `radius` | length / 画布单位 | 几何半径；radial_gradient 中为归一化标量 | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `fill_rule` | "nonzero" \| "evenodd" | 自交和孔洞的填充规则 nonzero/evenodd<br>`nonzero`: 非零环绕数填充<br>`evenodd`: 奇偶交点填充 | nonzero |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |

可运行示例 · [fuse.lay](../../examples/manual/fuse.lay)

</section>

<section class="api-entry" data-search="linear_gradient 创建线性渐变填充，stops 的位置在 0–1；start/end 为素材布局框中的归一化坐标。颜色 alpha 与 stop 透明度相乘。 start end stops">

<a id="linear_gradient"></a>

## `linear_gradient`

<!-- api-page:linear_gradient -->

创建线性渐变填充，stops 的位置在 0–1；start/end 为素材布局框中的归一化坐标。颜色 alpha 与 stop 透明度相乘。

返回：paint

必需：`stops`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `start` | value / scalar | 圆弧起始角；线性渐变中为归一化起点 | — |
| `end` | value / scalar | 圆弧终止角；线性渐变中为归一化终点 | — |
| `stops` | (number, color, number?)[] / scalar | 至少两个递增色标：(位置 0–1, 颜色[, 透明度]) | — |

可运行示例 · [linear_gradient.lay](../../examples/manual/linear_gradient.lay)

</section>

<section class="api-entry" data-search="radial_gradient 创建径向渐变填充，center 和 radius 相对于布局框。可复用同一填充在不同大小的形状中，最终绘制由实例尺寸决定。 center radius stops">

<a id="radial_gradient"></a>

## `radial_gradient`

<!-- api-page:radial_gradient -->

创建径向渐变填充，center 和 radius 相对于布局框。可复用同一填充在不同大小的形状中，最终绘制由实例尺寸决定。

返回：paint

必需：`stops`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `center` | value / scalar | 渐变中心坐标或颜色归一化的数据中心 | — |
| `radius` | value / scalar | 几何半径；radial_gradient 中为归一化标量 | — |
| `stops` | (number, color, number?)[] / scalar | 至少两个递增色标：(位置 0–1, 颜色[, 透明度]) | — |

可运行示例 · [radial_gradient.lay](../../examples/manual/radial_gradient.lay)

</section>

<section class="api-entry" data-search="conic_gradient 创建圆锥渐变填充 stops center angle">

<a id="conic_gradient"></a>

## `conic_gradient`

<!-- api-page:conic_gradient -->

创建圆锥渐变填充

返回：paint

位置参数：`stops`.

必需：`stops`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `stops` | (number, color, number?)[] / scalar | 至少两个递增色标，位置 0–1 对应一整圈 | — |
| `center` | value / scalar | 归一化中心，可在布局框外 | [0.5, 0.5] |
| `angle` | angle / deg | 从正上方顺时针计算起始角度 | 0 |

可运行示例 · [conic_gradient.lay](../../examples/manual/conic_gradient.lay)

</section>

<section class="api-entry" data-search="gradient 使用完整 CSS 渐变语法创建填充，支持重复渐变和颜色插值 css">

<a id="gradient"></a>

## `gradient`

<!-- api-page:gradient -->

使用完整 CSS 渐变语法创建填充，支持重复渐变和颜色插值

返回：paint

必需：`css`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `css` | string | 单个 CSS 渐变函数 | — |

可运行示例 · [gradient.lay](../../examples/manual/gradient.lay)

</section>

<section class="api-entry" data-search="hatch 创建 slash/cross/dots 重复图案填充。spacing 和 line_width 为物理尺寸，图案限制在素材填充区域内。 pattern color background spacing line_width angle">

<a id="hatch"></a>

## `hatch`

<!-- api-page:hatch -->

创建 slash/cross/dots 重复图案填充。spacing 和 line_width 为物理尺寸，图案限制在素材填充区域内。

返回：paint

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `pattern` | "slash" \| "cross" \| "dots" | 重复纹理类型 slash/cross/dots<br>`slash`: 斜线填充图案<br>`cross`: 交叉斜线填充图案<br>`dots`: 圆点填充图案 | slash |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `spacing` | length / 画布单位 | 纹理间距的物理长度 | 2mm |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `angle` | angle | 纹理旋转角度 | 0deg |

可运行示例 · [hatch.lay](../../examples/manual/hatch.lay)

</section>

<section class="api-entry" data-search="image_fill 将本地图片作为形状内部填充，fit 决定适配方式。与 image 素材不同，填充受形状轮廓限制，可用于圆角矩形。 src fit">

<a id="image_fill"></a>

## `image_fill`

<!-- api-page:image_fill -->

将本地图片作为形状内部填充，fit 决定适配方式。与 image 素材不同，填充受形状轮廓限制，可用于圆角矩形。

返回：paint

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于定义文件的本地资源路径 | — |
| `fit` | "contain" \| "cover" \| "stretch" | contain 完整显示，cover 填满裁剪，stretch 拉伸<br>`contain`: 保持比例完整显示，容器可能留空<br>`cover`: 保持比例填满，超出容器的部分裁剪<br>`stretch`: 独立缩放宽高以填满目标尺寸 | contain |

可运行示例 · [image_fill.lay](../../examples/manual/image_fill.lay)

</section>

<section class="api-entry" data-search="table 读取 CSV 或列式 JSON 表格，列名须非空且唯一，列长相同；d[&quot;列名&quot;] 选择一列，null 或空 CSV 单元格保留缺失。 src">

<a id="table"></a>

## `table`

<!-- api-page:table -->

读取 CSV 或列式 JSON 表格，列名须非空且唯一，列长相同；d["列名"] 选择一列，null 或空 CSV 单元格保留缺失。

返回：table

位置参数：`src`.

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于定义文件的本地资源路径 | — |

可运行示例 · [table.lay](../../examples/manual/table.lay)

</section>

<section class="api-entry" data-search="array 从 JSON 读取非空数值向量或矩阵。矩阵须为矩形，null 表示缺失；内联数组直接使用列表而非 array(values=...)。 src">

<a id="array"></a>

## `array`

<!-- api-page:array -->

从 JSON 读取非空数值向量或矩阵。矩阵须为矩形，null 表示缺失；内联数组直接使用列表而非 array(values=...)。

返回：number[] | number[][]

位置参数：`src`.

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于定义文件的本地资源路径 | — |

可运行示例 · [array.lay](../../examples/manual/array.lay)

</section>

<section class="api-entry" data-search="plot 创建固定物理尺寸的原生图表，用图层方法添加数据。x、y 设置坐标轴，plot_area 固定绘图区；通过 add 将整个图表放入页面。 size x y style margins plot_area frame projection theta r angle_unit theta_zero theta_direction r_label_angle inner_radius categories category_labels ranges radar_frame class font_family math_font math_text_fallback font_size font_weight font_style color line_height background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects">

<a id="plot"></a>

## `plot`

<!-- api-page:plot -->

创建固定物理尺寸的原生图表，用图层方法添加数据。x、y 设置坐标轴，plot_area 固定绘图区；通过 add 将整个图表放入页面。

返回：可添加数据图层并放入页面的图表。

必需：`size`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `style` | plot_style | plot_style(...) 配置对象；仅提供未被显式参数覆盖的默认值 | — |
| `margins` | (length, length, length, length) / 画布单位 | 绘图区四侧留白 (左,上,右,下)；与 plot_area 互斥 | — |
| `plot_area` | box / 画布单位 | 固定绘图区 box(offset=(左,上), size=(宽,高)) | — |
| `frame` | "axes" \| "box" \| "none" \| boolean | 图表外框 axes/box/none；图例为布尔开关<br>`axes`: 仅绘制启用的坐标轴线<br>`box`: 绘制完整矩形图框<br>`none`: 不绘制此项 | axes |
| `projection` | "cartesian" \| "polar" \| "radar" | 直角坐标、极坐标或雷达投影<br>`cartesian`: 笛卡尔横纵坐标<br>`polar`: 角度与半径坐标<br>`radar`: 按类别角度排列的雷达坐标 | cartesian |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `angle_unit` | "deg" \| "rad" | 极坐标数据角度单位<br>`deg`: 角度使用度<br>`rad`: 角度使用弧度 | deg |
| `theta_zero` | "east" \| "north" \| "west" \| "south" | 零角方向 east/north/west/south<br>`east`: 右侧<br>`north`: 上方<br>`west`: 左侧<br>`south`: 下方 | east |
| `theta_direction` | "ccw" \| "cw" | 角度递增方向 ccw/cw<br>`ccw`: 逆时针<br>`cw`: 顺时针 | ccw |
| `r_label_angle` | value | 径向刻度标签所在角度 | — |
| `inner_radius` | length / 画布单位 | 内轮廓几何半径；极坐标中为物理内孔半径 | 0 |
| `categories` | string[] | 雷达图有序类别名称 | — |
| `category_labels` | (string \| text \| formula)[] | 雷达类别显示标签，支持公式 | — |
| `ranges` | (number, number)[] | 雷达图每个类别的独立数据范围 | — |
| `radar_frame` | "polygon" \| "circle" | 雷达框形状 polygon/circle<br>`polygon`: 多边形边框<br>`circle`: 圆形边框 | polygon |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex (inherit) |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |

可运行示例 · [plot.lay](../../examples/manual/plot.lay)

</section>

<section class="api-entry" data-search="axis 配置数据范围、linear/log/symlog 映射、刻度、标签和断轴。数据范围采用原始数值，文字与线宽采用物理单位。 font_family font_size font_weight font_style color line_height notation format exponent exponent_offset label label_offset scale range ticks minor_ticks tick_direction tick_length minor_tick_length tick_labels tick_rotation tick_offset tick_font_size tick_color grid reverse constant breaks break_gap segment_lengths spine class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity tick_text break_mark_size">

<a id="axis"></a>

## `axis`

<!-- api-page:axis -->

配置数据范围、linear/log/symlog 映射、刻度、标签和断轴。数据范围采用原始数值，文字与线宽采用物理单位。

返回：axis

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `notation` | "plain" \| "scientific" \| "offset" | 数字显示 plain/scientific/offset，不改变数据坐标<br>`plain`: 直接显示刻度数字<br>`scientific`: 使用科学计数法显示刻度<br>`offset`: 使用公共偏移量显示刻度 | plain |
| `format` | value | D3 数字格式，例如 .2f 或 .2e | — |
| `exponent` | value | offset 记数法的十进制指数；整数 | — |
| `exponent_offset` | length / 画布单位 | 倍率公式相对默认位置的物理偏移 | (0,0) |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `label_offset` | length / 画布单位 | 轴或色标标题相对默认位置的物理偏移 | (0,0) |
| `scale` | "linear" \| "log" \| "symlog" | 坐标变换 linear/log/symlog，或共享色标对象<br>`linear`: 线性映射<br>`log`: 对数映射；数值必须为正<br>`symlog`: 零附近线性、远离零时对数的映射 | linear |
| `range` | (number, number) | 坐标轴的显式数据范围 (最小, 最大) | — |
| `ticks` | number[] | 递增且无重复的主刻度数据值 | — |
| `minor_ticks` | number[] \| auto | 次刻度数据值，或 auto 自动生成 | — |
| `tick_direction` | "in" \| "out" \| "inout" | 刻度指向内、外或两侧<br>`in`: 刻度向绘图区内侧<br>`out`: 刻度向绘图区外侧<br>`inout`: 刻度同时向内向外 | out |
| `tick_length` | length / 画布单位 | 主刻度线的物理长度 | 1.2mm |
| `minor_tick_length` | length / 画布单位 | 次刻度线的物理长度 | 0.6mm |
| `tick_labels` | boolean | 是否显示刻度标签 | true |
| `tick_rotation` | value | 刻度文字的旋转角 | 0deg |
| `tick_offset` | length / 画布单位 | 刻度文字相对刻度的物理偏移 | (0,0) |
| `tick_font_size` | length / pt | 刻度字号；裸值为 pt | 继承字号 / inherit font_size |
| `tick_color` | color | 刻度线与文字的颜色 | — |
| `grid` | "none" \| "major" \| "both" | 显示主刻度网格、所有网格或关闭<br>`none`: 不绘制网格<br>`major`: 仅主要刻度网格<br>`both`: 主次刻度网格 | none |
| `reverse` | boolean | 反转坐标轴的映射方向 | false |
| `constant` | value | symlog 线性区域的正阈值 | 1 |
| `breaks` | value | 轴数据范围内须排除的有序区间 | — |
| `break_gap` | length / 画布单位 | 断口的物理长度；标量或每断口一个值 | 2mm |
| `segment_lengths` | value | 各可见段的固定物理长度 | — |
| `spine` | boolean | 是否显示轴线 | true |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `tick_text` | (string \| text \| formula)[] | 与 ticks 等长的文字或公式标签列表 | — |
| `break_mark_size` | value | 断轴斜线记号的物理长度 | — |

可运行示例 · [axis.lay](../../examples/manual/axis.lay)

</section>

<section class="api-entry" data-search="plot_style 定义可共享的图表、图层与装饰默认样式。显式调用参数优先于此配置；它不是 inline/display 字符串选项。 font_family math_font math_text_fallback font_size font_weight font_style color line_height tick_font_size label_font_size line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity colors grid_color grid_line_width grid_line_dash">

<a id="plot_style"></a>

## `plot_style`

<!-- api-page:plot_style -->

定义可共享的图表、图层与装饰默认样式。显式调用参数优先于此配置；它不是 inline/display 字符串选项。

返回：plot_style

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `font_family` | string \| string[] | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 | system sans-serif |
| `math_font` | string | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 | ratex-katex (inherit) |
| `math_text_fallback` | boolean | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 | true (inherit) |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 8pt |
| `font_weight` | integer | 字体字重，100–900 | 400 |
| `font_style` | "normal" \| "italic" | 正体或斜体<br>`normal`: 正常字形<br>`italic`: 斜体字形 | normal |
| `color` | color | 文字颜色或数据系列基础配色 | #222222 |
| `line_height` | length / pt | 文字行高；裸值为 pt | 1.2 × font_size |
| `tick_font_size` | length / pt | 刻度字号；裸值为 pt | 继承字号 / inherit font_size |
| `label_font_size` | length / pt | 轴标题字号；裸值为 pt | 继承字号 / inherit font_size |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | 0.6pt |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `colors` | color[] | 非空循环配色列表，可用 palette(...) 生成 | — |
| `grid_color` | color | 网格线颜色 | #dddddd |
| `grid_line_width` | length / pt | 网格线宽；裸值为 pt | 0.3pt |
| `grid_line_dash` | value | 网格线虚线长度列表；裸值为 pt | [] |

可运行示例 · [plot_style.lay](../../examples/manual/plot_style.lay)

</section>

<section class="api-entry" data-search="color_scale 定义数值到颜色的共享映射。连续 norm 需要明确范围，boundary 使用分段边界；各图层和独立色标引用同一配置。 norm vmin vmax center cmap constant boundaries under over">

<a id="color_scale"></a>

## `color_scale`

<!-- api-page:color_scale -->

定义数值到颜色的共享映射。连续 norm 需要明确范围，boundary 使用分段边界；各图层和独立色标引用同一配置。

返回：color_scale

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `norm` | "linear" \| "log" \| "symlog" \| "centered" \| "boundary" | 颜色归一化 linear/log/symlog/centered/boundary<br>`linear`: 线性映射<br>`log`: 对数映射；数值必须为正<br>`symlog`: 零附近线性、远离零时对数的映射<br>`centered`: 以 center 为分界的连续颜色归一化<br>`boundary`: 按 boundaries 分段的离散颜色归一化 | linear |
| `vmin` | value | 颜色映射最小数据值 | — |
| `vmax` | value | 颜色映射最大数据值 | — |
| `center` | value | 渐变中心坐标或颜色归一化的数据中心 | — |
| `cmap` | string \| color[] \| cmap | 预设名称、颜色列表或 cmap(...) 配色对象 | viridis |
| `constant` | value | symlog 线性区域的正阈值 | 1 |
| `boundaries` | value | boundary 颜色映射的递增区间边界 | — |
| `under` | value | 低于色标下限的数据颜色 | — |
| `over` | value | 高于色标上限的数据颜色 | — |

可运行示例 · [color_scale.lay](../../examples/manual/color_scale.lay)

</section>

<section class="api-entry" data-search="legend 由已有图层列表创建可独立放置的图例素材。label 决定文字，样例来自图层样式；用 add 在页面或组中定位。 layers style position columns font_size background frame title sample_width gap padding sample_gap class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="legend"></a>

## `legend`

<!-- api-page:legend -->

由已有图层列表创建可独立放置的图例素材。label 决定文字，样例来自图层样式；用 add 在页面或组中定位。

返回：material

必需：`layers`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `layers` | plot-layer[] | 需要共享图例的已创建图层列表 | — |
| `style` | plot_style | plot_style(...) 默认样式对象；显式参数优先 | — |
| `position` | "top_left" \| "top_center" \| "top_right" \| "middle_left" \| "center" \| "middle_right" \| "bottom_left" \| "bottom_center" \| "bottom_right" \| (length,length) | 图例位置、统计组数据位置或色标位置；由所属对象决定<br>`top_left`: 左上角，对应布局框<br>`top_center`: 上边中点，对应布局框<br>`top_right`: 右上角，对应布局框<br>`middle_left`: 左边中点，对应布局框<br>`center`: 中心对齐<br>`middle_right`: 右边中点，对应布局框<br>`bottom_left`: 左下角，对应布局框<br>`bottom_center`: 下边中点，对应布局框<br>`bottom_right`: 右下角，对应布局框 | top_right |
| `columns` | integer | 图例列数，正整数，按行排列 | 1 |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | #ffffff |
| `frame` | enum \| boolean | 图表外框 axes/box/none；图例为布尔开关 | false |
| `title` | string \| text \| formula | 图例标题，支持文字或公式 | — |
| `sample_width` | length / 画布单位 | 图例符号的物理宽度 | 6mm |
| `gap` | length / 画布单位 | 图例条目间距或色标与绘图区的物理间隔 | — |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 1.2mm |
| `sample_gap` | length / 画布单位 | 图例符号和文字的物理间隔 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |

可运行示例 · [legend.lay](../../examples/manual/legend.lay)

</section>

<section class="api-entry" data-search="colorbar 由 color_scale 创建独立色标素材。length/thickness 是物理尺寸，刻度数值与配色映射一致；用 add 定位。 scale style notation format exponent exponent_offset label label_offset position orientation length thickness gap ticks class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="colorbar"></a>

## `colorbar`

<!-- api-page:colorbar -->

由 color_scale 创建独立色标素材。length/thickness 是物理尺寸，刻度数值与配色映射一致；用 add 定位。

返回：material

必需：`scale`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `scale` | "linear" \| "log" \| "symlog" | 坐标变换 linear/log/symlog，或共享色标对象<br>`linear`: 线性映射<br>`log`: 对数映射；数值必须为正<br>`symlog`: 零附近线性、远离零时对数的映射 | — |
| `style` | plot_style | plot_style(...) 默认样式对象；显式参数优先 | — |
| `notation` | "plain" \| "scientific" \| "offset" | 数字显示 plain/scientific/offset，不改变数据坐标<br>`plain`: 直接显示刻度数字<br>`scientific`: 使用科学计数法显示刻度<br>`offset`: 使用公共偏移量显示刻度 | plain |
| `format` | value | D3 数字格式，例如 .2f 或 .2e | — |
| `exponent` | value | offset 记数法的十进制指数；整数 | — |
| `exponent_offset` | length / 画布单位 | 倍率公式相对默认位置的物理偏移 | (0,0) |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `label_offset` | length / 画布单位 | 轴或色标标题相对默认位置的物理偏移 | (0,0) |
| `position` | "left" \| "right" \| "top" \| "bottom" \| (length,length) | 图例位置、统计组数据位置或色标位置；由所属对象决定<br>`left`: 左侧或左对齐，依参数用途<br>`right`: 右侧或右对齐，依参数用途<br>`top`: 上侧<br>`bottom`: 下侧 | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal 方向<br>`vertical`: 纵向<br>`horizontal`: 横向 | vertical |
| `length` | length / 画布单位 | 色条的物理长度 | — |
| `thickness` | length / 画布单位 | 色条的物理厚度 | 3mm |
| `gap` | length / 画布单位 | 图例条目间距或色标与绘图区的物理间隔 | — |
| `ticks` | number[] | 递增且无重复的主刻度数据值 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |

可运行示例 · [colorbar.lay](../../examples/manual/colorbar.lay)

</section>

<section class="api-entry" data-search="plot.add_axis 给尚未放置图表添加唯一命名的轴。side 决定方向与位置，图层用 x_axis/y_axis 选择此轴；同侧间距需显式 offset。 name side offset axis">

<a id="plot-add_axis"></a>

## `plot.add_axis`

<!-- api-page:plot.add_axis -->

给尚未放置图表添加唯一命名的轴。side 决定方向与位置，图层用 x_axis/y_axis 选择此轴；同侧间距需显式 offset。

返回：axis

必需：`name`, `side`, `axis`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 画布标题或命名坐标轴的唯一名称 | — |
| `side` | "left" \| "right" \| "top" \| "bottom" | 命名轴放置于 left/right/top/bottom<br>`left`: 左侧或左对齐，依参数用途<br>`right`: 右侧或右对齐，依参数用途<br>`top`: 上侧<br>`bottom`: 下侧 | — |
| `offset` | (length, length) / 画布单位 | 相对目标的 (横向, 纵向) 偏移 | (0, 0) |
| `axis` | value | axis(...) 坐标轴配置 | — |

可运行示例 · [plot-add_axis.lay](../../examples/manual/plot-add_axis.lay)

</section>

<section class="api-entry" data-search="plot.line 向图表添加折线图层，依次连接数据点；可同时显示标记。使用 x_axis、y_axis 选择命名坐标轴；极坐标使用 theta、r，雷达图使用 values。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity marker marker_size marker_fill marker_border_color marker_border_width fill closed interpolation wrap zero_baseline theta r values theta_edges r_edges thetaerr rerr">

<a id="plot-line"></a>

## `plot.line`

<!-- api-page:plot.line -->

向图表添加折线图层，依次连接数据点；可同时显示标记。使用 x_axis、y_axis 选择命名坐标轴；极坐标使用 theta、r，雷达图使用 values。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | 散点或折线标记形状<br>`none`: 无标记<br>`circle`: 圆形标记<br>`square`: 方形标记<br>`triangle`: 上三角标记<br>`triangle_down`: 下三角标记<br>`diamond`: 菱形标记 | circle |
| `marker_size` | length / 画布单位 | 包含边框的标记外框物理尺寸 | — |
| `marker_fill` | value | 标记内部颜色或 none | — |
| `marker_border_color` | color | 标记边框颜色或 none | none |
| `marker_border_width` | length / pt | 标记边框宽度；裸值为 pt | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `zero_baseline` | value | 对数轴上基线位于可见范围边缘 | — |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |

可运行示例 · [plot-line.lay](../../examples/manual/plot-line.lay)

</section>

<section class="api-entry" data-search="plot.scatter 向图表添加散点图层；可设置标记形状、物理尺寸及边框，或使用 c 与 color_scale 按数值映射颜色。 x y x_axis y_axis color opacity label class marker marker_size marker_fill marker_border_color marker_border_width c color_scale theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-scatter"></a>

## `plot.scatter`

<!-- api-page:plot.scatter -->

向图表添加散点图层；可设置标记形状、物理尺寸及边框，或使用 c 与 color_scale 按数值映射颜色。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | 散点或折线标记形状<br>`none`: 无标记<br>`circle`: 圆形标记<br>`square`: 方形标记<br>`triangle`: 上三角标记<br>`triangle_down`: 下三角标记<br>`diamond`: 菱形标记 | circle |
| `marker_size` | length / 画布单位 | 包含边框的标记外框物理尺寸 | — |
| `marker_fill` | value | 标记内部颜色或 none | — |
| `marker_border_color` | color | 标记边框颜色或 none | none |
| `marker_border_width` | length / pt | 标记边框宽度；裸值为 pt | — |
| `c` | value | 散点颜色的数值数据 | — |
| `color_scale` | color | 共享 color_scale(...) 对象 | — |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-scatter.lay](../../examples/manual/plot-scatter.lay)

</section>

<section class="api-entry" data-search="plot.errorbar 向图表添加误差棒。xerr、yerr 支持对称误差或分别提供上下界误差；cap_size 设置端帽的物理长度。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity marker marker_size marker_fill marker_border_color marker_border_width yerr xerr cap_size theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-errorbar"></a>

## `plot.errorbar`

<!-- api-page:plot.errorbar -->

向图表添加误差棒。xerr、yerr 支持对称误差或分别提供上下界误差；cap_size 设置端帽的物理长度。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | 散点或折线标记形状<br>`none`: 无标记<br>`circle`: 圆形标记<br>`square`: 方形标记<br>`triangle`: 上三角标记<br>`triangle_down`: 下三角标记<br>`diamond`: 菱形标记 | circle |
| `marker_size` | length / 画布单位 | 包含边框的标记外框物理尺寸 | — |
| `marker_fill` | value | 标记内部颜色或 none | — |
| `marker_border_color` | color | 标记边框颜色或 none | none |
| `marker_border_width` | length / pt | 标记边框宽度；裸值为 pt | — |
| `yerr` | number \| number[] \| (number[], number[]) | 纵向误差；标量、对称数组或上下误差 | — |
| `xerr` | number \| number[] \| (number[], number[]) | 横向误差；标量、对称数组或左右误差 | — |
| `cap_size` | length / 画布单位 | 误差棒端帽的物理长度 | — |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-errorbar.lay](../../examples/manual/plot-errorbar.lay)

</section>

<section class="api-entry" data-search="plot.band 填充带图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity lower upper fill hatch hatch_spacing hatch_width theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-band"></a>

## `plot.band`

<!-- api-page:plot.band -->

填充带图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `lower` | value | 填充带下边界数据 | — |
| `upper` | value | 填充带上边界数据 | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `hatch` | value | 旧图层纹理 slash/cross；新绘制可用 fill=hatch(...) | — |
| `hatch_spacing` | value | 图层纹理线间距 | 1.5mm |
| `hatch_width` | length / pt | 图层纹理线宽；裸值为 pt | — |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-band.lay](../../examples/manual/plot-band.lay)

</section>

<section class="api-entry" data-search="plot.hline 水平参考线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-hline"></a>

## `plot.hline`

<!-- api-page:plot.hline -->

水平参考线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-hline.lay](../../examples/manual/plot-hline.lay)

</section>

<section class="api-entry" data-search="plot.vline 垂直参考线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-vline"></a>

## `plot.vline`

<!-- api-page:plot.vline -->

垂直参考线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-vline.lay](../../examples/manual/plot-vline.lay)

</section>

<section class="api-entry" data-search="plot.bar 柱图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity data_width angle_width fill hatch hatch_spacing hatch_width positions values orientation baseline theta r width_unit theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-bar"></a>

## `plot.bar`

<!-- api-page:plot.bar -->

柱图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `data_width` | number / data | 数据坐标中的宽度，不使用物理默认单位 | — |
| `angle_width` | number / angle | 极坐标柱的角宽，遵循 angle_unit | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `hatch` | value | 旧图层纹理 slash/cross；新绘制可用 fill=hatch(...) | — |
| `hatch_spacing` | value | 图层纹理线间距 | 1.5mm |
| `hatch_width` | length / pt | 图层纹理线宽；裸值为 pt | — |
| `positions` | number[] | 柱子中心位置的数据坐标 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal 方向<br>`vertical`: 纵向<br>`horizontal`: 横向 | vertical |
| `baseline` | value | 面积或柱图基线的数据坐标 | 0 |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `width_unit` | value | 极坐标柱宽使用 deg 或 rad | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-bar.lay](../../examples/manual/plot-bar.lay)

</section>

<section class="api-entry" data-search="plot.step 阶梯图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity where fill theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-step"></a>

## `plot.step`

<!-- api-page:plot.step -->

阶梯图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `where` | "pre" \| "mid" \| "post" | 阶梯跳变位置 pre/mid/post<br>`pre`: 在左侧延伸阶梯<br>`mid`: 在区间中间跳变<br>`post`: 在右侧延伸阶梯 | post |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-step.lay](../../examples/manual/plot-step.lay)

</section>

<section class="api-entry" data-search="plot.area 面积图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity baseline fill hatch hatch_spacing hatch_width theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-area"></a>

## `plot.area`

<!-- api-page:plot.area -->

面积图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `baseline` | value | 面积或柱图基线的数据坐标 | 0 |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `hatch` | value | 旧图层纹理 slash/cross；新绘制可用 fill=hatch(...) | — |
| `hatch_spacing` | value | 图层纹理线间距 | 1.5mm |
| `hatch_width` | length / pt | 图层纹理线宽；裸值为 pt | — |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-area.lay](../../examples/manual/plot-area.lay)

</section>

<section class="api-entry" data-search="plot.hist 直方图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity values bins weights orientation fill hatch hatch_spacing hatch_width stat theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-hist"></a>

## `plot.hist`

<!-- api-page:plot.hist -->

直方图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `bins` | integer \| number[] | 直方图正整数箱数或严格递增边界 | — |
| `weights` | value | 每个观测值的非负权重 | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal 方向<br>`vertical`: 纵向<br>`horizontal`: 横向 | vertical |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `hatch` | value | 旧图层纹理 slash/cross；新绘制可用 fill=hatch(...) | — |
| `hatch_spacing` | value | 图层纹理线间距 | 1.5mm |
| `hatch_width` | length / pt | 图层纹理线宽；裸值为 pt | — |
| `stat` | "count" \| "probability" \| "density" | 直方图 count/probability/density 统计量<br>`count`: 每箱的样本数量<br>`probability`: 每箱的概率，所有箱之和为 1<br>`density`: 按箱宽归一化的概率密度 | count |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-hist.lay](../../examples/manual/plot-hist.lay)

</section>

<section class="api-entry" data-search="plot.boxplot 箱线图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity values position data_width outlier_size fill orientation whisker outliers median_color median_line_width whisker_color whisker_line_width outlier_marker outlier_fill outlier_border_color outlier_border_width theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-boxplot"></a>

## `plot.boxplot`

<!-- api-page:plot.boxplot -->

箱线图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `position` | value | 图例位置、统计组数据位置或色标位置；由所属对象决定 | — |
| `data_width` | number / data | 数据坐标中的宽度，不使用物理默认单位 | — |
| `outlier_size` | length / 画布单位 | 离群点物理大小 | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal 方向<br>`vertical`: 纵向<br>`horizontal`: 横向 | vertical |
| `whisker` | value | 箱线图须长的四分位距倍数 | 1.5 |
| `outliers` | boolean | 是否显示箱线图离群点 | true |
| `median_color` | color | 中位数线颜色 | — |
| `median_line_width` | length / pt | 中位数线宽，裸值 pt | — |
| `whisker_color` | color | 箱须颜色 | — |
| `whisker_line_width` | length / pt | 箱须线宽，裸值 pt | — |
| `outlier_marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | 离群点标记形状<br>`none`: 无标记<br>`circle`: 圆形标记<br>`square`: 方形标记<br>`triangle`: 上三角标记<br>`triangle_down`: 下三角标记<br>`diamond`: 菱形标记 | — |
| `outlier_fill` | value | 离群点内部颜色 | — |
| `outlier_border_color` | color | 离群点边框颜色 | — |
| `outlier_border_width` | length / pt | 离群点边框宽度，裸值 pt | — |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-boxplot.lay](../../examples/manual/plot-boxplot.lay)

</section>

<section class="api-entry" data-search="plot.violin 小提琴图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity values position data_width bandwidth points fill orientation theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-violin"></a>

## `plot.violin`

<!-- api-page:plot.violin -->

小提琴图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `position` | value | 图例位置、统计组数据位置或色标位置；由所属对象决定 | — |
| `data_width` | number / data | 数据坐标中的宽度，不使用物理默认单位 | — |
| `bandwidth` | value | 核密度估计的正带宽 | — |
| `points` | value | 点列表；star 为整数角数，violin 为 KDE 采样点数 | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal 方向<br>`vertical`: 纵向<br>`horizontal`: 横向 | vertical |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-violin.lay](../../examples/manual/plot-violin.lay)

</section>

<section class="api-entry" data-search="plot.ecdf 经验累积分布图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity values complementary theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-ecdf"></a>

## `plot.ecdf`

<!-- api-page:plot.ecdf -->

经验累积分布图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `complementary` | value | 绘制 1−ECDF | false |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-ecdf.lay](../../examples/manual/plot-ecdf.lay)

</section>

<section class="api-entry" data-search="plot.heatmap 热图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class z x_edges y_edges cmap vmin vmax color_scale extent origin mode theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-heatmap"></a>

## `plot.heatmap`

<!-- api-page:plot.heatmap -->

热图图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `z` | number[][] | 矩形二维网格；行对应 y，列对应 x | — |
| `x_edges` | value | 热图列的递增数据边界，长度为列数加一 | — |
| `y_edges` | value | 热图行的递增数据边界，长度为行数加一 | — |
| `cmap` | string \| color[] \| cmap | 预设名称、颜色列表或 cmap(...) 配色对象 | viridis |
| `vmin` | value | 颜色映射最小数据值 | — |
| `vmax` | value | 颜色映射最大数据值 | — |
| `color_scale` | color | 共享 color_scale(...) 对象 | — |
| `extent` | value | 数据网格的 (xmin,xmax,ymin,ymax) | — |
| `origin` | "lower" \| "upper" | 热图第一行位于下方或上方<br>`lower`: 第一行在下方<br>`upper`: 第一行在上方 | lower |
| `mode` | "raster" \| "vector" | 热图输出为栅格单元或矢量单元<br>`raster`: 以栅格方式生成热图单元<br>`vector`: 以矢量方式生成热图单元 | raster |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-heatmap.lay](../../examples/manual/plot-heatmap.lay)

</section>

<section class="api-entry" data-search="plot.contour 等高线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity z levels color_scale cmap vmin vmax extent periodic theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-contour"></a>

## `plot.contour`

<!-- api-page:plot.contour -->

等高线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `line_color` | color | 开放线条颜色；默认采用数据系列颜色或主题颜色 | — |
| `line_width` | length / pt | 开放线条宽度；裸值为 pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 线型；double/triple 保留透明间隔<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `line_dash` | length[] / pt | 交替的实线段和间隔长度列表；裸值为 pt | — |
| `line_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | 开放端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `line_join` | "miter" \| "round" \| "bevel" | 线段交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `line_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `line_opacity` | value | 线条独立透明度 0–1 | 1 |
| `z` | number[][] | 矩形二维网格；行对应 y，列对应 x | — |
| `levels` | value | 递增的等高线数据值 | — |
| `color_scale` | color | 共享 color_scale(...) 对象 | — |
| `cmap` | string \| color[] \| cmap | 预设名称、颜色列表或 cmap(...) 配色对象 | viridis |
| `vmin` | value | 颜色映射最小数据值 | — |
| `vmax` | value | 颜色映射最大数据值 | — |
| `extent` | value | 数据网格的 (xmin,xmax,ymin,ymax) | — |
| `periodic` | value | 规则极坐标场是否周期闭合 | false |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-contour.lay](../../examples/manual/plot-contour.lay)

</section>

<section class="api-entry" data-search="plot.contourf 填充等高线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。 x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity z levels color_scale cmap vmin vmax fill extent periodic theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-contourf"></a>

## `plot.contourf`

<!-- api-page:plot.contourf -->

填充等高线图层：向当前图表添加数据，通过物理样式参数控制外观，并使用命名轴参数选择数据映射。

返回：图层句柄，可用于共享图例。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | axis \| number[] | 直角坐标横轴配置或图层横坐标数据 | — |
| `y` | axis \| number[] | 直角坐标纵轴配置或图层纵坐标数据 | — |
| `x_axis` | value | 绑定的横轴名称 | x |
| `y_axis` | value | 绑定的纵轴名称 | y |
| `color` | color | 文字颜色或数据系列基础配色 | — |
| `opacity` | number \| number[] | 对象透明度，0–1；与父级透明度相乘 | 1 |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `z` | number[][] | 矩形二维网格；行对应 y，列对应 x | — |
| `levels` | value | 递增的等高线数据值 | — |
| `color_scale` | color | 共享 color_scale(...) 对象 | — |
| `cmap` | string \| color[] \| cmap | 预设名称、颜色列表或 cmap(...) 配色对象 | viridis |
| `vmin` | value | 颜色映射最小数据值 | — |
| `vmax` | value | 颜色映射最大数据值 | — |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | none |
| `extent` | value | 数据网格的 (xmin,xmax,ymin,ymax) | — |
| `periodic` | value | 规则极坐标场是否周期闭合 | false |
| `theta` | axis \| number[] | 极坐标角轴配置或图层角坐标数据 | — |
| `r` | axis \| number[] | 极坐标径向轴配置或半径数据 | — |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |
| `theta_edges` | value | 极坐标单元角边界 | — |
| `r_edges` | value | 极坐标单元径向边界 | — |
| `thetaerr` | value | 角方向误差 | — |
| `rerr` | value | 径向误差 | — |
| `wrap` | "shortest" \| "raw" | 角度跨越边界时按 shortest 或 raw 连接<br>`shortest`: 选择相邻角度之间的最短跨周期路线<br>`raw`: 保留原始角度差，可跨越多个周期 | shortest |
| `interpolation` | "polar" \| "chord" | 极坐标线段沿 polar 插值或 chord 直连<br>`polar`: 在极坐标数据中插值，再投影到页面<br>`chord`: 在页面中用直线弦连接投影点 | polar |
| `closed` | boolean | 连接首尾形成闭合曲线 | false |

可运行示例 · [plot-contourf.lay](../../examples/manual/plot-contourf.lay)

</section>

<section class="api-entry" data-search="range 生成不包含 stop 的有限整数列表；一个参数为 stop，两个为 start/stop，三个增加 step。step 非零，最多 10,000 项。 start stop step">

<a id="range"></a>

## `range`

<!-- api-page:range -->

生成不包含 stop 的有限整数列表；一个参数为 stop，两个为 start/stop，三个增加 step。step 非零，最多 10,000 项。

返回：integer[]

位置参数：`start`, `stop`, `step`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `start` | integer | 起值；单参数调用视作 stop，默认起值 0 | — |
| `stop` | integer | 不包含的终值 | — |
| `step` | integer | 步长，非零；默认 1 | 1 |

可运行示例 · [range.lay](../../examples/manual/range.lay)

</section>

<section class="api-entry" data-search="len 返回列表、字典、几何集合的项数或字符串长度。 value">

<a id="len"></a>

## `len`

<!-- api-page:len -->

返回列表、字典、几何集合的项数或字符串长度。

返回：integer

位置参数：`value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `value` | value | 待处理的标量、字符串或列表元素 | — |

可运行示例 · [len.lay](../../examples/manual/len.lay)

</section>

<section class="api-entry" data-search="append 返回加入一个新项的列表副本，不原地修改输入列表。需要累积结果时将返回值重新赋给变量。 list value">

<a id="append"></a>

## `append`

<!-- api-page:append -->

返回加入一个新项的列表副本，不原地修改输入列表。需要累积结果时将返回值重新赋给变量。

返回：list

位置参数：`list`, `value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `list` | value | 输入列表 | — |
| `value` | value | 待处理的标量、字符串或列表元素 | — |

可运行示例 · [append.lay](../../examples/manual/append.lay)

</section>

<section class="api-entry" data-search="is_dict 判断值是否为字典。 value">

<a id="is_dict"></a>

## `is_dict`

<!-- api-page:is_dict -->

判断值是否为字典。

返回：布尔值

位置参数：`value`.

必需：`value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `value` | value | 待判断的值 | — |

可运行示例 · [is_dict.lay](../../examples/manual/is_dict.lay)

</section>

<section class="api-entry" data-search="computed_style 在当前画布下计算组件的 LCSS 样式并返回字典。支持点号读取和 get 默认值。 class parent kind">

<a id="computed_style"></a>

## `computed_style`

<!-- api-page:computed_style -->

在当前画布下计算组件的 LCSS 样式并返回字典。支持点号读取和 get 默认值。

返回：样式字典

位置参数：`class`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `class` | string | 空格分隔的类名 | "" |
| `parent` | value | 父级类名字符串或从外到内的类名字符串列表 | null |
| `kind` | string | 选择器中的元素类型 | "group" |

可运行示例 · [computed_style.lay](../../examples/manual/computed_style.lay)

</section>

<section class="api-entry" data-search="fail 主动报告参数错误并停止求值，供自定义函数检查输入。 message">

<a id="fail"></a>

## `fail`

<!-- api-page:fail -->

主动报告参数错误并停止求值，供自定义函数检查输入。

返回：不返回，产生 E_ARG

位置参数：`message`.

必需：`message`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `message` | string | 错误消息 | — |

可运行示例 · [fail.lay](../../examples/manual/fail.lay)

</section>

<section class="api-entry" data-search="str 将支持的数值、布尔值或字符串转换为文字，长度包含单位。可拼接为标签，不执行任意格式表达式。 value">

<a id="str"></a>

## `str`

<!-- api-page:str -->

将支持的数值、布尔值或字符串转换为文字，长度包含单位。可拼接为标签，不执行任意格式表达式。

返回：string

位置参数：`value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `value` | value | 待处理的标量、字符串或列表元素 | — |

可运行示例 · [str.lay](../../examples/manual/str.lay)

</section>

<section class="api-entry" data-search="abs 返回绝对值并保留数值的单位类型。适用于标量或物理长度，不接受素材与列表。 value">

<a id="abs"></a>

## `abs`

<!-- api-page:abs -->

返回绝对值并保留数值的单位类型。适用于标量或物理长度，不接受素材与列表。

返回：number | length

位置参数：`value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `value` | value | 待处理的标量、字符串或列表元素 | — |

可运行示例 · [abs.lay](../../examples/manual/abs.lay)

</section>

<section class="api-entry" data-search="min 返回一个或多个兼容单位数值中的最小值。所有参与值须使用兼容类型，返回值保留单位。 values">

<a id="min"></a>

## `min`

<!-- api-page:min -->

返回一个或多个兼容单位数值中的最小值。所有参与值须使用兼容类型，返回值保留单位。

返回：number | length

位置参数：`values`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |

可运行示例 · [min.lay](../../examples/manual/min.lay)

</section>

<section class="api-entry" data-search="max 返回一个或多个兼容单位数值中的最大值。所有参与值须使用兼容类型，返回值保留单位。 values">

<a id="max"></a>

## `max`

<!-- api-page:max -->

返回一个或多个兼容单位数值中的最大值。所有参与值须使用兼容类型，返回值保留单位。

返回：number | length

位置参数：`values`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `values` | number[] | 统计计算的观测值或柱高数据 | — |

可运行示例 · [max.lay](../../examples/manual/max.lay)

</section>

<section class="api-entry" data-search="move_to 创建路径指令，在 x/y 开始一条新子路径，不绘制连接到上一子路径的线。只能放入 path(commands=...)。 x y">

<a id="move_to"></a>

## `move_to`

<!-- api-page:move_to -->

创建路径指令，在 x/y 开始一条新子路径，不绘制连接到上一子路径的线。只能放入 path(commands=...)。

返回：path-command

位置参数：`x`, `y`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | length / 画布单位 | 终点水平坐标；采用当前几何单位 | — |
| `y` | length / 画布单位 | 终点竖直坐标；采用当前几何单位 | — |

可运行示例 · [move_to.lay](../../examples/manual/move_to.lay)

</section>

<section class="api-entry" data-search="line_to 创建从当前节点到 x/y 的直线段指令。路径必须先有 move_to，节点与原始段身份保留。 x y">

<a id="line_to"></a>

## `line_to`

<!-- api-page:line_to -->

创建从当前节点到 x/y 的直线段指令。路径必须先有 move_to，节点与原始段身份保留。

返回：path-command

位置参数：`x`, `y`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `x` | length / 画布单位 | 终点水平坐标；采用当前几何单位 | — |
| `y` | length / 画布单位 | 终点竖直坐标；采用当前几何单位 | — |

可运行示例 · [line_to.lay](../../examples/manual/line_to.lay)

</section>

<section class="api-entry" data-search="quad_to 创建二次贝塞尔段，cx/cy 是控制点，x/y 是终点。控制点通常不在实际曲线上，t 与弧长比例不同。 cx cy x y">

<a id="quad_to"></a>

## `quad_to`

<!-- api-page:quad_to -->

创建二次贝塞尔段，cx/cy 是控制点，x/y 是终点。控制点通常不在实际曲线上，t 与弧长比例不同。

返回：path-command

位置参数：`cx`, `cy`, `x`, `y`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `cx` | length / 画布单位 | 原始控制点 cx；采用当前几何单位 | — |
| `cy` | length / 画布单位 | 原始控制点 cy；采用当前几何单位 | — |
| `x` | length / 画布单位 | 终点水平坐标；采用当前几何单位 | — |
| `y` | length / 画布单位 | 终点竖直坐标；采用当前几何单位 | — |

可运行示例 · [quad_to.lay](../../examples/manual/quad_to.lay)

</section>

<section class="api-entry" data-search="cubic_to 创建三次贝塞尔段，两个控制点与终点按位置参数给出。查询 controls 时保留原始控制点，不按渲染细分改变索引。 c1x c1y c2x c2y x y">

<a id="cubic_to"></a>

## `cubic_to`

<!-- api-page:cubic_to -->

创建三次贝塞尔段，两个控制点与终点按位置参数给出。查询 controls 时保留原始控制点，不按渲染细分改变索引。

返回：path-command

位置参数：`c1x`, `c1y`, `c2x`, `c2y`, `x`, `y`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `c1x` | length / 画布单位 | 原始控制点 c1x；采用当前几何单位 | — |
| `c1y` | length / 画布单位 | 原始控制点 c1y；采用当前几何单位 | — |
| `c2x` | length / 画布单位 | 原始控制点 c2x；采用当前几何单位 | — |
| `c2y` | length / 画布单位 | 原始控制点 c2y；采用当前几何单位 | — |
| `x` | length / 画布单位 | 终点水平坐标；采用当前几何单位 | — |
| `y` | length / 画布单位 | 终点竖直坐标；采用当前几何单位 | — |

可运行示例 · [cubic_to.lay](../../examples/manual/cubic_to.lay)

</section>

<section class="api-entry" data-search="arc_to 创建椭圆弧路径段，参数包含半径、旋转、large_arc/sweep 布尔标志和终点。一个指令保持一条原始逻辑曲线段。 rx ry rotation large_arc sweep x y">

<a id="arc_to"></a>

## `arc_to`

<!-- api-page:arc_to -->

创建椭圆弧路径段，参数包含半径、旋转、large_arc/sweep 布尔标志和终点。一个指令保持一条原始逻辑曲线段。

返回：path-command

位置参数：`rx`, `ry`, `rotation`, `large_arc`, `sweep`, `x`, `y`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `rx` | length / 画布单位 | 椭圆水平半径；采用当前几何单位 | — |
| `ry` | length / 画布单位 | 椭圆竖直半径；采用当前几何单位 | — |
| `rotation` | angle / deg | 椭圆局部旋转；deg/rad，裸值按度 | 0deg |
| `large_arc` | boolean | 是否选择大弧 | — |
| `sweep` | boolean | 是否沿页面正角度方向遍历 | — |
| `x` | length / 画布单位 | 终点水平坐标；采用当前几何单位 | — |
| `y` | length / 画布单位 | 终点竖直坐标；采用当前几何单位 | — |

可运行示例 · [arc_to.lay](../../examples/manual/arc_to.lay)

</section>

<section class="api-entry" data-search="close 创建闭合当前子路径的指令，连接末节点到起点并保留遍历方向。闭合路径首尾可重合，跨接缝区间须显式 wrap=true。">

<a id="close"></a>

## `close`

<!-- api-page:close -->

创建闭合当前子路径的指令，连接末节点到起点并保留遍历方向。闭合路径首尾可重合，跨接缝区间须显式 wrap=true。

返回：path-command

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [close.lay](../../examples/manual/close.lay)

</section>

<section class="api-entry" data-search="plot.legend 在尚未放置的图表中添加图例装饰，默认使用带 label 的图层。position 属于图表局部坐标；独立图例使用 legend(layers=...)。 layers style position columns font_size background frame title sample_width gap padding sample_gap class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="plot-legend"></a>

## `plot.legend`

<!-- api-page:plot.legend -->

在尚未放置的图表中添加图例装饰，默认使用带 label 的图层。position 属于图表局部坐标；独立图例使用 legend(layers=...)。

返回：decoration

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `layers` | plot-layer[] | 需要共享图例的已创建图层列表 | — |
| `style` | plot_style | plot_style(...) 配置对象；仅提供未被显式参数覆盖的默认值 | — |
| `position` | "top_left" \| "top_center" \| "top_right" \| "middle_left" \| "center" \| "middle_right" \| "bottom_left" \| "bottom_center" \| "bottom_right" \| (length,length) | 图例位置、统计组数据位置或色标位置；由所属对象决定<br>`top_left`: 左上角，对应布局框<br>`top_center`: 上边中点，对应布局框<br>`top_right`: 右上角，对应布局框<br>`middle_left`: 左边中点，对应布局框<br>`center`: 中心对齐<br>`middle_right`: 右边中点，对应布局框<br>`bottom_left`: 左下角，对应布局框<br>`bottom_center`: 下边中点，对应布局框<br>`bottom_right`: 右下角，对应布局框 | top_right |
| `columns` | integer | 图例列数，正整数，按行排列 | 1 |
| `font_size` | length / pt | 字号；省略单位时为 pt；未指定时继承 | 继承 / inherit |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | #ffffff |
| `frame` | enum \| boolean | 图表外框 axes/box/none；图例为布尔开关 | false |
| `title` | string \| text \| formula | 图例标题，支持文字或公式 | — |
| `sample_width` | length / 画布单位 | 图例符号的物理宽度 | 6mm |
| `gap` | length / 画布单位 | 图例条目间距或色标与绘图区的物理间隔 | — |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 1.2mm |
| `sample_gap` | length / 画布单位 | 图例符号和文字的物理间隔 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |

可运行示例 · [plot-legend.lay](../../examples/manual/plot-legend.lay)

</section>

<section class="api-entry" data-search="plot.colorbar 为图表图层添加内部色标装饰。传入图层引用确定映射，位置与长度在图表局部确定；共享独立色标使用 colorbar(scale=...)。 scale style notation format exponent exponent_offset label label_offset position orientation length thickness gap ticks class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="plot-colorbar"></a>

## `plot.colorbar`

<!-- api-page:plot.colorbar -->

为图表图层添加内部色标装饰。传入图层引用确定映射，位置与长度在图表局部确定；共享独立色标使用 colorbar(scale=...)。

返回：decoration

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `scale` | "linear" \| "log" \| "symlog" | 坐标变换 linear/log/symlog，或共享色标对象<br>`linear`: 线性映射<br>`log`: 对数映射；数值必须为正<br>`symlog`: 零附近线性、远离零时对数的映射 | — |
| `style` | plot_style | plot_style(...) 配置对象；仅提供未被显式参数覆盖的默认值 | — |
| `notation` | "plain" \| "scientific" \| "offset" | 数字显示 plain/scientific/offset，不改变数据坐标<br>`plain`: 直接显示刻度数字<br>`scientific`: 使用科学计数法显示刻度<br>`offset`: 使用公共偏移量显示刻度 | plain |
| `format` | value | D3 数字格式，例如 .2f 或 .2e | — |
| `exponent` | value | offset 记数法的十进制指数；整数 | — |
| `exponent_offset` | length / 画布单位 | 倍率公式相对默认位置的物理偏移 | (0,0) |
| `label` | string \| text \| formula | 标签内容；支持普通文字、混合公式或文字素材 | — |
| `label_offset` | length / 画布单位 | 轴或色标标题相对默认位置的物理偏移 | (0,0) |
| `position` | "left" \| "right" \| "top" \| "bottom" \| (length,length) | 图例位置、统计组数据位置或色标位置；由所属对象决定<br>`left`: 左侧或左对齐，依参数用途<br>`right`: 右侧或右对齐，依参数用途<br>`top`: 上侧<br>`bottom`: 下侧 | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal 方向<br>`vertical`: 纵向<br>`horizontal`: 横向 | vertical |
| `length` | length / 画布单位 | 色条的物理长度 | — |
| `thickness` | length / 画布单位 | 色条的物理厚度 | 3mm |
| `gap` | length / 画布单位 | 图例条目间距或色标与绘图区的物理间隔 | — |
| `ticks` | number[] | 递增且无重复的主刻度数据值 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |

可运行示例 · [plot-colorbar.lay](../../examples/manual/plot-colorbar.lay)

</section>

<section class="api-entry" data-search="ray 创建有起点和非零方向的查询射线。origin 与目标路径必须在同一容器；direction 在路径所选测量空间中解释。 origin direction">

<a id="ray"></a>

## `ray`

<!-- api-page:ray -->

创建有起点和非零方向的查询射线。origin 与目标路径必须在同一容器；direction 在路径所选测量空间中解释。

返回：ray

必需：`origin`, `direction`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `origin` | "lower" \| "upper" | 容器中的锚点或坐标<br>`lower`: 第一行在下方<br>`upper`: 第一行在上方 | — |
| `direction` | (number, number) | 所选测量空间中的非零方向 | — |

可运行示例 · [ray.lay](../../examples/manual/ray.lay)

</section>

<section class="api-entry" data-search="path.at 按弧长比例或距离选点；先选 segments[i] 才能使用原始参数 t。默认按放置后的路径测量。 fraction distance t">

<a id="path-at"></a>

## `path.at`

<!-- api-page:path.at -->

按弧长比例或距离选点；先选 segments[i] 才能使用原始参数 t。默认按放置后的路径测量。

返回：path_anchor

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `fraction` | number | 弧长比例，0–1 | — |
| `distance` | length / 画布单位 | 从所选路径起点量出的非负弧长，不得超过路径长度；与 fraction/t 互斥 | — |
| `t` | number | 曲线段的原始参数，0–1 | — |

可运行示例 · [path-at.lay](../../examples/manual/path-at.lay)

</section>

<section class="api-entry" data-search="path.nearest 返回所有全局最近路径位置，按子路径、源段和参数排序。必须索引；无限多个最近点报错。 to">

<a id="path-nearest"></a>

## `path.nearest`

<!-- api-page:path.nearest -->

返回所有全局最近路径位置，按子路径、源段和参数排序。必须索引；无限多个最近点报错。

返回：anchor_collection

必需：`to`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `to` | anchor \| (length, length) | 同一容器中的参考锚点或坐标 | — |

可运行示例 · [path-nearest.lay](../../examples/manual/path-nearest.lay)

</section>

<section class="api-entry" data-search="path.extrema 返回所选空间中的局部坐标极值，不含普通端点或常量区间。 axis">

<a id="path-extrema"></a>

## `path.extrema`

<!-- api-page:path.extrema -->

返回所选空间中的局部坐标极值，不含普通端点或常量区间。

返回：anchor_collection

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `axis` | "x" \| "y" | 查询 x 或 y 极值<br>`x`: 所选空间的横坐标<br>`y`: 所选空间的纵坐标 | "y" |

可运行示例 · [path-extrema.lay](../../examples/manual/path-extrema.lay)

</section>

<section class="api-entry" data-search="path.inflections 返回曲率改变符号且方向平滑的拐点。">

<a id="path-inflections"></a>

## `path.inflections`

<!-- api-page:path.inflections -->

返回曲率改变符号且方向平滑的拐点。

返回：anchor_collection

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [path-inflections.lay](../../examples/manual/path-inflections.lay)

</section>

<section class="api-entry" data-search="path.corners 返回方向不平滑的连接节点；方向需 with_side 明确选择。">

<a id="path-corners"></a>

## `path.corners`

<!-- api-page:path.corners -->

返回方向不平滑的连接节点；方向需 with_side 明确选择。

返回：anchor_collection

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [path-corners.lay](../../examples/manual/path-corners.lay)

</section>

<section class="api-entry" data-search="path.intersections 返回与射线相交的全部路径位置；自交处保留不同路径位置，连续重合报错。 ray">

<a id="path-intersections"></a>

## `path.intersections`

<!-- api-page:path.intersections -->

返回与射线相交的全部路径位置；自交处保留不同路径位置，连续重合报错。

返回：anchor_collection

位置参数：`ray`.

必需：`ray`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `ray` | ray | 使用 ray(...) 创建的射线 | — |

可运行示例 · [path-intersections.lay](../../examples/manual/path-intersections.lay)

</section>

<section class="api-entry" data-search="path.between 沿原路径顺序选择两个路径锚点间的连续区间；端点必须来自同一实例和子路径。 start end wrap">

<a id="path-between"></a>

## `path.between`

<!-- api-page:path.between -->

沿原路径顺序选择两个路径锚点间的连续区间；端点必须来自同一实例和子路径。

返回：geometry_path

位置参数：`start`, `end`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `start` | path_anchor | 区间起始路径位置 | — |
| `end` | path_anchor | 区间结束路径位置 | — |
| `wrap` | boolean | 跨闭合接缝时显式设为 true | false |

可运行示例 · [path-between.lay](../../examples/manual/path-between.lay)

</section>

<section class="api-entry" data-search="path.in_space 切换弧长、最近点和特征查询的测量空间；结果仍是当前容器中的锚点。 space">

<a id="path-in_space"></a>

## `path.in_space`

<!-- api-page:path.in_space -->

切换弧长、最近点和特征查询的测量空间；结果仍是当前容器中的锚点。

返回：geometry_path

位置参数：`space`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `space` | "local" \| "parent" | local 为原始局部路径，parent 为当前容器<br>`local`: 按原始局部几何测量，结果仍返回容器坐标<br>`parent`: 按放置后的容器坐标几何测量 | — |

可运行示例 · [path-in_space.lay](../../examples/manual/path-in_space.lay)

</section>

<section class="api-entry" data-search="anchor.with_side 选择尖角的 incoming 或 outgoing 方向；正法线为沿遍历方向的左侧。 side">

<a id="anchor-with_side"></a>

## `anchor.with_side`

<!-- api-page:anchor.with_side -->

选择尖角的 incoming 或 outgoing 方向；正法线为沿遍历方向的左侧。

返回：path_anchor

位置参数：`side`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `side` | "incoming" \| "outgoing" | 明确指定入射或出射方向<br>`incoming`: 使用路径位置的入射切线<br>`outgoing`: 使用路径位置的出射切线 | — |

可运行示例 · [anchor-with_side.lay](../../examples/manual/anchor-with_side.lay)

</section>

<section class="api-entry" data-search="head 创建可复用的端点头部配置，不能单独放置。size 是沿朝向与横向的物理尺寸。 shape size fill border_color border_width opacity">

<a id="head"></a>

## `head`

<!-- api-page:head -->

创建可复用的端点头部配置，不能单独放置。size 是沿朝向与横向的物理尺寸。

返回：head

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `shape` | "triangle" \| "open" \| "stealth" \| "dot" \| "diamond" \| "bar" | 预置头部形状<br>`triangle`: 闭合三角头部，尖端与逻辑端点重合<br>`open`: 开放 V 形头部，内部保留线身<br>`stealth`: 闭合内凹头部，尖端与逻辑端点重合<br>`dot`: 以端点为中心的椭圆头部<br>`diamond`: 以端点为中心的菱形头部<br>`bar`: 以端点为中心的矩形头部 | triangle |
| `size` | (length,length) / 画布单位 | 头部尺寸，不按线长缩小；省略时根据线宽决定 | — |
| `fill` | color | 内部颜色；闭合头部默认继承线色，open 默认 none | — |
| `border_color` | color | 描边颜色；open 默认继承线色 | — |
| `border_width` | length / pt | 描边宽度；open 默认继承线宽 | — |
| `opacity` | value | 头部透明度，0–1 | 1 |

可运行示例 · [head.lay](../../examples/manual/head.lay)

</section>

<section class="api-entry" data-search="rgb 创建 RGB 颜色；支持 alpha=0–1。 r g b alpha">

<a id="rgb"></a>

## `rgb`

<!-- api-page:rgb -->

创建 RGB 颜色；支持 alpha=0–1。

返回：color

位置参数：`r`, `g`, `b`.

必需：`r`, `g`, `b`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `r` | number | sRGB r 通道，0–255；允许小数，透明度单独指定 | — |
| `g` | number | sRGB g 通道，0–255；允许小数，透明度单独指定 | — |
| `b` | number | sRGB b 通道，0–255；允许小数，透明度单独指定 | — |
| `alpha` | number | 颜色透明度，0–1 | 1 |

可运行示例 · [rgb.lay](../../examples/manual/rgb.lay)

</section>

<section class="api-entry" data-search="hsv 创建 HSV 颜色；支持 alpha=0–1。 h s v alpha">

<a id="hsv"></a>

## `hsv`

<!-- api-page:hsv -->

创建 HSV 颜色；支持 alpha=0–1。

返回：color

位置参数：`h`, `s`, `v`.

必需：`h`, `s`, `v`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `h` | angle / deg | 色相；支持 deg/rad，裸值按度；按 360° 周期归一化 | — |
| `s` | number | 饱和度，0–1；面板显示为百分数 | — |
| `v` | number | 明度，0–1；面板显示为百分数 | — |
| `alpha` | number | 颜色透明度，0–1 | 1 |

可运行示例 · [hsv.lay](../../examples/manual/hsv.lay)

</section>

<section class="api-entry" data-search="oklch 创建 OKLCH 颜色；支持 alpha=0–1。 l c h alpha">

<a id="oklch"></a>

## `oklch`

<!-- api-page:oklch -->

创建 OKLCH 颜色；支持 alpha=0–1。

返回：color

位置参数：`l`, `c`, `h`.

必需：`l`, `c`, `h`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `l` | number | 感知明度，0–1；面板显示为百分数 | — |
| `c` | number | 色度，必须非负；超出 sRGB 色域时保持明度与色相并压缩色度 | — |
| `h` | angle / deg | 色相；支持 deg/rad，裸值按度；按 360° 周期归一化 | — |
| `alpha` | number | 颜色透明度，0–1 | 1 |

可运行示例 · [oklch.lay](../../examples/manual/oklch.lay)

</section>

<section class="api-entry" data-search="dict 创建空字典，或从 JSON 文件加载有序嵌套字典；不放宽 table 的列校验。 src">

<a id="dict"></a>

## `dict`

<!-- api-page:dict -->

创建空字典，或从 JSON 文件加载有序嵌套字典；不放宽 table 的列校验。

返回：dict

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | JSON 对象文件路径 | — |

可运行示例 · [dict.lay](../../examples/manual/dict.lay)

</section>

<section class="api-entry" data-search="enumerate 生成索引和值的列表，支持循环解包；start 默认 0，最多 10,000 项。 seq start">

<a id="enumerate"></a>

## `enumerate`

<!-- api-page:enumerate -->

生成索引和值的列表，支持循环解包；start 默认 0，最多 10,000 项。

返回：list

位置参数：`seq`, `start`.

必需：`seq`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `seq` | iterable | 列表、字典或几何集合 | — |
| `start` | integer | 起始编号 | 0 |

可运行示例 · [enumerate.lay](../../examples/manual/enumerate.lay)

</section>

<section class="api-entry" data-search="zip 将位置参数中的可迭代集合逐项组合，在最短输入结束时停止；零参数返回空列表。 sequences">

<a id="zip"></a>

## `zip`

<!-- api-page:zip -->

将位置参数中的可迭代集合逐项组合，在最短输入结束时停止；零参数返回空列表。

返回：list

位置参数：`sequences`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `sequences` | iterable... | 多个列表、字典或几何集合 | — |

可运行示例 · [zip.lay](../../examples/manual/zip.lay)

</section>

<section class="api-entry" data-search="cmap 获取 Matplotlib 3.11.2 命名配色对象；不可变，可取色、获取颜色列表和反向。 name">

<a id="cmap"></a>

## `cmap`

<!-- api-page:cmap -->

获取 Matplotlib 3.11.2 命名配色对象；不可变，可取色、获取颜色列表和反向。

返回：cmap

位置参数：`name`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 预设名称，支持 _r 和原生别名 | viridis |

可运行示例 · [cmap.lay](../../examples/manual/cmap.lay)

</section>

<section class="api-entry" data-search="cmap_names 查询独立配色预设，可按类别过滤并包含反向名称；不重复列出别名。 category reversed">

<a id="cmap_names"></a>

## `cmap_names`

<!-- api-page:cmap_names -->

查询独立配色预设，可按类别过滤并包含反向名称；不重复列出别名。

返回：list

位置参数：`category`, `reversed`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `category` | string \| null | sequential/diverging/cyclic/qualitative/misc；null 为全部 | null |
| `reversed` | boolean | 是否同时列出 _r 名称 | false |

可运行示例 · [cmap_names.lay](../../examples/manual/cmap_names.lay)

</section>

<section class="api-entry" data-search="palette 生成配色列表；分类颜色按顺序轮换，连续均匀采样，循环配色不重复端点。 name n">

<a id="palette"></a>

## `palette`

<!-- api-page:palette -->

生成配色列表；分类颜色按顺序轮换，连续均匀采样，循环配色不重复端点。

返回：list

位置参数：`name`, `n`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 预设名称 | tab10 |
| `n` | integer \| null | 0–10,000；null 使用原生颜色数量 | null |

可运行示例 · [palette.lay](../../examples/manual/palette.lay)

</section>

<section class="api-entry" data-search="dict.keys 返回按插入顺序排列的键列表。">

<a id="dict-keys"></a>

## `dict.keys`

<!-- api-page:dict.keys -->

返回按插入顺序排列的键列表。

返回：list

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [dict-keys.lay](../../examples/manual/dict-keys.lay)

</section>

<section class="api-entry" data-search="dict.values 返回按插入顺序排列的值列表；保留单位和对象类型。">

<a id="dict-values"></a>

## `dict.values`

<!-- api-page:dict.values -->

返回按插入顺序排列的值列表；保留单位和对象类型。

返回：list

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [dict-values.lay](../../examples/manual/dict-values.lay)

</section>

<section class="api-entry" data-search="dict.items 返回按插入顺序排列的键值对列表，可用于循环解包。">

<a id="dict-items"></a>

## `dict.items`

<!-- api-page:dict.items -->

返回按插入顺序排列的键值对列表，可用于循环解包。

返回：list

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [dict-items.lay](../../examples/manual/dict-items.lay)

</section>

<section class="api-entry" data-search="dict.get 按字符串键取值；缺失时返回 default，默认 null。 key default">

<a id="dict-get"></a>

## `dict.get`

<!-- api-page:dict.get -->

按字符串键取值；缺失时返回 default，默认 null。

返回：value

位置参数：`key`, `default`.

必需：`key`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `key` | string | 字典键 | — |
| `default` | value | 缺失键的默认值 | null |

可运行示例 · [dict-get.lay](../../examples/manual/dict-get.lay)

</section>

<section class="api-entry" data-search="dict.update 返回合并后的新字典；覆盖键保留位置，新键追加到末尾；原字典不变。 other">

<a id="dict-update"></a>

## `dict.update`

<!-- api-page:dict.update -->

返回合并后的新字典；覆盖键保留位置，新键追加到末尾；原字典不变。

返回：dict

位置参数：`other`.

必需：`other`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `other` | dict | 需要合并的字典 | — |

可运行示例 · [dict-update.lay](../../examples/manual/dict-update.lay)

</section>

<section class="api-entry" data-search="cmap.sample 按有限归一化位置取色；范围外钳制到 0–1。 t">

<a id="cmap-sample"></a>

## `cmap.sample`

<!-- api-page:cmap.sample -->

按有限归一化位置取色；范围外钳制到 0–1。

返回：color

位置参数：`t`.

必需：`t`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `t` | number | 有限归一化位置 | — |

可运行示例 · [cmap-sample.lay](../../examples/manual/cmap-sample.lay)

</section>

<section class="api-entry" data-search="cmap.colors 生成颜色列表；n 默认原生数量，分类轮换、连续均匀采样、循环不重复端点。 n">

<a id="cmap-colors"></a>

## `cmap.colors`

<!-- api-page:cmap.colors -->

生成颜色列表；n 默认原生数量，分类轮换、连续均匀采样、循环不重复端点。

返回：list

位置参数：`n`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `n` | integer \| null | 0–10,000；null 使用原生数量 | null |

可运行示例 · [cmap-colors.lay](../../examples/manual/cmap-colors.lay)

</section>

<section class="api-entry" data-search="cmap.reversed 返回反向配色对象，使用 Matplotlib 原生反向颜色表。">

<a id="cmap-reversed"></a>

## `cmap.reversed`

<!-- api-page:cmap.reversed -->

返回反向配色对象，使用 Matplotlib 原生反向颜色表。

返回：cmap

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [cmap-reversed.lay](../../examples/manual/cmap-reversed.lay)

</section>

<section class="api-entry" data-search="shadow 阴影 / Alpha-based shadow color opacity blur spread mode target offset">

<a id="shadow"></a>

## `shadow`

<!-- api-page:shadow -->

阴影 / Alpha-based shadow

返回：shadow

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `color` | color | color | #000000 |
| `opacity` | value | opacity | 0.5 |
| `blur` | length / 画布单位 | blur | 1mm |
| `spread` | length / 画布单位 | spread | 0mm |
| `mode` | "outer" \| "inner" | mode<br>`outer`: outer<br>`inner`: inner | outer |
| `target` | "content" \| "object" | target<br>`content`: content<br>`object`: object | content |
| `offset` | (length,length) / 画布单位 | offset | (1mm,1mm) |

可运行示例 · [shadow.lay](../../examples/manual/shadow.lay)

</section>

<section class="api-entry" data-search="glow 发光 / Alpha-based glow color opacity blur spread mode target">

<a id="glow"></a>

## `glow`

<!-- api-page:glow -->

发光 / Alpha-based glow

返回：glow

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `color` | color | color | #ffffff |
| `opacity` | value | opacity | 1 |
| `blur` | length / 画布单位 | blur | 1mm |
| `spread` | length / 画布单位 | spread | 0mm |
| `mode` | "outer" \| "inner" | mode<br>`outer`: outer<br>`inner`: inner | outer |
| `target` | "content" \| "object" | target<br>`content`: content<br>`object`: object | content |

可运行示例 · [glow.lay](../../examples/manual/glow.lay)

</section>

<section class="api-entry" data-search="text_path 沿本地单条开放路径排字 / Typeset on one local open path path start align reverse">

<a id="text_path"></a>

## `text_path`

<!-- api-page:text_path -->

沿本地单条开放路径排字 / Typeset on one local open path

返回：text_path

位置参数：`path`.

必需：`path`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `path` | material | path | — |
| `start` | length / 画布单位 | start | 0mm |
| `align` | "left" \| "center" \| "right" | align<br>`left`: left<br>`center`: center<br>`right`: right | left |
| `reverse` | boolean | reverse | false |

可运行示例 · [text_path.lay](../../examples/manual/text_path.lay)

</section>

<section class="api-entry" data-search="text_warp 弧形、波浪或四角透视变形 / Arc, wave or perspective warp kind angle amplitude wavelength phase corners">

<a id="text_warp"></a>

## `text_warp`

<!-- api-page:text_warp -->

弧形、波浪或四角透视变形 / Arc, wave or perspective warp

返回：text_warp

位置参数：`kind`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `kind` | "arc" \| "wave" \| "perspective" | kind<br>`arc`: arc<br>`wave`: wave<br>`perspective`: perspective | arc |
| `angle` | angle | angle | 45deg |
| `amplitude` | length / 画布单位 | amplitude | 2mm |
| `wavelength` | length / 画布单位 | wavelength | 20mm |
| `phase` | angle | phase | 0deg |
| `corners` | (length,length)[] / 画布单位 | corners | — |

可运行示例 · [text_warp.lay](../../examples/manual/text_warp.lay)

</section>

<section class="api-entry" data-search="text_extrude 二维矢量挤出 / Two-dimensional vector extrusion depth angle color">

<a id="text_extrude"></a>

## `text_extrude`

<!-- api-page:text_extrude -->

二维矢量挤出 / Two-dimensional vector extrusion

返回：text_extrude

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `depth` | length / 画布单位 | depth | 1mm |
| `angle` | angle | angle | 45deg |
| `color` | color | color | #555555 |

可运行示例 · [text_extrude.lay](../../examples/manual/text_extrude.lay)

</section>

<section class="api-entry" data-search="arrow 创建可复用的直箭头形状；可在 add 中通过 start/end 连接锚点，使用 fill、border_* 与 effects。 length angle dx dy shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow"></a>

## `arrow`

<!-- api-page:arrow -->

创建可复用的直箭头形状；可在 add 中通过 start/end 连接锚点，使用 fill、border_* 与 effects。

返回：可复用的形状箭头素材。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `length` | length / 画布单位 | 线段非负长度，与 dx/dy 互斥 | — |
| `angle` | angle / deg | 局部方向；0 朝右，90 朝下；零长度必须显式指定 | 0deg |
| `dx` | length / 画布单位 | 线段水平位移；与 dy 同时指定，与 length/angle 互斥 | — |
| `dy` | length / 画布单位 | 线段竖直位移；与 dx 同时指定，与 length/angle 互斥 | — |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | #000000 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arrow.lay](../../examples/manual/arrow.lay)

</section>

<section class="api-entry" data-search="arrow.arc 创建弧形箭身并沿末端切线接出直边三角头；总扫角包含头部，连接时将头部计入端点求解。 radius start_angle sweep_angle shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-arc"></a>

## `arrow.arc`

<!-- api-page:arrow.arc -->

创建弧形箭身并沿末端切线接出直边三角头；总扫角包含头部，连接时将头部计入端点求解。

返回：可复用的形状箭头素材。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `radius` | length / 画布单位 | 圆弧箭身中心线的半径；本地为正，连接时正负选择顺/逆时针小弧，端点约束计入头部 | — |
| `start_angle` | angle | 最终逻辑起点相对圆心的极角；连接放置时由端点求解 | 0deg |
| `sweep_angle` | angle | 包含两端头部的总极角扫角；正值顺时针，0 < 绝对值 < 360deg，须留有正箭身扫角 | — |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | #000000 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arrow-arc.lay](../../examples/manual/arrow-arc.lay)

</section>

<section class="api-entry" data-search="arrow.bent 创建 L 形折弯箭头；可设置中心线跨度与圆角，并连接两个锚点。 span corner_radius shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-bent"></a>

## `arrow.bent`

<!-- api-page:arrow.bent -->

创建 L 形折弯箭头；可设置中心线跨度与圆角，并连接两个锚点。

返回：可复用的形状箭头素材。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `span` | (length,length) / 画布单位 | 折弯中心线的水平、垂直跨度 | (30mm,20mm) |
| `corner_radius` | length / 画布单位 | 中心线转角半径，0 为尖角 | min(span)/4 |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | #000000 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arrow-bent.lay](../../examples/manual/arrow-bent.lay)

</section>

<section class="api-entry" data-search="arrow.uturn 创建 U 形回转箭头；双端连接调整中心线，保留箭身与头部物理尺寸。 span corner_radius shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-uturn"></a>

## `arrow.uturn`

<!-- api-page:arrow.uturn -->

创建 U 形回转箭头；双端连接调整中心线，保留箭身与头部物理尺寸。

返回：可复用的形状箭头素材。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `span` | (length,length) / 画布单位 | 折弯中心线的水平、垂直跨度 | (30mm,20mm) |
| `corner_radius` | length / 画布单位 | 中心线转角半径，0 为尖角 | min(span)/4 |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | #000000 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arrow-uturn.lay](../../examples/manual/arrow-uturn.lay)

</section>

<section class="api-entry" data-search="arrow.chevron 创建单头燕尾箭头；尾部凹口与箭身组成同一个闭合轮廓。 length angle dx dy notch_depth shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-chevron"></a>

## `arrow.chevron`

<!-- api-page:arrow.chevron -->

创建单头燕尾箭头；尾部凹口与箭身组成同一个闭合轮廓。

返回：可复用的形状箭头素材。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `length` | length / 画布单位 | 线段非负长度，与 dx/dy 互斥 | — |
| `angle` | angle / deg | 局部方向；0 朝右，90 朝下；零长度必须显式指定 | 0deg |
| `dx` | length / 画布单位 | 线段水平位移；与 dy 同时指定，与 length/angle 互斥 | — |
| `dy` | length / 画布单位 | 线段竖直位移；与 dx 同时指定，与 length/angle 互斥 | — |
| `notch_depth` | length / 画布单位 | 无头端燕尾凹入深度 | tail shaft width |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | #000000 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arrow-chevron.lay](../../examples/manual/arrow-chevron.lay)

</section>

<section class="api-entry" data-search="arrow.path 保留完整自由开放路径作为箭身，在两端沿切线向外接出直边三角头；支持变宽与独立头部尺寸。 path shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-path"></a>

## `arrow.path`

<!-- api-page:arrow.path -->

保留完整自由开放路径作为箭身，在两端沿切线向外接出直边三角头；支持变宽与独立头部尺寸。

返回：可复用的形状箭头素材。

必需：`path`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `path` | material | 单条开放路径素材，保留原始曲线段；原路径端点为颈部，箭尖向外延伸 | — |
| `shaft_width` | length \| (length,length) \| (number,length)[] | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 | 3mm |
| `heads` | "start" \| "end" \| "both" | 头部所在端；燕尾只支持单头<br>`start`: 起点头部<br>`end`: 终点头部<br>`both`: 双头 | end |
| `head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `end_head_size` | (length,length) / 画布单位 | 头部的纵向长度与横向宽度；两端参数覆盖 head_size | head_size |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `fill` | paint | 形状内部的颜色、渐变、纹理或图片 | #000000 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `three_d` | three_d | 对象级三维外观 | none |

可运行示例 · [arrow-path.lay](../../examples/manual/arrow-path.lay)

</section>

<section class="api-entry" data-search="step 创建演示步骤；同一步动作并行执行，hold 默认为 1s。 name duration hold start">

<a id="step"></a>

## `step`

<!-- api-page:step -->

创建演示步骤；同一步动作并行执行，hold 默认为 1s。

返回：演示步骤

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `name` | string | 步骤名称 | — |
| `duration` | time / time | 有限演示窗口；无限或暂停动画必填 | — |
| `hold` | time / time | 动作结束后的停留时长 | 1s |
| `start` | "click" \| "after-previous" | click：点击开始；after-previous：前一步停留结束后自动开始，第一步则随页面开始。<br>`click`: 等待用户推进后开始。<br>`after-previous`: 前一步 hold 结束后开始；第一步随页面进入开始。 | click |

可运行示例 · [step.lay](../../examples/manual/step.lay)

</section>

<section class="api-entry" data-search="animate 在步骤中为 add() 返回的实例安排动画；class 是临时 CSS 类，显式参数覆盖 CSS 计算值。 target class name duration delay easing iterations direction fill vars play_state start">

<a id="animate"></a>

## `animate`

<!-- api-page:animate -->

在步骤中为 add() 返回的实例安排动画；class 是临时 CSS 类，显式参数覆盖 CSS 计算值。

返回：无返回值

位置参数：`target`.

必需：`target`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `target` | instance | add() 返回的实例 | — |
| `class` | string | 本次动画的 CSS 类名列表 | — |
| `name` | string | 直接引用 @keyframes 名称 | — |
| `duration` | time / time | 单次时长 | — |
| `delay` | time / time | 延迟，可为负数 | — |
| `easing` | string | CSS 缓动函数 | — |
| `iterations` | number \| string | 次数；支持 infinite | — |
| `direction` | string | normal/reverse/alternate/alternate-reverse | — |
| `fill` | string | none/forwards/backwards/both | — |
| `vars` | dict | 本次动画的 CSS 自定义属性 | — |
| `play_state` | string | running/paused | — |
| `start` | "step" \| "with-previous" \| "after-previous" | step：与步骤一起开始；with-previous：与前一动作同时开始；after-previous：前一动作结束后开始。delay 相对该起点计算。<br>`step`: 以当前步骤起点为基准。<br>`with-previous`: 以前一动作起点为基准。<br>`after-previous`: 以前一动作结束为基准；前一动作必须具有有限时长。 | step |

可运行示例 · [animate.lay](../../examples/manual/animate.lay)

</section>

<section class="api-entry" data-search="video 定义本地视频素材，通过 add 放置，通过 canvas.play 或 step.play 设置播放。 src size class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects poster">

<a id="video"></a>

## `video`

<!-- api-page:video -->

定义本地视频素材，通过 add 放置，通过 canvas.play 或 step.play 设置播放。

返回：material

位置参数：`src`.

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于定义文件的本地资源路径 | — |
| `size` | (length \| auto, length \| auto) / 画布单位 | 二维物理尺寸 (宽,高)；auto 保持比例或自然排版 | — |
| `class` | string | 空格分隔的 LCSS 类名 | "" |
| `background` | paint | 对象区域的底色或填充，不是文字或轴线颜色 | none |
| `padding` | length \| length[] / 画布单位 | 内部留白；一个值或上、右、下、左四个值 | 0 |
| `border_radius` | length / 画布单位 | 底框圆角的物理半径 | 0 |
| `border_color` | color | 封闭轮廓颜色，none 表示无边框 | none |
| `border_width` | length / pt | 封闭轮廓线宽；裸值为 pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | 边框线型；与填充独立<br>`none`: 不绘制此项<br>`solid`: 连续实线<br>`dashed`: 虚线；可用 dash 参数覆盖长度<br>`dotted`: 点线<br>`dash_dot`: 点划线<br>`double`: 双线描边<br>`triple`: 三线描边 | solid |
| `border_dash` | length[] / pt | 交替的边框线段和间隔长度列表；须成对 | — |
| `border_dash_offset` | length / pt | 虚线相位；裸值为 pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | 轮廓虚线端点形状<br>`butt`: 平端帽，不向端点外延伸<br>`round`: 圆端帽，向外延伸半个线宽<br>`square`: 方端帽，向外延伸半个线宽 | butt |
| `border_join` | "miter" \| "round" \| "bevel" | 轮廓交点形状<br>`miter`: 延长边缘形成尖角，受尖角限制约束<br>`round`: 以圆弧连接相邻描边边缘<br>`bevel`: 以平边截去连接尖角 | miter |
| `border_miter_limit` | value | 尖角的最大延伸与线宽之比 | 4 |
| `border_opacity` | value | 边框独立透明度 0–1 | 1 |
| `effects` | effect[] | 阴影、发光、倒影与柔边效果 | [] |
| `poster` | string | 可选封面图片路径 | — |

可运行示例 · [video.lay](../../examples/manual/video.lay)

</section>

<section class="api-entry" data-search="audio 定义本地音频素材，使用 canvas.play、step.play 或 document.play 播放。 src">

<a id="audio"></a>

## `audio`

<!-- api-page:audio -->

定义本地音频素材，使用 canvas.play、step.play 或 document.play 播放。

返回：audio material

位置参数：`src`.

必需：`src`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `src` | string | 相对于定义文件的本地资源路径 | — |

可运行示例 · [audio.lay](../../examples/manual/audio.lay)

</section>

<section class="api-entry" data-search="canvas.play 设置媒体的页面、步骤或文档播放规则，并保留独立媒体时钟。 target trigger delay trim_start trim_end loop volume muted export_start">

<a id="canvas-play"></a>

## `canvas.play`

<!-- api-page:canvas.play -->

设置媒体的页面、步骤或文档播放规则，并保留独立媒体时钟。

返回：none

位置参数：`target`.

必需：`target`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `target` | instance \| audio | 已放置的视频实例或音频素材 | — |
| `trigger` | "auto" \| "click" | 启动方式：auto 随页面或步骤开始，click 独立点击视频启动。<br>`auto`: 页面、步骤或文档开始时自动启动<br>`click`: 独立点击视频启动或暂停 | — |
| `delay` | time / s/ms | 启动规则满足后的延迟，使用 s/ms。 | — |
| `trim_start` | time / s/ms | 片段起点，源文件的绝对时间，使用 s/ms。 | — |
| `trim_end` | time / s/ms | 片段终点，源文件的绝对时间，使用 s/ms。 | — |
| `loop` | bool | 循环播放裁剪后的片段。 | — |
| `volume` | number | 播放音量，范围 0 到 1，默认 1。 | — |
| `muted` | bool | 静音播放，仍保留视频画面。 | — |
| `export_start` | time / s/ms | 点击视频的 MP4 导出开始时间，使用页面绝对时间 s/ms。 | — |

可运行示例 · [canvas-play.lay](../../examples/manual/canvas-play.lay)

</section>

<section class="api-entry" data-search="step.play 设置媒体的页面、步骤或文档播放规则，并保留独立媒体时钟。 target trigger delay trim_start trim_end loop volume muted export_start">

<a id="step-play"></a>

## `step.play`

<!-- api-page:step.play -->

设置媒体的页面、步骤或文档播放规则，并保留独立媒体时钟。

返回：none

位置参数：`target`.

必需：`target`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `target` | instance \| audio | 已放置的视频实例或音频素材 | — |
| `trigger` | "auto" \| "click" | 启动方式：auto 随页面或步骤开始，click 独立点击视频启动。<br>`auto`: 页面、步骤或文档开始时自动启动<br>`click`: 独立点击视频启动或暂停 | — |
| `delay` | time / s/ms | 启动规则满足后的延迟，使用 s/ms。 | — |
| `trim_start` | time / s/ms | 片段起点，源文件的绝对时间，使用 s/ms。 | — |
| `trim_end` | time / s/ms | 片段终点，源文件的绝对时间，使用 s/ms。 | — |
| `loop` | bool | 循环播放裁剪后的片段。 | — |
| `volume` | number | 播放音量，范围 0 到 1，默认 1。 | — |
| `muted` | bool | 静音播放，仍保留视频画面。 | — |
| `export_start` | time / s/ms | 点击视频的 MP4 导出开始时间，使用页面绝对时间 s/ms。 | — |

可运行示例 · [step-play.lay](../../examples/manual/step-play.lay)

</section>

<section class="api-entry" data-search="document.play 设置媒体的页面、步骤或文档播放规则，并保留独立媒体时钟。 target trigger delay trim_start trim_end loop volume muted export_start">

<a id="document-play"></a>

## `document.play`

<!-- api-page:document.play -->

设置媒体的页面、步骤或文档播放规则，并保留独立媒体时钟。

返回：none

位置参数：`target`.

必需：`target`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `target` | audio | 跨页连续播放的音频素材 | — |
| `trigger` | "auto" | 启动方式：auto 随页面或步骤开始，click 独立点击视频启动。<br>`auto`: 页面、步骤或文档开始时自动启动 | — |
| `delay` | time / s/ms | 启动规则满足后的延迟，使用 s/ms。 | — |
| `trim_start` | time / s/ms | 片段起点，源文件的绝对时间，使用 s/ms。 | — |
| `trim_end` | time / s/ms | 片段终点，源文件的绝对时间，使用 s/ms。 | — |
| `loop` | bool | 循环播放裁剪后的片段。 | — |
| `volume` | number | 播放音量，范围 0 到 1，默认 1。 | — |
| `muted` | bool | 静音播放，仍保留视频画面。 | — |
| `export_start` | time / s/ms | 点击视频的 MP4 导出开始时间，使用页面绝对时间 s/ms。 | — |

可运行示例 · [document-play.laydoc](../../examples/manual/document-play.laydoc)

</section>

<section class="api-entry" data-search="reflection 根据可见主体生成可调间距、长度、渐隐及模糊的倒影。 distance length opacity fade blur target">

<a id="reflection"></a>

## `reflection`

<!-- api-page:reflection -->

根据可见主体生成可调间距、长度、渐隐及模糊的倒影。

返回：reflection

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `distance` | length / 画布单位 | 与主体的间距 | 1mm |
| `length` | value | 倒影高度占主体高度的比例，0–1 | 0.5 |
| `opacity` | value | 起始不透明度，0–1 | 0.4 |
| `fade` | value | 渐隐程度，0–1 | 1 |
| `blur` | length / 画布单位 | 高斯模糊标准差 | 0mm |
| `target` | "content" \| "object" | 作用对象<br>`content`: content<br>`object`: object | content |

可运行示例 · [reflection.lay](../../examples/manual/reflection.lay)

</section>

<section class="api-entry" data-search="soft_edge 柔化可见轮廓 radius target">

<a id="soft_edge"></a>

## `soft_edge`

<!-- api-page:soft_edge -->

柔化可见轮廓

返回：soft_edge

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `radius` | length / 画布单位 | 向内柔化的宽度 | 1mm |
| `target` | "content" \| "object" | 作用对象<br>`content`: content<br>`object`: object | content |

可运行示例 · [soft_edge.lay](../../examples/manual/soft_edge.lay)

</section>

<section class="api-entry" data-search="three_d 对象级三维外观 depth rotation bevel_top bevel_bottom projection distance material light_direction light_color intensity ambient">

<a id="three_d"></a>

## `three_d`

<!-- api-page:three_d -->

对象级三维外观

返回：three_d

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `depth` | length / 画布单位 | 以对象平面为中面的总厚度 | 2mm |
| `rotation` | (angle,angle,angle) | 绕中心依次旋转 X、Y、Z | (0deg,0deg,0deg) |
| `bevel_top` | (length,length) / 画布单位 | 正面斜面的宽度、高度 | (0mm,0mm) |
| `bevel_bottom` | (length,length) / 画布单位 | 背面斜面的宽度、高度 | (0mm,0mm) |
| `projection` | "orthographic" \| "perspective" | 投影方式<br>`orthographic`: orthographic<br>`perspective`: perspective | orthographic |
| `distance` | length / 画布单位 | 透视相机到对象中心的距离 | 500mm |
| `material` | "flat" \| "matte" \| "plastic" \| "metal" | 表面材质<br>`flat`: flat<br>`matte`: matte<br>`plastic`: plastic<br>`metal`: metal | matte |
| `light_direction` | (number,number,number) | 指向灯光的方向；右、下、朝向观察者为正 | (-1,-1,2) |
| `light_color` | color | 灯光颜色 | #ffffff |
| `intensity` | value | 非负灯光强度 | 1 |
| `ambient` | value | 环境光强度，0–1 | 0.25 |

可运行示例 · [three_d.lay](../../examples/manual/three_d.lay)

</section>

<section class="api-entry" data-search="region 创建纯几何版心布局区域素材，不绘制任何图元。通过 canvas.add 或 group.add 放置后获得具备 9 个标准锚点及 .size / .width / .height / .bounds 的版心实例，专用于 PPT 模板与多栏排版。 size">

<a id="region"></a>

## `region`

<!-- api-page:region -->

创建纯几何版心布局区域素材，不绘制任何图元。通过 canvas.add 或 group.add 放置后获得具备 9 个标准锚点及 .size / .width / .height / .bounds 的版心实例，专用于 PPT 模板与多栏排版。

返回：可放置但不产生绘制图元的纯布局区域素材。

位置参数：`size`.

必需：`size`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `size` | (length, length) / 画布单位 | 区域二维物理尺寸 (宽, 高)，两个长度必须为正，不支持 auto | — |

可运行示例 · [region.lay](../../examples/manual/region.lay)

</section>

<section class="api-entry" data-search="canvas.slots 函数式扩展画布的只读具名插槽（如 p.slots(body=body, left=left, right=right)），返回携带这些具名属性的新画布句柄，原句柄不变。插槽名不可覆盖画布内置成员，也不可重复覆盖同名插槽。">

<a id="canvas-slots"></a>

## `canvas.slots`

<!-- api-page:canvas.slots -->

函数式扩展画布的只读具名插槽（如 p.slots(body=body, left=left, right=right)），返回携带这些具名属性的新画布句柄，原句柄不变。插槽名不可覆盖画布内置成员，也不可重复覆盖同名插槽。

返回：附带只读具名插槽的新画布句柄。

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |

可运行示例 · [canvas-slots.lay](../../examples/manual/canvas-slots.lay)

</section>

<section class="api-entry" data-search="dict.set 返回设置或新增单个键值对后的新字典；已有键保持原插入位置，新键追加在末尾，原字典不变。 key value">

<a id="dict-set"></a>

## `dict.set`

<!-- api-page:dict.set -->

返回设置或新增单个键值对后的新字典；已有键保持原插入位置，新键追加在末尾，原字典不变。

返回：dict

位置参数：`key`, `value`.

必需：`key`, `value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `key` | string | 字符串字典键 | — |
| `value` | value | 绑定的值 | — |

可运行示例 · [dict-set.lay](../../examples/manual/dict-set.lay)

</section>

<section class="api-entry" data-search="list.append 返回在末尾追加一个元素后的新列表，原列表不变。 value">

<a id="list-append"></a>

## `list.append`

<!-- api-page:list.append -->

返回在末尾追加一个元素后的新列表，原列表不变。

返回：list

位置参数：`value`.

必需：`value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `value` | value | 待追加的元素 | — |

可运行示例 · [list-append.lay](../../examples/manual/list-append.lay)

</section>

<section class="api-entry" data-search="list.set 返回替换指定索引（支持负索引）处元素后的新列表，原列表不变。 index value">

<a id="list-set"></a>

## `list.set`

<!-- api-page:list.set -->

返回替换指定索引（支持负索引）处元素后的新列表，原列表不变。

返回：list

位置参数：`index`, `value`.

必需：`index`, `value`.

| 参数 | 允许类型 / 单位 | 含义与逐项选值 | 默认 / 继承 |
| --- | --- | --- | --- |
| `index` | number | 整数索引（负数表示从末尾倒数） | — |
| `value` | value | 替换后的新元素 | — |

可运行示例 · [list-set.lay](../../examples/manual/list-set.lay)

</section>

<a id="css-properties"></a>

## CSS 属性

CSS 属性支持由编译器、补全、悬停与颜色编辑共享。不支持的 CSS 会恢复解析，每文件集中提示一次。草案阴影分项规则见 [LCSS](lcss.zh-CN.md#shadow-overrides)。

| 属性 | 类型 / 单位 | 含义 |
| --- | --- | --- |
| `font-family` | string \| string[] / none | 系统字体族名、字体文件路径或有序列表；不内置正文字体；缺字警告并显示方框。 |
| `math-font` | string / none | 数学字体：默认 ratex-katex；也可指定带 OpenType MATH 表的已安装字体名称或字体文件路径。旧 mathjax-* 名称警告后映射到默认字体。 |
| `math-text-fallback` | boolean / none | 公式文本使用 font_family 与文本字体回退，并按实际字形尺寸排版；false 仅检查数学字体覆盖。数学符号仍使用 math_font。 |
| `font-size` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 字号；非零 CSS 长度需要单位，未指定时继承；em 和百分比相对父级字号。 |
| `font-weight` | number \| keyword / none | 字重数值 1–1000；normal=400、bold/bolder=700、lighter=300。相对字重关键字目前使用这些固定映射。 |
| `font-style` | "normal" \| "italic" \| "oblique" / none | normal、italic 或 oblique；oblique 当前按 italic 处理。 |
| `color` | color / none | 文字颜色；currentColor 供边框和阴影引用当前计算颜色。 |
| `text-align` | "left" \| "center" \| "right" \| "justify" \| "distributed" / none | 继承的文字水平对齐方式。显式 align 参数优先。 |
| `line-height` | length \| number / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 显式长度，或无单位的字号倍数；默认 1.2 倍字号。 |
| `background` | paint / none | 对象区域的底色或填充，不是文字或轴线颜色 |
| `padding` | length \| length[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 内部留白；接受 1–4 个 CSS 长度，依次采用全边、上下/左右、上/左右/下、上/右/下/左规则。 |
| `border-radius` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 统一底框圆角；非零长度需要单位，百分比基于布局框；暂不支持独立角或椭圆圆角。 |
| `border-color` | color / none | 封闭轮廓颜色，none 表示无边框 |
| `border-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 封闭轮廓线宽；非零 CSS 长度需要单位；也接受 thin/medium/thick，分别为 1/3/5 个布局 px。 |
| `border-style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" / none | 边框线型；与填充独立 |
| `border-dash` | length[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 交替的边框线段和间隔 CSS 长度列表；须成对，非零长度需要单位。 |
| `border-dash-offset` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 边框虚线相位；接受可正可负的 CSS 长度，非零值需要单位。 |
| `border-cap` | "butt" \| "round" \| "square" / none | 轮廓虚线端点形状 |
| `border-join` | "miter" \| "round" \| "bevel" / none | 轮廓交点形状 |
| `border-miter-limit` | value / none | 尖角的最大延伸与线宽之比 |
| `border-opacity` | value / none | 边框独立透明度 0–1 |
| `line-color` | color / none | 开放线条颜色；默认采用数据系列颜色或主题颜色 |
| `line-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 开放线条宽度；非零 CSS 长度需要单位；也接受 thin/medium/thick，分别为 1/3/5 个布局 px。 |
| `line-style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" / none | 线型；double/triple 保留透明间隔 |
| `line-dash` | length[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 交替的实线段和间隔 CSS 长度列表；非零长度需要单位。 |
| `line-dash-offset` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 线条虚线相位；接受可正可负的 CSS 长度，非零值需要单位。 |
| `line-cap` | "butt" \| "round" \| "square" / none | 开放端点形状 |
| `line-join` | "miter" \| "round" \| "bevel" / none | 线段交点形状 |
| `line-miter-limit` | value / none | 尖角的最大延伸与线宽之比 |
| `line-opacity` | value / none | 线条独立透明度 0–1 |
| `fill` | paint / none | 形状内部的颜色、渐变、纹理或图片；none 表示无填充。 |
| `opacity` | value / none | 对象透明度，范围 0–1；与父级透明度相乘。 |
| `tick-font-size` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 刻度字号；使用带单位的 CSS 长度，默认继承字号。 |
| `label-font-size` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 轴标题字号；使用带单位的 CSS 长度，默认继承字号。 |
| `tick-color` | color / none | 刻度线与文字的颜色 |
| `grid-color` | color / none | 网格线颜色 |
| `grid-line-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 网格线宽；使用带单位的 CSS 长度，默认 0.3pt。 |
| `grid-line-dash` | value / none | 网格虚线长度列表；非零 CSS 长度需要单位。 |
| `start-head` | head / none | 起始端头部配置，默认无 |
| `end-head` | head / none | 结束端头部配置，默认无 |
| `start-cap` | "butt" \| "round" \| "square" / none | 独立端帽，默认继承 line_cap |
| `end-cap` | "butt" \| "round" \| "square" / none | 独立端帽，默认继承 line_cap |
| `text-fill` | paint / none | 字形填充 / Glyph paint; defaults to color |
| `text-stroke-color` | color / none | 字形描边颜色 / Glyph stroke color |
| `text-stroke-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 字形描边宽度 / Glyph stroke width |
| `effects` | effect[] / none | 阴影、发光、倒影与柔边效果 |
| `path` | material / none | 单条开放路径素材，保留原始曲线段；原路径端点为颈部，箭尖向外延伸 |
| `warp` | text_warp / none | 字形变形 / Text warp configuration |
| `extrude` | text_extrude / none | 二维矢量挤出 / Vector extrusion |
| `shaft-width` | length \| (length,length) \| (number,length)[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 箭身宽度：等宽、首尾宽度对或按箭身弧长 0–1 递增的控制点；分段线性插值 |
| `heads` | "start" \| "end" \| "both" / none | 头部所在端；燕尾只支持单头 |
| `head-size` | (length,length) / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 头部的纵向长度与横向宽度；两端参数覆盖 head_size |
| `start-head-size` | (length,length) / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 头部的纵向长度与横向宽度；两端参数覆盖 head_size |
| `end-head-size` | (length,length) / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 头部的纵向长度与横向宽度；两端参数覆盖 head_size |
| `line` | shorthand / none | 线条/边框简写：宽度 样式 颜色 |
| `border` | shorthand / none | 线条/边框简写：宽度 样式 颜色 |
| `background-color` | color / none | 背景颜色 |
| `background-image` | paint / none | 按从上到下顺序排列的渐变、图片或纹理 |
| `font` | string / none | 字体简写：可选样式与字重、必需字号和字体族、可选 /行高；声明同时重置这些分项。 |
| `box-shadow` | "none" / none | 逗号分层的盒阴影：x/y 偏移、可选 blur/spread/颜色及 inset；首层在上，声明重置全部阴影分项。 |
| `text-shadow` | "none" / none | 文字阴影 |
| `filter` | "none" / none | 单个 drop-shadow() |
| `box-shadow-blur` | length-list / CSS lengths; px uses layout_dpi | 四级工作草案：模糊半径，保留已有层 |
| `box-shadow-spread` | length-list / CSS lengths; px uses layout_dpi | 四级工作草案：可正可负的扩散 |
| `box-shadow-offset` | offset-list / CSS lengths; px uses layout_dpi | 四级工作草案：偏移控制阴影层数 |
| `box-shadow-color` | color-list / none | 四级工作草案：阴影颜色 |
| `box-shadow-position` | "inset" \| "outset" / none | 四级工作草案：内外阴影 |
| `animation` | motion / none | 动画简写：名称、时长、缓动、延迟、次数、方向、填充模式和播放状态；逗号分隔多段动画。 |
| `animation-name` | motion / none | @keyframes 名称列表；none 不运行动画。 |
| `animation-duration` | motion / none | 每轮时长，非负 s/ms；默认 0s，只有效果类可能仍不播放。 |
| `animation-delay` | motion / none | 相对动作起点的 s/ms 延迟；负值从动画中途开始。 |
| `animation-timing-function` | motion / none | linear、ease 系列、cubic-bezier() 或 steps()；控制关键帧之间的进度。 |
| `animation-iteration-count` | motion / none | 非负次数，可为小数或 infinite；无限动画需有限步骤窗口。 |
| `animation-direction` | motion / none | normal、reverse、alternate、alternate-reverse；指定各轮播放方向。 |
| `animation-fill-mode` | motion / none | none、forwards、backwards、both；控制播放区间外的动画值。 |
| `animation-play-state` | motion / none | running 或 paused；暂停动作需有限步骤窗口。 |
| `transform` | motion / none | 动画变换函数列表；顺序影响结果，不改变静态布局及锚点。 |
| `transform-origin` | motion / none | 动画变换原点；百分比相对未变换布局框。 |
| `backface-visibility` | motion / none | visible 或 hidden；三维翻转时是否绘制背面。 |
| `visibility` | motion / none | visible 或 hidden；改变动画可见性，不重排布局。 |
| `-laymesh-transition` | text / none | 进入此页的 GL Transitions 效果名；none 直接切换。 |
| `-laymesh-transition-duration` | text / none | 页间转场时长，ms 或 s。 |
| `-laymesh-transition-timing-function` | text / none | 页间转场缓动，支持 cubic-bezier() 和 steps()。 |
| `background-position` | string / none | 逐层背景位置 |
| `background-size` | string / none | 逐层背景尺寸，支持 auto/cover/contain |
| `background-repeat` | string / none | 逐层平铺，支持 repeat/no-repeat/space/round |
| `three-d` | three_d / none | 对象级三维外观 |

## 几何视图类型

[锚点与路径查询](anchors.zh-CN.md)

<section class="api-entry" data-search="instance">

### instance

已放置实例的明确几何视图。

| 选取 | 类型 |
| --- | --- |
| `top_left` | `anchor` |
| `top_center` | `anchor` |
| `top_right` | `anchor` |
| `middle_left` | `anchor` |
| `center` | `anchor` |
| `middle_right` | `anchor` |
| `bottom_left` | `anchor` |
| `bottom_center` | `anchor` |
| `bottom_right` | `anchor` |
| `bounds` | `bounds` |
| `path` | `geometry_path` |
| `ink` | `ink` |
| `plot_area` | `component` |
| `axes` | `axes` |
| `centerline` | `geometry_path` |
| `width` | `number` |
| `height` | `number` |
| `size` | `list` |
| `start` | `anchor` |
| `end` | `anchor` |
| `plot_top_left` | `anchor` |
| `plot_top_center` | `anchor` |
| `plot_top_right` | `anchor` |
| `plot_middle_left` | `anchor` |
| `plot_center` | `anchor` |
| `plot_middle_right` | `anchor` |
| `plot_bottom_left` | `anchor` |
| `plot_bottom_center` | `anchor` |
| `plot_bottom_right` | `anchor` |
| `data(...)` | `anchor` |
| `axis(...)` | `anchor` |
| `play(...)` | `null` |

</section>

<section class="api-entry" data-search="component">

### component

图表部件的布局框。

| 选取 | 类型 |
| --- | --- |
| `top_left` | `anchor` |
| `top_center` | `anchor` |
| `top_right` | `anchor` |
| `middle_left` | `anchor` |
| `center` | `anchor` |
| `middle_right` | `anchor` |
| `bottom_left` | `anchor` |
| `bottom_center` | `anchor` |
| `bottom_right` | `anchor` |
| `bounds` | `bounds` |

</section>

<section class="api-entry" data-search="bounds">

### bounds

不计描边的布局框；path.bounds / ink.bounds 则是相应几何的紧致外接框。角点不保证位于图形上。

| 选取 | 类型 |
| --- | --- |
| `top_left` | `anchor` |
| `top_center` | `anchor` |
| `top_right` | `anchor` |
| `middle_left` | `anchor` |
| `center` | `anchor` |
| `middle_right` | `anchor` |
| `bottom_left` | `anchor` |
| `bottom_center` | `anchor` |
| `bottom_right` | `anchor` |
| `width` | `length` |
| `height` | `length` |

</section>

<section class="api-entry" data-search="ink">

### ink

填充与描边区域，包含端帽、虚线和箭头头部。

| 选取 | 类型 |
| --- | --- |
| `bounds` | `bounds` |
| `boundary` | `geometry_path` |

</section>

<section class="api-entry" data-search="geometry_path">

### geometry_path

原始矢量路径；索引遵循源几何定义。

九点简写对应 `bounds`。要取得曲线上的点，应使用几何查询。`controls` 与 `at(t=...)` 要求先选择一个源码段。

| 选取 | 类型 |
| --- | --- |
| `top_left` | `anchor` |
| `top_center` | `anchor` |
| `top_right` | `anchor` |
| `middle_left` | `anchor` |
| `center` | `anchor` |
| `middle_right` | `anchor` |
| `bottom_left` | `anchor` |
| `bottom_center` | `anchor` |
| `bottom_right` | `anchor` |
| `bounds` | `bounds` |
| `path` | `geometry_path` |
| `subpaths` | `paths` |
| `segments` | `segments` |
| `nodes` | `path_nodes` |
| `controls` | `control_nodes` |
| `start` | `path_anchor` |
| `end` | `path_anchor` |
| `length` | `length` |
| `at(...)` | `path_anchor` |
| `nearest(...)` | `anchor_collection` |
| `extrema(...)` | `anchor_collection` |
| `inflections(...)` | `anchor_collection` |
| `corners(...)` | `anchor_collection` |
| `intersections(...)` | `anchor_collection` |
| `between(...)` | `geometry_path` |
| `in_space(...)` | `geometry_path` |

</section>

<section class="api-entry" data-search="axes">

### axes



按轴名索引，例如 `chart.axes["x"]`；数字索引不是轴名。轴必须在图表放置前声明。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `axis_component` |

</section>

<section class="api-entry" data-search="axis_component">

### axis_component

完整轴组件；min/max 为数值范围两端，spine 单独表示轴线。

| 选取 | 类型 |
| --- | --- |
| `top_left` | `anchor` |
| `top_center` | `anchor` |
| `top_right` | `anchor` |
| `middle_left` | `anchor` |
| `center` | `anchor` |
| `middle_right` | `anchor` |
| `bottom_left` | `anchor` |
| `bottom_center` | `anchor` |
| `bottom_right` | `anchor` |
| `bounds` | `bounds` |
| `spine` | `geometry_path` |
| `label` | `component` |
| `exponent` | `component` |
| `ticks` | `components` |
| `min` | `path_anchor` |
| `max` | `path_anchor` |

</section>

<section class="api-entry" data-search="paths">

### paths



按源码顺序索引原始子路径。连续遍历前先选一条，包括 `start`、`end`、`nodes`、`segments`、`at` 和 `between`。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `geometry_path` |

</section>

<section class="api-entry" data-search="segments">

### segments



索引原始源码段，与渲染细分数量无关。选中段后，`at(t=...)` 使用原始参数，`controls` 提供其控制点。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `geometry_path` |

</section>

<section class="api-entry" data-search="components">

### components



按轴组件的刻度顺序索引刻度标签，例如 `chart.axes["x"].ticks[0].bounds`。每个部件具有自身布局框的九点锚点。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `component` |

</section>

<section class="api-entry" data-search="path_nodes">

### path_nodes



索引原始连接节点；贝塞尔控制点属于 `controls`。尖角节点查询方向前须使用 `with_side(...)`。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `path_anchor` |

</section>

<section class="api-entry" data-search="control_nodes">

### control_nodes



索引所选曲线段的原始控制点。这些位置锚点通常不在曲线上，不提供路径切线。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `anchor` |

</section>

<section class="api-entry" data-search="anchor_collection">

### anchor_collection

搜索候选集合；即使只有一个结果也必须显式索引。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `path_anchor` |

</section>

<section class="api-entry" data-search="anchor">

### anchor



`x` 与 `y` 是当前容器中的物理位置。读取它们用于数值坐标或偏移；`target` 接受锚点对象本身。

| 选取 | 类型 |
| --- | --- |
| `x` | `length` |
| `y` | `length` |

</section>

<section class="api-entry" data-search="path_anchor">

### path_anchor

路径位置及其切线、左法线；尖角方向必须明确选择。

| 选取 | 类型 |
| --- | --- |
| `x` | `length` |
| `y` | `length` |
| `tangent` | `vector` |
| `normal` | `vector` |
| `tangent_angle` | `angle` |
| `with_side(...)` | `path_anchor` |

</section>

<section class="api-entry" data-search="vector">

### vector



两个无量纲分量：`[0]` 为水平分量、`[1]` 为竖直分量。切线与法线方向在实例变换后归一化，乘以长度可得到物理偏移。

| 选取 | 类型 |
| --- | --- |
| `[i]` | `number` |

</section>

<section class="api-entry" data-search="step">

### step

演示步骤

| 选取 | 类型 |
| --- | --- |
| `animate(...)` | `null` |
| `play(...)` | `null` |

</section>

<section class="api-entry" data-search="canvas">

### canvas

物理画布容器；支持放置素材、创建动画步骤及通过 slots(...) 扩展只读版心插槽。

| 选取 | 类型 |
| --- | --- |
| `width` | `number` |
| `height` | `number` |
| `size` | `list` |
| `top_left` | `anchor` |
| `top_center` | `anchor` |
| `top_right` | `anchor` |
| `middle_left` | `anchor` |
| `center` | `anchor` |
| `middle_right` | `anchor` |
| `bottom_left` | `anchor` |
| `bottom_center` | `anchor` |
| `bottom_right` | `anchor` |
| `bounds` | `bounds` |
| `path` | `geometry_path` |
| `ink` | `ink` |
| `add(...)` | `instance` |
| `fuse(...)` | `instance` |
| `step(...)` | `step` |
| `slots(...)` | `canvas` |
| `play(...)` | `null` |

</section>

<section class="api-entry" data-search="group">

### group

带局部坐标系的可复用组合容器；放置前可通过 add/fuse 装配子元素并读取当前尺寸。

| 选取 | 类型 |
| --- | --- |
| `width` | `number` |
| `height` | `number` |
| `size` | `list` |
| `top_left` | `anchor` |
| `bounds` | `bounds` |
| `add(...)` | `instance` |
| `fuse(...)` | `instance` |

</section>

## 值类型

<section class="api-entry" data-search="dict">

### dict

按插入顺序排列的值字典；赋值复制。

| 选取 | 类型 |
| --- | --- |
| `keys(...)` | `list` |
| `values(...)` | `list` |
| `items(...)` | `list` |
| `get(...)` | `value` |
| `update(...)` | `dict` |
| `set(...)` | `dict` |
| `[key]` | `value` |

</section>

<section class="api-entry" data-search="cmap">

### cmap

不可变命名配色。

| 选取 | 类型 |
| --- | --- |
| `name` | `string` |
| `category` | `string` |
| `sample(...)` | `color` |
| `colors(...)` | `list` |
| `reversed(...)` | `cmap` |

</section>

<section class="api-entry" data-search="document">

### document

有序页面编排。

| 选取 | 类型 |
| --- | --- |
| `name` | `string` |
| `pages` | `list` |
| `meta` | `dict` |
| `add(...)` | `page` |
| `play(...)` | `null` |

</section>

<section class="api-entry" data-search="page">

### page

独立页面引用。

| 选取 | 类型 |
| --- | --- |
| `id` | `string` |
| `name` | `string` |
| `src` | `string` |
| `meta` | `dict` |

</section>

<section class="api-entry" data-search="context">

### context

只读内置编译上下文，提供模块入口判断、页面信息与文档元信息；所有字段均确定性可复现。

| 选取 | 类型 |
| --- | --- |
| `is_main` | `bool` |
| `in_document` | `bool` |
| `page` | `page_context` |
| `doc` | `doc_context` |

</section>

<section class="api-entry" data-search="page_context">

### page_context

当前页面的只读上下文（独立编译 .lay 时默认单页：number=1, index=0, total=1）。

| 选取 | 类型 |
| --- | --- |
| `number` | `number` |
| `index` | `number` |
| `total` | `number` |
| `progress` | `number` |
| `is_first` | `bool` |
| `is_last` | `bool` |
| `id` | `string` |
| `name` | `string` |
| `meta` | `dict` |

</section>

<section class="api-entry" data-search="doc_context">

### doc_context

所属 .laydoc 文档的只读上下文（独立编译 .lay 时为空名称与空字典）。

| 选取 | 类型 |
| --- | --- |
| `name` | `string` |
| `meta` | `dict` |

</section>

<section class="api-entry" data-search="list">

### list

不可变有序列表；追加或替换元素返回新列表。

| 选取 | 类型 |
| --- | --- |
| `append(...)` | `list` |
| `set(...)` | `list` |
| `[key]` | `value` |

</section>

<section class="api-entry" data-search="table">

### table

按列名索引的只读数据表。

| 选取 | 类型 |
| --- | --- |
| `keys(...)` | `list` |
| `values(...)` | `list` |
| `items(...)` | `list` |
| `get(...)` | `value` |
| `[key]` | `list` |

</section>

<section class="api-entry" data-search="string">

### string

不可变 UTF-8 文本字符串（普通字符串支持 $...$ 行内公式，r"..." 为原始字符串）。

| 选取 | 类型 |
| --- | --- |
| `[key]` | `string` |

</section>

<section class="api-entry" data-search="number">

### number

标量或带物理单位的数值（几何长度、点、角度、时间）。

| 选取 | 类型 |
| --- | --- |

</section>

<section class="api-entry" data-search="bool">

### bool

布尔值 true 或 false。

| 选取 | 类型 |
| --- | --- |

</section>

<section class="api-entry" data-search="color">

### color

不可变颜色值。

| 选取 | 类型 |
| --- | --- |

</section>

<section class="api-entry" data-search="null">

### null

空值 null。

| 选取 | 类型 |
| --- | --- |

</section>
