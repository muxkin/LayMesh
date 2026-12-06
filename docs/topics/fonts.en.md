# Body fonts and Page preview

Text size is physical. A width constraint enables wrapping; spans mix colors, fonts, weights and formulas within a paragraph. Text measurement defines layout bounds, without glyph-outline anchors.

<!-- example:examples/manual/text.lay -->

```lay
# Minimal complete example: text
page=canvas(size=(100mm,75mm),background="#ffffff")
page.add(text("Wrapping preserves physical type size.",size=(45mm,auto),font_size=12pt),offset=(8mm,8mm))
```

![text.lay preview](../../site/media/manual-text-960.webp)

Source · [text.lay](../../examples/manual/text.lay)

<!-- /example -->

Reuse text with different placement widths to reflow each instance independently. font_family accepts names, file paths or ordered fallback lists. Include font resources when reproducing work across machines.

<!-- example:examples/gallery/typography/font.lay -->

```lay
# Gallery: typography / font
page = canvas(name="Embedded font", size=(120 mm, 80 mm), background="#f7f9fc")
font = ["DejaVu Sans", "Noto Sans CJK SC"]
heading = text(content="Embedded font", font_family=font, font_size=14 pt, color="#203864")
page.add(heading, target=page.top_left, offset=(7 mm, 5 mm))
# BEGIN DEMO
label = text(content="Signal 信号: fonts in priority order", font_family=font,
             font_size=13 pt, color="#087f8c")
page.add(label, target=page.top_left, offset=(9 mm, 34 mm))
# END DEMO
```

![font.lay preview](../../site/media/gallery-typography-font-960.webp)

Source · [font.lay](../../examples/gallery/typography/font.lay)

<!-- /example -->

font_weight is an integer from 100 to 900. Missing glyphs emit W_FONT and measured squares. System fonts are not bundled with documents. font_style accepts normal/italic variables or equivalent strings.

`font_family` accepts a system family name, a font-file path, or an ordered list. TTF, OTF, TTC, and OTC files are supported; select collection faces with `path#face name`. Relative paths resolve from the defining `.lay` module. The default is the system sans-serif family.

On Windows, use `"C:/Fonts/Example.ttf"` or `r"C:\Fonts\Example.ttf"`; backslashes in ordinary strings must be escaped. Pass dynamic Python paths as strings through a `{{font}}` binding instead of interpolating them into DSL source.

```lay
page=canvas(size=(100,40))
page.add(text("My data", font_family="Arial", font_size=12))
```

Missing fonts, unmatched weights, and missing glyphs produce source-located `W_FONT` warnings. Missing characters are drawn as vector boxes. SVG, PNG, and PDF export continue even with no system fonts available. `--warnings hide` and `LAYMESH_WARNINGS=hide` hide warning messages only.

The browser reads local fonts only with your permission. Use the preview Fonts menu to authorize installed fonts or load font files; user-provided data stays in this page's memory. Other unavailable fonts can still display boxes. Access to installed fonts is limited on the current HTTP preview address and remains to be checked on the HTTPS GitHub Pages site.

Common names such as Times New Roman, Arial, Helvetica, SimSun, SimHei, and KaiTi remain usable when the user supplies or authorizes those fonts. The Page does not bundle them or relabel the open fonts as those families. Existing examples use DejaVu Sans for English and scientific plots, and Noto Sans CJK SC for Chinese text.

Exports can embed the fonts actually used, with PDF subsetting. This does not bundle body fonts in the application. For reproducible output across systems, provide the same font files and check their licenses.
