# Styles, documents and exports

Use a shared LCSS class when multiple plots, labels or ornaments should change together. A property explicitly supplied in the drawing overrides a stylesheet declaration. Omit that argument when the class must own the appearance. Read the active API index before adopting a CSS property from another engine.

The [research deck](../examples/deck.laydoc) orders [the question](../examples/slides/question.lay) and [the result](../examples/slides/result.lay) as separate pages. Document and page constructors belong in a `.laydoc`. Draw each slide in its own `.lay` source. Pages in this deck share physical size so a presentation has a consistent aspect ratio.

```sh
laymesh validate examples/deck.laydoc --warnings show
laymesh render examples/deck.laydoc -o talk.pptx
laymesh render examples/deck.laydoc -o slide.png --page 2 --dpi 150
laymesh render examples/curve.lay -o figure.pdf
laymesh render examples/curve.lay -o figure.tiff --dpi 600 --compression lzw
```

For a timed source, inspect a representative frame with `render --time` or `render --step`. Use `laymesh animate` for MP4 or GIF. A still PNG shows the selected state, while the deck and animation need their own playback check. For raster publication, inspect edges and glyphs at the target DPI. For PDF or SVG, open the final file at the target physical size.
