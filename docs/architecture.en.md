# Rust + RaTeX architecture

LayMesh shares one Rust implementation of `.lay` parsing, LCSS, resources, physical layout, plotting and formulas across native CLI, Python/Jupyter and browser WebAssembly. Node.js, npm and embedded JavaScript engines are not required.

| Component | Responsibility |
| --- | --- |
| [laymesh-core](../crates/laymesh-core/src/lib.rs) | Restricted DSL, units, layout, plots, fonts and RaTeX formulas |
| [laymesh-render](../crates/laymesh-render/src/lib.rs) | Versioned DisplayList; unified pure-Rust `vello_cpu` rasters and `krilla` vector PDF, direct DrawingML PPTX and SVG file adapters |
| [laymesh-language](../crates/laymesh-language/src/lib.rs) | Static completion, diagnostics, hover, signatures and imports |
| [laymesh-cli](../crates/laymesh-cli/src/main.rs) | validate, render, inspect and stdio LSP |
| [laymesh-wasm](../crates/laymesh-wasm/src/lib.rs) | Browser Worker bindings for rendering and language services |

Only KaTeX formula fonts are embedded. Body fonts come from the system or user files; browsers require permission or explicit font selection. Missing glyphs warn and render as vector boxes while export continues.

A Python wheel carries one native executable and preserves the existing bridge API, Notebook magic and saved-source workflow. The website uses locked static ESM editor modules. Python builds documentation and assets; Cargo and wasm-bindgen build WebAssembly.

The VS Code client uses its supplied extension-host interfaces to start `laymesh lsp --stdio`. It contains no npm dependency tree. An offline pure-Rust `vello_cpu` WebAssembly module draws protocol 3 scenes without CanvasKit or external C++ libraries. The website, `.zip.html` exports and extension share `site/live/vello-renderer.mjs` as a thin wrapper over WASM `VelloSurface`. Worker OffscreenCanvas is preferred, with a main-thread WASM fallback. Rust retains font selection, positioned glyph outlines, layout and animation sampling.

The drawing pipeline is `Scene → DisplayList v1 → output backend`. Positioned glyphs retain font IDs, source character ranges and formula text. SVG parsing occurs at the import boundary; a separate serializer exports SVG files. Raster, PDF, PPTX and new previews never generate or parse internal SVG. Explicit preview protocols 1/2 and WASM `svg()` remain available for compatibility; new clients never fall back automatically.

Both native and browser rasterization share pure-Rust `vello_cpu` 0.5.0 (multi-threaded SIMD on native, `+simd128` on WebAssembly) with zero GPU or C++ runtime dependency (Linux binaries link only `libc`, `libm`, and `libgcc_s`) and bit-exact native-vs-WASM pixel parity on lossless assets. Raster surfaces support the existing 100,000,000-pixel limit, including extreme aspect ratios wider than 65535 pixels. Vector PDF pages are produced by pure-Rust `krilla` 0.8.2: shadows, glow, soft edges, reflections, 3D surfaces and conic/repeating gradients are tiled locally at the requested DPI through the same `vello_cpu` pipeline while subjects and formulas stay vector with selectable text (TagTree `ActualText` plus invisible `Tr 3` semantic fallback), preserving 16-bit color/alpha samples and exact physical page sizes. SVG and editable DrawingML serializers remain format-specific.

Playback uses `RetainedScene` paired with `PreparedRaster`'s unified Rust multi-tier cache: node paths are stable within a scene generation and resources have independent IDs. WASM `presentation_state()` returns matrices, opacity, visibility and clip bounds for ordinary reveals; `frame_state()` retains full-geometry sampling. All vectors, glyphs, formulas, shadows and 3D surfaces remain rasterized 100% by Rust `vello_cpu` into premultiplied textures (`EffectCache`, integer-aligned `StaticRunCache`, and projected-density `NodeLayerCache` with byte-bounded LRU eviction via `set_cache_budget`). When hardware WebGL2 is available, `site/live/webgl-compositor.mjs` performs hardware 3×3 projective quad compositing, opacity blending, reveal clipping and 4K presentation directly on the GPU, falling back seamlessly to `vello_cpu` CPU compositing when unavailable or for software exports. Page transitions support native/WebGL2 crossfade and a lightweight WebGL2 shader runner covering all 125 GL Transitions (including textured masks) with automatic fade fallback. Windowed presentations with OffscreenCanvas use independent display and preparation workers, unpacking compressed pages off the UI thread.

All browser WASM modules use same-origin content-hashed names. `wasm_assets.py` records raw/gzip/Brotli sizes; the preview server serves precompressed assets with Content-Encoding and immutable caching. VSIX archives exclude redundant `.gz`/`.br` copies and work completely offline; playback `.zip.html` archives bundle a single `runtime/wasm/laymesh.wasm` (~1 MiB compressed).

See [animation validation](topics/animation.en.md) for performance measurement boundaries. The [4K benchmark](../tests/render/benchmark.html) is copied to `/render-benchmark.html` by the documentation build. It uses a fixed 3840×2160 buffer, active motion windows, ten progressive stress levels (or the original three animation scenes) and configurable measured rounds starting with the first real playback, with no warmup or discarded round. Submission timing and browser presentation estimates are separate; they do not establish physical scan-out. A hardware pass requires real GPU/compositor evidence on both target machines with an active 60 Hz display.

The benchmark offers a 60 fps submission cap and a display-refresh mode, both at the same 4K buffer size. A quick run takes one 10-second round per scene. Reports include the WebGL device string, refresh interval statistics, GPU cache usage and delivery shortfall relative to the selected rate. A cap on a 160 Hz display is useful for load comparisons but does not replace a 60 Hz presentation test. [The external discrete-GPU measurement](../tests/render/user-hardware-summary.json) is retained as evidence, with integrated-GPU acceptance still pending.

<a id="benchmark-archive"></a>

## Historical benchmark data

The release snapshot includes benchmark inputs, environment details and measured results for the original comparisons. [Browse the v0.8.2 benchmark archive](https://github.com/muxkin/LayMesh/tree/v0.8.2/docs/benchmarks)
