use std::collections::HashMap;
use std::time::Instant;

use krilla::color::rgb;
use krilla::geom::{Path, PathBuilder, Size, Transform};
use krilla::image::Image as KrillaImage;
use krilla::num::NormalizedF32;
use krilla::page::PageSettings;
use krilla::paint::{
    Fill, FillRule, LineCap, LineJoin, LinearGradient, Paint as KrillaPaint, RadialGradient,
    SpreadMethod, Stop as KrillaStop, Stroke as KrillaStroke, StrokeDash, SweepGradient,
};
use krilla::surface::Surface;
use krilla::{Data, Document};
use kurbo::{Affine, BezPath, PathEl};
use laymesh_render::display_list::{DisplayList, DrawKind, DrawNode, Paint, Resource, Stroke};

const MM_TO_PT: f32 = 72.0 / 25.4;

pub struct PdfBenchmarkResult {
    pub export_ms: f64,
    pub bytes: Vec<u8>,
}

fn to_transform(a: Affine) -> Transform {
    let c = a.as_coeffs();
    Transform::from_row(
        c[0] as f32,
        c[1] as f32,
        c[2] as f32,
        c[3] as f32,
        c[4] as f32,
        c[5] as f32,
    )
}

fn to_path(bp: &BezPath) -> Option<Path> {
    let mut pb = PathBuilder::new();
    for el in bp.elements() {
        match *el {
            PathEl::MoveTo(p) => pb.move_to(p.x as f32, p.y as f32),
            PathEl::LineTo(p) => pb.line_to(p.x as f32, p.y as f32),
            PathEl::QuadTo(p1, p2) => pb.quad_to(p1.x as f32, p1.y as f32, p2.x as f32, p2.y as f32),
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

fn to_rgb(rgba: [f64; 4]) -> (rgb::Color, NormalizedF32) {
    let r = (rgba[0].clamp(0.0, 1.0) * 255.0).round() as u8;
    let g = (rgba[1].clamp(0.0, 1.0) * 255.0).round() as u8;
    let b = (rgba[2].clamp(0.0, 1.0) * 255.0).round() as u8;
    let a = NormalizedF32::new(rgba[3].clamp(0.0, 1.0) as f32).unwrap_or(NormalizedF32::ONE);
    (rgb::Color::new(r, g, b), a)
}

fn to_spread(s: &str) -> SpreadMethod {
    match s {
        "repeat" => SpreadMethod::Repeat,
        "reflect" => SpreadMethod::Reflect,
        _ => SpreadMethod::Pad,
    }
}

fn to_stops(stops: &[laymesh_render::display_list::Stop]) -> Vec<KrillaStop> {
    stops
        .iter()
        .map(|s| {
            let (color, opacity) = to_rgb(s.rgba);
            KrillaStop {
                offset: NormalizedF32::new(s.offset.clamp(0.0, 1.0) as f32)
                    .unwrap_or(NormalizedF32::ZERO),
                color: color.into(),
                opacity,
            }
        })
        .collect()
}

fn to_krilla_paint(paint: &Paint) -> Option<(KrillaPaint, NormalizedF32)> {
    match paint {
        Paint::None => None,
        Paint::Solid { rgba } => {
            if rgba[3] <= 0.0 {
                None
            } else {
                let (c, a) = to_rgb(*rgba);
                Some((c.into(), a))
            }
        }
        Paint::Linear {
            start,
            end,
            stops,
            transform,
            spread,
        } => {
            let g = LinearGradient {
                x1: start[0] as f32,
                y1: start[1] as f32,
                x2: end[0] as f32,
                y2: end[1] as f32,
                transform: to_transform(*transform),
                spread_method: to_spread(spread),
                stops: to_stops(stops),
                anti_alias: true,
            };
            Some((g.into(), NormalizedF32::ONE))
        }
        Paint::Radial {
            center,
            focal,
            radius,
            stops,
            transform,
            spread,
        } => {
            let g = RadialGradient {
                fx: focal[0] as f32,
                fy: focal[1] as f32,
                fr: 0.0,
                cx: center[0] as f32,
                cy: center[1] as f32,
                cr: *radius as f32,
                transform: to_transform(*transform),
                spread_method: to_spread(spread),
                stops: to_stops(stops),
                anti_alias: true,
            };
            Some((g.into(), NormalizedF32::ONE))
        }
        Paint::Conic {
            center,
            angle,
            stops,
            transform,
        } => {
            let start_rad = (*angle as f32).to_radians();
            let g = SweepGradient {
                cx: center[0] as f32,
                cy: center[1] as f32,
                start_angle: start_rad,
                end_angle: start_rad + std::f32::consts::TAU,
                transform: to_transform(*transform),
                spread_method: SpreadMethod::Pad,
                stops: to_stops(stops),
                anti_alias: true,
            };
            Some((g.into(), NormalizedF32::ONE))
        }
        Paint::Pattern { .. } => {
            Some((rgb::Color::new(148, 163, 184).into(), NormalizedF32::new(0.3).unwrap()))
        }
    }
}

fn to_krilla_stroke(s: &Stroke) -> Option<KrillaStroke> {
    if s.width <= 0.0 || s.rgba[3] <= 0.0 {
        return None;
    }
    let (c, a) = to_rgb(s.rgba);
    let line_cap = match s.cap.as_str() {
        "round" => LineCap::Round,
        "square" => LineCap::Square,
        _ => LineCap::Butt,
    };
    let line_join = match s.join.as_str() {
        "round" => LineJoin::Round,
        "bevel" => LineJoin::Bevel,
        _ => LineJoin::Miter,
    };
    let dash = if s.dash.is_empty() {
        None
    } else {
        Some(StrokeDash {
            array: s.dash.iter().map(|v| *v as f32).collect(),
            offset: s.offset as f32,
        })
    };
    Some(KrillaStroke {
        paint: c.into(),
        width: s.width as f32,
        miter_limit: s.miter as f32,
        line_cap,
        line_join,
        opacity: a,
        dash,
    })
}

fn decode_krilla_images(
    resources: &std::collections::BTreeMap<String, Resource>,
) -> HashMap<String, KrillaImage> {
    let mut out = HashMap::new();
    for (k, res) in resources {
        if !res.mime.starts_with("image/") {
            continue;
        }
        let img = if res.mime == "image/png" {
            KrillaImage::from_png(Data::from(res.data.as_ref().clone()), true).ok()
        } else if res.mime == "image/jpeg" {
            KrillaImage::from_jpeg(Data::from(res.data.as_ref().clone()), true).ok()
        } else {
            // Re-encode WebP/other to PNG for krilla
            image::load_from_memory(&res.data).ok().and_then(|dyn_img| {
                let mut buf = Vec::new();
                let mut cursor = std::io::Cursor::new(&mut buf);
                dyn_img.write_to(&mut cursor, image::ImageFormat::Png).ok()?;
                KrillaImage::from_png(Data::from(buf), true).ok()
            })
        };
        if let Some(i) = img {
            out.insert(k.clone(), i);
        }
    }
    out
}

fn draw_node_pdf(
    surface: &mut Surface<'_>,
    node: &DrawNode,
    images: &HashMap<String, KrillaImage>,
) {
    let pushed_xf = node.transform != Affine::IDENTITY;
    if pushed_xf {
        surface.push_transform(&to_transform(node.transform));
    }
    let pushed_op = node.opacity < 0.9999;
    if pushed_op {
        surface.push_opacity(
            NormalizedF32::new(node.opacity.clamp(0.0, 1.0) as f32).unwrap_or(NormalizedF32::ONE),
        );
    }

    match &node.kind {
        DrawKind::Group { children, clip, .. } => {
            let mut clipped = false;
            if let Some(c) = clip {
                if let Some(path) = to_path(&c.path) {
                    let rule = if c.even_odd {
                        FillRule::EvenOdd
                    } else {
                        FillRule::NonZero
                    };
                    surface.push_clip_path(&path, &rule);
                    clipped = true;
                }
            }
            for child in children {
                draw_node_pdf(surface, child, images);
            }
            if clipped {
                surface.pop();
            }
        }
        DrawKind::Path {
            path,
            fill,
            stroke,
            even_odd,
        } => {
            if let Some(kp) = to_path(path) {
                let rule = if *even_odd {
                    FillRule::EvenOdd
                } else {
                    FillRule::NonZero
                };
                if let Some((paint, opacity)) = to_krilla_paint(fill) {
                    surface.set_fill(Some(Fill {
                        paint,
                        opacity,
                        rule,
                    }));
                } else {
                    surface.set_fill(None);
                }
                surface.set_stroke(stroke.as_ref().and_then(to_krilla_stroke));
                surface.draw_path(&kp);
            }
        }
        DrawKind::Glyphs {
            outlines, color, ..
        } => {
            if color[3] > 0.0 {
                let (c, a) = to_rgb(*color);
                surface.set_fill(Some(Fill {
                    paint: c.into(),
                    opacity: a,
                    rule: FillRule::NonZero,
                }));
                surface.set_stroke(None);
                for o in outlines {
                    if let Some(kp) = to_path(o) {
                        surface.draw_path(&kp);
                    }
                }
            }
        }
        DrawKind::Image { resource, rect, .. } => {
            if let Some(img) = images.get(resource) {
                if let Some(sz) = Size::from_wh(rect.width() as f32, rect.height() as f32) {
                    surface.push_transform(&Transform::from_translate(
                        rect.x0 as f32,
                        rect.y0 as f32,
                    ));
                    surface.draw_image(img.clone(), sz);
                    surface.pop();
                }
            }
        }
    }

    if pushed_op {
        surface.pop();
    }
    if pushed_xf {
        surface.pop();
    }
}

pub fn export_krilla_pdf(dl: &DisplayList) -> Result<PdfBenchmarkResult, String> {
    let t0 = Instant::now();
    let w_pt = (dl.width as f32 * MM_TO_PT).max(1.0);
    let h_pt = (dl.height as f32 * MM_TO_PT).max(1.0);
    let images = decode_krilla_images(&dl.resources);

    let mut doc = Document::new();
    let mut page = doc.start_page_with(
        PageSettings::from_wh(w_pt, h_pt).ok_or_else(|| "invalid PDF page size".to_string())?,
    );
    let mut surface = page.surface();
    surface.push_transform(&Transform::from_scale(MM_TO_PT, MM_TO_PT));
    for node in &dl.nodes {
        draw_node_pdf(&mut surface, node, &images);
    }
    surface.pop();
    surface.finish();
    page.finish();

    let bytes = doc.finish().map_err(|e| format!("krilla finish: {e:?}"))?;
    Ok(PdfBenchmarkResult {
        export_ms: t0.elapsed().as_secs_f64() * 1000.0,
        bytes,
    })
}
