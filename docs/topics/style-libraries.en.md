# Style and animation libraries: import, explore, compose

## Start here

Run an example first, then explore entries and adjust parameters. Libraries ship with the engine; none is enabled automatically. Import the ones you use explicitly. A separate `.lcss` file is optional: one `.lay` file can combine appearance and motion.

## What the three libraries provide

| Library | Pinned version / MIT | Upstream and official docs | Bundled import | Contents |
| --- | --- | --- | --- | --- |
| Bootstrap | 5.3.8 | [Project](https://github.com/twbs/bootstrap) · [Docs](https://getbootstrap.com/docs/5.3/) | `@laymesh/bootstrap.css` | Appearance utilities and component styles; LayMesh applies supported appearance |
| Open Props | 1.7.23 | [Project](https://github.com/argyleink/open-props) · [Docs](https://open-props.style/) | `@laymesh/open-props.css` | Color, gradient, radius, shadow, font, easing and animation variables |
| Animate.css | 4.1.1 | [Project](https://github.com/animate-css/animate.css) · [Docs](https://animate.style/) | `@laymesh/animate.css` | Base class, 97 effects, speed/delay/repeat utilities and keyframes |

The [resource manifest](../../crates/laymesh-core/assets/styles/manifest.json) pins original CSS, versions, MIT licenses and SHA-256. [License notices](../../release/THIRD_PARTY_NOTICES.md) are retained. `@laymesh/` names an engine resource; it is not a directory you need to create.

## Understand five essential names

| Name | Location | Purpose |
| --- | --- | --- |
| `stylesheet` | `canvas()` argument | Import one file or an ordered file list |
| `class` | Material, instance or `animate()` argument | Reference space-separated class names, without selector dots |
| `style { ... }` | `.lay` source | Inline CSS declarations; no separate theme required |
| `var(--name)` | Style property value | Consume an imported or authored variable |
| `@keyframes` | Inline style or stylesheet | Define custom motion, scheduled by `animate()` |

Open Props variables need property consumers. Bootstrap appearance utilities can be applied directly. Animate.css effect classes work with the `animate__animated` base class.

## Run each library first

[Bootstrap guide and catalog](style-bootstrap.en.md) · [Open Props guide and catalog](style-open-props.en.md) · [Animate.css guide and catalog](style-animate-library.en.md) · [Object effect presets](art-effects.en.md)

Each complete source below imports only one library.

<!-- example:examples/libraries/bootstrap.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/bootstrap.css",background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),class="bg-primary rounded shadow"),anchor=center,target=page.center)
page.add(text("Bootstrap: classes",class="text-primary"),anchor=top_center,target=card.bottom_center,offset=(0mm,8mm))
```

![bootstrap.lay preview](../../site/media/libraries-bootstrap-960.webp)

Source · [bootstrap.lay](../../examples/libraries/bootstrap.lay)

<!-- /example -->

<!-- example:examples/libraries/open-props.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/open-props.css",background="#f6f7fb")
style {
 .card { background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3); }
 .label { color:var(--blue-9);font-size:4mm; }
}
card=page.add(rect(size=(40mm,25mm),class="card"),anchor=center,target=page.center)
page.add(text("Open Props: variables",class="label"),anchor=top_center,target=card.bottom_center,offset=(0mm,8mm))
```

![open-props.lay preview](../../site/media/libraries-open-props-960.webp)

Source · [open-props.lay](../../examples/libraries/open-props.lay)

<!-- /example -->

<!-- example:examples/libraries/animate.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet="@laymesh/animate.css",background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),fill="#0d6efd",border_radius=2mm),anchor=center,target=page.center)
s=page.step(name="Entrance",start="after-previous",hold=1s)
s.animate(card,class="animate__animated animate__fadeInUp",duration=800ms)
```

![animate.lay preview](../../site/media/libraries-animate-960.webp)

Source · [animate.lay](../../examples/libraries/animate.lay)

<!-- /example -->

## Bootstrap with motion: no authored CSS

<!-- example:examples/libraries/bootstrap-animate.lay -->

```lay
page=canvas(size=(100mm,65mm),stylesheet=["@laymesh/bootstrap.css","@laymesh/animate.css"],background="#f6f7fb")
card=page.add(rect(size=(40mm,25mm),class="bg-primary rounded shadow"),anchor=center,target=page.center)
s=page.step(name="Styled entrance",start="after-previous",hold=1s)
s.animate(card,class="animate__animated animate__fadeInUp",duration=800ms)
```

![bootstrap-animate.lay preview](../../site/media/libraries-bootstrap-animate-960.webp)

Source · [bootstrap-animate.lay](../../examples/libraries/bootstrap-animate.lay)

<!-- /example -->

`bg-primary rounded shadow` supplies appearance; `animate__animated animate__fadeInUp` supplies motion. `after-previous` starts on presentation entry. Omit it to wait for a click.

## Open Props with motion: a small inline style block

<!-- example:examples/libraries/open-props-animate.lay static -->

```lay
page=canvas(size=(100mm,65mm),stylesheet=["@laymesh/open-props.css","@laymesh/animate.css"],background="#f6f7fb")
style { .card { background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3); } }
card=page.add(rect(size=(40mm,25mm),class="card"),anchor=center,target=page.center)
s=page.step(name="Gradient entrance",start="after-previous",hold=1s)
s.animate(card,class="animate__animated animate__fadeInUp",duration=800ms)
```

![open-props-animate.lay preview](../../site/media/libraries-open-props-animate-960.webp)

Source · [open-props-animate.lay](../../examples/libraries/open-props-animate.lay)

<!-- /example -->

`--gradient-7`, `--radius-3` and `--shadow-3` paint the object; Animate.css controls its entrance. The project still uses a single `.lay` file.

## Combine all three and override one field

<!-- example:examples/libraries/all-three.lay static -->

```lay
page=canvas(size=(140mm,80mm),stylesheet=["@laymesh/bootstrap.css","@laymesh/open-props.css","@laymesh/animate.css"],background="#f6f7fb")
style {
 .ocean {background:var(--gradient-7);border-radius:var(--radius-3);box-shadow:var(--shadow-3);}
 .shadow.custom {box-shadow-blur:2mm !important;}
 .caption {font-size:3mm;color:var(--blue-9);}
}
records=[("bg-primary rounded shadow custom","Bootstrap + 2mm blur"),("ocean","Open Props gradient")]
items=[]
for appearance,label in records {
 target=page.top_left
 gap=(15mm,25mm)
 if len(items)>0 { target=items[len(items)-1].top_right
 gap=(20mm,0mm) }
 item=page.add(rect(size=(45mm,28mm),class=appearance),target=target,offset=gap)
 items=append(items,item)
 page.add(text(label,class="caption"),target=item.bottom_left,offset=(0mm,5mm))
}
s=page.step(name="Stagger",start="after-previous",hold=1s)
for i,item in enumerate(items) {s.animate(item,class="animate__animated animate__fadeInUp",duration=800ms,delay=i*200ms)}
```

![all-three.lay preview](../../site/media/libraries-all-three-960.webp)

Source · [all-three.lay](../../examples/libraries/all-three.lay)

<!-- /example -->

Change only Bootstrap shadow blur to `2mm`, preserving other fields. Importance and selector specificity match the library declaration. Loops retain instances and compute delay; anchors position cards and labels.

## Next: parameters, reuse and third-party CSS

1. [Selectors and cascade](style-cascade.en.md): explicit Lay parameters win; importance, specificity and order compare CSS declarations.
2. [Properties and units](style-properties.en.md), [shadows](style-shadows.en.md): change colors, corners and blur before relative units and expressions.
3. [Action parameters](animation-keyframes.en.md#animation-timing): duration, delay, iterations and scheduling.
4. [Shared themes and third-party CSS](#style-third-party): extract a theme when files share appearance.
5. [Complete projects](style-animation-examples.en.md): progress to artistic text and the complex dashboard.

## Versions and compatibility

Unmodified upstream CSS loads, with appearance limited to LayMesh support. Dimensions, placement and data use Lay and anchors. Unsupported content is summarized; see [compatibility](style-properties.en.md#style-compatibility).

<a id="style-third-party"></a>

## Local third-party CSS and shared themes

[Style and animation libraries](style-libraries.en.md)

### Keep third-party CSS unchanged

Third-party libraries normally use `.css`; import them without renaming. Download them into the project and retain licenses and relative dependencies. Current compilation does not download URL/CDN imports. This example vendors original [Milligram](https://milligram.io/) 1.4.1 CSS under MIT. Its [manifest](../../examples/libraries/third-party/vendor/manifest.json) records the pinned source and SHA-256. It is a project dependency, not another bundled library.

### Complete project layout

```text
third-party/
  direct.lay
  main.lay
  theme.css
  palette.css
  assets/pattern.svg
  vendor/milligram.css
  vendor/LICENSE.txt
  vendor/manifest.json
```

The [source project](../../examples/libraries/third-party/main.lay) exposes individual source/resource tabs. Keep images, themes and dependencies together.

### Method 1: stylesheet arguments

<!-- example:examples/libraries/third-party/direct.lay static -->

```lay
page=canvas(size=(140mm,80mm),stylesheet=["vendor/milligram.css","palette.css"],background="#f6f7fb")
items=[]
for appearance,label in [("button","Milligram filled"),("button button-outline","Milligram outlined")] {
 target=page.top_left
 gap=(15mm,20mm)
 if len(items)>0 {target=items[len(items)-1].top_right
 gap=(25mm,0mm)}
 item=page.add(rect(size=(40mm,25mm),class=appearance),target=target,offset=gap)
 items=append(items,item)
 page.add(text(label,class="caption"),target=item.bottom_left,offset=(0mm,8mm))
}
```

![direct.lay preview](../../site/media/libraries-third-party-direct-960.webp)

Source · [direct.lay](../../examples/libraries/third-party/direct.lay) · Dependencies · [palette.css](../../examples/libraries/third-party/palette.css), [milligram.css](../../examples/libraries/third-party/vendor/milligram.css)

<!-- /example -->

Use `stylesheet="vendor/milligram.css"` for one file, or an ordered list for several. The project palette follows the library. The button class supplies supported appearance declarations.

### Method 2: string and url imports

<!-- example:examples/libraries/third-party/main.lay static -->

```lay
page=canvas(size=(140mm,80mm),stylesheet="theme.css",background="#f6f7fb")
button=page.add(rect(size=(40mm,25mm),class="button"),target=page.top_left,offset=(15mm,20mm))
pattern=page.add(rect(size=(40mm,25mm),class="tile"),target=button.top_right,offset=(25mm,0mm))
for item,label in [(button,"Milligram appearance"),(pattern,"Relative SVG resource")] {
 page.add(text(label,class="caption"),target=item.bottom_left,offset=(0mm,8mm))
}
```

![main.lay preview](../../site/media/libraries-third-party-main-960.webp)

Source · [main.lay](../../examples/libraries/third-party/main.lay) · Dependencies · [pattern.svg](../../examples/libraries/third-party/assets/pattern.svg), [palette.css](../../examples/libraries/third-party/palette.css), [theme.css](../../examples/libraries/third-party/theme.css), [milligram.css](../../examples/libraries/third-party/vendor/milligram.css)

<!-- /example -->

`theme.css` uses `@import "vendor/milligram.css";` and `@import url("palette.css");`. Inline Lay style blocks accept the same forms. Import paths resolve from the importing file; background SVG paths resolve from the declaring stylesheet, rather than the terminal working directory.

### Then share a theme between pages

<!-- example:examples/libraries/shared.laydoc static -->

```laydoc
report=document(name="Shared library theme")
report.add(page(src="shared-page-1.lay",name="First"))
report.add(page(src="shared-page-2.lay",name="Second"))
```

![shared.laydoc preview](../../site/media/libraries-shared-960.webp)

Source · [shared.laydoc](../../examples/libraries/shared.laydoc) · Dependencies · [shared-page-1.lay](../../examples/libraries/shared-page-1.lay), [shared-page-2.lay](../../examples/libraries/shared-page-2.lay), [shared-theme.lcss](../../examples/libraries/shared-theme.lcss)

<!-- /example -->

Both pages import `shared-theme.lcss`. An authored theme can also use `.css`; `.lcss` identifies LayMesh styling and extensions to the editor. Extract a separate theme when multiple files reuse it.

### Compatibility, overrides and editor support

Loading a full stylesheet does not implement every web feature. Supported colors, fonts, borders, corners and shadows remain effective; unsupported selectors, properties and rules produce W_CSS summaries. See [compatibility](style-properties.en.md#style-compatibility). Missing files and cycles remain errors.

Later declarations win at equal importance/specificity; explicit Lay parameters always win. See [shadow overrides](style-shadows.en.md).

External `.css` keeps VS Code native CSS editing. LayMesh indexes it as a dependency, supplying imported classes, variables and keyframes to completion, hover and navigation in `.lay`/`.lcss`. Unsaved changes refresh the index. Web editing and Python queries share that service.
