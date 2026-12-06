# Images, calibration, shapes, 3D and media

The [microscopy plate](../examples/microscopy.lay) derives its canvas size and image height from source pixel dimensions (`source_px_w`, `source_px_h`), keeping zero hardcoded aspect fractions. Its teaching calibration is 0.25 µm per pixel on [phantom.webp](../examples/assets/phantom.webp); for real micrographs, always use the instrument's measured calibration.

Crop coordinates (`crop=box(...)`) run from 0 to 1 in the source image. With cropped width fraction *f*, source width *N* px, and calibration *c* µm/px, a panel printed *W* mm wide spans *fNc* µm, so an *L* µm vector scale bar has length *WL/(fNc)* mm. Encapsulate each scale bar in a helper function returning a `group()`, then position it with `page.add(scale_bar(...), anchor=bottom_left, target=field.bottom_left, offset=(2 mm, -2 mm))`. Keep the ROI outline and zoomed inset driven by the same `roi_x`, `roi_y`, and `fraction` variables, and use an aspect-preserving fit (`size=(w, auto)`).

## Connectors, shapes, 3D effects and media

- **Connectors & contours**: The [reaction scheme](../examples/schematic.lay) constructs labeled states as `group()` materials and links their facing anchors via two-ended `arrow` placement (`start=...`, `end=...`). Query `arrow`, `arrow.arc`, `arrow.bent`, `arrow.uturn`, `arrow.chevron`, `arrow.path`, and `fuse` (merges visible outlines of two placed vector instances).
- **Visual effects & 3D**: Attach `shadow`, `glow`, `reflection`, `soft_edge`, `three_d`, `text_path`, `text_warp`, or `text_extrude` (query exact fields via `lookup_api.py`).
- **Video & audio**: Place `video(src=..., poster=...)` like an image and schedule playback with `page.play(...)`, `step.play(...)`, or cross-page `doc.play(audio(src=...), ...)` in `.laydoc`. Set `export_start` on click-triggered videos for deterministic MP4 export.
