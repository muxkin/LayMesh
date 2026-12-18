//! Backend-independent drawing commands. No generated XML enters this layer.
use super::*;
use kurbo::{Affine, BezPath, Rect, Shape};
use laymesh_core::{model::FontAsset, text::PositionedGlyph};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DISPLAY_LIST_VERSION: u32 = 3;
pub fn supported_version(version: u32) -> bool {
    matches!(version, 1 | 2 | 3)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayList {
    #[serde(default, skip_serializing_if = "laymesh_core::media::Media::is_empty")]
    pub media: laymesh_core::media::Media,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_transition: Option<laymesh_core::page_transition::PageTransition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<laymesh_core::animation::Animation>,
    pub schema_version: u32,
    pub width: f64,
    pub height: f64,
    pub nodes: Vec<DrawNode>,
    pub resources: BTreeMap<String, Resource>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Resource {
    pub mime: String,
    pub data: std::sync::Arc<Vec<u8>>,
    pub font_index: Option<u32>,
    pub family: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawNode {
    pub name: String,
    pub transform: Affine,
    pub opacity: f64,
    pub effects: Vec<Effect>,
    pub semantic: Option<String>,
    pub hint: Json,
    pub kind: DrawKind,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DrawKind {
    Group {
        children: Vec<DrawNode>,
        clip: Option<Clip>,
        mask: Option<Mask>,
    },
    Path {
        path: BezPath,
        fill: Paint,
        stroke: Option<Stroke>,
        even_odd: bool,
    },
    Glyphs {
        resource: String,
        text: String,
        size: f64,
        glyphs: Vec<PositionedGlyph>,
        outlines: Vec<BezPath>,
        color: [f64; 4],
        family: String,
        weight: u16,
        italic: bool,
        width: f64,
        ascent: f64,
        descent: f64,
    },
    Image {
        resource: String,
        rect: Rect,
        nearest: bool,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clip {
    pub path: BezPath,
    pub even_odd: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mask {
    pub node: Box<DrawNode>,
    pub luminance: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Paint {
    None,
    Solid {
        rgba: [f64; 4],
    },
    Linear {
        start: [f64; 2],
        end: [f64; 2],
        stops: Vec<Stop>,
        transform: Affine,
        spread: String,
    },
    Radial {
        center: [f64; 2],
        focal: [f64; 2],
        radius: f64,
        stops: Vec<Stop>,
        transform: Affine,
        spread: String,
    },
    Conic {
        center: [f64; 2],
        angle: f64,
        stops: Vec<Stop>,
        transform: Affine,
    },
    Pattern {
        width: f64,
        height: f64,
        transform: Affine,
        nodes: Vec<DrawNode>,
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stop {
    pub offset: f64,
    pub rgba: [f64; 4],
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stroke {
    pub width: f64,
    pub rgba: [f64; 4],
    pub cap: String,
    pub join: String,
    pub miter: f64,
    pub dash: Vec<f64>,
    pub offset: f64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct Effect {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reflection: Option<Reflection>,
    #[serde(default, rename = "softEdge")]
    pub soft_edge: Option<f64>,
    pub inner: bool,
    pub blur: f64,
    pub spread: f64,
    pub offset: [f64; 2],
    pub rgba: [f64; 4],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(rename = "sourcePath")]
    pub source_path: Option<BezPath>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub knockout: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reflection {
    pub distance: f64,
    pub length: f64,
    pub opacity: f64,
    pub fade: f64,
}
pub(crate) fn rgba(s: &str) -> Result<[f64; 4]> {
    if s == "none" {
        return Ok([0.; 4]);
    }
    match laymesh_core::color::Color::parse(s) {
        Ok(color) => Ok(color.rgba),
        Err(message) => {
            // RaTeX color commands preserve CSS color names in formula items.
            let color: svgtypes::Color = s.parse().map_err(|_| error(message))?;
            Ok([
                color.red as f64 / 255.,
                color.green as f64 / 255.,
                color.blue as f64 / 255.,
                color.alpha as f64 / 255.,
            ])
        }
    }
}
impl DrawNode {
    pub fn new(kind: DrawKind) -> Self {
        Self {
            name: String::new(),
            transform: Affine::IDENTITY,
            opacity: 1.,
            effects: Vec::new(),
            semantic: None,
            hint: Json::Null,
            kind,
        }
    }
    pub fn group(children: Vec<Self>) -> Self {
        Self::new(DrawKind::Group {
            children,
            clip: None,
            mask: None,
        })
    }
    pub fn local_bounds(&self) -> Rect {
        if let Some(b) = self.hint["surface3d"]["bounds"].as_array() {
            if b.len() == 4 {
                return Rect::new(
                    b[0].as_f64().unwrap_or(0.),
                    b[1].as_f64().unwrap_or(0.),
                    b[2].as_f64().unwrap_or(0.),
                    b[3].as_f64().unwrap_or(0.),
                );
            }
        }
        self.source_bounds()
    }
    pub fn source_bounds(&self) -> Rect {
        match &self.kind {
            DrawKind::Group { children, clip, .. } => {
                let mut b = children
                    .iter()
                    .map(DrawNode::bounds)
                    .reduce(|a, b| a.union(b))
                    .unwrap_or(Rect::ZERO);
                if let Some(c) = clip {
                    b = b.intersect(c.path.bounding_box());
                }
                b
            }
            DrawKind::Path { path, stroke, .. } => {
                let b = path.bounding_box();
                if let Some(s) = stroke {
                    b.inflate(s.width * s.miter.max(1.), s.width * s.miter.max(1.))
                } else {
                    b
                }
            }
            DrawKind::Glyphs { outlines, .. } => outlines
                .iter()
                .map(Shape::bounding_box)
                .reduce(|a, b| a.union(b))
                .unwrap_or(Rect::ZERO),
            DrawKind::Image { rect, .. } => *rect,
        }
    }
    pub fn bounds(&self) -> Rect {
        let b = self.local_bounds();
        let mut result = b;
        for e in &self.effects {
            if let Some(r) = &e.reflection {
                let pad = 4. * e.blur;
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
            if e.soft_edge.is_some() {
                continue;
            }
            if !e.inner {
                let pad = 4. * e.blur + e.spread.abs();
                result =
                    result.union(b.inflate(pad, pad) + kurbo::Vec2::new(e.offset[0], e.offset[1]));
            }
        }
        self.transform.transform_rect_bbox(result)
    }
}
pub(crate) fn stroke(s: &Json) -> Result<Option<Stroke>> {
    let color = jstr(s, "color", "none");
    let width = jnum(s, "width", 0.);
    if color == "none" || width <= 0. {
        return Ok(None);
    }
    let mut color = rgba(color)?;
    color[3] *= jnum(s, "opacity", 1.);
    Ok(Some(Stroke {
        width,
        rgba: color,
        cap: jstr(s, "cap", "butt").into(),
        join: jstr(s, "join", "miter").into(),
        miter: jnum(s, "miterLimit", 4.),
        offset: jnum(s, "dashOffset", 0.),
        dash: s["dash"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Json::as_f64)
            .collect(),
    }))
}
pub(crate) fn stroke_from_spec(s: &StrokeSpec) -> Result<Option<Stroke>> {
    if s.color == "none" || s.width <= 0. {
        return Ok(None);
    }
    let mut color = rgba(&s.color)?;
    color[3] *= s.opacity;
    Ok(Some(Stroke {
        width: s.width,
        rgba: color,
        cap: s.cap.clone(),
        join: s.join.clone(),
        miter: s.miter_limit,
        offset: s.dash_offset,
        dash: s.dash.clone(),
    }))
}
fn resolved_scene_path(n: &SceneNode, transform: Affine) -> BezPath {
    let det = n.details();
    let has_recipe = det
        .and_then(|d| d.geometry_recipe.as_deref())
        .is_some_and(Json::is_object);
    let [a, b, c, d, _, _] = transform.as_coeffs();
    let magnification = ((a + d).hypot(b - c) + (a - d).hypot(b + c)) / 2.;
    if !has_recipe || magnification <= 1. + 1e-12 {
        return transform
            * BezPath::from_svg(det.and_then(|d| d.d.as_deref()).unwrap_or(""))
                .unwrap_or_default();
    }
    laymesh_core::geometry::resolved_path(&n.to_json(), transform)
}
pub(crate) fn path_node(
    path: BezPath,
    fill: Paint,
    stroke: Option<Stroke>,
    even_odd: bool,
) -> DrawNode {
    DrawNode::new(DrawKind::Path {
        path,
        fill,
        stroke,
        even_odd,
    })
}
pub(crate) fn solid(s: &str) -> Result<Paint> {
    if s == "none" {
        Ok(Paint::None)
    } else {
        Ok(Paint::Solid { rgba: rgba(s)? })
    }
}
#[derive(Clone, Copy)]
enum DrawProfile {
    Portable,
    Preview { object_selection: bool },
}
impl DrawProfile {
    fn is_preview(self) -> bool {
        !matches!(self, Self::Portable)
    }
    fn includes_anchor_hints(self) -> bool {
        match self {
            Self::Portable => false,
            Self::Preview { object_selection } => object_selection,
        }
    }
}
struct Builder<'a> {
    scene: &'a Scene,
    profile: DrawProfile,
    resources: BTreeMap<String, Resource>,
    font_resources: BTreeMap<String, String>,
}
impl Builder<'_> {
    fn resource(
        &mut self,
        mime: &str,
        bytes: impl Into<std::sync::Arc<Vec<u8>>>,
        font: Option<&FontAsset>,
    ) -> String {
        let bytes = bytes.into();
        let id = format!(
            "{}-{}",
            laymesh_core::asset_cache::digest(&bytes),
            font.map(|f| f.index).unwrap_or(0)
        );
        self.resources
            .entry(id.clone())
            .or_insert_with(|| Resource {
                mime: mime.into(),
                data: bytes,
                font_index: font.map(|f| f.index),
                family: font.map(|f| f.family.clone()),
            });
        id
    }
    fn paint_value(&mut self, p: Option<&PaintValue>, bbox: Rect) -> Result<Paint> {
        match p {
            None => Ok(Paint::None),
            Some(PaintValue::Solid(s)) => solid(s),
            Some(PaintValue::Complex(v)) => self.paint(v, bbox),
        }
    }
    fn paint(&mut self, p: &Json, bbox: Rect) -> Result<Paint> {
        let bbox = if let Some(b) = p["paintBox"].as_array().filter(|v| v.len() == 4) {
            Rect::new(
                b[0].as_f64().unwrap_or(bbox.x0),
                b[1].as_f64().unwrap_or(bbox.y0),
                b[0].as_f64().unwrap_or(bbox.x0) + b[2].as_f64().unwrap_or(bbox.width()),
                b[1].as_f64().unwrap_or(bbox.y0) + b[3].as_f64().unwrap_or(bbox.height()),
            )
        } else {
            bbox
        };
        if p["gradient"].is_object() {
            use laymesh_core::gradients::{self, Geometry};
            let g = gradients::from_json(p).map_err(error)?.resolve([
                bbox.x0,
                bbox.y0,
                bbox.width(),
                bbox.height(),
            ]);
            let mut range = g.range;
            let mut stops = g.stops;
            if !g.repeating {
                // Preserve outside-box interpolation by extending the gradient
                // geometry, not by clamping source positions before sampling.
                range = [range[0].min(0.), range[1].max(1.)];
                if matches!(g.geometry, Geometry::Radial { .. }) {
                    range = [0., range[1]];
                    stops = gradients::visible_stops(&stops, false, g.range, 0., range[1]);
                }
            }
            let span = (range[1] - range[0]).max(1e-12);
            let stops: Vec<Stop> = stops
                .into_iter()
                .map(|(offset, rgba)| Stop {
                    offset: ((offset - range[0]) / span).clamp(0., 1.),
                    rgba,
                })
                .collect();
            let spread = if g.repeating { "repeat" } else { "pad" }.to_string();
            return Ok(match g.geometry {
                Geometry::Linear { start, end } => {
                    let point = |t: f64| {
                        [
                            start[0] + (end[0] - start[0]) * t,
                            start[1] + (end[1] - start[1]) * t,
                        ]
                    };
                    Paint::Linear {
                        start: point(range[0]),
                        end: point(range[1]),
                        stops,
                        transform: Affine::IDENTITY,
                        spread,
                    }
                }
                Geometry::Conic { center, angle } => Paint::Conic {
                    center,
                    angle,
                    stops,
                    transform: Affine::IDENTITY,
                },
                Geometry::Radial { center, radii } => {
                    if radii[1] / radii[0] > 1e12 {
                        let extent = if g.repeating {
                            ((bbox.x0 - center[0]).abs().max((bbox.x1 - center[0]).abs())
                                / radii[0])
                                .max(1.)
                        } else {
                            range[1]
                        };
                        let original: Vec<_> = stops
                            .iter()
                            .map(|s| (s.offset * span + range[0], s.rgba))
                            .collect();
                        let half =
                            gradients::visible_stops(&original, g.repeating, range, 0., extent);
                        let mut mirrored: Vec<Stop> = half
                            .iter()
                            .rev()
                            .map(|&(t, rgba)| Stop {
                                offset: 0.5 - t / (2. * extent),
                                rgba,
                            })
                            .collect();
                        mirrored.extend(half.iter().map(|&(t, rgba)| Stop {
                            offset: 0.5 + t / (2. * extent),
                            rgba,
                        }));
                        return Ok(Paint::Linear {
                            start: [center[0] - radii[0] * extent, center[1]],
                            end: [center[0] + radii[0] * extent, center[1]],
                            stops: mirrored,
                            transform: Affine::IDENTITY,
                            spread: "pad".into(),
                        });
                    }

                    // Nonzero repeating radial origins are represented by a
                    // two-circle gradient, retaining the period's phase.
                    if g.repeating && range[0] != 0. {
                        let max_r = [bbox.x0, bbox.x1]
                            .into_iter()
                            .flat_map(|x| {
                                [bbox.y0, bbox.y1].map(|y| {
                                    ((x - center[0]) / radii[0]).hypot((y - center[1]) / radii[1])
                                })
                            })
                            .fold(1., f64::max);
                        let original: Vec<_> = stops
                            .iter()
                            .map(|s| (s.offset * span + range[0], s.rgba))
                            .collect();
                        let stops = gradients::visible_stops(&original, true, range, 0., max_r)
                            .into_iter()
                            .map(|(offset, rgba)| Stop {
                                offset: offset / max_r,
                                rgba,
                            })
                            .collect();
                        Paint::Radial {
                            center: [0., 0.],
                            focal: [0., 0.],
                            radius: max_r,
                            stops,
                            transform: Affine::translate((center[0], center[1]))
                                * Affine::scale_non_uniform(radii[0], radii[1]),
                            spread: "pad".into(),
                        }
                    } else {
                        Paint::Radial {
                            center: [0., 0.],
                            focal: [0., 0.],
                            radius: range[1],
                            stops,
                            transform: Affine::translate((center[0], center[1]))
                                * Affine::scale_non_uniform(radii[0], radii[1]),
                            spread,
                        }
                    }
                }
            });
        }
        if p["kind"] == "backgroundLayers" {
            let bg: laymesh_core::backgrounds::Background =
                serde_json::from_value(p["background"].clone())
                    .map_err(|e| error(e.to_string()))?;
            let w = bbox.width().max(1e-12);
            let h = bbox.height().max(1e-12);
            let b = Rect::new(0., 0., w, h);
            let mut nodes = vec![path_node(
                b.to_path(0.001),
                self.paint(&bg.color, b)?,
                None,
                false,
            )];
            for layer in bg.layers.iter().rev() {
                if layer.paint == "none" {
                    continue;
                }
                let Some(tile) = layer.layout(&bg.units, [0., 0., w, h]) else {
                    continue;
                };
                let mut source = layer.paint.clone();
                if source["kind"] == "imagePaint" {
                    source["fit"] = json!("stretch");
                }
                let rect = Rect::new(0., 0., tile.size[0], tile.size[1]);
                let paint = self.paint(&source, rect)?;
                let content = path_node(rect.to_path(0.001), paint, None, false);
                let paint = Paint::Pattern {
                    width: tile.period[0],
                    height: tile.period[1],
                    transform: Affine::translate((tile.origin[0], tile.origin[1])),
                    nodes: vec![content],
                };
                let clip = Rect::new(tile.clip[0], tile.clip[1], tile.clip[2], tile.clip[3]);
                if clip.width() > 0. && clip.height() > 0. {
                    nodes.push(path_node(clip.to_path(0.001), paint, None, false));
                }
            }
            return Ok(Paint::Pattern {
                width: w,
                height: h,
                transform: Affine::translate((bbox.x0, bbox.y0)),
                nodes,
            });
        }
        let computed = laymesh_core::css_values::gradient_box(
            p,
            [bbox.x0, bbox.y0, bbox.width(), bbox.height()],
        );
        let p = computed.as_ref();
        if p.is_null() {
            return Ok(Paint::None);
        }
        if let Some(s) = p.as_str() {
            return solid(s);
        }
        match jstr(p, "kind", "") {
            "hatch" | "pattern" => {
                let spacing = jnum(p, "spacing", 2.).max(0.001);
                let sw = jnum(p, "lineWidth", jnum(p, "line_width", 0.2));
                let c = jstr(p, "color", "#000000");
                let mut nodes = vec![path_node(
                    Rect::new(0., 0., spacing, spacing).to_path(0.001),
                    solid(jstr(p, "background", "none"))?,
                    None,
                    false,
                )];
                if jstr(p, "pattern", jstr(p, "style", "lines")) == "dots" {
                    nodes.push(path_node(
                        kurbo::Circle::new((spacing / 2., spacing / 2.), sw / 2.).to_path(0.001),
                        solid(c)?,
                        None,
                        false,
                    ));
                } else {
                    let mut path = BezPath::new();
                    for a in [-spacing, 0., spacing] {
                        path.move_to((a, spacing));
                        path.line_to((a + spacing, 0.));
                    }
                    if jstr(p, "pattern", jstr(p, "style", "lines")) == "cross" {
                        for a in [-spacing, 0., spacing] {
                            path.move_to((a, 0.));
                            path.line_to((a + spacing, spacing));
                        }
                    }
                    nodes.push(path_node(
                        path,
                        Paint::None,
                        stroke(&json!({"color":c,"width":sw}))?,
                        false,
                    ));
                }
                Ok(Paint::Pattern {
                    width: spacing,
                    height: spacing,
                    transform: Affine::rotate(jnum(p, "angle", 0.).to_radians()),
                    nodes,
                })
            }
            "imagePaint" | "image_paint" | "image_fill" => {
                let mut image = p.clone();
                image["kind"] = json!("image");
                image["width"] = json!(bbox.width());
                image["height"] = json!(bbox.height());
                image["intrinsicWidth"] = p["width"].clone();
                image["intrinsicHeight"] = p["height"].clone();
                let node = self.image(&image)?;
                Ok(Paint::Pattern {
                    width: bbox.width().max(1e-12),
                    height: bbox.height().max(1e-12),
                    transform: Affine::translate((bbox.x0, bbox.y0)),
                    nodes: vec![node],
                })
            }
            kind => {
                let stops = p["stops"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|s| {
                        let offset = s["at"].as_f64().or_else(|| s[0].as_f64()).unwrap_or(0.);
                        let mut rgba = rgba(
                            s["color"]
                                .as_str()
                                .or_else(|| s[1].as_str())
                                .unwrap_or("#000000"),
                        )?;
                        rgba[3] *= s["opacity"]
                            .as_f64()
                            .or_else(|| s[2].as_f64())
                            .unwrap_or(1.);
                        Ok(Stop { offset, rgba })
                    })
                    .collect::<Result<Vec<_>>>()?;
                let pb = p["paintBox"].as_array().map(|b| {
                    Rect::new(
                        b[0].as_f64().unwrap_or(0.),
                        b[1].as_f64().unwrap_or(0.),
                        b[0].as_f64().unwrap_or(0.) + b[2].as_f64().unwrap_or(1.),
                        b[1].as_f64().unwrap_or(0.) + b[3].as_f64().unwrap_or(1.),
                    )
                });
                let b = pb.unwrap_or(bbox);
                if matches!(kind, "conicGradient" | "conic_gradient") {
                    let c = pair(&p["center"], [0.5, 0.5]);
                    Ok(Paint::Conic {
                        center: [b.x0 + c[0] * b.width(), b.y0 + c[1] * b.height()],
                        angle: jnum(p, "angle", 0.).to_radians(),
                        stops,
                        transform: Affine::IDENTITY,
                    })
                } else if matches!(kind, "linearGradient" | "linear_gradient") {
                    let a = pair(&p["start"], [0., 0.]);
                    let z = pair(&p["end"], [1., 1.]);
                    Ok(Paint::Linear {
                        start: [b.x0 + a[0] * b.width(), b.y0 + a[1] * b.height()],
                        end: [b.x0 + z[0] * b.width(), b.y0 + z[1] * b.height()],
                        stops,
                        transform: Affine::IDENTITY,
                        spread: "pad".into(),
                    })
                } else {
                    let center = pair(&p["center"], [0.5, 0.5]);
                    if pb.is_some() {
                        let center = [b.x0 + center[0] * b.width(), b.y0 + center[1] * b.height()];
                        Ok(Paint::Radial {
                            center,
                            focal: center,
                            radius: jnum(p, "radius", 0.5) * b.width().max(b.height()),
                            stops,
                            transform: Affine::IDENTITY,
                            spread: "pad".into(),
                        })
                    } else {
                        let b = p["cssEllipseBox"]
                            .as_array()
                            .map(|v| {
                                Rect::new(
                                    v[0].as_f64().unwrap(),
                                    v[1].as_f64().unwrap(),
                                    v[0].as_f64().unwrap() + v[2].as_f64().unwrap(),
                                    v[1].as_f64().unwrap() + v[3].as_f64().unwrap(),
                                )
                            })
                            .unwrap_or(b);
                        Ok(Paint::Radial {
                            center,
                            focal: center,
                            radius: jnum(p, "radius", 0.5),
                            stops,
                            transform: Affine::translate((b.x0, b.y0))
                                * Affine::scale_non_uniform(b.width(), b.height()),
                            spread: "pad".into(),
                        })
                    }
                }
            }
        }
    }
    fn glyph(&mut self, n: &Json) -> Result<DrawNode> {
        self.glyph_run(
            jstr(n, "content", ""),
            jnum(n, "x", 0.),
            jnum(n, "baseline", 0.),
            jnum(n, "width", 0.),
            jnum(n, "fontWidth", 1.),
            jnum(n, "fontSize", 3.),
            jstr(n, "fontFamily", ""),
            jnum(n, "fontWeight", 400.) as u16,
            n["fontItalic"].as_bool().unwrap_or(false),
            jstr(n, "color", "#000000"),
        )
    }
    #[allow(clippy::too_many_arguments)]
    fn glyph_run(
        &mut self,
        content: &str,
        x: f64,
        baseline: f64,
        width: f64,
        stretch: f64,
        size: f64,
        key: &str,
        weight: u16,
        italic: bool,
        color: &str,
    ) -> Result<DrawNode> {
        use std::collections::HashMap;
        use std::sync::{Arc, LazyLock, Mutex};

        struct CachedGlyphRun {
            glyphs: Vec<PositionedGlyph>,
            outlines: Vec<BezPath>,
            ascent: f64,
            descent: f64,
        }
        static GLYPH_RUN_CACHE: LazyLock<
            Mutex<HashMap<(String, String, u64), Arc<CachedGlyphRun>>>,
        > = LazyLock::new(|| Mutex::new(HashMap::new()));
        static GLYPH_OUTLINE_CACHE: LazyLock<Mutex<HashMap<(String, u16), Arc<BezPath>>>> =
            LazyLock::new(|| Mutex::new(HashMap::new()));

        let font = self
            .scene
            .fonts
            .get(key)
            .ok_or_else(|| error(format!("缺少绘制字体：{key}")))?;
        let resource = if let Some(id) = self.font_resources.get(key) {
            id.clone()
        } else {
            let id = self.resource("font/ttf", font.data.clone(), Some(font));
            self.font_resources.insert(key.into(), id.clone());
            id
        };
        let text = content.to_owned();
        let run_key = (resource.clone(), text.clone(), size.to_bits());

        let cached_run = GLYPH_RUN_CACHE.lock().unwrap().get(&run_key).cloned();
        let run = if let Some(hit) = cached_run {
            hit
        } else {
            let face = ttf_parser::Face::parse(&font.data, font.index)
                .map_err(|_| error("无效绘制字体"))?;
            let glyphs = laymesh_core::text::shape_glyphs(font, &text, size);
            let scale = size / face.units_per_em() as f64;
            let mut outlines = Vec::with_capacity(glyphs.len());
            for g in &glyphs {
                let raw_key = (resource.clone(), g.id);
                let raw_outline = {
                    let guard = GLYPH_OUTLINE_CACHE.lock().unwrap();
                    guard.get(&raw_key).cloned()
                };
                let base_path = if let Some(p) = raw_outline {
                    p
                } else {
                    let mut outline = OutlinePath::default();
                    face.outline_glyph(ttf_parser::GlyphId(g.id), &mut outline);
                    let arc = Arc::new(outline.0);
                    let mut guard = GLYPH_OUTLINE_CACHE.lock().unwrap();
                    if guard.len() >= 16_384 {
                        guard.clear();
                    }
                    guard.insert(raw_key, Arc::clone(&arc));
                    arc
                };
                outlines
                    .push(Affine::new([scale, 0., 0., -scale, g.x, g.y]) * (*base_path).clone());
            }
            let arc = Arc::new(CachedGlyphRun {
                glyphs,
                outlines,
                ascent: face.ascender() as f64 * scale,
                descent: -(face.descender() as f64) * scale,
            });
            let mut guard = GLYPH_RUN_CACHE.lock().unwrap();
            if guard.len() >= 4096 {
                guard.clear();
            }
            guard.insert(run_key, Arc::clone(&arc));
            arc
        };

        let mut result = DrawNode::new(DrawKind::Glyphs {
            resource,
            text,
            size,
            glyphs: run.glyphs.clone(),
            outlines: run.outlines.clone(),
            color: rgba(color)?,
            family: font.family.clone(),
            weight,
            italic,
            width: width / stretch,
            ascent: run.ascent,
            descent: run.descent,
        });
        result.transform = Affine::translate((x, baseline));
        if stretch != 1. {
            result.transform *= Affine::scale_non_uniform(stretch, 1.);
            result.hint["fontWidth"] = json!(stretch);
        }
        Ok(result)
    }
    fn image(&mut self, n: &Json) -> Result<DrawNode> {
        // Isolate the selected source pixels before interpolation, so pixels
        // outside a crop cannot bleed into its visible boundary. Keep the
        // original source for editable DrawingML crop coordinates.
        if n["mime"] == "image/png" && n["crop"].is_object() && n["_pptxKeepSourceCrop"] != true {
            let c = &n["crop"];
            let asset = laymesh_core::assets::crop_asset(
                n,
                [
                    jnum(c, "x", 0.),
                    jnum(c, "y", 0.),
                    jnum(c, "width", 0.),
                    jnum(c, "height", 0.),
                ],
                "",
                Loc::default(),
            )?;
            let mut cropped = n.clone();
            cropped["crop"] = Json::Null;
            cropped["data"] = asset["data"].clone();
            cropped["rasterKey"] = asset["rasterKey"].clone();
            cropped["intrinsicWidth"] = asset["width"].clone();
            cropped["intrinsicHeight"] = asset["height"].clone();
            return self.image(&cropped);
        }
        let mime = jstr(n, "mime", "image/png");
        // Native previews already own normalized source pixels. Keep their
        // content key until preview_assets encodes the configured derivative;
        // a PNG encode/decode round trip here only duplicates that work.
        let cached_pixels = if self.profile.is_preview() && mime != "image/svg+xml" {
            n["rasterKey"]
                .as_str()
                .filter(|key| laymesh_core::asset_cache::pixels(key).is_some())
        } else {
            None
        };
        let data = if cached_pixels.is_some() {
            Vec::new()
        } else if jstr(n, "data", "").is_empty() {
            let key = n["rasterKey"]
                .as_str()
                .ok_or_else(|| error("缺少图片资源"))?;
            laymesh_core::asset_cache::png(key)?.as_ref().clone()
        } else {
            base64::engine::general_purpose::STANDARD
                .decode(jstr(n, "data", ""))
                .map_err(|e| error(e.to_string()))?
        };
        let w = jnum(n, "width", 0.);
        let h = jnum(n, "height", 0.);
        let iw = jnum(n, "intrinsicWidth", w).max(1e-12);
        let ih = jnum(n, "intrinsicHeight", h).max(1e-12);
        let c = &n["crop"];
        let cx = jnum(c, "x", 0.);
        let cy = jnum(c, "y", 0.);
        let cw = jnum(c, "width", iw).max(1e-12);
        let ch = jnum(c, "height", ih).max(1e-12);
        let fit = jstr(n, "fit", "contain");
        let scale = if fit == "cover" {
            (w / cw).max(h / ch)
        } else {
            (w / cw).min(h / ch)
        };
        let (sx, sy) = if fit == "stretch" {
            (w / cw, h / ch)
        } else {
            (scale, scale)
        };
        let tr = Affine::translate(((w - cw * sx) / 2. - cx * sx, (h - ch * sy) / 2. - cy * sy))
            * Affine::scale_non_uniform(sx, sy);
        let mut result = if mime == "image/svg+xml" {
            super::svg_import::import(&data, self.scene, &mut self.resources)?
        } else {
            let mut resource = if let Some(key) = cached_pixels {
                let id = format!("pixels-{key}");
                self.resources
                    .entry(id.clone())
                    .or_insert_with(|| Resource {
                        mime: mime.into(),
                        data: Default::default(),
                        font_index: None,
                        family: None,
                    });
                id
            } else {
                self.resource(mime, data, None)
            };
            if n["mediaId"].is_string() {
                let alias = format!(
                    "media-frame-{}",
                    laymesh_core::asset_cache::digest(
                        format!("{}/{resource}", jstr(n, "id", "")).as_bytes()
                    )
                );
                let mut original = self.resources[&resource].clone();
                if original.data.is_empty() {
                    if let Some(key) = cached_pixels {
                        original.data = laymesh_core::asset_cache::png(key)?;
                    }
                }
                self.resources.insert(alias.clone(), original);
                resource = alias;
            }
            let mut image = DrawNode::new(DrawKind::Image {
                resource,
                rect: Rect::new(0., 0., iw, ih),
                nearest: n["interpolation"] == "nearest",
            });
            if n["mediaId"].is_string() {
                image.hint = json!({"mediaId":n["mediaId"],"mediaCrop":n["mediaCrop"]});
            }
            image
        };
        result.transform = tr * result.transform;
        let radii = pair(&n["threeD"]["imageRadii"], [0.; 2]);
        if fit == "cover" || c.is_object() || radii.iter().any(|r| *r > 0.) {
            let visible = Rect::new(
                ((w - cw * sx) / 2.).max(0.),
                ((h - ch * sy) / 2.).max(0.),
                ((w + cw * sx) / 2.).min(w),
                ((h + ch * sy) / 2.).min(h),
            );
            let clip = if radii.iter().any(|r| *r > 0.) {
                Affine::translate((visible.x0, visible.y0))
                    * laymesh_core::geometry::rounded_box(
                        visible.width(),
                        visible.height(),
                        radii,
                        0.,
                        0.001,
                    )
            } else {
                Rect::new(0., 0., w, h).to_path(0.001)
            };
            result = DrawNode::new(DrawKind::Group {
                children: vec![result],
                clip: Some(Clip {
                    path: clip,
                    even_odd: false,
                }),
                mask: None,
            });
        }
        Ok(result)
    }
    fn item(&mut self, n: &Json, parent: Affine) -> Result<DrawNode> {
        match jstr(n, "kind", "") {
            "glyph" => self.glyph(n),
            "box" => {
                let r = Rect::new(
                    jnum(n, "x", 0.),
                    jnum(n, "y", 0.),
                    jnum(n, "x", 0.) + jnum(n, "width", 2.),
                    jnum(n, "y", 0.) + jnum(n, "height", 3.),
                );
                let mut node = path_node(
                    r.to_path(0.001),
                    Paint::None,
                    stroke(
                        &json!({"color":jstr(n,"color","#000000"),"width":jnum(n,"strokeWidth",0.15)}),
                    )?,
                    false,
                );
                node.hint = n.clone();
                Ok(node)
            }
            "rule" => {
                let (x, y, w, h) = (
                    jnum(n, "x", 0.),
                    jnum(n, "y", 0.),
                    jnum(n, "width", 0.),
                    jnum(n, "height", 0.1),
                );
                let mut result = if n["dashed"] == true {
                    let mut p = BezPath::new();
                    p.move_to((x, y));
                    p.line_to((x + w, y));
                    path_node(
                        p,
                        Paint::None,
                        stroke(
                            &json!({"color":jstr(n,"color","#000000"),"width":h,"dash":[h*3.,h*2.]}),
                        )?,
                        false,
                    )
                } else {
                    path_node(
                        Rect::new(x, y, x + w, y + h).to_path(0.001),
                        solid(jstr(n, "color", "#000000"))?,
                        None,
                        false,
                    )
                };
                result.opacity = jnum(n, "opacity", 1.);
                Ok(result)
            }
            "path" if n["strokeStyle"].is_null() => {
                let p = BezPath::from_svg(jstr(n, "d", "")).map_err(|_| error("无效绘制路径"))?;
                let mut result = path_node(
                    p.clone(),
                    self.paint(&n["fill"], p.bounding_box())?,
                    stroke(
                        &json!({"color":jstr(n,"stroke","none"),"width":jnum(n,"strokeWidth",0.)}),
                    )?,
                    false,
                );
                result.opacity = jnum(n, "opacity", 1.);
                Ok(result)
            }
            "formula" => {
                let mut children = Vec::new();
                for item in n["items"].as_array().into_iter().flatten() {
                    children.push(self.item(item, parent)?);
                }
                let mut result = DrawNode::group(children);
                result.semantic = Some(jstr(n, "source", "").into());
                result.hint = json!({"mathSize":n["mathSize"]});
                result.transform = Affine::translate((jnum(n, "x", 0.), jnum(n, "y", 0.)));
                Ok(result)
            }
            _ => self.node(&SceneNode::from_json(n), parent, false),
        }
    }
    fn node(&mut self, n: &SceneNode, parent: Affine, path_anchors: bool) -> Result<DrawNode> {
        let local_tr = n.transform();
        let transform = parent * local_tr;
        let w = n.width;
        let h = n.height;
        let det = n.details();
        let mut result = match &n.kind {
            NodeKind::Group => {
                let cw = det.and_then(|d| d.content_width).unwrap_or(0.);
                let ch = det.and_then(|d| d.content_height).unwrap_or(0.);
                let sx = if cw > 0. { w / cw } else { 1. };
                let sy = if ch > 0. { h / ch } else { 1. };
                let scale = Affine::scale_non_uniform(sx, sy);
                let clip = if let Some(cp) = det
                    .and_then(|d| d.clip_path.as_deref())
                    .filter(|v| v.is_object())
                {
                    let mut p = laymesh_core::geometry::resolved_path(cp, transform);
                    if transform.determinant().abs() > 1e-30 {
                        p = transform.inverse() * p;
                    }
                    Some(Clip {
                        path: p,
                        even_odd: cp["fillRule"] == "evenodd",
                    })
                } else if let Some(c) = det.and_then(|d| d.clip.as_deref()) {
                    Some(Clip {
                        path: Rect::new(c.x, c.y, c.x + c.width, c.y + c.height).to_path(0.001),
                        even_odd: false,
                    })
                } else {
                    None
                };
                let mut children = Vec::with_capacity(n.children.len());
                // The chart's generated curves and decorations have no individual source anchors.
                let child_path_anchors =
                    path_anchors && det.and_then(|d| d.plot_bounds.as_ref()).is_none();
                for child in &n.children {
                    children.push(self.node(child, transform * scale, child_path_anchors)?);
                }
                let mut content = DrawNode::new(DrawKind::Group {
                    children,
                    clip,
                    mask: None,
                });
                content.transform = scale;
                DrawNode::group(vec![content])
            }
            NodeKind::Text => {
                let text_det = det.and_then(|d| d.text());
                let runs = text_det.map(|t| t.runs.as_slice()).unwrap_or(&[]);
                let mut children = Vec::with_capacity(runs.len());
                for r in runs {
                    match r {
                        TextRun::Glyph {
                            content,
                            x,
                            baseline,
                            width,
                            font_size,
                            font_family,
                            font_weight,
                            font_italic,
                            extra,
                            color,
                            ..
                        } => {
                            children.push(self.glyph_run(
                                content,
                                *x,
                                *baseline,
                                *width,
                                extra.get("fontWidth").and_then(Json::as_f64).unwrap_or(1.),
                                *font_size,
                                font_family,
                                *font_weight,
                                *font_italic,
                                color,
                            )?);
                        }
                        TextRun::Raw(raw) => {
                            children.push(self.item(raw, transform)?);
                        }
                    }
                }
                let mut text = DrawNode::group(children);
                text.semantic = text_det.and_then(|t| t.art_text.clone());
                text
            }
            NodeKind::Formula => {
                let mut local = n.to_json();
                local["x"] = json!(0.);
                local["y"] = json!(0.);
                self.item(&local, transform)?
            }
            NodeKind::Path => {
                if det
                    .and_then(|d| d.endpoint_recipe.as_deref())
                    .is_some_and(Json::is_object)
                {
                    let raw = n.to_json();
                    let mut children = Vec::new();
                    for layer in laymesh_core::endpoints::layers(&raw, transform).map_err(error)? {
                        let mut child = path_node(
                            transform.inverse() * layer.path,
                            solid(&layer.color)?,
                            None,
                            false,
                        );
                        child.opacity = layer.opacity;
                        children.push(child);
                    }
                    DrawNode::group(children)
                } else {
                    let iw = det.and_then(|d| d.intrinsic_width).unwrap_or(0.);
                    let ih = det.and_then(|d| d.intrinsic_height).unwrap_or(0.);
                    let sx = if iw > 0. { w / iw } else { 1. };
                    let sy = if ih > 0. { h / ih } else { 1. };
                    let scale = Affine::scale_non_uniform(sx, sy);
                    let final_tr = transform * scale;
                    let mut path = resolved_scene_path(n, final_tr);
                    if final_tr.determinant().abs() > 1e-30 {
                        path = final_tr.inverse() * path;
                    }
                    let st = det.and_then(|d| d.stroke_style.as_deref());
                    let compound = st
                        .and_then(|s| s.compound.as_deref())
                        .is_some_and(|c| matches!(c, "double" | "triple"));
                    let outline_d = det.and_then(|d| d.outline_d.as_deref());
                    let fill = self.paint_value(n.fill.as_ref(), path.bounding_box())?;
                    let mut children = vec![path_node(
                        path.clone(),
                        fill,
                        if compound || outline_d.is_some() {
                            None
                        } else if let Some(spec) = st {
                            stroke_from_spec(spec)?
                        } else {
                            None
                        },
                        det.and_then(|d| d.fill_rule.as_deref()) == Some("evenodd"),
                    )];
                    if compound || outline_d.is_some() {
                        let outline = if let Some(d) = outline_d {
                            BezPath::from_svg(d).map_err(|_| error("无效描边轮廓"))?
                        } else {
                            let st_json = st.map(StrokeSpec::to_json).unwrap_or(Json::Null);
                            final_tr.inverse()
                                * laymesh_core::geometry::compound_outline_transformed(
                                    &path, &st_json, final_tr,
                                )
                        };
                        let stroke_color = st.map(|s| s.color.as_str()).unwrap_or("#000000");
                        let stroke_opacity = st.map(|s| s.opacity).unwrap_or(1.);
                        let mut child = path_node(outline, solid(stroke_color)?, None, true);
                        child.opacity = stroke_opacity;
                        children.push(child);
                    }
                    let mut result = DrawNode::group(children);
                    result.transform = scale;
                    result
                }
            }
            NodeKind::Rect | NodeKind::Ellipse => {
                let path = if n.kind == NodeKind::Ellipse {
                    kurbo::Ellipse::new((w / 2., h / 2.), (w / 2., h / 2.), 0.).to_path(0.001)
                } else {
                    Rect::new(0., 0., w, h)
                        .to_rounded_rect(det.and_then(|d| d.radius).unwrap_or(0.))
                        .to_path(0.001)
                };
                let stroke_color = det.and_then(|d| d.stroke.as_deref()).unwrap_or("none");
                let stroke_width = det.and_then(|d| d.stroke_width).unwrap_or(0.);
                let rect_stroke = if stroke_color == "none" || stroke_width <= 0. {
                    None
                } else {
                    Some(Stroke {
                        width: stroke_width,
                        rgba: rgba(stroke_color)?,
                        cap: "butt".into(),
                        join: "miter".into(),
                        miter: 4.,
                        offset: 0.,
                        dash: Vec::new(),
                    })
                };
                path_node(
                    path,
                    self.paint_value(n.fill.as_ref(), Rect::new(0., 0., w, h))?,
                    rect_stroke,
                    false,
                )
            }
            NodeKind::Image => {
                let raw = n.to_json();
                self.image(&raw)?
            }
            NodeKind::Points => {
                let mut children = Vec::new();
                if let Some(pts) = det.and_then(|d| d.points.as_deref()) {
                    let default_size = pts.marker_size.unwrap_or(2.);
                    let stroke_color = det
                        .and_then(|d| d.stroke.as_deref())
                        .or(pts.marker_stroke.as_deref())
                        .unwrap_or("none");
                    let sw = if stroke_color == "none" {
                        0.
                    } else {
                        det.and_then(|d| d.stroke_width)
                            .or(pts.marker_stroke_width)
                            .unwrap_or(0.)
                    };
                    let pt_stroke = if stroke_color == "none" || sw <= 0. {
                        None
                    } else {
                        Some(Stroke {
                            width: sw,
                            rgba: rgba(stroke_color)?,
                            cap: "butt".into(),
                            join: "round".into(),
                            miter: 4.,
                            offset: 0.,
                            dash: Vec::new(),
                        })
                    };
                    let marker_kind = pts.marker.as_deref().unwrap_or("circle");
                    let default_fill = pts
                        .marker_fill
                        .as_deref()
                        .or_else(|| n.fill.as_ref().and_then(PaintValue::as_str))
                        .or_else(|| n.extra_str("color"))
                        .unwrap_or("#000000");
                    let default_opacity = pts.point_opacity.unwrap_or(1.);
                    children.reserve(pts.positions.len() / 2);
                    for (i, xy) in pts.positions.chunks_exact(2).enumerate() {
                        let x = xy[0];
                        let y = xy[1];
                        let size = pts.marker_sizes.get(i).copied().unwrap_or(default_size);
                        let r = (size - sw).max(0.) / 2.;
                        let path = marker(marker_kind, x, y, r);
                        let fill = pts
                            .marker_fills
                            .get(i)
                            .map(String::as_str)
                            .unwrap_or(default_fill);
                        let mut child = path_node(path, solid(fill)?, pt_stroke.clone(), false);
                        child.opacity = pts
                            .point_opacities
                            .get(i)
                            .copied()
                            .unwrap_or(default_opacity);
                        children.push(child);
                    }
                }
                DrawNode::group(children)
            }
            NodeKind::Other(kind) => return Err(error(format!("未知绘制对象：{kind}"))),
        };
        let three_d = det
            .and_then(|d| d.three_d.as_deref())
            .filter(|v| v.is_object());
        if three_d.is_some() && result.transform != Affine::IDENTITY {
            result = DrawNode::group(vec![result]);
        }
        let intrinsic_transform = result.transform;
        result.transform = local_tr * result.transform;
        result.opacity *= n.opacity;
        result.name = n.id.clone();
        result.hint = if let Some(recipe) = det
            .and_then(|d| d.geometry_recipe.as_deref())
            .filter(|v| v.is_object())
        {
            recipe.clone()
        } else {
            json!({"kind": n.kind.as_str(), "radius": det.and_then(|d| d.radius)})
        };
        result.hint["logicalKind"] = json!(n.kind.as_str());
        if n.kind == NodeKind::Text
            && let Some(layout) = n.extra("textLayout")
            && let Some(text) = det.and_then(|d| d.text())
        {
            let mut layout = layout.clone();
            layout["source"] = json!(text.content);
            layout["lineHeight"] = json!(text.line_height);
            layout["frame"] = json!([w, h]);
            result.hint["textLayout"] = layout;
        }
        if n.kind == NodeKind::Formula {
            result.hint["mathSize"] = n.extra("mathSize").cloned().unwrap_or(Json::Null);
        }
        if let Some(media_id) = n.extra("mediaId").filter(|v| v.is_string()) {
            result.hint["mediaId"] = media_id.clone();
            result.hint["mediaPosterExplicit"] = n
                .extra("mediaPosterExplicit")
                .cloned()
                .unwrap_or(Json::Null);
            result.hint["mediaCrop"] = n.extra("mediaCrop").cloned().unwrap_or(Json::Null);
            let source_img = n.extra("sourceImage");
            let crop = n.extra("crop");
            result.hint["mediaPosterCropped"] = json!(
                source_img.is_some_and(Json::is_object) && !crop.is_some_and(Json::is_object)
            );
            result.hint["mediaPosterSize"] = json!([
                source_img.map(|s| s["width"].clone()).unwrap_or(Json::Null),
                source_img
                    .map(|s| s["height"].clone())
                    .unwrap_or(Json::Null),
            ]);
            result.hint["mediaBounds"] = if let DrawKind::Image { rect, .. } = &result.kind {
                json!([rect.x0, rect.y0, rect.x1, rect.y1])
            } else {
                json!([0., 0., w, h])
            };
        }
        if self.scene.animation.is_some() {
            result.hint["animationLayout"] = json!(local_tr.as_coeffs());
            result.hint["animationSize"] = json!([w, h]);
            result.hint["plotBounds"] = det
                .and_then(|d| d.plot_bounds.as_deref())
                .cloned()
                .unwrap_or(Json::Null);
        }
        if let DrawKind::Group { children, .. } = &mut result.kind {
            for child in children {
                if child.hint.is_null() && matches!(child.kind, DrawKind::Path { .. }) {
                    child.hint = result.hint.clone();
                    child.hint["logicalKind"] = Json::Null;
                }
            }
        }
        if n.kind == NodeKind::Path
            && laymesh_core::animation::draw::eligible(n)
            && self.scene.animation.as_ref().is_some_and(|a| {
                fn targets(nodes: &[std::sync::Arc<SceneNode>], id: &str, child: &str) -> bool {
                    nodes.iter().any(|n| {
                        (n.id == id && contains(n, child)) || targets(&n.children, id, child)
                    })
                }
                fn contains(n: &SceneNode, id: &str) -> bool {
                    n.id == id || n.children.iter().any(|c| contains(c, id))
                }
                [&a.normal, &a.reduced, &a.print, &a.print_reduced]
                    .iter()
                    .any(|t| {
                        t.steps.iter().flat_map(|s| &s.clips).any(|c| {
                            c.tracks.iter().any(|t| t.property == "-laymesh-draw")
                                && targets(&self.scene.nodes, &c.target, &result.name)
                        })
                    })
            })
        {
            let iw = det.and_then(|d| d.intrinsic_width).unwrap_or(0.);
            let ih = det.and_then(|d| d.intrinsic_height).unwrap_or(0.);
            let sx = if iw > 0. { w / iw } else { 1. };
            let sy = if ih > 0. { h / ih } else { 1. };
            let tr = transform * Affine::scale_non_uniform(sx, sy);
            if tr.determinant().abs() > 1e-30 {
                let path = resolved_scene_path(n, tr);
                let endpoint_recipe = det.and_then(|d| d.endpoint_recipe.as_deref());
                let container = if endpoint_recipe.is_some_and(Json::is_object) {
                    transform
                } else {
                    tr
                };
                let stroke_style_json = det
                    .and_then(|d| d.stroke_style.as_deref())
                    .map(StrokeSpec::to_json)
                    .unwrap_or(Json::Null);
                result.hint["drawGeometry"] = json!({"d":path.to_svg(),
                    "transform":tr.as_coeffs(), "container":container.as_coeffs(),
                    "strokeStyle":stroke_style_json,
                    "endpointRecipe":endpoint_recipe.cloned().unwrap_or(Json::Null)});
            }
        }
        if let Some(effects) = det.map(|d| d.effects.as_slice()).filter(|e| !e.is_empty()) {
            result.effects = effects
                .iter()
                .map(|e| {
                    let mut color = rgba(jstr(e, "color", "#000000"))?;
                    color[3] *= jnum(e, "opacity", 0.5);
                    Ok(Effect {
                        reflection: if e["kind"] == "reflection" {
                            Some(Reflection {
                                distance: jnum(e, "distance", 1.),
                                length: jnum(e, "length", 0.5),
                                opacity: jnum(e, "opacity", 0.4),
                                fade: jnum(e, "fade", 1.),
                            })
                        } else {
                            None
                        },
                        soft_edge: if e["kind"] == "soft_edge" {
                            Some(jnum(e, "radius", 1.))
                        } else {
                            None
                        },
                        inner: e["mode"] == "inner",
                        blur: jnum(e, "blur", 1.),
                        spread: jnum(e, "spread", 0.),
                        offset: pair(&e["offset"], [0., 0.]),
                        rgba: color,
                        source_path: e["sourcePath"]
                            .as_str()
                            .map(BezPath::from_svg)
                            .transpose()
                            .map_err(|e| error(format!("Invalid CSS shadow box: {e}")))?,
                        knockout: e["knockout"].as_bool().unwrap_or(false),
                    })
                })
                .collect::<Result<Vec<_>>>()?;
        }
        if let Some(identity) = &n.identity {
            if !result.hint.is_object() {
                result.hint = json!({});
            }
            result.hint["_identity"] = json!(identity);
        }
        if let Some(three_d) = three_d {
            result.hint["surface3d"] =
                serde_json::to_value(crate::surface3d::prepare(&result, three_d)?)
                    .map_err(|e| error(e.to_string()))?;
        }
        if self.profile.includes_anchor_hints() && !result.name.is_empty() {
            // Keep anchor hints local so translation-only updates can retain them.
            // The preview can undo a path's intrinsic drawing transform to recover
            // the unscaled layout coordinates used by Lay's anchor expressions.
            result.hint["anchorSize"] = json!([w, h]);
            if intrinsic_transform != Affine::IDENTITY
                && intrinsic_transform.determinant().abs() > 1e-30
            {
                result.hint["anchorIntrinsicInverse"] =
                    json!(intrinsic_transform.inverse().as_coeffs());
            }
            if let Some(endpoints) = n.extra("endpoints").filter(|v| v.is_array()) {
                result.hint["anchorEndpoints"] = endpoints.clone();
            }
            let need_path_anchors =
                path_anchors && !n.css_shadow_layer && !n.extra_bool("__css_duplicate_path");
            let plot = det
                .and_then(|d| d.plot_bounds.as_deref())
                .filter(|v| v.is_object());
            let raw_lazy = (need_path_anchors || plot.is_some()).then(|| n.to_json());
            if need_path_anchors
                && let Some(raw) = raw_lazy.as_ref()
                && let Some(geometry) = laymesh_core::geometry_query::preview_path_anchors(raw)
            {
                result.hint["anchorGeometry"] = geometry;
            }
            if let Some(plot) = plot {
                let cw = det.and_then(|d| d.content_width).unwrap_or(w);
                let ch = det.and_then(|d| d.content_height).unwrap_or(h);
                let sx = w / cw.max(1e-12);
                let sy = h / ch.max(1e-12);
                let x = jnum(plot, "x", 0.);
                let y = jnum(plot, "y", 0.);
                result.hint["anchorPlot"] = json!([
                    x * sx,
                    y * sy,
                    (x + jnum(plot, "width", 0.)) * sx,
                    (y + jnum(plot, "height", 0.)) * sy,
                ]);
                if let Some(raw) = raw_lazy.as_ref()
                    && let Some(axes) = laymesh_core::preview_chart_anchors::chart_anchors(raw)
                {
                    result.hint["anchorChart"] = axes;
                }
            }
        }
        Ok(result)
    }
}
fn marker(kind: &str, x: f64, y: f64, r: f64) -> BezPath {
    if kind == "circle" {
        return kurbo::Circle::new((x, y), r).to_path(0.001);
    }
    let pts = match kind {
        "square" => vec![[-r, -r], [r, -r], [r, r], [-r, r]],
        "diamond" => vec![[0., -r], [r, 0.], [0., r], [-r, 0.]],
        "triangle_down" => vec![[-r, -r], [r, -r], [0., r]],
        "triangle_left" => vec![[r, -r], [r, r], [-r, 0.]],
        "triangle_right" => vec![[-r, -r], [r, 0.], [-r, r]],
        "cross" | "plus" => {
            let t = r / 3.;
            vec![
                [-t, -r],
                [t, -r],
                [t, -t],
                [r, -t],
                [r, t],
                [t, t],
                [t, r],
                [-t, r],
                [-t, t],
                [-r, t],
                [-r, -t],
                [-t, -t],
            ]
        }
        "star" => (0..10)
            .map(|i| {
                let a = (i as f64 * 36. - 90.).to_radians();
                let rr = if i % 2 == 0 { r } else { r * 0.4 };
                [rr * a.cos(), rr * a.sin()]
            })
            .collect(),
        _ => vec![[0., -r], [r, r], [-r, r]],
    };
    let mut p = BezPath::new();
    for (i, v) in pts.iter().enumerate() {
        if i == 0 {
            p.move_to((x + v[0], y + v[1]));
        } else {
            p.line_to((x + v[0], y + v[1]));
        }
    }
    p.close_path();
    p
}
#[derive(Default)]
pub(crate) struct OutlinePath(pub BezPath);
impl ttf_parser::OutlineBuilder for OutlinePath {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to((x as f64, y as f64));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to((x as f64, y as f64));
    }
    fn quad_to(&mut self, a: f32, b: f32, x: f32, y: f32) {
        self.0.quad_to((a as f64, b as f64), (x as f64, y as f64));
    }
    fn curve_to(&mut self, a: f32, b: f32, c: f32, d: f32, x: f32, y: f32) {
        self.0.curve_to(
            (a as f64, b as f64),
            (c as f64, d as f64),
            (x as f64, y as f64),
        );
    }
    fn close(&mut self) {
        self.0.close_path();
    }
}
pub fn to_display_list(scene: &Scene) -> Result<DisplayList> {
    build(scene, DrawProfile::Portable)
}
#[cfg(feature = "native")]
pub(crate) fn preview_display_list(scene: &Scene, object_selection: bool) -> Result<DisplayList> {
    build(scene, DrawProfile::Preview { object_selection })
}
fn build(scene: &Scene, profile: DrawProfile) -> Result<DisplayList> {
    build_reusing(scene, profile, None, false)
}
/// Reuse completed lowering for unchanged scene contributions. Font buffers
/// already in the baseline also retain their resource identity without hashing
/// the same multi-megabyte font again on each source edit.
mod reuse;
pub fn to_display_list_reusing(
    scene: &Scene,
    previous_scene: &Scene,
    previous: &DisplayList,
    outlined: bool,
) -> Result<DisplayList> {
    build_reusing(
        scene,
        DrawProfile::Portable,
        Some((previous_scene, previous)),
        outlined,
    )
}
/// Produce a patch from borrowed retained commands, without copying the
/// unchanged paths and geometry hints into a temporary whole-page list.
pub fn display_update_reusing(
    scene: &Scene,
    previous_scene: &Scene,
    previous: &DisplayList,
    outlined: bool,
) -> Result<crate::display_update::DisplayUpdate> {
    let (header, nodes, translations) = lower_reusing(
        scene,
        DrawProfile::Portable,
        Some((previous_scene, previous)),
        outlined,
    )?;
    let nodes: Vec<_> = nodes.iter().map(|n| n.as_ref()).collect();
    let mut update =
        crate::display_update::DisplayUpdate::between_retained(previous, &header, &nodes);
    reuse::patch(&mut update, translations, false);
    Ok(update)
}
pub fn preview_display_update_reusing(
    scene: &Scene,
    previous_scene: &Scene,
    previous: &DisplayList,
) -> Result<crate::display_update::DisplayUpdate> {
    preview_display_update_with_selection(scene, previous_scene, previous, false)
}
pub(crate) fn preview_display_update_with_selection(
    scene: &Scene,
    previous_scene: &Scene,
    previous: &DisplayList,
    object_selection: bool,
) -> Result<crate::display_update::DisplayUpdate> {
    let (header, nodes, translations) = lower_reusing(
        scene,
        DrawProfile::Preview { object_selection },
        Some((previous_scene, previous)),
        false,
    )?;
    let nodes: Vec<_> = nodes.iter().map(|n| n.as_ref()).collect();
    let mut update =
        crate::display_update::DisplayUpdate::between_retained(previous, &header, &nodes);
    reuse::patch(&mut update, translations, false);
    Ok(update)
}
fn build_reusing(
    scene: &Scene,
    profile: DrawProfile,
    previous: Option<(&Scene, &DisplayList)>,
    outlined: bool,
) -> Result<DisplayList> {
    let (mut list, nodes, translations) = lower_reusing(scene, profile, previous, outlined)?;
    list.nodes = nodes
        .into_iter()
        .map(std::borrow::Cow::into_owned)
        .collect();
    reuse::snapshot(&mut list, translations)?;
    Ok(list)
}
fn lower_reusing<'a>(
    scene: &Scene,
    profile: DrawProfile,
    previous: Option<(&Scene, &'a DisplayList)>,
    outlined: bool,
) -> Result<(
    DisplayList,
    Vec<std::borrow::Cow<'a, DrawNode>>,
    Vec<reuse::Translation>,
)> {
    use std::borrow::Cow;
    if !scene.width.is_finite()
        || !scene.height.is_finite()
        || scene.width <= 0.
        || scene.height <= 0.
    {
        return Err(error("画布尺寸必须为正"));
    }
    let mut b = Builder {
        scene,
        profile,
        resources: BTreeMap::new(),
        font_resources: BTreeMap::new(),
    };
    if let Some((old_scene, previous)) = previous {
        b.resources = previous.resources.clone();
        for (key, font) in &scene.fonts {
            if let Some((id, _)) = previous.resources.iter().find(|(_, r)| {
                r.font_index == Some(font.index)
                    && r.family.as_ref() == Some(&font.family)
                    && (std::sync::Arc::ptr_eq(&r.data, &font.data)
                        || (r.data.is_empty()
                            && old_scene.fonts.get(key) == Some(font)
                            && old_scene
                                .fonts
                                .values()
                                .filter(|f| f.family == font.family && f.index == font.index)
                                .count()
                                == 1))
            }) {
                b.font_resources.insert(key.clone(), id.clone());
            }
        }
    }
    let mut nodes = Vec::new();
    let mut translations = vec![];
    if !scene.background.is_null() && scene.background != "none" {
        let rect = Rect::new(0., 0., scene.width, scene.height);
        let paint = b.paint(&scene.background, rect)?;
        let mut background = path_node(rect.to_path(0.001), paint, None, false);
        // Keep source identity: a user-drawn full-page shape is still selectable.
        background.hint = json!({"canvasBackground": true});
        nodes.push(Cow::Owned(background));
    }
    let reusable = previous.filter(|(old, _)| reuse::context_matches(old, scene));
    let mut previous_nodes = BTreeMap::new();
    if let Some((old, drawing)) = reusable {
        let background = usize::from(!old.background.is_null() && old.background != "none");
        for (i, (n, draw)) in old
            .nodes
            .iter()
            .zip(drawing.nodes.iter().skip(background))
            .enumerate()
        {
            if let Some(key) = n.effective_key() {
                previous_nodes.insert(key, (n, draw, i + background));
            }
        }
    }
    enum NodeSlot<'a, 'b> {
        Reused(Cow<'a, DrawNode>),
        Pending(&'b SceneNode),
    }
    let mut slots = Vec::with_capacity(scene.nodes.len());
    let mut pending_count = 0usize;
    let base_idx = nodes.len();
    for n in &scene.nodes {
        let key = n.effective_key();
        if let Some((old, draw, index)) = key.and_then(|key| previous_nodes.get(key)) {
            if std::sync::Arc::ptr_eq(old, n) {
                slots.push(NodeSlot::Reused(Cow::Borrowed(*draw)));
                continue;
            }
            if let Some(changes) = reuse::translations(old, n, draw, *index, base_idx + slots.len())
            {
                translations.extend(changes);
                slots.push(NodeSlot::Reused(Cow::Borrowed(*draw)));
                continue;
            }
        }
        pending_count += 1;
        slots.push(NodeSlot::Pending(n));
    }

    #[cfg(feature = "native")]
    if pending_count >= 4 {
        use rayon::prelude::*;
        // Pre-hash scene fonts once so parallel node workers never re-hash multi-MB fonts.
        let prehashed_fonts: BTreeMap<String, (String, Resource)> = scene
            .fonts
            .iter()
            .map(|(k, font)| {
                let id = b.font_resources.get(k).cloned().unwrap_or_else(|| {
                    format!(
                        "{}-{}",
                        laymesh_core::asset_cache::digest(&font.data),
                        font.index
                    )
                });
                let res = Resource {
                    mime: "font/ttf".into(),
                    data: font.data.clone(),
                    font_index: Some(font.index),
                    family: Some(font.family.clone()),
                };
                (k.clone(), (id, res))
            })
            .collect();
        let font_id_map: BTreeMap<String, String> = prehashed_fonts
            .iter()
            .map(|(k, (id, _))| (k.clone(), id.clone()))
            .collect();

        let pending_items: Vec<(usize, &SceneNode)> = slots
            .iter()
            .enumerate()
            .filter_map(|(idx, s)| match s {
                NodeSlot::Pending(n) => Some((idx, *n)),
                NodeSlot::Reused(_) => None,
            })
            .collect();

        let include_hints = profile.includes_anchor_hints();
        let lowered: Result<Vec<(usize, DrawNode, BTreeMap<String, Resource>)>> = pending_items
            .par_iter()
            .map(|&(idx, n)| {
                let mut local = Builder {
                    scene,
                    profile,
                    resources: BTreeMap::new(),
                    font_resources: font_id_map.clone(),
                };
                let mut node = local.node(n, Affine::IDENTITY, include_hints)?;
                if outlined {
                    outline_nodes(std::slice::from_mut(&mut node));
                }
                Ok((idx, node, local.resources))
            })
            .collect();

        let mut lowered_map: BTreeMap<usize, DrawNode> = BTreeMap::new();
        for (idx, node, local_res) in lowered? {
            for (rid, res) in local_res {
                b.resources.entry(rid).or_insert(res);
            }
            lowered_map.insert(idx, node);
        }

        // Register only fonts actually referenced by lowered nodes to match sequential output.
        fn collect_glyph_resources(node: &DrawNode, out: &mut std::collections::BTreeSet<String>) {
            match &node.kind {
                DrawKind::Glyphs { resource, .. } => {
                    out.insert(resource.clone());
                }
                DrawKind::Group { children, mask, .. } => {
                    for c in children {
                        collect_glyph_resources(c, out);
                    }
                    if let Some(m) = mask {
                        collect_glyph_resources(&m.node, out);
                    }
                }
                DrawKind::Path {
                    fill: Paint::Pattern { nodes, .. },
                    ..
                } => {
                    for c in nodes {
                        collect_glyph_resources(c, out);
                    }
                }
                _ => {}
            }
        }
        let mut used_font_ids = std::collections::BTreeSet::new();
        for node in lowered_map.values() {
            collect_glyph_resources(node, &mut used_font_ids);
        }
        for (k, (id, res)) in prehashed_fonts {
            if used_font_ids.contains(&id) {
                b.font_resources.entry(k).or_insert_with(|| id.clone());
                b.resources.entry(id).or_insert(res);
            }
        }

        for (idx, slot) in slots.into_iter().enumerate() {
            match slot {
                NodeSlot::Reused(d) => nodes.push(d),
                NodeSlot::Pending(_) => {
                    nodes.push(Cow::Owned(lowered_map.remove(&idx).unwrap()));
                }
            }
        }
    } else {
        for slot in slots {
            match slot {
                NodeSlot::Reused(d) => nodes.push(d),
                NodeSlot::Pending(n) => {
                    let mut node = b.node(n, Affine::IDENTITY, profile.includes_anchor_hints())?;
                    if outlined {
                        outline_nodes(std::slice::from_mut(&mut node));
                    }
                    nodes.push(Cow::Owned(node));
                }
            }
        }
    }

    #[cfg(not(feature = "native"))]
    let _ = pending_count;
    #[cfg(not(feature = "native"))]
    for slot in slots {
        match slot {
            NodeSlot::Reused(d) => nodes.push(d),
            NodeSlot::Pending(n) => {
                let mut node = b.node(n, Affine::IDENTITY, profile.includes_anchor_hints())?;
                if outlined {
                    outline_nodes(std::slice::from_mut(&mut node));
                }
                nodes.push(Cow::Owned(node));
            }
        }
    }
    let mut page_transition = scene.page_transition.clone();
    if let Some(transition) = &mut page_transition {
        for (name, asset) in std::mem::take(&mut transition.assets) {
            let data = if jstr(&asset, "data", "").is_empty() {
                let key = asset["rasterKey"]
                    .as_str()
                    .ok_or_else(|| error("Missing transition texture"))?;
                laymesh_core::asset_cache::png(key)?.as_ref().clone()
            } else {
                base64::engine::general_purpose::STANDARD
                    .decode(jstr(&asset, "data", ""))
                    .map_err(|e| error(e.to_string()))?
            };
            let id = b.resource(jstr(&asset, "mime", "image/png"), data, None);
            transition.textures.insert(name, id);
        }
    }
    if previous.is_some() {
        fn used(nodes: &[DrawNode], ids: &mut std::collections::BTreeSet<String>) {
            for n in nodes {
                match &n.kind {
                    DrawKind::Group { children, mask, .. } => {
                        used(children, ids);
                        if let Some(mask) = mask {
                            used(std::slice::from_ref(&mask.node), ids);
                        }
                    }
                    DrawKind::Glyphs { resource, .. } | DrawKind::Image { resource, .. } => {
                        ids.insert(resource.clone());
                    }
                    DrawKind::Path {
                        fill: Paint::Pattern { nodes, .. },
                        ..
                    } => used(nodes, ids),
                    _ => {}
                }
            }
        }
        let mut ids = b.font_resources.values().cloned().collect();
        for n in &nodes {
            used(std::slice::from_ref(n.as_ref()), &mut ids);
        }
        if let Some(t) = &page_transition {
            ids.extend(t.textures.values().cloned());
        }
        b.resources.retain(|id, _| ids.contains(id));
    }
    let mut media = scene.media.clone();
    for (id, a) in &mut media.assets {
        b.resources.insert(
            id.clone(),
            Resource {
                mime: a.mime.clone(),
                data: std::mem::take(&mut a.data),
                font_index: None,
                family: None,
            },
        );
        if !a.preview_audio.is_empty() {
            let bytes = std::mem::take(&mut a.preview_audio);
            let key = b.resource("audio/mpeg", bytes, None);
            a.audio_resource = Some(key);
        }
        a.poster = Default::default();
    }
    Ok((
        DisplayList {
            media,
            page_transition,
            animation: scene.animation.clone(),
            schema_version: DISPLAY_LIST_VERSION,
            width: scene.width,
            height: scene.height,
            nodes: vec![],
            resources: b.resources,
        },
        nodes,
        translations,
    ))
}

#[cfg(test)]
mod color_tests {
    use super::*;
    #[test]
    fn formula_css_colors_preserve_svg_semantics() {
        assert_eq!(rgba("red").unwrap(), rgba("#ff0000").unwrap());
        assert_eq!(rgba("aliceblue").unwrap(), rgba("#f0f8ff").unwrap());
        assert_eq!(rgba("transparent").unwrap(), [0.; 4]);
        assert!(rgba("not-a-color").is_err());
    }
}

pub fn outline_nodes(nodes: &mut [DrawNode]) {
    for n in nodes {
        if matches!(&n.kind, DrawKind::Glyphs { .. }) {
            let mut text = serde_json::to_value(&n.kind).unwrap();
            for key in ["kind", "resource", "glyphs", "outlines"] {
                text.as_object_mut().unwrap().remove(key);
            }
            if !n.hint.is_object() {
                n.hint = json!({});
            }
            n.hint["exportText"] = text;
        }
        match &mut n.kind {
            DrawKind::Glyphs {
                outlines, color, ..
            } => {
                let children = outlines
                    .iter()
                    .map(|path| {
                        DrawNode::new(DrawKind::Path {
                            path: path.clone(),
                            fill: Paint::Solid { rgba: *color },
                            stroke: None,
                            even_odd: false,
                        })
                    })
                    .collect();
                n.kind = DrawKind::Group {
                    children,
                    clip: None,
                    mask: None,
                };
            }
            DrawKind::Group { children, mask, .. } => {
                outline_nodes(children);
                if let Some(m) = mask {
                    outline_nodes(std::slice::from_mut(m.node.as_mut()));
                }
            }
            DrawKind::Path {
                fill: Paint::Pattern { nodes, .. },
                ..
            } => outline_nodes(nodes),
            _ => {}
        }
    }
}
