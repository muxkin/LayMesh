# LayMesh documentation

[中文](README.zh-CN.md)

## Getting started

Install the engine, distinguish materials from instances and export your first figure.

### Environment

- [Installation and validation](topics/install.en.md) — Install the VS Code extension or Python package and verify it by rendering a figure.
- [Basic concepts](topics/concepts.en.md) — Distinguish the canvas, reusable materials and placed instances to understand when anchors become available.
- [Editor support](topics/editors.en.md) — Run live previews, navigate diagnostics and connect editors to the language server.
- [Desktop studio and .lmpk](topics/desktop.en.md) — Edit figures in the standalone desktop app, pack portable .lmpk archives and present on dual 4K screens.

### First figures

- [Your first layout](topics/first-layout.en.md) — Place text and shapes at physical positions, then arrange neighboring elements with anchors.
- [Your first data plot](topics/first-plot.en.md) — Turn measurements into a line plot with labeled axes and a legend.

## Layout and assets

Place images, vector graphics, text and formulas on a canvas with physical dimensions.

### Canvas and placement

- [Units and dimensions](topics/units.en.md) — Convert physical units and distinguish unitless data, layout DPI and export DPI.
- [Placement and anchors](topics/anchors.en.md) — Pick points from bounds, paths or ink, connect endpoints and rotate placed instances.
- [Groups and reuse](topics/groups.en.md) — Arrange materials in a group and reuse the composition through functions and modules.

### Images and vector artwork

- [Image import and cropping](topics/images.en.md) — Size and crop photographs and resolve image assets across module boundaries.
- [Shapes and paths](topics/shapes.en.md) — Construct lines, curves and closed paths with explicit strokes and caps.
- [Filled arrows](topics/arrows.en.md) — Configure arrow centerlines, heads and bends and attach endpoints to anchors.
- [Fills, gradients and outlines](topics/fills.en.md) — Apply solid paints, patterns and gradients and compose layered backgrounds.
- [Video and audio experiment](topics/media.en.md) — Trim videos, schedule independent audio and export presentations with embedded media.

### Typography and math

- [Text and fonts](topics/fonts.en.md) — Choose font fallback, wrapping, weight and span-level styling.
- [Mathematical formulas](topics/formulas.en.md) — Typeset display and inline math and check math fonts and PDF text extraction.
- [Artistic text, shadows and glow](topics/art-effects.en.md) — Combine glyph strokes, text on paths and object effects, and try effect presets.

## Scientific plotting

Build plots from data domains and axes, then control their physical dimensions, layers and annotations.

### Plot foundations

- [Plotting overview](topics/plot-reference.en.md) — Organize plots by data layer and find plotting methods and layout controls.
- [Plot area and physical size](topics/plot-area.en.md) — Align axes across panels by fixing the data rectangle's physical offset and size.
- [Axes and ticks](topics/axes.en.md) — Set axis domains, ticks and grids and format labels and scientific notation.
- [Data input and missing values](topics/data.en.md) — Read arrays or table columns and handle missing values and disconnected regions.
- [Legends and shared colorbars](topics/legends.en.md) — Position legends and give multiple panels a common color scale and colorbar.
- [Data anchors and annotations](topics/annotations.en.md) — Attach text and arrows to data points so annotations follow plot geometry.

### Cartesian plots

- [Lines and scatter](topics/line-scatter.en.md) — Combine scatter, lines, error bars and uncertainty bands in a shared data domain.
- [Bars and steps](topics/bars.en.md) — Draw bars with widths in data units and configure baselines and step layers.
- [Heatmaps and contours](topics/heatmaps.en.md) — Specify grid edges and contour levels and map values through color scales.
- [Multiple axes and breaks](topics/multi-axes.en.md) — Bind layers to named axes, configure breaks and inspect the visible domains.

### Statistical distributions

- [Statistical distributions](topics/hist-ecdf.en.md) — Compare histograms, empirical distributions, boxplots and violin plots.

### Polar plots

- [Polar and radar plots](topics/polar-projection.en.md) — Map angle and radius, choose polar layers and lay out radar charts.

## Figure recipes

Adapt complete projects for journal panels, microscopy plates, schematics and presentations.

### Paper figures

- [Two-column multipanel figure](topics/recipe-multipanel.en.md) — Align data rectangles on a two-column journal figure and position panel labels.
- [Microscopy plate](topics/recipe-microscopy.en.md) — Compose microscopy panels with cropped detail views and calibrated vector scale bars.
- [Mechanism schematic](topics/recipe-schematic.en.md) — Connect shapes, arrows and math in a schematic whose connections follow its nodes.
- [Python data figure](topics/recipe-python-data.en.md) — Bind NumPy or pandas data to a figure and save independently renderable source.

### Reports and presentations

- [Styles and animation projects](topics/style-animation-examples.en.md) — Compare theming and playback in styled cards, an artistic poster and a dashboard.
- [Research presentation](topics/recipe-deck.en.md) — Assemble separate page files into a presentation for a research meeting.

## Style and animation

Use shared stylesheets, keyframes and presentation steps to style and animate layouts.

### Styling

- [Style manual](topics/lcss.en.md) — Import stylesheets and separate theme choices from placement and data.
- [Selectors, variables and cascade](topics/style-cascade.en.md) — Resolve selector precedence, importance and declaration order and reuse styles with variables.
- [Appearance properties and units](topics/style-properties.en.md) — Look up units, inheritance, defaults and material support and diagnose incompatible CSS.
- [Shadows and effects](topics/style-shadows.en.md) — Stack inner and outer shadows and override individual offsets or blur radii.
- [Style and animation libraries](topics/style-libraries.en.md) — Import built-in libraries, extract shared themes and adapt third-party CSS.

### Motion and documents

- [Animation manual](topics/animation.en.md) — Add an entrance to a static layout and select click or automatic playback.
- [Custom keyframes](topics/animation-keyframes.en.md) — Turn keyframes into actions with durations, delays and repetitions.
- [Presentation and multiple pages](topics/animation-presentation.en.md) — Organize playback steps across pages and use presenter views and controls.
- [Multi-page documents](topics/documents.en.md) — Assemble independent pages into a document and export a selected page or the full deck.
- [Page transitions](topics/page-transitions.en.md) — Choose transitions between pages, set parameters and consult the GL transition catalog.
- [Export, compatibility and troubleshooting](topics/animation-export.en.md) — Export timelines, video and GIFs and inspect snapshots, fallbacks and diagnostics.

## Running and integration

Generate figures from the command line or Python, inspect diagnostics and export the required format.

### Run and export

- [Using the CLI](topics/cli.en.md) — Validate, inspect and export figures and look up command options.
- [Export formats and resolution](topics/export.en.md) — Choose vector or raster formats, control resolution and package an offline presentation.
- [Inspection and warnings](topics/diagnostics.en.md) — Use source locations and inspection output to diagnose layout, data and export problems.

### Python and notebooks

- [Python API](topics/python-reference.en.md) — Pass native arrays or DataFrames, save source and rerender outside Python.
- [Notebook Magic](topics/notebook.en.md) — Preview and export figures from notebook cells using variables from the running kernel.
- [Matplotlib import](topics/matplotlib.en.md) — Turn a Matplotlib figure into a placeable asset and choose vector or raster output.

### Developer interfaces

- [Library documentation comments](topics/library-docs.en.md) — Write bilingual function documentation for editor completion and hover help.
- [Rust / WASM API](topics/node.en.md) — Compile and render with Rust or WASM and handle resources and diagnostics.

## Interactive catalogs

Explore bundled styles and animations, check support and change the active example.

### Style libraries

- [Bootstrap](topics/style-bootstrap.en.md) — Search Bootstrap classes, preview supported styles and adjust parameters.
- [Open Props](topics/style-open-props.en.md) — Search Open Props variables and apply colors, gradients and shadows to objects.
- [Animate.css](topics/style-animate-library.en.md) — Search Animate.css classes and keyframes and inspect compatibility.

### Animation effects

- [All 97 effects](topics/animation-catalog.en.md) — Switch among 97 effects in a shared preview and find classes by effect family.

## Examples

Browse curated projects by task, preview their output and open their editable source.

### Gallery categories

- [Gallery index](gallery/README.en.md) — Browse curated source and output by category.
- [Positioning and anchors](gallery/positioning.en.md) — Explore curated positioning and anchors with source and editable previews.
- [Groups and modules](gallery/containers.en.md) — Explore curated groups and modules with source and editable previews.
- [Images and cropping](gallery/images.en.md) — Explore curated images and cropping with source and editable previews.
- [Shapes and paths](gallery/shapes.en.md) — Explore curated shapes and paths with source and editable previews.
- [Typography and math](gallery/typography.en.md) — Explore curated typography and math with source and editable previews.
- [Scripts and loops](gallery/scripting.en.md) — Explore curated scripts and loops with source and editable previews.
- [Themes and styles](gallery/styles.en.md) — Explore curated themes and styles with source and editable previews.
- [Scientific plots](gallery/plots.en.md) — Explore curated scientific plots with source and editable previews.
- [Notebook figures](gallery/notebook.en.md) — Explore curated notebook figures with source and editable previews.
- [Complete projects](gallery/comprehensive.en.md) — Explore curated complete projects with source and editable previews.

## Reference and development

Look up language rules and signatures, and explore engine architecture, migration and documentation maintenance.

### Language and APIs

- [Language reference](language-reference.en.md) — Consult executable syntax, value types, control flow and module scopes.
- [Public parameters](topics/interface-reference.en.md) — Look up registered parameters, types, defaults, allowed values and runnable examples.
- [API migration](topics/migration.en.md) — Replace obsolete sizing and appearance arguments and verify rendered output.
- [Release notes](topics/release-notes.en.md) — Track new features, rendering milestones and compatibility changes by release.

### Implementation and maintenance

- [Engine architecture](architecture.en.md) — Trace data from parsing and layout through rendering and export backends.
- [Building the documentation site](../site/README.en.md) — Build the static site, synchronize examples and verify browser workspaces and public links.
- [Playback implementation and verification](topics/animation-internals.en.md) — Understand motion sampling, draw and reveal effects and their verification.
