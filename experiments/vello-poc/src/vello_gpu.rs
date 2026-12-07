use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use kurbo::{Affine, Cap, Join, Point, Rect, Shape, Stroke as KStroke};
use laymesh_render::display_list::{DisplayList, DrawKind, DrawNode, Paint, Resource, Stroke};
use vello::peniko::{
    BlendMode, Blob, Brush, Color, ColorStop, ColorStops, Compose, Extend, Fill, Gradient,
    ImageAlphaType, ImageBrush, ImageData, ImageFormat, ImageQuality, Mix,
};
use vello::wgpu;
use vello::{AaConfig, AaSupport, RenderParams, Renderer, RendererOptions, Scene};

pub struct GpuBenchmarkResult {
    pub adapter_name: String,
    pub backend: String,
    pub width: u32,
    pub height: u32,
    pub encode_ms: f64,
    pub cold_gpu_ms: f64,
    pub warm_gpu_p50_ms: f64,
    pub warm_gpu_min_ms: f64,
    pub rgba: Vec<u8>,
}

struct ImageCache {
    decoded: HashMap<String, ImageData>,
}

impl ImageCache {
    fn new(resources: &std::collections::BTreeMap<String, Resource>) -> Self {
        let mut decoded = HashMap::new();
        for (key, res) in resources {
            if res.mime.starts_with("image/") {
                if let Ok(img) = image::load_from_memory(&res.data) {
                    let rgba = img.to_rgba8();
                    let (w, h) = rgba.dimensions();
                    decoded.insert(
                        key.clone(),
                        ImageData {
                            data: Blob::new(Arc::new(rgba.into_raw())),
                            format: ImageFormat::Rgba8,
                            alpha_type: ImageAlphaType::Alpha,
                            width: w,
                            height: h,
                        },
                    );
                }
            }
        }
        Self { decoded }
    }
}

fn to_color(rgba: [f64; 4]) -> Color {
    Color::new([rgba[0] as f32, rgba[1] as f32, rgba[2] as f32, rgba[3] as f32])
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

fn to_brush(paint: &Paint) -> Option<(Brush, Option<Affine>)> {
    match paint {
        Paint::None => None,
        Paint::Solid { rgba } => {
            if rgba[3] <= 0.0 {
                None
            } else {
                Some((Brush::Solid(to_color(*rgba)), None))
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
            Some((Brush::Gradient(g), Some(*transform)))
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
            Some((Brush::Gradient(g), Some(*transform)))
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
            Some((Brush::Gradient(g), Some(*transform)))
        }
        Paint::Pattern { .. } => Some((Brush::Solid(Color::from_rgba8(148, 163, 184, 80)), None)),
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

fn node_bbox(node: &DrawNode, xf: Affine) -> Option<Rect> {
    let mut acc: Option<Rect> = None;
    let mut merge = |r: Rect| {
        if r.width() <= 0.0 && r.height() <= 0.0 {
            return;
        }
        acc = Some(match acc {
            Some(cur) => cur.union(r),
            None => r,
        });
    };
    let corners_bbox = |r: Rect, m: Affine| -> Rect {
        let p0 = m * Point::new(r.x0, r.y0);
        let p1 = m * Point::new(r.x1, r.y0);
        let p2 = m * Point::new(r.x0, r.y1);
        let p3 = m * Point::new(r.x1, r.y1);
        Rect::new(
            p0.x.min(p1.x).min(p2.x).min(p3.x),
            p0.y.min(p1.y).min(p2.y).min(p3.y),
            p0.x.max(p1.x).max(p2.x).max(p3.x),
            p0.y.max(p1.y).max(p2.y).max(p3.y),
        )
    };
    match &node.kind {
        DrawKind::Group { children, clip, .. } => {
            if let Some(c) = clip {
                let bb = c.path.bounding_box();
                if bb.width() > 0.0 || bb.height() > 0.0 {
                    return Some(corners_bbox(bb, xf));
                }
            }
            for child in children {
                if let Some(r) = node_bbox(child, xf * child.transform) {
                    merge(r);
                }
            }
        }
        DrawKind::Path { path, stroke, .. } => {
            let mut bb = path.bounding_box();
            if let Some(st) = stroke {
                let pad = st.width.max(0.0);
                bb = bb.inflate(pad, pad);
            }
            merge(corners_bbox(bb, xf));
        }
        DrawKind::Glyphs { outlines, .. } => {
            for o in outlines {
                merge(corners_bbox(o.bounding_box(), xf));
            }
        }
        DrawKind::Image { rect, .. } => {
            merge(corners_bbox(*rect, xf));
        }
    }
    acc
}

fn encode_node(
    scene: &mut Scene,
    node: &DrawNode,
    parent_xf: Affine,
    images: &ImageCache,
    page_rect: Rect,
) {
    if node.opacity <= 1e-5 {
        return;
    }
    let xf = parent_xf * node.transform;
    let has_opacity = node.opacity < 0.9999;

    let can_fold_opacity = has_opacity
        && node.effects.is_empty()
        && match &node.kind {
            DrawKind::Glyphs { .. } => true,
            DrawKind::Path { fill, stroke, .. } => {
                let has_fill = !matches!(fill, Paint::None);
                let has_stroke = stroke
                    .as_ref()
                    .map(|s| s.width > 0.0 && s.rgba[3] > 0.0)
                    .unwrap_or(false);
                !(has_fill && has_stroke)
            }
            _ => false,
        };

    let needs_layer = has_opacity && !can_fold_opacity;
    if needs_layer {
        let clip_rect = node_bbox(node, xf)
            .map(|r| r.inflate(4.0, 4.0).intersect(page_rect))
            .unwrap_or(page_rect);
        if clip_rect.width() <= 0.0 || clip_rect.height() <= 0.0 {
            return;
        }
        scene.push_layer(
            Fill::NonZero,
            BlendMode::new(Mix::Normal, Compose::SrcOver),
            node.opacity as f32,
            Affine::IDENTITY,
            &clip_rect,
        );
    }
    let alpha_mul = if can_fold_opacity { node.opacity } else { 1.0 };

    // Drop shadows (analytical blurred rounded rect where applicable)
    for eff in &node.effects {
        if !eff.inner && eff.reflection.is_none() && eff.soft_edge.is_none() && eff.rgba[3] > 0.0 {
            let shadow_xf = xf * Affine::translate((eff.offset[0], eff.offset[1]));
            let bbox = match &node.kind {
                DrawKind::Path { path, .. } => Some(path.bounding_box()),
                DrawKind::Image { rect, .. } => Some(*rect),
                _ => eff.source_path.as_ref().map(|p| p.bounding_box()),
            };
            if let Some(b) = bbox {
                let r = b.inflate(eff.spread, eff.spread);
                let radius = if eff.blur > 0.0 { 1.5 } else { 0.0 };
                scene.draw_blurred_rounded_rect(
                    shadow_xf,
                    r,
                    to_color(eff.rgba),
                    radius,
                    eff.blur.max(0.05),
                );
            }
        }
    }

    match &node.kind {
        DrawKind::Group { children, clip, .. } => {
            if let Some(c) = clip {
                let rule = if c.even_odd {
                    Fill::EvenOdd
                } else {
                    Fill::NonZero
                };
                scene.push_clip_layer(rule, xf, &c.path);
            }
            for child in children {
                encode_node(scene, child, xf, images, page_rect);
            }
            if clip.is_some() {
                scene.pop_layer();
            }
        }
        DrawKind::Path {
            path,
            fill,
            stroke,
            even_odd,
        } => {
            let rule = if *even_odd {
                Fill::EvenOdd
            } else {
                Fill::NonZero
            };
            if let Some((brush, b_xf)) = to_brush(fill) {
                let brush = if alpha_mul < 0.9999 {
                    match brush {
                        Brush::Solid(c) => Brush::Solid(c.multiply_alpha(alpha_mul as f32)),
                        Brush::Gradient(mut g) => {
                            for stop in g.stops.0.iter_mut() {
                                stop.color = stop.color.multiply_alpha(alpha_mul as f32);
                            }
                            Brush::Gradient(g)
                        }
                        other => other,
                    }
                } else {
                    brush
                };
                scene.fill(rule, xf, &brush, b_xf, path);
            }
            if let Some(st) = stroke {
                if st.width > 0.0 && st.rgba[3] > 0.0 {
                    let ks = to_stroke(st);
                    let mut c = st.rgba;
                    c[3] *= alpha_mul;
                    scene.stroke(&ks, xf, to_color(c), None, path);
                }
            }
        }
        DrawKind::Glyphs {
            outlines, color, ..
        } => {
            if color[3] > 0.0 {
                let mut col = *color;
                col[3] *= alpha_mul;
                let c = to_color(col);
                for outline in outlines {
                    scene.fill(Fill::NonZero, xf, c, None, outline);
                }
            }
        }
        DrawKind::Image {
            resource,
            rect,
            nearest,
        } => {
            if let Some(img) = images.decoded.get(resource) {
                let sx = rect.width() / img.width as f64;
                let sy = rect.height() / img.height as f64;
                let img_xf = xf * Affine::translate((rect.x0, rect.y0)) * Affine::scale_non_uniform(sx, sy);
                let quality = if *nearest {
                    ImageQuality::Low
                } else {
                    ImageQuality::Medium
                };
                let brush = ImageBrush::new(img.clone()).with_quality(quality);
                scene.draw_image(&brush, img_xf);
            }
        }
    }

    if needs_layer {
        scene.pop_layer();
    }
}

pub fn render_vello_gpu(
    dl: &DisplayList,
    target_width: u32,
    warm_iters: usize,
) -> Result<GpuBenchmarkResult, String> {
    let scale = target_width as f64 / dl.width.max(1e-3);
    let width = target_width;
    let height = ((dl.height * scale).round() as u32).max(1);

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
        ..Default::default()
    }))
    .map_err(|e| format!("No wgpu adapter: {e:?}"))?;

    let info = adapter.get_info();
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("vello-poc-device"),
        required_features: wgpu::Features::empty(),
        required_limits: wgpu::Limits::default(),
        ..Default::default()
    }))
    .map_err(|e| format!("request_device failed: {e}"))?;
    device.on_uncaptured_error(std::sync::Arc::new(|err| {
        eprintln!("[wgpu uncaptured error] {err}");
    }));

    let mut renderer = Renderer::new(
        &device,
        RendererOptions {
            use_cpu: false,
            antialiasing_support: AaSupport::area_only(),
            num_init_threads: None,
            pipeline_cache: None,
        },
    )
    .map_err(|e| format!("Renderer::new failed: {e:?}"))?;

    let images = ImageCache::new(&dl.resources);
    let page_rect = Rect::new(0.0, 0.0, width as f64, height as f64);

    let t_enc = Instant::now();
    let mut scene = Scene::new();
    let base_xf = Affine::scale(scale);
    for node in &dl.nodes {
        encode_node(&mut scene, node, base_xf, &images, page_rect);
    }
    let encode_ms = t_enc.elapsed().as_secs_f64() * 1000.0;

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("vello-target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

    let params = RenderParams {
        base_color: Color::WHITE,
        width,
        height,
        antialiasing_method: AaConfig::Area,
    };

    // Cold render
    let t_cold = Instant::now();
    renderer
        .render_to_texture(&device, &queue, &scene, &view, &params)
        .map_err(|e| format!("render_to_texture failed: {e:?}"))?;
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let cold_gpu_ms = t_cold.elapsed().as_secs_f64() * 1000.0;

    // Warm renders (re-encode + GPU submit + wait)
    let mut warm_times = Vec::with_capacity(warm_iters);
    for _ in 0..warm_iters {
        let t0 = Instant::now();
        scene.reset();
        for node in &dl.nodes {
            encode_node(&mut scene, node, base_xf, &images, page_rect);
        }
        renderer
            .render_to_texture(&device, &queue, &scene, &view, &params)
            .map_err(|e| format!("render_to_texture warm failed: {e:?}"))?;
        let _ = device.poll(wgpu::PollType::wait_indefinitely());
        warm_times.push(t0.elapsed().as_secs_f64() * 1000.0);
    }
    warm_times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let warm_gpu_p50_ms = warm_times[warm_times.len() / 2];
    let warm_gpu_min_ms = warm_times[0];

    // Readback to RGBA bytes
    let padded_bpr = ((width * 4 + 255) / 256) * 256;
    let buf_size = (padded_bpr as u64) * (height as u64);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("vello-readback"),
        size: buf_size,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_bpr),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));

    let slice = readback.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    rx.recv()
        .map_err(|_| "map_async recv failed".to_string())?
        .map_err(|e| format!("map_async err: {e:?}"))?;

    let data = slice
        .get_mapped_range()
        .map_err(|e| format!("get_mapped_range failed: {e:?}"))?;
    let mut rgba = Vec::with_capacity((width * height * 4) as usize);
    for row in 0..height as usize {
        let start = row * padded_bpr as usize;
        rgba.extend_from_slice(&data[start..start + (width as usize) * 4]);
    }
    drop(data);
    readback.unmap();

    Ok(GpuBenchmarkResult {
        adapter_name: info.name,
        backend: format!("{:?}", info.backend),
        width,
        height,
        encode_ms,
        cold_gpu_ms,
        warm_gpu_p50_ms,
        warm_gpu_min_ms,
        rgba,
    })
}
