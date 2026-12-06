# Presentation and multipage playback

Organize playback steps across pages and use presenter views and controls.

[Animation manual](animation.en.md) · [Export and troubleshooting](animation-export.en.md)

## Preview and presentation

Default preview shows the full static layout. Preview controls play, pause, replay, seek and restore Static. The toolbar shows one Present button, which starts fullscreen directly. Its dropdown offers Windowed presentation. Escape or leaving browser fullscreen ends the presentation and returns directly to the regular preview. VS Code offers embedded and browser presentation.

Click the regular preview to start animation; it shares presentation context menus, arrow keys, Space and wheel navigation. On initial preview display, even a first step with start="after-previous" retains the complete static layout until a click starts entry. Subsequent after-previous links, delays, holds and automatic page transitions run normally. Dragging pans without advancing.

Presentation defaults to manual advancement, while a first after-previous step runs automatically on formal entry. For manual steps, first advance executes the first step; another advance during playback completes it and holds; the next advance executes the next step. Pages advance after all steps. after-previous links run automatically; cross-page Auto is a menu setting. Pages without animation advance directly, with a default 1s automatic hold.

## Controls and shortcuts

| Input | Behavior |
| --- | --- |
| Click, Space, Enter, Right/Down, PageDown, N | Advance or complete current step |
| Left/Up, PageUp, Backspace, P | Previous step boundary; previous page from page start |
| Wheel down/up | Advance/back; continuous gesture is combined |
| Digits then Enter | Jump to page |
| Home / End | First initial state / last completed state |
| S | Pause/resume |
| F | Fullscreen / exit fullscreen |
| B / W | Black/white screen; repeat to restore |
| Tab | Show controls and focus buttons |
| Right click | Presentation menu |
| Esc | Close menu; end formal presentation and return to preview; restore Static in preview |

The menu exposes Auto, speed, time, pages and control visibility. Controls can always show, show when the pointer reaches their area, or stay hidden; Tab remains available. Menus pause the clock and restore its previous state on closing. Backgrounding pauses; resume manually.

Wheel navigation applies only inside the presentation canvas; menus retain scrolling. Horizontal/modified scrolling and keyboard auto-repeat do not repeatedly advance.

## Multiple pages

.laydoc uses the Lay DSL to sequence independent .lay pages, each with its own size, resources, units, styles and steps.

<!-- example:examples/animation/presentation.laydoc -->

```laydoc
doc = document(name="LCSS animation presentation")
doc.add(page(src="presentation.lay", name="入场与翻转"))
doc.add(page(src="second.lay", name="区域揭示"))
```

![presentation.laydoc preview](../../site/media/animation-presentation-960.webp)

Source · [presentation.laydoc](../../examples/animation/presentation.laydoc) · Dependencies · [motion.lcss](../../examples/animation/motion.lcss), [presentation.lay](../../examples/animation/presentation.lay), [second.lay](../../examples/animation/second.lay)

<!-- /example -->

See [Documents](documents.en.md) for page references, stable IDs and export selection. Auto advances after windows and holds; the last completed page stays visible.

## Preparation, failure and exit

The first ready page can present while later pages prepare. Jumping to an unready page retains the current image and pauses until its first frame is ready. Failure reports page and source location with retry/cancel.

Presentation fixes the current document version; edits apply after exit. Exit restores original static geometry, selected page, zoom, scroll and focus. Screens fit at the original aspect ratio without stretching or cropping.

VS Code browser presentation uses a temporary session service bound to Tailscale; closing the session releases it. Choose embedded presentation for local-only use. Font, GPU, cache and measurement details belong in [Implementation and verification](animation-internals.en.md).

[Page transitions](page-transitions.en.md) provides 125 configurable effects, including page curl.

<a id="presenter"></a>

## Present from the current page and use speaker view

Start a presentation to replay the current preview page from the beginning. The menu also offers a windowed show, a show from the beginning and speaker view. Ending the show restores the preview state.

The primary button starts an audience-only fullscreen show, even when several displays are connected. Choose **Presenter view** in the menu to open a separate console with notes. The audience stays in the original window. Both windows start in windowed mode. Move them to the intended screens, then click **Enter fullscreen** or press F in the audience window. The console can focus the audience window and prompt the presenter, but the fullscreen request must originate in the audience window itself.

Leaving fullscreen keeps the presenter session alive. Ending the show closes the attached console. If the browser blocks the popup, use the audience window’s **Open presenter console** control to retry. Closing the console leaves the audience show running and allows the console to be reopened. A fullscreen failure permits continued windowed playback. Connecting or disconnecting displays leaves both windows under manual control. Web presentations, offline HTML and VS Code external-browser presentations share these controls. Opening presenter view from VS Code requires a browser click to open the console.

The audience window owns the timeline. Previous, next, pause, replay, blackout and whiteout in the console all operate on that timeline. The speaker timer runs independently and can be paused or reset. The current-page preview mirrors the rendered audience frame, including transitions, at up to 15 fps and 1280 pixels wide. Expensive copies reduce the rate to 10 or 5 fps. Only one frame is in flight, and hiding the console suspends mirroring. Next-page previews and thumbnails reuse the audience's CanvasKit instance during idle time.

Animation progress reaches 100% when the last step completes. The authored hold before an automatic page change appears as a separate waiting state. The console distinguishes completed, paused, click-waiting and static pages. **Replay this page** restarts a completed page.

The `startPresentation(view, {mode, fullscreen, startPageId})` entry point accepts `slides` (the default) or `presenter`; the older `auto` mode is an alias for `slides`. Without an explicit fullscreen setting, slides enter fullscreen and presenter view stays windowed. `enterFullscreen()` requests fullscreen in the current window and returns `ok`, `reason` and an optional `message`. `toggleFullscreen()` toggles that state. The audience supplies `animationProgress`, `animationStatus` and `holdRemaining` to the console.

### Add speaker notes to a page

Place standalone triple-quoted strings at the top level of the page’s own `.lay` file:

```lay
"""
    Introduce the panel layout.

    Then explain the relationship between the measurements.
"""
p = canvas(size=(160mm, 90mm))
'''
Conclude with the interpretation.
'''
```

Notes collect in source order. Assignment values, call arguments, function bodies, conditionals, loops and imported files do not contribute notes. Text is literal. Common indentation and surrounding blank lines are removed, and internal paragraphs are preserved. Edit notes in source and reopen the presentation. The optional `inspection.speakerNotes` field holds the text. Old projects without it show an empty-notes message. Notes are available to the console and offline project but do not appear in the audience picture, PDF, SVG or image exports.

### Page previews and stroke animation

The playback sidebar shows page thumbnails. Drag the divider to adjust its width or collapse it. Thumbnails retain page proportions. Arrow keys move through pages and Enter selects one. The sidebar hides during a slide-only show and returns afterwards.

The `draw` effect supports lines, curves, arrows, dashes and compound strokes. An endpoint head follows the growing stroke and ends at its static layout position. Fill-only, zero-length and invisible strokes emit `W_ANIMATION`. The object, other animations and step timing are preserved. Older offline projects without centerline data retain the static object and prompt for re-export.

<!-- example:examples/animation/presenter/demo.laydoc -->

```laydoc
doc=document(name="演讲者视图示例", transition=transition(name="fade",duration=500ms))
doc.add(page(src="welcome.lay",id="welcome",name="欢迎",transition="none"))
doc.add(page(src="draw.lay",id="draw",name="箭头绘制与讲稿"))
```

![demo.laydoc preview](../../site/media/animation-presenter-demo-960.webp)

Source · [demo.laydoc](../../examples/animation/presenter/demo.laydoc) · Dependencies · [draw.lay](../../examples/animation/presenter/draw.lay), [welcome.lay](../../examples/animation/presenter/welcome.lay)

<!-- /example -->
