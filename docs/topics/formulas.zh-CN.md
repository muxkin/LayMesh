# 字符串与数学公式

formula 接受不带美元定界符的 LaTeX 源码。使用 raw 字符串保留反斜杠；inline 适合文字行内，display 使用独立公式布局。math_font=ratex_katex 是内置字符串别名。

<!-- example:examples/manual/formula.lay -->

```lay
# Minimal complete example: formula
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(formula(r"E=mc^2",style=display,font_size=16pt,math_font=ratex_katex),offset=(8mm,8mm))
```

![formula.lay 渲染结果](../../site/media/manual-formula-960.webp)

源码 · [formula.lay](../../examples/manual/formula.lay)

<!-- /example -->

text(spans=[...]) 可组合 span 和 formula。普通文本中的 $...$ 与显式 formula 的前提不同：对控制反斜杠或格式化表达式有要求时使用 r/f 字符串，避免源码被二次解释。

<!-- example:examples/gallery/typography/display-formula.lay -->

```lay
# Gallery: typography / display-formula
page = canvas(name="Display formula", size=(120 mm, 80 mm), background="#f7f9fc")
font = "DejaVu Sans"
heading = text(content="Display formula", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
equation = formula(source=r"\int_0^1 x^2\,dx=\frac{1}{3}",
                   font_size=22 pt, style=display)
page.add(equation, anchor=center, target=page.center)
# END DEMO
```

![display-formula.lay 渲染结果](../../site/media/gallery-typography-display-formula-960.webp)

源码 · [display-formula.lay](../../examples/gallery/typography/display-formula.lay)

<!-- /example -->

公式引擎不接受外部资源、require 或自定义宏。旧 mathjax 字体名产生兼容警告，映射到当前默认字体。颜色支持所有当前颜色空间，与普通文字一致。

## 普通文字与原始字符串

```lay
page = canvas(size=(150, 100))
page.add(text("能量 $E=mc^2$", font_size=10), offset=(5, 5))
page.add(text(r"这里原样显示 $E=mc^2$"), offset=(5, 20))
page.add(formula(r"\frac{a}{b}", font_size=12), offset=(5, 35))
```

数学区域内直接书写 LaTeX 反斜杠，例如 `axis(label="$\frac{\Delta E}{k_B T}$")`。普通字符串支持单、双引号以及三引号多行字符串。`r` 保留原始文字并关闭自动公式识别；显式 `formula(r"…")` 始终渲染公式。资源路径不进行公式识别。

## Markdown 与段落换行

多行内容可以直接写在三引号里。首行留空时，`md` 会去掉所有非空行共有的缩进，保留列表和代码块的相对缩进。

```lay
page = canvas(size=(160mm,90mm))
body = md(
    '''
    # 标题
    正文
    '''
)
page.add(body, offset=(10mm,10mm))
```

`text("标题", font_width=80%)` 只把字形和字距横向缩到原来的 80%，字高和公式保持不变。`md` 和 `span` 也接受这个参数。百分比是无单位比例，`80%` 等于 `0.8`。要控制换行宽度，用 `size=(80mm, auto)`。两者可以同时使用。PPTX 将自定义字宽的文字片段转为矢量轮廓，普通文字仍可编辑。

[运行 Markdown 示例](../../examples/manual/md.lay)。用 `md("**证据** 与 $x^2$", size=(70mm, auto))` 排版标题、正文、粗斜体、引用、有序和无序列表、代码及行内或独立公式。空行分段，Markdown 软换行转为空格。原始字符串仍按 Markdown 解析数学定界符，反引号内的美元符号按字面保留。链接保留标签，HTML 按原文显示。图片请单独放置。列表标记是文本，表格尚无专门排版。

`text` 和 `md` 支持 `linebreak=greedy`（默认）和 `linebreak=optimized`。后者以段落为单位，在 Unicode 合法断点中最小化各行剩余宽度的平方和，含末行。若单个不可断开的词比整行更宽，该段回到逐行排版，按字素处理。使用 `align=justify` 时，中日韩文字（含中英混排）可以在合法断点间分配空白，段尾保留自然间距。

用 `text("材料数据提取", size=(80mm, auto), align=distributed)` 将标题分散对齐到 80 mm。`md` 也支持。每行在字素之间均分剩余宽度，单行、手动换行和段尾都生效。字形不拉伸，行内公式作为一个整体。单个字素居中。没有指定宽度时保留自然间距。宽度不足时仍按原规则换行，无法容纳的内容保留并警告。目标宽度按排版进宽计算，字形边缘可能留有少量空白。

PPTX 用固定字距和显式换行保留分散对齐。普通文字可编辑，修改字数后需要重新排版才能再次填满指定宽度。

指定宽高后，布局框保持原尺寸。文字超出时发出 `W_TEXT_OVERFLOW`，给出以 mm 计的实际尺寸和溢出量。内容可以绘制到框外，字号及原文保留。若要让后续素材按全文高度定位，可将高度设为 `auto`。

## 插值

```lay fragment
score = 0.975
label = f"拟合结果：$R^2={score:.3f}$"
literal = rf"结果 {score:.2%}；原样显示 $R^2$"
```

花括号中可使用 DSL 表达式。数值格式支持常用的 `f`、`e`、`g`、`%`、`d`、精度、符号及对齐；`{{` 和 `}}` 表示字面花括号。`rf` 插值但不自动渲染公式。插值不会执行 Python 或 JavaScript。

## 混排与继承

`text(spans=[span("比例："), formula(r"\frac{a}{b}")], font_size=12, color="#245447")` 中未指定字号和颜色的公式继承周围文字。局部 `span` 的字体列表覆盖父列表，未指定时继承。数学字体默认使用 RaTeX 的 KaTeX 公式字体；`font_family` 控制正文，不能替代数学字体包。

SVG/PDF 中公式为矢量图形，SVG 元数据保留 LaTeX 源码。公式错误会带文件和位置；自动公式受 RaTeX 支持范围限制，自定义宏定义及外部资源命令不可用。Python `{{变量}}` 仅在 DSL 字符串和注释之外绑定，不会替换本节的 f 字符串内容。

[文字与字体](fonts.zh-CN.md) · [参数参考](interface-reference.zh-CN.md) · [编辑器](editors.zh-CN.md)

## OpenType 数学字体（实验）

`math_font` 现在可指定带 OpenType MATH 表的已安装字体名称或字体文件路径，例如：

```lay fragment
page=canvas(size=(100mm,50mm))
page.add(formula(r"\frac{a}{b}+\bm{\alpha}",math_font="XITS Math",font_size=16pt))
```

也可写 `math_font="./fonts/XITSMath-Regular.otf"`；路径相对于定义公式的模块，LCSS 中的路径相对于样式表。该属性可从画布、文字、span 和图表样式继承，适用于显式公式和 `$...$` 自动公式。浏览器需先加载对应字体文件。字体度量、数学间距、斜体修正和伸缩字形均来自所选字体；导出继续使用矢量路径。

当前实现已覆盖化学 `ce/pu`、证明树 `prooftree`、带标签箭头、`middle`、对齐与编号、数组横竖线、重叠排版、括注、取消线等构造。字体缺字统一使用矢量方框占位，并以 `W_FONT` 标出缺失码点，公式其余部分继续排版和导出；字体不可用或缺少 MATH 表返回 `E_MATH_FONT`。`mathcal` 和 `mathscr` 暂时使用同一 Unicode 花体字母表。XITS 独立粗体文件的伸缩字形覆盖不完整；常规 XITS Math 可使用 `mathbf`、`boldsymbol` 和 `bm`。箭头缺少有效拼接构造时，延长所选字体原生轮廓的箭杆区域；其他无拼接构造的符号使用最大的原生变体。LaTeX 源码建议使用原始字符串，尤其是化学表达式内部包含 `$...$` 时。

外层的 `font_weight=700` 只加粗普通正文，**不会加粗公式符号**；在公式内使用 `\bm{...}` 写粗斜体变量、`\mathbf{...}` 写粗正体字母和数字（注意外层 `\bm{...}` 不会把内层 `\mathrm{Cu}` 变粗，应写为 `\bm{x}_{\mathbf{Cu}}`）。数学字体命令由内层命令覆盖：`\mathbf{\mathcal A}` 选择花体 A，`\mathcal{\mathbf A}` 选择粗体正体 A。不同字体的花体造型与笔画粗细会不同。

OpenType 化学键 `~`、`~-`、`~--`、`~=`、`-~-` 按整体构造排版，以所选字体的减号轮廓确定宽度和线厚。实线与虚线共用左右端点，并继承当前字号、上下标层级和颜色。几何测试直接检查轮廓端点，也覆盖上标、嵌套下标和分数中的化学键。

[可编辑对照图和验证说明](../../experiments/opentype-math/README.md)。默认值仍为 `ratex-katex`，旧 `mathjax-*` 名称保留兼容映射。

公式中的正文文本使用 `font_family`，数学符号使用 `math_font`。例如：

```lay fragment
page=canvas(size=(140mm,50mm),math_font="XITS Math",font_family=["Noto Serif","Noto Serif CJK SC"])
page.add(formula(r"\text{你好，世界！}\quad E=mc^2",font_size=16pt))
```

默认启用 `math_text_fallback=true`。`\text`、中文上下标、化学箭头说明和证明树中的文本在数学排版前完成字体选择、Unicode 塑形和真实尺寸测量，保留连字、结合音标和双向文字；导出文本字形为矢量轮廓。`\textbf`、`\textit` 可选用对应正文字体字重和斜体，缺少对应字形使用方框占位，缺少对应样式发出警告。数学粗体仍用 `\mathbf` / `\bm`。

正文列表按顺序匹配，显式列表不会偷偷加入系统字体。可使用字体路径；原生主机也可匹配系统字体，浏览器主机须先提供字体文件。`math_text_fallback=false` 禁用正文回退，用于检查数学字体自身的覆盖；所有公式字体的缺字策略一致：使用矢量方框替代，并发出 `W_FONT` 警告；显式正文字体列表耗尽时也保留公式。方框参与排版并随上下标缩放，已有字形与公式结构继续显示。没有可导出轮廓的彩色位图 emoji 同样使用方框。
