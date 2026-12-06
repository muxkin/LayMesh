# Custom keyframes and CSS animation

Turn keyframes into actions with durations, delays and repetitions.

[Animation manual](animation.en.md) · [Effect catalog](animation-catalog.en.md)

## Definition, selection and scheduling

@keyframes defines changing properties, animation declarations select the definition and playback parameters, and animate() schedules it on an instance. Defining keyframes alone does not start playback.

<!-- example:examples/animation/keyframes.lay -->

```lay
page = canvas(size=(100mm,60mm), stylesheet="keyframes.lcss", background="#ffffff")
card = page.add(rect(size=(25mm,20mm), fill="#0d6efd", border_radius=2mm), target=page.top_left, offset=(12mm,20mm))
s = page.step(name="Custom keyframes", start="after-previous", hold=1s)
s.animate(card, class="motion")
```

![keyframes.lay preview](../../site/media/animation-keyframes-960.webp)

Source · [keyframes.lay](../../examples/animation/keyframes.lay) · Dependencies · [keyframes.lcss](../../examples/animation/keyframes.lcss)

<!-- /example -->

Edit keyframes.lcss in Full source. from equals 0%, to equals 100%, with intermediate percentage stops. Opacity goes from 0 to 1 and the card moves 35mm right. A middle frame setting only opacity does not discard transform.

## Shorthand and longhands

~~~lcss
.motion { animation:move 2s ease-in-out 200ms 2 alternate both running; }
~~~

The shorthand includes name, duration, easing, delay, count, direction, fill and state. First time is duration, second is delay. Commas define multiple animations. Redeclaring animation resets corresponding longhands; longhand lists match names using CSS list rules.

| Property | Initial value and meaning |
| --- | --- |
| animation-name | none; keyframe names |
| animation-duration | 0s; nonnegative duration per iteration |
| animation-delay | 0s; negatives start partway through |
| animation-timing-function | ease; progress between frames |
| animation-iteration-count | 1; zero, fractions and infinite accepted |
| animation-direction | normal; iteration direction |
| animation-fill-mode | none; values outside active interval |
| animation-play-state | running; paused freezes the action |

Important declarations inside keyframes are ignored. Missing endpoints use base properties; duplicate stops merge per property. Later animations in a list override earlier ones on shared properties; different properties can animate together.

## Properties and transforms

Animate opacity, transform, transform-origin, visibility, backface-visibility and [LayMesh extensions](animation-internals.en.md#animation-extensions). Arbitrary color animation, shape morphing and data interpolation are not provided.

| Functions | Purpose |
| --- | --- |
| translate, translateX/Y/Z, translate3d | Movement |
| scale, scaleX/Y/Z, scale3d | Scaling |
| rotate, rotateX/Y/Z, rotate3d | Rotation |
| skew, skewX/Y | Skew |
| matrix, matrix3d | Direct matrices |
| perspective | Perspective |

Order matters. Translation/origin percentages use the untransformed box; px uses layout_dpi. transform-origin defaults to center. hidden back faces can disappear during flips. Local 3D projection does not introduce browser 3D scene layout.

Animated opacity replaces the object's opacity while ancestor opacity still multiplies. Animated transforms do not change static anchors or reposition other objects.

## Easing

linear is constant-speed; ease/ease-in/ease-out/ease-in-out adjust acceleration. cubic-bezier(x1,y1,x2,y2) defines progress with x controls in 0–1. steps(n,jump-start|jump-end|jump-none|jump-both) jumps in discrete intervals; start/end are common aliases. CSS steps() is not a Lay presentation step.

A keyframe's animation-timing-function applies from that stop to the next; the example uses ease-out after 50%.

## Iterations, direction and fill

normal plays forward, reverse backward, alternate switches each iteration, and alternate-reverse starts backward. Fractional counts stop partway through the last iteration; infinite actions require a finite step window.

| Fill | Outside the active interval |
| --- | --- |
| none | No animated value retained |
| backwards | Starting value during delay |
| forwards | Final value after ending |
| both | Both behaviors |

Animate.css base sets both, so exits normally stay invisible. none restores base values. Movement stays only if its endpoint and fill request it; pulse naturally returns because its endpoints match.

The first backwards/both action can establish an entrance state. Future inactive actions do not seize shared properties. Seeking resamples the state; leaving presentation restores the original full static layout.

## Complete styled animation projects

[Library cards and artistic poster](style-animation-examples.en.md) combine themes, layout, keyframes and steps, with complete source for the existing complex dashboard.

<a id="animation-timing"></a>

## Steps and action parameters

[Animation manual](animation.en.md) · Next: [Custom keyframes](animation-keyframes.en.md)

### Step parameters

page.step() adds steps in creation order. Actions in one step run in parallel unless an explicit link changes their starting point.

| Parameter | Values/default | Purpose |
| --- | --- | --- |
| name | Optional string | Step name |
| duration | Optional finite time | Explicit window; required for infinite or permanently paused actions |
| hold | Time, default 1s | Hold after the action window |
| start | click (default), after-previous | Wait for click or follow the preceding hold; the latter starts the first step on entry |

An automatic window ends at the latest finite action ending, including delay, iterations, media conditions and action overrides. hold is outside that window, not the duration of every action.

### Action parameters

~~~lay fragment
s.animate(target,class="animate__animated animate__fadeInUp",duration=800ms)
~~~

| Parameter | Values | When omitted |
| --- | --- | --- |
| target | Placed instance returned by add() | Required |
| class | Space-separated temporary classes | Target style context |
| name | Keyframe name or none | CSS animation-name |
| duration | Nonnegative s/ms | CSS, initially 0s |
| delay | s/ms, possibly negative | CSS, initially 0s |
| easing | linear, ease family, cubic-bezier, steps | CSS, initially ease |
| iterations | Nonnegative count, fraction, infinite | CSS, initially 1 |
| direction | normal/reverse/alternate/alternate-reverse | CSS, initially normal |
| fill | none/forwards/backwards/both | CSS, initially none; Animate.css base sets both |
| vars | Custom-property dictionary | Inherited/theme variables |
| play_state | running/paused | CSS, initially running |
| start | step/with-previous/after-previous | step |

Explicit parameters override CSS. vars can set --animate-duration for one action. start is Lay scheduling, distinct from CSS delay and CSS steps() easing.

### Parallel and linked actions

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

| Interval | Action |
| --- | --- |
| 0–0.6s | Title entrance |
| 0–0.8s | Chart reveal starts with previous action |
| 1.0–1.4s | Conclusion follows chart, with 0.2s delay |
| 1.4–1.9s | First window ends, then 0.5s hold |
| From 1.9s | Second step starts automatically |

with-previous references the preceding animate() call's earliest actual start; after-previous references its latest ending. A CSS animation list is considered as a whole. With no previous call, use the step start. delay is relative to the chosen origin; negative delay begins partway through.

Infinite/permanently paused actions have no ending for a same-step after-previous link. Put them in a separate step with finite duration, then follow with an automatic step. A window limits the step without changing CSS iteration count.

### Manual, automatic and skip

Manual mode waits after an ordinary step, while a following after-previous step starts after hold. Skipping a running step holds; seeking and backtracking remain paused. Mark all steps after-previous for automatic within-page playback. Presentation Auto controls cross-page advancement.

Global Auto and MP4/GIF export use a continuous timeline including hold, without waiting for clicks. Fill determines the sampled state outside active intervals; see [Keyframes](animation-keyframes.en.md).
