//! Pure-Rust Vello CPU command adapter, shared by native multi-threaded raster,
//! PDF local effect/gradient tiles, and WASM browser rendering.
use crate::{
    display_list::*,
    error,
    retained::NodeFrame,
    vello_effects::{
        affine_to_3x3, apply_alpha_mask_in_place, extract_alpha, gaussian_blur_alpha,
        gaussian_blur_pixmap, invert_3x3, morphology_alpha, mul_3x3, pixmap_from_unpremul_rgba,
        pixmap_to_unpremul_rgba, project_rect, shift_alpha, tint_alpha_to_pixmap,
        warp_projective_pixmap,
    },
};
use kurbo::{Affine, Cap, Join, Point, Rect, Shape, Stroke as KStroke};
use laymesh_core::Result;
use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};
use vello_cpu::color::{AlphaColor, Srgb};
use vello_cpu::peniko::{
    ColorStop, ColorStops, Extend, Fill, Gradient, ImageQuality, ImageSampler,
};
use vello_cpu::{
    Image, ImageSource, Mask, PaintType, Pixmap, RenderContext, RenderSettings, Resources,
};

static NEXT_TILE_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone)]
pub(crate) struct SurfaceTile {
    #[cfg_attr(not(test), allow(dead_code))]
    pub id: u64,
    pub rect: Rect,
    pub pixmap: Arc<Pixmap>,
}

impl SurfaceTile {
    pub(crate) fn new(rect: Rect, pixmap: Arc<Pixmap>) -> Self {
        Self {
            id: NEXT_TILE_ID.fetch_add(1, Ordering::Relaxed),
            rect,
            pixmap,
        }
    }
    pub(crate) fn bytes(&self) -> u64 {
        self.pixmap.width() as u64 * self.pixmap.height() as u64 * 4
    }
}

pub(crate) fn render_settings_for(width: u16, height: u16) -> RenderSettings {
    #[cfg(feature = "native")]
    {
        let pixels = width as u64 * height as u64;
        let threads = if pixels >= 64_000 {
            std::thread::available_parallelism()
                .map(|n| n.get().saturating_sub(1).min(8) as u16)
                .unwrap_or(0)
        } else {
            0
        };
        RenderSettings {
            num_threads: threads,
            ..Default::default()
        }
    }
    #[cfg(not(feature = "native"))]
    {
        let _ = (width, height);
        RenderSettings::default()
    }
}

#[inline]
pub(crate) fn to_color(rgba: [f64; 4]) -> AlphaColor<Srgb> {
    AlphaColor::new([
        rgba[0].clamp(0.0, 1.0) as f32,
        rgba[1].clamp(0.0, 1.0) as f32,
        rgba[2].clamp(0.0, 1.0) as f32,
        rgba[3].clamp(0.0, 1.0) as f32,
    ])
}

fn to_extend(spread: &str) -> Extend {
    match spread {
        "repeat" => Extend::Repeat,
        "reflect" => Extend::Reflect,
        _ => Extend::Pad,
    }
}

fn to_stops(stops: &[Stop]) -> ColorStops {
    let v: Vec<ColorStop> = stops
        .iter()
        .map(|s| ColorStop::from((s.offset as f32, to_color(s.rgba))))
        .collect();
    ColorStops::from(v.as_slice())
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

#[derive(Clone)]
pub(crate) enum RasterImage {
    Single(Arc<Pixmap>),
    Large {
        width: u32,
        height: u32,
        rgba: Arc<Vec<u8>>,
    },
}

pub(crate) fn rgba_image(width: u32, height: u32, rgba: &[u8]) -> Result<RasterImage> {
    if width == 0 || height == 0 {
        return Err(error("Invalid image dimensions"));
    }
    if rgba.len() != width as usize * height as usize * 4 {
        return Err(error("Invalid RGBA buffer size"));
    }
    if let (Ok(w), Ok(h)) = (u16::try_from(width), u16::try_from(height)) {
        Ok(RasterImage::Single(Arc::new(pixmap_from_unpremul_rgba(
            w, h, rgba,
        ))))
    } else {
        Ok(RasterImage::Large {
            width,
            height,
            rgba: Arc::new(rgba.to_vec()),
        })
    }
}

pub(crate) fn decode_image(resource: &Resource) -> Result<RasterImage> {
    if resource.mime == "image/x-laymesh-rgba" {
        if resource.data.len() < 8 {
            return Err(error("Invalid RGBA image"));
        }
        let w = u32::from_le_bytes(resource.data[..4].try_into().unwrap());
        let h = u32::from_le_bytes(resource.data[4..8].try_into().unwrap());
        let budget = crate::active_max_pixels();
        if w as u64 * h as u64 > budget
            || resource.data.len() != 8 + w as usize * h as usize * 4
        {
            return Err(error("Invalid RGBA image dimensions"));
        }
        return rgba_image(w, h, &resource.data[8..]);
    }
    let image = image::load_from_memory(&resource.data)
        .map_err(|e| error(e.to_string()))?
        .into_rgba8();
    if image.width() as u64 * image.height() as u64 > crate::active_max_pixels() {
        return Err(error("Image exceeds pixel budget"));
    }
    rgba_image(image.width(), image.height(), image.as_raw())
}

pub(crate) fn rgba_pixmap(width: u32, height: u32, rgba: &[u8]) -> Result<Arc<Pixmap>> {
    if width == 0 || height == 0 {
        return Err(error("Invalid image dimensions"));
    }
    let w = u16::try_from(width).map_err(|_| error("Image width exceeds u16 limit"))?;
    let h = u16::try_from(height).map_err(|_| error("Image height exceeds u16 limit"))?;
    if rgba.len() != width as usize * height as usize * 4 {
        return Err(error("Invalid RGBA buffer size"));
    }
    Ok(Arc::new(pixmap_from_unpremul_rgba(w, h, rgba)))
}

fn image_pattern(n: &DrawNode) -> bool {
    match &n.kind {
        DrawKind::Image { .. } => true,
        DrawKind::Group { children, .. } => children.len() == 1 && image_pattern(&children[0]),
        _ => false,
    }
}

fn is_affine_3x3(m: [f64; 9]) -> bool {
    m[6].abs() <= 1e-12 && m[7].abs() <= 1e-12 && (m[8] - 1.0).abs() <= 1e-12
}

fn draw_pixmap(
    ctx: &mut RenderContext,
    pixmap: Arc<Pixmap>,
    xf: Affine,
    rect: Rect,
    nearest: bool,
) {
    let pw = pixmap.width() as f64;
    let ph = pixmap.height() as f64;
    if pw <= 0.0 || ph <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let sx = rect.width() / pw;
    let sy = rect.height() / ph;
    let img_xf = xf * Affine::translate((rect.x0, rect.y0)) * Affine::scale_non_uniform(sx, sy);
    let quality = if nearest {
        ImageQuality::Low
    } else {
        ImageQuality::Medium
    };
    ctx.set_transform(img_xf);
    ctx.reset_paint_transform();
    ctx.set_paint(PaintType::Image(Image {
        image: ImageSource::Pixmap(pixmap),
        sampler: ImageSampler {
            x_extend: Extend::Pad,
            y_extend: Extend::Pad,
            quality,
            alpha: 1.0,
        },
    }));
    ctx.fill_rect(&Rect::new(0.0, 0.0, pw, ph));
}

fn draw_raster_image(
    ctx: &mut RenderContext,
    image: &RasterImage,
    xf: Affine,
    rect: Rect,
    nearest: bool,
) {
    match image {
        RasterImage::Single(pix) => draw_pixmap(ctx, pix.clone(), xf, rect, nearest),
        RasterImage::Large {
            width,
            height,
            rgba,
        } => {
            // Resample large (> u16::MAX) images directly into the clipped device bbox
            // so there are zero internal tile seams.
            let c0 = xf * Point::new(rect.x0, rect.y0);
            let c1 = xf * Point::new(rect.x1, rect.y0);
            let c2 = xf * Point::new(rect.x0, rect.y1);
            let c3 = xf * Point::new(rect.x1, rect.y1);
            let dev_bb = Rect::new(
                c0.x.min(c1.x).min(c2.x).min(c3.x),
                c0.y.min(c1.y).min(c2.y).min(c3.y),
                c0.x.max(c1.x).max(c2.x).max(c3.x),
                c0.y.max(c1.y).max(c2.y).max(c3.y),
            )
            .intersect(Rect::new(0.0, 0.0, ctx.width() as f64, ctx.height() as f64));
            if dev_bb.width() <= 0.0 || dev_bb.height() <= 0.0 || xf.determinant().abs() <= 1e-18 {
                return;
            }
            let x0 = dev_bb.x0.floor().max(0.0) as usize;
            let y0 = dev_bb.y0.floor().max(0.0) as usize;
            let x1 = dev_bb.x1.ceil().min(ctx.width() as f64) as usize;
            let y1 = dev_bb.y1.ceil().min(ctx.height() as f64) as usize;
            let dw = (x1 - x0).clamp(1, u16::MAX as usize);
            let dh = (y1 - y0).clamp(1, u16::MAX as usize);
            let inv = xf.inverse();
            let sw = *width as usize;
            let sh = *height as usize;
            let mut out = vec![0u8; dw * dh * 4];
            let sample_px = |ix: isize, iy: isize| -> [f64; 4] {
                let cx = ix.clamp(0, sw as isize - 1) as usize;
                let cy = iy.clamp(0, sh as isize - 1) as usize;
                let off = (cy * sw + cx) * 4;
                [
                    rgba[off] as f64,
                    rgba[off + 1] as f64,
                    rgba[off + 2] as f64,
                    rgba[off + 3] as f64,
                ]
            };
            for py in 0..dh {
                let dy = (y0 + py) as f64 + 0.5;
                for px in 0..dw {
                    let dx = (x0 + px) as f64 + 0.5;
                    let lp = inv * Point::new(dx, dy);
                    if lp.x < rect.x0 || lp.x > rect.x1 || lp.y < rect.y0 || lp.y > rect.y1 {
                        continue;
                    }
                    let u = ((lp.x - rect.x0) / rect.width()) * sw as f64 - 0.5;
                    let v = ((lp.y - rect.y0) / rect.height()) * sh as f64 - 0.5;
                    let dst = (py * dw + px) * 4;
                    if nearest {
                        let c = sample_px(u.round() as isize, v.round() as isize);
                        for k in 0..4 {
                            out[dst + k] = c[k].round().clamp(0.0, 255.0) as u8;
                        }
                    } else {
                        let ix = u.floor() as isize;
                        let iy = v.floor() as isize;
                        let fx = u - ix as f64;
                        let fy = v - iy as f64;
                        let c00 = sample_px(ix, iy);
                        let c10 = sample_px(ix + 1, iy);
                        let c01 = sample_px(ix, iy + 1);
                        let c11 = sample_px(ix + 1, iy + 1);
                        for k in 0..4 {
                            let val = (c00[k] * (1.0 - fx) + c10[k] * fx) * (1.0 - fy)
                                + (c01[k] * (1.0 - fx) + c11[k] * fx) * fy;
                            out[dst + k] = val.round().clamp(0.0, 255.0) as u8;
                        }
                    }
                }
            }
            let pix = Arc::new(pixmap_from_unpremul_rgba(dw as u16, dh as u16, &out));
            draw_pixmap(
                ctx,
                pix,
                Affine::IDENTITY,
                Rect::new(x0 as f64, y0 as f64, (x0 + dw) as f64, (y0 + dh) as f64),
                true,
            );
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct EffectCacheKey {
    path_bits: Vec<u64>,
    work_bits: [u64; 4],
    pw: u16,
    ph: u16,
    blur_bits: u64,
    spread_bits: u64,
    offset_bits: [u64; 2],
    rgba_bits: [u64; 4],
    inner: bool,
    knockout: bool,
}

fn bezpath_bits(path: &kurbo::BezPath) -> Vec<u64> {
    use kurbo::PathEl;
    let mut out = Vec::with_capacity(path.elements().len() * 3);
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                out.push(0);
                out.push(p.x.to_bits());
                out.push(p.y.to_bits());
            }
            PathEl::LineTo(p) => {
                out.push(1);
                out.push(p.x.to_bits());
                out.push(p.y.to_bits());
            }
            PathEl::QuadTo(p1, p2) => {
                out.push(2);
                out.push(p1.x.to_bits());
                out.push(p1.y.to_bits());
                out.push(p2.x.to_bits());
                out.push(p2.y.to_bits());
            }
            PathEl::CurveTo(p1, p2, p3) => {
                out.push(3);
                out.push(p1.x.to_bits());
                out.push(p1.y.to_bits());
                out.push(p2.x.to_bits());
                out.push(p2.y.to_bits());
                out.push(p3.x.to_bits());
                out.push(p3.y.to_bits());
            }
            PathEl::ClosePath => out.push(4),
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct StaticRunKey {
    pub start: usize,
    pub end: usize,
    pub region_bits: [u64; 4],
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuDrawItem {
    pub tex_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solid_rgba: Option<[f32; 4]>,
    pub src_rect: [f64; 4],
    pub matrix: [f64; 9],
    pub opacity: f32,
    pub nearest: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip_rect: Option<[f64; 4]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clip_inv_matrix: Option<[f64; 9]>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuUploadMeta {
    pub id: u64,
    pub width: u16,
    pub height: u16,
    pub transient: bool,
}

pub struct GpuFramePlan {
    pub width: u32,
    pub height: u32,
    pub draws: Vec<GpuDrawItem>,
    pub uploads: Vec<(GpuUploadMeta, Arc<Pixmap>)>,
    pub retain_ids: Vec<u64>,
}

pub(crate) struct CachedStaticRun {
    pub tex_id: u64,
    pub x0: u16,
    pub y0: u16,
    pub pixmap: Option<Arc<Pixmap>>,
    pub bytes: u64,
    pub last_used: u64,
}

pub(crate) struct CachedNodeLayer {
    pub tex_id: u64,
    pub local_rect: Rect,
    pub density: f64,
    pub pixmap: Arc<Pixmap>,
    pub bytes: u64,
    pub last_used: u64,
}

struct CachedEffect {
    pixmap: Arc<Pixmap>,
    bytes: u64,
    last_used: u64,
}

#[derive(Default)]
pub(crate) struct LayerCache {
    tick: u64,
    pub(crate) static_runs: HashMap<StaticRunKey, CachedStaticRun>,
    pub(crate) node_layers: HashMap<usize, CachedNodeLayer>,
    effects: HashMap<EffectCacheKey, CachedEffect>,
    total_bytes: u64,
}

impl LayerCache {
    pub(crate) fn clear(&mut self) {
        self.static_runs.clear();
        self.node_layers.clear();
        self.effects.clear();
        self.total_bytes = 0;
    }

    pub(crate) fn next_tick(&mut self) -> u64 {
        self.tick = self.tick.wrapping_add(1);
        self.tick
    }

    #[allow(dead_code)]
    pub(crate) fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    pub(crate) fn insert_static(&mut self, key: StaticRunKey, x0: u16, y0: u16, pixmap: Option<Arc<Pixmap>>, limit: u64) -> u64 {
        let tex_id = if pixmap.is_some() {
            NEXT_TILE_ID.fetch_add(1, Ordering::Relaxed)
        } else {
            0
        };
        if limit == 0 {
            return tex_id;
        }
        let bytes = pixmap
            .as_ref()
            .map_or(0, |p| p.width() as u64 * p.height() as u64 * 4);
        if bytes > limit {
            return tex_id;
        }
        let tick = self.next_tick();
        if let Some(old) = self.static_runs.insert(
            key,
            CachedStaticRun {
                tex_id,
                x0,
                y0,
                pixmap,
                bytes,
                last_used: tick,
            },
        ) {
            self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
        }
        self.total_bytes += bytes;
        self.evict_to(limit);
        tex_id
    }

    fn insert_node(&mut self, idx: usize, local_rect: Rect, density: f64, pixmap: Arc<Pixmap>, limit: u64) -> u64 {
        let tex_id = NEXT_TILE_ID.fetch_add(1, Ordering::Relaxed);
        if limit == 0 {
            return tex_id;
        }
        let bytes = pixmap.width() as u64 * pixmap.height() as u64 * 4;
        if bytes > limit {
            return tex_id;
        }
        let tick = self.next_tick();
        if let Some(old) = self.node_layers.insert(
            idx,
            CachedNodeLayer {
                tex_id,
                local_rect,
                density,
                pixmap,
                bytes,
                last_used: tick,
            },
        ) {
            self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
        }
        self.total_bytes += bytes;
        self.evict_to(limit);
        tex_id
    }

    pub(crate) fn live_texture_ids(&self) -> Vec<u64> {
        let mut ids = Vec::with_capacity(self.static_runs.len() + self.node_layers.len());
        for entry in self.static_runs.values() {
            if entry.tex_id != 0 {
                ids.push(entry.tex_id);
            }
        }
        for entry in self.node_layers.values() {
            if entry.tex_id != 0 {
                ids.push(entry.tex_id);
            }
        }
        ids
    }

    fn get_effect(&mut self, key: &EffectCacheKey) -> Option<Arc<Pixmap>> {
        let tick = self.next_tick();
        if let Some(entry) = self.effects.get_mut(key) {
            entry.last_used = tick;
            Some(entry.pixmap.clone())
        } else {
            None
        }
    }

    fn insert_effect(&mut self, key: EffectCacheKey, pixmap: Arc<Pixmap>, limit: u64) {
        if limit == 0 {
            return;
        }
        let bytes = pixmap.width() as u64 * pixmap.height() as u64 * 4;
        if bytes > limit / 2 {
            return;
        }
        let tick = self.next_tick();
        if let Some(old) = self.effects.insert(
            key,
            CachedEffect {
                pixmap,
                bytes,
                last_used: tick,
            },
        ) {
            self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
        }
        self.total_bytes += bytes;
        self.evict_to(limit);
    }

    pub(crate) fn evict_to(&mut self, limit: u64) {
        if limit == 0 {
            self.clear();
            return;
        }
        while self.total_bytes > limit {
            let oldest_static = self
                .static_runs
                .iter()
                .min_by_key(|(_, v)| v.last_used)
                .map(|(k, v)| (v.last_used, k.clone()));
            let oldest_node = self
                .node_layers
                .iter()
                .min_by_key(|(_, v)| v.last_used)
                .map(|(&k, v)| (v.last_used, k));
            let oldest_effect = self
                .effects
                .iter()
                .min_by_key(|(_, v)| v.last_used)
                .map(|(k, v)| (v.last_used, k.clone()));
            let ts = oldest_static.as_ref().map_or(u64::MAX, |(t, _)| *t);
            let tn = oldest_node.as_ref().map_or(u64::MAX, |(t, _)| *t);
            let te = oldest_effect.as_ref().map_or(u64::MAX, |(t, _)| *t);
            if ts == u64::MAX && tn == u64::MAX && te == u64::MAX {
                break;
            }
            if ts <= tn && ts <= te {
                if let Some((_, k)) = oldest_static {
                    if let Some(old) = self.static_runs.remove(&k) {
                        self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
                    }
                }
            } else if tn <= te {
                if let Some((_, k)) = oldest_node {
                    if let Some(old) = self.node_layers.remove(&k) {
                        self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
                    }
                }
            } else if let Some((_, k)) = oldest_effect {
                if let Some(old) = self.effects.remove(&k) {
                    self.total_bytes = self.total_bytes.saturating_sub(old.bytes);
                }
            }
        }
    }
}

fn local_padded_bounds(node: &DrawNode) -> Rect {
    let b = node.local_bounds();
    let mut result = b;
    for e in &node.effects {
        if let Some(r) = &e.reflection {
            let pad = 4.0 * e.blur;
            result = result.union(
                Rect::new(
                    b.x0,
                    b.y1 + r.distance,
                    b.x1,
                    b.y1 + r.distance + b.height() * r.length,
                )
                .inflate(pad, pad),
            );
            continue;
        }
        if let Some(radius) = e.soft_edge {
            let pad = 2.5 * radius;
            result = result.union(b.inflate(pad, pad));
            continue;
        }
        if !e.inner {
            let eb = e
                .source_path
                .as_ref()
                .map(|p| p.bounding_box())
                .unwrap_or(b);
            let pad = 4.0 * e.blur + e.spread.abs();
            result = result.union(eb.inflate(pad, pad) + kurbo::Vec2::new(e.offset[0], e.offset[1]));
        }
    }
    result
}

fn has_descendant_state(id: &str, states: &BTreeMap<String, NodeFrame>) -> bool {
    let prefix_len = id.len() + 1;
    states
        .keys()
        .any(|k| k.len() > prefix_len && k.starts_with(id) && k.as_bytes()[id.len()] == b'/')
}

fn is_worth_layer_caching(node: &DrawNode) -> bool {
    if !node.effects.is_empty() {
        return true;
    }
    match &node.kind {
        DrawKind::Group { children, .. } => children.len() >= 2 || children.iter().any(is_worth_layer_caching),
        DrawKind::Glyphs { outlines, .. } => outlines.len() >= 4,
        DrawKind::Path { path, .. } => path.elements().len() >= 32,
        DrawKind::Image { .. } => false,
    }
}

fn solid_rect_node(node: &DrawNode) -> Option<(Rect, [f32; 4])> {
    if !node.effects.is_empty() || node.opacity <= 0.0 || node.hint["effectsOnly"] == true {
        return None;
    }
    let DrawKind::Path {
        path,
        fill: Paint::Solid { rgba },
        stroke: None,
        ..
    } = &node.kind
    else {
        return None;
    };
    use kurbo::PathEl;
    let els = path.elements();
    if els.len() != 5 {
        return None;
    }
    let (PathEl::MoveTo(p0), PathEl::LineTo(p1), PathEl::LineTo(p2), PathEl::LineTo(p3), PathEl::ClosePath) =
        (els[0], els[1], els[2], els[3], els[4])
    else {
        return None;
    };
    let eps = 1e-6;
    let axis_aligned = ((p0.y - p1.y).abs() <= eps
        && (p1.x - p2.x).abs() <= eps
        && (p2.y - p3.y).abs() <= eps
        && (p3.x - p0.x).abs() <= eps)
        || ((p0.x - p1.x).abs() <= eps
            && (p1.y - p2.y).abs() <= eps
            && (p2.x - p3.x).abs() <= eps
            && (p3.y - p0.y).abs() <= eps);
    if !axis_aligned {
        return None;
    }
    let rect = path.bounding_box();
    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return None;
    }
    let a = (rgba[3] * node.opacity).clamp(0.0, 1.0) as f32;
    let r = (rgba[0].clamp(0.0, 1.0) as f32) * a;
    let g = (rgba[1].clamp(0.0, 1.0) as f32) * a;
    let b = (rgba[2].clamp(0.0, 1.0) as f32) * a;
    Some((rect, [r, g, b, a]))
}

pub(crate) fn decode_images(list: &DisplayList) -> Result<BTreeMap<String, RasterImage>> {
    list.resources
        .iter()
        .filter(|(_, r)| r.mime.starts_with("image/"))
        .map(|(id, r)| Ok((id.clone(), decode_image(r)?)))
        .collect()
}

pub(crate) struct VelloPainter<'a> {
    pub list: &'a DisplayList,
    pub images: &'a BTreeMap<String, RasterImage>,
    pub surface_cache: &'a mut BTreeMap<String, Vec<SurfaceTile>>,
    pub layer_cache: &'a mut LayerCache,
    pub surface_cache_limit: u64,
    pub device_clip: Rect,
}

impl<'a> VelloPainter<'a> {
    pub fn with_caches(
        list: &'a DisplayList,
        images: &'a BTreeMap<String, RasterImage>,
        surface_cache: &'a mut BTreeMap<String, Vec<SurfaceTile>>,
        layer_cache: &'a mut LayerCache,
        surface_cache_limit: u64,
    ) -> Self {
        Self {
            list,
            images,
            surface_cache,
            layer_cache,
            surface_cache_limit,
            device_clip: Rect::new(0.0, 0.0, 65535.0, 65535.0),
        }
    }

    pub fn draw(
        &mut self,
        ctx: &mut RenderContext,
        base_xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        self.device_clip = Rect::new(0.0, 0.0, ctx.width() as f64, ctx.height() as f64);
        for (i, node) in self.list.nodes.iter().enumerate() {
            self.node(ctx, node, &i.to_string(), base_xf, states)?;
        }
        Ok(())
    }

    /// Render top-level nodes using static-run caching and per-node animated layer caching.
    pub fn draw_cached(
        &mut self,
        ctx: &mut RenderContext,
        region_bits: [u64; 4],
        base_xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
        animated_top: &[bool],
    ) -> Result<()> {
        let w = ctx.width();
        let h = ctx.height();
        self.device_clip = Rect::new(0.0, 0.0, w as f64, h as f64);
        if self.surface_cache_limit == 0 {
            return self.draw(ctx, base_xf, states);
        }
        let n = self.list.nodes.len();
        let mut is_dynamic = vec![false; n];
        for i in 0..n {
            let id = i.to_string();
            if animated_top.get(i).copied().unwrap_or(false)
                || states.contains_key(&id)
                || has_descendant_state(&id, states)
            {
                is_dynamic[i] = true;
            }
        }

        let mut i = 0;
        while i < n {
            if !is_dynamic[i] {
                let start = i;
                while i < n && !is_dynamic[i] {
                    i += 1;
                }
                let end = i;
                let key = StaticRunKey {
                    start,
                    end,
                    region_bits,
                    width: w,
                    height: h,
                };
                let tick = self.layer_cache.next_tick();
                let hit = if let Some(entry) = self.layer_cache.static_runs.get_mut(&key) {
                    entry.last_used = tick;
                    Some((entry.x0, entry.y0, entry.pixmap.clone()))
                } else {
                    None
                };
                if let Some((x0, y0, pix_opt)) = hit {
                    if let Some(pix) = pix_opt {
                        let pw = pix.width() as f64;
                        let ph = pix.height() as f64;
                        draw_pixmap(
                            ctx,
                            pix,
                            Affine::IDENTITY,
                            Rect::new(x0 as f64, y0 as f64, x0 as f64 + pw, y0 as f64 + ph),
                            true,
                        );
                    }
                    continue;
                }
                // Build static run pixmap aligned to exact integer device pixels (100% bit-exact)
                let mut run_bb: Option<Rect> = None;
                let mut valid_bb = true;
                for node in &self.list.nodes[start..end] {
                    let b = node.bounds();
                    if !b.x0.is_finite() || !b.y0.is_finite() || !b.x1.is_finite() || !b.y1.is_finite() {
                        valid_bb = false;
                        break;
                    }
                    let db = base_xf.transform_rect_bbox(b);
                    run_bb = Some(match run_bb {
                        Some(acc) => acc.union(db),
                        None => db,
                    });
                }
                let clipped = if valid_bb {
                    run_bb
                        .unwrap_or(Rect::ZERO)
                        .inflate(2.0, 2.0)
                        .intersect(Rect::new(0.0, 0.0, w as f64, h as f64))
                } else {
                    Rect::new(0.0, 0.0, w as f64, h as f64)
                };
                if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
                    self.layer_cache
                        .insert_static(key, 0, 0, None, self.surface_cache_limit);
                    continue;
                }
                let x0 = clipped.x0.floor().max(0.0) as u16;
                let y0 = clipped.y0.floor().max(0.0) as u16;
                let x1 = clipped.x1.ceil().min(w as f64) as u16;
                let y1 = clipped.y1.ceil().min(h as f64) as u16;
                let tw = x1.saturating_sub(x0);
                let th = y1.saturating_sub(y0);
                if tw == 0 || th == 0 {
                    self.layer_cache
                        .insert_static(key, 0, 0, None, self.surface_cache_limit);
                    continue;
                }
                let mut run_ctx = RenderContext::new_with(tw, th, render_settings_for(tw, th));
                let local_base = Affine::translate((-(x0 as f64), -(y0 as f64))) * base_xf;
                let prev_clip = self.device_clip;
                self.device_clip = Rect::new(0.0, 0.0, tw as f64, th as f64);
                let empty_states = BTreeMap::new();
                for k in start..end {
                    self.node(&mut run_ctx, &self.list.nodes[k], &k.to_string(), local_base, &empty_states)?;
                }
                self.device_clip = prev_clip;
                run_ctx.flush();
                let mut run_pix = Pixmap::new(tw, th);
                let mut res = Resources::new();
                run_ctx.render(&mut run_pix, &mut res);
                let arc_pix = Arc::new(run_pix);
                draw_pixmap(
                    ctx,
                    arc_pix.clone(),
                    Affine::IDENTITY,
                    Rect::new(
                        x0 as f64,
                        y0 as f64,
                        (x0 + tw) as f64,
                        (y0 + th) as f64,
                    ),
                    true,
                );
                self.layer_cache
                    .insert_static(key, x0, y0, Some(arc_pix), self.surface_cache_limit);
            } else {
                let idx = i;
                i += 1;
                let node = &self.list.nodes[idx];
                self.draw_dynamic_top_node(ctx, idx, node, base_xf, states)?;
            }
        }
        Ok(())
    }

    fn ensure_node_layer_ex(
        &mut self,
        idx: usize,
        node: &DrawNode,
        id: &str,
        density: f64,
        headroom: f64,
        align_xf: Option<Affine>,
        force_cache: bool,
        max_dim: f64,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<Option<(u64, Rect, f64, Arc<Pixmap>)>> {
        if self.surface_cache_limit == 0 || !density.is_finite() || density <= 0.0 {
            return Ok(None);
        }
        if !force_cache && !is_worth_layer_caching(node) {
            return Ok(None);
        }
        let lb = local_padded_bounds(node);
        if !lb.x0.is_finite()
            || !lb.y0.is_finite()
            || !lb.x1.is_finite()
            || !lb.y1.is_finite()
            || lb.width() <= 0.0
            || lb.height() <= 0.0
        {
            return Ok(None);
        }
        let tick = self.layer_cache.next_tick();
        if let Some(entry) = self.layer_cache.node_layers.get_mut(&idx) {
            if entry.density >= density * 0.999 && entry.density <= density * 2.0 {
                entry.last_used = tick;
                return Ok(Some((
                    entry.tex_id,
                    entry.local_rect,
                    entry.density,
                    entry.pixmap.clone(),
                )));
            }
        }
        let build_density = (density * headroom).clamp(0.5, 16.0);
        // When `align_xf` is uniform scale + translation, snap the cache origin to the exact
        // integer device pixel grid so resting / integer-shifted nodes composite 100% bit-exact!
        let (local_rect, pw, ph, exact_local_xf) = if let Some(xf) = align_xf {
            let c = xf.as_coeffs();
            let uniform_translate = c[1].abs() <= 1e-12
                && c[2].abs() <= 1e-12
                && c[0] > 0.0
                && (c[0] - c[3]).abs() <= 1e-9
                && (headroom - 1.0).abs() <= 1e-9;
            if uniform_translate {
                let s = c[0];
                let tx = c[4];
                let ty = c[5];
                let dev_x0 = (s * lb.x0 + tx).floor() - 2.0;
                let dev_y0 = (s * lb.y0 + ty).floor() - 2.0;
                let dev_x1 = (s * lb.x1 + tx).ceil() + 2.0;
                let dev_y1 = (s * lb.y1 + ty).ceil() + 2.0;
                let pw_f = dev_x1 - dev_x0;
                let ph_f = dev_y1 - dev_y0;
                if pw_f < 1.0 || ph_f < 1.0 || pw_f > max_dim || ph_f > max_dim {
                    return Ok(None);
                }
                (
                    Rect::new(
                        (dev_x0 - tx) / s,
                        (dev_y0 - ty) / s,
                        (dev_x1 - tx) / s,
                        (dev_y1 - ty) / s,
                    ),
                    pw_f as u16,
                    ph_f as u16,
                    Some(Affine::translate((-dev_x0, -dev_y0)) * xf),
                )
            } else {
                let margin = 2.0 / build_density;
                let padded = lb.inflate(margin, margin);
                let pw_f = (padded.width() * build_density).ceil();
                let ph_f = (padded.height() * build_density).ceil();
                if pw_f < 1.0 || ph_f < 1.0 || pw_f > max_dim || ph_f > max_dim {
                    return Ok(None);
                }
                let pw = pw_f as u16;
                let ph = ph_f as u16;
                (
                    Rect::new(
                        padded.x0,
                        padded.y0,
                        padded.x0 + pw as f64 / build_density,
                        padded.y0 + ph as f64 / build_density,
                    ),
                    pw,
                    ph,
                    None,
                )
            }
        } else {
            let margin = 2.0 / build_density;
            let padded = lb.inflate(margin, margin);
            let pw_f = (padded.width() * build_density).ceil();
            let ph_f = (padded.height() * build_density).ceil();
            if pw_f < 1.0 || ph_f < 1.0 || pw_f > max_dim || ph_f > max_dim {
                return Ok(None);
            }
            let pw = pw_f as u16;
            let ph = ph_f as u16;
            (
                Rect::new(
                    padded.x0,
                    padded.y0,
                    padded.x0 + pw as f64 / build_density,
                    padded.y0 + ph as f64 / build_density,
                ),
                pw,
                ph,
                None,
            )
        };
        let bytes = pw as u64 * ph as u64 * 4;
        if bytes > self.surface_cache_limit / 2 {
            return Ok(None);
        }
        let mut local_ctx = RenderContext::new_with(pw, ph, RenderSettings::default());
        let local_xf = exact_local_xf.unwrap_or_else(|| {
            Affine::scale(build_density) * Affine::translate((-local_rect.x0, -local_rect.y0))
        });
        let prev_clip = self.device_clip;
        self.device_clip = Rect::new(0.0, 0.0, pw as f64, ph as f64);
        for e in node.effects.iter().filter(|e| !e.inner) {
            self.effect(&mut local_ctx, node, id, local_xf, states, e)?;
        }
        if node.hint["effectsOnly"] != true {
            self.content(&mut local_ctx, node, id, local_xf, states)?;
        }
        for e in node.effects.iter().filter(|e| e.inner) {
            self.effect(&mut local_ctx, node, id, local_xf, states, e)?;
        }
        self.device_clip = prev_clip;
        local_ctx.flush();
        let mut local_pix = Pixmap::new(pw, ph);
        let mut res = Resources::new();
        local_ctx.render(&mut local_pix, &mut res);
        let arc_pix = Arc::new(local_pix);
        let stored_density = if exact_local_xf.is_some() {
            density
        } else {
            build_density
        };
        let tex_id = self.layer_cache.insert_node(
            idx,
            local_rect,
            stored_density,
            arc_pix.clone(),
            self.surface_cache_limit,
        );
        Ok(Some((tex_id, local_rect, stored_density, arc_pix)))
    }

    fn ensure_node_layer(
        &mut self,
        idx: usize,
        node: &DrawNode,
        id: &str,
        density: f64,
        headroom: f64,
        align_xf: Option<Affine>,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<Option<(Rect, f64, Arc<Pixmap>)>> {
        Ok(self
            .ensure_node_layer_ex(idx, node, id, density, headroom, align_xf, false, 2048.0, states)?
            .map(|(_id, r, d, p)| (r, d, p)))
    }

    fn draw_dynamic_top_node(
        &mut self,
        ctx: &mut RenderContext,
        idx: usize,
        original: &DrawNode,
        parent_xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        let id = idx.to_string();
        let frame = states.get(&id);
        if frame.and_then(|s| s.content.as_ref()).is_some()
            || has_descendant_state(&id, states)
            || original.hint["effectsOnly"] == true
        {
            return self.node(ctx, original, &id, parent_xf, states);
        }
        let opacity = frame.map_or(original.opacity, |s| s.opacity);
        if opacity <= 0.0 {
            return Ok(());
        }

        // Projective 3D animated node: reuse cached local pixmap when available!
        if let Some(f) = frame {
            if !is_affine_3x3(f.matrix) {
                let h = mul_3x3(affine_to_3x3(parent_xf), f.matrix);
                let lb = local_padded_bounds(original).inflate(1.0, 1.0);
                if lb.width() <= 0.0 || lb.height() <= 0.0 {
                    return Ok(());
                }
                let Some(dev_bounds) = project_rect(h, lb) else {
                    return Ok(());
                };
                let clipped = dev_bounds.intersect(Rect::new(
                    0.0,
                    0.0,
                    ctx.width() as f64,
                    ctx.height() as f64,
                ));
                if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
                    return Ok(());
                }
                let density = (dev_bounds.width() / lb.width())
                    .max(dev_bounds.height() / lb.height())
                    .max(crate::portable_svg::max_scale(parent_xf))
                    .clamp(0.5, 16.0);
                // Add 20% headroom ONLY on cache miss so perspective foreshortening during
                // 3D rotations doesn't trigger per-frame cache rebuilds.
                if let Some((local_rect, _d, local_pix)) =
                    self.ensure_node_layer(idx, original, &id, density, 1.2, None, states)?
                {
                    let dst_x0 = clipped.x0.floor() as i32;
                    let dst_y0 = clipped.y0.floor() as i32;
                    let dst_x1 = clipped.x1.ceil() as i32;
                    let dst_y1 = clipped.y1.ceil() as i32;
                    let dst_w = (dst_x1 - dst_x0).clamp(1, u16::MAX as i32) as u16;
                    let dst_h = (dst_y1 - dst_y0).clamp(1, u16::MAX as i32) as u16;
                    let Some(warped) = warp_projective_pixmap(
                        &local_pix,
                        local_rect,
                        h,
                        dst_x0,
                        dst_y0,
                        dst_w,
                        dst_h,
                    ) else {
                        return Ok(());
                    };
                    let needs_opacity = opacity < 0.9999;
                    if needs_opacity {
                        ctx.push_opacity_layer(opacity.clamp(0.0, 1.0) as f32);
                    }
                    draw_pixmap(
                        ctx,
                        Arc::new(warped),
                        Affine::IDENTITY,
                        Rect::new(
                            dst_x0 as f64,
                            dst_y0 as f64,
                            dst_x0 as f64 + dst_w as f64,
                            dst_y0 as f64 + dst_h as f64,
                        ),
                        true,
                    );
                    if needs_opacity {
                        ctx.pop_layer();
                    }
                    return Ok(());
                }
                return self.draw_projective_node(
                    ctx, original, &id, parent_xf, f.matrix, opacity, states,
                );
            }
        }

        let local_xf = if let Some(f) = frame {
            let m = f.matrix;
            Affine::new([m[0], m[3], m[1], m[4], m[2], m[5]])
        } else {
            original.transform
        };
        let xf = parent_xf * local_xf;
        let reveal = frame.and_then(|f| f.reveal.as_ref());
        let content_xf = if let Some(rev) = reveal {
            xf * Affine::new(rev.transform)
        } else {
            xf
        };
        let density = crate::portable_svg::max_scale(content_xf);
        let c = content_xf.as_coeffs();
        let uniform_translate = c[1].abs() <= 1e-12
            && c[2].abs() <= 1e-12
            && c[0] > 0.0
            && (c[0] - c[3]).abs() <= 1e-9;
        // If the node has no heavy effects and is at exact unmodified rest with rotation/skew,
        // draw directly to preserve bit-exact edge coverage with static renders.
        let at_static_rest = original.effects.is_empty()
            && reveal.is_none()
            && (opacity - original.opacity).abs() <= 1e-9
            && local_xf.as_coeffs() == original.transform.as_coeffs();
        if !at_static_rest {
            if let Some((local_rect, cached_density, pix)) =
                self.ensure_node_layer(idx, original, &id, density, 1.0, Some(content_xf), states)?
            {
                let needs_opacity = opacity < 0.9999;
                if needs_opacity {
                    ctx.push_opacity_layer(opacity.clamp(0.0, 1.0) as f32);
                }
                if let Some(rev) = reveal {
                    let clip_rect = Rect::new(rev.clip[0], rev.clip[1], rev.clip[2], rev.clip[3]);
                    ctx.set_transform(xf);
                    ctx.set_fill_rule(Fill::NonZero);
                    ctx.push_clip_layer(&clip_rect.to_path(0.1));
                }
                let origin = content_xf * Point::new(local_rect.x0, local_rect.y0);
                let exact_aligned = uniform_translate
                    && (c[0] - cached_density).abs() <= 1e-6
                    && (origin.x - origin.x.round()).abs() <= 1e-4
                    && (origin.y - origin.y.round()).abs() <= 1e-4;
                draw_pixmap(ctx, pix, content_xf, local_rect, exact_aligned);
                if reveal.is_some() {
                    ctx.pop_layer();
                }
                if needs_opacity {
                    ctx.pop_layer();
                }
                return Ok(());
            }
        }
        self.node(ctx, original, &id, parent_xf, states)
    }

    /// Plan a GPU-composited frame using cached `vello_cpu` layer textures + hardware
    /// 3×3 projective WebGL2 quads. Zero CPU projective warps, zero full-screen readback!
    pub fn compose_gpu_frame(
        &mut self,
        w: u16,
        h: u16,
        region_bits: [u64; 4],
        base_xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
        animated_top: &[bool],
        gpu_uploaded: &mut std::collections::HashSet<u64>,
    ) -> Result<GpuFramePlan> {
        self.device_clip = Rect::new(0.0, 0.0, w as f64, h as f64);
        let n = self.list.nodes.len();
        let mut is_dynamic = vec![false; n];
        for i in 0..n {
            let id = i.to_string();
            if animated_top.get(i).copied().unwrap_or(false)
                || states.contains_key(&id)
                || has_descendant_state(&id, states)
            {
                is_dynamic[i] = true;
            }
        }

        let mut draws = Vec::with_capacity(n);
        let mut uploads: Vec<(GpuUploadMeta, Arc<Pixmap>)> = Vec::new();
        let identity3 = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

        let mut i = 0;
        while i < n {
            if !is_dynamic[i] {
                let start = i;
                while i < n && !is_dynamic[i] {
                    i += 1;
                }
                let end = i;

                // Fast path: single solid-color axis-aligned rect (e.g., 4K page background) -> 0 VRAM!
                if end - start == 1 {
                    let node = &self.list.nodes[start];
                    if let Some((rect, solid_rgba)) = solid_rect_node(node) {
                        draws.push(GpuDrawItem {
                            tex_id: 0,
                            solid_rgba: Some(solid_rgba),
                            src_rect: [rect.x0, rect.y0, rect.x1, rect.y1],
                            matrix: affine_to_3x3(base_xf * node.transform),
                            opacity: 1.0,
                            nearest: true,
                            clip_rect: None,
                            clip_inv_matrix: None,
                        });
                        continue;
                    }
                }

                let key = StaticRunKey {
                    start,
                    end,
                    region_bits,
                    width: w,
                    height: h,
                };
                let tick = self.layer_cache.next_tick();
                let hit = if let Some(entry) = self.layer_cache.static_runs.get_mut(&key) {
                    entry.last_used = tick;
                    Some((entry.tex_id, entry.x0, entry.y0, entry.pixmap.clone()))
                } else {
                    None
                };
                if let Some((tex_id, x0, y0, pix_opt)) = hit {
                    if let Some(pix) = pix_opt {
                        if gpu_uploaded.insert(tex_id) {
                            uploads.push((
                                GpuUploadMeta {
                                    id: tex_id,
                                    width: pix.width(),
                                    height: pix.height(),
                                    transient: false,
                                },
                                pix.clone(),
                            ));
                        }
                        draws.push(GpuDrawItem {
                            tex_id,
                            solid_rgba: None,
                            src_rect: [
                                x0 as f64,
                                y0 as f64,
                                x0 as f64 + pix.width() as f64,
                                y0 as f64 + pix.height() as f64,
                            ],
                            matrix: identity3,
                            opacity: 1.0,
                            nearest: true,
                            clip_rect: None,
                            clip_inv_matrix: None,
                        });
                    }
                    continue;
                }

                // Build static run texture tightly cropped to clipped device bounds
                let mut run_bb: Option<Rect> = None;
                let mut valid_bb = true;
                for node in &self.list.nodes[start..end] {
                    let b = node.bounds();
                    if !b.x0.is_finite()
                        || !b.y0.is_finite()
                        || !b.x1.is_finite()
                        || !b.y1.is_finite()
                    {
                        valid_bb = false;
                        break;
                    }
                    let db = base_xf.transform_rect_bbox(b);
                    run_bb = Some(match run_bb {
                        Some(acc) => acc.union(db),
                        None => db,
                    });
                }
                let clipped = if valid_bb {
                    run_bb
                        .unwrap_or(Rect::ZERO)
                        .inflate(2.0, 2.0)
                        .intersect(Rect::new(0.0, 0.0, w as f64, h as f64))
                } else {
                    Rect::new(0.0, 0.0, w as f64, h as f64)
                };
                if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
                    self.layer_cache
                        .insert_static(key, 0, 0, None, self.surface_cache_limit);
                    continue;
                }
                let x0 = clipped.x0.floor().max(0.0) as u16;
                let y0 = clipped.y0.floor().max(0.0) as u16;
                let x1 = clipped.x1.ceil().min(w as f64) as u16;
                let y1 = clipped.y1.ceil().min(h as f64) as u16;
                let tw = x1.saturating_sub(x0);
                let th = y1.saturating_sub(y0);
                if tw == 0 || th == 0 {
                    self.layer_cache
                        .insert_static(key, 0, 0, None, self.surface_cache_limit);
                    continue;
                }
                let mut run_ctx = RenderContext::new_with(tw, th, render_settings_for(tw, th));
                let local_base = Affine::translate((-(x0 as f64), -(y0 as f64))) * base_xf;
                let prev_clip = self.device_clip;
                self.device_clip = Rect::new(0.0, 0.0, tw as f64, th as f64);
                let empty_states = BTreeMap::new();
                for k in start..end {
                    self.node(
                        &mut run_ctx,
                        &self.list.nodes[k],
                        &k.to_string(),
                        local_base,
                        &empty_states,
                    )?;
                }
                self.device_clip = prev_clip;
                run_ctx.flush();
                let mut run_pix = Pixmap::new(tw, th);
                let mut res = Resources::new();
                run_ctx.render(&mut run_pix, &mut res);
                let arc_pix = Arc::new(run_pix);
                let tex_id = self.layer_cache.insert_static(
                    key,
                    x0,
                    y0,
                    Some(arc_pix.clone()),
                    self.surface_cache_limit,
                );
                let is_retained = self
                    .layer_cache
                    .static_runs
                    .values()
                    .any(|e| e.tex_id == tex_id);
                if is_retained {
                    gpu_uploaded.insert(tex_id);
                }
                uploads.push((
                    GpuUploadMeta {
                        id: tex_id,
                        width: tw,
                        height: th,
                        transient: !is_retained,
                    },
                    arc_pix,
                ));
                draws.push(GpuDrawItem {
                    tex_id,
                    solid_rgba: None,
                    src_rect: [
                        x0 as f64,
                        y0 as f64,
                        (x0 + tw) as f64,
                        (y0 + th) as f64,
                    ],
                    matrix: identity3,
                    opacity: 1.0,
                    nearest: true,
                    clip_rect: None,
                    clip_inv_matrix: None,
                });
            } else {
                let idx = i;
                i += 1;
                let original = &self.list.nodes[idx];
                let id = idx.to_string();
                let frame = states.get(&id);
                let opacity = frame.map_or(original.opacity, |s| s.opacity);
                if opacity <= 0.0 {
                    continue;
                }

                let can_cache_node = frame.and_then(|s| s.content.as_ref()).is_none()
                    && !has_descendant_state(&id, states)
                    && original.hint["effectsOnly"] != true;

                if can_cache_node {
                    // Case 1: 3D projective matrix -> hardware GPU perspective quad!
                    if let Some(f) = frame {
                        if !is_affine_3x3(f.matrix) {
                            let h_mat = mul_3x3(affine_to_3x3(base_xf), f.matrix);
                            let lb = local_padded_bounds(original).inflate(1.0, 1.0);
                            if lb.width() <= 0.0 || lb.height() <= 0.0 {
                                continue;
                            }
                            let Some(dev_bounds) = project_rect(h_mat, lb) else {
                                continue;
                            };
                            let clipped = dev_bounds.intersect(Rect::new(
                                0.0,
                                0.0,
                                w as f64,
                                h as f64,
                            ));
                            if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
                                continue;
                            }
                            let density = (dev_bounds.width() / lb.width())
                                .max(dev_bounds.height() / lb.height())
                                .max(crate::portable_svg::max_scale(base_xf))
                                .clamp(0.5, 16.0);
                            if let Some((tex_id, local_rect, _d, pix)) = self.ensure_node_layer_ex(
                                idx, original, &id, density, 1.2, None, true, 4096.0, states,
                            )? {
                                if gpu_uploaded.insert(tex_id) {
                                    uploads.push((
                                        GpuUploadMeta {
                                            id: tex_id,
                                            width: pix.width(),
                                            height: pix.height(),
                                            transient: false,
                                        },
                                        pix,
                                    ));
                                }
                                draws.push(GpuDrawItem {
                                    tex_id,
                                    solid_rgba: None,
                                    src_rect: [
                                        local_rect.x0,
                                        local_rect.y0,
                                        local_rect.x1,
                                        local_rect.y1,
                                    ],
                                    matrix: h_mat,
                                    opacity: opacity.clamp(0.0, 1.0) as f32,
                                    nearest: false,
                                    clip_rect: None,
                                    clip_inv_matrix: None,
                                });
                                continue;
                            }
                        }
                    }

                    // Case 2: 2D affine (including reveal clip + opacity) -> cached GPU quad!
                    let local_xf = if let Some(f) = frame {
                        let m = f.matrix;
                        Affine::new([m[0], m[3], m[1], m[4], m[2], m[5]])
                    } else {
                        original.transform
                    };
                    let xf = base_xf * local_xf;
                    let reveal = frame.and_then(|f| f.reveal.as_ref());
                    let content_xf = if let Some(rev) = reveal {
                        xf * Affine::new(rev.transform)
                    } else {
                        xf
                    };
                    let density = crate::portable_svg::max_scale(content_xf);
                    if let Some((tex_id, local_rect, cached_density, pix)) = self
                        .ensure_node_layer_ex(
                            idx,
                            original,
                            &id,
                            density,
                            1.0,
                            Some(content_xf),
                            true,
                            4096.0,
                            states,
                        )?
                    {
                        if gpu_uploaded.insert(tex_id) {
                            uploads.push((
                                GpuUploadMeta {
                                    id: tex_id,
                                    width: pix.width(),
                                    height: pix.height(),
                                    transient: false,
                                },
                                pix,
                            ));
                        }
                        let c = content_xf.as_coeffs();
                        let uniform_translate = c[1].abs() <= 1e-12
                            && c[2].abs() <= 1e-12
                            && c[0] > 0.0
                            && (c[0] - c[3]).abs() <= 1e-9;
                        let origin = content_xf * Point::new(local_rect.x0, local_rect.y0);
                        let exact_aligned = uniform_translate
                            && (c[0] - cached_density).abs() <= 1e-6
                            && (origin.x - origin.x.round()).abs() <= 1e-4
                            && (origin.y - origin.y.round()).abs() <= 1e-4;
                        let (clip_rect, clip_inv_matrix) = if let Some(rev) = reveal {
                            (Some(rev.clip), invert_3x3(affine_to_3x3(xf)))
                        } else {
                            (None, None)
                        };
                        draws.push(GpuDrawItem {
                            tex_id,
                            solid_rgba: None,
                            src_rect: [
                                local_rect.x0,
                                local_rect.y0,
                                local_rect.x1,
                                local_rect.y1,
                            ],
                            matrix: affine_to_3x3(content_xf),
                            opacity: opacity.clamp(0.0, 1.0) as f32,
                            nearest: exact_aligned,
                            clip_rect,
                            clip_inv_matrix,
                        });
                        continue;
                    }
                }

                // Case 3: Transient node (mutated content like `-laymesh-draw`, animated descendants, or huge layer)
                let active_node = frame.and_then(|s| s.content.as_ref()).unwrap_or(original);
                let node_bb = {
                    let lb = local_padded_bounds(active_node);
                    if lb.x0.is_finite()
                        && lb.y0.is_finite()
                        && lb.x1.is_finite()
                        && lb.y1.is_finite()
                        && lb.width() >= 0.0
                        && lb.height() >= 0.0
                    {
                        if let Some(f) = frame {
                            if is_affine_3x3(f.matrix) {
                                let m = f.matrix;
                                let local_xf = Affine::new([m[0], m[3], m[1], m[4], m[2], m[5]]);
                                Some((base_xf * local_xf).transform_rect_bbox(lb))
                            } else {
                                project_rect(mul_3x3(affine_to_3x3(base_xf), f.matrix), lb)
                            }
                        } else {
                            Some((base_xf * active_node.transform).transform_rect_bbox(lb))
                        }
                    } else {
                        None
                    }
                };
                let clipped = node_bb
                    .unwrap_or_else(|| Rect::new(0.0, 0.0, w as f64, h as f64))
                    .inflate(4.0, 4.0)
                    .intersect(Rect::new(0.0, 0.0, w as f64, h as f64));
                if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
                    continue;
                }
                let x0 = clipped.x0.floor().max(0.0) as u16;
                let y0 = clipped.y0.floor().max(0.0) as u16;
                let x1 = clipped.x1.ceil().min(w as f64) as u16;
                let y1 = clipped.y1.ceil().min(h as f64) as u16;
                let tw = x1.saturating_sub(x0);
                let th = y1.saturating_sub(y0);
                if tw == 0 || th == 0 {
                    continue;
                }
                let mut t_ctx = RenderContext::new_with(tw, th, RenderSettings::default());
                let local_base = Affine::translate((-(x0 as f64), -(y0 as f64))) * base_xf;
                let prev_clip = self.device_clip;
                self.device_clip = Rect::new(0.0, 0.0, tw as f64, th as f64);
                self.node(&mut t_ctx, original, &id, local_base, states)?;
                self.device_clip = prev_clip;
                t_ctx.flush();
                let mut t_pix = Pixmap::new(tw, th);
                let mut res = Resources::new();
                t_ctx.render(&mut t_pix, &mut res);
                let tex_id = NEXT_TILE_ID.fetch_add(1, Ordering::Relaxed);
                uploads.push((
                    GpuUploadMeta {
                        id: tex_id,
                        width: tw,
                        height: th,
                        transient: true,
                    },
                    Arc::new(t_pix),
                ));
                draws.push(GpuDrawItem {
                    tex_id,
                    solid_rgba: None,
                    src_rect: [
                        x0 as f64,
                        y0 as f64,
                        (x0 + tw) as f64,
                        (y0 + th) as f64,
                    ],
                    matrix: identity3,
                    opacity: 1.0,
                    nearest: true,
                    clip_rect: None,
                    clip_inv_matrix: None,
                });
            }
        }

        let retain_ids = self.layer_cache.live_texture_ids();
        let live_set: std::collections::HashSet<u64> = retain_ids.iter().copied().collect();
        gpu_uploaded.retain(|id| live_set.contains(id));

        Ok(GpuFramePlan {
            width: w as u32,
            height: h as u32,
            draws,
            uploads,
            retain_ids,
        })
    }

    pub fn node(
        &mut self,
        ctx: &mut RenderContext,
        original: &DrawNode,
        id: &str,
        parent_xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        let frame = states.get(id);
        let node = frame.and_then(|s| s.content.as_ref()).unwrap_or(original);
        let opacity = frame.map_or(node.opacity, |s| s.opacity);
        if opacity <= 0.0 {
            return Ok(());
        }

        // Handle 3x3 projective animation transforms (e.g. CSS 3D rotateX/rotateY).
        if let Some(f) = frame {
            if !is_affine_3x3(f.matrix) {
                return self.draw_projective_node(ctx, node, id, parent_xf, f.matrix, opacity, states);
            }
        }

        let local_xf = if let Some(f) = frame {
            let m = f.matrix;
            Affine::new([m[0], m[3], m[1], m[4], m[2], m[5]])
        } else {
            node.transform
        };
        let xf = parent_xf * local_xf;

        let needs_opacity = opacity < 0.9999;
        if needs_opacity {
            ctx.push_opacity_layer(opacity.clamp(0.0, 1.0) as f32);
        }

        let reveal = frame.and_then(|f| f.reveal.as_ref());
        let content_xf = if let Some(rev) = reveal {
            let clip_rect = Rect::new(rev.clip[0], rev.clip[1], rev.clip[2], rev.clip[3]);
            ctx.set_transform(xf);
            ctx.set_fill_rule(Fill::NonZero);
            ctx.push_clip_layer(&clip_rect.to_path(0.1));
            xf * Affine::new(rev.transform)
        } else {
            xf
        };

        for e in node.effects.iter().filter(|e| !e.inner) {
            self.effect(ctx, node, id, content_xf, states, e)?;
        }
        if node.hint["effectsOnly"] != true {
            self.content(ctx, node, id, content_xf, states)?;
        }
        for e in node.effects.iter().filter(|e| e.inner) {
            self.effect(ctx, node, id, content_xf, states, e)?;
        }

        if reveal.is_some() {
            ctx.pop_layer();
        }
        if needs_opacity {
            ctx.pop_layer();
        }
        Ok(())
    }

    fn draw_projective_node(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        parent_xf: Affine,
        matrix: [f64; 9],
        opacity: f64,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        let h = mul_3x3(affine_to_3x3(parent_xf), matrix);
        let mut lb = node.local_bounds();
        let pad = node
            .effects
            .iter()
            .map(|e| {
                (4.0 * e.blur + e.spread.abs() + e.offset[0].abs().max(e.offset[1].abs()))
                    .max(2.5 * e.soft_edge.unwrap_or(0.0))
            })
            .fold(0.0f64, f64::max);
        lb = lb.inflate(pad + 1.0, pad + 1.0);
        if lb.width() <= 0.0 || lb.height() <= 0.0 {
            return Ok(());
        }
        let Some(dev_bounds) = project_rect(h, lb) else {
            return Ok(());
        };
        let clipped = dev_bounds.intersect(Rect::new(
            0.0,
            0.0,
            ctx.width() as f64,
            ctx.height() as f64,
        ));
        if clipped.width() <= 0.0 || clipped.height() <= 0.0 {
            return Ok(());
        }
        let dst_x0 = clipped.x0.floor() as i32;
        let dst_y0 = clipped.y0.floor() as i32;
        let dst_x1 = clipped.x1.ceil() as i32;
        let dst_y1 = clipped.y1.ceil() as i32;
        let dst_w = (dst_x1 - dst_x0).clamp(1, u16::MAX as i32) as u16;
        let dst_h = (dst_y1 - dst_y0).clamp(1, u16::MAX as i32) as u16;

        let density = (dev_bounds.width() / lb.width())
            .max(dev_bounds.height() / lb.height())
            .clamp(0.5, 16.0);
        let sw = (lb.width() * density).ceil().clamp(1.0, 4096.0) as u16;
        let sh = (lb.height() * density).ceil().clamp(1.0, 4096.0) as u16;
        let sx = sw as f64 / lb.width();
        let sy = sh as f64 / lb.height();

        let mut local_ctx = RenderContext::new_with(sw, sh, RenderSettings::default());
        let local_xf = Affine::scale_non_uniform(sx, sy) * Affine::translate((-lb.x0, -lb.y0));
        for e in node.effects.iter().filter(|e| !e.inner) {
            self.effect(&mut local_ctx, node, id, local_xf, states, e)?;
        }
        if node.hint["effectsOnly"] != true {
            self.content(&mut local_ctx, node, id, local_xf, states)?;
        }
        for e in node.effects.iter().filter(|e| e.inner) {
            self.effect(&mut local_ctx, node, id, local_xf, states, e)?;
        }
        local_ctx.flush();
        let mut local_pix = Pixmap::new(sw, sh);
        let mut res = Resources::new();
        local_ctx.render(&mut local_pix, &mut res);

        let Some(warped) = warp_projective_pixmap(&local_pix, lb, h, dst_x0, dst_y0, dst_w, dst_h)
        else {
            return Ok(());
        };
        let needs_opacity = opacity < 0.9999;
        if needs_opacity {
            ctx.push_opacity_layer(opacity.clamp(0.0, 1.0) as f32);
        }
        draw_pixmap(
            ctx,
            Arc::new(warped),
            Affine::IDENTITY,
            Rect::new(
                dst_x0 as f64,
                dst_y0 as f64,
                dst_x0 as f64 + dst_w as f64,
                dst_y0 as f64 + dst_h as f64,
            ),
            false,
        );
        if needs_opacity {
            ctx.pop_layer();
        }
        Ok(())
    }

    pub(crate) fn effect(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
        e: &Effect,
    ) -> Result<()> {
        if e.soft_edge.is_some() {
            return Ok(());
        }
        if let Some(r) = &e.reflection {
            return self.reflection(ctx, node, id, xf, states, e, r);
        }
        let scale = crate::portable_svg::max_scale(xf);
        if !scale.is_finite() || scale <= 0.0 {
            return Ok(());
        }
        let bounds = e
            .source_path
            .as_ref()
            .map(|p| p.bounding_box())
            .unwrap_or_else(|| node.local_bounds());
        if bounds.width() <= 0.0 && bounds.height() <= 0.0 {
            return Ok(());
        }
        let pad = 4.0 * e.blur + e.spread.abs() + e.offset[0].abs().max(e.offset[1].abs()) + 2.0 / scale;
        let work = bounds.inflate(pad, pad);
        let w_px = (work.width() * scale).ceil().max(1.0);
        let h_px = (work.height() * scale).ceil().max(1.0);
        // Clamp excessive temporary buffer dimensions cleanly.
        let max_dim = 4096.0;
        let eff_scale = if w_px > max_dim || h_px > max_dim {
            scale * (max_dim / w_px.max(h_px))
        } else {
            scale
        };
        let pw = (work.width() * eff_scale).ceil().clamp(1.0, 4096.0) as u16;
        let ph = (work.height() * eff_scale).ceil().clamp(1.0, 4096.0) as u16;

        // Deduplicate geometry-only shadows/glows across identical cards/elements
        let effect_key = if self.surface_cache_limit > 0 {
            e.source_path.as_ref().map(|source| EffectCacheKey {
                path_bits: bezpath_bits(source),
                work_bits: [
                    work.x0.to_bits(),
                    work.y0.to_bits(),
                    work.x1.to_bits(),
                    work.y1.to_bits(),
                ],
                pw,
                ph,
                blur_bits: e.blur.to_bits(),
                spread_bits: e.spread.to_bits(),
                offset_bits: [e.offset[0].to_bits(), e.offset[1].to_bits()],
                rgba_bits: [
                    e.rgba[0].to_bits(),
                    e.rgba[1].to_bits(),
                    e.rgba[2].to_bits(),
                    e.rgba[3].to_bits(),
                ],
                inner: e.inner,
                knockout: e.knockout,
            })
        } else {
            None
        };
        if let Some(key) = &effect_key {
            if let Some(cached) = self.layer_cache.get_effect(key) {
                draw_pixmap(ctx, cached, xf, work, false);
                return Ok(());
            }
        }

        let sx = pw as f64 / work.width();
        let sy = ph as f64 / work.height();
        let local_xf = Affine::scale_non_uniform(sx, sy) * Affine::translate((-work.x0, -work.y0));

        // 1. Render source shape/content alpha into local_pix
        let mut src_ctx = RenderContext::new_with(pw, ph, RenderSettings::default());
        if let Some(source) = &e.source_path {
            src_ctx.set_transform(local_xf);
            src_ctx.reset_paint_transform();
            src_ctx.set_fill_rule(Fill::NonZero);
            src_ctx.set_paint(AlphaColor::<Srgb>::WHITE);
            src_ctx.fill_path(source);
        } else {
            self.content(&mut src_ctx, node, id, local_xf, states)?;
        }
        src_ctx.flush();
        let mut src_pix = Pixmap::new(pw, ph);
        let mut res = Resources::new();
        src_ctx.render(&mut src_pix, &mut res);

        let src_alpha = extract_alpha(&src_pix);
        let w = pw as usize;
        let h = ph as usize;

        // 2. Apply spread (dilate / erode)
        let mut alpha = if e.spread.abs() > 1e-6 {
            let dilate = (e.spread > 0.0) != e.inner;
            morphology_alpha(&src_alpha, w, h, e.spread.abs() * eff_scale, dilate)
        } else {
            src_alpha.clone()
        };

        // 3. Apply offset (in local_pix pixels)
        let dx_px = e.offset[0] * sx;
        let dy_px = e.offset[1] * sy;
        if dx_px.abs() > 1e-4 || dy_px.abs() > 1e-4 {
            alpha = shift_alpha(&alpha, w, h, dx_px, dy_px);
        }

        // 4. Apply Gaussian blur
        if e.blur > 1e-6 {
            alpha = gaussian_blur_alpha(&alpha, w, h, e.blur * eff_scale);
        }

        // 5. Combine inner shadow / knockout
        if e.inner {
            // Inner shadow: source * (1 - blurred_shifted_spread_source)
            for (dst, &s) in alpha.iter_mut().zip(&src_alpha) {
                let inv = 255u16 - (*dst as u16);
                *dst = ((s as u16 * inv + 127) / 255) as u8;
            }
        } else if e.knockout && e.source_path.is_some() {
            // Cut out interior of source_path from outer shadow
            for (dst, &s) in alpha.iter_mut().zip(&src_alpha) {
                let keep = 255u16 - (s as u16);
                *dst = ((*dst as u16 * keep + 127) / 255) as u8;
            }
        }

        let shadow_pix = Arc::new(tint_alpha_to_pixmap(&alpha, pw, ph, e.rgba));
        if let Some(key) = effect_key {
            self.layer_cache
                .insert_effect(key, shadow_pix.clone(), self.surface_cache_limit);
        }
        draw_pixmap(ctx, shadow_pix, xf, work, false);
        Ok(())
    }

    fn reflection(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
        e: &Effect,
        r: &Reflection,
    ) -> Result<()> {
        let b = node.local_bounds();
        let height = b.height() * r.length;
        if b.width() <= 0.0 || height <= 0.0 || r.opacity <= 0.0 {
            return Ok(());
        }
        let scale = crate::portable_svg::max_scale(xf);
        if !scale.is_finite() || scale <= 0.0 {
            return Ok(());
        }
        let pad = 4.0 * e.blur + 2.0 / scale;
        let y0 = b.y1 + r.distance;
        let dst_rect = Rect::new(b.x0, y0, b.x1, y0 + height).inflate(pad, pad);
        let eff_scale = {
            let max_dim = 4096.0;
            let raw = (dst_rect.width() * scale).max(dst_rect.height() * scale);
            if raw > max_dim {
                scale * (max_dim / raw)
            } else {
                scale
            }
        };
        let pw = (dst_rect.width() * eff_scale).ceil().clamp(1.0, 4096.0) as u16;
        let ph = (dst_rect.height() * eff_scale).ceil().clamp(1.0, 4096.0) as u16;
        let sx = pw as f64 / dst_rect.width();
        let sy = ph as f64 / dst_rect.height();

        let mut local_ctx = RenderContext::new_with(pw, ph, RenderSettings::default());
        let to_pix =
            Affine::scale_non_uniform(sx, sy) * Affine::translate((-dst_rect.x0, -dst_rect.y0));
        let clip_rect = Rect::new(b.x0, y0, b.x1, y0 + height);
        local_ctx.set_transform(to_pix);
        local_ctx.push_clip_layer(&clip_rect.to_path(0.1));
        let flip = to_pix * Affine::translate((0.0, y0 + b.y1)) * Affine::scale_non_uniform(1.0, -1.0);
        self.content(&mut local_ctx, node, id, flip, states)?;
        local_ctx.pop_layer();
        local_ctx.flush();

        let mut pix = Pixmap::new(pw, ph);
        let mut res = Resources::new();
        local_ctx.render(&mut pix, &mut res);

        // Apply vertical opacity fade mask inside [y0 .. y0 + height]
        let w = pw as usize;
        let h = ph as usize;
        let mut fade_alpha = vec![0u8; w * h];
        for py in 0..h {
            let ly = dst_rect.y0 + (py as f64 + 0.5) / sy;
            let t = ((ly - y0) / height).clamp(0.0, 1.0);
            let a = (r.opacity * (1.0 - r.fade * t)).clamp(0.0, 1.0);
            let a_u8 = (a * 255.0).round() as u8;
            let row = &mut fade_alpha[py * w..(py + 1) * w];
            row.fill(a_u8);
        }
        apply_alpha_mask_in_place(&mut pix, &fade_alpha);

        if e.blur > 1e-6 {
            gaussian_blur_pixmap(&mut pix, e.blur * eff_scale);
        }
        draw_pixmap(ctx, Arc::new(pix), xf, dst_rect, false);
        Ok(())
    }

    pub fn content(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        let radius = node
            .effects
            .iter()
            .filter_map(|e| e.soft_edge)
            .fold(0.0, f64::max);
        if radius <= 0.0 {
            return self.subject(ctx, node, id, xf, states);
        }
        let scale = crate::portable_svg::max_scale(xf);
        if !scale.is_finite() || scale <= 0.0 {
            return Ok(());
        }
        let b = node.local_bounds();
        if b.width() <= 0.0 || b.height() <= 0.0 {
            return Ok(());
        }
        let pad = radius * 2.5 + 2.0 / scale;
        let work = b.inflate(pad, pad);
        let eff_scale = {
            let max_dim = 4096.0;
            let raw = (work.width() * scale).max(work.height() * scale);
            if raw > max_dim {
                scale * (max_dim / raw)
            } else {
                scale
            }
        };
        let pw = (work.width() * eff_scale).ceil().clamp(1.0, 4096.0) as u16;
        let ph = (work.height() * eff_scale).ceil().clamp(1.0, 4096.0) as u16;
        let sx = pw as f64 / work.width();
        let sy = ph as f64 / work.height();
        let local_xf = Affine::scale_non_uniform(sx, sy) * Affine::translate((-work.x0, -work.y0));

        let mut local_ctx = RenderContext::new_with(pw, ph, RenderSettings::default());
        self.subject(&mut local_ctx, node, id, local_xf, states)?;
        local_ctx.flush();
        let mut pix = Pixmap::new(pw, ph);
        let mut res = Resources::new();
        local_ctx.render(&mut pix, &mut res);

        // Soft edge: erode(radius/2) -> blur(radius/2) -> DstIn mask
        let alpha = extract_alpha(&pix);
        let w = pw as usize;
        let h = ph as usize;
        let half_r = (radius / 2.0) * eff_scale;
        let eroded = morphology_alpha(&alpha, w, h, half_r, false);
        let blurred = gaussian_blur_alpha(&eroded, w, h, half_r);
        apply_alpha_mask_in_place(&mut pix, &blurred);

        draw_pixmap(ctx, Arc::new(pix), xf, work, false);
        Ok(())
    }

    fn subject(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        if node.hint["surface3d"].is_object() {
            return self.surface3d(ctx, node, id, xf, states);
        }
        self.raw_content(ctx, node, id, xf, states)
    }

    fn surface3d(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        let density = crate::portable_svg::max_scale(xf);
        if density <= 0.0 || !density.is_finite() {
            return Err(error("Invalid three_d rendering scale"));
        }
        let density = (density * 64.0).ceil() / 64.0;
        let local_clip = if xf.determinant().abs() > 1e-18 {
            let inv = xf.inverse();
            let c0 = inv * Point::new(self.device_clip.x0, self.device_clip.y0);
            let c1 = inv * Point::new(self.device_clip.x1, self.device_clip.y0);
            let c2 = inv * Point::new(self.device_clip.x0, self.device_clip.y1);
            let c3 = inv * Point::new(self.device_clip.x1, self.device_clip.y1);
            Some([
                c0.x.min(c1.x).min(c2.x).min(c3.x),
                c0.y.min(c1.y).min(c2.y).min(c3.y),
                c0.x.max(c1.x).max(c2.x).max(c3.x),
                c0.y.max(c1.y).max(c2.y).max(c3.y),
            ])
        } else {
            None
        };
        let clip_key = local_clip.map(|r| r.map(|v| (v * density * 1024.0).round() as i64));
        let key = format!(
            "{}:{density}:{clip_key:?}",
            serde_json::to_string(node).map_err(|e| error(e.to_string()))?
        );
        if !self.surface_cache.contains_key(&key) {
            let base =
                crate::surface3d::mesh(node).ok_or_else(|| error("Invalid three_d mesh"))?;
            let mesh = crate::surface3d::refine(&base, density)?;
            let source_density = density * mesh.texture_scale;
            let b = crate::surface3d::rect(mesh.bounds);
            if b.width() <= 0.0 || b.height() <= 0.0 {
                return Ok(());
            }
            let x0 = (b.x0 * density).floor();
            let y0 = (b.y0 * density).floor();
            let w = (b.x1 * density).ceil() - x0;
            let h = (b.y1 * density).ceil() - y0;
            let budget = crate::active_max_pixels();
            if budget < u64::MAX && w * h > budget as f64 {
                return Err(error(format!("three_d exceeds the {budget}-pixel budget")));
            }
            let cache = w * h * 4.0 <= self.surface_cache_limit as f64;
            let mut tiles = vec![];
            let mut pending = vec![];
            for y in (0..h as u32).step_by(512) {
                for x in (0..w as u32).step_by(512) {
                    pending.push((x, y, (w as u32 - x).min(512), (h as u32 - y).min(512)));
                }
            }
            while let Some((x, y, w, h)) = pending.pop() {
                let r = [
                    (x0 + x as f64) / density,
                    (y0 + y as f64) / density,
                    (x0 + x as f64 + w as f64) / density,
                    (y0 + y as f64 + h as f64) / density,
                ];
                if let Some(lc) = local_clip {
                    if r[2] < lc[0] || r[0] > lc[2] || r[3] < lc[1] || r[1] > lc[3] {
                        continue;
                    }
                }
                let Some(source) = crate::surface3d::texture_region(&mesh, r, source_density)
                else {
                    continue;
                };
                let source = crate::surface3d::rect(source);
                let tw = (source.width() * source_density).round().max(1.0) as u32;
                let th = (source.height() * source_density).round().max(1.0) as u32;
                if tw as u64 * th as u64 * 16 + w as u64 * h as u64 * 132 > 64 * 1024 * 1024 {
                    if w > 1 || h > 1 {
                        if w >= h {
                            let a = w / 2;
                            pending.extend([(x, y, a, h), (x + a, y, w - a, h)]);
                        } else {
                            let a = h / 2;
                            pending.extend([(x, y, w, a), (x, y + a, w, h - a)]);
                        }
                        continue;
                    }
                    return Err(error("three_d texture exceeds the 64 MiB working budget"));
                }
                let tw16 = u16::try_from(tw)
                    .map_err(|_| error("three_d texture width exceeds limit"))?;
                let th16 = u16::try_from(th)
                    .map_err(|_| error("three_d texture height exceeds limit"))?;
                let mut tex_ctx = RenderContext::new_with(tw16, th16, RenderSettings::default());
                let tex_xf =
                    Affine::scale(source_density) * Affine::translate((-source.x0, -source.y0));
                self.raw_content(&mut tex_ctx, node, id, tex_xf, states)?;
                tex_ctx.flush();
                let mut tex_pix = Pixmap::new(tw16, th16);
                let mut res = Resources::new();
                tex_ctx.render(&mut tex_pix, &mut res);
                let mut rgba = pixmap_to_unpremul_rgba(&tex_pix);

                if let Some(mask) = &mesh.coverage {
                    let mut cov_ctx =
                        RenderContext::new_with(tw16, th16, RenderSettings::default());
                    self.raw_content(&mut cov_ctx, mask, id, tex_xf, &BTreeMap::new())?;
                    cov_ctx.flush();
                    let mut cov_pix = Pixmap::new(tw16, th16);
                    cov_ctx.render(&mut cov_pix, &mut res);
                    let coverage = pixmap_to_unpremul_rgba(&cov_pix);
                    rgba = crate::surface3d::material_texture(
                        &rgba,
                        &coverage,
                        tw,
                        th,
                        mesh.material_alpha,
                    )?;
                }
                let mut tile_mesh = mesh.clone();
                tile_mesh.source = [source.x0, source.y0, source.x1, source.y1];
                let pixels = crate::surface3d::raster(&tile_mesh, &rgba, tw, th, r, w, h)?;
                let tile = SurfaceTile::new(
                    crate::surface3d::rect(r),
                    rgba_pixmap(w, h, &pixels)?,
                );
                if cache {
                    tiles.push(tile);
                } else {
                    draw_pixmap(ctx, tile.pixmap, xf, tile.rect, false);
                }
            }
            if !cache {
                return Ok(());
            }
            let cache_bytes: u64 = self
                .surface_cache
                .values()
                .flatten()
                .map(SurfaceTile::bytes)
                .sum();
            let new_bytes: u64 = tiles.iter().map(SurfaceTile::bytes).sum();
            if self.surface_cache.len() >= 8 || cache_bytes + new_bytes > self.surface_cache_limit {
                self.surface_cache.clear();
            }
            self.surface_cache.insert(key.clone(), tiles);
        }
        let cached: Vec<(Rect, Arc<Pixmap>)> = self.surface_cache[&key]
            .iter()
            .map(|t| (t.rect, t.pixmap.clone()))
            .collect();
        for (b, pix) in cached {
            draw_pixmap(ctx, pix, xf, b, false);
        }
        Ok(())
    }

    fn build_paint(
        &mut self,
        p: &Paint,
        xf: Affine,
    ) -> Result<Option<(PaintType, Option<Affine>)>> {
        match p {
            Paint::None => Ok(None),
            Paint::Solid { rgba } => {
                if rgba[3] <= 0.0 {
                    Ok(None)
                } else {
                    Ok(Some((PaintType::Solid(to_color(*rgba)), None)))
                }
            }
            Paint::Linear {
                start,
                end,
                stops,
                transform,
                spread,
            } => {
                if stops.is_empty() {
                    return Ok(None);
                }
                let mut g = Gradient::new_linear(
                    Point::new(start[0], start[1]),
                    Point::new(end[0], end[1]),
                );
                g.extend = to_extend(spread);
                g.stops = to_stops(stops);
                Ok(Some((PaintType::Gradient(g), Some(*transform))))
            }
            Paint::Radial {
                center,
                focal,
                radius,
                stops,
                transform,
                spread,
            } => {
                if stops.is_empty() {
                    return Ok(None);
                }
                if *radius <= 1e-9 {
                    return Ok(Some((
                        PaintType::Solid(to_color(stops.last().unwrap().rgba)),
                        None,
                    )));
                }
                let mut g = if (focal[0] - center[0]).abs() < 1e-9
                    && (focal[1] - center[1]).abs() < 1e-9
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
                Ok(Some((PaintType::Gradient(g), Some(*transform))))
            }
            Paint::Conic {
                center,
                angle,
                stops,
                transform,
            } => {
                if stops.is_empty() {
                    return Ok(None);
                }
                let rotation = Affine::translate((center[0], center[1]))
                    * Affine::rotate(*angle - std::f64::consts::FRAC_PI_2)
                    * Affine::translate((-center[0], -center[1]));
                let mut g = Gradient::new_sweep(
                    Point::new(center[0], center[1]),
                    0.0,
                    std::f32::consts::TAU,
                );
                g.extend = Extend::Pad;
                g.stops = to_stops(stops);
                Ok(Some((
                    PaintType::Gradient(g),
                    Some(*transform * rotation),
                )))
            }
            Paint::Pattern {
                width,
                height,
                transform,
                nodes,
            } => {
                if *width <= 0.0 || *height <= 0.0 {
                    return Ok(None);
                }
                let scale = crate::portable_svg::max_scale(xf * *transform).max(1.0);
                let tw = (*width * scale).ceil().clamp(1.0, 2048.0) as u16;
                let th = (*height * scale).ceil().clamp(1.0, 2048.0) as u16;
                let tile_xf = Affine::scale_non_uniform(tw as f64 / *width, th as f64 / *height);
                let mut tile_ctx = RenderContext::new_with(tw, th, RenderSettings::default());
                for (i, n) in nodes.iter().enumerate() {
                    self.node(
                        &mut tile_ctx,
                        n,
                        &format!("pattern/{i}"),
                        tile_xf,
                        &BTreeMap::new(),
                    )?;
                }
                tile_ctx.flush();
                let mut tile_pix = Pixmap::new(tw, th);
                let mut res = Resources::new();
                tile_ctx.render(&mut tile_pix, &mut res);
                let p_xf =
                    *transform * Affine::scale_non_uniform(*width / tw as f64, *height / th as f64);
                Ok(Some((
                    PaintType::Image(Image {
                        image: ImageSource::Pixmap(Arc::new(tile_pix)),
                        sampler: ImageSampler {
                            x_extend: Extend::Repeat,
                            y_extend: Extend::Repeat,
                            quality: ImageQuality::Medium,
                            alpha: 1.0,
                        },
                    }),
                    Some(p_xf),
                )))
            }
        }
    }

    pub(crate) fn raw_content(
        &mut self,
        ctx: &mut RenderContext,
        node: &DrawNode,
        id: &str,
        xf: Affine,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<()> {
        match &node.kind {
            DrawKind::Group {
                children,
                clip,
                mask,
            } => {
                if let Some(clip) = clip {
                    ctx.set_transform(xf);
                    ctx.set_fill_rule(if clip.even_odd {
                        Fill::EvenOdd
                    } else {
                        Fill::NonZero
                    });
                    ctx.push_clip_layer(&clip.path);
                }
                if let Some(mask) = mask {
                    let mw = ctx.width();
                    let mh = ctx.height();
                    let mut mask_ctx = RenderContext::new_with(mw, mh, RenderSettings::default());
                    self.node(
                        &mut mask_ctx,
                        &mask.node,
                        &format!("{id}/mask"),
                        xf,
                        &BTreeMap::new(),
                    )?;
                    mask_ctx.flush();
                    let mut mask_pix = Pixmap::new(mw, mh);
                    let mut res = Resources::new();
                    mask_ctx.render(&mut mask_pix, &mut res);
                    let vello_mask = if mask.luminance {
                        Mask::new_luminance(&mask_pix)
                    } else {
                        Mask::new_alpha(&mask_pix)
                    };
                    ctx.push_mask_layer(vello_mask);
                }
                if node.hint["animationRevealWrapper"] == true && children.len() == 1 {
                    let child_xf = xf * children[0].transform;
                    self.content(ctx, &children[0], id, child_xf, states)?;
                } else {
                    for (i, n) in children.iter().enumerate() {
                        self.node(ctx, n, &format!("{id}/{i}"), xf, states)?;
                    }
                }
                if mask.is_some() {
                    ctx.pop_layer();
                }
                if clip.is_some() {
                    ctx.pop_layer();
                }
            }
            DrawKind::Path {
                path: p,
                fill,
                stroke,
                even_odd,
            } => {
                let rule = if *even_odd {
                    Fill::EvenOdd
                } else {
                    Fill::NonZero
                };
                if let Paint::Pattern {
                    nodes, transform, ..
                } = fill
                {
                    if nodes.len() == 1 && image_pattern(&nodes[0]) {
                        ctx.set_transform(xf);
                        ctx.set_fill_rule(rule);
                        ctx.push_clip_layer(p);
                        self.node(ctx, &nodes[0], "image-fill", xf * *transform, states)?;
                        ctx.pop_layer();
                    } else if let Some((paint, p_xf)) = self.build_paint(fill, xf)? {
                        ctx.set_transform(xf);
                        ctx.set_fill_rule(rule);
                        ctx.set_paint(paint);
                        if let Some(t) = p_xf {
                            ctx.set_paint_transform(t);
                        } else {
                            ctx.reset_paint_transform();
                        }
                        ctx.fill_path(p);
                        ctx.reset_paint_transform();
                    }
                } else if let Some((paint, p_xf)) = self.build_paint(fill, xf)? {
                    ctx.set_transform(xf);
                    ctx.set_fill_rule(rule);
                    ctx.set_paint(paint);
                    if let Some(t) = p_xf {
                        ctx.set_paint_transform(t);
                    } else {
                        ctx.reset_paint_transform();
                    }
                    ctx.fill_path(p);
                    ctx.reset_paint_transform();
                }

                if let Some(s) = stroke {
                    if s.width > 0.0 && s.rgba[3] > 0.0 {
                        ctx.set_transform(xf);
                        ctx.reset_paint_transform();
                        ctx.set_stroke(to_stroke(s));
                        ctx.set_paint(to_color(s.rgba));
                        ctx.stroke_path(p);
                    }
                }
            }
            DrawKind::Glyphs {
                outlines,
                color: rgba,
                ..
            } => {
                if rgba[3] > 0.0 {
                    ctx.set_transform(xf);
                    ctx.reset_paint_transform();
                    ctx.set_fill_rule(Fill::NonZero);
                    ctx.set_paint(to_color(*rgba));
                    for outline in outlines {
                        ctx.fill_path(outline);
                    }
                }
            }
            DrawKind::Image {
                resource,
                rect: r,
                nearest,
            } => {
                let img = self
                    .images
                    .get(resource)
                    .ok_or_else(|| error("Missing raster image"))?
                    .clone();
                draw_raster_image(ctx, &img, xf, *r, *nearest);
            }
        }
        Ok(())
    }
}
