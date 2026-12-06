# Images, calibration and connections

The [microscopy plate](../examples/microscopy.lay) uses a [synthetic 480 × 320 pixel grain field](../examples/assets/phantom.webp). Its teaching calibration is 0.25 µm per source pixel. For real measurements, use the source image's measured calibration and retain its acquisition record.

Crop coordinates run from zero to one in the source image. With a cropped width fraction *f*, a source width of *N* pixels and calibration *c* µm per pixel, a panel printed *W* mm wide spans *fNc* µm. Draw a vector bar for *L* µm at a length of *WL/(fNc)* mm. Use separate scales for the full field and inset. Regenerate both after changing a crop or panel size.

Keep the ROI outline and inset tied to the same normalized crop. Put the scale bar and caption on a contrasting strip so a feature underneath cannot obscure them. Use an aspect-preserving fit to maintain isotropic calibration.

The [reaction scheme](../examples/schematic.lay) constructs labeled states as groups and connects their facing instance anchors using a two-ended placement. Move either state and the endpoints follow. To connect arbitrary shapes at their contour, query each instance's path before placing the connector.
