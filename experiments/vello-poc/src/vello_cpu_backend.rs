use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use kurbo::{Affine, Cap, Join, Point, Rect, Shape, Stroke as KStroke};
use laymesh_render::display_list::{DisplayList, DrawKind, DrawNode, Paint, Resource, Stroke};
use vello_cpu::color::AlphaColor;
use vello_cpu::peniko::{ColorStop, ColorStops, Extend, Fill, Gradient, ImageQuality, ImageSampler};
use vello_cpu::{Image, ImageSource, PaintType, Pixmap, RenderContext, RenderSettings, Resources};

pub struct CpuBenchmarkResult {
    pub width: u16,
    pub height: u16,
    pub threads: u16,
    pub encode_ms: f64,
    pub render_p50_ms: f64,
    pub total_p50_ms: f64,
    pub png_bytes: Vec<u8>,
}

struct CpuImages {
    decoded: HashMap<String, Arc<Pixmap>>,
}

impl CpuImages {
    fn new(resources: &std::collections::BTreeMap<String, Resource>) -> Self {
        let mut decoded = HashMap::new();
        for (key, res) in resources {
            if res.mime.starts_with("image/") {
                if let Ok(img) = image::load_from_memory(&res.data) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    if w <= u16::MAX as u32 && h <= u16::MAX as u32 {
                        let mut pix = Pixmap::new(w as u16, h as u16);
                        let raw = rgba.into_raw();
                        let dst = pix.data_as_u8_slice_mut();
                        // Premultiply alpha for Pixmap
                        for (c_src, c_dst) in raw.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                            let a = c_src[3] as u32;
                            c_dst[0] = ((c_src[0] as u32 * a + 127) / 255) as u8;
                            c_dst[1] = ((c_src[1] as u32 * a + 127) / 255) as u8;
                            c_dst[2] = ((c_src[2] as u32 * a + 127) / 255) as u8;
                            c_dst[3] = c_src[3];
                        }
                        decoded.insert(key.clone(), Arc::new(pix));
                    }
                }
            }
        }
        Self { decoded }
    }
}

fn to_color(rgba: [f64; 4]) -> AlphaColor<vello_cpu::color::Srgb> {
    AlphaColor::new([rgba[0] as f32, rgba[1] as f32, rgba[2] as f32, rgba[3] as f32])
}

fn to_extend(spread: &str) -> Extend {
    match spread {
        "repeat" => Extend::Repeat,
        "reflect" => Extend::Reflect,
        _ => Extend::Pad,
    }
}

fn to_stops(stops: &[laymesh_render::display_list::Stop]) -> ColorStops {
    let mut out = ColorStops::default();
    for s in stops {
        out.push(ColorStop {
            offset: s.offset as f32,
            color: to_color(s.rgba).into(),
        });
    }
    out
}

fn to_paint(paint: &Paint) -> Option<(PaintType, Option<Affine>)> {
    match paint {
        Paint::None => None,
        Paint::Solid { rgba } => {
            if rgba[3] <= 0.0 {
                None
            } else {
                Some((PaintType::Solid(to_color(*rgba)), None))
            }
        }
        Paint::Linear {
            start,
            end,
            stops,
            transform,
            spread,
        } => {
            let mut g = Gradient::new_linear(
                Point::new(start[0], start[1]),
                Point::new(end[0], end[1]),
            );
            g.extend = to_extend(spread);
            g.stops = to_stops(stops);
            Some((PaintType::Gradient(g), Some(*transform)))
        }
        Paint::Radial {
            center,
            focal,
            radius,
            stops,
            transform,
            spread,
        } => {
            let mut g = if (center[0] - focal[0]).abs() < 1e-6 && (center[1] - focal[1]).abs() < 1e-6
            {
                Gradient::new_radial(Point::new(center[0], center[1]), *radius as f32)
            } else {
                Gradient::new_two_point_radial(
                    Point::new(focal[0], focal[1]),
                    0.0,
                    Point::new(center[0], center[1]),
                    *radius as f32,
                )
            };
            g.extend = to_extend(spread);
            g.stops = to_stops(stops);
            Some((PaintType::Gradient(g), Some(*transform)))
        }
        Paint::Conic {
            center,
            angle,
            stops,
            transform,
        } => {
            let start_rad = (*angle as f32).to_radians();
            let end_rad = start_rad + std::f32::consts::TAU;
            let mut g =
                Gradient::new_sweep(Point::new(center[0], center[1]), start_rad, end_rad);
            g.extend = Extend::Pad;
            g.stops = to_stops(stops);
            Some((PaintType::Gradient(g), Some(*transform)))
        }
        Paint::Pattern { .. } => {
            Some((PaintType::Solid(AlphaColor::from_rgba8(148, 163, 184, 80)), None))
        }
    }
}

fn to_stroke(s: &Stroke) -> KStroke {
    let cap = match s.cap.as_str() {
        "round" => Cap::Round,
        "square" => Cap::Square,
        _ => Cap::Butt,
    };
    let join = match s.join.as_str() {
        "round" => Join::Round,
        "bevel" => Join::Bevel,
        _ => Join::Miter,
    };
    let mut ks = KStroke::new(s.width)
        .with_caps(cap)
        .with_join(join)
        .with_miter_limit(s.miter);
    if !s.dash.is_empty() {
        ks = ks.with_dashes(s.offset, s.dash.clone());
    }
    ks
}

fn draw_node_cpu(
    ctx: &mut RenderContext,
    node: &DrawNode,
    parent_xf: Affine,
    images: &CpuImages,
    scale: f64,
) {
    let xf = parent_xf * node.transform;
    let needs_opacity = node.opacity < 0.9999;
    if needs_opacity {
        ctx.push_opacity_layer(node.opacity as f32);
    }

    // Analytical Gaussian-blurred rounded-rect shadows (multi-thread safe & identical to vello GPU).
    // Note: arbitrary-path `FilterFunction::Blur` is also built into vello_cpu 0.5, currently single-threaded only.
    for eff in &node.effects {
        if !eff.inner && eff.reflection.is_none() && eff.soft_edge.is_none() && eff.rgba[3] > 0.0 {
            let shadow_xf = xf * Affine::translate((eff.offset[0], eff.offset[1]));
            let bbox = match &node.kind {
                DrawKind::Path { path, .. } => Some(path.bounding_box()),
                DrawKind::Image { rect, .. } => Some(*rect),
                _ => eff.source_path.as_ref().map(|p| p.bounding_box()),
            };
            if let Some(bb) = bbox {
                let r = bb.inflate(eff.spread, eff.spread);
                if r.width() > 0.0 && r.height() > 0.0 {
                    ctx.set_transform(shadow_xf);
                    ctx.reset_paint_transform();
                    ctx.set_paint(to_color(eff.rgba));
                    ctx.fill_blurred_rounded_rect(&r, 0.0, eff.blur.max(0.1) as f32);
                }
            }
        }
    }

    match &node.kind {
        DrawKind::Group { children, clip, .. } => {
            if let Some(c) = clip {
                ctx.set_transform(xf);
                ctx.set_fill_rule(if c.even_odd {
                    Fill::EvenOdd
                } else {
                    Fill::NonZero
                });
                ctx.push_clip_layer(&c.path);
            }
            for child in children {
                draw_node_cpu(ctx, child, xf, images, scale);
            }
            if clip.is_some() {
                ctx.pop_layer();
            }
        }
        DrawKind::Path {
            path,
            fill,
            stroke,
            even_odd,
        } => {
            ctx.set_transform(xf);
            ctx.set_fill_rule(if *even_odd {
                Fill::EvenOdd
            } else {
                Fill::NonZero
            });
            if let Some((pt, p_xf)) = to_paint(fill) {
                ctx.set_paint(pt);
                if let Some(t) = p_xf {
                    ctx.set_paint_transform(t);
                } else {
                    ctx.reset_paint_transform();
                }
                ctx.fill_path(path);
            }
            if let Some(st) = stroke {
                if st.width > 0.0 && st.rgba[3] > 0.0 {
                    ctx.reset_paint_transform();
                    ctx.set_stroke(to_stroke(st));
                    ctx.set_paint(to_color(st.rgba));
                    ctx.stroke_path(path);
                }
            }
        }
        DrawKind::Glyphs {
            outlines, color, ..
        } => {
            if color[3] > 0.0 {
                ctx.set_transform(xf);
                ctx.reset_paint_transform();
                ctx.set_fill_rule(Fill::NonZero);
                ctx.set_paint(to_color(*color));
                for outline in outlines {
                    ctx.fill_path(outline);
                }
            }
        }
        DrawKind::Image {
            resource,
            rect,
            nearest,
        } => {
            if let Some(pix) = images.decoded.get(resource) {
                let sx = rect.width() / pix.width() as f64;
                let sy = rect.height() / pix.height() as f64;
                let img_xf =
                    xf * Affine::translate((rect.x0, rect.y0)) * Affine::scale_non_uniform(sx, sy);
                ctx.set_transform(img_xf);
                ctx.reset_paint_transform();
                let sampler = ImageSampler {
                    x_extend: Extend::Pad,
                    y_extend: Extend::Pad,
                    quality: if *nearest {
                        ImageQuality::Low
                    } else {
                        ImageQuality::Medium
                    },
                    alpha: 1.0,
                };
                let image = Image {
                    image: ImageSource::Pixmap(pix.clone()),
                    sampler,
                };
                ctx.set_paint(PaintType::Image(image));
                ctx.fill_rect(&Rect::new(0.0, 0.0, pix.width() as f64, pix.height() as f64));
            }
        }
    }

    if needs_opacity {
        ctx.pop_layer();
    }
}

pub fn render_vello_cpu(
    dl: &DisplayList,
    target_width: u16,
    iters: usize,
) -> Result<CpuBenchmarkResult, String> {
    let scale = target_width as f64 / dl.width.max(1e-3);
    let width = target_width;
    let height = ((dl.height * scale).round() as u16).max(1);
    let threads = std::thread::available_parallelism()
        .map(|n| n.get().saturating_sub(1).min(8) as u16)
        .unwrap_or(4);

    let settings = RenderSettings {
        num_threads: threads,
        ..Default::default()
    };

    let images = CpuImages::new(&dl.resources);
    let base_xf = Affine::scale(scale);
    let mut ctx = RenderContext::new_with(width, height, settings);
    let mut resources = Resources::new();
    let mut pixmap = Pixmap::new(width, height);

    let mut enc_times = Vec::with_capacity(iters);
    let mut ren_times = Vec::with_capacity(iters);
    let mut tot_times = Vec::with_capacity(iters);

    for _ in 0..iters {
        let t0 = Instant::now();
        ctx.reset();
        ctx.set_transform(Affine::IDENTITY);
        ctx.set_paint(AlphaColor::<vello_cpu::color::Srgb>::WHITE);
        ctx.fill_rect(&Rect::new(0.0, 0.0, width as f64, height as f64));
        for node in &dl.nodes {
            draw_node_cpu(&mut ctx, node, base_xf, &images, scale);
        }
        ctx.flush();
        let t_enc = t0.elapsed().as_secs_f64() * 1000.0;

        let t1 = Instant::now();
        ctx.render(&mut pixmap, &mut resources);
        let t_ren = t1.elapsed().as_secs_f64() * 1000.0;

        enc_times.push(t_enc);
        ren_times.push(t_ren);
        tot_times.push(t_enc + t_ren);
    }

    enc_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    ren_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    tot_times.sort_by(|a, b| a.partial_cmp(b).unwrap());

    let png_bytes = pixmap
        .into_png()
        .map_err(|e| format!("Pixmap::into_png failed: {e}"))?;

    Ok(CpuBenchmarkResult {
        width,
        height,
        threads,
        encode_ms: enc_times[enc_times.len() / 2],
        render_p50_ms: ren_times[ren_times.len() / 2],
        total_p50_ms: tot_times[tot_times.len() / 2],
        png_bytes,
    })
}
