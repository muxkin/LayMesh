# 显微图拼版与局部放大

在同一张图上配对展示完整视场和局部细节。左图白框与右图使用同一组裁剪参数，标尺按各自覆盖的原图像素数计算。

<!-- example:examples/recipes/microscopy/figure.lay -->

```lay
# Synthetic image. The teaching calibration is 0.25 µm per source pixel.
source_px_w = 480
source_px_h = 320
um_per_px = 0.25

field_w = 84 mm
field_h = field_w * source_px_h / source_px_w
detail_w = 63 mm
gap = 12 mm
pad_x = 5.5 mm
top_pad = 10 mm
bottom_pad = 7 mm

fraction = 0.5
roi_x = 0.25
roi_y = 0.25

amber = "#E69F00"
ink = "#162d42"

page = canvas(name="Field and detail",
              size=(field_w + gap + detail_w + pad_x * 2, top_pad + field_h + bottom_pad),
              background="#ffffff", font_family="DejaVu Sans", font_size=9 pt, color=ink)
photo = image(src="phantom.webp")

# Return a reusable vector scale bar group (materials-journal style) positioned via anchors.
function scale_bar(width, pixels, microns, caption) {
  length = width * microns / (pixels * um_per_px)
  g = group()
  strip = g.add(rect(size=(length + 4.0 mm, 6.2 mm), fill="#ffffffeb",
                     border_color="#111827", border_width=0.4 pt))
  bar = g.add(rect(size=(length, 1.05 mm), fill="#111827"),
              anchor=bottom_left, target=strip.bottom_left, offset=(2.0 mm, -0.95 mm))
  g.add(text(caption, font_size=7.2 pt, font_weight=700, color="#111827"),
        anchor=bottom_center, target=bar.top_center, offset=(0 mm, -0.45 mm))
  return g
}

field = page.add(photo, size=(field_w, auto), offset=(pad_x, top_pad))
page.add(rect(size=(field_w, field_h), fill="none", border_color="#334155", border_width=0.6 pt),
         anchor=top_left, target=field.top_left)
page.add(text("(a)  Synthetic grain field (120 × 80 µm)", font_weight=700),
         anchor=bottom_left, target=field.top_left, offset=(0 mm, -2.5 mm))

# Both axes use the same crop fraction so the aspect ratio matches source_px_w:source_px_h.
roi = page.add(rect(size=(field_w * fraction, field_h * fraction), fill="none",
                    border_color=amber, border_width=0.95 pt),
               target=field.top_left, offset=(field_w * roi_x, field_h * roi_y))
page.add(scale_bar(field_w, source_px_w, 20, "20 µm"),
         anchor=bottom_left, target=field.bottom_left, offset=(2 mm, -2 mm))

detail = page.add(image(src="phantom.webp",
                        effects=[shadow(offset=(0.6 mm, 0.8 mm), blur=0.8 mm, opacity=0.24)]),
                  crop=box(offset=(roi_x, roi_y), size=(fraction, fraction)),
                  size=(detail_w, auto), target=field.middle_right,
                  anchor=middle_left, offset=(gap, 0 mm))
page.add(rect(size=(detail.width, detail.height), fill="none",
              border_color=amber, border_width=0.95 pt),
         anchor=top_left, target=detail.top_left)

# Zoom callout lines link the ROI box to the enlarged detail frame.
page.add(line(line_color=amber, line_width=0.75 pt, line_style=dashed),
         start=roi.top_right, end=detail.top_left)
page.add(line(line_color=amber, line_width=0.75 pt, line_style=dashed),
         start=roi.bottom_right, end=detail.bottom_left)

page.add(text("(b)  2× ROI detail", font_weight=700),
         anchor=bottom_left, target=detail.top_left, offset=(0 mm, -2.5 mm))
page.add(scale_bar(detail_w, source_px_w * fraction, 10, "10 µm"),
         anchor=bottom_left, target=detail.bottom_left, offset=(2 mm, -2 mm))

# Feature callout arrow pointing to a grain-boundary triple junction.
callout = page.add(text("Triple junction", font_size=7.2 pt, font_weight=700, color=ink),
                   anchor=bottom_right, target=detail.top_right, offset=(-0.5 mm, -2.5 mm))
page.add(line(line_color="#ffffff", line_width=1.4 pt, end_head=head(shape=triangle, size=(1.9 mm, 1.4 mm))),
         start=callout.bottom_center, end=detail.center,
         start_offset=(0 mm, 0.8 mm), end_offset=(-2.5 mm, -13.5 mm))
page.add(line(line_color="#C84B11", line_width=0.8 pt, end_head=head(shape=triangle, size=(1.6 mm, 1.2 mm))),
         start=callout.bottom_center, end=detail.center,
         start_offset=(0 mm, 0.8 mm), end_offset=(-2.5 mm, -13.5 mm))
```

![figure.lay 渲染结果](../../site/media/recipes-microscopy-figure-960.webp)

源码 · [figure.lay](../../examples/recipes/microscopy/figure.lay) · 依赖 · [phantom.webp](../../examples/recipes/microscopy/phantom.webp)

<!-- /example -->

## 从源图像素校准标尺

本例使用可复现的合成晶粒图，大小为 480 × 320 px，教学设定为 0.25 µm/px。实际显微图需要使用仪器元数据或同一倍率的校准结果。替换原图时，一起更新像素宽度、长宽比和像素间距。

最终标尺的排版宽度 = 照片的排版宽度 × 标尺代表的实际长度 ÷ 视场的实际宽度。可从本例的两个尺度核对：

| 视图 | 视场宽度 | 图片排版宽度 | 标尺实际长度 | 标尺排版宽度 |
| --- | --- | --- | --- | --- |
| 完整视场 | 480 × 0.25 = 120 µm | 84 mm | 20 µm | 14 mm |
| 局部放大 | 240 × 0.25 = 60 µm | 63 mm | 10 µm | 10.5 mm |

## 定位白框与局部图

`roi_x` 和 `roi_y` 给出裁剪起点在原图中的归一化坐标。本例从 (0.25, 0.25) 起，水平和垂直各取一半，得到中心的 240 × 160 px。白框将这组比例乘以左图的排版尺寸。局部图用同一组比例调用 `crop`，保持 3:2 宽高比。

移动起点时确保「起点 + 裁剪比例」在两个方向上都不超过 1。若重新采样了原始图像，先重新计算每个像素的物理长度。仅调整导出 DPI 会改变输出像素总数，印刷标尺的毫米长度保持固定。

## 矢量叠加和导出

标尺线是毫米尺寸的矩形，文字和取景框也由 LayMesh 单独绘制。浅色阴影只应用于右侧细节图。读者可以辨认标注层，并从源文件取回未加标记的照片。

从仓库根目录导出 PDF，再放大检查取景区中的晶界是否和右图对应。合成图的[生成脚本](../../examples/recipes/microscopy/phantom.py)固定随机种子，可以重新生成同一个素材。

```sh
laymesh validate examples/recipes/microscopy/figure.lay
laymesh render examples/recipes/microscopy/figure.lay -o micrograph.pdf
```

[图像裁剪](images.zh-CN.md) · [图像接口](interface-reference.zh-CN.md#image)
