# Public API reference

The compiler, completions and language-server hover use the same API registry. Follow each example link for a runnable program.

<!-- api-filter -->

<!-- api-directory -->

## Predefined string variables

Names below are ordinary string variables, available without declarations. User bindings take priority; the equivalent quoted value remains legal. Contextual meaning belongs to parameter documentation, not variable hover.

| Variable | Type | String value |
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

<section class="api-entry" data-search="document Create a .laydoc document; doc.add(page) determines page order. name transition meta">

<a id="document"></a>

## `document`

<!-- api-page:document -->

Create a .laydoc document; doc.add(page) determines page order.

Returns: A document handle that accepts pages via doc.add(page).

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Document name | "Untitled" |
| `transition` | transition\|string | Entering transition; page overrides document default, none disables, omitted inherits LCSS | — |
| `meta` | dict | Pure-data metadata dictionary exposed to every page via ctx.doc.meta (strings, numbers, booleans, null, colors, lists, and nested dicts) | — |

Runnable example · [document.laydoc](../../examples/manual/document.laydoc)

</section>

<section class="api-entry" data-search="page Reference an independent .lay page; compilation and asset paths belong to that page. src id name transition meta">

<a id="page"></a>

## `page`

<!-- api-page:page -->

Reference an independent .lay page; compilation and asset paths belong to that page.

Returns: A standalone page reference for document.add(page).

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local .lay path relative to the calling file | — |
| `id` | string | Stable unique page ID; defaults to the file stem | — |
| `name` | string | Display name; defaults to id | — |
| `transition` | transition\|string | Entering transition; page overrides document default, none disables, omitted inherits LCSS | — |
| `meta` | dict | Pure-data metadata dictionary exposed to this page via ctx.page.meta (strings, numbers, booleans, null, colors, lists, and nested dicts) | — |

Runnable example · [page.laydoc](../../examples/manual/page.laydoc)

</section>

<section class="api-entry" data-search="transition Configure a GL Transitions page transition; texture paths are relative to this declaration. name duration easing params textures">

<a id="transition"></a>

## `transition`

<!-- api-page:transition -->

Configure a GL Transitions page transition; texture paths are relative to this declaration.

Returns: A reusable page-transition descriptor for document or page.

Required: `name`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Effect name or none | — |
| `duration` | time | Duration in ms or s | 700ms |
| `easing` | string | Easing | "ease-in-out" |
| `params` | dict | Effect parameters in kebab-case | {} |
| `textures` | dict | Extra texture relative paths | {} |

Runnable example · [transition.laydoc](../../examples/manual/transition.laydoc)

</section>

<section class="api-entry" data-search="document.add Append a page reference with a unique ID. Configure transitions with document/page transition parameters. page">

<a id="document-add"></a>

## `document.add`

<!-- api-page:document.add -->

Append a page reference with a unique ID. Configure transitions with document/page transition parameters.

Returns: The appended page reference.

Positional parameters: `page`.

Required: `page`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `page` | page | Independent page reference | — |

Runnable example · [document-add.laydoc](../../examples/manual/document-add.laydoc)

</section>

<section class="api-entry" data-search="canvas Create a page with physical dimensions, a background and a default geometry unit. Place material with add. Unitless geometry initially uses mm; font sizes and line widths use pt. name size unit layout_dpi stylesheet class background font_family math_font math_text_fallback font_size font_weight font_style color line_height">

<a id="canvas"></a>

## `canvas`

<!-- api-page:canvas -->

Create a page with physical dimensions, a background and a default geometry unit. Place material with add. Unitless geometry initially uses mm; font sizes and line widths use pt.

Returns: A page that accepts placed material.

Required: `size`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Canvas title or unique named-axis identifier | "Untitled" |
| `size` | (length, length) / canvas unit | Page (width,height); both lengths must be positive; auto is unsupported | — |
| `unit` | "mm" \| "cm" \| "in" \| "inch" \| "pt" \| "px" | Default unit for bare geometry lengths; excludes data and typography<br>`mm`: Millimeters<br>`cm`: Centimeters<br>`in`: Inches<br>`inch`: Inches<br>`pt`: Points, 1/72 inch<br>`px`: Layout pixels converted using layout_dpi | mm |
| `layout_dpi` | number | Conversion between px and physical lengths; independent of export DPI | 96 |
| `stylesheet` | string \| string[] | .lcss path or ordered list of paths | — |
| `class` | string | Space-separated LCSS class names | "" |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex (inherit) |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |

Runnable example · [canvas.lay](../../examples/manual/canvas.lay)

</section>

<section class="api-entry" data-search="image Define reusable image material from a local file. add controls size, crop and contain/cover/stretch fitting; paths resolve relative to the defining file. Accepts PNG, JPEG, BMP, WebP, GIF, ICO, PNM, TGA, safe SVG, and single-page unsigned 8/16-bit grayscale/RGB TIFF with optional alpha. GIF and animated WebP use the first frame; 16-bit intensities are not stretched. src size class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="image"></a>

## `image`

<!-- api-page:image -->

Define reusable image material from a local file. add controls size, crop and contain/cover/stretch fitting; paths resolve relative to the defining file. Accepts PNG, JPEG, BMP, WebP, GIF, ICO, PNM, TGA, safe SVG, and single-page unsigned 8/16-bit grayscale/RGB TIFF with optional alpha. GIF and animated WebP use the first frame; 16-bit intensities are not stretched.

Returns: material

Positional parameters: `src`.

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local resource path relative to the defining file | — |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `class` | string | Space-separated LCSS class names | "" |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [image.lay](../../examples/manual/image.lay)

</section>

<section class="api-entry" data-search="text Create text material, recognizing inline mathematics in ordinary strings. Configure font fallback, size, color and a background box. size can constrain wrapping; raw strings disable automatic mathematics. content spans size class font_family math_font math_text_fallback font_size font_width font_weight font_style color line_height align linebreak background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity text_fill text_stroke_color text_stroke_width path warp extrude effects three_d">

<a id="text"></a>

## `text`

<!-- api-page:text -->

Create text material, recognizing inline mathematics in ordinary strings. Configure font fallback, size, color and a background box. size can constrain wrapping; raw strings disable automatic mathematics.

Returns: Reusable text material.

Positional parameters: `content`.

Required: `content / spans`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `content` | string | Text content; $…$ enables math, raw strings disable automatic math | — |
| `spans` | (span \| formula)[] | Ordered span(...) and formula(...) items | — |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `class` | string | Space-separated LCSS class names | "" |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex (inherit) |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 10pt |
| `font_width` | number | Positive horizontal glyph scale. 80% equals 0.8. Height and inline math stay unchanged. | 100% |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `align` | "left" \| "center" \| "right" \| "justify" \| "distributed" | Horizontal text alignment in its frame<br>`left`: Left side or left alignment, according to the parameter<br>`center`: Center alignment<br>`right`: Right side or right alignment, according to the parameter<br>`justify`: Justify except the final line of each paragraph<br>`distributed`: Spread graphemes across each line including the last. Set the width with size=(80mm, auto). | left |
| `linebreak` | "greedy" \| "optimized" | Line breaking per paragraph without changing font size<br>`greedy`: Fill one line at a time<br>`optimized`: Minimize total squared raggedness | greedy |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `text_fill` | paint | 字形填充 / Glyph paint; defaults to color | — |
| `text_stroke_color` | color | 字形描边颜色 / Glyph stroke color | none |
| `text_stroke_width` | length / pt | 字形描边宽度 / Glyph stroke width | 0 |
| `path` | text_path | 沿路径排字 / Text path configuration | — |
| `warp` | text_warp | 字形变形 / Text warp configuration | — |
| `extrude` | text_extrude | 二维矢量挤出 / Vector extrusion | — |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [text.lay](../../examples/manual/text.lay)

</section>

<section class="api-entry" data-search="md Lay out Markdown headings, paragraphs, lists, emphasis, code and math as native text. content size class font_family math_font math_text_fallback font_size font_width font_weight font_style color line_height align linebreak background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity text_fill text_stroke_color text_stroke_width effects">

<a id="md"></a>

## `md`

<!-- api-page:md -->

Lay out Markdown headings, paragraphs, lists, emphasis, code and math as native text.

Returns: Reusable text material.

Positional parameters: `content`.

Required: `content`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `content` | string | Markdown source with inline and display math | — |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `class` | string | Space-separated LCSS class names | "" |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex (inherit) |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 10pt |
| `font_width` | number | Positive horizontal glyph scale. 80% equals 0.8. Height and inline math stay unchanged. | 100% |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `align` | "left" \| "center" \| "right" \| "justify" \| "distributed" | Horizontal text alignment in its frame<br>`left`: Left side or left alignment, according to the parameter<br>`center`: Center alignment<br>`right`: Right side or right alignment, according to the parameter<br>`justify`: Justify except the final line of each paragraph<br>`distributed`: Spread graphemes across each line including the last. Set the width with size=(80mm, auto). | left |
| `linebreak` | "greedy" \| "optimized" | Line breaking per paragraph without changing font size<br>`greedy`: Fill one line at a time<br>`optimized`: Minimize total squared raggedness | greedy |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `text_fill` | paint | 字形填充 / Glyph paint; defaults to color | — |
| `text_stroke_color` | color | 字形描边颜色 / Glyph stroke color | none |
| `text_stroke_width` | length / pt | 字形描边宽度 / Glyph stroke width | 0 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |

Runnable example · [md.lay](../../examples/manual/md.lay)

</section>

<section class="api-entry" data-search="span Define a run inside text(spans=[...]) with local font/color overrides. A span is not independently placed material. content class font_family math_font math_text_fallback font_size font_width font_weight font_style color text_fill text_stroke_color text_stroke_width">

<a id="span"></a>

## `span`

<!-- api-page:span -->

Define a run inside text(spans=[...]) with local font/color overrides. A span is not independently placed material.

Returns: value

Positional parameters: `content`.

Required: `content`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `content` | string | Text content; $…$ enables math, raw strings disable automatic math | — |
| `class` | string | Space-separated LCSS class names | "" |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex (inherit) |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `font_width` | number | Positive horizontal glyph scale. 80% equals 0.8. Height and inline math stay unchanged. | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `text_fill` | paint | 字形填充 / Glyph paint; defaults to color | — |
| `text_stroke_color` | color | 字形描边颜色 / Glyph stroke color | none |
| `text_stroke_width` | length / pt | 字形描边宽度 / Glyph stroke width | 0 |

Runnable example · [span.lay](../../examples/manual/span.lay)

</section>

<section class="api-entry" data-search="formula Create formula material from LaTeX without dollar delimiters, or a run in text. Raw strings preserve backslashes; style selects inline/display layout. source class font_size color math_font math_text_fallback style background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects font_family font_weight font_style three_d">

<a id="formula"></a>

## `formula`

<!-- api-page:formula -->

Create formula material from LaTeX without dollar delimiters, or a run in text. Raw strings preserve backslashes; style selects inline/display layout.

Returns: material

Positional parameters: `source`.

Required: `source`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `source` | string | LaTeX formula source without dollar delimiters | — |
| `class` | string | Space-separated LCSS class names | "" |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 10pt (inherit in text) |
| `color` | color | Text color or base series color | #000000 |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `style` | "inline" \| "display" | Style object for plots; inline/display for explicit formulas<br>`inline`: Inline mathematical layout<br>`display`: Display mathematical layout | — |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `font_family` | string \| string[] | Font family, path or ordered fallback list for formula text; math_font controls mathematical symbols. | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 继承 / inherit |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | 继承 / inherit |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [formula.lay](../../examples/manual/formula.lay)

</section>

<section class="api-entry" data-search="rect Create a rectangle material. Set physical dimensions with size, interior paint with fill, the outline with border_*, and rounded corners with border_radius. Place it on the page with add. size class fill fill_rule background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="rect"></a>

## `rect`

<!-- api-page:rect -->

Create a rectangle material. Set physical dimensions with size, interior paint with fill, the outline with border_*, and rounded corners with border_radius. Place it on the page with add.

Returns: Reusable rectangle material.

Required: `size`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | 0.3mm (if border_color is set) |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [rect.lay](../../examples/manual/rect.lay)

</section>

<section class="api-entry" data-search="ellipse Define ellipse material with size=(width,height). fill and border_* control interior and outline; layout corners need not lie on the ellipse. size class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="ellipse"></a>

## `ellipse`

<!-- api-page:ellipse -->

Define ellipse material with size=(width,height). fill and border_* control interior and outline; layout corners need not lie on the ellipse.

Returns: material

Required: `size`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | 0.3mm (if border_color is set) |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [ellipse.lay](../../examples/manual/ellipse.lay)

</section>

<section class="api-entry" data-search="line Create reusable line material. Omit geometry and supply start/end in add, or define dx/dy or length/angle. Placement requires geometry; zero length requires an explicit angle. Supports independent caps and heads. length angle dx dy class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity start_head end_head start_cap end_cap effects three_d">

<a id="line"></a>

## `line`

<!-- api-page:line -->

Create reusable line material. Omit geometry and supply start/end in add, or define dx/dy or length/angle. Placement requires geometry; zero length requires an explicit angle. Supports independent caps and heads.

Returns: material

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `length` | length / canvas unit | Nonnegative line length; mutually exclusive with dx/dy | — |
| `angle` | angle / deg | Local direction: 0 right, 90 down; required explicitly for zero length | 0deg |
| `dx` | length / canvas unit | Horizontal line displacement; requires dy, exclusive with length/angle | — |
| `dy` | length / canvas unit | Vertical line displacement; requires dx, exclusive with length/angle | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | #000000 |
| `line_width` | length / pt | Open-line width; unitless values are pt | 0.3pt |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `start_head` | head | Start head configuration; absent by default | — |
| `end_head` | head | End head configuration; absent by default | — |
| `start_cap` | "butt" \| "round" \| "square" | Independent endpoint cap; inherits line_cap<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits line_cap |
| `end_cap` | "butt" \| "round" \| "square" | Independent endpoint cap; inherits line_cap<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits line_cap |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [line.lay](../../examples/manual/line.lay)

</section>

<section class="api-entry" data-search="group Create a reusable container with local coordinates. Populate it before placement; first placement seals contents and reuse replays internal positioning dependencies. class font_family font_size font_weight font_style color line_height background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects">

<a id="group"></a>

## `group`

<!-- api-page:group -->

Create a reusable container with local coordinates. Populate it before placement; first placement seals contents and reuse replays internal positioning dependencies.

Returns: material

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `class` | string | Space-separated LCSS class names | "" |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |

Runnable example · [group.lay](../../examples/manual/group.lay)

</section>

<section class="api-entry" data-search="path Define a path from original move_to/line_to/quad_to/cubic_to/arc_to/close commands. It may contain multiple subpaths; open subpaths support caps and heads. commands class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity start_head end_head start_cap end_cap effects three_d">

<a id="path"></a>

## `path`

<!-- api-page:path -->

Define a path from original move_to/line_to/quad_to/cubic_to/arc_to/close commands. It may contain multiple subpaths; open subpaths support caps and heads.

Returns: material

Required: `commands`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `commands` | path-command[] | Ordered path commands starting with move_to | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `start_head` | head | Start head configuration; absent by default | — |
| `end_head` | head | End head configuration; absent by default | — |
| `start_cap` | "butt" \| "round" \| "square" | Independent path endpoint cap, inheriting border_cap; internal dash caps are unaffected<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits border_cap |
| `end_cap` | "butt" \| "round" \| "square" | Independent path endpoint cap, inheriting border_cap; internal dash caps are unaffected<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits border_cap |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [path.lay](../../examples/manual/path.lay)

</section>

<section class="api-entry" data-search="polygon Define an automatically closed polygon from at least three points. Node order determines traversal; fill_rule controls self-intersecting fills. points class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="polygon"></a>

## `polygon`

<!-- api-page:polygon -->

Define an automatically closed polygon from at least three points. Node order determines traversal; fill_rule controls self-intersecting fills.

Returns: material

Required: `points`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `points` | value | Point list; star uses an integer corner count, violin uses a KDE sample count | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [polygon.lay](../../examples/manual/polygon.lay)

</section>

<section class="api-entry" data-search="polyline Define an open polyline from at least two points. line_* controls stroke, start_head/end_head locate at logical endpoints, and line_join controls corners. points class fill fill_rule line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity start_head end_head start_cap end_cap effects three_d">

<a id="polyline"></a>

## `polyline`

<!-- api-page:polyline -->

Define an open polyline from at least two points. line_* controls stroke, start_head/end_head locate at logical endpoints, and line_join controls corners.

Returns: material

Required: `points`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `points` | value | Point list; star uses an integer corner count, violin uses a KDE sample count | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `start_head` | head | Start head configuration; absent by default | — |
| `end_head` | head | End head configuration; absent by default | — |
| `start_cap` | "butt" \| "round" \| "square" | Independent endpoint cap; inherits line_cap<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits line_cap |
| `end_cap` | "butt" \| "round" \| "square" | Independent endpoint cap; inherits line_cap<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits line_cap |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [polyline.lay](../../examples/manual/polyline.lay)

</section>

<section class="api-entry" data-search="arc Define an open circular arc with radius/start/end. Page angles point right at 0 and down at 90; caps and heads are supported without closing to a sector. radius start end class fill fill_rule line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity start_head end_head start_cap end_cap effects three_d">

<a id="arc"></a>

## `arc`

<!-- api-page:arc -->

Define an open circular arc with radius/start/end. Page angles point right at 0 and down at 90; caps and heads are supported without closing to a sector.

Returns: material

Required: `radius`, `start`, `end`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `radius` | length / canvas unit | Geometric radius; normalized scalar for radial_gradient | — |
| `start` | value | Arc start angle; normalized start point for linear gradients | — |
| `end` | value | Arc end angle; normalized end point for linear gradients | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `start_head` | head | Start head configuration; absent by default | — |
| `end_head` | head | End head configuration; absent by default | — |
| `start_cap` | "butt" \| "round" \| "square" | Independent endpoint cap; inherits line_cap<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits line_cap |
| `end_cap` | "butt" \| "round" \| "square" | Independent endpoint cap; inherits line_cap<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | inherits line_cap |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arc.lay](../../examples/manual/arc.lay)

</section>

<section class="api-entry" data-search="sector Define a closed sector by radius and endpoint angles. Fill covers the region between center and arc; border_* controls the outline. radius start end class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="sector"></a>

## `sector`

<!-- api-page:sector -->

Define a closed sector by radius and endpoint angles. Fill covers the region between center and arc; border_* controls the outline.

Returns: material

Required: `radius`, `start`, `end`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `radius` | length / canvas unit | Geometric radius; normalized scalar for radial_gradient | — |
| `start` | value | Arc start angle; normalized start point for linear gradients | — |
| `end` | value | Arc end angle; normalized end point for linear gradients | — |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [sector.lay](../../examples/manual/sector.lay)

</section>

<section class="api-entry" data-search="star Define a closed star with point count, outer/inner radii and rotation. inner_radius must be smaller than outer_radius. points outer_radius inner_radius rotation class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="star"></a>

## `star`

<!-- api-page:star -->

Define a closed star with point count, outer/inner radii and rotation. inner_radius must be smaller than outer_radius.

Returns: material

Required: `points`, `outer_radius`, `inner_radius`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `points` | value | Point list; star uses an integer corner count, violin uses a KDE sample count | — |
| `outer_radius` | length / canvas unit | Outer geometric radius | — |
| `inner_radius` | length / canvas unit | Inner geometric radius; physical hole radius for polar plots | 0 |
| `rotation` | value | Rotation about the instance center | 0deg |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [star.lay](../../examples/manual/star.lay)

</section>

<section class="api-entry" data-search="ring Define a ring with a transparent inner hole. inner_radius is smaller than outer_radius; the hole reveals underlying paint rather than covering it with background. outer_radius inner_radius class fill fill_rule border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="ring"></a>

## `ring`

<!-- api-page:ring -->

Define a ring with a transparent inner hole. inner_radius is smaller than outer_radius; the hole reveals underlying paint rather than covering it with background.

Returns: material

Required: `outer_radius`, `inner_radius`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `outer_radius` | length / canvas unit | Outer geometric radius | — |
| `inner_radius` | length / canvas unit | Inner geometric radius; physical hole radius for polar plots | 0 |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [ring.lay](../../examples/manual/ring.lay)

</section>

<section class="api-entry" data-search="box Create a rectangular region configuration for plot_area or crop. box draws nothing by itself; units depend on use, with crop using normalized 0–1 coordinates. offset size">

<a id="box"></a>

## `box`

<!-- api-page:box -->

Create a rectangular region configuration for plot_area or crop. box draws nothing by itself; units depend on use, with crop using normalized 0–1 coordinates.

Returns: box

Required: `size`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `offset` | (length, length) / canvas unit | Horizontal and vertical offset from the target | (0, 0) |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |

Runnable example · [box.lay](../../examples/manual/box.lay)

</section>

<section class="api-entry" data-search="instance.data Select an original-data point on a placed chart. Axis transforms, breaks, instance transforms and group replay resolve the reference again; the point must be in a valid visible domain. x y x_axis y_axis theta r category value">

<a id="instance-data"></a>

## `instance.data`

<!-- api-page:instance.data -->

Select an original-data point on a placed chart. Axis transforms, breaks, instance transforms and group replay resolve the reference again; the point must be in a valid visible domain.

Returns: anchor

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `category` | value | Radar category name | — |
| `value` | value | Input scalar, string or list element | — |

Runnable example · [instance-data.lay](../../examples/manual/instance-data.lay)

</section>

<section class="api-entry" data-search="instance.axis Select a named chart axis at its numeric start, physical midpoint or numeric end. Legacy transforms are retained; axes[name].spine.path provides explicit spine queries. name anchor">

<a id="instance-axis"></a>

## `instance.axis`

<!-- api-page:instance.axis -->

Select a named chart axis at its numeric start, physical midpoint or numeric end. Legacy transforms are retained; axes[name].spine.path provides explicit spine queries.

Returns: anchor

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Canvas title or unique named-axis identifier | — |
| `anchor` | "start" \| "center" \| "end" | Anchor on this instance used for alignment<br>`start`: Start of the axis spine<br>`center`: Midpoint of the axis spine<br>`end`: End of the axis spine | top_left |

Runnable example · [instance-axis.lay](../../examples/manual/instance-axis.lay)

</section>

<section class="api-entry" data-search="add Place material in a canvas or group using anchor/target, or connect two start/end points with line or filled-arrow material. Offset translates the entire instance. Reuse material with independent style overrides. size fit crop anchor target offset rotation opacity class font_family font_size font_weight font_style color line_height background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity offset_space start end start_offset end_offset start_offset_space end_offset_space effects shaft_width heads head_size start_head_size end_head_size three_d">

<a id="add"></a>

## `add`

<!-- api-page:add -->

Place material in a canvas or group using anchor/target, or connect two start/end points with line or filled-arrow material. Offset translates the entire instance. Reuse material with independent style overrides.

Returns: A placed instance with measured dimensions and anchors for subsequent placement.

Positional parameters: `material`.

Required: `material`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `fit` | "contain" \| "cover" \| "stretch" | contain preserves the whole image; cover crops; stretch distorts<br>`contain`: Preserve aspect ratio and the complete content; unused space may remain<br>`cover`: Preserve aspect ratio and fill the container; crop overflow<br>`stretch`: Scale width and height independently to fill the target size | contain |
| `crop` | box (normalized 0–1) | Normalized crop region in the source image; coordinates are 0–1 | — |
| `anchor` | "top_left" \| "top_center" \| "top_right" \| "middle_left" \| "center" \| "middle_right" \| "bottom_left" \| "bottom_center" \| "bottom_right" \| "start" \| "end" \| "plot_top_left" \| "plot_top_center" \| "plot_top_right" \| "plot_middle_left" \| "plot_center" \| "plot_middle_right" \| "plot_bottom_left" \| "plot_bottom_center" \| "plot_bottom_right" \| self selector | Source bounds name, line start/end, plot-only plot_* name, or a self geometry selector; targets belong to placed instances in the same container<br>`top_left`: Top-left corner of the layout box<br>`top_center`: Top-edge midpoint of the layout box<br>`top_right`: Top-right corner of the layout box<br>`middle_left`: Left-edge midpoint of the layout box<br>`center`: Center of the layout box<br>`middle_right`: Right-edge midpoint of the layout box<br>`bottom_left`: Bottom-left corner of the layout box<br>`bottom_center`: Bottom-edge midpoint of the layout box<br>`bottom_right`: Bottom-right corner of the layout box<br>`start`: Legacy start anchor for endpoint-bearing materials; retains legacy transform semantics<br>`end`: Legacy end anchor for endpoint-bearing materials; retains legacy transform semantics<br>`plot_top_left`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_top_center`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_top_right`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_middle_left`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_center`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_middle_right`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_bottom_left`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_bottom_center`: Plot-area box anchor; plot material only, transformed with the instance<br>`plot_bottom_right`: Plot-area box anchor; plot material only, transformed with the instance | top_left |
| `target` | anchor | Anchor on an instance in the same container; candidate collections require explicit indexing | parent.top_left |
| `offset` | (length, length) / canvas unit | Horizontal and vertical offset from the target; translates both endpoints in a line connection | (0, 0) |
| `rotation` | angle | Rotate about the instance center; accepts a path anchor tangent_angle | 0deg |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `class` | string | Space-separated LCSS class names | "" |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `offset_space` | "container" \| "target" | Offset in container coordinates, or target tangent and left normal.; line connections accept container only, with separate start_offset_space/end_offset_space for endpoint frames<br>`container`: Offsets follow the current container axes<br>`target`: Offsets follow the target tangent and left normal | container |
| `start` | anchor \| (length, length) | Coordinate or anchor for a line/arrow endpoint connection | — |
| `end` | anchor \| (length, length) | Coordinate or anchor for a line/arrow endpoint connection | — |
| `start_offset` | (length, length) / canvas unit | Independent physical offset of the start, followed by the overall offset | (0, 0) |
| `end_offset` | (length, length) / canvas unit | Independent physical offset of the end, followed by the overall offset | (0, 0) |
| `start_offset_space` | "container" \| "target" | Direction frame for the start offset; target requires a path anchor with an unambiguous tangent<br>`container`: Along the current container axes<br>`target`: Along this path anchor tangent and left normal | container |
| `end_offset_space` | "container" \| "target" | Direction frame for the end offset; target requires a path anchor with an unambiguous tangent<br>`container`: Along the current container axes<br>`target`: Along this path anchor tangent and left normal | container |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [add.lay](../../examples/manual/add.lay)

</section>

<section class="api-entry" data-search="fuse Fuse visible outlines of two placed vector instances in one container; inputs leave drawing and references. Connecting a gap requires positive bridge_width; images/text/groups are unsupported. points bridge_width junction radius fill fill_rule opacity border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="fuse"></a>

## `fuse`

<!-- api-page:fuse -->

Fuse visible outlines of two placed vector instances in one container; inputs leave drawing and references. Connecting a gap requires positive bridge_width; images/text/groups are unsupported.

Returns: instance

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `points` | value | Point list; star uses an integer corner count, violin uses a KDE sample count | — |
| `bridge_width` | length / canvas unit | Physical fusion bridge width | — |
| `junction` | "miter" \| "bevel" \| "round" | Fusion junction mode: miter/bevel/round<br>`miter`: Miter join<br>`bevel`: Bevel join<br>`round`: Round join | miter |
| `radius` | length / canvas unit | Geometric radius; normalized scalar for radial_gradient | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `fill_rule` | "nonzero" \| "evenodd" | Interior winding rule: nonzero/evenodd<br>`nonzero`: Fill regions with nonzero winding<br>`evenodd`: Fill regions with odd crossing count | nonzero |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |

Runnable example · [fuse.lay](../../examples/manual/fuse.lay)

</section>

<section class="api-entry" data-search="linear_gradient Create linear-gradient paint with stops in 0–1 and start/end normalized to material bounds. Color alpha multiplies stop opacity. start end stops">

<a id="linear_gradient"></a>

## `linear_gradient`

<!-- api-page:linear_gradient -->

Create linear-gradient paint with stops in 0–1 and start/end normalized to material bounds. Color alpha multiplies stop opacity.

Returns: paint

Required: `stops`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `start` | value / scalar | Arc start angle; normalized start point for linear gradients | — |
| `end` | value / scalar | Arc end angle; normalized end point for linear gradients | — |
| `stops` | (number, color, number?)[] / scalar | At least two ordered (position 0–1, color[, opacity]) stops | — |

Runnable example · [linear_gradient.lay](../../examples/manual/linear_gradient.lay)

</section>

<section class="api-entry" data-search="radial_gradient Create radial-gradient paint with center/radius relative to bounds. Reuse the paint across different shapes; placement dimensions determine final rendering. center radius stops">

<a id="radial_gradient"></a>

## `radial_gradient`

<!-- api-page:radial_gradient -->

Create radial-gradient paint with center/radius relative to bounds. Reuse the paint across different shapes; placement dimensions determine final rendering.

Returns: paint

Required: `stops`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `center` | value / scalar | Gradient center coordinates or data center of color normalization | — |
| `radius` | value / scalar | Geometric radius; normalized scalar for radial_gradient | — |
| `stops` | (number, color, number?)[] / scalar | At least two ordered (position 0–1, color[, opacity]) stops | — |

Runnable example · [radial_gradient.lay](../../examples/manual/radial_gradient.lay)

</section>

<section class="api-entry" data-search="conic_gradient Create a conic-gradient paint stops center angle">

<a id="conic_gradient"></a>

## `conic_gradient`

<!-- api-page:conic_gradient -->

Create a conic-gradient paint

Returns: paint

Positional parameters: `stops`.

Required: `stops`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `stops` | (number, color, number?)[] / scalar | At least two ordered stops; 0–1 spans one turn | — |
| `center` | value / scalar | Normalized center, including outside the bounds | [0.5, 0.5] |
| `angle` | angle / deg | Starting angle clockwise from the top | 0 |

Runnable example · [conic_gradient.lay](../../examples/manual/conic_gradient.lay)

</section>

<section class="api-entry" data-search="gradient Create paint from CSS gradient syntax, including repetition and color interpolation css">

<a id="gradient"></a>

## `gradient`

<!-- api-page:gradient -->

Create paint from CSS gradient syntax, including repetition and color interpolation

Returns: paint

Required: `css`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `css` | string | One CSS gradient function | — |

Runnable example · [gradient.lay](../../examples/manual/gradient.lay)

</section>

<section class="api-entry" data-search="hatch Create slash/cross/dots pattern paint. spacing and line_width are physical dimensions; the pattern is confined to the material fill region. pattern color background spacing line_width angle">

<a id="hatch"></a>

## `hatch`

<!-- api-page:hatch -->

Create slash/cross/dots pattern paint. spacing and line_width are physical dimensions; the pattern is confined to the material fill region.

Returns: paint

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `pattern` | "slash" \| "cross" \| "dots" | Repeating pattern: slash/cross/dots<br>`slash`: Diagonal hatch pattern<br>`cross`: Cross hatch pattern<br>`dots`: Dot hatch pattern | slash |
| `color` | color | Text color or base series color | — |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `spacing` | length / canvas unit | Physical pattern spacing | 2mm |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `angle` | angle | Pattern rotation angle | 0deg |

Runnable example · [hatch.lay](../../examples/manual/hatch.lay)

</section>

<section class="api-entry" data-search="image_fill Use a local image as paint inside a shape, with fit controlling adaptation. Unlike image material, paint is confined to the shape outline, including rounded rectangles. src fit">

<a id="image_fill"></a>

## `image_fill`

<!-- api-page:image_fill -->

Use a local image as paint inside a shape, with fit controlling adaptation. Unlike image material, paint is confined to the shape outline, including rounded rectangles.

Returns: paint

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local resource path relative to the defining file | — |
| `fit` | "contain" \| "cover" \| "stretch" | contain preserves the whole image; cover crops; stretch distorts<br>`contain`: Preserve aspect ratio and the complete content; unused space may remain<br>`cover`: Preserve aspect ratio and fill the container; crop overflow<br>`stretch`: Scale width and height independently to fill the target size | contain |

Runnable example · [image_fill.lay](../../examples/manual/image_fill.lay)

</section>

<section class="api-entry" data-search="table Read CSV or column-oriented JSON with unique nonempty headers and equal column lengths. d[&quot;column&quot;] selects a column; null and empty CSV cells retain missing values. src">

<a id="table"></a>

## `table`

<!-- api-page:table -->

Read CSV or column-oriented JSON with unique nonempty headers and equal column lengths. d["column"] selects a column; null and empty CSV cells retain missing values.

Returns: table

Positional parameters: `src`.

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local resource path relative to the defining file | — |

Runnable example · [table.lay](../../examples/manual/table.lay)

</section>

<section class="api-entry" data-search="array Read a nonempty numeric vector/matrix from JSON. Matrices must be rectangular; null is missing. Inline data uses lists rather than array(values=...). src">

<a id="array"></a>

## `array`

<!-- api-page:array -->

Read a nonempty numeric vector/matrix from JSON. Matrices must be rectangular; null is missing. Inline data uses lists rather than array(values=...).

Returns: number[] | number[][]

Positional parameters: `src`.

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local resource path relative to the defining file | — |

Runnable example · [array.lay](../../examples/manual/array.lay)

</section>

<section class="api-entry" data-search="plot Create a native plot with physical dimensions and add data through layer methods. Configure axes with x and y, or fix the drawing area with plot_area. Place the plot on the page with add. size x y style margins plot_area frame projection theta r angle_unit theta_zero theta_direction r_label_angle inner_radius categories category_labels ranges radar_frame class font_family math_font math_text_fallback font_size font_weight font_style color line_height background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects">

<a id="plot"></a>

## `plot`

<!-- api-page:plot -->

Create a native plot with physical dimensions and add data through layer methods. Configure axes with x and y, or fix the drawing area with plot_area. Place the plot on the page with add.

Returns: A plot accepting data layers and page placement.

Required: `size`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `style` | plot_style | plot_style(...) configuration; supplies defaults not overridden by explicit parameters | — |
| `margins` | (length, length, length, length) / canvas unit | Plot margins (left,top,right,bottom); exclusive with plot_area | — |
| `plot_area` | box / canvas unit | Fixed physical plot area: box(offset=(left,top), size=(width,height)) | — |
| `frame` | "axes" \| "box" \| "none" \| boolean | axes/box/none for plot frames; boolean for legend frames<br>`axes`: Draw enabled axis spines only<br>`box`: Draw the complete rectangular plot frame<br>`none`: Do not draw this item | axes |
| `projection` | "cartesian" \| "polar" \| "radar" | Cartesian, polar, or radar projection<br>`cartesian`: Cartesian horizontal and vertical coordinates<br>`polar`: Angular and radial coordinates<br>`radar`: Radar coordinates arranged by category | cartesian |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `angle_unit` | "deg" \| "rad" | Unit of polar angular data<br>`deg`: Angles are expressed in degrees<br>`rad`: Angles are expressed in radians | deg |
| `theta_zero` | "east" \| "north" \| "west" \| "south" | Zero-angle direction: east/north/west/south<br>`east`: Right<br>`north`: Top<br>`west`: Left<br>`south`: Bottom | east |
| `theta_direction` | "ccw" \| "cw" | Increasing-angle direction: ccw/cw<br>`ccw`: Counterclockwise<br>`cw`: Clockwise | ccw |
| `r_label_angle` | value | Angle for radial tick labels | — |
| `inner_radius` | length / canvas unit | Inner geometric radius; physical hole radius for polar plots | 0 |
| `categories` | string[] | Ordered radar category names | — |
| `category_labels` | (string \| text \| formula)[] | Displayed radar category labels, including math | — |
| `ranges` | (number, number)[] | Independent data domain of each radar category | — |
| `radar_frame` | "polygon" \| "circle" | Radar frame shape: polygon/circle<br>`polygon`: Polygonal frame<br>`circle`: Circular frame | polygon |
| `class` | string | Space-separated LCSS class names | "" |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex (inherit) |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |

Runnable example · [plot.lay](../../examples/manual/plot.lay)

</section>

<section class="api-entry" data-search="axis Configure data domain, linear/log/symlog mapping, ticks, labels and breaks. Domains use original values; text/stroke dimensions are physical. font_family font_size font_weight font_style color line_height notation format exponent exponent_offset label label_offset scale range ticks minor_ticks tick_direction tick_length minor_tick_length tick_labels tick_rotation tick_offset tick_font_size tick_color grid reverse constant breaks break_gap segment_lengths spine class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity tick_text break_mark_size">

<a id="axis"></a>

## `axis`

<!-- api-page:axis -->

Configure data domain, linear/log/symlog mapping, ticks, labels and breaks. Domains use original values; text/stroke dimensions are physical.

Returns: axis

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | — |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `notation` | "plain" \| "scientific" \| "offset" | plain/scientific/offset number display without changing data<br>`plain`: Show tick numbers directly<br>`scientific`: Use scientific notation for ticks<br>`offset`: Show ticks with a shared offset | plain |
| `format` | value | D3 numeric format, such as .2f or .2e | — |
| `exponent` | value | Integer decimal exponent for offset notation | — |
| `exponent_offset` | length / canvas unit | Physical offset of the multiplier from its default position | (0,0) |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `label_offset` | length / canvas unit | Physical offset of an axis or colorbar title | (0,0) |
| `scale` | "linear" \| "log" \| "symlog" | linear/log/symlog axis transform, or shared color-scale object<br>`linear`: Linear mapping<br>`log`: Logarithmic mapping; values must be positive<br>`symlog`: Linear near zero and logarithmic farther away | linear |
| `range` | (number, number) | Explicit axis data domain (minimum, maximum) | — |
| `ticks` | number[] | Increasing, unique major tick data values | — |
| `minor_ticks` | number[] \| auto | Minor tick values, or auto | — |
| `tick_direction` | "in" \| "out" \| "inout" | Tick direction: in, out, or both<br>`in`: Ticks point into the plot area<br>`out`: Ticks point out of the plot area<br>`inout`: Ticks extend in both directions | out |
| `tick_length` | length / canvas unit | Physical major tick length | 1.2mm |
| `minor_tick_length` | length / canvas unit | Physical minor tick length | 0.6mm |
| `tick_labels` | boolean | Whether tick labels are shown | true |
| `tick_rotation` | value | Tick-label rotation angle | 0deg |
| `tick_offset` | length / canvas unit | Physical tick-label displacement | (0,0) |
| `tick_font_size` | length / pt | Tick-label font size; unitless values are pt | 继承字号 / inherit font_size |
| `tick_color` | color | Tick and tick-label color | — |
| `grid` | "none" \| "major" \| "both" | Major grid, all grid lines, or none<br>`none`: No grid<br>`major`: Major tick grid only<br>`both`: Major and minor tick grids | none |
| `reverse` | boolean | Reverse the axis mapping | false |
| `constant` | value | Positive threshold for the linear region of symlog | 1 |
| `breaks` | value | Ordered intervals excluded from the axis domain | — |
| `break_gap` | length / canvas unit | Physical gap size; one value or one per gap | 2mm |
| `segment_lengths` | value | Fixed physical length of each visible axis segment | — |
| `spine` | boolean | Whether to draw the axis spine | true |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `tick_text` | (string \| text \| formula)[] | Text or math labels, one per explicit tick | — |
| `break_mark_size` | value | Physical size of diagonal break marks | — |

Runnable example · [axis.lay](../../examples/manual/axis.lay)

</section>

<section class="api-entry" data-search="plot_style Define shared chart/layer/decoration style defaults. Explicit call parameters win; this is not an inline/display string option. font_family math_font math_text_fallback font_size font_weight font_style color line_height tick_font_size label_font_size line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity colors grid_color grid_line_width grid_line_dash">

<a id="plot_style"></a>

## `plot_style`

<!-- api-page:plot_style -->

Define shared chart/layer/decoration style defaults. Explicit call parameters win; this is not an inline/display string option.

Returns: plot_style

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `font_family` | string \| string[] | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. | system sans-serif |
| `math_font` | string | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. | ratex-katex (inherit) |
| `math_text_fallback` | boolean | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. | true (inherit) |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 8pt |
| `font_weight` | integer | Font weight, 100–900 | 400 |
| `font_style` | "normal" \| "italic" | Normal or italic<br>`normal`: Upright font style<br>`italic`: Italic font style | normal |
| `color` | color | Text color or base series color | #222222 |
| `line_height` | length / pt | Text line height; unitless values are pt | 1.2 × font_size |
| `tick_font_size` | length / pt | Tick-label font size; unitless values are pt | 继承字号 / inherit font_size |
| `label_font_size` | length / pt | Axis-label font size; unitless values are pt | 继承字号 / inherit font_size |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | 0.6pt |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `colors` | color[] | Nonempty color cycle, conveniently generated with palette(...) | — |
| `grid_color` | color | Grid-line color | #dddddd |
| `grid_line_width` | length / pt | Grid-line width; unitless values are pt | 0.3pt |
| `grid_line_dash` | value | Grid dash pattern; unitless values are pt | [] |

Runnable example · [plot_style.lay](../../examples/manual/plot_style.lay)

</section>

<section class="api-entry" data-search="color_scale Define a shared numeric color mapping. Continuous norms use explicit bounds; boundary uses interval edges. Layers and standalone colorbars reference the same configuration. norm vmin vmax center cmap constant boundaries under over">

<a id="color_scale"></a>

## `color_scale`

<!-- api-page:color_scale -->

Define a shared numeric color mapping. Continuous norms use explicit bounds; boundary uses interval edges. Layers and standalone colorbars reference the same configuration.

Returns: color_scale

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `norm` | "linear" \| "log" \| "symlog" \| "centered" \| "boundary" | Color normalization: linear/log/symlog/centered/boundary<br>`linear`: Linear mapping<br>`log`: Logarithmic mapping; values must be positive<br>`symlog`: Linear near zero and logarithmic farther away<br>`centered`: Continuous color normalization split at center<br>`boundary`: Discrete color normalization by boundaries | linear |
| `vmin` | value | Minimum data value of the color mapping | — |
| `vmax` | value | Maximum data value of the color mapping | — |
| `center` | value | Gradient center coordinates or data center of color normalization | — |
| `cmap` | string \| color[] \| cmap | Preset name, custom color list or cmap(...) handle | viridis |
| `constant` | value | Positive threshold for the linear region of symlog | 1 |
| `boundaries` | value | Ordered boundaries for discrete color normalization | — |
| `under` | value | Color below the scale minimum | — |
| `over` | value | Color above the scale maximum | — |

Runnable example · [color_scale.lay](../../examples/manual/color_scale.lay)

</section>

<section class="api-entry" data-search="legend Create independently placed legend material from existing layers. label supplies text and layer style supplies samples; add positions it on a page or group. layers style position columns font_size background frame title sample_width gap padding sample_gap class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="legend"></a>

## `legend`

<!-- api-page:legend -->

Create independently placed legend material from existing layers. label supplies text and layer style supplies samples; add positions it on a page or group.

Returns: material

Required: `layers`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `layers` | plot-layer[] | Existing layers represented by a shared legend | — |
| `style` | plot_style | plot_style(...) defaults; explicit parameters win | — |
| `position` | "top_left" \| "top_center" \| "top_right" \| "middle_left" \| "center" \| "middle_right" \| "bottom_left" \| "bottom_center" \| "bottom_right" \| (length,length) | Legend placement, statistical group position, or colorbar placement, depending on the owner<br>`top_left`: Top-left corner of the layout box<br>`top_center`: Top-edge midpoint of the layout box<br>`top_right`: Top-right corner of the layout box<br>`middle_left`: Left-edge midpoint of the layout box<br>`center`: Center alignment<br>`middle_right`: Right-edge midpoint of the layout box<br>`bottom_left`: Bottom-left corner of the layout box<br>`bottom_center`: Bottom-edge midpoint of the layout box<br>`bottom_right`: Bottom-right corner of the layout box | top_right |
| `columns` | integer | Positive integer column count; row-major order | 1 |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `background` | paint | Background paint for the object region, separate from text or lines | #ffffff |
| `frame` | enum \| boolean | axes/box/none for plot frames; boolean for legend frames | false |
| `title` | string \| text \| formula | Legend title with text or mathematics | — |
| `sample_width` | length / canvas unit | Physical legend-sample width | 6mm |
| `gap` | length / canvas unit | Physical legend-item or colorbar-to-plot gap | — |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 1.2mm |
| `sample_gap` | length / canvas unit | Physical gap between a legend sample and its label | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |

Runnable example · [legend.lay](../../examples/manual/legend.lay)

</section>

<section class="api-entry" data-search="colorbar Create standalone colorbar material from color_scale. length/thickness are physical and ticks share the numeric mapping; use add for placement. scale style notation format exponent exponent_offset label label_offset position orientation length thickness gap ticks class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="colorbar"></a>

## `colorbar`

<!-- api-page:colorbar -->

Create standalone colorbar material from color_scale. length/thickness are physical and ticks share the numeric mapping; use add for placement.

Returns: material

Required: `scale`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `scale` | "linear" \| "log" \| "symlog" | linear/log/symlog axis transform, or shared color-scale object<br>`linear`: Linear mapping<br>`log`: Logarithmic mapping; values must be positive<br>`symlog`: Linear near zero and logarithmic farther away | — |
| `style` | plot_style | plot_style(...) defaults; explicit parameters win | — |
| `notation` | "plain" \| "scientific" \| "offset" | plain/scientific/offset number display without changing data<br>`plain`: Show tick numbers directly<br>`scientific`: Use scientific notation for ticks<br>`offset`: Show ticks with a shared offset | plain |
| `format` | value | D3 numeric format, such as .2f or .2e | — |
| `exponent` | value | Integer decimal exponent for offset notation | — |
| `exponent_offset` | length / canvas unit | Physical offset of the multiplier from its default position | (0,0) |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `label_offset` | length / canvas unit | Physical offset of an axis or colorbar title | (0,0) |
| `position` | "left" \| "right" \| "top" \| "bottom" \| (length,length) | Legend placement, statistical group position, or colorbar placement, depending on the owner<br>`left`: Left side or left alignment, according to the parameter<br>`right`: Right side or right alignment, according to the parameter<br>`top`: Top side<br>`bottom`: Bottom side | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal orientation<br>`vertical`: Vertical orientation<br>`horizontal`: Horizontal orientation | vertical |
| `length` | length / canvas unit | Physical colorbar length | — |
| `thickness` | length / canvas unit | Physical colorbar thickness | 3mm |
| `gap` | length / canvas unit | Physical legend-item or colorbar-to-plot gap | — |
| `ticks` | number[] | Increasing, unique major tick data values | — |
| `class` | string | Space-separated LCSS class names | "" |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |

Runnable example · [colorbar.lay](../../examples/manual/colorbar.lay)

</section>

<section class="api-entry" data-search="plot.add_axis Add a uniquely named axis to an unplaced chart. side chooses direction/location, layers select it with x_axis/y_axis, and same-side spacing needs explicit offset. name side offset axis">

<a id="plot-add_axis"></a>

## `plot.add_axis`

<!-- api-page:plot.add_axis -->

Add a uniquely named axis to an unplaced chart. side chooses direction/location, layers select it with x_axis/y_axis, and same-side spacing needs explicit offset.

Returns: axis

Required: `name`, `side`, `axis`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Canvas title or unique named-axis identifier | — |
| `side` | "left" \| "right" \| "top" \| "bottom" | Named-axis side: left/right/top/bottom<br>`left`: Left side or left alignment, according to the parameter<br>`right`: Right side or right alignment, according to the parameter<br>`top`: Top side<br>`bottom`: Bottom side | — |
| `offset` | (length, length) / canvas unit | Horizontal and vertical offset from the target | (0, 0) |
| `axis` | value | axis(...) configuration | — |

Runnable example · [plot-add_axis.lay](../../examples/manual/plot-add_axis.lay)

</section>

<section class="api-entry" data-search="plot.line Add a line layer connecting data points in order, optionally with markers. Choose named axes with x_axis and y_axis; polar plots use theta and r, and radar plots use values. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity marker marker_size marker_fill marker_border_color marker_border_width fill closed interpolation wrap zero_baseline theta r values theta_edges r_edges thetaerr rerr">

<a id="plot-line"></a>

## `plot.line`

<!-- api-page:plot.line -->

Add a line layer connecting data points in order, optionally with markers. Choose named axes with x_axis and y_axis; polar plots use theta and r, and radar plots use values.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | Scatter or line marker shape<br>`none`: No marker<br>`circle`: Circular marker<br>`square`: Square marker<br>`triangle`: Upward triangle marker<br>`triangle_down`: Downward triangle marker<br>`diamond`: Diamond marker | circle |
| `marker_size` | length / canvas unit | Physical marker size, including its border | — |
| `marker_fill` | value | Marker interior color, or none | — |
| `marker_border_color` | color | Marker border color, or none | none |
| `marker_border_width` | length / pt | Marker border width; unitless values are pt | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `closed` | boolean | Connect the first and last points | false |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `zero_baseline` | value | Baseline at the visible edge of a logarithmic axis | — |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |

Runnable example · [plot-line.lay](../../examples/manual/plot-line.lay)

</section>

<section class="api-entry" data-search="plot.scatter Add a scatter layer. Set marker shape, physical size and border, or map numeric c values to colors through color_scale. x y x_axis y_axis color opacity label class marker marker_size marker_fill marker_border_color marker_border_width c color_scale theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-scatter"></a>

## `plot.scatter`

<!-- api-page:plot.scatter -->

Add a scatter layer. Set marker shape, physical size and border, or map numeric c values to colors through color_scale.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | Scatter or line marker shape<br>`none`: No marker<br>`circle`: Circular marker<br>`square`: Square marker<br>`triangle`: Upward triangle marker<br>`triangle_down`: Downward triangle marker<br>`diamond`: Diamond marker | circle |
| `marker_size` | length / canvas unit | Physical marker size, including its border | — |
| `marker_fill` | value | Marker interior color, or none | — |
| `marker_border_color` | color | Marker border color, or none | none |
| `marker_border_width` | length / pt | Marker border width; unitless values are pt | — |
| `c` | value | Numeric scatter color data | — |
| `color_scale` | color | Shared color_scale(...) object | — |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-scatter.lay](../../examples/manual/plot-scatter.lay)

</section>

<section class="api-entry" data-search="plot.errorbar Add error bars. xerr and yerr accept symmetric errors or separate lower and upper errors; cap_size sets the physical cap length. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity marker marker_size marker_fill marker_border_color marker_border_width yerr xerr cap_size theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-errorbar"></a>

## `plot.errorbar`

<!-- api-page:plot.errorbar -->

Add error bars. xerr and yerr accept symmetric errors or separate lower and upper errors; cap_size sets the physical cap length.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | Scatter or line marker shape<br>`none`: No marker<br>`circle`: Circular marker<br>`square`: Square marker<br>`triangle`: Upward triangle marker<br>`triangle_down`: Downward triangle marker<br>`diamond`: Diamond marker | circle |
| `marker_size` | length / canvas unit | Physical marker size, including its border | — |
| `marker_fill` | value | Marker interior color, or none | — |
| `marker_border_color` | color | Marker border color, or none | none |
| `marker_border_width` | length / pt | Marker border width; unitless values are pt | — |
| `yerr` | number \| number[] \| (number[], number[]) | Vertical errors: scalar, symmetric array, or lower/upper arrays | — |
| `xerr` | number \| number[] \| (number[], number[]) | Horizontal errors: scalar, symmetric array, or lower/upper arrays | — |
| `cap_size` | length / canvas unit | Physical error-bar cap size | — |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-errorbar.lay](../../examples/manual/plot-errorbar.lay)

</section>

<section class="api-entry" data-search="plot.band Filled band layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity lower upper fill hatch hatch_spacing hatch_width theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-band"></a>

## `plot.band`

<!-- api-page:plot.band -->

Filled band layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `lower` | value | Lower data boundary of a band | — |
| `upper` | value | Upper data boundary of a band | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `hatch` | value | Layer hatch selector slash/cross; fill=hatch(...) also supports dots | — |
| `hatch_spacing` | value | Physical layer-hatch spacing | 1.5mm |
| `hatch_width` | length / pt | Layer-hatch width; unitless values are pt | — |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-band.lay](../../examples/manual/plot-band.lay)

</section>

<section class="api-entry" data-search="plot.hline Horizontal reference line layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-hline"></a>

## `plot.hline`

<!-- api-page:plot.hline -->

Horizontal reference line layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-hline.lay](../../examples/manual/plot-hline.lay)

</section>

<section class="api-entry" data-search="plot.vline Vertical reference line layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-vline"></a>

## `plot.vline`

<!-- api-page:plot.vline -->

Vertical reference line layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-vline.lay](../../examples/manual/plot-vline.lay)

</section>

<section class="api-entry" data-search="plot.bar Bar plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity data_width angle_width fill hatch hatch_spacing hatch_width positions values orientation baseline theta r width_unit theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-bar"></a>

## `plot.bar`

<!-- api-page:plot.bar -->

Bar plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `data_width` | number / data | Width in data coordinates, independent of physical units | — |
| `angle_width` | number / angle | Polar bar angular width, using angle_unit | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `hatch` | value | Layer hatch selector slash/cross; fill=hatch(...) also supports dots | — |
| `hatch_spacing` | value | Physical layer-hatch spacing | 1.5mm |
| `hatch_width` | length / pt | Layer-hatch width; unitless values are pt | — |
| `positions` | number[] | Bar centers in data coordinates | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal orientation<br>`vertical`: Vertical orientation<br>`horizontal`: Horizontal orientation | vertical |
| `baseline` | value | Area or bar baseline in data coordinates | 0 |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `width_unit` | value | Angular unit of a polar bar width | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-bar.lay](../../examples/manual/plot-bar.lay)

</section>

<section class="api-entry" data-search="plot.step Step plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity where fill theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-step"></a>

## `plot.step`

<!-- api-page:plot.step -->

Step plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `where` | "pre" \| "mid" \| "post" | Step-change position: pre/mid/post<br>`pre`: Extend steps on the left<br>`mid`: Change value at interval midpoints<br>`post`: Extend steps on the right | post |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-step.lay](../../examples/manual/plot-step.lay)

</section>

<section class="api-entry" data-search="plot.area Area plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity baseline fill hatch hatch_spacing hatch_width theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-area"></a>

## `plot.area`

<!-- api-page:plot.area -->

Area plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `baseline` | value | Area or bar baseline in data coordinates | 0 |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `hatch` | value | Layer hatch selector slash/cross; fill=hatch(...) also supports dots | — |
| `hatch_spacing` | value | Physical layer-hatch spacing | 1.5mm |
| `hatch_width` | length / pt | Layer-hatch width; unitless values are pt | — |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-area.lay](../../examples/manual/plot-area.lay)

</section>

<section class="api-entry" data-search="plot.hist Histogram layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity values bins weights orientation fill hatch hatch_spacing hatch_width stat theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-hist"></a>

## `plot.hist`

<!-- api-page:plot.hist -->

Histogram layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `bins` | integer \| number[] | Positive histogram bin count or increasing edges | — |
| `weights` | value | Nonnegative weight of each observation | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal orientation<br>`vertical`: Vertical orientation<br>`horizontal`: Horizontal orientation | vertical |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `hatch` | value | Layer hatch selector slash/cross; fill=hatch(...) also supports dots | — |
| `hatch_spacing` | value | Physical layer-hatch spacing | 1.5mm |
| `hatch_width` | length / pt | Layer-hatch width; unitless values are pt | — |
| `stat` | "count" \| "probability" \| "density" | Histogram statistic: count/probability/density<br>`count`: Sample count in each bin<br>`probability`: Probability per bin; all bins sum to one<br>`density`: Probability density normalized by bin width | count |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-hist.lay](../../examples/manual/plot-hist.lay)

</section>

<section class="api-entry" data-search="plot.boxplot Box plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity values position data_width outlier_size fill orientation whisker outliers median_color median_line_width whisker_color whisker_line_width outlier_marker outlier_fill outlier_border_color outlier_border_width theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-boxplot"></a>

## `plot.boxplot`

<!-- api-page:plot.boxplot -->

Box plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `position` | value | Legend placement, statistical group position, or colorbar placement, depending on the owner | — |
| `data_width` | number / data | Width in data coordinates, independent of physical units | — |
| `outlier_size` | length / canvas unit | Physical outlier size | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal orientation<br>`vertical`: Vertical orientation<br>`horizontal`: Horizontal orientation | vertical |
| `whisker` | value | Boxplot whisker length in interquartile ranges | 1.5 |
| `outliers` | boolean | Whether to show boxplot outliers | true |
| `median_color` | color | Median-line color | — |
| `median_line_width` | length / pt | Median-line width; unitless values are pt | — |
| `whisker_color` | color | Whisker color | — |
| `whisker_line_width` | length / pt | Whisker width; unitless values are pt | — |
| `outlier_marker` | "none" \| "circle" \| "square" \| "triangle" \| "triangle_down" \| "diamond" | Outlier marker shape<br>`none`: No marker<br>`circle`: Circular marker<br>`square`: Square marker<br>`triangle`: Upward triangle marker<br>`triangle_down`: Downward triangle marker<br>`diamond`: Diamond marker | — |
| `outlier_fill` | value | Outlier interior color | — |
| `outlier_border_color` | color | Outlier border color | — |
| `outlier_border_width` | length / pt | Outlier border width; unitless values are pt | — |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-boxplot.lay](../../examples/manual/plot-boxplot.lay)

</section>

<section class="api-entry" data-search="plot.violin Violin plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity values position data_width bandwidth points fill orientation theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-violin"></a>

## `plot.violin`

<!-- api-page:plot.violin -->

Violin plot layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `position` | value | Legend placement, statistical group position, or colorbar placement, depending on the owner | — |
| `data_width` | number / data | Width in data coordinates, independent of physical units | — |
| `bandwidth` | value | Positive kernel-density bandwidth | — |
| `points` | value | Point list; star uses an integer corner count, violin uses a KDE sample count | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal orientation<br>`vertical`: Vertical orientation<br>`horizontal`: Horizontal orientation | vertical |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-violin.lay](../../examples/manual/plot-violin.lay)

</section>

<section class="api-entry" data-search="plot.ecdf Empirical cumulative distribution layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity values complementary theta r theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-ecdf"></a>

## `plot.ecdf`

<!-- api-page:plot.ecdf -->

Empirical cumulative distribution layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `complementary` | value | Plot 1 minus the empirical CDF | false |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-ecdf.lay](../../examples/manual/plot-ecdf.lay)

</section>

<section class="api-entry" data-search="plot.heatmap Heatmap layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class z x_edges y_edges cmap vmin vmax color_scale extent origin mode theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-heatmap"></a>

## `plot.heatmap`

<!-- api-page:plot.heatmap -->

Heatmap layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `z` | number[][] | Rectangular grid: rows are y and columns are x | — |
| `x_edges` | value | Increasing column edges, one more than the column count | — |
| `y_edges` | value | Increasing row edges, one more than the row count | — |
| `cmap` | string \| color[] \| cmap | Preset name, custom color list or cmap(...) handle | viridis |
| `vmin` | value | Minimum data value of the color mapping | — |
| `vmax` | value | Maximum data value of the color mapping | — |
| `color_scale` | color | Shared color_scale(...) object | — |
| `extent` | value | Data-grid bounds (xmin,xmax,ymin,ymax) | — |
| `origin` | "lower" \| "upper" | Whether the first heatmap row is at the bottom or top<br>`lower`: First row at the bottom<br>`upper`: First row at the top | lower |
| `mode` | "raster" \| "vector" | Raster or vector heatmap cells<br>`raster`: Render heatmap cells as a raster<br>`vector`: Render heatmap cells as vectors | raster |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-heatmap.lay](../../examples/manual/plot-heatmap.lay)

</section>

<section class="api-entry" data-search="plot.contour Contours layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class line_color line_width line_style line_dash line_dash_offset line_cap line_join line_miter_limit line_opacity z levels color_scale cmap vmin vmax extent periodic theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-contour"></a>

## `plot.contour`

<!-- api-page:plot.contour -->

Contours layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `line_color` | color | Open-line color; defaults to series or theme color | — |
| `line_width` | length / pt | Open-line width; unitless values are pt | — |
| `line_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Line pattern; double/triple retain transparent gaps<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `line_dash` | length[] / pt | Alternating painted and blank lengths; unitless values are pt | — |
| `line_dash_offset` | length / pt | Line dash phase; unitless values are pt | 0 |
| `line_cap` | "butt" \| "round" \| "square" | Open endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `line_join` | "miter" \| "round" \| "bevel" | Line segment join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `line_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `line_opacity` | value | Independent line opacity, 0–1 | 1 |
| `z` | number[][] | Rectangular grid: rows are y and columns are x | — |
| `levels` | value | Increasing contour levels | — |
| `color_scale` | color | Shared color_scale(...) object | — |
| `cmap` | string \| color[] \| cmap | Preset name, custom color list or cmap(...) handle | viridis |
| `vmin` | value | Minimum data value of the color mapping | — |
| `vmax` | value | Maximum data value of the color mapping | — |
| `extent` | value | Data-grid bounds (xmin,xmax,ymin,ymax) | — |
| `periodic` | value | Close a regular polar field periodically | false |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-contour.lay](../../examples/manual/plot-contour.lay)

</section>

<section class="api-entry" data-search="plot.contourf Filled contours layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters. x y x_axis y_axis color opacity label class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity z levels color_scale cmap vmin vmax fill extent periodic theta r values theta_edges r_edges thetaerr rerr wrap interpolation closed">

<a id="plot-contourf"></a>

## `plot.contourf`

<!-- api-page:plot.contourf -->

Filled contours layer: add data to this plot, control its appearance with physical style parameters, and select data mappings with named-axis parameters.

Returns: A layer handle that can be included in a shared legend.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | axis \| number[] | Cartesian horizontal axis configuration or layer x data | — |
| `y` | axis \| number[] | Cartesian vertical axis configuration or layer y data | — |
| `x_axis` | value | Name of the horizontal axis bound to this layer | x |
| `y_axis` | value | Name of the vertical axis bound to this layer | y |
| `color` | color | Text color or base series color | — |
| `opacity` | number \| number[] | Opacity from 0 to 1, multiplied by parent opacity | 1 |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `z` | number[][] | Rectangular grid: rows are y and columns are x | — |
| `levels` | value | Increasing contour levels | — |
| `color_scale` | color | Shared color_scale(...) object | — |
| `cmap` | string \| color[] \| cmap | Preset name, custom color list or cmap(...) handle | viridis |
| `vmin` | value | Minimum data value of the color mapping | — |
| `vmax` | value | Maximum data value of the color mapping | — |
| `fill` | paint | Interior color, gradient, pattern or image paint | none |
| `extent` | value | Data-grid bounds (xmin,xmax,ymin,ymax) | — |
| `periodic` | value | Close a regular polar field periodically | false |
| `theta` | axis \| number[] | Polar angular axis configuration or angle data | — |
| `r` | axis \| number[] | Polar radial axis configuration or radial data | — |
| `values` | number[] | Observed samples for statistics, or bar values | — |
| `theta_edges` | value | Polar-cell angular edges | — |
| `r_edges` | value | Polar-cell radial edges | — |
| `thetaerr` | value | Angular error values | — |
| `rerr` | value | Radial error values | — |
| `wrap` | "shortest" \| "raw" | Connect across angular boundaries using shortest or raw<br>`shortest`: Follow the shortest angular route across a period<br>`raw`: Keep original angular differences, including multiple turns | shortest |
| `interpolation` | "polar" \| "chord" | Polar interpolation or straight chord segments<br>`polar`: Interpolate in polar data coordinates before projection<br>`chord`: Connect projected points with straight page chords | polar |
| `closed` | boolean | Connect the first and last points | false |

Runnable example · [plot-contourf.lay](../../examples/manual/plot-contourf.lay)

</section>

<section class="api-entry" data-search="range Return a finite integer list excluding stop: one argument is stop, two are start/stop and three add step. step must be nonzero; at most 10,000 items. start stop step">

<a id="range"></a>

## `range`

<!-- api-page:range -->

Return a finite integer list excluding stop: one argument is stop, two are start/stop and three add step. step must be nonzero; at most 10,000 items.

Returns: integer[]

Positional parameters: `start`, `stop`, `step`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `start` | integer | Start; a one-argument call means stop with start 0 | — |
| `stop` | integer | Exclusive stop | — |
| `step` | integer | Nonzero increment; default 1 | 1 |

Runnable example · [range.lay](../../examples/manual/range.lay)

</section>

<section class="api-entry" data-search="len Return list, dictionary or geometry collection size, or string length. value">

<a id="len"></a>

## `len`

<!-- api-page:len -->

Return list, dictionary or geometry collection size, or string length.

Returns: integer

Positional parameters: `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `value` | value | Input scalar, string or list element | — |

Runnable example · [len.lay](../../examples/manual/len.lay)

</section>

<section class="api-entry" data-search="append Return a copy of a list with one item appended, without mutating the input. Reassign the result when accumulating values. list value">

<a id="append"></a>

## `append`

<!-- api-page:append -->

Return a copy of a list with one item appended, without mutating the input. Reassign the result when accumulating values.

Returns: list

Positional parameters: `list`, `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `list` | value | Input list | — |
| `value` | value | Input scalar, string or list element | — |

Runnable example · [append.lay](../../examples/manual/append.lay)

</section>

<section class="api-entry" data-search="is_dict Check whether a value is a user dictionary. value">

<a id="is_dict"></a>

## `is_dict`

<!-- api-page:is_dict -->

Check whether a value is a user dictionary.

Returns: Boolean

Positional parameters: `value`.

Required: `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `value` | value | Value to inspect | — |

Runnable example · [is_dict.lay](../../examples/manual/is_dict.lay)

</section>

<section class="api-entry" data-search="computed_style Resolve LCSS under the current canvas for a component. Read the resulting dictionary by member name or get with a fallback. class parent kind">

<a id="computed_style"></a>

## `computed_style`

<!-- api-page:computed_style -->

Resolve LCSS under the current canvas for a component. Read the resulting dictionary by member name or get with a fallback.

Returns: Style dictionary

Positional parameters: `class`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `class` | string | Space-separated class names | "" |
| `parent` | value | Parent class string or list of ancestor class strings from outermost to innermost | null |
| `kind` | string | Element type for selector matching | "group" |

Runnable example · [computed_style.lay](../../examples/manual/computed_style.lay)

</section>

<section class="api-entry" data-search="fail Stop evaluation with an argument diagnostic from a user-defined function. message">

<a id="fail"></a>

## `fail`

<!-- api-page:fail -->

Stop evaluation with an argument diagnostic from a user-defined function.

Returns: Raises E_ARG without returning

Positional parameters: `message`.

Required: `message`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `message` | string | Error message | — |

Runnable example · [fail.lay](../../examples/manual/fail.lay)

</section>

<section class="api-entry" data-search="str Convert supported numeric/boolean/string values to text, retaining length units. Use it in labels without evaluating arbitrary formatting expressions. value">

<a id="str"></a>

## `str`

<!-- api-page:str -->

Convert supported numeric/boolean/string values to text, retaining length units. Use it in labels without evaluating arbitrary formatting expressions.

Returns: string

Positional parameters: `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `value` | value | Input scalar, string or list element | — |

Runnable example · [str.lay](../../examples/manual/str.lay)

</section>

<section class="api-entry" data-search="abs Return absolute value while retaining numeric unit type. Accepts scalars or lengths, not material or lists. value">

<a id="abs"></a>

## `abs`

<!-- api-page:abs -->

Return absolute value while retaining numeric unit type. Accepts scalars or lengths, not material or lists.

Returns: number | length

Positional parameters: `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `value` | value | Input scalar, string or list element | — |

Runnable example · [abs.lay](../../examples/manual/abs.lay)

</section>

<section class="api-entry" data-search="min Return the minimum of one or more values with compatible units. Input types must be compatible; the result retains units. values">

<a id="min"></a>

## `min`

<!-- api-page:min -->

Return the minimum of one or more values with compatible units. Input types must be compatible; the result retains units.

Returns: number | length

Positional parameters: `values`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `values` | number[] | Observed samples for statistics, or bar values | — |

Runnable example · [min.lay](../../examples/manual/min.lay)

</section>

<section class="api-entry" data-search="max Return the maximum of one or more values with compatible units. Input types must be compatible; the result retains units. values">

<a id="max"></a>

## `max`

<!-- api-page:max -->

Return the maximum of one or more values with compatible units. Input types must be compatible; the result retains units.

Returns: number | length

Positional parameters: `values`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `values` | number[] | Observed samples for statistics, or bar values | — |

Runnable example · [max.lay](../../examples/manual/max.lay)

</section>

<section class="api-entry" data-search="move_to Create a command beginning a subpath at x/y without connecting it to the previous one. Use only inside path(commands=...). x y">

<a id="move_to"></a>

## `move_to`

<!-- api-page:move_to -->

Create a command beginning a subpath at x/y without connecting it to the previous one. Use only inside path(commands=...).

Returns: path-command

Positional parameters: `x`, `y`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | length / canvas unit | Endpoint x; current geometry unit | — |
| `y` | length / canvas unit | Endpoint y; current geometry unit | — |

Runnable example · [move_to.lay](../../examples/manual/move_to.lay)

</section>

<section class="api-entry" data-search="line_to Create a straight segment command from the current node to x/y. A preceding move_to is required; original node/segment identities are retained. x y">

<a id="line_to"></a>

## `line_to`

<!-- api-page:line_to -->

Create a straight segment command from the current node to x/y. A preceding move_to is required; original node/segment identities are retained.

Returns: path-command

Positional parameters: `x`, `y`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `x` | length / canvas unit | Endpoint x; current geometry unit | — |
| `y` | length / canvas unit | Endpoint y; current geometry unit | — |

Runnable example · [line_to.lay](../../examples/manual/line_to.lay)

</section>

<section class="api-entry" data-search="quad_to Create a quadratic Bezier segment: cx/cy is the control and x/y the endpoint. Controls usually lie off-curve; t differs from arc-length fraction. cx cy x y">

<a id="quad_to"></a>

## `quad_to`

<!-- api-page:quad_to -->

Create a quadratic Bezier segment: cx/cy is the control and x/y the endpoint. Controls usually lie off-curve; t differs from arc-length fraction.

Returns: path-command

Positional parameters: `cx`, `cy`, `x`, `y`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `cx` | length / canvas unit | Original control cx; current geometry unit | — |
| `cy` | length / canvas unit | Original control cy; current geometry unit | — |
| `x` | length / canvas unit | Endpoint x; current geometry unit | — |
| `y` | length / canvas unit | Endpoint y; current geometry unit | — |

Runnable example · [quad_to.lay](../../examples/manual/quad_to.lay)

</section>

<section class="api-entry" data-search="cubic_to Create a cubic Bezier segment from two controls and an endpoint. controls queries retain originals and indices do not depend on render subdivisions. c1x c1y c2x c2y x y">

<a id="cubic_to"></a>

## `cubic_to`

<!-- api-page:cubic_to -->

Create a cubic Bezier segment from two controls and an endpoint. controls queries retain originals and indices do not depend on render subdivisions.

Returns: path-command

Positional parameters: `c1x`, `c1y`, `c2x`, `c2y`, `x`, `y`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `c1x` | length / canvas unit | Original control c1x; current geometry unit | — |
| `c1y` | length / canvas unit | Original control c1y; current geometry unit | — |
| `c2x` | length / canvas unit | Original control c2x; current geometry unit | — |
| `c2y` | length / canvas unit | Original control c2y; current geometry unit | — |
| `x` | length / canvas unit | Endpoint x; current geometry unit | — |
| `y` | length / canvas unit | Endpoint y; current geometry unit | — |

Runnable example · [cubic_to.lay](../../examples/manual/cubic_to.lay)

</section>

<section class="api-entry" data-search="arc_to Create an elliptical arc command with radii, rotation, large_arc/sweep flags and endpoint. One command remains one original logical segment. rx ry rotation large_arc sweep x y">

<a id="arc_to"></a>

## `arc_to`

<!-- api-page:arc_to -->

Create an elliptical arc command with radii, rotation, large_arc/sweep flags and endpoint. One command remains one original logical segment.

Returns: path-command

Positional parameters: `rx`, `ry`, `rotation`, `large_arc`, `sweep`, `x`, `y`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `rx` | length / canvas unit | Ellipse horizontal radius; current geometry unit | — |
| `ry` | length / canvas unit | Ellipse vertical radius; current geometry unit | — |
| `rotation` | angle / deg | Ellipse rotation; deg/rad, unitless degrees | 0deg |
| `large_arc` | boolean | Select the large arc | — |
| `sweep` | boolean | Traverse in the positive page-angle direction | — |
| `x` | length / canvas unit | Endpoint x; current geometry unit | — |
| `y` | length / canvas unit | Endpoint y; current geometry unit | — |

Runnable example · [arc_to.lay](../../examples/manual/arc_to.lay)

</section>

<section class="api-entry" data-search="close Create a command closing the current subpath to its start while preserving traversal. Closed start/end may coincide; seam-crossing intervals require explicit wrap=true.">

<a id="close"></a>

## `close`

<!-- api-page:close -->

Create a command closing the current subpath to its start while preserving traversal. Closed start/end may coincide; seam-crossing intervals require explicit wrap=true.

Returns: path-command

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [close.lay](../../examples/manual/close.lay)

</section>

<section class="api-entry" data-search="plot.legend Add legend decoration to an unplaced chart, using labeled layers by default. position uses chart-local coordinates; legend(layers=...) creates standalone material. layers style position columns font_size background frame title sample_width gap padding sample_gap class border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="plot-legend"></a>

## `plot.legend`

<!-- api-page:plot.legend -->

Add legend decoration to an unplaced chart, using labeled layers by default. position uses chart-local coordinates; legend(layers=...) creates standalone material.

Returns: decoration

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `layers` | plot-layer[] | Existing layers represented by a shared legend | — |
| `style` | plot_style | plot_style(...) configuration; supplies defaults not overridden by explicit parameters | — |
| `position` | "top_left" \| "top_center" \| "top_right" \| "middle_left" \| "center" \| "middle_right" \| "bottom_left" \| "bottom_center" \| "bottom_right" \| (length,length) | Legend placement, statistical group position, or colorbar placement, depending on the owner<br>`top_left`: Top-left corner of the layout box<br>`top_center`: Top-edge midpoint of the layout box<br>`top_right`: Top-right corner of the layout box<br>`middle_left`: Left-edge midpoint of the layout box<br>`center`: Center alignment<br>`middle_right`: Right-edge midpoint of the layout box<br>`bottom_left`: Bottom-left corner of the layout box<br>`bottom_center`: Bottom-edge midpoint of the layout box<br>`bottom_right`: Bottom-right corner of the layout box | top_right |
| `columns` | integer | Positive integer column count; row-major order | 1 |
| `font_size` | length / pt | Font size in pt when unitless; inherits when omitted | 继承 / inherit |
| `background` | paint | Background paint for the object region, separate from text or lines | #ffffff |
| `frame` | enum \| boolean | axes/box/none for plot frames; boolean for legend frames | false |
| `title` | string \| text \| formula | Legend title with text or mathematics | — |
| `sample_width` | length / canvas unit | Physical legend-sample width | 6mm |
| `gap` | length / canvas unit | Physical legend-item or colorbar-to-plot gap | — |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 1.2mm |
| `sample_gap` | length / canvas unit | Physical gap between a legend sample and its label | — |
| `class` | string | Space-separated LCSS class names | "" |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |

Runnable example · [plot-legend.lay](../../examples/manual/plot-legend.lay)

</section>

<section class="api-entry" data-search="plot.colorbar Add an internal colorbar for a chart layer. A layer reference determines mapping; position/length are chart-local. Use colorbar(scale=...) for a shared standalone bar. scale style notation format exponent exponent_offset label label_offset position orientation length thickness gap ticks class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity">

<a id="plot-colorbar"></a>

## `plot.colorbar`

<!-- api-page:plot.colorbar -->

Add an internal colorbar for a chart layer. A layer reference determines mapping; position/length are chart-local. Use colorbar(scale=...) for a shared standalone bar.

Returns: decoration

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `scale` | "linear" \| "log" \| "symlog" | linear/log/symlog axis transform, or shared color-scale object<br>`linear`: Linear mapping<br>`log`: Logarithmic mapping; values must be positive<br>`symlog`: Linear near zero and logarithmic farther away | — |
| `style` | plot_style | plot_style(...) configuration; supplies defaults not overridden by explicit parameters | — |
| `notation` | "plain" \| "scientific" \| "offset" | plain/scientific/offset number display without changing data<br>`plain`: Show tick numbers directly<br>`scientific`: Use scientific notation for ticks<br>`offset`: Show ticks with a shared offset | plain |
| `format` | value | D3 numeric format, such as .2f or .2e | — |
| `exponent` | value | Integer decimal exponent for offset notation | — |
| `exponent_offset` | length / canvas unit | Physical offset of the multiplier from its default position | (0,0) |
| `label` | string \| text \| formula | Label: text, inline math, or a text definition | — |
| `label_offset` | length / canvas unit | Physical offset of an axis or colorbar title | (0,0) |
| `position` | "left" \| "right" \| "top" \| "bottom" \| (length,length) | Legend placement, statistical group position, or colorbar placement, depending on the owner<br>`left`: Left side or left alignment, according to the parameter<br>`right`: Right side or right alignment, according to the parameter<br>`top`: Top side<br>`bottom`: Bottom side | — |
| `orientation` | "vertical" \| "horizontal" | vertical/horizontal orientation<br>`vertical`: Vertical orientation<br>`horizontal`: Horizontal orientation | vertical |
| `length` | length / canvas unit | Physical colorbar length | — |
| `thickness` | length / canvas unit | Physical colorbar thickness | 3mm |
| `gap` | length / canvas unit | Physical legend-item or colorbar-to-plot gap | — |
| `ticks` | number[] | Increasing, unique major tick data values | — |
| `class` | string | Space-separated LCSS class names | "" |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |

Runnable example · [plot-colorbar.lay](../../examples/manual/plot-colorbar.lay)

</section>

<section class="api-entry" data-search="ray Create a query ray with an origin and nonzero direction. The origin shares the path container; direction uses the selected measurement space. origin direction">

<a id="ray"></a>

## `ray`

<!-- api-page:ray -->

Create a query ray with an origin and nonzero direction. The origin shares the path container; direction uses the selected measurement space.

Returns: ray

Required: `origin`, `direction`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `origin` | "lower" \| "upper" | Anchor or coordinates in the container<br>`lower`: First row at the bottom<br>`upper`: First row at the top | — |
| `direction` | (number, number) | Nonzero direction in the selected measurement space | — |

Runnable example · [ray.lay](../../examples/manual/ray.lay)

</section>

<section class="api-entry" data-search="path.at Select by arc-length fraction or distance. Original parameter t requires segments[i]. Lengths use placed geometry by default. fraction distance t">

<a id="path-at"></a>

## `path.at`

<!-- api-page:path.at -->

Select by arc-length fraction or distance. Original parameter t requires segments[i]. Lengths use placed geometry by default.

Returns: path_anchor

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `fraction` | number | Arc-length fraction, 0–1 | — |
| `distance` | length / canvas unit | Nonnegative arc length from the selected start, no greater than route length; exclusive with fraction/t | — |
| `t` | number | Original segment parameter, 0–1 | — |

Runnable example · [path-at.lay](../../examples/manual/path-at.lay)

</section>

<section class="api-entry" data-search="path.nearest Return all globally nearest path positions in source order. Explicit indexing is required; infinitely many nearest points are diagnosed. to">

<a id="path-nearest"></a>

## `path.nearest`

<!-- api-page:path.nearest -->

Return all globally nearest path positions in source order. Explicit indexing is required; infinitely many nearest points are diagnosed.

Returns: anchor_collection

Required: `to`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `to` | anchor \| (length, length) | Reference anchor or coordinates in the same container | — |

Runnable example · [path-nearest.lay](../../examples/manual/path-nearest.lay)

</section>

<section class="api-entry" data-search="path.extrema Return local coordinate extrema in the selected space, excluding ordinary endpoints and constant intervals. axis">

<a id="path-extrema"></a>

## `path.extrema`

<!-- api-page:path.extrema -->

Return local coordinate extrema in the selected space, excluding ordinary endpoints and constant intervals.

Returns: anchor_collection

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `axis` | "x" \| "y" | Query x or y extrema<br>`x`: Horizontal coordinate in the selected space<br>`y`: Vertical coordinate in the selected space | "y" |

Runnable example · [path-extrema.lay](../../examples/manual/path-extrema.lay)

</section>

<section class="api-entry" data-search="path.inflections Return smooth inflections where signed curvature changes sign.">

<a id="path-inflections"></a>

## `path.inflections`

<!-- api-page:path.inflections -->

Return smooth inflections where signed curvature changes sign.

Returns: anchor_collection

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [path-inflections.lay](../../examples/manual/path-inflections.lay)

</section>

<section class="api-entry" data-search="path.corners Return nonsmooth joining nodes; choose direction explicitly with with_side.">

<a id="path-corners"></a>

## `path.corners`

<!-- api-page:path.corners -->

Return nonsmooth joining nodes; choose direction explicitly with with_side.

Returns: anchor_collection

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [path-corners.lay](../../examples/manual/path-corners.lay)

</section>

<section class="api-entry" data-search="path.intersections Return all path positions intersecting a ray. Preserve distinct self-intersection occurrences and diagnose continuous overlap. ray">

<a id="path-intersections"></a>

## `path.intersections`

<!-- api-page:path.intersections -->

Return all path positions intersecting a ray. Preserve distinct self-intersection occurrences and diagnose continuous overlap.

Returns: anchor_collection

Positional parameters: `ray`.

Required: `ray`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `ray` | ray | Ray created with ray(...) | — |

Runnable example · [path-intersections.lay](../../examples/manual/path-intersections.lay)

</section>

<section class="api-entry" data-search="path.between Select a continuous interval in traversal order. Endpoints must belong to the same instance and subpath. start end wrap">

<a id="path-between"></a>

## `path.between`

<!-- api-page:path.between -->

Select a continuous interval in traversal order. Endpoints must belong to the same instance and subpath.

Returns: geometry_path

Positional parameters: `start`, `end`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `start` | path_anchor | Starting path position | — |
| `end` | path_anchor | Ending path position | — |
| `wrap` | boolean | Explicitly enable crossing a closed seam | false |

Runnable example · [path-between.lay](../../examples/manual/path-between.lay)

</section>

<section class="api-entry" data-search="path.in_space Choose the measurement space for lengths, nearest points and features. Resulting anchors remain in the current container. space">

<a id="path-in_space"></a>

## `path.in_space`

<!-- api-page:path.in_space -->

Choose the measurement space for lengths, nearest points and features. Resulting anchors remain in the current container.

Returns: geometry_path

Positional parameters: `space`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `space` | "local" \| "parent" | local measures original geometry; parent measures in the current container<br>`local`: Measure original local geometry; return container-coordinate anchors<br>`parent`: Measure placed geometry in container coordinates | — |

Runnable example · [path-in_space.lay](../../examples/manual/path-in_space.lay)

</section>

<section class="api-entry" data-search="anchor.with_side Choose the incoming or outgoing direction at a corner. The positive normal is the left side along traversal. side">

<a id="anchor-with_side"></a>

## `anchor.with_side`

<!-- api-page:anchor.with_side -->

Choose the incoming or outgoing direction at a corner. The positive normal is the left side along traversal.

Returns: path_anchor

Positional parameters: `side`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `side` | "incoming" \| "outgoing" | Select incoming or outgoing direction<br>`incoming`: Use the incoming tangent at the path position<br>`outgoing`: Use the outgoing tangent at the path position | — |

Runnable example · [anchor-with_side.lay](../../examples/manual/anchor-with_side.lay)

</section>

<section class="api-entry" data-search="head Reusable endpoint head configuration, not a placeable material. size gives along-direction and transverse physical dimensions. shape size fill border_color border_width opacity">

<a id="head"></a>

## `head`

<!-- api-page:head -->

Reusable endpoint head configuration, not a placeable material. size gives along-direction and transverse physical dimensions.

Returns: head

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `shape` | "triangle" \| "open" \| "stealth" \| "dot" \| "diamond" \| "bar" | Preset head shape<br>`triangle`: Closed triangular head; tip coincides with the logical endpoint<br>`open`: Open V head; the shaft remains inside<br>`stealth`: Closed concave head; tip coincides with the logical endpoint<br>`dot`: Elliptical head centered on the endpoint<br>`diamond`: Diamond head centered on the endpoint<br>`bar`: Rectangular head centered on the endpoint | triangle |
| `size` | (length,length) / canvas unit | Head size retained on short lines; defaults derive from line width | — |
| `fill` | color | Fill; closed heads inherit line color, open heads default to none | — |
| `border_color` | color | Outline color; open heads inherit line color | — |
| `border_width` | length / pt | Outline width; open heads inherit line width | — |
| `opacity` | value | Head opacity, 0–1 | 1 |

Runnable example · [head.lay](../../examples/manual/head.lay)

</section>

<section class="api-entry" data-search="rgb Create a RGB color with alpha=0–1. r g b alpha">

<a id="rgb"></a>

## `rgb`

<!-- api-page:rgb -->

Create a RGB color with alpha=0–1.

Returns: color

Positional parameters: `r`, `g`, `b`.

Required: `r`, `g`, `b`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `r` | number | sRGB r channel, 0–255; fractions are retained, alpha is separate | — |
| `g` | number | sRGB g channel, 0–255; fractions are retained, alpha is separate | — |
| `b` | number | sRGB b channel, 0–255; fractions are retained, alpha is separate | — |
| `alpha` | number | Color alpha, 0–1 | 1 |

Runnable example · [rgb.lay](../../examples/manual/rgb.lay)

</section>

<section class="api-entry" data-search="hsv Create a HSV color with alpha=0–1. h s v alpha">

<a id="hsv"></a>

## `hsv`

<!-- api-page:hsv -->

Create a HSV color with alpha=0–1.

Returns: color

Positional parameters: `h`, `s`, `v`.

Required: `h`, `s`, `v`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `h` | angle / deg | Hue: deg/rad, unitless degrees; normalized modulo 360 degrees | — |
| `s` | number | Saturation, 0–1; the panel displays a percentage | — |
| `v` | number | Value, 0–1; the panel displays a percentage | — |
| `alpha` | number | Color alpha, 0–1 | 1 |

Runnable example · [hsv.lay](../../examples/manual/hsv.lay)

</section>

<section class="api-entry" data-search="oklch Create a OKLCH color with alpha=0–1. l c h alpha">

<a id="oklch"></a>

## `oklch`

<!-- api-page:oklch -->

Create a OKLCH color with alpha=0–1.

Returns: color

Positional parameters: `l`, `c`, `h`.

Required: `l`, `c`, `h`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `l` | number | Perceptual lightness, 0–1; percentage in the panel | — |
| `c` | number | Nonnegative chroma; out-of-sRGB colors retain lightness/hue while chroma is reduced | — |
| `h` | angle / deg | Hue: deg/rad, unitless degrees; normalized modulo 360 degrees | — |
| `alpha` | number | Color alpha, 0–1 | 1 |

Runnable example · [oklch.lay](../../examples/manual/oklch.lay)

</section>

<section class="api-entry" data-search="dict Create an empty dictionary or load an ordered nested JSON object; table validation remains strict. src">

<a id="dict"></a>

## `dict`

<!-- api-page:dict -->

Create an empty dictionary or load an ordered nested JSON object; table validation remains strict.

Returns: dict

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Path to a JSON object file | — |

Runnable example · [dict.lay](../../examples/manual/dict.lay)

</section>

<section class="api-entry" data-search="enumerate Return index/value pairs for loop unpacking; start defaults to zero and input is limited to 10,000 items. seq start">

<a id="enumerate"></a>

## `enumerate`

<!-- api-page:enumerate -->

Return index/value pairs for loop unpacking; start defaults to zero and input is limited to 10,000 items.

Returns: list

Positional parameters: `seq`, `start`.

Required: `seq`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `seq` | iterable | List, dictionary or geometry collection | — |
| `start` | integer | Initial index | 0 |

Runnable example · [enumerate.lay](../../examples/manual/enumerate.lay)

</section>

<section class="api-entry" data-search="zip Combine positional iterable inputs into tuples, stopping at the shortest input; no arguments return an empty list. sequences">

<a id="zip"></a>

## `zip`

<!-- api-page:zip -->

Combine positional iterable inputs into tuples, stopping at the shortest input; no arguments return an empty list.

Returns: list

Positional parameters: `sequences`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `sequences` | iterable... | Lists, dictionaries or geometry collections | — |

Runnable example · [zip.lay](../../examples/manual/zip.lay)

</section>

<section class="api-entry" data-search="cmap Get an immutable named Matplotlib 3.11.2 colormap for sampling, palette lists and reversal. name">

<a id="cmap"></a>

## `cmap`

<!-- api-page:cmap -->

Get an immutable named Matplotlib 3.11.2 colormap for sampling, palette lists and reversal.

Returns: cmap

Positional parameters: `name`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Preset name, including _r and native aliases | viridis |

Runnable example · [cmap.lay](../../examples/manual/cmap.lay)

</section>

<section class="api-entry" data-search="cmap_names List canonical colormap names, optionally filtered by category and including reversed names; aliases are omitted. category reversed">

<a id="cmap_names"></a>

## `cmap_names`

<!-- api-page:cmap_names -->

List canonical colormap names, optionally filtered by category and including reversed names; aliases are omitted.

Returns: list

Positional parameters: `category`, `reversed`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `category` | string \| null | sequential/diverging/cyclic/qualitative/misc; null lists all | null |
| `reversed` | boolean | Whether to include _r names | false |

Runnable example · [cmap_names.lay](../../examples/manual/cmap_names.lay)

</section>

<section class="api-entry" data-search="palette Create a palette: categorical colors cycle in native order, sequential colors sample evenly, and cyclic maps omit the repeated endpoint. name n">

<a id="palette"></a>

## `palette`

<!-- api-page:palette -->

Create a palette: categorical colors cycle in native order, sequential colors sample evenly, and cyclic maps omit the repeated endpoint.

Returns: list

Positional parameters: `name`, `n`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Preset name | tab10 |
| `n` | integer \| null | 0–10,000; null uses the native LUT size | null |

Runnable example · [palette.lay](../../examples/manual/palette.lay)

</section>

<section class="api-entry" data-search="dict.keys Return dictionary keys as a list in insertion order.">

<a id="dict-keys"></a>

## `dict.keys`

<!-- api-page:dict.keys -->

Return dictionary keys as a list in insertion order.

Returns: list

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [dict-keys.lay](../../examples/manual/dict-keys.lay)

</section>

<section class="api-entry" data-search="dict.values Return values in insertion order, preserving units and object types.">

<a id="dict-values"></a>

## `dict.values`

<!-- api-page:dict.values -->

Return values in insertion order, preserving units and object types.

Returns: list

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [dict-values.lay](../../examples/manual/dict-values.lay)

</section>

<section class="api-entry" data-search="dict.items Return key/value pairs in insertion order for loop unpacking.">

<a id="dict-items"></a>

## `dict.items`

<!-- api-page:dict.items -->

Return key/value pairs in insertion order for loop unpacking.

Returns: list

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [dict-items.lay](../../examples/manual/dict-items.lay)

</section>

<section class="api-entry" data-search="dict.get Look up a string key; return default when missing, or null by default. key default">

<a id="dict-get"></a>

## `dict.get`

<!-- api-page:dict.get -->

Look up a string key; return default when missing, or null by default.

Returns: value

Positional parameters: `key`, `default`.

Required: `key`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `key` | string | Dictionary key | — |
| `default` | value | Default for a missing key | null |

Runnable example · [dict-get.lay](../../examples/manual/dict-get.lay)

</section>

<section class="api-entry" data-search="dict.update Return a merged dictionary; existing keys keep their position and new keys append. The original remains unchanged. other">

<a id="dict-update"></a>

## `dict.update`

<!-- api-page:dict.update -->

Return a merged dictionary; existing keys keep their position and new keys append. The original remains unchanged.

Returns: dict

Positional parameters: `other`.

Required: `other`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `other` | dict | Dictionary to merge | — |

Runnable example · [dict-update.lay](../../examples/manual/dict-update.lay)

</section>

<section class="api-entry" data-search="cmap.sample Sample a finite normalized position, clamping values outside zero to one. t">

<a id="cmap-sample"></a>

## `cmap.sample`

<!-- api-page:cmap.sample -->

Sample a finite normalized position, clamping values outside zero to one.

Returns: color

Positional parameters: `t`.

Required: `t`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `t` | number | Finite normalized position | — |

Runnable example · [cmap-sample.lay](../../examples/manual/cmap-sample.lay)

</section>

<section class="api-entry" data-search="cmap.colors Return a palette with native size by default; categorical colors cycle, sequential maps sample evenly and cyclic maps omit the repeated endpoint. n">

<a id="cmap-colors"></a>

## `cmap.colors`

<!-- api-page:cmap.colors -->

Return a palette with native size by default; categorical colors cycle, sequential maps sample evenly and cyclic maps omit the repeated endpoint.

Returns: list

Positional parameters: `n`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `n` | integer \| null | 0–10,000; null uses native size | null |

Runnable example · [cmap-colors.lay](../../examples/manual/cmap-colors.lay)

</section>

<section class="api-entry" data-search="cmap.reversed Return a reversed colormap using Matplotlib native reversed lookup tables.">

<a id="cmap-reversed"></a>

## `cmap.reversed`

<!-- api-page:cmap.reversed -->

Return a reversed colormap using Matplotlib native reversed lookup tables.

Returns: cmap

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [cmap-reversed.lay](../../examples/manual/cmap-reversed.lay)

</section>

<section class="api-entry" data-search="shadow 阴影 / Alpha-based shadow color opacity blur spread mode target offset">

<a id="shadow"></a>

## `shadow`

<!-- api-page:shadow -->

阴影 / Alpha-based shadow

Returns: shadow

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `color` | color | color | #000000 |
| `opacity` | value | opacity | 0.5 |
| `blur` | length / canvas unit | blur | 1mm |
| `spread` | length / canvas unit | spread | 0mm |
| `mode` | "outer" \| "inner" | mode<br>`outer`: outer<br>`inner`: inner | outer |
| `target` | "content" \| "object" | target<br>`content`: content<br>`object`: object | content |
| `offset` | (length,length) / canvas unit | offset | (1mm,1mm) |

Runnable example · [shadow.lay](../../examples/manual/shadow.lay)

</section>

<section class="api-entry" data-search="glow 发光 / Alpha-based glow color opacity blur spread mode target">

<a id="glow"></a>

## `glow`

<!-- api-page:glow -->

发光 / Alpha-based glow

Returns: glow

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `color` | color | color | #ffffff |
| `opacity` | value | opacity | 1 |
| `blur` | length / canvas unit | blur | 1mm |
| `spread` | length / canvas unit | spread | 0mm |
| `mode` | "outer" \| "inner" | mode<br>`outer`: outer<br>`inner`: inner | outer |
| `target` | "content" \| "object" | target<br>`content`: content<br>`object`: object | content |

Runnable example · [glow.lay](../../examples/manual/glow.lay)

</section>

<section class="api-entry" data-search="text_path 沿本地单条开放路径排字 / Typeset on one local open path path start align reverse">

<a id="text_path"></a>

## `text_path`

<!-- api-page:text_path -->

沿本地单条开放路径排字 / Typeset on one local open path

Returns: text_path

Positional parameters: `path`.

Required: `path`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `path` | material | path | — |
| `start` | length / canvas unit | start | 0mm |
| `align` | "left" \| "center" \| "right" | align<br>`left`: left<br>`center`: center<br>`right`: right | left |
| `reverse` | boolean | reverse | false |

Runnable example · [text_path.lay](../../examples/manual/text_path.lay)

</section>

<section class="api-entry" data-search="text_warp 弧形、波浪或四角透视变形 / Arc, wave or perspective warp kind angle amplitude wavelength phase corners">

<a id="text_warp"></a>

## `text_warp`

<!-- api-page:text_warp -->

弧形、波浪或四角透视变形 / Arc, wave or perspective warp

Returns: text_warp

Positional parameters: `kind`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `kind` | "arc" \| "wave" \| "perspective" | kind<br>`arc`: arc<br>`wave`: wave<br>`perspective`: perspective | arc |
| `angle` | angle | angle | 45deg |
| `amplitude` | length / canvas unit | amplitude | 2mm |
| `wavelength` | length / canvas unit | wavelength | 20mm |
| `phase` | angle | phase | 0deg |
| `corners` | (length,length)[] / canvas unit | corners | — |

Runnable example · [text_warp.lay](../../examples/manual/text_warp.lay)

</section>

<section class="api-entry" data-search="text_extrude 二维矢量挤出 / Two-dimensional vector extrusion depth angle color">

<a id="text_extrude"></a>

## `text_extrude`

<!-- api-page:text_extrude -->

二维矢量挤出 / Two-dimensional vector extrusion

Returns: text_extrude

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `depth` | length / canvas unit | depth | 1mm |
| `angle` | angle | angle | 45deg |
| `color` | color | color | #555555 |

Runnable example · [text_extrude.lay](../../examples/manual/text_extrude.lay)

</section>

<section class="api-entry" data-search="arrow Create a reusable filled straight arrow. Connect anchors using start/end in add, and style with fill, border_* and effects. length angle dx dy shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow"></a>

## `arrow`

<!-- api-page:arrow -->

Create a reusable filled straight arrow. Connect anchors using start/end in add, and style with fill, border_* and effects.

Returns: Reusable filled arrow material.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `length` | length / canvas unit | Nonnegative line length; mutually exclusive with dx/dy | — |
| `angle` | angle / deg | Local direction: 0 right, 90 down; required explicitly for zero length | 0deg |
| `dx` | length / canvas unit | Horizontal line displacement; requires dy, exclusive with length/angle | — |
| `dy` | length / canvas unit | Vertical line displacement; requires dx, exclusive with length/angle | — |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | #000000 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arrow.lay](../../examples/manual/arrow.lay)

</section>

<section class="api-entry" data-search="arrow.arc Append straight triangular heads along an arc shaft’s endpoint tangents. The total sweep includes heads; connections solve for the complete endpoints. radius start_angle sweep_angle shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-arc"></a>

## `arrow.arc`

<!-- api-page:arrow.arc -->

Append straight triangular heads along an arc shaft’s endpoint tangents. The total sweep includes heads; connections solve for the complete endpoints.

Returns: Reusable filled arrow material.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `radius` | length / canvas unit | Radius of the arc shaft centerline; positive locally, signed for clockwise/counterclockwise minor connections. Endpoint constraints include heads | — |
| `start_angle` | angle | Polar angle of the final logical start around the circle center; solved from endpoints for connections | 0deg |
| `sweep_angle` | angle | Total polar sweep including heads; positive clockwise, 0 < absolute value < 360deg, with positive remaining shaft sweep | — |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | #000000 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arrow-arc.lay](../../examples/manual/arrow-arc.lay)

</section>

<section class="api-entry" data-search="arrow.bent Create an L-shaped arrow with centerline span and corner radius, optionally connected between anchors. span corner_radius shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-bent"></a>

## `arrow.bent`

<!-- api-page:arrow.bent -->

Create an L-shaped arrow with centerline span and corner radius, optionally connected between anchors.

Returns: Reusable filled arrow material.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `span` | (length,length) / canvas unit | Horizontal and vertical centerline span | (30mm,20mm) |
| `corner_radius` | length / canvas unit | Centerline corner radius; zero makes a sharp corner | min(span)/4 |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | #000000 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arrow-bent.lay](../../examples/manual/arrow-bent.lay)

</section>

<section class="api-entry" data-search="arrow.uturn Create a U-turn arrow. Endpoint connections transform its centerline while retaining physical shaft and head dimensions. span corner_radius shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-uturn"></a>

## `arrow.uturn`

<!-- api-page:arrow.uturn -->

Create a U-turn arrow. Endpoint connections transform its centerline while retaining physical shaft and head dimensions.

Returns: Reusable filled arrow material.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `span` | (length,length) / canvas unit | Horizontal and vertical centerline span | (30mm,20mm) |
| `corner_radius` | length / canvas unit | Centerline corner radius; zero makes a sharp corner | min(span)/4 |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | #000000 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arrow-uturn.lay](../../examples/manual/arrow-uturn.lay)

</section>

<section class="api-entry" data-search="arrow.chevron Create a single-headed notched arrow whose tail and shaft share one continuous closed silhouette. length angle dx dy notch_depth shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-chevron"></a>

## `arrow.chevron`

<!-- api-page:arrow.chevron -->

Create a single-headed notched arrow whose tail and shaft share one continuous closed silhouette.

Returns: Reusable filled arrow material.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `length` | length / canvas unit | Nonnegative line length; mutually exclusive with dx/dy | — |
| `angle` | angle / deg | Local direction: 0 right, 90 down; required explicitly for zero length | 0deg |
| `dx` | length / canvas unit | Horizontal line displacement; requires dy, exclusive with length/angle | — |
| `dy` | length / canvas unit | Vertical line displacement; requires dx, exclusive with length/angle | — |
| `notch_depth` | length / canvas unit | Notch depth at the unheaded tail | tail shaft width |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | #000000 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arrow-chevron.lay](../../examples/manual/arrow-chevron.lay)

</section>

<section class="api-entry" data-search="arrow.path Preserve a complete custom open path as the shaft and append straight triangular heads along its outward endpoint tangents; supports variable width and independent head sizes. path shaft_width heads head_size start_head_size end_head_size class fill border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects three_d">

<a id="arrow-path"></a>

## `arrow.path`

<!-- api-page:arrow.path -->

Preserve a complete custom open path as the shaft and append straight triangular heads along its outward endpoint tangents; supports variable width and independent head sizes.

Returns: Reusable filled arrow material.

Required: `path`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `path` | material | One open path material with its original curve segments preserved; source endpoints are necks and tips extend outward | — |
| `shaft_width` | length \| (length,length) \| (number,length)[] | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation | 3mm |
| `heads` | "start" \| "end" \| "both" | Head endpoints; chevrons support one head only<br>`start`: Start head<br>`end`: End head<br>`both`: Both heads | end |
| `head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | twice the corresponding neck width |
| `start_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `end_head_size` | (length,length) / canvas unit | Head longitudinal length and transverse width; endpoint sizes override head_size | head_size |
| `class` | string | Space-separated LCSS class names | "" |
| `fill` | paint | Interior color, gradient, pattern or image paint | #000000 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `three_d` | three_d | Object-level 3D appearance | none |

Runnable example · [arrow-path.lay](../../examples/manual/arrow-path.lay)

</section>

<section class="api-entry" data-search="step Create a presentation step; actions run in parallel, followed by a 1s hold. name duration hold start">

<a id="step"></a>

## `step`

<!-- api-page:step -->

Create a presentation step; actions run in parallel, followed by a 1s hold.

Returns: Presentation step

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `name` | string | Step name | — |
| `duration` | time / time | Finite presentation window; required for infinite or paused effects | — |
| `hold` | time / time | Hold after animation window | 1s |
| `start` | "click" \| "after-previous" | click: manual trigger; after-previous: start after the previous step hold, or on page entry for the first step.<br>`click`: Start when the user advances.<br>`after-previous`: Start after the previous step hold; the first step starts on page entry. | click |

Runnable example · [step.lay](../../examples/manual/step.lay)

</section>

<section class="api-entry" data-search="animate Animate a placed instance in this step. Temporary classes supply CSS values; explicit arguments override them. target class name duration delay easing iterations direction fill vars play_state start">

<a id="animate"></a>

## `animate`

<!-- api-page:animate -->

Animate a placed instance in this step. Temporary classes supply CSS values; explicit arguments override them.

Returns: No return value

Positional parameters: `target`.

Required: `target`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `target` | instance | Placed instance returned by add() | — |
| `class` | string | Temporary CSS class list | — |
| `name` | string | Reference @keyframes by name | — |
| `duration` | time / time | Iteration duration | — |
| `delay` | time / time | Delay, including negative times | — |
| `easing` | string | CSS timing function | — |
| `iterations` | number \| string | Iteration count or infinite | — |
| `direction` | string | CSS animation direction | — |
| `fill` | string | CSS fill mode | — |
| `vars` | dict | CSS custom property overrides | — |
| `play_state` | string | CSS play state | — |
| `start` | "step" \| "with-previous" \| "after-previous" | step, with-previous, or after-previous. Delay is relative to the selected action boundary.<br>`step`: Use the current step start.<br>`with-previous`: Use the previous action start.<br>`after-previous`: Use the previous action end; the preceding action must have a finite duration. | step |

Runnable example · [animate.lay](../../examples/manual/animate.lay)

</section>

<section class="api-entry" data-search="video Define local video material, place with add, and bind playback using canvas.play or step.play. src size class background padding border_radius border_color border_width border_style border_dash border_dash_offset border_cap border_join border_miter_limit border_opacity effects poster">

<a id="video"></a>

## `video`

<!-- api-page:video -->

Define local video material, place with add, and bind playback using canvas.play or step.play.

Returns: material

Positional parameters: `src`.

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local resource path relative to the defining file | — |
| `size` | (length \| auto, length \| auto) / canvas unit | Physical (width,height); auto preserves aspect or natural layout | — |
| `class` | string | Space-separated LCSS class names | "" |
| `background` | paint | Background paint for the object region, separate from text or lines | none |
| `padding` | length \| length[] / canvas unit | Inner spacing; one value or top, right, bottom, left | 0 |
| `border_radius` | length / canvas unit | Physical corner radius of the box | 0 |
| `border_color` | color | Closed-outline color; none disables the border | none |
| `border_width` | length / pt | Closed-outline width; unitless values are pt | — |
| `border_style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" | Border line pattern, independent of fill<br>`none`: Do not draw this item<br>`solid`: Continuous solid stroke<br>`dashed`: Dashed stroke; explicit dash values override the pattern<br>`dotted`: Dotted stroke<br>`dash_dot`: Dash-dot stroke<br>`double`: Double compound stroke<br>`triple`: Triple compound stroke | solid |
| `border_dash` | length[] / pt | Alternating border segments and gaps, in pairs | — |
| `border_dash_offset` | length / pt | Border dash phase; unitless values are pt | 0 |
| `border_cap` | "butt" \| "round" \| "square" | Outline dash endpoint shape<br>`butt`: Flat cap; does not extend beyond the endpoint<br>`round`: Round cap; extends half the stroke width<br>`square`: Square cap; extends half the stroke width | butt |
| `border_join` | "miter" \| "round" \| "bevel" | Outline join<br>`miter`: Extend edges to a pointed join, subject to the miter limit<br>`round`: Join adjacent stroke edges with a circular arc<br>`bevel`: Cut off the corner with a straight edge | miter |
| `border_miter_limit` | value | Maximum miter extension relative to line width | 4 |
| `border_opacity` | value | Independent border opacity, 0–1 | 1 |
| `effects` | effect[] | Shadow, glow, reflection and soft-edge effects | [] |
| `poster` | string | Optional poster image path | — |

Runnable example · [video.lay](../../examples/manual/video.lay)

</section>

<section class="api-entry" data-search="audio Define local audio for canvas.play, step.play or document.play. src">

<a id="audio"></a>

## `audio`

<!-- api-page:audio -->

Define local audio for canvas.play, step.play or document.play.

Returns: audio material

Positional parameters: `src`.

Required: `src`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `src` | string | Local resource path relative to the defining file | — |

Runnable example · [audio.lay](../../examples/manual/audio.lay)

</section>

<section class="api-entry" data-search="canvas.play Bind page, step or document playback using an independent media clock. target trigger delay trim_start trim_end loop volume muted export_start">

<a id="canvas-play"></a>

## `canvas.play`

<!-- api-page:canvas.play -->

Bind page, step or document playback using an independent media clock.

Returns: none

Positional parameters: `target`.

Required: `target`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `target` | instance \| audio | Placed video instance or audio material | — |
| `trigger` | "auto" \| "click" | Start automatically with the page/step, or independently on a video click.<br>`auto`: Start with the page, step or document<br>`click`: Toggle the video independently by clicking | — |
| `delay` | time / s/ms | Delay after the start condition is met, in s/ms. | — |
| `trim_start` | time / s/ms | Absolute source time at the start of the clip, in s/ms. | — |
| `trim_end` | time / s/ms | Absolute source time at the end of the clip, in s/ms. | — |
| `loop` | bool | Loop the trimmed source interval. | — |
| `volume` | number | Playback volume from 0 to 1; defaults to 1. | — |
| `muted` | bool | Mute the track while retaining video frames. | — |
| `export_start` | time / s/ms | Explicit page-local MP4 start time for click-triggered video, in s/ms. | — |

Runnable example · [canvas-play.lay](../../examples/manual/canvas-play.lay)

</section>

<section class="api-entry" data-search="step.play Bind page, step or document playback using an independent media clock. target trigger delay trim_start trim_end loop volume muted export_start">

<a id="step-play"></a>

## `step.play`

<!-- api-page:step.play -->

Bind page, step or document playback using an independent media clock.

Returns: none

Positional parameters: `target`.

Required: `target`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `target` | instance \| audio | Placed video instance or audio material | — |
| `trigger` | "auto" \| "click" | Start automatically with the page/step, or independently on a video click.<br>`auto`: Start with the page, step or document<br>`click`: Toggle the video independently by clicking | — |
| `delay` | time / s/ms | Delay after the start condition is met, in s/ms. | — |
| `trim_start` | time / s/ms | Absolute source time at the start of the clip, in s/ms. | — |
| `trim_end` | time / s/ms | Absolute source time at the end of the clip, in s/ms. | — |
| `loop` | bool | Loop the trimmed source interval. | — |
| `volume` | number | Playback volume from 0 to 1; defaults to 1. | — |
| `muted` | bool | Mute the track while retaining video frames. | — |
| `export_start` | time / s/ms | Explicit page-local MP4 start time for click-triggered video, in s/ms. | — |

Runnable example · [step-play.lay](../../examples/manual/step-play.lay)

</section>

<section class="api-entry" data-search="document.play Bind page, step or document playback using an independent media clock. target trigger delay trim_start trim_end loop volume muted export_start">

<a id="document-play"></a>

## `document.play`

<!-- api-page:document.play -->

Bind page, step or document playback using an independent media clock.

Returns: none

Positional parameters: `target`.

Required: `target`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `target` | audio | Audio material that continues across pages | — |
| `trigger` | "auto" | Start automatically with the page/step, or independently on a video click.<br>`auto`: Start with the page, step or document | — |
| `delay` | time / s/ms | Delay after the start condition is met, in s/ms. | — |
| `trim_start` | time / s/ms | Absolute source time at the start of the clip, in s/ms. | — |
| `trim_end` | time / s/ms | Absolute source time at the end of the clip, in s/ms. | — |
| `loop` | bool | Loop the trimmed source interval. | — |
| `volume` | number | Playback volume from 0 to 1; defaults to 1. | — |
| `muted` | bool | Mute the track while retaining video frames. | — |
| `export_start` | time / s/ms | Explicit page-local MP4 start time for click-triggered video, in s/ms. | — |

Runnable example · [document-play.laydoc](../../examples/manual/document-play.laydoc)

</section>

<section class="api-entry" data-search="reflection Create a fading mirrored reflection of the visible subject. distance length opacity fade blur target">

<a id="reflection"></a>

## `reflection`

<!-- api-page:reflection -->

Create a fading mirrored reflection of the visible subject.

Returns: reflection

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `distance` | length / canvas unit | Gap below the subject | 1mm |
| `length` | value | Reflected fraction of subject height, 0–1 | 0.5 |
| `opacity` | value | Starting opacity, 0–1 | 0.4 |
| `fade` | value | Fade amount, 0–1 | 1 |
| `blur` | length / canvas unit | Gaussian blur standard deviation | 0mm |
| `target` | "content" \| "object" | Effect target<br>`content`: content<br>`object`: object | content |

Runnable example · [reflection.lay](../../examples/manual/reflection.lay)

</section>

<section class="api-entry" data-search="soft_edge Soften the visible silhouette radius target">

<a id="soft_edge"></a>

## `soft_edge`

<!-- api-page:soft_edge -->

Soften the visible silhouette

Returns: soft_edge

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `radius` | length / canvas unit | Inward softening width | 1mm |
| `target` | "content" \| "object" | Effect target<br>`content`: content<br>`object`: object | content |

Runnable example · [soft_edge.lay](../../examples/manual/soft_edge.lay)

</section>

<section class="api-entry" data-search="three_d Object-level 3D appearance depth rotation bevel_top bevel_bottom projection distance material light_direction light_color intensity ambient">

<a id="three_d"></a>

## `three_d`

<!-- api-page:three_d -->

Object-level 3D appearance

Returns: three_d

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `depth` | length / canvas unit | Total thickness centered on the object plane | 2mm |
| `rotation` | (angle,angle,angle) | Rotate around the center in X, Y, Z order | (0deg,0deg,0deg) |
| `bevel_top` | (length,length) / canvas unit | Front bevel width and height | (0mm,0mm) |
| `bevel_bottom` | (length,length) / canvas unit | Back bevel width and height | (0mm,0mm) |
| `projection` | "orthographic" \| "perspective" | Projection<br>`orthographic`: orthographic<br>`perspective`: perspective | orthographic |
| `distance` | length / canvas unit | Perspective camera distance from the object center | 500mm |
| `material` | "flat" \| "matte" \| "plastic" \| "metal" | Surface material<br>`flat`: flat<br>`matte`: matte<br>`plastic`: plastic<br>`metal`: metal | matte |
| `light_direction` | (number,number,number) | Direction toward light; right, down, toward viewer are positive | (-1,-1,2) |
| `light_color` | color | Light color | #ffffff |
| `intensity` | value | Nonnegative light intensity | 1 |
| `ambient` | value | Ambient intensity, 0–1 | 0.25 |

Runnable example · [three_d.lay](../../examples/manual/three_d.lay)

</section>

<section class="api-entry" data-search="region Create a zero-ink geometric layout region material. Place it with canvas.add or group.add to obtain a layout instance with 9 standard anchors and .size / .width / .height / .bounds for slide templates and multi-column layouts. size">

<a id="region"></a>

## `region`

<!-- api-page:region -->

Create a zero-ink geometric layout region material. Place it with canvas.add or group.add to obtain a layout instance with 9 standard anchors and .size / .width / .height / .bounds for slide templates and multi-column layouts.

Returns: Placeable zero-ink layout region material.

Positional parameters: `size`.

Required: `size`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `size` | (length, length) / canvas unit | 2D physical dimensions (width, height); both lengths must be positive, auto is unsupported | — |

Runnable example · [region.lay](../../examples/manual/region.lay)

</section>

<section class="api-entry" data-search="canvas.slots Functionally project a new canvas handle carrying read-only named slots (e.g. p.slots(body=body, left=left, right=right)) without mutating the original handle. Slot names cannot shadow built-in canvas members or overwrite existing slots.">

<a id="canvas-slots"></a>

## `canvas.slots`

<!-- api-page:canvas.slots -->

Functionally project a new canvas handle carrying read-only named slots (e.g. p.slots(body=body, left=left, right=right)) without mutating the original handle. Slot names cannot shadow built-in canvas members or overwrite existing slots.

Returns: A new canvas handle carrying the read-only named slots.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |

Runnable example · [canvas-slots.lay](../../examples/manual/canvas-slots.lay)

</section>

<section class="api-entry" data-search="dict.set Return a new dictionary with key bound to value; existing keys preserve order, new keys append at the end, and the original dictionary is unchanged. key value">

<a id="dict-set"></a>

## `dict.set`

<!-- api-page:dict.set -->

Return a new dictionary with key bound to value; existing keys preserve order, new keys append at the end, and the original dictionary is unchanged.

Returns: dict

Positional parameters: `key`, `value`.

Required: `key`, `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `key` | string | String dictionary key | — |
| `value` | value | Bound value | — |

Runnable example · [dict-set.lay](../../examples/manual/dict-set.lay)

</section>

<section class="api-entry" data-search="list.append Return a new list with value appended at the end, leaving the original list unchanged. value">

<a id="list-append"></a>

## `list.append`

<!-- api-page:list.append -->

Return a new list with value appended at the end, leaving the original list unchanged.

Returns: list

Positional parameters: `value`.

Required: `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `value` | value | Element to append | — |

Runnable example · [list-append.lay](../../examples/manual/list-append.lay)

</section>

<section class="api-entry" data-search="list.set Return a new list with the element at index (supports negative indices) replaced by value, leaving the original list unchanged. index value">

<a id="list-set"></a>

## `list.set`

<!-- api-page:list.set -->

Return a new list with the element at index (supports negative indices) replaced by value, leaving the original list unchanged.

Returns: list

Positional parameters: `index`, `value`.

Required: `index`, `value`.

| Parameter | Allowed type / unit | Meaning and choices | Default / inheritance |
| --- | --- | --- | --- |
| `index` | number | Integer index (negative counts from the end) | — |
| `value` | value | Replacement element value | — |

Runnable example · [list-set.lay](../../examples/manual/list-set.lay)

</section>

<a id="css-properties"></a>

## CSS properties

CSS property support is shared by the compiler, completion, hover and color editing. Unsupported CSS is recovered with one warning per file. Draft shadow longhands follow the rules in [LCSS](lcss.en.md#shadow-overrides).

| Property | Type / units | Meaning |
| --- | --- | --- |
| `font-family` | string \| string[] / none | System family, font file path or ordered list. No body fonts are bundled; missing glyphs warn and render as boxes. |
| `math-font` | string / none | Math font: ratex-katex by default, or an installed font name / file path with an OpenType MATH table. Legacy mathjax-* names warn and map to the default. |
| `math-text-fallback` | boolean / none | Shape formula text with font_family and text fallback using actual glyph metrics; false checks only math-font coverage. Mathematical symbols retain math_font. |
| `font-size` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Font size; nonzero CSS lengths require units. Inherits when omitted; em and percentages use the parent font size. |
| `font-weight` | number \| keyword / none | Font weight from 1 to 1000; normal=400, bold/bolder=700 and lighter=300. Relative weight keywords currently use these fixed mappings. |
| `font-style` | "normal" \| "italic" \| "oblique" / none | normal, italic or oblique; oblique currently maps to italic. |
| `color` | color / none | Text color; currentColor lets borders and shadows use the computed color. |
| `text-align` | "left" \| "center" \| "right" \| "justify" \| "distributed" / none | Inherited horizontal text alignment. An explicit align argument takes precedence. |
| `line-height` | length \| number / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | An explicit length or unitless font-size multiplier; defaults to 1.2 times font size. |
| `background` | paint / none | Background paint for the object region, separate from text or lines |
| `padding` | length \| length[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Inner spacing; 1–4 CSS lengths follow all, vertical/horizontal, top/horizontal/bottom, or top/right/bottom/left ordering. |
| `border-radius` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Uniform box corner radius; nonzero lengths need units and percentages use the layout box. Separate corners and elliptical radii are unsupported. |
| `border-color` | color / none | Closed-outline color; none disables the border |
| `border-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Closed-outline width; nonzero CSS lengths need units. thin/medium/thick mean 1/3/5 layout px. |
| `border-style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" / none | Border line pattern, independent of fill |
| `border-dash` | length[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Alternating border dash and gap CSS lengths; paired values with units on nonzero lengths. |
| `border-dash-offset` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Border dash phase; a signed CSS length, with units required for nonzero values. |
| `border-cap` | "butt" \| "round" \| "square" / none | Outline dash endpoint shape |
| `border-join` | "miter" \| "round" \| "bevel" / none | Outline join |
| `border-miter-limit` | value / none | Maximum miter extension relative to line width |
| `border-opacity` | value / none | Independent border opacity, 0–1 |
| `line-color` | color / none | Open-line color; defaults to series or theme color |
| `line-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Open-line width; nonzero CSS lengths need units. thin/medium/thick mean 1/3/5 layout px. |
| `line-style` | "none" \| "solid" \| "dashed" \| "dotted" \| "dash_dot" \| "double" \| "triple" / none | Line pattern; double/triple retain transparent gaps |
| `line-dash` | length[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Alternating dash and gap CSS lengths; nonzero lengths require units. |
| `line-dash-offset` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Line dash phase; a signed CSS length, with units required for nonzero values. |
| `line-cap` | "butt" \| "round" \| "square" / none | Open endpoint shape |
| `line-join` | "miter" \| "round" \| "bevel" / none | Line segment join |
| `line-miter-limit` | value / none | Maximum miter extension relative to line width |
| `line-opacity` | value / none | Independent line opacity, 0–1 |
| `fill` | paint / none | Interior color, gradient, hatch or image paint; none disables fill. |
| `opacity` | value / none | Object opacity from 0 to 1; multiplied by ancestor opacity. |
| `tick-font-size` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Tick-label font size; an explicit CSS length, inheriting font size by default. |
| `label-font-size` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Axis-label font size; an explicit CSS length, inheriting font size by default. |
| `tick-color` | color / none | Tick and tick-label color |
| `grid-color` | color / none | Grid-line color |
| `grid-line-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Grid width; an explicit CSS length, defaulting to 0.3pt. |
| `grid-line-dash` | value / none | Grid dash and gap lengths; units are required on nonzero CSS lengths. |
| `start-head` | head / none | Start head configuration; absent by default |
| `end-head` | head / none | End head configuration; absent by default |
| `start-cap` | "butt" \| "round" \| "square" / none | Independent endpoint cap; inherits line_cap |
| `end-cap` | "butt" \| "round" \| "square" / none | Independent endpoint cap; inherits line_cap |
| `text-fill` | paint / none | 字形填充 / Glyph paint; defaults to color |
| `text-stroke-color` | color / none | 字形描边颜色 / Glyph stroke color |
| `text-stroke-width` | length / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | 字形描边宽度 / Glyph stroke width |
| `effects` | effect[] / none | Shadow, glow, reflection and soft-edge effects |
| `path` | material / none | One open path material with its original curve segments preserved; source endpoints are necks and tips extend outward |
| `warp` | text_warp / none | 字形变形 / Text warp configuration |
| `extrude` | text_extrude / none | 二维矢量挤出 / Vector extrusion |
| `shaft-width` | length \| (length,length) \| (number,length)[] / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Shaft width: constant, start/end pair, or strictly increasing normalized shaft-arclength stops; piecewise linear interpolation |
| `heads` | "start" \| "end" \| "both" / none | Head endpoints; chevrons support one head only |
| `head-size` | (length,length) / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Head longitudinal length and transverse width; endpoint sizes override head_size |
| `start-head-size` | (length,length) / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Head longitudinal length and transverse width; endpoint sizes override head_size |
| `end-head-size` | (length,length) / explicit mm/cm/in/inch/pt/px or CSS relative units; px uses layout_dpi | Head longitudinal length and transverse width; endpoint sizes override head_size |
| `line` | shorthand / none | Stroke shorthand: width style color |
| `border` | shorthand / none | Stroke shorthand: width style color |
| `background-color` | color / none | Background color |
| `background-image` | paint / none | Gradients, images or patterns ordered front to back |
| `font` | string / none | Font shorthand: optional style and weight, required size and family, optional /line-height; resets those component properties. |
| `box-shadow` | "none" / none | Comma-separated box shadows: x/y offset, optional blur/spread/color and inset. First layer is on top; the shorthand resets all shadow components. |
| `text-shadow` | "none" / none | Glyph shadows |
| `filter` | "none" / none | A single drop-shadow() |
| `box-shadow-blur` | length-list / CSS lengths; px uses layout_dpi | CSS Borders 4 working draft: blur radius; preserves existing layers |
| `box-shadow-spread` | length-list / CSS lengths; px uses layout_dpi | CSS Borders 4 working draft: signed spread |
| `box-shadow-offset` | offset-list / CSS lengths; px uses layout_dpi | CSS Borders 4 working draft: offsets control shadow layers |
| `box-shadow-color` | color-list / none | CSS Borders 4 working draft: shadow colors |
| `box-shadow-position` | "inset" \| "outset" / none | CSS Borders 4 working draft: inset/outset |
| `animation` | motion / none | Shorthand for name, duration, easing, delay, iterations, direction, fill and play state; commas separate animations. |
| `animation-name` | motion / none | List of @keyframes names; none disables animation. |
| `animation-duration` | motion / none | Nonnegative duration per iteration in s/ms; default 0s means an effect class alone may not play. |
| `animation-delay` | motion / none | Delay in s/ms relative to the action start; negative values start partway through. |
| `animation-timing-function` | motion / none | linear, the ease family, cubic-bezier() or steps(); controls progress between keyframes. |
| `animation-iteration-count` | motion / none | Nonnegative iteration count, including fractions or infinite; infinite animation needs a finite step window. |
| `animation-direction` | motion / none | normal, reverse, alternate or alternate-reverse; sets iteration direction. |
| `animation-fill-mode` | motion / none | none, forwards, backwards or both; controls animated values outside the active interval. |
| `animation-play-state` | motion / none | running or paused; paused actions need a finite step window. |
| `transform` | motion / none | Ordered animated transform functions; order matters and static layout anchors stay unchanged. |
| `transform-origin` | motion / none | Animated transform origin; percentages use the untransformed layout box. |
| `backface-visibility` | motion / none | visible or hidden; controls the back face during 3D flips. |
| `visibility` | motion / none | visible or hidden; changes animated visibility without reflow. |
| `-laymesh-transition` | text / none | GL Transitions effect on entering this page; none switches immediately. |
| `-laymesh-transition-duration` | text / none | Page transition duration in ms or s. |
| `-laymesh-transition-timing-function` | text / none | Page transition easing, including cubic-bezier() and steps(). |
| `background-position` | string / none | Per-layer background position |
| `background-size` | string / none | Per-layer dimensions including auto/cover/contain |
| `background-repeat` | string / none | Per-layer tiling: repeat/no-repeat/space/round |
| `three-d` | three_d / none | Object-level 3D appearance |

## Geometry view types

[Anchors and path queries](anchors.en.md)

<section class="api-entry" data-search="instance">

### instance

Explicit geometry views of a placed instance.

| Selection | Type |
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

Layout box of a chart component.

| Selection | Type |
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

Layout bounds exclude stroke; path.bounds and ink.bounds enclose their geometry tightly. Box corners need not lie on the shape.

| Selection | Type |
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

Fill and stroke region, including caps, dashes and arrowheads.

| Selection | Type |
| --- | --- |
| `bounds` | `bounds` |
| `boundary` | `geometry_path` |

</section>

<section class="api-entry" data-search="geometry_path">

### geometry_path

Original vector path; indices follow source geometry.

The nine short names refer to `bounds`. Use geometric queries to get a point on the curve. `controls` and `at(t=...)` require a selected source segment.

| Selection | Type |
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



Index with an axis name, such as `chart.axes["x"]`; numeric indices are not axis names. The axis must have been declared before placement.

| Selection | Type |
| --- | --- |
| `[i]` | `axis_component` |

</section>

<section class="api-entry" data-search="axis_component">

### axis_component

Complete axis component; min/max denote domain endpoints, while spine selects the axis line.

| Selection | Type |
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



Index original subpaths in source order. Select one before continuous traversal, including `start`, `end`, `nodes`, `segments`, `at` and `between`.

| Selection | Type |
| --- | --- |
| `[i]` | `geometry_path` |

</section>

<section class="api-entry" data-search="segments">

### segments



Index original source segments, independently of render subdivision. On a selected segment, `at(t=...)` uses its raw parameter and `controls` exposes its control points.

| Selection | Type |
| --- | --- |
| `[i]` | `geometry_path` |

</section>

<section class="api-entry" data-search="components">

### components



Index tick label components in the axis component’s tick order, for example `chart.axes["x"].ticks[0].bounds`. Each component provides its own nine layout anchors.

| Selection | Type |
| --- | --- |
| `[i]` | `component` |

</section>

<section class="api-entry" data-search="path_nodes">

### path_nodes



Index the original connecting nodes; Bézier control points belong to `controls`. A corner node needs `with_side(...)` before a direction query.

| Selection | Type |
| --- | --- |
| `[i]` | `path_anchor` |

</section>

<section class="api-entry" data-search="control_nodes">

### control_nodes



Index the selected segment’s original control points. These are positional anchors and need not lie on the curve; they do not provide a path tangent.

| Selection | Type |
| --- | --- |
| `[i]` | `anchor` |

</section>

<section class="api-entry" data-search="anchor_collection">

### anchor_collection

Search candidates; explicit indexing is required even for a single result.

| Selection | Type |
| --- | --- |
| `[i]` | `path_anchor` |

</section>

<section class="api-entry" data-search="anchor">

### anchor



`x` and `y` are physical positions in the current container. Read them for numeric coordinates or offsets; `target` takes the anchor object itself.

| Selection | Type |
| --- | --- |
| `x` | `length` |
| `y` | `length` |

</section>

<section class="api-entry" data-search="path_anchor">

### path_anchor

Path position with tangent and left normal; corner direction must be selected explicitly.

| Selection | Type |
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



Two dimensionless components: `[0]` is the horizontal component and `[1]` the vertical component. Tangent and normal directions are normalized after the instance transform. Multiply by a length to obtain a physical offset.

| Selection | Type |
| --- | --- |
| `[i]` | `number` |

</section>

<section class="api-entry" data-search="step">

### step

Presentation step

| Selection | Type |
| --- | --- |
| `animate(...)` | `null` |
| `play(...)` | `null` |

</section>

<section class="api-entry" data-search="canvas">

### canvas

Physical page canvas; accepts materials, animation steps, and read-only named slots via slots(...).

| Selection | Type |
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

Reusable group container with local coordinates; assemble children via add/fuse and query dimensions before placement.

| Selection | Type |
| --- | --- |
| `width` | `number` |
| `height` | `number` |
| `size` | `list` |
| `top_left` | `anchor` |
| `bounds` | `bounds` |
| `add(...)` | `instance` |
| `fuse(...)` | `instance` |

</section>

## Value types

<section class="api-entry" data-search="dict">

### dict

Insertion-ordered value dictionary; assignment copies.

| Selection | Type |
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

Immutable named colormap.

| Selection | Type |
| --- | --- |
| `name` | `string` |
| `category` | `string` |
| `sample(...)` | `color` |
| `colors(...)` | `list` |
| `reversed(...)` | `cmap` |

</section>

<section class="api-entry" data-search="document">

### document

Ordered page orchestration.

| Selection | Type |
| --- | --- |
| `name` | `string` |
| `pages` | `list` |
| `meta` | `dict` |
| `add(...)` | `page` |
| `play(...)` | `null` |

</section>

<section class="api-entry" data-search="page">

### page

Independent page reference.

| Selection | Type |
| --- | --- |
| `id` | `string` |
| `name` | `string` |
| `src` | `string` |
| `meta` | `dict` |

</section>

<section class="api-entry" data-search="context">

### context

Read-only built-in compilation context providing entry-module status, page numbering, and document metadata; all fields are deterministic.

| Selection | Type |
| --- | --- |
| `is_main` | `bool` |
| `in_document` | `bool` |
| `page` | `page_context` |
| `doc` | `doc_context` |

</section>

<section class="api-entry" data-search="page_context">

### page_context

Read-only context for the current page (defaults to a single page in standalone .lay builds: number=1, index=0, total=1).

| Selection | Type |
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

Read-only context for the enclosing .laydoc document (empty name and empty dict standalone).

| Selection | Type |
| --- | --- |
| `name` | `string` |
| `meta` | `dict` |

</section>

<section class="api-entry" data-search="list">

### list

Immutable ordered list; appending or replacing elements returns a new list.

| Selection | Type |
| --- | --- |
| `append(...)` | `list` |
| `set(...)` | `list` |
| `[key]` | `value` |

</section>

<section class="api-entry" data-search="table">

### table

Read-only data table indexed by column name.

| Selection | Type |
| --- | --- |
| `keys(...)` | `list` |
| `values(...)` | `list` |
| `items(...)` | `list` |
| `get(...)` | `value` |
| `[key]` | `list` |

</section>

<section class="api-entry" data-search="string">

### string

Immutable UTF-8 string (normal strings render $...$ inline math; r"..." disables math parsing).

| Selection | Type |
| --- | --- |
| `[key]` | `string` |

</section>

<section class="api-entry" data-search="number">

### number

Unitless scalar or physical quantity (length, points, angle, duration).

| Selection | Type |
| --- | --- |

</section>

<section class="api-entry" data-search="bool">

### bool

Boolean value true or false.

| Selection | Type |
| --- | --- |

</section>

<section class="api-entry" data-search="color">

### color

Immutable color value.

| Selection | Type |
| --- | --- |

</section>

<section class="api-entry" data-search="null">

### null

Null value.

| Selection | Type |
| --- | --- |

</section>
