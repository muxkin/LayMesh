# Strings and mathematical formulas

formula accepts LaTeX without dollar delimiters. Raw strings preserve backslashes. inline fits text lines; display uses standalone layout. math_font=ratex_katex is a predefined string alias.

<!-- example:examples/manual/formula.lay -->

```lay
# Minimal complete example: formula
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(formula(r"E=mc^2",style=display,font_size=16pt,math_font=ratex_katex),offset=(8mm,8mm))
```

![formula.lay preview](../../site/media/manual-formula-960.webp)

Source · [formula.lay](../../examples/manual/formula.lay)

<!-- /example -->

text(spans=[...]) combines spans and formulas. Embedded $...$ in ordinary text differs from explicit formula input; use raw/formatted strings deliberately when backslashes or substitutions are involved.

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

![display-formula.lay preview](../../site/media/gallery-typography-display-formula-960.webp)

Source · [display-formula.lay](../../examples/gallery/typography/display-formula.lay)

<!-- /example -->

The math engine rejects external resources, require and custom macros. Legacy mathjax font names warn and map to the current default. Formula colors support the same spaces as ordinary text.

## Ordinary and raw text

```lay
page = canvas(size=(150, 100))
page.add(text("Energy $E=mc^2$", font_size=10), offset=(5, 5))
page.add(text(r"Literal $E=mc^2$"), offset=(5, 20))
page.add(formula(r"\frac{a}{b}", font_size=12), offset=(5, 35))
```

Write LaTeX backslashes directly inside math, for example `axis(label="$\frac{\Delta E}{k_B T}$")`. Single, double and triple-quoted multiline strings are supported. The `r` prefix preserves raw text and disables automatic math; explicit `formula(r"…")` still renders math. Resource paths never undergo math detection.

## Markdown and wrapping

Write multiline content inside triple quotes. When the first line is empty, `md` removes the common indentation of nonblank lines and keeps relative indentation for lists and code blocks.

```lay
page = canvas(size=(160mm,90mm))
body = md(
    '''
    # Title
    Body
    '''
)
page.add(body, offset=(10mm,10mm))
```

`text("Title", font_width=80%)` scales glyphs and advances horizontally while keeping height and math unchanged. Both `md` and `span` accept the same option. A percentage is a unitless ratio, so `80%` equals `0.8`. Set `size=(80mm, auto)` to control wrapping. Both options can be combined. PPTX exports scaled runs as vector outlines and keeps ordinary text editable.

[Run the Markdown example](../../examples/manual/md.lay). Use `md("**Evidence** and $x^2$", size=(70mm, auto))` for headings, paragraphs, bold or italic text, quotes, ordered or unordered lists, code and inline or display math. A blank line separates paragraphs. A single Markdown soft break becomes a space. In a raw string, Markdown still interprets math delimiters. Backticks protect literal dollar signs. Links keep their label and HTML appears as text. Place images separately. List markers are text, and tables have no special layout.

Use `text("Title", size=(80mm, auto), align=distributed)` to spread a label across 80 mm. This also works with `md`. Each line, including the last, shares the available space equally between grapheme clusters without stretching glyphs. Inline formulas stay intact. A single cluster is centered. Without a fixed width, spacing stays natural. Normal wrapping and overflow warnings still apply. The target width measures advances, so the visible ink may have small side bearings.

PPTX uses fixed character spacing and explicit line breaks. Ordinary text remains editable. Re-export after changing the character count to fit the line again.

Both `text` and `md` accept `linebreak=greedy` (default) or `linebreak=optimized`. The latter minimizes the sum of squared unused widths per paragraph, including the final line. It respects Unicode break opportunities and uses the greedy grapheme fallback for an unbreakable token that cannot fit. With `align=justify`, wrapped CJK lines, including those mixed with Latin text, can use legal inter-character gaps. Paragraph endings retain natural spacing.

A fixed frame keeps its specified geometry. Excess width or height produces `W_TEXT_OVERFLOW` with actual dimensions in mm. Text can draw outside the box. The engine preserves type size and content. Use an automatic height to anchor subsequent material to the full height.

## Interpolation

```lay fragment
score = 0.975
label = f"Fit: $R^2={score:.3f}$"
literal = rf"Score {score:.2%}; literal $R^2$"
```

Braces accept DSL expressions. Numeric formatting supports common `f`, `e`, `g`, `%`, `d`, precision, signs and alignment. `{{` and `}}` produce literal braces. `rf` interpolates without automatic math. Interpolation executes neither Python nor JavaScript.

## Mixed content and inheritance

In `text(spans=[span("Ratio: "), formula(r"\frac{a}{b}")], font_size=12, color="#245447")`, a formula without an explicit size or color inherits those of its text. An explicit span font list replaces its parent's list. By default, math uses the KaTeX formula fonts embedded by RaTeX; `font_family` controls ordinary text.

SVG/PDF formulas are vectors; SVG metadata retains LaTeX source. Formula errors carry source locations. RaTeX limitations apply: custom macro definitions and external-resource commands are unavailable. Python `{{name}}` binding applies only outside DSL strings and comments, so it does not replace these f-string contents.

[Fonts](fonts.en.md) · [Parameters](interface-reference.en.md) · [Editors](editors.en.md)

## OpenType math fonts (experimental)

`math_font` also accepts an installed OpenType math font name or a font file path:

```lay fragment
page=canvas(size=(100mm,50mm))
page.add(formula(r"\frac{a}{b}+\bm{\alpha}",math_font="XITS Math",font_size=16pt))
```

For reproducibility, use a file such as `math_font="./fonts/XITSMath-Regular.otf"`. Paths belong to the defining module or LCSS stylesheet. The property inherits through canvas, text, span, and plot styles, including automatic `$...$` math. Browser hosts must load the font bytes first. The backend reads glyph metrics, math constants, italic corrections, and stretch constructions from the selected font and exports vector outlines.

The current implementation covers mhchem `ce/pu`, `prooftree`, labelled arrows, `middle`, aligned equations/tags, array rules, overlap, braces, cancellation, and the ordinary math constructions. Missing glyphs use vector boxes and emit `W_FONT`, preserving the rest of the formula. Unavailable fonts or missing MATH tables return `E_MATH_FONT`; selected math faces never silently substitute another font. `mathcal` and `mathscr` currently share the Unicode script alphabet. The standalone XITS bold face has incomplete stretch coverage; regular XITS Math supports `mathbf`, `boldsymbol`, and `bm`. Horizontal arrows without valid assemblies extend the shaft region of the selected font's native outline; other finite constructions use their largest native variant. Use raw DSL strings for LaTeX, especially when chemistry contains embedded `$...$` math.

Outer `font_weight=700` bolds surrounding plain text only—it **does not bold math glyphs**. Inside math, use `\bm{...}` for bold italic variables and `\mathbf{...}` for bold upright letters/digits (wrapping `\mathrm{Cu}` inside `\bm{...}` stays regular weight; write `\bm{x}_{\mathbf{Cu}}` instead). Inner math alphabet commands override outer ones: `\mathbf{\mathcal A}` selects script A, while `\mathcal{\mathbf A}` selects bold roman A. Script shapes and stroke weights vary with the selected font.

OpenType chemical bonds `~`, `~-`, `~--`, `~=`, and `-~-` use a compound construction based on the selected font's minus outline. Solid and dashed rows share their ink endpoints and thickness, and inherit the surrounding math size, script style and color. The geometry tests check endpoints directly, including bonds inside superscripts, nested subscripts and fractions.

See the [editable comparison and verification instructions](../../experiments/opentype-math/README.md). The default remains `ratex-katex`; legacy `mathjax-*` names retain their compatibility mapping.

Formula text uses `font_family`; mathematical symbols use `math_font`:

```lay fragment
page=canvas(size=(140mm,50mm),math_font="XITS Math",font_family=["Noto Serif","Noto Serif CJK SC"])
page.add(formula(r"\text{你好，世界！}\quad E=mc^2",font_size=16pt))
```

`math_text_fallback=true` is the default. Text in `\text`, scripts, chemical
arrow annotations and proof trees is selected, shaped and measured before math
placement. Runs retain ligatures, combining marks and bidirectional ordering,
and export as vector outlines. `\textbf` and `\textit` select actual body-font
styles; absent styles warn, and missing glyphs use vector boxes with `W_FONT`. Mathematical bold
continues to use `\mathbf` / `\bm`.

Explicit text font lists are ordered and do not add system fonts implicitly.
Paths are supported; native hosts can also use system families, while browser
hosts must supply font files first. `math_text_fallback=false` disables body
text fallback for math-font coverage checks. Every backend uses the same vector
box for missing glyphs, including when an explicit text font list is exhausted.
The box participates in layout and scales with scripts; `W_FONT` identifies
the missing Unicode codepoints. Available glyphs and formula structure remain
visible. Color bitmap emoji without exportable outlines also use boxes.
