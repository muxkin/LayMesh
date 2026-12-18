//! Pure-Rust Krilla PDF exporter with selectable subsetted fonts, semantic
//! formula ActualText/ToUnicode tagging, local high-DPI effect tiles, and
//! exact 16-bit scientific image XObject preservation.
use crate::{display_list::*, error};
use krilla::color::rgb::Color as KColor;
use krilla::geom::{Path as KPath, PathBuilder as KPathBuilder, Point as KPoint, Size, Transform};
use krilla::image::Image as KrillaImage;
use krilla::mask::{Mask as KrillaMask, MaskType};
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{
    Fill, FillRule, LinearGradient, LineCap, LineJoin, Paint as KPaint, Pattern, RadialGradient,
    SpreadMethod, Stop as KStop, Stroke as KStroke, StrokeDash,
};
use krilla::surface::Surface;
use krilla::tagging::{ContentTag, Identifier, SpanTag, Tag, TagGroup, TagTree};
use krilla::text::{Font as KFont, GlyphId, KrillaGlyph};
use krilla::{Data, Document as KrillaDocument};
use kurbo::{Affine, BezPath, PathEl, Rect};
use laymesh_core::Result;
use lopdf::{
    Document, Object, Stream,
    content::{Content, Operation},
    dictionary,
};
use std::collections::BTreeMap;
use std::sync::Arc;

const PT_PER_MM: f64 = 72.0 / 25.4;

fn pdf_error(e: impl std::fmt::Display) -> laymesh_core::Diagnostic {
    error(format!("PDF: {e}"))
}

fn utf16(text: &str) -> Object {
    let mut bytes = vec![0xfe, 0xff];
    for c in text.encode_utf16() {
        bytes.extend(c.to_be_bytes());
    }
    Object::String(bytes, lopdf::StringFormat::Hexadecimal)
}

struct OriginalImage {
    marker: Vec<u8>,
    width: u32,
    height: u32,
    channels: i64,
    color: Vec<u8>,
    alpha: Option<Vec<u8>>,
}

fn high_image(resource: &Resource, resource_id: &str) -> Result<Option<OriginalImage>> {
    let image = image::load_from_memory(&resource.data).map_err(pdf_error)?;
    if !matches!(
        image.color(),
        image::ColorType::L16
            | image::ColorType::La16
            | image::ColorType::Rgb16
            | image::ColorType::Rgba16
    ) {
        return Ok(None);
    }
    let gray = matches!(
        image.color(),
        image::ColorType::L16 | image::ColorType::La16
    );
    let channels = if gray { 1 } else { 3 };
    let mut color = vec![];
    let mut alpha = image.color().has_alpha().then(Vec::new);
    for p in image.to_rgba16().pixels() {
        for k in 0..channels {
            color.extend(p[k].to_be_bytes());
        }
        if let Some(a) = &mut alpha {
            a.extend(p[3].to_be_bytes());
        }
    }
    let key = laymesh_core::asset_cache::digest(
        format!(
            "{resource_id}:{}",
            laymesh_core::asset_cache::digest(&resource.data)
        )
        .as_bytes(),
    );
    let marker = (0..105)
        .map(|i| key.as_bytes()[i % key.len()].wrapping_add(i as u8))
        .collect();
    Ok(Some(OriginalImage {
        marker,
        width: image.width(),
        height: image.height(),
        channels: channels as i64,
        color,
        alpha,
    }))
}

fn encode_rgb_png(w: u32, h: u32, rgb: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(pdf_error)?;
    writer.write_image_data(rgb).map_err(pdf_error)?;
    drop(writer);
    Ok(out)
}

fn encode_rgba_png(w: u32, h: u32, rgba: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().map_err(pdf_error)?;
    writer.write_image_data(rgba).map_err(pdf_error)?;
    drop(writer);
    Ok(out)
}

fn krilla_image_from_rgba(w: u32, h: u32, rgba: &[u8], interpolate: bool) -> Result<KrillaImage> {
    let bytes = encode_rgba_png(w, h, rgba)?;
    KrillaImage::from_png(Data::from(bytes), interpolate)
        .map_err(|e| pdf_error(format!("PNG encode failed: {e}")))
}

fn krilla_image_from_resource(r: &Resource, interpolate: bool) -> Result<KrillaImage> {
    if r.mime == "image/x-laymesh-rgba" {
        if r.data.len() < 8 {
            return Err(pdf_error("Invalid RGBA image"));
        }
        let w = u32::from_le_bytes(r.data[..4].try_into().unwrap());
        let h = u32::from_le_bytes(r.data[4..8].try_into().unwrap());
        if r.data.len() != 8 + w as usize * h as usize * 4 {
            return Err(pdf_error("Invalid RGBA image dimensions"));
        }
        return krilla_image_from_rgba(w, h, &r.data[8..], interpolate);
    }
    if r.mime == "image/jpeg" {
        if let Ok(img) = KrillaImage::from_jpeg(Data::from(r.data.clone()), interpolate) {
            return Ok(img);
        }
    }
    if r.mime == "image/png" {
        if let Ok(img) = KrillaImage::from_png(Data::from(r.data.clone()), interpolate) {
            return Ok(img);
        }
    }
    let dyn_img = image::load_from_memory(&r.data).map_err(pdf_error)?;
    let rgba = dyn_img.to_rgba8();
    krilla_image_from_rgba(rgba.width(), rgba.height(), rgba.as_raw(), interpolate)
}

#[inline]
fn to_kcolor(rgba: [f64; 4]) -> (KColor, NormalizedF32) {
    let c = KColor::new(
        (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    );
    let a = NormalizedF32::new(rgba[3].clamp(0.0, 1.0) as f32).unwrap_or(NormalizedF32::ONE);
    (c, a)
}

fn to_transform(a: Affine) -> Transform {
    let [sx, ky, kx, sy, tx, ty] = a.as_coeffs();
    Transform::from_row(
        sx as f32, ky as f32, kx as f32, sy as f32, tx as f32, ty as f32,
    )
}

fn to_kpath(p: &BezPath) -> Option<KPath> {
    let mut pb = KPathBuilder::new();
    for el in p.elements() {
        match *el {
            PathEl::MoveTo(pt) => pb.move_to(pt.x as f32, pt.y as f32),
            PathEl::LineTo(pt) => pb.line_to(pt.x as f32, pt.y as f32),
            PathEl::QuadTo(p1, p2) => {
                pb.quad_to(p1.x as f32, p1.y as f32, p2.x as f32, p2.y as f32)
            }
            PathEl::CurveTo(p1, p2, p3) => pb.cubic_to(
                p1.x as f32,
                p1.y as f32,
                p2.x as f32,
                p2.y as f32,
                p3.x as f32,
                p3.y as f32,
            ),
            PathEl::ClosePath => pb.close(),
        }
    }
    pb.finish()
}

fn to_spread(s: &str) -> SpreadMethod {
    match s {
        "repeat" => SpreadMethod::Repeat,
        "reflect" => SpreadMethod::Reflect,
        _ => SpreadMethod::Pad,
    }
}

fn to_kstops(stops: &[Stop]) -> Vec<KStop> {
    stops
        .iter()
        .map(|s| {
            let (color, opacity) = to_kcolor(s.rgba);
            KStop {
                offset: NormalizedF32::new(s.offset.clamp(0.0, 1.0) as f32)
                    .unwrap_or(NormalizedF32::ZERO),
                color: color.into(),
                opacity,
            }
        })
        .collect()
}

fn image_pattern(n: &DrawNode) -> bool {
    match &n.kind {
        DrawKind::Image { .. } => true,
        DrawKind::Group { children, .. } => children.len() == 1 && image_pattern(&children[0]),
        _ => false,
    }
}

struct PdfPainter<'a> {
    list: &'a DisplayList,
    images_linear: BTreeMap<String, KrillaImage>,
    images_nearest: BTreeMap<String, KrillaImage>,
    fonts: BTreeMap<String, (KFont, Arc<Vec<u8>>, u32)>,
    semantic_font: Option<(KFont, Arc<Vec<u8>>, u32)>,
    semantic_depth: usize,
    semantic_tags: Vec<(String, Identifier)>,
    effect_pixels: u64,
}

impl<'a> PdfPainter<'a> {
    fn new(list: &'a DisplayList) -> Result<(Self, Vec<OriginalImage>)> {
        let mut images_linear = BTreeMap::new();
        let mut images_nearest = BTreeMap::new();
        let mut originals = Vec::new();
        for (id, r) in &list.resources {
            if !r.mime.starts_with("image/") {
                continue;
            }
            if r.mime != "image/x-laymesh-rgba" {
                if let Some(orig) = high_image(r, id)? {
                    let marker_png = encode_rgb_png(7, 5, &orig.marker)?;
                    let lin = KrillaImage::from_png(Data::from(marker_png.clone()), true)
                        .map_err(|e| pdf_error(format!("marker PNG: {e}")))?;
                    let nr = KrillaImage::from_png(Data::from(marker_png), false)
                        .map_err(|e| pdf_error(format!("marker PNG: {e}")))?;
                    images_linear.insert(id.clone(), lin);
                    images_nearest.insert(id.clone(), nr);
                    originals.push(orig);
                    continue;
                }
            }
            images_linear.insert(id.clone(), krilla_image_from_resource(r, true)?);
            images_nearest.insert(id.clone(), krilla_image_from_resource(r, false)?);
        }
        Ok((
            Self {
                list,
                images_linear,
                images_nearest,
                fonts: BTreeMap::new(),
                semantic_font: None,
                semantic_depth: 0,
                semantic_tags: Vec::new(),
                effect_pixels: 0,
            },
            originals,
        ))
    }

    fn font_for(&mut self, resource: &str) -> Result<(KFont, Arc<Vec<u8>>, u32)> {
        if let Some(f) = self.fonts.get(resource) {
            return Ok(f.clone());
        }
        let r = self
            .list
            .resources
            .get(resource)
            .ok_or_else(|| pdf_error("Missing PDF font"))?;
        let idx = r.font_index.unwrap_or(0);
        let font = KFont::new(Data::from(r.data.clone()), idx)
            .ok_or_else(|| pdf_error("Invalid PDF font"))?;
        let entry = (font, r.data.clone(), idx);
        self.fonts.insert(resource.to_string(), entry.clone());
        Ok(entry)
    }

    fn semantic_font(&mut self) -> Result<Option<(KFont, Arc<Vec<u8>>, u32)>> {
        if let Some(f) = &self.semantic_font {
            return Ok(Some(f.clone()));
        }
        #[cfg(feature = "native")]
        {
            let bytes = Arc::new(
                ratex_katex_fonts::ttf_bytes("KaTeX_Main-Regular.ttf")
                    .ok_or_else(|| pdf_error("Missing semantic font"))?
                    .into_owned(),
            );
            let font = KFont::new(Data::from(bytes.clone()), 0)
                .ok_or_else(|| pdf_error("Invalid semantic font"))?;
            let entry = (font, bytes, 0);
            self.semantic_font = Some(entry.clone());
            return Ok(Some(entry));
        }
        #[cfg(not(feature = "native"))]
        {
            for r in self.list.resources.values() {
                if !r.data.is_empty() && (r.mime.starts_with("font/") || r.font_index.is_some()) {
                    let idx = r.font_index.unwrap_or(0);
                    if let Some(font) = KFont::new(Data::from(r.data.clone()), idx) {
                        let entry = (font, r.data.clone(), idx);
                        self.semantic_font = Some(entry.clone());
                        return Ok(Some(entry));
                    }
                }
            }
            Ok(None)
        }
    }

    fn draw_image_rect(
        &self,
        surface: &mut Surface<'_>,
        img: KrillaImage,
        rect: Rect,
    ) {
        if rect.width() <= 0.0 || rect.height() <= 0.0 {
            return;
        }
        let Some(size) = Size::from_wh(rect.width() as f32, rect.height() as f32) else {
            return;
        };
        surface.push_transform(&Transform::from_translate(rect.x0 as f32, rect.y0 as f32));
        surface.draw_image(img, size);
        surface.pop();
    }

    fn draw_node(
        &mut self,
        surface: &mut Surface<'_>,
        node: &DrawNode,
        dev_xf: Affine,
    ) -> Result<()> {
        if node.opacity <= 0.0 {
            return Ok(());
        }
        let xf = dev_xf * node.transform;
        let pushed_xf = node.transform != Affine::IDENTITY;
        if pushed_xf {
            surface.push_transform(&to_transform(node.transform));
        }
        let pushed_op = node.opacity < 0.9999;
        if pushed_op {
            surface.push_opacity(
                NormalizedF32::new(node.opacity.clamp(0.0, 1.0) as f32)
                    .unwrap_or(NormalizedF32::ONE),
            );
        }

        let is_semantic = node.semantic.is_some() && self.semantic_depth == 0;
        if node.semantic.is_some() {
            self.semantic_depth += 1;
        }

        let res = (|| -> Result<()> {
            // Rasterize explicit effects (shadows, glows, reflections) at physical DPI;
            // vector subjects stay crisp vector!
            let tiles = if !node.effects.is_empty() {
                let density = crate::portable_svg::max_scale(xf);
                let tiles = crate::raster::effect_tiles(self.list, node, density)?;
                self.effect_pixels += tiles
                    .iter()
                    .map(|t| t.pixels.width() as u64 * t.pixels.height() as u64)
                    .sum::<u64>();
                let budget = crate::active_max_pixels();
                if self.effect_pixels > budget {
                    return Err(error(format!("PDF effects exceed the {budget}-pixel budget")));
                }
                tiles
            } else {
                vec![]
            };

            for t in tiles.iter().filter(|t| !t.inner) {
                let img = krilla_image_from_rgba(
                    t.pixels.width(),
                    t.pixels.height(),
                    t.pixels.as_raw(),
                    true,
                )?;
                self.draw_image_rect(surface, img, t.rect);
            }

            if node.hint["effectsOnly"] != true {
                self.draw_content(surface, node, xf)?;
            }

            for t in tiles.iter().filter(|t| t.inner) {
                let img = krilla_image_from_rgba(
                    t.pixels.width(),
                    t.pixels.height(),
                    t.pixels.as_raw(),
                    true,
                )?;
                self.draw_image_rect(surface, img, t.rect);
            }

            if is_semantic {
                if let Some(source) = node.semantic.as_deref() {
                    self.draw_semantic_fallback(surface, node, source)?;
                }
            }
            Ok(())
        })();

        if node.semantic.is_some() {
            self.semantic_depth -= 1;
        }
        if pushed_op {
            surface.pop();
        }
        if pushed_xf {
            surface.pop();
        }
        res
    }

    fn draw_semantic_fallback(
        &mut self,
        surface: &mut Surface<'_>,
        node: &DrawNode,
        source: &str,
    ) -> Result<()> {
        if source.is_empty() {
            return Ok(());
        }
        let Some((font, font_bytes, font_index)) = self.semantic_font()? else {
            return Ok(());
        };
        let face = ttf_parser::Face::parse(&font_bytes, font_index)
            .map_err(|_| pdf_error("Invalid semantic font face"))?;
        let upem = face.units_per_em().max(1) as f64;
        let b = node.local_bounds();
        let font_size = b.height().max(0.1);

        let mut gids = Vec::new();
        let mut ranges = Vec::new();
        let mut raw_widths = Vec::new();
        for (byte_idx, ch) in source.char_indices() {
            let gid = face.glyph_index(ch).map(|g| g.0 as u32).unwrap_or(0);
            let adv = face
                .glyph_hor_advance(ttf_parser::GlyphId(gid as u16))
                .unwrap_or((upem * 0.5) as u16) as f64
                / upem
                * font_size;
            gids.push(GlyphId::new(gid));
            ranges.push(byte_idx..byte_idx + ch.len_utf8());
            raw_widths.push(adv);
        }
        let total_w = raw_widths.iter().sum::<f64>().max(0.001);
        let sx = (b.width() / total_w).clamp(0.05, 100.0);
        let y_base = b.y0 + b.height() * 0.8;

        let mut glyphs = Vec::with_capacity(gids.len());
        for ((gid, range), adv) in gids.into_iter().zip(ranges).zip(raw_widths) {
            glyphs.push(KrillaGlyph::new(
                gid,
                (adv / font_size) as f32,
                0.0,
                0.0,
                0.0,
                range,
                None,
            ));
        }

        let tag_id = surface.start_tagged(ContentTag::Span(
            SpanTag::empty().with_actual_text(Some(source)),
        ));
        surface.set_stroke(None);
        surface.set_fill(Some(Fill {
            paint: KColor::new(0, 0, 0).into(),
            opacity: NormalizedF32::ONE,
            rule: FillRule::NonZero,
        }));
        surface.push_transform(&Transform::from_row(
            sx as f32,
            0.0,
            0.0,
            1.0,
            b.x0 as f32,
            y_base as f32,
        ));
        surface.draw_glyphs(
            KPoint::from_xy(0.0, 0.0),
            &glyphs,
            font,
            source,
            font_size as f32,
            false,
        );
        surface.pop();
        surface.end_tagged();
        self.semantic_tags.push((source.to_string(), tag_id));
        Ok(())
    }

    fn draw_content(
        &mut self,
        surface: &mut Surface<'_>,
        node: &DrawNode,
        dev_xf: Affine,
    ) -> Result<()> {
        let radius = node
            .effects
            .iter()
            .filter_map(|e| e.soft_edge)
            .fold(0.0, f64::max);
        if radius > 0.0 {
            return self.draw_rasterized_subject(surface, node, dev_xf, true);
        }
        if node.hint["surface3d"].is_object() {
            return self.draw_rasterized_subject(surface, node, dev_xf, false);
        }
        self.draw_raw_content(surface, node, dev_xf)
    }

    fn draw_rasterized_subject(
        &mut self,
        surface: &mut Surface<'_>,
        node: &DrawNode,
        dev_xf: Affine,
        soft_edge_only: bool,
    ) -> Result<()> {
        let density = crate::portable_svg::max_scale(dev_xf);
        if !density.is_finite() || density <= 0.0 {
            return Ok(());
        }
        let b = if !soft_edge_only && node.hint["surface3d"].is_object() {
            crate::surface3d::mesh(node)
                .map(|m| crate::surface3d::rect(m.bounds))
                .unwrap_or_else(|| node.local_bounds())
        } else {
            node.local_bounds()
        };
        if b.width() <= 0.0 || b.height() <= 0.0 {
            return Ok(());
        }
        let w = (b.width() * density).ceil().max(1.0) as u32;
        let h = (b.height() * density).ceil().max(1.0) as u32;
        self.effect_pixels += w as u64 * h as u64;
        let budget = crate::active_max_pixels();
        if self.effect_pixels > budget {
            return Err(error(format!("PDF local effects exceed the {budget}-pixel budget")));
        }
        let mut local = node.clone();
        local.transform = Affine::IDENTITY;
        local.opacity = 1.0;
        local.semantic = None;
        if soft_edge_only {
            local.effects.retain(|e| e.soft_edge.is_some());
        } else {
            local.effects.clear();
        }
        let tile_list = DisplayList {
            nodes: vec![local],
            ..self.list.clone()
        };
        let mut raster = crate::raster::PreparedRaster::new(tile_list)?;
        let step = 1024u32;
        for y in (0..h).step_by(step as usize) {
            for x in (0..w).step_by(step as usize) {
                let tw = (w - x).min(step);
                let th = (h - y).min(step);
                let r = Rect::new(
                    b.x0 + x as f64 / density,
                    b.y0 + y as f64 / density,
                    b.x0 + (x + tw) as f64 / density,
                    b.y0 + (y + th) as f64 / density,
                );
                let frame = raster.render_region(r, tw, th)?;
                let img = krilla_image_from_rgba(tw, th, &frame.rgba, true)?;
                self.draw_image_rect(surface, img, r);
            }
        }
        Ok(())
    }

    fn draw_pdf_gradient_fill(
        &mut self,
        surface: &mut Surface<'_>,
        node: &DrawNode,
        dev_xf: Affine,
    ) -> Result<()> {
        let mut local = node.clone();
        local.transform = Affine::IDENTITY;
        local.opacity = 1.0;
        local.effects.clear();
        local.semantic = None;
        if let DrawKind::Path { stroke, .. } = &mut local.kind {
            *stroke = None;
        }
        let density = crate::portable_svg::max_scale(dev_xf);
        if !density.is_finite() || density <= 0.0 {
            return Ok(());
        }
        let b = local.local_bounds();
        let b = Rect::new(
            (b.x0 * density + 1e-5).floor() / density,
            (b.y0 * density + 1e-5).floor() / density,
            (b.x1 * density - 1e-5).ceil() / density,
            (b.y1 * density - 1e-5).ceil() / density,
        );
        if b.width() <= 0.0 || b.height() <= 0.0 {
            return Ok(());
        }
        let (w, h) = crate::raster_dimensions(b.width(), b.height(), density * 25.4, "png")?;
        self.effect_pixels += w as u64 * h as u64;
        let budget = crate::active_max_pixels();
        if self.effect_pixels > budget {
            return Err(error(format!(
                "PDF local fills/effects exceed the {budget}-pixel budget",
            )));
        }
        let tile_list = DisplayList {
            nodes: vec![local],
            ..self.list.clone()
        };
        let mut raster = crate::raster::PreparedRaster::new(tile_list)?;
        for y in (0..h).step_by(4096) {
            for x in (0..w).step_by(4096) {
                let tw = (w - x).min(4096);
                let th = (h - y).min(4096);
                let r = Rect::new(
                    b.x0 + x as f64 / density,
                    b.y0 + y as f64 / density,
                    b.x0 + (x + tw) as f64 / density,
                    b.y0 + (y + th) as f64 / density,
                );
                let frame = raster.render_region(r, tw, th)?;
                let img = krilla_image_from_rgba(tw, th, &frame.rgba, true)?;
                self.draw_image_rect(surface, img, r);
            }
        }
        Ok(())
    }

    fn build_fill(
        &mut self,
        surface: &mut Surface<'_>,
        paint: &Paint,
        even_odd: bool,
        dev_xf: Affine,
    ) -> Result<Option<Fill>> {
        let rule = if even_odd {
            FillRule::EvenOdd
        } else {
            FillRule::NonZero
        };
        match paint {
            Paint::None => Ok(None),
            Paint::Solid { rgba } => {
                if rgba[3] <= 0.0 {
                    return Ok(None);
                }
                let (c, a) = to_kcolor(*rgba);
                Ok(Some(Fill {
                    paint: c.into(),
                    opacity: a,
                    rule,
                }))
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
                let g = LinearGradient {
                    x1: start[0] as f32,
                    y1: start[1] as f32,
                    x2: end[0] as f32,
                    y2: end[1] as f32,
                    transform: to_transform(*transform),
                    spread_method: to_spread(spread),
                    stops: to_kstops(stops),
                    anti_alias: false,
                };
                Ok(Some(Fill {
                    paint: KPaint::from(g),
                    opacity: NormalizedF32::ONE,
                    rule,
                }))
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
                    let (c, a) = to_kcolor(stops.last().unwrap().rgba);
                    return Ok(Some(Fill {
                        paint: c.into(),
                        opacity: a,
                        rule,
                    }));
                }
                let g = RadialGradient {
                    fx: focal[0] as f32,
                    fy: focal[1] as f32,
                    fr: 0.0,
                    cx: center[0] as f32,
                    cy: center[1] as f32,
                    cr: *radius as f32,
                    transform: to_transform(*transform),
                    spread_method: to_spread(spread),
                    stops: to_kstops(stops),
                    anti_alias: false,
                };
                Ok(Some(Fill {
                    paint: KPaint::from(g),
                    opacity: NormalizedF32::ONE,
                    rule,
                }))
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
                let mut sb = surface.stream_builder();
                let mut pat_surface = sb.surface();
                let pat_xf = dev_xf * *transform;
                for n in nodes {
                    self.draw_node(&mut pat_surface, n, pat_xf)?;
                }
                pat_surface.finish();
                let stream = sb.finish();
                let pat = Pattern {
                    stream,
                    transform: to_transform(*transform),
                    width: *width as f32,
                    height: *height as f32,
                };
                Ok(Some(Fill {
                    paint: KPaint::from(pat),
                    opacity: NormalizedF32::ONE,
                    rule,
                }))
            }
            Paint::Conic { .. } => Ok(None),
        }
    }

    fn draw_raw_content(
        &mut self,
        surface: &mut Surface<'_>,
        node: &DrawNode,
        dev_xf: Affine,
    ) -> Result<()> {
        match &node.kind {
            DrawKind::Group {
                children,
                clip,
                mask,
            } => {
                let mut clipped = false;
                if let Some(c) = clip {
                    if let Some(kp) = to_kpath(&c.path) {
                        let rule = if c.even_odd {
                            FillRule::EvenOdd
                        } else {
                            FillRule::NonZero
                        };
                        surface.push_clip_path(&kp, &rule);
                        clipped = true;
                    }
                }
                let mut masked = false;
                if let Some(m) = mask {
                    let mut sb = surface.stream_builder();
                    let mut mask_surface = sb.surface();
                    self.draw_node(&mut mask_surface, &m.node, dev_xf)?;
                    mask_surface.finish();
                    let stream = sb.finish();
                    let mt = if m.luminance {
                        MaskType::Luminosity
                    } else {
                        MaskType::Alpha
                    };
                    surface.push_mask(KrillaMask::new(stream, mt));
                    masked = true;
                }
                let res = (|| -> Result<()> {
                    if node.hint["animationRevealWrapper"] == true && children.len() == 1 {
                        let pushed = children[0].transform != Affine::IDENTITY;
                        if pushed {
                            surface.push_transform(&to_transform(children[0].transform));
                        }
                        let r = self.draw_content(surface, &children[0], dev_xf * children[0].transform);
                        if pushed {
                            surface.pop();
                        }
                        r?;
                    } else {
                        for child in children {
                            self.draw_node(surface, child, dev_xf)?;
                        }
                    }
                    Ok(())
                })();
                if masked {
                    surface.pop();
                }
                if clipped {
                    surface.pop();
                }
                res?;
            }
            DrawKind::Path {
                path,
                fill,
                stroke,
                even_odd,
            } => {
                fn has_gradient(p: &Paint) -> bool {
                    match p {
                        Paint::Linear { .. } | Paint::Radial { .. } | Paint::Conic { .. } => true,
                        Paint::Pattern { nodes, .. } => nodes.iter().any(
                            |n| matches!(&n.kind, DrawKind::Path { fill, .. } if has_gradient(fill)),
                        ),
                        _ => false,
                    }
                }
                let local_pdf = match fill {
                    Paint::Conic { .. } => true,
                    Paint::Linear { spread, .. } => spread != "pad",
                    Paint::Radial { spread, stops, .. } => {
                        spread != "pad"
                            || stops
                                .windows(2)
                                .any(|s| s[0].offset == s[1].offset && s[0].rgba != s[1].rgba)
                    }
                    Paint::Pattern { .. } => has_gradient(fill),
                    _ => false,
                };
                if let Some(kp) = to_kpath(path) {
                    if local_pdf {
                        self.draw_pdf_gradient_fill(surface, node, dev_xf)?;
                    } else if let Paint::Pattern {
                        nodes, transform, ..
                    } = fill
                    {
                        if nodes.len() == 1 && image_pattern(&nodes[0]) {
                            let rule = if *even_odd {
                                FillRule::EvenOdd
                            } else {
                                FillRule::NonZero
                            };
                            surface.push_clip_path(&kp, &rule);
                            let pushed = *transform != Affine::IDENTITY;
                            if pushed {
                                surface.push_transform(&to_transform(*transform));
                            }
                            self.draw_node(surface, &nodes[0], dev_xf * *transform)?;
                            if pushed {
                                surface.pop();
                            }
                            surface.pop();
                        } else if let Some(f) = self.build_fill(surface, fill, *even_odd, dev_xf)? {
                            surface.set_stroke(None);
                            surface.set_fill(Some(f));
                            surface.draw_path(&kp);
                        }
                    } else if let Some(f) = self.build_fill(surface, fill, *even_odd, dev_xf)? {
                        surface.set_stroke(None);
                        surface.set_fill(Some(f));
                        surface.draw_path(&kp);
                    }

                    if let Some(st) = stroke {
                        if st.width > 0.0 && st.rgba[3] > 0.0 {
                            let (c, a) = to_kcolor(st.rgba);
                            let dash = if !st.dash.is_empty() {
                                Some(StrokeDash {
                                    array: st.dash.iter().map(|&v| v as f32).collect(),
                                    offset: st.offset as f32,
                                })
                            } else {
                                None
                            };
                            let ks = KStroke {
                                paint: c.into(),
                                width: st.width as f32,
                                miter_limit: st.miter as f32,
                                line_cap: match st.cap.as_str() {
                                    "round" => LineCap::Round,
                                    "square" => LineCap::Square,
                                    _ => LineCap::Butt,
                                },
                                line_join: match st.join.as_str() {
                                    "round" => LineJoin::Round,
                                    "bevel" => LineJoin::Bevel,
                                    _ => LineJoin::Miter,
                                },
                                opacity: a,
                                dash,
                            };
                            surface.set_fill(None);
                            surface.set_stroke(Some(ks));
                            surface.draw_path(&kp);
                        }
                    }
                }
            }
            DrawKind::Glyphs {
                resource,
                text,
                size,
                glyphs,
                outlines,
                color: rgba,
                ..
            } => {
                if rgba[3] <= 0.0 {
                    return Ok(());
                }
                let (c, a) = to_kcolor(*rgba);
                let fill = Fill {
                    paint: c.into(),
                    opacity: a,
                    rule: FillRule::NonZero,
                };
                if self.semantic_depth == 0 && !glyphs.is_empty() {
                    if let Ok((font, font_bytes, font_idx)) = self.font_for(resource) {
                        let face = ttf_parser::Face::parse(&font_bytes, font_idx).ok();
                        let upem = face
                            .as_ref()
                            .map(|f| f.units_per_em().max(1) as f64)
                            .unwrap_or(1000.0);
                        let start_x = glyphs[0].x;
                        let start_y = glyphs[0].y;
                        let inv_size = 1.0 / size.max(1e-6);
                        let mut k_glyphs = Vec::with_capacity(glyphs.len());
                        let mut cur_x = start_x;
                        for (i, g) in glyphs.iter().enumerate() {
                            let x_off = g.x - cur_x;
                            let next_x = glyphs.get(i + 1).map(|ng| ng.x);
                            let x_adv = if let Some(nx) = next_x {
                                (nx - g.x).max(0.0)
                            } else {
                                face.as_ref()
                                    .and_then(|f| f.glyph_hor_advance(ttf_parser::GlyphId(g.id)))
                                    .map(|a| a as f64 / upem * *size)
                                    .unwrap_or(0.0)
                            };
                            k_glyphs.push(KrillaGlyph::new(
                                GlyphId::new(g.id as u32),
                                (x_adv * inv_size) as f32,
                                (x_off * inv_size) as f32,
                                (-(g.y - start_y) * inv_size) as f32,
                                0.0,
                                g.source.clone(),
                                None,
                            ));
                            cur_x = g.x + x_adv;
                        }
                        surface.set_stroke(None);
                        surface.set_fill(Some(fill));
                        surface.draw_glyphs(
                            KPoint::from_xy(start_x as f32, start_y as f32),
                            &k_glyphs,
                            font,
                            text,
                            *size as f32,
                            false,
                        );
                        return Ok(());
                    }
                }
                surface.set_stroke(None);
                surface.set_fill(Some(fill));
                for outline in outlines {
                    if let Some(kp) = to_kpath(outline) {
                        surface.draw_path(&kp);
                    }
                }
            }
            DrawKind::Image {
                resource,
                rect,
                nearest,
            } => {
                let map = if *nearest {
                    &self.images_nearest
                } else {
                    &self.images_linear
                };
                let img = map
                    .get(resource)
                    .ok_or_else(|| pdf_error("Missing PDF image"))?
                    .clone();
                self.draw_image_rect(surface, img, *rect);
            }
        }
        Ok(())
    }
}

pub fn render(list: &DisplayList, dpi: f64) -> Result<Vec<u8>> {
    let width_pt = (list.width * PT_PER_MM) as f32;
    let height_pt = (list.height * PT_PER_MM) as f32;
    let settings = PageSettings::from_wh(width_pt, height_pt)
        .ok_or_else(|| pdf_error("Invalid PDF page dimensions"))?;

    let (mut painter, originals) = PdfPainter::new(list)?;
    let mut doc = KrillaDocument::new();
    let mut page = doc.start_page_with(settings);
    let mut surface = page.surface();
    surface.push_transform(&Transform::from_scale(PT_PER_MM as f32, PT_PER_MM as f32));
    let px_per_mm = dpi / 25.4;
    let base_dev_xf = Affine::scale(px_per_mm);
    let draw_res = (|| -> Result<()> {
        for node in &list.nodes {
            painter.draw_node(&mut surface, node, base_dev_xf)?;
        }
        Ok(())
    })();
    surface.pop();
    surface.finish();
    page.finish();
    draw_res?;

    let has_semantics = !painter.semantic_tags.is_empty();
    if has_semantics {
        let mut tree = TagTree::new();
        for (source, id) in painter.semantic_tags {
            let mut group = TagGroup::new(Tag::Span.with_actual_text(Some(source)));
            group.push(id);
            tree.push(group);
        }
        doc.set_tag_tree(tree);
    }

    let bytes = doc
        .finish()
        .map_err(|e| pdf_error(format!("krilla finish failed: {e:?}")))?;

    let has_fonts = !painter.fonts.is_empty() || painter.semantic_font.is_some();
    if originals.is_empty() && !has_semantics && !has_fonts {
        return Ok(bytes);
    }

    let mut lopdf_doc = Document::load_mem(&bytes).map_err(pdf_error)?;
    if !originals.is_empty() {
        patch_images(&mut lopdf_doc, originals)?;
    }
    if has_semantics {
        patch_semantic_invisible_text(&mut lopdf_doc)?;
    }
    if has_fonts {
        normalize_tounicode_cmaps(&mut lopdf_doc)?;
    }
    let mut out = Vec::new();
    lopdf_doc.save_to(&mut out).map_err(pdf_error)?;
    Ok(out)
}

fn patch_images(doc: &mut Document, images: Vec<OriginalImage>) -> Result<()> {
    for image in images {
        let ids: Vec<_> = doc
            .objects
            .iter()
            .filter_map(|(id, o)| {
                let s = o.as_stream().ok()?;
                if s.dict.get(b"Subtype").ok()?.as_name().ok() != Some(b"Image") {
                    return None;
                }
                if s.dict.get(b"Width").ok()?.as_i64().ok() != Some(7)
                    || s.dict.get(b"Height").ok()?.as_i64().ok() != Some(5)
                    || s.dict.get(b"BitsPerComponent").ok()?.as_i64().ok() != Some(8)
                {
                    return None;
                }
                let bytes = s
                    .decompressed_content()
                    .unwrap_or_else(|_| s.content.clone());
                (bytes == image.marker).then_some(*id)
            })
            .collect();
        for id in ids {
            let mut dict = dictionary! {
                "Type" => "XObject",
                "Subtype" => "Image",
                "Width" => image.width as i64,
                "Height" => image.height as i64,
                "BitsPerComponent" => 16,
                "ColorSpace" => if image.channels == 1 { "DeviceGray" } else { "DeviceRGB" }
            };
            if let Some(alpha) = &image.alpha {
                let mut s = Stream::new(
                    dictionary! {
                        "Type" => "XObject",
                        "Subtype" => "Image",
                        "Width" => image.width as i64,
                        "Height" => image.height as i64,
                        "BitsPerComponent" => 16,
                        "ColorSpace" => "DeviceGray"
                    },
                    alpha.clone(),
                );
                s.compress().map_err(pdf_error)?;
                dict.set("SMask", doc.add_object(s));
            }
            let mut stream = Stream::new(dict, image.color.clone());
            stream.compress().map_err(pdf_error)?;
            doc.objects.insert(id, Object::Stream(stream));
        }
    }
    Ok(())
}

fn decode_pdf_text_str(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xfe && bytes[1] == 0xff {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|p| u16::from_be_bytes([p[0], p[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        bytes.iter().map(|&b| b as char).collect()
    }
}

/// Make formula/semantic fallback glyphs invisible (Tr 3 ... Tr 0) inside marked
/// ActualText spans, and normalize ActualText entries to UTF-16BE with BOM for
/// consistent PDF consumer compatibility.
fn patch_semantic_invisible_text(doc: &mut Document) -> Result<()> {
    let mut stream_ids: Vec<lopdf::ObjectId> = doc
        .get_pages()
        .values()
        .flat_map(|id| doc.get_page_contents(*id))
        .collect();
    for (id, obj) in &doc.objects {
        if let Ok(s) = obj.as_stream() {
            if s.dict.get(b"Subtype").ok().and_then(|o| o.as_name().ok()) == Some(b"Form") {
                stream_ids.push(*id);
            }
        }
    }
    stream_ids.sort_unstable();
    stream_ids.dedup();

    for id in stream_ids {
        let Some(Object::Stream(s)) = doc.objects.get_mut(&id) else {
            continue;
        };
        let bytes = s
            .decompressed_content()
            .unwrap_or_else(|_| s.content.clone());
        let Ok(content) = Content::decode(&bytes) else {
            continue;
        };
        let mut depth = Vec::new();
        let mut changed = false;
        let mut ops = Vec::with_capacity(content.operations.len() + 8);
        for mut op in content.operations {
            if op.operator == "BDC" || op.operator == "BMC" {
                let mut is_semantic = false;
                if let Some(Object::Dictionary(d)) = op.operands.get_mut(1) {
                    if let Ok(actual_bytes) = d.get(b"ActualText").and_then(|o| o.as_str()) {
                        is_semantic = true;
                        let text = decode_pdf_text_str(actual_bytes);
                        d.set("ActualText", utf16(&text));
                        changed = true;
                    }
                }
                depth.push(is_semantic);
            }
            let invisible = depth.iter().any(|&v| v);
            if invisible && matches!(op.operator.as_str(), "Tj" | "TJ" | "'" | "\"") {
                ops.push(Operation::new("Tr", vec![3.into()]));
                ops.push(op);
                ops.push(Operation::new("Tr", vec![0.into()]));
                changed = true;
            } else {
                if op.operator == "EMC" {
                    depth.pop();
                }
                ops.push(op);
            }
        }
        if changed {
            s.set_plain_content(Content { operations: ops }.encode().map_err(pdf_error)?);
            s.compress().map_err(pdf_error)?;
        }
    }
    Ok(())
}

/// Remove optional default CMap header entries (`/CMapVersion 1 def`, `/WMode 0 def`)
/// so strict PDF parsers (including lopdf) decode ToUnicode CMaps cleanly.
fn normalize_tounicode_cmaps(doc: &mut Document) -> Result<()> {
    let mut cmap_ids = Vec::new();
    for obj in doc.objects.values() {
        if let Ok(d) = obj.as_dict() {
            if let Ok(r) = d.get(b"ToUnicode").and_then(Object::as_reference) {
                cmap_ids.push(r);
            }
        }
    }
    cmap_ids.sort_unstable();
    cmap_ids.dedup();
    for id in cmap_ids {
        let Some(Object::Stream(s)) = doc.objects.get_mut(&id) else {
            continue;
        };
        let bytes = s
            .decompressed_content()
            .unwrap_or_else(|_| s.content.clone());
        if let Ok(text) = std::str::from_utf8(&bytes) {
            if text.contains("/CMapVersion") || text.contains("/WMode") {
                let cleaned: String = text
                    .lines()
                    .filter(|l| {
                        let t = l.trim();
                        !t.starts_with("/CMapVersion ") && !t.starts_with("/WMode ")
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                s.set_plain_content(cleaned.into_bytes());
                s.compress().map_err(pdf_error)?;
            }
        }
    }
    Ok(())
}

pub fn merge(pages: Vec<Vec<u8>>) -> Result<Vec<u8>> {
    if pages.len() == 1 {
        return Ok(pages.into_iter().next().unwrap());
    }
    let mut result = Document::with_version("1.7");
    let pages_id = result.new_object_id();
    let structure_id = result.new_object_id();
    let mut structure_kids = vec![];
    let mut parent_numbers = vec![];
    let mut parent_offset = 0i64;
    let mut kids = vec![];
    for bytes in pages {
        let mut doc = Document::load_mem(&bytes).map_err(pdf_error)?;
        doc.renumber_objects_with(result.max_id + 1);
        if let Some(root) = doc
            .catalog()
            .ok()
            .and_then(|c| c.get(b"StructTreeRoot").ok())
            .and_then(|o| doc.dereference(o).ok())
            .and_then(|(_, o)| o.as_dict().ok())
            .cloned()
        {
            if let Ok(k) = root.get(b"K") {
                let children = match k {
                    Object::Array(a) => a.clone(),
                    other => vec![other.clone()],
                };
                for child in children {
                    if let Ok(id) = child.as_reference() {
                        if let Ok(d) = doc.get_object_mut(id).and_then(Object::as_dict_mut) {
                            d.set("P", structure_id);
                        }
                    }
                    structure_kids.push(child);
                }
            }
            fn numbers(doc: &Document, node: &Object, output: &mut Vec<Object>) {
                if let Ok((_, Object::Dictionary(d))) = doc.dereference(node) {
                    if let Ok(a) = d.get(b"Nums").and_then(Object::as_array) {
                        output.extend(a.iter().cloned());
                    }
                    if let Ok(a) = d.get(b"Kids").and_then(Object::as_array) {
                        for child in a {
                            numbers(doc, child, output);
                        }
                    }
                }
            }
            let mut entries = vec![];
            if let Ok(tree) = root.get(b"ParentTree") {
                numbers(&doc, tree, &mut entries);
            }
            let mut next = parent_offset;
            for pair in entries.chunks_exact_mut(2) {
                let key = pair[0].as_i64().map_err(pdf_error)? + parent_offset;
                pair[0] = key.into();
                next = next.max(key + 1);
            }
            for object in doc.objects.values_mut() {
                let dictionary = match object {
                    Object::Dictionary(d) => Some(d),
                    Object::Stream(s) => Some(&mut s.dict),
                    _ => None,
                };
                if let Some(d) = dictionary {
                    for key in [b"StructParents".as_slice(), b"StructParent".as_slice()] {
                        if let Ok(n) = d.get(key).and_then(Object::as_i64) {
                            d.set(key, n + parent_offset);
                        }
                    }
                }
            }
            parent_numbers.extend(entries);
            parent_offset = next;
        }
        let page_ids = doc.get_pages();
        for id in page_ids.values() {
            doc.get_object_mut(*id)
                .map_err(pdf_error)?
                .as_dict_mut()
                .map_err(pdf_error)?
                .set("Parent", pages_id);
            kids.push(Object::Reference(*id));
        }
        result.max_id = doc.max_id;
        result.objects.extend(doc.objects);
    }
    result.objects.insert(
        pages_id,
        dictionary! {"Type"=>"Pages","Count"=>kids.len() as i64,"Kids"=>kids}.into(),
    );
    let mut catalog = dictionary! {"Type"=>"Catalog","Pages"=>pages_id};
    if !structure_kids.is_empty() {
        let parent_tree = result.add_object(dictionary! {"Nums"=>parent_numbers});
        result.objects.insert(
            structure_id,
            dictionary! {
                "Type" => "StructTreeRoot",
                "K" => structure_kids,
                "ParentTree" => parent_tree,
                "ParentTreeNextKey" => parent_offset
            }
            .into(),
        );
        catalog.set("StructTreeRoot", structure_id);
        catalog.set("MarkInfo", dictionary! {"Marked"=>true});
    }
    let catalog = result.add_object(catalog);
    result.trailer.set("Root", catalog);
    let mut bytes = vec![];
    result.save_to(&mut bytes).map_err(pdf_error)?;
    Ok(bytes)
}
