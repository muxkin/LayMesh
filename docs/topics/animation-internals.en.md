# Playback implementation and verification

For maintainers. User controls are documented in [Presentation](animation-presentation.en.md).

Compiled content and resources are deduplicated and retained with valid document/page versions. Caches do not evict by a fixed capacity or page count. Replaced unreferenced versions, deleted pages and closed documents release their resources. Reusable content is built directly without rehearsal playback. Requesting an unready page retains the current picture and raises that page’s priority; its first frame starts the clock. Pause and menus retain drawing caches; exit releases drawing resources.

The offline editor uses a persistent compiler Worker pool. It commits the current page first, then schedules remaining work using browser parallelism; stable page ownership reuses semantic sessions, fonts and drawing baselines. The standalone site editor also prioritizes the current page and prepares later pages in parallel. VS Code schedules native compilation using machine parallelism and retains valid page results; edits invalidate obsolete tasks and prioritize the current preview. Current-page drawing and other-page preparation use separate Workers so animation and preparation can progress together. Playback starts once the starting page matches the latest source; save and export require the entire document to succeed. Object textures follow actual projection density, which is checked during playback. Custom animations can still require first-use construction without reducing display precision. Tests separately report compilation, resource preparation and texture rebuilds during first and repeat playback.

| Area | Supported behavior |
| --- | --- |
| Timing | `@keyframes`, `animation`, all eight animation longhands; defaults `0s`, `ease`, `none`; negative delay, zero/fractional/infinite counts, four directions and fill modes, running/paused |
| Keyframes | Missing endpoints use the underlying property, duplicate offsets merge per property, segment easing, animation-list order replaces earlier values; keyframe `!important` is ignored |
| Easing | `linear`, ease variants, `cubic-bezier()`, `steps()` and jump positions; CSS `steps()` is unrelated to LAY `step()` |
| Cascade | Local `.css`/`.lcss` imports, `:root`, type/classes, descendant/child and class-attribute selectors, inherited `var()`, typed `calc()`, declaration `!important`, standard/`-webkit-` aliases without duplicate effects, `@charset` |
| Media | `screen`, `all`, `print` and `prefers-reduced-motion` conditions used by the pinned library; preview follows system reduced motion, videos default to screen/no-preference |
| Properties | Opacity replaces target opacity; ancestor opacity still multiplies. Transform functions, origin, visibility and backface visibility are sampled independently of layout |
| Units | Static and animated CSS share `canvas.layout_dpi`: `layout_dpi` px = 1in (default 96). Export DPI does not change physical lengths. Percentage translations and origins use the untransformed layout box |
| 3D | `headShake`, `flip`, `flipInX`, `flipInY`, `flipOutX`, `flipOutY`; Vello local layers and WebGL2 GPU projection, perspective clipping and hidden backfaces. General web 3D scene layout is outside this feature |

Rust and WASM share timing, interpolation and property sampling. Layout compiles only after content changes. Pure-Rust `vello_cpu` retains vector commands, layer caches and images across both native and WASM builds (with a lightweight WebGL2 projective compositor in the browser); native PDF export uses `krilla`. The display buffer always follows the requested viewport and device pixel ratio, without a playback quality reduction. Details show buffer dimensions, backend, sample time, CPU draw submission, GPU query time when available, submission fps and presentation estimates. Browser refresh callbacks cannot prove hardware scan-out. Software GPU drivers such as SwiftShader/llvmpipe do not count as 4K60 hardware validation.

<!-- example:examples/animation/presenter/draw.lay -->

```lay
"""点击下一步，展示箭头沿曲线前进。"""
p=canvas(size=(160mm,90mm),background="#faf9f4")
p.add(text("让讲稿留在自己面前",font_family="Noto Sans CJK SC",font_size=22pt),offset=(12mm,12mm))
a=p.add(line(length=110mm,line_width=1mm,end_head=head(size=(8mm,6mm)),line_color="#009caf"),offset=(20mm,52mm))
s=p.step(name="箭头跟随绘制前端")
s.animate(a,name="draw",duration=2s,easing="ease-in-out",fill="both")
'''
第二段备注按源码顺序合并。

用 S 暂停动画；演讲计时仍会继续。
'''
```

![draw.lay preview](../../site/media/animation-presenter-draw-960.webp)

Source · [draw.lay](../../examples/animation/presenter/draw.lay)

<!-- /example -->

## Verification

`cargo test -p laymesh-core --test animation` checks the pinned library and timing semantics. `cargo test -p laymesh-render --test animation` renders all effects and verifies deterministic backward seeking and static restoration. Build the `animation_reference` example and web WASM bindings, then run `node scripts/test-animation-browser.cjs /tmp/animation-qa` with an installed Playwright module. The browser fixture compares native/WASM/CSS sampled properties and provides side-by-side frames for visual checks. `PLAYWRIGHT_MODULE`, `CHROMIUM_PATH` and `LAYMESH_TEST_HOST` select existing local test tools and the server binding.

The browser script checks 873 time samples across 97 effects and compares representative frames for all six non-planar effects. A mean RGB channel error of at most 3/255 allows for antialiasing differences. `python scripts/test-animation-export.py --binary target/release/laymesh` checks MP4/GIF frame counts, dimensions and duration for all 97 effects, plus cancellation and failure cleanup; FFmpeg and ffprobe are required. `python scripts/test-vscode-preview.py --output /tmp/vscode-animation-qa` exercises playback, seeking, static restoration and animation export in the actual extension.

<a id="animation-extensions"></a>

## Draw and reveal extensions

[Animation manual](animation.en.md) · [Steps and actions](animation-keyframes.en.md#animation-timing)

### Built-in LayMesh keyframes

laymesh-draw/draw and laymesh-reveal/reveal belong to LayMesh rather than Animate.css. They do not require importing that library. Supply duration and an appropriate fill mode.

| Name | Behavior |
| --- | --- |
| laymesh-draw / draw | Progressively show a stroked path |
| laymesh-reveal / reveal | Expand a reveal region |

~~~lcss
.draw-motion { animation:laymesh-draw 1200ms ease both; }
.reveal-motion { animation:laymesh-reveal 1s ease both; }
~~~

Alternatively call s.animate(line_instance,name="laymesh-draw",duration=1s,fill="both"). The target must be placed; a filled shape does not become a stroked path.

### Charts and ordinary objects

Chart reveal clips the data area while retaining axes and legends. Ordinary objects reveal their layout box. This is not data interpolation and does not alter data, axis limits or static geometry.

<!-- example:examples/animation/timing.lay -->

```lay
page = canvas(size=(120mm,65mm), stylesheet="@laymesh/animate.css", background="#ffffff")
title = page.add(text("Title", font_size=6mm), target=page.top_left, offset=(12mm,8mm))
chart = page.add(rect(size=(45mm,25mm), fill="#0d6efd"), target=title.bottom_left, offset=(0mm,9mm))
note = page.add(text("Conclusion", font_size=4mm), target=chart.middle_right, anchor=middle_left, offset=(11mm,0mm))
first = page.step(name="Title and chart", hold=500ms)
first.animate(title, class="animate__animated animate__fadeInUp", duration=600ms)
first.animate(chart, name="laymesh-reveal", duration=800ms, fill="both", start="with-previous")
first.animate(note, class="animate__animated animate__fadeIn", duration=400ms, start="after-previous", delay=200ms)
second = page.step(name="Emphasis", start="after-previous", hold=1s)
second.animate(title, class="animate__animated animate__pulse", duration=800ms)
```

![timing.lay preview](../../site/media/animation-timing-960.webp)

Source · [timing.lay](../../examples/animation/timing.lay)

<!-- /example -->

### Custom progress

Nonstandard -laymesh-draw and -laymesh-reveal properties accept 0–1:

~~~lcss
@keyframes reveal-part {
  from { -laymesh-reveal:0; }
  to { -laymesh-reveal:1; }
}
~~~

Reference this definition with animation or name. Progress, duration, delay and fill participate in ordinary animation sampling and scheduling.
