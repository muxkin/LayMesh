# Animation manual

Start with [style and animation libraries](style-libraries.en.md): learn bundled libraries, sources and imports, then explore entries, parameters and composition. One `.lay` file is enough to begin.

Animation attaches to completed static layout. Run the first animation, then learn timing, keyframes, effects and presentation.

## Learning path

1. [Your first animation](#animation-start)
2. [Steps and action parameters](animation-keyframes.en.md#animation-timing)
3. [Custom keyframes](animation-keyframes.en.md)
4. [All 97 effects](animation-catalog.en.md)
5. [Draw and reveal](animation-internals.en.md#animation-extensions)
6. [Presentation and multiple pages](animation-presentation.en.md)
7. [Export, compatibility and troubleshooting](animation-export.en.md)

## Complete projects

Combine libraries and motion in [three worked projects](style-animation-examples.en.md): [styled cards](style-animation-examples.en.md#styled-cards), [artistic poster](style-animation-examples.en.md#art-direction), and the recovered [complex dashboard](style-animation-examples.en.md#complex-dashboard). Each includes editable source, themes and real playback.

## Complete runnable example

<!-- example:examples/animation/first.lay -->

```lay
page = canvas(size=(100mm,65mm), stylesheet="@laymesh/animate.css", background="#ffffff")
title = page.add(text("Research results", font_size=6mm, color="#243447"), target=page.top_left, offset=(12mm,22mm))
intro = page.step(name="Title entrance", hold=1s)
intro.animate(title, class="animate__animated animate__fadeInUp")
```

![first.lay preview](../../site/media/animation-first-960.webp)

Source · [first.lay](../../examples/animation/first.lay)

<!-- /example -->

## Common questions

Explicitly import Animate.css and use both base and effect classes. Presentation waits for the first click by default; start="after-previous" begins on entry. See [First animation](#animation-start).

<a id="step"></a>
<a id="presenting-a-document"></a>
<a id="exit-and-displacement-endpoints"></a>
<a id="animate"></a>
<a id="compatibility"></a>
<a id="click-triggers-and-automatic-playback"></a>
<a id="extensions"></a>
<a id="export"></a>
<a id="verification"></a>

<a id="animation-start"></a>

## Your first animation

Start with [style and animation libraries](style-libraries.en.md): learn bundled libraries, sources and imports, then explore entries, parameters and composition. One `.lay` file is enough to begin.

[Animation manual](animation.en.md) · Next: [Steps and actions](animation-keyframes.en.md#animation-timing)

### Start with a static page

Animation attaches to completed layout. Default preview and ordinary exports show the full static page. Define material, place it with add(), save the returned instance, then pass that instance to animate(). Unplaced text(...) or rect(...) is not an animation target.

The complete source imports Animate.css, places a title, creates a named step and assigns fadeInUp. Classes on animate() are temporary action classes, not permanent edits to material appearance.

### Base and effect classes

Use animate__animated together with the effect class. The base class supplies duration and fill; the effect selects keyframes. animate__fadeInUp alone can still have CSS's initial 0s duration.

Bootstrap and Open Props do not define these Animate.css classes. Open Props supplies its own animation variables and keyframes; see the [library guide](style-open-props.en.md). An offline embedded file still requires an explicit stylesheet or @import:

~~~lcss
/* motion.lcss */
@import "@laymesh/animate.css";
.title-motion { --animate-duration:800ms; }
~~~

Load motion.lcss on the canvas, give the object title-motion, and pass class="animate__animated animate__fadeInUp" to the action.

### Starting playback

step defaults to start="click". After entering presentation, click the canvas, press Space or Right to execute the first step. Entering presentation alone does not start a click-triggered step. Advancing while it plays completes the step and holds.

For entry-triggered animation:

~~~lay fragment
s = page.step(name="Entrance",start="after-previous",hold=1s)
s.animate(title,class="animate__animated animate__fadeInUp")
~~~

Append this fragment after defining the page and title. Preview Play/Replay runs the timeline directly; Presentation uses presentation step triggers.

### Overriding duration

A theme .custom { animation-duration:2s; } can override the library's ordinary 1s default. Use class="animate__animated animate__fadeInUp custom". Explicit duration=3s takes priority over CSS, including important declarations.

See the [shared cascade](style-cascade.en.md), [97-effect catalog](animation-catalog.en.md) and [step scheduling](animation-keyframes.en.md#animation-timing).

### If nothing moves

Check import, spelling, base class, effective duration, placed target and whether a click is still required. W_ANIMATION points out missing definitions/duration. System reduced-motion preferences can shorten effects. Explicit none, 0s and media disabling are valid.
