# Rust and browser WASM APIs

The engine is a Cargo workspace with no Node.js or npm requirement. Rust libraries and browser WebAssembly replace the former Node/TypeScript entry points.

```rust
use laymesh_core::engine::compile_file;
let scene = compile_file("figure.lay")?;
let svg = laymesh_render::render_svg(&scene)?;
```

For in-memory sources, call `compile_source(source, filename, Host)` and supply resources in `Host.files`. Native rendering discovers system fonts; WASM uses host-registered fonts; documentation pages register their supplied body fonts. Browser bindings expose `render(source, filename, files_json)` and `language_query(files_json, filename, method, offset, locale)`; language offsets use UTF-16. Both targets share parser, layout, font handling, and SVG rendering.

Python and Jupyter retain their public interfaces and invoke the native executable. `LAYMESH_CLI` overrides the native binary for development.

<!-- example:examples/vector.lay collapse -->

<details><summary>Full source (43 lines)</summary>

```lay
# Editable paths, gradient paint, colored spans and fused instances.
page = canvas(name="LayMesh vectors", size=(180 mm, 120 mm), background="#ffffff")

heading = text(spans=[span("Lay", color="#087f8c"), span("Mesh", color="#1d2640"), span("  vectors", color="#5b6680")],
               font_family="DejaVu Sans", font_size=20 pt)
page.add(heading, target=page.top_left, offset=(10 mm, 7 mm))

warm = linear_gradient(start=(0, 0), end=(1, 1),
                       stops=[(0, "#fff0ce"), (0.55, "#ff8a60"), (1, "#ad3462")])
cool = radial_gradient(center=(0.35, 0.3), radius=0.8,
                       stops=[(0, "#cbfff5"), (1, "#087f8c")])

wave = path(commands=[move_to(0 mm, 23 mm), cubic_to(14 mm, -5 mm, 31 mm, -5 mm, 45 mm, 23 mm),
                      cubic_to(31 mm, 40 mm, 14 mm, 40 mm, 0 mm, 23 mm), close()],
            fill=warm, border_color="#743152", border_width=0.5 mm)
page.add(wave, target=page.top_left, offset=(10 mm, 31 mm))

donut = ring(outer_radius=17 mm, inner_radius=8 mm, fill=cool,
             border_color="#087f8c", border_width=0.4 mm)
page.add(donut, target=page.top_left, offset=(72 mm, 37 mm))

burst = star(points=9, outer_radius=17 mm, inner_radius=11 mm,
             fill="#f2b544", border_color="#a45e23", border_width=0.4 mm)
page.add(burst, target=page.top_left, offset=(125 mm, 37 mm))

divider = polyline(points=[(0 mm, 0 mm), (52 mm, 0 mm), (55 mm, -3 mm),
                           (58 mm, 0 mm), (160 mm, 0 mm)],
                   line_color="#8c99ae", line_width=0.5 mm,
                   line_dash=[2 mm, 1 mm], line_cap=round, line_join=round)
page.add(divider, target=page.top_left, offset=(10 mm, 84 mm))

box = rect(size=(18 mm, 12 mm), fill="#087f8c")
left = page.add(box, target=page.top_left, offset=(10 mm, 96 mm))
page.add(box, target=page.top_left, offset=(142 mm, 96 mm))
stem = page.add(line(dx=30 mm, dy=0 mm, line_width=3 mm),
                target=page.top_left, offset=(42 mm, 102 mm))
joined = page.fuse(left, stem, points=(left.middle_right, stem.start),
                   bridge_width=3 mm, junction=round, radius=1.5 mm,
                   fill="#087f8c", border_color="none")
tip = page.add(line(end_head=head(), dx=22 mm, dy=0 mm, line_color="#a45e23", line_width=1.5 mm),
               target=joined.middle_right, offset=(5 mm, 0 mm))
page.add(sector(radius=6 mm, start=-45 deg, end=45 deg, fill="#f2b544"),
         target=tip.end, offset=(3 mm, -6 mm))
```

</details>

![vector.lay preview](../../site/media/vector-960.webp)

Source · [vector.lay](../../examples/vector.lay)

<!-- /example -->

## Minimal Rust source

```rust
use laymesh_core::{engine::compile_source, model::Host};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source = "page=canvas(size=(60mm,40mm))\npage.add(rect(size=(30mm,20mm),fill=\"#087f8c\"))";
    let scene = compile_source(source, "/figure.lay", Host::default())?;
    std::fs::write("figure.svg", laymesh_render::render_svg(&scene)?)?;
    std::fs::write("figure.pdf", laymesh_render::render_pdf(&scene)?)?;
    std::fs::write("figure.png", laymesh_render::render_png(&scene, 300.)?)?;
    Ok(())
}
```

Put this in a Cargo binary depending on laymesh-core and laymesh-render from this workspace. Host.files maps absolute normalized resource names to bytes for in-memory input; Host::default() enables native resource/font loading. WASM uses native=false and explicitly supplied resources.

## Interactive rendering and animation

Browser live preview uses prepare_render for a reusable job and draw_job for drawing. Drawing jobs expose display_list and resource_bytes; time sampling produces animation frames, rendered by CanvasKit. The SVG return from render remains available for static integration. Hosts register resources and fonts and satisfy compiler resource requests. Language-service offsets use UTF-16.

See the [worker source](../../site/live/worker.mjs) and [animation implementation](animation-internals.en.md).

## Object surfaces

Display-list version 3 carries `hint.surface3d`, reflection and soft-edge parameters; readers accept versions 1–3. The shared browser renderer calls WASM `surface_texture_region(mesh_json, region, density)` to choose each source texture tile and `raster_surface3d(mesh_json, rgba, texture_width, texture_height, region, width, height)` for geometry, visibility and lighting. Hosts with inlined workers inject both functions through `setSurfaceRasterizer` after WASM initialization. Keep compiler, playback, editor and export runtimes together when upgrading. The synchronous `RenderJob.svg()` API also embeds local 3D PNGs; interactive previews use CanvasKit for 2D texturing and composition.

<a id="node-reference"></a>

## Rust and browser WASM APIs

The engine is a Cargo workspace with no Node.js or npm requirement. Rust libraries and browser WebAssembly replace the former Node/TypeScript entry points.

```rust
use laymesh_core::engine::compile_file;
let scene = compile_file("figure.lay")?;
let svg = laymesh_render::render_svg(&scene)?;
```

For in-memory sources, call `compile_source(source, filename, Host)` and supply resources in `Host.files`. Native rendering discovers system fonts; WASM uses host-registered fonts; documentation pages register their supplied body fonts. Browser bindings expose `render(source, filename, files_json)` and `language_query(files_json, filename, method, offset, locale)`; language offsets use UTF-16. Both targets share parser, layout, font handling, and SVG rendering.

Python and Jupyter retain their public interfaces and invoke the native executable. `LAYMESH_CLI` overrides the native binary for development.

### Using Node with the native CLI

The former TypeScript package is removed. Node can invoke the same native executable using its standard library; this example has no npm dependencies. Arguments remain separate, preserving paths with spaces. Source resources resolve relative to the .lay file.

```js
// Node uses the existing native CLI; there is no separate Node layout engine.
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
const binary=process.env.LAYMESH_CLI||fileURLToPath(new URL('../../target/release/laymesh',import.meta.url));
const source=process.argv[2]||fileURLToPath(new URL('../manual/line.lay',import.meta.url));
const output=process.argv[3]||'figure.svg';
execFileSync(binary,['validate',source],{stdio:'inherit'});
execFileSync(binary,['render',source,'-o',output],{stdio:'inherit'});
```

```sh
node examples/integration/render.mjs examples/manual/line.lay /tmp/figure.svg
```

Inspect nonzero process exit results in your application. LAYMESH_CLI selects another native binary. Browser code instead imports generated browser WASM bindings; a Node program cannot use browser-only font discovery.

### Browser WASM lifecycle

```js
import init, {render, language_query} from "./wasm/laymesh_wasm.js";
await init();
const source = 'page=canvas(size=(60mm,40mm))\npage.add(rect(size=(30mm,20mm),fill="#087f8c"))';
const filename = "/figure.lay";
const result = JSON.parse(render(source, filename, "{}"));
console.log(result.svg, result.inspection, result.warnings);
const help = JSON.parse(language_query(
    JSON.stringify({[filename]: source}), filename, "hover", 7, "en"
));
console.log(help);
```

render returns JSON, not a bare SVG string. Resources are a JSON name→text/byte-array map. Register actual font bytes before rendering text; prepare_render returns a job with svg()/inspection() when layout/render timing needs separation. language_query accepts UTF-16 offsets and analyzes source without evaluation. Error results throw JS exceptions containing diagnostics.

Native `laymesh_render::render_export(&scene, extension, &ExportOptions)` exposes the same options as the CLI; `ExportOptions::validate` supports preflight validation. This interface requires the native feature; browser WASM provides SVG and reusable prepared jobs/DisplayLists for CanvasKit rendering. [Export formats and encoding options](export.en.md)

### Interactive rendering and animation

Browser live preview uses prepare_render for a reusable job and draw_job for drawing. Drawing jobs expose display_list and resource_bytes; time sampling produces animation frames, rendered by CanvasKit. The SVG return from render remains available for static integration. Hosts register resources and fonts and satisfy compiler resource requests. Language-service offsets use UTF-16.

See the [worker source](../../site/live/worker.mjs) and [animation implementation](animation-internals.en.md).

### Read-only stylesheet queries

`language_query` shares the native LSP index. Include local CSS texts in `files_json`, including unsaved dependencies. A `definition` result remains a location for a single hit; multiple CSS definitions return an array. `stylesheetContent` with `filename="laymesh-library:/animate.css"` returns `{uri,text,languageId:"css",readOnly:true}`; ordinary local files return `null`.

The native LSP exposes the same source through `laymesh/stylesheetContent` with `{uri}`. Bundled definitions use the virtual URI rather than a nonexistent disk path.

### Object surfaces

Display-list version 3 carries `hint.surface3d`, reflection and soft-edge parameters; readers accept versions 1–3. The shared browser renderer calls WASM `surface_texture_region(mesh_json, region, density)` to choose each source texture tile and `raster_surface3d(mesh_json, rgba, texture_width, texture_height, region, width, height)` for geometry, visibility and lighting. Hosts with inlined workers inject both functions through `setSurfaceRasterizer` after WASM initialization. Keep compiler, playback, editor and export runtimes together when upgrading. The synchronous `RenderJob.svg()` API also embeds local 3D PNGs; interactive previews use CanvasKit for 2D texturing and composition.
