# Multi-page documents

`.lay` defines an independent page. `.laydoc` orchestrates pages using the same Lay parser and language: variables, functions, conditions, loops and module imports. Each page retains its original `canvas` and remains independently renderable.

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

![report.laydoc preview](../../site/media/document-report-960.webp)

Source · [report.laydoc](../../examples/document/report.laydoc) · Dependencies · [cover.lay](../../examples/document/pages/cover.lay), [results.lay](../../examples/document/pages/results.lay), [summary.lay](../../examples/document/pages/summary.lay)

<!-- /example -->

## Create a document

`doc = document(name="Research report")` creates the one document in an orchestration entry. The default name is `Untitled`. `doc.pages` returns page references in insertion order.

<a id="page"></a>

## Declare pages

`cover = page(src="./pages/cover.lay", id="cover", name="Cover", meta={"section": "Overview"})` creates a lazy page reference. `src` is a local relative `.lay` path resolved against the calling file, including imported function definitions. IDs must be unique within a document and default to the file stem; names default to IDs; optional `meta` accepts a pure-data dictionary (strings, numbers, booleans, `null`, colors, lists, and nested dicts) exposed to the page as `ctx.page.meta`. Read `cover.id`, `cover.name`, `cover.src`, `cover.meta`, and `doc.meta` inside `.laydoc`.

Pages have independent variables, units, layout DPI and styles. Their assets remain relative to the original page file. Repeated source references with identical transitions and identical observed `ctx` values share one compiled scene within a full document compilation, with distinct IDs; template `.lay` files that read `ctx.page.number` or `ctx.page.meta` automatically compile per page.

<a id="ctx"></a>

## Automatic page numbers and read-only context (`ctx`)

Every `.lay` page and imported module has access to the read-only built-in object `ctx`. All fields are deterministic (no wall-clock time, randomness, environment variables, or host absolute paths). Binding a local variable named `ctx` shadows the built-in normally.

| Property | Type | Meaning | Standalone `.lay` default |
| --- | --- | --- | --- |
| `ctx.is_main` | `bool` | Lexical entry check: `true` in the directly compiled entry file and its functions; `false` inside imported modules and functions defined in them | `true` (`false` when imported) |
| `ctx.in_document` | `bool` | `true` when compiled as a page of a `.laydoc` document | `false` |
| `ctx.page.number` | `number` | 1-based page number | `1` |
| `ctx.page.index` | `number` | 0-based page index | `0` |
| `ctx.page.total` | `number` | Total page count in the document | `1` |
| `ctx.page.progress` | `number` | Normalized progress in `0.0..=1.0` (`index / (total - 1)` when `total > 1`, else `1.0`) | `1.0` |
| `ctx.page.is_first` / `ctx.page.is_last` | `bool` | Whether this page is the first / last page | `true` / `true` |
| `ctx.page.id` / `ctx.page.name` | `string` | Values from `page(id=..., name=...)` in `.laydoc` | `""` / `""` |
| `ctx.page.meta` | `dict` | Pure-data metadata dict from `page(meta={...})` | `{}` |
| `ctx.doc.name` / `ctx.doc.meta` | `string` / `dict` | Document name and metadata dict from `document(name=..., meta={...})` | `""` / `{}` |

Inside reusable component modules, `ctx.is_main` is lexical (`false` when imported) while `ctx.page.*` and `ctx.doc.*` dynamically reflect the calling page:

```lay fragment
# theme.lay — importable by slides and directly previewable on its own
export function footer() {
    author = ctx.doc.meta.get("author", "")
    return text(f"{author}  {ctx.page.number} / {ctx.page.total}", font_size=8pt)
}

if ctx.is_main {
    p = canvas(size=(120mm, 24mm))
    p.add(footer(), target=p.center, anchor=center)
}
```

Incremental multi-page compilation tracks the exact `ctx` fields each page reads: appending a new slide keeps cached pages intact unless they actually read `ctx.page.total`, `is_last`, or `progress`.

<a id="document.add"></a>

## Assemble pages

The document above uses `for p in pages { doc.add(p) }` to append the references in order.

Execution order determines page order. Reorder, add or remove list entries to manage pages. A document has 1–10,000 pages. Duplicate IDs, missing sources and page compilation errors are reported explicitly. Use `document(transition=...)` for a default and `page(transition=...)` for an override; `transition="none"` explicitly disables it. See [page transitions](page-transitions.en.md#transition).

## Export and preview

```sh
laymesh validate examples/document/report.laydoc
laymesh inspect examples/document/report.laydoc --json
laymesh render examples/document/report.laydoc -o report.pdf
laymesh render examples/document/report.laydoc -o results.png --page 2
laymesh render examples/document/report.laydoc -o page.png --all-pages
```

Page numbers start at 1. PDF exports the entire document by default, preserving each page's physical size and vector content. PPTX also exports the complete document by default, requiring equal canvas dimensions on every page. It embeds playable media and retains editable objects. Other formats require `--page N` or `--all-pages`; numbered batch exports remain available for PPTX too. See [media](media.en.md) for playback rules and the pending Windows acceptance checks.

VS Code previews offer page selection, opening page sources, exporting the current page and exporting the document PDF. Web previews use the same Rust/WASM orchestration and render the selected page. Stable IDs preserve selection when pages are reordered; removing the selected page produces an explicit error.

```python
from laymesh import render_document

result = render_document("examples/document/report.laydoc", output="report.pdf")
result = render_document("examples/document/report.laydoc", output="results.png", page=2)
```

`DocumentResult` provides `output`, `page` and `preview_jpeg`. Display it directly in a Notebook or use `%laymesh report.laydoc --page 2`. Native CPU previews use 192 DPI, quality 95, 4:4:4 JPEG. `preview_page=2` changes only the preview selection while exporting the entire PDF.

Complete example: [report.laydoc](../../examples/document/report.laydoc).
