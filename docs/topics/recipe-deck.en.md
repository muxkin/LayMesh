# A two-slide research briefing

Introduce a research question and its concentration profile on matching 16:9 slides. A document file sets the order. Each slide is a Lay figure that can also render on its own.

<!-- example:examples/recipes/deck/briefing.laydoc -->

```laydoc
# Keep page IDs fixed when changing their order in the talk.
deck = document(name="Reading a diffusion profile")
deck.add(page(src="question.lay", id="question", name="Question"))
deck.add(page(src="profile.lay", id="profile", name="Concentration profile"))
```

![briefing.laydoc preview](../../site/media/recipes-deck-briefing-960.webp)

Source · [briefing.laydoc](../../examples/recipes/deck/briefing.laydoc) · Dependencies · [profile.csv](../../examples/recipes/deck/profile.csv), [profile.lay](../../examples/recipes/deck/profile.lay), [question.lay](../../examples/recipes/deck/question.lay)

<!-- /example -->

## Sequence the question and the evidence

The first slide asks how wide the interface is. The second shows an illustrative concentration profile against distance. At 8 µm the fraction is 0.50. The midpoint locates the interface. To quote a width, choose lower and upper thresholds and calculate the distance between the two crossings.

| File | Role | What to check when editing |
| --- | --- | --- |
| `briefing.laydoc` | Order the question and result pages | Unique page IDs and paths relative to the document |
| `question.lay` | Typeset the question | A 160 × 90 mm, independently renderable slide |
| `profile.lay` | Position axes, the curve and its annotation | Same physical page size as the title slide |
| `profile.csv` | Supply distance and fraction | `um` in micrometres and dimensionless `fraction` |

Select the second slide in the workspace when editing its curve. When moving a slide into another talk, keep the relative paths to its CSV and other assets intact. To add a slide, define the canvas in a new `.lay` file and register that file in the `.laydoc`.

## Export the talk and a single figure

Run these commands from the repository root. Use the PDF to check page order and text position, and the PPTX for the talk. A separate PNG of the result slide can go into a handout.

```sh
laymesh inspect examples/recipes/deck/briefing.laydoc --json
laymesh render examples/recipes/deck/briefing.laydoc -o briefing.pdf
laymesh render examples/recipes/deck/briefing.laydoc -o briefing.pptx
laymesh render examples/recipes/deck/briefing.laydoc --page 2 -o result.png --dpi 150
```

Page numbering for `--page` starts at 1. After changing the order, inspect `document.pages` for page IDs and names before updating the selected page number in an export command.

[Multi-page documents](documents.en.md) · [Presentation and export](export.en.md)
