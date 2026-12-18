//! Pure-Rust Vello CPU raster surfaces; shared by native headless exports,
//! PDF effect/gradient tiling, animation frames, and WASM fallback rendering.
use crate::{
    display_list::*,
    display_update::DisplayUpdate,
    error,
    retained::NodeFrame,
    vello_effects::pixmap_to_unpremul_rgba,
    vello_raster::{
        GpuFramePlan, LayerCache, RasterImage, StaticRunKey, SurfaceTile, VelloPainter,
        decode_image, decode_images, render_settings_for, rgba_image,
    },
};
use kurbo::{Affine, Rect};
use laymesh_core::Result;
use std::{
    cell::RefCell,
    collections::{BTreeMap, HashSet},
    sync::Arc,
};
use vello_cpu::{Pixmap, RenderContext, Resources};
#[cfg(feature = "pdf")]
use vello_cpu::RenderSettings;

pub const MAX_PIXELS: u64 = crate::DEFAULT_MAX_PIXELS;

#[derive(Clone, Debug)]
pub struct RasterFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

#[cfg(feature = "pdf")]
pub(crate) struct EffectTile {
    pub rect: Rect,
    pub pixels: Arc<image::RgbaImage>,
    pub inner: bool,
}

fn compute_animated_top(list: &DisplayList) -> Vec<bool> {
    let Some(anim) = &list.animation else {
        return vec![false; list.nodes.len()];
    };
    let mut targets = HashSet::new();
    for tl in [&anim.normal, &anim.reduced, &anim.print, &anim.print_reduced] {
        for step in &tl.steps {
            for clip in &step.clips {
                targets.insert(clip.target.as_str());
            }
        }
    }
    if targets.is_empty() {
        return vec![false; list.nodes.len()];
    }
    fn has_target(node: &DrawNode, targets: &HashSet<&str>) -> bool {
        if !node.name.is_empty() && targets.contains(node.name.as_str()) {
            return true;
        }
        if let DrawKind::Group { children, .. } = &node.kind {
            return children.iter().any(|c| has_target(c, targets));
        }
        false
    }
    list.nodes
        .iter()
        .map(|n| has_target(n, &targets))
        .collect()
}

pub struct PreparedRaster {
    list: DisplayList,
    images: BTreeMap<String, RasterImage>,
    animated_top: Vec<bool>,
    surfaces: RefCell<BTreeMap<String, Vec<SurfaceTile>>>,
    layers: RefCell<LayerCache>,
    gpu_uploaded: RefCell<HashSet<u64>>,
    pending_gpu_uploads: RefCell<Vec<Arc<Pixmap>>>,
    surface_limit: u64,
}

impl PreparedRaster {
    pub fn new(list: DisplayList) -> Result<Self> {
        if !supported_version(list.schema_version) {
            return Err(error("Unsupported drawing version"));
        }
        let images = decode_images(&list)?;
        let animated_top = compute_animated_top(&list);
        Ok(Self {
            list,
            images,
            animated_top,
            surfaces: RefCell::new(BTreeMap::new()),
            layers: RefCell::new(LayerCache::default()),
            gpu_uploaded: RefCell::new(HashSet::new()),
            pending_gpu_uploads: RefCell::new(Vec::new()),
            surface_limit: 256 * 1024 * 1024,
        })
    }

    pub fn set_media_frame(
        &mut self,
        resource: &str,
        width: u32,
        height: u32,
        rgba: &[u8],
    ) -> Result<()> {
        self.surfaces.get_mut().clear();
        self.layers.get_mut().clear();
        self.gpu_uploaded.get_mut().clear();
        self.pending_gpu_uploads.get_mut().clear();
        self.images
            .insert(resource.into(), rgba_image(width, height, rgba)?);
        Ok(())
    }

    pub fn display_list(&self) -> &DisplayList {
        &self.list
    }

    pub fn update(&mut self, update: DisplayUpdate) -> Result<()> {
        update.validate(&self.list)?;
        let mut next = self.list.clone();
        update.apply(&mut next)?;
        let mut images = BTreeMap::new();
        for (id, r) in &next.resources {
            if r.mime.starts_with("image/") {
                let image = if self.list.resources.get(id) == Some(r) {
                    self.images
                        .get(id)
                        .cloned()
                        .map(Ok)
                        .unwrap_or_else(|| decode_image(r))?
                } else {
                    decode_image(r)?
                };
                images.insert(id.clone(), image);
            }
        }
        if next.resources != self.list.resources {
            self.surfaces.get_mut().clear();
        } else {
            fn keys(n: &DrawNode, out: &mut Vec<String>) {
                if n.hint["surface3d"].is_object() {
                    out.push(serde_json::to_string(n).unwrap() + ":");
                }
                if let DrawKind::Group { children, .. } = &n.kind {
                    for c in children {
                        keys(c, out);
                    }
                }
            }
            let mut live = vec![];
            for n in &next.nodes {
                keys(n, &mut live);
            }
            self.surfaces
                .get_mut()
                .retain(|key, _| live.iter().any(|prefix| key.starts_with(prefix)));
        }
        self.layers.get_mut().clear();
        self.gpu_uploaded.get_mut().clear();
        self.pending_gpu_uploads.get_mut().clear();
        self.images = images;
        self.animated_top = compute_animated_top(&next);
        self.list = next;
        Ok(())
    }

    pub fn set_cache_budget(&mut self, mib: usize) {
        self.surface_limit = (mib.min(256) as u64) * 1024 * 1024;
        self.surfaces.get_mut().clear();
        self.layers.get_mut().evict_to(self.surface_limit);
        let live: HashSet<u64> = self
            .layers
            .get_mut()
            .live_texture_ids()
            .into_iter()
            .collect();
        self.gpu_uploaded.get_mut().retain(|id| live.contains(id));
    }

    pub fn reset_gpu_textures(&self) {
        self.gpu_uploaded.borrow_mut().clear();
        self.pending_gpu_uploads.borrow_mut().clear();
    }

    pub fn compose_gpu_frame(
        &self,
        r: Rect,
        w: u32,
        h: u32,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<GpuFramePlan> {
        validate(r, w, h)?;
        let w16 = u16::try_from(w).map_err(|_| error("GPU surface width exceeds u16 limit"))?;
        let h16 = u16::try_from(h).map_err(|_| error("GPU surface height exceeds u16 limit"))?;
        let region_bits = [
            r.x0.to_bits(),
            r.y0.to_bits(),
            r.x1.to_bits(),
            r.y1.to_bits(),
        ];
        let base_xf = Affine::scale_non_uniform(w as f64 / r.width(), h as f64 / r.height())
            * Affine::translate((-r.x0, -r.y0));
        let mut surfaces = self.surfaces.borrow_mut();
        let mut layers = self.layers.borrow_mut();
        let mut gpu_uploaded = self.gpu_uploaded.borrow_mut();
        let mut painter = VelloPainter::with_caches(
            &self.list,
            &self.images,
            &mut surfaces,
            &mut layers,
            self.surface_limit,
        );
        painter.compose_gpu_frame(
            w16,
            h16,
            region_bits,
            base_xf,
            states,
            &self.animated_top,
            &mut gpu_uploaded,
        )
    }

    pub fn plan_gpu_frame_json(
        &self,
        r: Rect,
        w: u32,
        h: u32,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<String> {
        let plan = self.compose_gpu_frame(r, w, h, states)?;
        let mut metas = Vec::with_capacity(plan.uploads.len());
        let mut pixmaps = Vec::with_capacity(plan.uploads.len());
        for (meta, pix) in plan.uploads {
            metas.push(meta);
            pixmaps.push(pix);
        }
        *self.pending_gpu_uploads.borrow_mut() = pixmaps;
        serde_json::to_string(&serde_json::json!({
            "width": plan.width,
            "height": plan.height,
            "draws": plan.draws,
            "uploads": metas,
            "retainIds": plan.retain_ids,
        }))
        .map_err(|e| error(e.to_string()))
    }

    pub fn gpu_upload_premul_rgba(&self, index: usize) -> Option<Vec<u8>> {
        let uploads = self.pending_gpu_uploads.borrow();
        let pix = uploads.get(index)?;
        let data = pix.data();
        let mut out = Vec::with_capacity(data.len() * 4);
        for px in data {
            out.push(px.r);
            out.push(px.g);
            out.push(px.b);
            out.push(px.a);
        }
        Some(out)
    }

    pub fn clear_gpu_uploads(&self) {
        self.pending_gpu_uploads.borrow_mut().clear();
    }

    pub fn render_region(&mut self, r: Rect, w: u32, h: u32) -> Result<RasterFrame> {
        self.render_states(r, w, h, &BTreeMap::new())
    }

    pub fn render_retained_region(&mut self, r: Rect, w: u32, h: u32) -> Result<RasterFrame> {
        self.render_region(r, w, h)
    }

    pub fn render_effects_only(
        &self,
        r: Rect,
        w: u32,
        h: u32,
        inner: bool,
    ) -> Result<RasterFrame> {
        validate(r, w, h)?;
        let Some(node) = self.list.nodes.first() else {
            return Ok(RasterFrame {
                width: w,
                height: h,
                rgba: vec![0u8; w as usize * h as usize * 4],
            });
        };
        let w16 = u16::try_from(w).map_err(|_| error("Effect surface width exceeds u16 limit"))?;
        let h16 = u16::try_from(h).map_err(|_| error("Effect surface height exceeds u16 limit"))?;
        let base_xf = Affine::scale_non_uniform(w as f64 / r.width(), h as f64 / r.height())
            * Affine::translate((-r.x0, -r.y0));
        let mut ctx = RenderContext::new_with(w16, h16, render_settings_for(w16, h16));
        let mut surfaces = self.surfaces.borrow_mut();
        let mut layers = self.layers.borrow_mut();
        let mut painter = VelloPainter::with_caches(
            &self.list,
            &self.images,
            &mut surfaces,
            &mut layers,
            self.surface_limit,
        );
        let states = BTreeMap::new();
        for e in node.effects.iter().filter(|e| e.inner == inner) {
            painter.effect(&mut ctx, node, "0", base_xf, &states, e)?;
        }
        ctx.flush();
        let mut pixmap = Pixmap::new(w16, h16);
        let mut res = Resources::new();
        ctx.render(&mut pixmap, &mut res);
        Ok(RasterFrame {
            width: w,
            height: h,
            rgba: pixmap_to_unpremul_rgba(&pixmap),
        })
    }

    pub fn render_states(
        &self,
        r: Rect,
        w: u32,
        h: u32,
        states: &BTreeMap<String, NodeFrame>,
    ) -> Result<RasterFrame> {
        validate(r, w, h)?;
        if w <= u16::MAX as u32 && h <= u16::MAX as u32 && (w as u64 * h as u64) <= 67_108_864 {
            let w16 = w as u16;
            let h16 = h as u16;
            let region_bits = [
                r.x0.to_bits(),
                r.y0.to_bits(),
                r.x1.to_bits(),
                r.y1.to_bits(),
            ];
            let base_xf = Affine::scale_non_uniform(w as f64 / r.width(), h as f64 / r.height())
                * Affine::translate((-r.x0, -r.y0));

            // Fast path for static frames (states is empty): direct full-page hit or direct render + cache
            if states.is_empty() {
                let full_key = StaticRunKey {
                    start: 0,
                    end: self.list.nodes.len(),
                    region_bits,
                    width: w16,
                    height: h16,
                };
                if self.surface_limit > 0 {
                    let mut layers = self.layers.borrow_mut();
                    let tick = layers.next_tick();
                    if let Some(entry) = layers.static_runs.get_mut(&full_key) {
                        entry.last_used = tick;
                        if let Some(pix) = &entry.pixmap {
                            return Ok(RasterFrame {
                                width: w,
                                height: h,
                                rgba: pixmap_to_unpremul_rgba(pix),
                            });
                        }
                    }
                }
                let mut ctx = RenderContext::new_with(w16, h16, render_settings_for(w16, h16));
                {
                    let mut surfaces = self.surfaces.borrow_mut();
                    let mut layers = self.layers.borrow_mut();
                    let mut painter = VelloPainter::with_caches(
                        &self.list,
                        &self.images,
                        &mut surfaces,
                        &mut layers,
                        self.surface_limit,
                    );
                    painter.draw(&mut ctx, base_xf, states)?;
                }
                ctx.flush();
                let mut pixmap = Pixmap::new(w16, h16);
                let mut res = Resources::new();
                ctx.render(&mut pixmap, &mut res);
                let rgba = pixmap_to_unpremul_rgba(&pixmap);
                if self.surface_limit > 0 {
                    let mut layers = self.layers.borrow_mut();
                    layers.insert_static(full_key, 0, 0, Some(Arc::new(pixmap)), self.surface_limit);
                }
                return Ok(RasterFrame {
                    width: w,
                    height: h,
                    rgba,
                });
            }

            // Animated frame: static-run caching + per-node local layer caching
            let mut ctx = RenderContext::new_with(w16, h16, render_settings_for(w16, h16));
            {
                let mut surfaces = self.surfaces.borrow_mut();
                let mut layers = self.layers.borrow_mut();
                let mut painter = VelloPainter::with_caches(
                    &self.list,
                    &self.images,
                    &mut surfaces,
                    &mut layers,
                    self.surface_limit,
                );
                painter.draw_cached(&mut ctx, region_bits, base_xf, states, &self.animated_top)?;
            }
            ctx.flush();
            let mut pixmap = Pixmap::new(w16, h16);
            let mut res = Resources::new();
            ctx.render(&mut pixmap, &mut res);
            return Ok(RasterFrame {
                width: w,
                height: h,
                rgba: pixmap_to_unpremul_rgba(&pixmap),
            });
        }

        // Tiled fallback for large frames (> 67 MP) or dimensions exceeding u16::MAX.
        const TILE: u32 = 8192;
        let byte_len = (w as usize)
            .checked_mul(h as usize)
            .and_then(|px| px.checked_mul(4))
            .filter(|&n| isize::try_from(n).is_ok())
            .ok_or_else(|| error("导出像素缓冲区超过当前平台寻址上限"))?;
        let mut rgba = Vec::new();
        rgba.try_reserve_exact(byte_len)
            .map_err(|_| error("内存不足，无法分配导出像素缓冲区"))?;
        rgba.resize(byte_len, 0u8);
        let mut surfaces = self.surfaces.borrow_mut();
        let mut layers = self.layers.borrow_mut();
        let mut painter = VelloPainter::with_caches(
            &self.list,
            &self.images,
            &mut surfaces,
            &mut layers,
            self.surface_limit,
        );
        for ty in (0..h).step_by(TILE as usize) {
            let th = (h - ty).min(TILE);
            for tx in (0..w).step_by(TILE as usize) {
                let tw = (w - tx).min(TILE);
                let tr = Rect::new(
                    r.x0 + r.width() * (tx as f64 / w as f64),
                    r.y0 + r.height() * (ty as f64 / h as f64),
                    r.x0 + r.width() * ((tx + tw) as f64 / w as f64),
                    r.y0 + r.height() * ((ty + th) as f64 / h as f64),
                );
                let base_xf =
                    Affine::scale_non_uniform(tw as f64 / tr.width(), th as f64 / tr.height())
                        * Affine::translate((-tr.x0, -tr.y0));
                let mut ctx = RenderContext::new_with(
                    tw as u16,
                    th as u16,
                    render_settings_for(tw as u16, th as u16),
                );
                painter.draw(&mut ctx, base_xf, states)?;
                ctx.flush();
                let mut pix = Pixmap::new(tw as u16, th as u16);
                let mut res = Resources::new();
                ctx.render(&mut pix, &mut res);
                let tile_rgba = pixmap_to_unpremul_rgba(&pix);
                for row in 0..th as usize {
                    let dst_off = ((ty as usize + row) * w as usize + tx as usize) * 4;
                    let src_off = row * tw as usize * 4;
                    rgba[dst_off..dst_off + tw as usize * 4]
                        .copy_from_slice(&tile_rgba[src_off..src_off + tw as usize * 4]);
                }
            }
        }
        Ok(RasterFrame {
            width: w,
            height: h,
            rgba,
        })
    }
}

pub fn set_image_cache_budget(_mib: usize) {}

fn validate(r: Rect, w: u32, h: u32) -> Result<()> {
    if w == 0 || h == 0 || !r.is_finite() || r.width() <= 0. || r.height() <= 0. {
        return Err(error("Invalid viewport"));
    }
    if i32::try_from(w).is_err() || i32::try_from(h).is_err() {
        return Err(error("Surface dimensions exceed supported integer range"));
    }
    Ok(())
}

pub fn dimensions(width: f64, height: f64, dpi: f64) -> Result<(u32, u32)> {
    if !dpi.is_finite() || dpi <= 0. || dpi > 25_400. {
        return Err(error("DPI 必须为 0–25400 之间的正数"));
    }
    if !width.is_finite() || !height.is_finite() || width <= 0. || height <= 0. {
        return Err(error("画布尺寸必须为正"));
    }
    let w = (width * dpi / 25.4).round().max(1.);
    let h = (height * dpi / 25.4).round().max(1.);
    let budget = crate::active_max_pixels();
    if w > i32::MAX as f64 || h > i32::MAX as f64 {
        return Err(error("导出画幅单边像素超过 i32::MAX 上限"));
    }
    if budget < u64::MAX && w * h > budget as f64 {
        return Err(error(format!("导出像素数超过 {budget} 安全上限")));
    }
    Ok((w as u32, h as u32))
}

pub fn render_rgba(list: &DisplayList, dpi: f64) -> Result<RasterFrame> {
    let (w, h) = dimensions(list.width, list.height, dpi)?;
    render_region(list, Rect::new(0., 0., list.width, list.height), w, h)
}

pub fn render_region(list: &DisplayList, r: Rect, w: u32, h: u32) -> Result<RasterFrame> {
    PreparedRaster::new(list.clone())?.render_region(r, w, h)
}

#[cfg(feature = "png")]
pub fn encode_png_rgba(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>> {
    if w == 0 || h == 0 || rgba.len() != w as usize * h as usize * 4 {
        return Err(error("Invalid RGBA dimensions for PNG encoding"));
    }
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(|e| error(e.to_string()))?;
    writer
        .write_image_data(rgba)
        .map_err(|e| error(e.to_string()))?;
    drop(writer);
    Ok(out)
}

#[cfg(feature = "pdf")]
pub(crate) fn effect_tiles(
    list: &DisplayList,
    node: &DrawNode,
    density: f64,
) -> Result<Vec<EffectTile>> {
    if !density.is_finite() || density <= 0. {
        return Err(error("Invalid effect density"));
    }
    let bounds = node.local_bounds();
    let mut out = vec![];
    let mut total = 0u64;
    let images = decode_images(list)?;
    let mut surfaces = BTreeMap::new();
    let mut layers = LayerCache::default();
    let mut painter = VelloPainter::with_caches(list, &images, &mut surfaces, &mut layers, 64 * 1024 * 1024);
    for e in &node.effects {
        if e.soft_edge.is_some() {
            continue;
        }
        if ![e.blur, e.spread, e.offset[0], e.offset[1]]
            .iter()
            .all(|v| v.is_finite())
            || e.blur < 0.
        {
            return Err(error("Invalid effect parameters"));
        }
        let pad = 4. * e.blur + e.spread.abs();
        let b = if let Some(r) = &e.reflection {
            Rect::new(
                bounds.x0,
                bounds.y1 + r.distance,
                bounds.x1,
                bounds.y1 + r.distance + bounds.height() * r.length,
            )
            .inflate(pad, pad)
        } else if e.inner {
            bounds
        } else {
            bounds.inflate(pad, pad) + kurbo::Vec2::new(e.offset[0], e.offset[1])
        };
        let ww = (b.width() * density).ceil().max(1.) as u32;
        let hh = (b.height() * density).ceil().max(1.) as u32;
        total += ww as u64 * hh as u64;
        let budget = crate::active_max_pixels();
        if total > budget {
            return Err(error(format!(
                "PDF effects exceed the {budget}-pixel budget; reduce DPI, effect size, or raise max_pixels",
            )));
        }
        let overlap = ((pad
            + e.offset[0].abs().max(e.offset[1].abs())
            + node
                .effects
                .iter()
                .filter_map(|e| e.soft_edge)
                .fold(0., f64::max)
                * 2.5)
            * density)
            .ceil() as u32
            + 2;
        if (1024u64 + 2 * overlap as u64).pow(2) > 16_000_000 {
            return Err(error(
                "PDF blur tile exceeds the 64MB buffer budget; reduce blur or DPI",
            ));
        }
        for y in (0..hh).step_by(1024) {
            for x in (0..ww).step_by(1024) {
                let tw = (ww - x).min(1024);
                let th = (hh - y).min(1024);
                let ox = b.x0 + x as f64 / density;
                let oy = b.y0 + y as f64 / density;
                let mut ctx =
                    RenderContext::new_with(tw as u16, th as u16, RenderSettings::default());
                let tile_xf = Affine::scale(density) * Affine::translate((-ox, -oy));
                painter.effect(&mut ctx, node, "effect", tile_xf, &BTreeMap::new(), e)?;
                ctx.flush();
                let mut pix = Pixmap::new(tw as u16, th as u16);
                let mut res = Resources::new();
                ctx.render(&mut pix, &mut res);
                let rgba = pixmap_to_unpremul_rgba(&pix);
                out.push(EffectTile {
                    rect: Rect::new(
                        b.x0 + x as f64 / density,
                        b.y0 + y as f64 / density,
                        b.x0 + (x + tw) as f64 / density,
                        b.y0 + (y + th) as f64 / density,
                    ),
                    pixels: Arc::new(image::RgbaImage::from_raw(tw, th, rgba).unwrap()),
                    inner: e.inner,
                });
            }
        }
    }
    Ok(out)
}

#[cfg(all(test, feature = "native"))]
mod surface_cache_tests {
    use super::*;
    #[test]
    fn retained_3d_cache_reuses_pixels_and_invalidates_only_changed_objects() {
        use laymesh_core::{engine::Engine, model::Host};
        let source = "p=canvas(size=(70mm,40mm))\np.add(rect(size=(15mm,15mm),fill=\"#4488aa\",three_d=three_d(rotation=(20deg,ANGLE,0deg))),offset=(10mm,10mm))\np.add(rect(size=(15mm,15mm),fill=\"#4488aa\",three_d=three_d(rotation=(20deg,30deg,0deg))),offset=(40mm,10mm))";
        let list = |angle: &str| {
            crate::to_display_list(
                &Engine::new(Host::default())
                    .compile(&source.replace("ANGLE", angle), "/cache.lay")
                    .unwrap(),
            )
            .unwrap()
        };
        let first = list("25deg");
        let mut raster = PreparedRaster::new(first.clone()).unwrap();
        let region = Rect::new(0., 0., 70., 40.);
        raster.render_region(region, 350, 200).unwrap();
        let ids = || {
            raster
                .surfaces
                .borrow()
                .values()
                .map(|v| v[0].id)
                .collect::<Vec<_>>()
        };
        let old = ids();
        assert_eq!(old.len(), 2);
        raster
            .render_states(region, 350, 200, &BTreeMap::new())
            .unwrap();
        assert_eq!(ids(), old);
        let next = list("50deg");
        raster
            .update(DisplayUpdate::between(&first, &next))
            .unwrap();
        assert_eq!(raster.surfaces.borrow().len(), 1);
        raster.render_region(region, 350, 200).unwrap();
        let after = raster
            .surfaces
            .borrow()
            .values()
            .map(|v| v[0].id)
            .collect::<Vec<_>>();
        assert_eq!(after.iter().filter(|id| old.contains(id)).count(), 1);
        raster.render_region(region, 700, 400).unwrap();
        assert_eq!(raster.surfaces.borrow().len(), 4);
        raster.set_cache_budget(0);
        raster.render_region(region, 350, 200).unwrap();
        assert!(raster.surfaces.borrow().is_empty());
    }
}
