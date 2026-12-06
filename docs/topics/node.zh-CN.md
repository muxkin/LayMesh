# Rust 与浏览器 WASM 接口

核心已完整迁入 Cargo workspace，不需要 Node.js 或 npm。原 Node/TypeScript API 由 Rust 库和浏览器 WASM 入口接替。

```rust
use laymesh_core::engine::compile_file;
let scene = compile_file("figure.lay")?;
let svg = laymesh_render::render_svg(&scene)?;
```

内存源码使用 `compile_source(source, filename, Host)`，资源通过 `Host.files` 提供。原生 CLI 使用系统字体；WASM 使用宿主显式注册的字体，文档网站会注册随网页提供的正文字体。浏览器绑定提供 `render(source, filename, files_json)` 和 `language_query(files_json, filename, method, offset, locale)`，使用同一解析、布局、字体与 SVG 实现；偏移量为 UTF-16。

Python/Jupyter 公共接口保持不变，调用本地原生程序；`LAYMESH_CLI` 可指定另一原生构建。

<!-- example:examples/vector.lay collapse -->

<details><summary>完整源码（43 行）</summary>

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

![vector.lay 渲染结果](../../site/media/vector-960.webp)

源码 · [vector.lay](../../examples/vector.lay)

<!-- /example -->

## 最小 Rust 源码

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

把此代码放入依赖本工作区 laymesh-core 和 laymesh-render 的 Cargo 二进制程序。Host.files 将规范化绝对资源名映射到字节；Host::default() 开启原生资源及字体加载。WASM 使用 native=false，并显式提供资源。

## 交互绘制与动画

浏览器实时预览使用 prepare_render 创建可复用任务，通过 draw_job 得到绘制任务。绘制任务提供 display_list 与 resource_bytes；时间采样得到对应动画帧，CanvasKit 绘制这些指令。render 的 SVG 返回值仍可用于静态集成；不能把它误认为全部浏览器绘制能力。宿主提供资源和字体，缺失资源通过实际编译请求补齐。语言服务偏移使用 UTF-16。

参见 [worker 源码](../../site/live/worker.mjs)及[动画实现](animation-internals.zh-CN.md)。

## Object surfaces

显示列表版本 3 携带 `hint.surface3d`、倒影与柔边参数；读取端兼容版本 1–3。共享浏览器渲染器调用 WASM 的 `surface_texture_region(mesh_json, region, density)` 选择纹理区域，再调用 `raster_surface3d(mesh_json, rgba, texture_width, texture_height, region, width, height)` 统一处理几何、遮挡和光照。内联 worker 宿主在 WASM 初始化后通过 `setSurfaceRasterizer` 注入这两个函数。升级时应同步编译器、播放、编辑器和导出运行时。同步 `RenderJob.svg()` 接口也会嵌入局部三维 PNG；交互预览使用 CanvasKit 提供二维纹理与页面合成。

<a id="node-reference"></a>

## Rust 与浏览器 WASM 接口

核心已完整迁入 Cargo workspace，不需要 Node.js 或 npm。原 Node/TypeScript API 由 Rust 库和浏览器 WASM 入口接替。

```rust
use laymesh_core::engine::compile_file;
let scene = compile_file("figure.lay")?;
let svg = laymesh_render::render_svg(&scene)?;
```

内存源码使用 `compile_source(source, filename, Host)`，资源通过 `Host.files` 提供。原生 CLI 使用系统字体；WASM 使用宿主显式注册的字体，文档网站会注册随网页提供的正文字体。浏览器绑定提供 `render(source, filename, files_json)` 和 `language_query(files_json, filename, method, offset, locale)`，使用同一解析、布局、字体与 SVG 实现；偏移量为 UTF-16。

Python/Jupyter 公共接口保持不变，调用本地原生程序；`LAYMESH_CLI` 可指定另一原生构建。

### 从 Node 调用原生 CLI

旧 TypeScript 包已经移除。Node 可通过标准库调用同一个原生程序，此示例不依赖 npm 包。命令参数单独传递，支持含空格的路径；资源仍相对 .lay 文件解析。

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

应用应处理子进程非零退出状态；LAYMESH_CLI 可选择其他原生构建。浏览器代码使用生成的浏览器 WASM 绑定，Node 程序不能依赖浏览器的字体加载流程。

### 浏览器 WASM 调用流程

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

render 返回 JSON，并非单独 SVG 字符串；资源参数是资源名到文本或字节数组的 JSON 映射。渲染文字前需注册实际字体字节；需要分开计时可用 prepare_render 返回的 job.svg()/inspection()。language_query 使用 UTF-16 偏移，静态分析不执行源码；失败时抛出包含诊断的 JS 异常。

原生 `laymesh_render::render_export(&scene, extension, &ExportOptions)` 提供与 CLI 相同的导出参数；`ExportOptions::validate` 可先校验。此接口仅启用 native 功能；浏览器 WASM 提供 SVG，也提供可复用的编译任务与 DisplayList 供 CanvasKit 绘制。[导出格式与编码参数](export.zh-CN.md)

### 交互绘制与动画

浏览器实时预览使用 prepare_render 创建可复用任务，通过 draw_job 得到绘制任务。绘制任务提供 display_list 与 resource_bytes；时间采样得到对应动画帧，CanvasKit 绘制这些指令。render 的 SVG 返回值仍可用于静态集成；不能把它误认为全部浏览器绘制能力。宿主提供资源和字体，缺失资源通过实际编译请求补齐。语言服务偏移使用 UTF-16。

参见 [worker 源码](../../site/live/worker.mjs)及[动画实现](animation-internals.zh-CN.md)。

### 只读样式查询

`language_query` 与原生 LSP 共享依赖索引。`files_json` 中提供本地 CSS 文本及未保存内容。`definition` 单个命中仍返回一个位置；多个 CSS 定义返回位置数组。以 `filename="laymesh-library:/animate.css"` 查询 `stylesheetContent`，返回 `{uri,text,languageId:"css",readOnly:true}`；普通本地文件返回 `null`。

原生 LSP 通过 `laymesh/stylesheetContent` 接受 `{uri}` 并返回同一内容。内置定义使用虚拟 URI，避免跳到不存在的磁盘路径。

### Object surfaces

显示列表版本 3 携带 `hint.surface3d`、倒影与柔边参数；读取端兼容版本 1–3。共享浏览器渲染器调用 WASM 的 `surface_texture_region(mesh_json, region, density)` 选择纹理区域，再调用 `raster_surface3d(mesh_json, rgba, texture_width, texture_height, region, width, height)` 统一处理几何、遮挡和光照。内联 worker 宿主在 WASM 初始化后通过 `setSurfaceRasterizer` 注入这两个函数。升级时应同步编译器、播放、编辑器和导出运行时。同步 `RenderJob.svg()` 接口也会嵌入局部三维 PNG；交互预览使用 CanvasKit 提供二维纹理与页面合成。
