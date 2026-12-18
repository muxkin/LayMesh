pub use crate::geometry_recipe::{resolved_path, rounded_box};
use crate::{Loc, Result, engine::Engine, model::*};
use i_overlay::{
    core::{fill_rule::FillRule, overlay::ShapeType, overlay_rule::OverlayRule, solver::Solver},
    float::{overlay::FloatOverlay, single::SingleFloatOverlay},
    i_float::adapter::FloatPointAdapter,
};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape};
use serde_json::{Value as Json, json};
use std::{cell::RefCell, rc::Rc};
#[path = "geometry_nearest.rs"]
mod nearest;

pub(crate) fn value_paint(v: &V) -> PaintValue {
    match v.value() {
        V::Text(s, false) => PaintValue::Solid(s.clone()),
        V::Color(c) => PaintValue::Solid(c.css()),
        _ => PaintValue::from_json(&v.json()),
    }
}

pub fn path_scene_node(path: BezPath, fill: PaintValue, stroke: StrokeSpec) -> SceneNode {
    let b = path.bounding_box();
    let mut n = SceneNode::new(NodeKind::Path, b.width(), b.height());
    n.fill = Some(fill);
    let det = n.details_mut();
    det.d = Some(path.to_svg());
    det.fill_rule = Some("nonzero".into());
    det.stroke_style = Some(Box::new(stroke));
    n
}

pub fn path_node(path: BezPath, fill: Json, stroke: &str, width: f64) -> Json {
    let b = path.bounding_box();
    let mut n = base("path", b.width(), b.height());
    n["d"] = json!(path.to_svg());
    n["fill"] = fill;
    n["fillRule"] = json!("nonzero");
    n["strokeStyle"] = json!({"color":stroke,"width":width,"dash":[],"dashOffset":0,"cap":"butt","join":"miter","miterLimit":4});
    n
}
pub(crate) fn points(path: &BezPath, tolerance: f64) -> Vec<Vec<[f64; 2]>> {
    let mut contours = vec![];
    let mut p = vec![];
    kurbo::flatten(path.iter(), tolerance, |e| match e {
        PathEl::MoveTo(q) => {
            if !p.is_empty() {
                contours.push(std::mem::take(&mut p));
            }
            p.push([q.x, q.y]);
        }
        PathEl::LineTo(q) => p.push([q.x, q.y]),
        PathEl::ClosePath => {
            if !p.is_empty() {
                contours.push(std::mem::take(&mut p));
            }
        }
        _ => {}
    });
    if !p.is_empty() {
        contours.push(p);
    }
    contours
}
fn from_contours(cs: Vec<Vec<Vec<[f64; 2]>>>) -> BezPath {
    let mut p = BezPath::new();
    for shape in cs {
        for c in shape {
            if let Some(q) = c.first() {
                p.move_to((q[0], q[1]));
                for q in &c[1..] {
                    p.line_to((q[0], q[1]));
                }
                p.close_path();
            }
        }
    }
    p
}
fn merge_round_disks(subject: Vec<Vec<[f64; 2]>>, disks: Vec<Vec<[f64; 2]>>) -> BezPath {
    if disks.iter().map(Vec::len).sum::<usize>() <= 16_000 {
        return from_contours(subject.overlay(&disks, OverlayRule::Union, FillRule::NonZero));
    }
    // Dense, overlapping round joins overwhelm the overlay fragment splitter.
    // Reduce their union in a balanced tree before merging with the stroke.
    // Every stage uses the original joint integer grid and precision; changing
    // the adapter per batch would introduce scale-dependent rounding errors.
    let adapter = FloatPointAdapter::with_iter(subject.iter().chain(&disks).flatten());
    let combine = |a: &Vec<Vec<[f64; 2]>>, b: &Vec<Vec<[f64; 2]>>| {
        FloatOverlay::new_custom(
            adapter.clone(),
            Default::default(),
            Solver::AUTO,
            a.iter().chain(b).map(Vec::len).sum(),
        )
        .unsafe_add_source(a, ShapeType::Subject)
        .unsafe_add_source(b, ShapeType::Clip)
        .overlay(OverlayRule::Union, FillRule::NonZero)
        .into_iter()
        .flatten()
        .collect::<Vec<Vec<[f64; 2]>>>()
    };
    let mut level = disks
        .chunks(8)
        .map(|batch| combine(&batch.to_vec(), &Vec::new()))
        .collect::<Vec<_>>();
    while level.len() > 1 {
        level = level
            .chunks(2)
            .map(|pair| {
                if pair.len() == 2 {
                    combine(&pair[0], &pair[1])
                } else {
                    pair[0].clone()
                }
            })
            .collect();
    }
    from_contours(vec![combine(&subject, &level.pop().unwrap_or_default())])
}
#[cfg(test)]
mod round_disk_tests {
    use super::*;

    #[test]
    fn dense_join_union_preserves_holes_and_physical_boundary() {
        for transform in [
            Affine::IDENTITY,
            Affine::new([1.5, 0.3, -0.2, 0.7, 80., -20.]),
        ] {
            let subject = points(
                &(transform * kurbo::Rect::new(-13., -0.1, 13., 0.1).to_path(0.0001)),
                0.0001,
            );
            let disks: Vec<_> = (0..128)
                .flat_map(|i| {
                    let angle = i as f64 * std::f64::consts::TAU / 128.;
                    points(
                        &(transform
                            * kurbo::Circle::new((10. * angle.cos(), 10. * angle.sin()), 2.)
                                .to_path(0.0001)),
                        0.0001,
                    )
                })
                .collect();
            assert!(disks.iter().map(Vec::len).sum::<usize>() > 16_000);
            let reference =
                from_contours(subject.overlay(&disks, OverlayRule::Union, FillRule::NonZero));
            let actual = merge_round_disks(subject, disks);
            assert!(actual.contains(transform * Point::new(10., 0.)));
            assert!(!actual.contains(transform * Point::new(0., 5.)));
            assert!((reference.area() - actual.area()).abs() < 0.0001);
            for (a, b) in [(&reference, &actual), (&actual, &reference)] {
                let edges: Vec<_> = points(b, 0.0001)
                    .into_iter()
                    .flat_map(|c| {
                        (0..c.len())
                            .map(|i| {
                                let a = c[i];
                                let b = c[(i + 1) % c.len()];
                                (Point::new(a[0], a[1]), Point::new(b[0], b[1]))
                            })
                            .collect::<Vec<_>>()
                    })
                    .collect();
                for p in points(a, 0.0001).into_iter().flatten().step_by(17) {
                    let p = Point::new(p[0], p[1]);
                    let distance = edges
                        .iter()
                        .map(|&(a, b)| {
                            let v = b - a;
                            let t = ((p - a).dot(v) / v.hypot2()).clamp(0., 1.);
                            p.distance(a + v * t)
                        })
                        .fold(f64::INFINITY, f64::min);
                    assert!(distance < 0.0001, "boundary displacement {distance}");
                }
            }
        }
    }
}
fn boolean(a: &BezPath, b: &BezPath, op: OverlayRule) -> BezPath {
    crate::geometry_cache::memo(b"boolean", &[a, b], &[op as u8], Affine::IDENTITY, || {
        from_contours(points(a, 0.0001).overlay(&points(b, 0.0001), op, FillRule::EvenOdd))
    })
}
pub fn union(a: &BezPath, b: &BezPath) -> BezPath {
    boolean(a, b, OverlayRule::Union)
}
pub(crate) fn difference(a: &BezPath, b: &BezPath) -> BezPath {
    boolean(a, b, OverlayRule::Difference)
}
pub(crate) fn intersection(a: &BezPath, b: &BezPath) -> BezPath {
    boolean(a, b, OverlayRule::Intersect)
}
pub fn compound_outline(path: &BezPath, s: &Json) -> BezPath {
    compound_outline_transformed(path, s, Affine::IDENTITY)
}
/// Construct stroke bands in final physical coordinates. Applying the complete
/// ancestor transform before polygon operations keeps subdivision errors from
/// being magnified by nested groups or nonuniform path placement.
pub fn compound_outline_transformed(path: &BezPath, s: &Json, transform: Affine) -> BezPath {
    let outer = outline_transformed(path, s, transform);
    let kind = jstr(s, "compound", "single");
    if kind == "single" {
        return outer;
    }
    let mut narrow = s.clone();
    narrow["width"] = json!(jnum(s, "width", 0.) * if kind == "double" { 1. / 3. } else { 0.6 });
    let bands = difference(&outer, &outline_transformed(path, &narrow, transform));
    if kind == "triple" {
        narrow["width"] = json!(jnum(s, "width", 0.) * 0.2);
        union(&bands, &outline_transformed(path, &narrow, transform))
    } else {
        bands
    }
}
pub fn outline(path: &BezPath, s: &Json) -> BezPath {
    outline_transformed(path, s, Affine::IDENTITY)
}
pub fn outline_transformed(path: &BezPath, s: &Json, transform: Affine) -> BezPath {
    if !crate::geometry_cache::enabled() {
        return outline_uncached(path, s, transform);
    }
    crate::geometry_cache::memo(
        b"outline",
        &[path],
        &serde_json::to_vec(s).unwrap(),
        transform,
        || outline_uncached(path, s, transform),
    )
}
fn outline_uncached(path: &BezPath, s: &Json, transform: Affine) -> BezPath {
    let [a, b, c, d, _, _] = transform.as_coeffs();
    // Largest singular value: a conservative local tolerance also covers
    // rotations between different nonuniform scales (which introduce shear).
    let magnification = ((a + d).hypot(b - c) + (a - d).hypot(b + c)) / 2.;
    if magnification <= 1e-30 || jnum(s, "width", 0.) <= 0. {
        return BezPath::new();
    }
    // kurbo's dash splitter has a fixed absolute tolerance. Normalize to the
    // largest physical scale before splitting so that tolerance cannot grow.
    let path = Affine::scale(magnification) * path.clone();
    let transform = transform * Affine::scale(1. / magnification);
    let tolerance = 0.0001;
    let mut style = kurbo::Stroke::new(jnum(s, "width", 0.) * magnification);
    style.start_cap = match jstr(s, "startCap", jstr(s, "cap", "butt")) {
        "round" => kurbo::Cap::Round,
        "square" => kurbo::Cap::Square,
        _ => kurbo::Cap::Butt,
    };
    style.end_cap = match jstr(s, "endCap", jstr(s, "cap", "butt")) {
        "round" => kurbo::Cap::Round,
        "square" => kurbo::Cap::Square,
        _ => kurbo::Cap::Butt,
    };
    style.join = match jstr(s, "join", "miter") {
        "round" => kurbo::Join::Round,
        "bevel" => kurbo::Join::Bevel,
        _ => kurbo::Join::Miter,
    };
    style.miter_limit = jnum(s, "miterLimit", 4.);
    style.dash_pattern = s["dash"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_f64)
        .map(|n| n * magnification)
        .collect();
    style.dash_offset = jnum(s, "dashOffset", 0.) * magnification;
    let path = if style.dash_pattern.is_empty() {
        path
    } else {
        let dashed: BezPath =
            kurbo::dash(path.iter(), style.dash_offset, &style.dash_pattern).collect();
        style.dash_pattern.clear();
        dashed
    };
    // kurbo 0.13 hardcodes relative 1e-3 round-cap/join arc precision, even
    // when stroke() receives a stricter tolerance. Construct those disks with
    // Circle::to_path's actual physical tolerance and union with bevel/butt
    // stroke bodies. This is the same round stroke region without that limit.
    let round_start = style.start_cap == kurbo::Cap::Round;
    let round_end = style.end_cap == kurbo::Cap::Round;
    let round_caps = round_start || round_end;
    let round_joins = style.join == kurbo::Join::Round;
    if round_caps {
        if round_start {
            style.start_cap = kurbo::Cap::Butt;
        }
        if round_end {
            style.end_cap = kurbo::Cap::Butt;
        }
    }
    if round_joins {
        style.join = kurbo::Join::Bevel;
    }
    let mut centers = Vec::<Point>::new();
    if round_caps || round_joins {
        let mut vertices = Vec::<Point>::new();
        let mut curved = false;
        let collect =
            |vertices: &mut Vec<Point>, closed: bool, curved: bool, centers: &mut Vec<Point>| {
                if vertices.len() >= 2 {
                    if round_joins {
                        let range = if closed {
                            0..vertices.len()
                        } else {
                            1..vertices.len() - 1
                        };
                        for i in range {
                            let before =
                                vertices[i] - vertices[(i + vertices.len() - 1) % vertices.len()];
                            let after = vertices[(i + 1) % vertices.len()] - vertices[i];
                            let lengths = before.hypot() * after.hypot();
                            let cosine = if lengths > 0. {
                                (before.dot(after) / lengths).clamp(-1., 1.)
                            } else {
                                -1.
                            };
                            // On a finely flattened polygon, bevel and round joins
                            // differ only by this sagitta. Tiny turns need no disk:
                            // this bounds their physical error while avoiding many
                            // thousands of mutually intersecting overlapping disks.
                            let sagitta = style.width / 2. * (1. - ((1. + cosine) / 2.).sqrt());
                            if curved || sagitta > tolerance / 2. {
                                centers.push(vertices[i]);
                            }
                        }
                    }
                    if round_caps && !closed {
                        if round_start {
                            centers.push(vertices[0]);
                        }
                        if round_end {
                            centers.push(*vertices.last().unwrap());
                        }
                    }
                }
                vertices.clear();
            };
        for el in path.iter() {
            match el {
                PathEl::MoveTo(p) => {
                    collect(&mut vertices, false, curved, &mut centers);
                    curved = false;
                    vertices.push(p);
                }
                PathEl::LineTo(p) => vertices.push(p),
                PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                    curved = true;
                    vertices.push(p);
                }
                PathEl::ClosePath => {
                    collect(&mut vertices, true, curved, &mut centers);
                    curved = false;
                }
            }
        }
        collect(&mut vertices, false, curved, &mut centers);
    }
    let stroked = kurbo::stroke(
        path.iter(),
        &style,
        &kurbo::StrokeOpts::default(),
        tolerance,
    );
    let mut disks = Vec::<Vec<[f64; 2]>>::new();
    for center in centers {
        let circle = transform * kurbo::Circle::new(center, style.width / 2.).to_path(tolerance);
        disks.extend(points(&circle, tolerance));
    }
    // All disks have the same winding. Keep the stroke and disk winding
    // accumulators separate, then union them once; a union for every vertex
    // becomes quadratic during morphological closing of flattened contours.
    merge_round_disks(points(&(transform * stroked), tolerance), disks)
}
pub fn node_transform(n: &Json) -> Affine {
    let (w, h) = (jnum(n, "width", 0.), jnum(n, "height", 0.));
    Affine::translate((jnum(n, "x", 0.) + w / 2., jnum(n, "y", 0.) + h / 2.))
        * Affine::rotate(jnum(n, "rotation", 0.).to_radians())
        * Affine::translate((-w / 2., -h / 2.))
}
pub fn visible(n: &Json) -> BezPath {
    visible_transformed(n, Affine::IDENTITY)
}
fn group_content_frame(n: &Json, transform: Affine) -> Affine {
    let sx = jnum(n, "width", 1.) / jnum(n, "contentWidth", 1.).max(1e-12);
    let sy = jnum(n, "height", 1.) / jnum(n, "contentHeight", 1.).max(1e-12);
    transform * Affine::scale_non_uniform(sx, sy)
}

/// The bounds of a group union are the union of its children's visible
/// bounds, without constructing intersections or the combined contour.
pub(crate) fn visible_bounds_transformed(n: &Json, parent: Affine) -> Option<Rect> {
    if n["__css_shadow_layer"] == true {
        return None;
    }
    if n["kind"] == "group" && !n["endpointRecipe"].is_object() {
        let frame = group_content_frame(n, parent * node_transform(n));
        n["children"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|child| visible_bounds_transformed(child, frame))
            .reduce(|bounds, child| bounds.union(child))
    } else {
        let path = visible_transformed(n, parent);
        (!path.elements().is_empty()).then(|| path.bounding_box())
    }
}
pub fn visible_transformed(n: &Json, parent: Affine) -> BezPath {
    if n["__css_shadow_layer"] == true {
        return BezPath::new();
    }
    let transform = parent * node_transform(n);
    let mut p = BezPath::new();
    if n["endpointRecipe"].is_object() {
        return crate::endpoints::layers(n, transform)
            .unwrap_or_default()
            .iter()
            .fold(p, |p, q| union(&p, &q.path));
    }
    if jstr(n, "kind", "") == "group" {
        let frame = group_content_frame(n, transform);
        for c in n["children"].as_array().into_iter().flatten() {
            let q = visible_transformed(c, frame);
            p = union(&p, &q);
        }
    } else if let Ok(q) = BezPath::from_svg(jstr(n, "d", "")) {
        let sx = if jnum(n, "intrinsicWidth", 0.) > 0. {
            jnum(n, "width", 1.) / jnum(n, "intrinsicWidth", 1.)
        } else {
            1.
        };
        let sy = if jnum(n, "intrinsicHeight", 0.) > 0. {
            jnum(n, "height", 1.) / jnum(n, "intrinsicHeight", 1.)
        } else {
            1.
        };
        let scale = transform * Affine::scale_non_uniform(sx, sy);
        let q = if n["geometryRecipe"].is_object() && scale.determinant().abs() > 1e-30 {
            scale.inverse() * resolved_path(n, scale)
        } else {
            q
        };
        if n["fill"] != "none" {
            p = from_contours(points(&(scale * q.clone()), 0.0001).overlay(
                &Vec::<Vec<[f64; 2]>>::new(),
                OverlayRule::Union,
                if jstr(n, "fillRule", "nonzero") == "evenodd" {
                    FillRule::EvenOdd
                } else {
                    FillRule::NonZero
                },
            ));
        }
        if jnum(&n["strokeStyle"], "width", 0.) > 0. && n["strokeStyle"]["color"] != "none" {
            let stroke = compound_outline_transformed(&q, &n["strokeStyle"], scale);
            p = union(&p, &stroke);
        }
    }
    p
}
impl Engine {
    fn retain_replayed_name(&self, original: usize, replayed: &V, container: &Rc<RefCell<Object>>) {
        let Some(original) = self.objects.get(&original) else {
            return;
        };
        let (name, identity) = {
            let orig = original.borrow();
            let Some(node) = orig.node.as_ref() else {
                return;
            };
            (node.id.clone(), node.identity.clone())
        };
        let object = replayed.object().unwrap();
        let mut object = object.borrow_mut();
        let Some(node) = object.node.as_mut() else {
            return;
        };
        let old = node.id.clone();
        {
            let m = std::sync::Arc::make_mut(node);
            m.id = name.clone();
            if let Some(identity) = &identity {
                m.identity = Some(identity.clone());
            }
        }
        for node in &mut container.borrow_mut().nodes {
            if node.id == old {
                let m = std::sync::Arc::make_mut(node);
                m.id = name.clone();
                if let Some(identity) = &identity {
                    m.identity = Some(identity.clone());
                }
            }
        }
    }
    fn replay_anchor(
        &self,
        anchor: &V,
        owner: usize,
        instances: &std::collections::BTreeMap<usize, V>,
        loc: Loc,
    ) -> Result<V> {
        if let V::Geometry(query) = anchor {
            return Ok(V::Geometry(Rc::new(query.rebound(instances))));
        }
        let V::Anchor {
            x, y, reference, ..
        } = anchor
        else {
            return Err(self.error("E_ANCHOR", "target 需要锚点", loc));
        };
        if let Some(reference) = reference {
            let instance = instances
                .get(&reference.instance)
                .ok_or_else(|| self.error("E_ANCHOR", "锚点引用的实例尚未重放", loc))?;
            self.member(instance.clone(), &reference.name, loc)
        } else {
            // Container anchors and data-coordinate anchors are snapshots,
            // matching their original language semantics.
            Ok(V::Anchor {
                owner,
                x: *x,
                y: *y,
                reference: None,
            })
        }
    }
    pub(crate) fn text_spec(&mut self, a: &Args, file: &str, l: Loc) -> Result<Json> {
        let mut spec = args_json(a);
        spec["file"] = json!(file);
        spec["loc"] = json!(l);
        if let Some(V::Text(value, raw)) = a.get("content") {
            let origins = &spec["__arg_locations"];
            let at = origins.get("content").or_else(|| origins.get("_0"));
            if let Some(at) = at {
                spec["content"] =
                    json!({"value":value,"raw":raw,"file":at["file"],"loc":at["loc"]});
            }
        }
        for key in ["font_size", "line_height", "text_stroke_width"] {
            if let Some(v) = a.get(key) {
                spec[key] = json!(value_length(v, "pt", self.dpi).unwrap_or(10. * PT));
            }
        }
        for key in ["font_family", "math_font"] {
            if let Some(v) = a.get(key) {
                self.fonts
                    .load_bound_requested(v, file, l, &mut self.warnings);
            }
        }
        if let Some(V::List(spans)) = a.get("spans") {
            let mut output = vec![];
            for span in spans {
                if let Some(o) = span.object() {
                    let o = o.borrow().clone();
                    let mut explicit = o.args.clone();
                    explicit.insert("__style_file".into(), V::text(&o.file));
                    let parent_color = a.get("color").map(V::as_str);
                    let a = self.styled(&o.kind, &explicit, a)?;
                    let local_color = o.args.contains_key("color")
                        || a.get("color").map(V::as_str) != parent_color;
                    let mut spec = self.text_spec(&a, &o.file, o.loc)?;
                    if local_color {
                        spec["__span_color_explicit"] = json!(true);
                    }
                    spec["kind"] = json!(o.kind);
                    output.push(spec);
                } else {
                    output.push(span.json());
                }
            }
            spec["spans"] = json!(output);
        }
        Ok(spec)
    }
    fn connection_pair(&self, value: &V, l: Loc) -> Result<[f64; 2]> {
        let V::List(values) = value.value() else {
            return Err(self.error("E_ARG", "坐标或偏移需要两个物理长度", l));
        };
        if values.len() != 2 {
            return Err(self.error("E_ARG", "坐标或偏移需要两个物理长度", l));
        }
        Ok([self.len(&values[0], l)?, self.len(&values[1], l)?])
    }

    fn connection_endpoints(&self, owner: usize, a: &Args, l: Loc) -> Result<Option<[Point; 2]>> {
        if !crate::endpoints::CONNECTION_PARAMETERS
            .iter()
            .any(|k| a.contains_key(*k))
        {
            return Ok(None);
        }
        if !a.contains_key("start") || !a.contains_key("end") {
            return Err(self.error("E_ARG", "连接需要同时指定 start 和 end", l));
        }
        for key in ["anchor", "target", "rotation", "size"] {
            if a.contains_key(key) {
                return Err(self.error("E_ARG", format!("双端点连接与 {key} 互斥"), l));
            }
        }
        if string(a, "offset_space", "container") != "container" {
            return Err(self.error("E_ARG", "双端点连接的整体 offset_space 只支持 container", l));
        }
        let mut points = [Point::ZERO; 2];
        for (i, key) in ["start", "end"].iter().enumerate() {
            let value = &a[*key];
            let (point, anchor) = if matches!(value.value(), V::List(_)) {
                let xy = self.connection_pair(value, l)?;
                (Point::new(xy[0], xy[1]), None)
            } else {
                let anchor = self.geometry_anchor(value, None, l)?;
                if anchor.owner != owner {
                    return Err(self.error("E_LAYOUT", "连接端点必须位于同一画布或组", l));
                }
                (anchor.point, Some(anchor))
            };
            let space_key = format!("{key}_offset_space");
            let space = string(a, &space_key, "container");
            if !matches!(space.as_str(), "container" | "target") {
                return Err(self.error("E_ARG", format!("{space_key} 须为 container/target"), l));
            }
            let mut offset = a
                .get(&format!("{key}_offset"))
                .map(|v| self.connection_pair(v, l))
                .transpose()?
                .unwrap_or([0., 0.]);
            if space == "target" {
                let tangent = anchor
                    .as_ref()
                    .ok_or_else(|| {
                        self.error(
                            "E_ANCHOR_DIRECTION",
                            "端点没有路径方向，请使用 instance.path...",
                            l,
                        )
                    })?
                    .tangent(self, l)?;
                offset = [
                    offset[0] * tangent.x + offset[1] * tangent.y,
                    offset[0] * tangent.y - offset[1] * tangent.x,
                ];
            }
            points[i] = point + kurbo::Vec2::new(offset[0], offset[1]);
        }
        let vector = points[1] - points[0];
        if !points.iter().all(|p| p.x.is_finite() && p.y.is_finite())
            || !vector.x.is_finite()
            || !vector.y.is_finite()
        {
            return Err(self.error("E_LAYOUT", "连接端点和位移需要有限长度", l));
        }
        if vector == kurbo::Vec2::ZERO {
            return Err(self.error(
                "E_ANCHOR_DIRECTION",
                "连接端点不能重合；零长度头部使用 line(length=0,angle=...)",
                l,
            ));
        }
        Ok(Some(points))
    }

    pub fn add(&mut self, owner: Rc<RefCell<Object>>, pos: Vec<V>, a: Args, l: Loc) -> Result<V> {
        crate::session::checkpoint(&self.file, l)?;
        crate::session::queries::mutate(owner.borrow().id);
        owner.borrow_mut().cache_identity = 0;
        if owner.borrow().sealed {
            return Err(self.error("E_GROUP", "组合放置后不能修改", l));
        }
        let mut a = a;
        self.validate_args("add", &mut a, &pos, l)?;
        if let Some(v) = a.get("size") {
            for (dimension, v) in v.list().iter().enumerate() {
                if let Some(x) = value_length(v, &self.unit, self.dpi) {
                    if x <= 0. {
                        return Err(self.error(
                            "E_VALUE",
                            format!(
                                "放置{}必须大于零",
                                if dimension == 0 { "宽度" } else { "高度" }
                            ),
                            l,
                        ));
                    }
                }
            }
        }
        if pos.len() != 1 {
            return Err(self.error("E_ARG", "add 需要一个素材", l));
        }
        let def = pos[0]
            .object()
            .ok_or_else(|| self.error("E_TYPE", "add 需要素材", l))?;
        if Rc::ptr_eq(&owner, &def) {
            return Err(self.error("E_GROUP", "组合不能包含自身", l));
        }
        let connection = {
            let def = def.borrow();
            if def.kind != "line"
                && !crate::arrows::is_arrow(&def.kind)
                && crate::endpoints::CONNECTION_PARAMETERS
                    .iter()
                    .any(|k| a.contains_key(*k))
            {
                return Err(self.error("E_ARG", "双端点连接参数只适用于 line 或 arrow 素材", l));
            }
            let connection = self.connection_endpoints(owner.borrow().id, &a, l)?;
            if def.kind == "line"
                && connection.is_none()
                && !crate::endpoints::has_line_geometry(&def.args)
            {
                return Err(self.error("E_ARG", crate::endpoints::MISSING_LINE_GEOMETRY, l));
            }
            connection
        };
        if owner.borrow().kind == "group" {
            let depth = if def.borrow().kind == "group" {
                1. + num(&def.borrow().args, "__depth", 0.)
            } else {
                0.
            };
            if depth > 128. {
                return Err(self.error("E_LIMIT", "组嵌套深度超过 128", l));
            }
            let depth = depth.max(num(&owner.borrow().args, "__depth", 0.));
            owner
                .borrow_mut()
                .args
                .insert("__depth".into(), V::num(depth));
        }
        self.steps += 1;
        if self.steps > 1_000_000 {
            return Err(self.error("E_LIMIT", "执行步骤超过 1000000", l));
        }
        let parent = {
            let owner = owner.borrow();
            if owner.args.contains_key("__style_type") {
                (*owner.args).clone()
            } else {
                let mut args = owner.args.clone();
                args.insert("__style_file".into(), V::text(&owner.file));
                // Detached groups are measured before placement. Use the current
                // canvas defaults for that provisional pass, then replay recipes
                // against the actual ancestor chain when the group is placed.
                let inherited = if owner.kind == "group" {
                    if let Some(canvas) = &self.canvas {
                        let canvas = canvas.borrow();
                        let mut root = canvas.args.clone();
                        root.insert("__style_file".into(), V::text(&canvas.file));
                        self.styled("canvas", &root, &Args::new())?
                    } else {
                        Args::new()
                    }
                } else {
                    Args::new()
                };
                self.styled(&owner.kind, &args, &inherited)?
            }
        };
        let vector = connection.map(|p| [p[1].x - p[0].x, p[1].y - p[0].y]);
        let placed_key = if connection.is_none() && owner.borrow().kind == "canvas" {
            crate::session::active().and_then(|_| {
                crate::session::nodes::placement_key(self, &def.borrow(), &a, &parent)
            })
        } else {
            None
        };
        let n = if let Some(node) = placed_key
            .as_deref()
            .and_then(|key| crate::session::nodes::get_shared(key, self))
        {
            crate::session::queries::mutate(def.borrow().id);
            def.borrow_mut().sealed = true;
            node
        } else {
            let node_reads = crate::session::nodes::style_reads(placed_key.as_deref());
            let start_steps = self.steps;
            let start_serial = self.serial;
            let warning_count = (self.warnings.len(), self.css_warnings.borrow().len());
            let mut n = self
                .materialize_with_line_vector(def.clone(), &a, &parent, vector)
                .map_err(|mut error| {
                    if crate::arrows::is_arrow(&def.borrow().kind) {
                        error.loc = l;
                    }
                    error
                })?;
            if !matches!(
                string(&a, "offset_space", "container").as_str(),
                "container" | "target"
            ) {
                return Err(self.error("E_ARG", "offset_space 须为 container/target", l));
            }
            let mut xy = if connection.is_some() {
                a.get("offset")
                    .map(|v| self.connection_pair(v, l))
                    .transpose()?
                    .unwrap_or([0., 0.])
            } else {
                pair(&a, "offset", [0., 0.], &self.unit, self.dpi)
            };
            let target = if let Some(points) = connection {
                [points[0].x, points[0].y]
            } else {
                match a.get("target") {
                    Some(value @ V::Geometry(_)) => {
                        let point = self.geometry_anchor(value, None, l)?;
                        if point.owner != owner.borrow().id {
                            return Err(self.error("E_LAYOUT", "target 必须位于同一画布或组", l));
                        }
                        if string(&a, "offset_space", "container") == "target" {
                            let t = point.tangent(self, l)?;
                            xy = [xy[0] * t.x + xy[1] * t.y, xy[0] * t.y - xy[1] * t.x];
                        }
                        [point.point.x, point.point.y]
                    }
                    Some(V::Anchor {
                        owner: target,
                        x,
                        y,
                        ..
                    }) => {
                        if string(&a, "offset_space", "container") == "target" {
                            return Err(self.error(
                                "E_ANCHOR_DIRECTION",
                                "目标没有路径方向，请使用 target=instance.path...",
                                l,
                            ));
                        }
                        if *target != owner.borrow().id {
                            return Err(self.error("E_LAYOUT", "target 必须位于同一画布或组", l));
                        }
                        [*x, *y]
                    }
                    None => {
                        if string(&a, "offset_space", "container") == "target" {
                            return Err(self.error(
                                "E_ANCHOR_DIRECTION",
                                "offset_space=target 需要路径目标",
                                l,
                            ));
                        }
                        [0., 0.]
                    }
                    _ => return Err(self.error("E_ANCHOR", "target 需要锚点", l)),
                }
            };
            if owner.borrow().kind == "group" {
                let mut record = a.clone();
                record.insert("__material".into(), V::Object(def.clone()));
                record.insert("__result_id".into(), V::num((self.serial + 1) as f64));
                // `target` itself retains the instance and named anchor. Never
                // infer that relation from coordinates, which may coincide.
                owner.borrow_mut().layers.push(("__add".into(), record));
            }
            let rot = num(&a, "rotation", 0.);
            n.rotation = rot;
            let opacity = num(&a, "opacity", 1.);
            if !(0.0..=1.0).contains(&opacity) {
                return Err(self.error("E_ARG", "opacity 必须在 0–1 之间", l));
            }
            n.opacity *= opacity;
            let anc = if connection.is_some() {
                "start".into()
            } else {
                string(&a, "anchor", "top_left")
            };
            let p = if let Some(V::Geometry(query)) = a.get("anchor") {
                if !query.is_self_contained() {
                    return Err(self.error("E_ANCHOR", "anchor 选择器只能引用 self", l));
                }
                let raw = n.to_json();
                let point = self.geometry_anchor(
                    a.get("anchor").unwrap(),
                    Some((&raw, owner.borrow().id)),
                    l,
                )?;
                [point.point.x, point.point.y]
            } else if matches!(anc.as_str(), "start" | "end") {
                let q = n
                    .extra("endpoints")
                    .and_then(|e| e[if anc == "start" { 0 } else { 1 }].as_array())
                    .ok_or_else(|| self.error("E_LAYOUT", "start/end 需要线段或箭头实例", l))?;
                let q = n.transform() * Point::new(q[0].as_f64().unwrap(), q[1].as_f64().unwrap());
                [q.x, q.y]
            } else if let Some(name) = anc.strip_prefix("plot_") {
                let b = n
                    .details()
                    .and_then(|d| d.plot_bounds.as_deref())
                    .filter(|v| !v.is_null());
                let f = anchor(name)
                    .filter(|_| b.is_some())
                    .ok_or_else(|| self.error("E_LAYOUT", "plot 锚点需要原生图表实例", l))?;
                let b = b.unwrap();
                crate::plot::local_to_parent_node(
                    &n,
                    [
                        jnum(b, "x", 0.) + f[0] * jnum(b, "width", 0.),
                        jnum(b, "y", 0.) + f[1] * jnum(b, "height", 0.),
                    ],
                )
            } else {
                if anchor(&anc).is_none() {
                    return Err(self.error("E_LAYOUT", "未知 anchor", l));
                }
                n.anchor(&anc)
            };
            n.x = target[0] + xy[0] - p[0];
            n.y = target[1] + xy[1] - p[1];
            if connection.is_some() && (!n.x.is_finite() || !n.y.is_finite()) {
                return Err(self.error("E_LAYOUT", "连接位置需要有限长度", l));
            }
            self.serial += 1;
            n.id = format!("instance-{}", self.serial);
            if let Some(identity) = self.instance_identity() {
                n.identity = Some(identity);
            }
            let n = std::sync::Arc::new(n);
            let node_reads = node_reads.finish();
            if let Some(key) = &placed_key {
                if warning_count == (self.warnings.len(), self.css_warnings.borrow().len()) {
                    crate::session::nodes::put_shared(
                        key.clone(),
                        n.clone(),
                        self.steps - start_steps,
                        self.serial - start_serial,
                        node_reads,
                        self,
                    );
                }
            }
            n
        };
        let mut instance = Object {
            syntax_site: self.current_site,
            cache_identity: 0,
            placed_key: placed_key.map(Into::into),
            origin_revision: 0,
            origin_dependencies: Default::default(),
            kind: "instance".into(),
            args: a.clone().into(),
            file: self.file.clone(),
            loc: l,
            id: self.serial,
            nodes: vec![],
            layers: Default::default(),
            sealed: true,
            width: n.width,
            height: n.height,
            node: Some(n.clone()),
            parent: owner.borrow().id,
        };
        let is_region = def.borrow().kind == "region";
        instance.args.insert("__material".into(), V::Object(def));
        if !is_region {
            owner.borrow_mut().nodes.push(n.clone());
        }
        let mut o = owner.borrow_mut();
        if o.kind != "canvas" {
            o.width = o.width.max(n.x + n.width);
            o.height = o.height.max(n.y + n.height);
        }
        drop(o);
        let instance = Rc::new(RefCell::new(instance));
        self.objects.insert(instance.borrow().id, instance.clone());
        Ok(V::Object(instance))
    }
    pub fn materialize(
        &mut self,
        def: Rc<RefCell<Object>>,
        placement: &Args,
        parent: &Args,
    ) -> Result<SceneNode> {
        self.materialize_with_line_vector(def, placement, parent, None)
    }
    fn materialize_with_line_vector(
        &mut self,
        def: Rc<RefCell<Object>>,
        placement: &Args,
        parent: &Args,
        vector: Option<[f64; 2]>,
    ) -> Result<SceneNode> {
        let o = def.borrow();
        let old = std::mem::replace(&mut self.file, o.file.clone());
        let mut explicit = o.args.clone();
        if let Some(class) = placement.get("class") {
            explicit.insert("class".into(), class.clone());
        }
        let mut a = self.styled(&o.kind, &explicit, parent)?;
        for (k, v) in placement {
            if !matches!(
                k.as_str(),
                "anchor"
                    | "target"
                    | "offset"
                    | "rotation"
                    | "opacity"
                    | "start"
                    | "end"
                    | "start_offset"
                    | "end_offset"
                    | "start_offset_space"
                    | "end_offset_space"
                    | "__arg_locations"
                    | "__call_origin"
            ) {
                a.insert(k.clone(), v.clone());
            }
        }
        if let Some([dx, dy]) = vector {
            if crate::arrows::is_arrow(&o.kind) {
                a.insert(
                    "__arrow_vector".into(),
                    V::List(vec![V::mm(dx), V::mm(dy)].into()),
                );
            } else {
                for key in ["length", "angle", "dx", "dy"] {
                    a.remove(key);
                }
                a.insert("dx".into(), V::mm(dx));
                a.insert("dy".into(), V::mm(dy));
            }
        }
        if matches!(o.kind.as_str(), "rect" | "ellipse" | "region")
            && placement.contains_key("size")
        {
            let original = pair(&o.args, "size", [o.width, o.height], &self.unit, self.dpi);
            let size = pair(&a, "size", original, &self.unit, self.dpi);
            a.insert(
                "size".into(),
                V::List(size.into_iter().map(V::mm).collect()),
            );
        }
        if let Some(origin) = placement.get("__call_origin") {
            a.insert("__placement_origin".into(), origin.clone());
        }
        let key = crate::session::active().and_then(|_| crate::session::nodes::key(self, &o, &a));
        let seal = matches!(o.kind.as_str(), "group" | "plot");
        let result = if let Some(node) = key
            .as_deref()
            .and_then(|key| crate::session::nodes::materialized(key, self, &o, &a))
        {
            drop(o);
            Ok(node)
        } else {
            let node_reads = crate::session::nodes::style_reads(key.as_deref());
            let owned = Object::clone(&o);
            drop(o);
            let warnings = (self.warnings.len(), self.css_warnings.borrow().len());
            let steps = self.steps;
            let allocations = self.serial;
            let result = self.make_node(&owned, &a);
            let node_reads = node_reads.finish();
            if let (Some(key), Ok(node)) = (key, &result) {
                if (self.warnings.len(), self.css_warnings.borrow().len()) == warnings {
                    crate::session::nodes::put(
                        key,
                        node,
                        self.steps - steps,
                        self.serial - allocations,
                        node_reads,
                        self,
                    );
                }
            }
            result
        };
        self.file = old;
        if seal {
            crate::session::queries::mutate(def.borrow().id);
            def.borrow_mut().sealed = true;
        }
        result
    }
    fn make_node(&mut self, o: &Object, a: &Args) -> Result<SceneNode> {
        let _profile = crate::session::profile("make_node");
        if let Some(state) = crate::session::active() {
            state.borrow_mut().metrics.materialized_nodes += 1;
        }
        if !matches!(
            o.kind.as_str(),
            "group"
                | "region"
                | "rect"
                | "ellipse"
                | "line"
                | "path"
                | "polyline"
                | "polygon"
                | "star"
                | "ring"
                | "arc"
                | "sector"
        ) {
            crate::session::queries::effect();
        }
        let l = o.loc;
        let size = pair(a, "size", [f64::NAN, f64::NAN], &self.unit, self.dpi);
        if o.kind == "region" {
            if !size[0].is_finite() || !size[1].is_finite() || size[0] <= 0. || size[1] <= 0. {
                return Err(self.error("E_LAYOUT", "region 的 size 必须为两个正长度", l));
            }
            return Ok(SceneNode::new(NodeKind::Group, size[0], size[1]));
        }
        let mut n: SceneNode = match o.kind.as_str() {
            "text" | "span" | "formula" => {
                let mut spec = self.text_spec(a, &o.file, l)?;
                if !a.contains_key("align")
                    && let Some(value) = a.get("text_align")
                {
                    spec["align"] = value.json();
                }
                spec["kind"] = json!(o.kind);
                for key in ["font_size", "line_height"] {
                    if let Some(v) = a.get(key) {
                        spec[key] = json!(value_length(v, "pt", self.dpi).unwrap_or(10. * PT));
                    }
                }
                if a.contains_key("__markdown") {
                    crate::text::markdown_spans(&mut spec, &o.file, l)?;
                }
                let mut node = crate::text::layout_text_scene(
                    &spec,
                    if size[0].is_finite() {
                        Some(size[0])
                    } else {
                        None
                    },
                    &mut self.fonts,
                    &mut self.warnings,
                    &o.file,
                    l,
                )?;
                if o.kind == "text" && size[1].is_finite() {
                    let h = size[1];
                    if h <= 0. {
                        return Err(self.error("E_LAYOUT", "文字框高度必须为正", l));
                    }
                    let measured = node.height;
                    if measured > h + 1e-6 {
                        self.warnings.push(crate::Diagnostic::new("W_TEXT_OVERFLOW",format!("文字高度溢出：指定 {h:.3} mm，实际 {measured:.3} mm，超出 {:.3} mm",measured-h),&o.file,l));
                    }
                    node.details_mut().content_height = Some(measured);
                    node.height = h;
                }
                if o.kind == "text" && Engine::needs_decorate_text(&node, a) {
                    let mut raw = node.to_json();
                    self.decorate_text(&mut raw, a, l)?;
                    SceneNode::from_json(&raw)
                } else {
                    node
                }
            }
            "image" | "video" => {
                let src = string(a, "src", "");
                let path = resolve(&o.file, &src);
                let media_id = string(a, "__media_id", "");
                let mut asset = if o.kind == "video" {
                    let m = self
                        .media
                        .assets
                        .get(&media_id)
                        .ok_or_else(|| self.error("E_MEDIA", "Missing video material", l))?;
                    let explicit = a.get("poster").map(|v| resolve(&o.file, &v.as_str()));
                    let bytes = if let Some(path) = explicit {
                        self.host.read(&path, &o.file, l)?
                    } else if m.poster.is_empty() {
                        let im = image::DynamicImage::new_rgba8(
                            320,
                            (320. * m.height as f64 / m.width as f64).round().max(1.) as u32,
                        );
                        let mut b = std::io::Cursor::new(Vec::new());
                        im.write_to(&mut b, image::ImageFormat::Png)
                            .map_err(|e| self.error("E_MEDIA", e.to_string(), l))?;
                        b.into_inner()
                    } else {
                        m.poster.as_ref().clone()
                    };
                    crate::assets::load_with_limit(
                        &bytes,
                        "poster.png",
                        &o.file,
                        l,
                        self.host.max_image_pixels,
                    )?
                } else {
                    self.load_image(&path, &o.file, l)?
                };
                let (iw, ih) = (jnum(&asset, "width", 1.), jnum(&asset, "height", 1.));
                let crop = if let Some(c) = a.get("crop").and_then(V::object) {
                    let args = &c.borrow().args;
                    let offset = nums(args, "offset");
                    let size = nums(args, "size");
                    if offset.len() != 2
                        || size.len() != 2
                        || offset.iter().any(|x| *x < 0.)
                        || size.iter().any(|x| *x <= 0.)
                        || offset[0] + size[0] > 1. + 1e-10
                        || offset[1] + size[1] > 1. + 1e-10
                    {
                        return Err(self.error("E_CROP", "crop 使用 0–1 范围的归一化矩形", l));
                    }
                    Some(
                        json!({"x":offset[0]*iw,"y":offset[1]*ih,"width":size[0]*iw,"height":size[1]*ih}),
                    )
                } else {
                    None
                };
                // Keep the source pixels and integer crop for editable exporters;
                // ordinary renderers still receive the pre-cropped raster below.
                let mut source_image = Json::Null;
                if let Some(c) = crop {
                    source_image = asset.clone();
                    source_image["crop"] = c.clone();
                    if asset["mime"] == "image/svg+xml" {
                        return Err(self.error("E_IMAGE", "SVG 不支持像素裁剪", l));
                    }
                    asset = crate::assets::crop_asset(
                        &asset,
                        [
                            jnum(&c, "x", 0.),
                            jnum(&c, "y", 0.),
                            jnum(&c, "width", iw),
                            jnum(&c, "height", ih),
                        ],
                        &o.file,
                        l,
                    )?;
                }
                let (cw, ch) = (jnum(&asset, "width", iw), jnum(&asset, "height", ih));
                let mut w = size[0];
                let mut h = size[1];
                if w.is_nan() && h.is_nan() {
                    w = cw * 25.4 / self.dpi;
                    h = ch * 25.4 / self.dpi;
                } else if w.is_nan() {
                    w = h * cw / ch;
                } else if h.is_nan() {
                    h = w * ch / cw;
                }
                let mut node = SceneNode::new(NodeKind::Image, w, h);
                let det = node.details_mut();
                if o.kind == "video" {
                    det.extra.insert("mediaId".into(), json!(media_id));
                    det.extra.insert(
                        "mediaPosterExplicit".into(),
                        json!(a.contains_key("poster")),
                    );
                    if let Some(c) = a.get("crop").and_then(V::object) {
                        let c = c.borrow();
                        det.extra.insert(
                            "mediaCrop".into(),
                            json!({"offset":nums(&c.args,"offset"),"size":nums(&c.args,"size")}),
                        );
                    }
                }
                det.extra.insert("data".into(), asset["data"].clone());
                if asset["rasterKey"].is_string() {
                    det.extra
                        .insert("rasterKey".into(), asset["rasterKey"].clone());
                }
                if asset["sourceJpegHash"].is_string() {
                    det.extra
                        .insert("sourceJpegHash".into(), asset["sourceJpegHash"].clone());
                }
                det.extra.insert("mime".into(), asset["mime"].clone());
                det.intrinsic_width = Some(cw);
                det.intrinsic_height = Some(ch);
                det.extra
                    .insert("fit".into(), json!(string(a, "fit", "contain")));
                if source_image.is_object() {
                    source_image["crop"]["x"] = json!(jnum(&source_image["crop"], "x", 0.).round());
                    source_image["crop"]["y"] = json!(jnum(&source_image["crop"], "y", 0.).round());
                    source_image["crop"]["width"] = json!(cw);
                    source_image["crop"]["height"] = json!(ch);
                    det.extra.insert("sourceImage".into(), source_image);
                }
                node
            }
            "group" => {
                let style_changed = [
                    "font_family",
                    "font_size",
                    "font_weight",
                    "font_style",
                    "color",
                    "line_height",
                ]
                .iter()
                .any(|k| a.get(*k).map(V::json) != o.args.get(*k).map(V::json));
                let (_, _, mut children) = if o.layers.is_empty()
                    || (!style_changed && self.styles.is_empty())
                {
                    (o.width, o.height, o.nodes.clone())
                } else {
                    let temp = self.object("group", a.clone(), o.loc).object().unwrap();
                    let mut replayed: std::collections::BTreeMap<usize, V> =
                        std::collections::BTreeMap::new();
                    for (operation, record) in &o.layers {
                        let mut args = record.clone();
                        let id = args
                            .remove("__result_id")
                            .and_then(|v| v.number())
                            .unwrap_or(0.) as usize;
                        if operation == "__fuse" {
                            let left =
                                args.remove("__left").and_then(|v| v.number()).unwrap() as usize;
                            let right =
                                args.remove("__right").and_then(|v| v.number()).unwrap() as usize;
                            let inputs =
                                vec![
                                    replayed.get(&left).cloned().ok_or_else(|| {
                                        self.error("E_FUSE", "无法重放融合对象", l)
                                    })?,
                                    replayed.get(&right).cloned().ok_or_else(|| {
                                        self.error("E_FUSE", "无法重放融合对象", l)
                                    })?,
                                ];
                            if let Some(V::List(points)) = args.get("points") {
                                let anchors = points
                                    .iter()
                                    .map(|point| {
                                        self.replay_anchor(
                                            point,
                                            temp.borrow().id,
                                            &replayed,
                                            o.loc,
                                        )
                                    })
                                    .collect::<Result<Vec<_>>>()?;
                                args.insert("points".into(), V::List(anchors.into()));
                            }
                            let result = self.fuse(temp.clone(), inputs, args, o.loc)?;
                            self.retain_replayed_name(id, &result, &temp);
                            replayed.insert(id, result);
                            continue;
                        }
                        let material = args.remove("__material").unwrap();
                        args = args
                            .iter()
                            .map(|(key, v)| {
                                Ok((key.clone(), self.replay_query_value(v, &replayed, o.loc)?))
                            })
                            .collect::<Result<_>>()?;
                        for key in ["target", "start", "end"] {
                            if let Some(anchor) = args.get(key) {
                                if matches!(anchor, V::List(_)) {
                                    continue;
                                }
                                let anchor =
                                    self.replay_anchor(anchor, temp.borrow().id, &replayed, o.loc)?;
                                args.insert(key.into(), anchor);
                            }
                        }
                        let result = self.add(temp.clone(), vec![material], args, o.loc)?;
                        self.retain_replayed_name(id, &result, &temp);
                        replayed.insert(id, result);
                    }
                    let temp = temp.borrow();
                    (temp.width, temp.height, temp.nodes.clone())
                };
                if children.is_empty() {
                    return Err(self.error("E_GROUP", "不能放置空组", l));
                }
                let min_x = children
                    .iter()
                    .map(|n| n.anchor("top_left")[0])
                    .fold(f64::INFINITY, f64::min);
                let min_y = children
                    .iter()
                    .map(|n| n.anchor("top_left")[1])
                    .fold(f64::INFINITY, f64::min);
                let max_x = children
                    .iter()
                    .map(|n| n.anchor("bottom_right")[0])
                    .fold(f64::NEG_INFINITY, f64::max);
                let max_y = children
                    .iter()
                    .map(|n| n.anchor("bottom_right")[1])
                    .fold(f64::NEG_INFINITY, f64::max);
                let (content_width, content_height) = (max_x - min_x, max_y - min_y);
                if min_x != 0. || min_y != 0. {
                    for n in &mut children {
                        let n = std::sync::Arc::make_mut(n);
                        n.x -= min_x;
                        n.y -= min_y;
                    }
                }
                let (mut w, mut h) = (content_width, content_height);
                if size[0].is_finite() {
                    w = size[0];
                }
                if size[1].is_finite() {
                    h = size[1];
                }
                let mut g = SceneNode::group(w, h, children);
                let det = g.details_mut();
                det.content_width = Some(content_width);
                det.content_height = Some(content_height);
                g
            }
            "plot" => {
                return crate::plot::layout(self, o, a)
                    .map(|raw| self.css_effects(SceneNode::from_json(&raw), a));
            }
            "legend" | "colorbar" => {
                return crate::plot::decoration(self, o, a)
                    .map(|raw| self.css_effects(SceneNode::from_json(&raw), a));
            }
            _ => self.shape_node(o, a, size)?,
        };
        if n.width < 0. || n.height < 0. {
            return Err(self.error("E_LAYOUT", "尺寸不能为负", l));
        }
        let padding = self.resolved_padding(a);
        if let Some(mut config) = self.art_three_d(a, l)? {
            if matches!(o.kind.as_str(), "group" | "plot" | "video") {
                return Err(self.error(
                    "E_EFFECT",
                    "three_d applies to shapes, text, formulas and images",
                    l,
                ));
            }
            if o.kind == "image" {
                let radius = length(a, "border_radius", 0., &self.unit, self.dpi);
                let fraction =
                    a.get("border_radius").map(V::json).unwrap_or(Json::Null)["__css_fraction"]
                        .as_f64();
                config["imageRadii"] = json!(
                    fraction
                        .map(|f| [f * n.width, f * n.height])
                        .unwrap_or([radius; 2])
                );
            }
            n.details_mut().three_d = Some(Box::new(config));
        }
        let effects = self.art_effects(a, l)?;
        if !effects.is_empty() {
            let content_effects: Vec<_> = effects
                .iter()
                .filter(|e| e["target"] == "content")
                .cloned()
                .collect();
            if !content_effects.is_empty() {
                n.details_mut().effects = content_effects;
            }
        }
        crate::arrows::validate_transform(&n, Affine::IDENTITY, self, l)?;
        if let Some(b) = crate::art::decorated_bounds(&n) {
            n.details_mut().extra.insert(
                "effectsBounds".into(),
                json!({"x":b.x0,"y":b.y0,"width":b.width(),"height":b.height()}),
            );
        }
        if (a.contains_key("background")
            || a.contains_key("border_color")
            || a.contains_key("border_width")
            || a.contains_key("border_radius")
            || padding.iter().any(|x| *x != 0.))
            && matches!(
                o.kind.as_str(),
                "image" | "text" | "formula" | "group" | "plot" | "legend" | "colorbar"
            )
        {
            let (w, h) = (n.width, n.height);
            n.x = padding[3];
            n.y = padding[0];
            let gw = w + padding[1] + padding[3];
            let gh = h + padding[0] + padding[2];
            let bg = self.css_box_path(a, gw, gh, 0.);
            let back = path_scene_node(
                bg,
                a.get("background")
                    .map(value_paint)
                    .unwrap_or_else(|| PaintValue::Solid("none".into())),
                self.stroke_spec(a, false, length(a, "border_width", 0., "pt", self.dpi)),
            );
            let mut g = SceneNode::group(
                gw,
                gh,
                vec![std::sync::Arc::new(back), std::sync::Arc::new(n)],
            );
            let det = g.details_mut();
            det.content_width = Some(gw);
            det.content_height = Some(gh);
            n = g;
        }
        // CSS text shadows use the glyph/content alpha, independently of the
        // historical LayMesh effect stack. CSS lists paint their first layer last.
        if matches!(o.kind.as_str(), "text" | "formula") {
            let css_text = array(a, "text_shadow");
            if !css_text.is_empty() {
                let target = if n.kind == NodeKind::Group && n.children.len() == 2 {
                    std::sync::Arc::make_mut(&mut n.children[1])
                } else {
                    &mut n
                };
                target
                    .details_mut()
                    .effects
                    .extend(css_text.iter().rev().map(V::json));
            }
        }
        n = self.css_effects(n, a);
        let object_effects: Vec<_> = effects
            .iter()
            .filter(|e| e["target"] == "object")
            .cloned()
            .collect();
        if !object_effects.is_empty() {
            n.details_mut().effects.extend(object_effects);
        }
        n.opacity = num(a, "opacity", 1.);
        if let Some(b) = crate::art::decorated_bounds(&n) {
            n.details_mut().extra.insert(
                "effectsBounds".into(),
                json!({"x":b.x0,"y":b.y0,"width":b.width(),"height":b.height()}),
            );
        }
        Ok(n)
    }
    fn css_box_path(&self, a: &Args, w: f64, h: f64, inset: f64) -> BezPath {
        let radius = length(a, "border_radius", 0., &self.unit, self.dpi);
        let fraction =
            a.get("border_radius").map(V::json).unwrap_or(Json::Null)["__css_fraction"].as_f64();
        let radii = fraction.map(|f| [f * w, f * h]).unwrap_or([radius, radius]);
        crate::geometry_recipe::rounded_box(w, h, radii, inset, 0.0001)
    }
    fn css_effects(&self, mut n: SceneNode, a: &Args) -> SceneNode {
        let css_box = array(a, "__css_box_shadows");
        if !css_box.is_empty() {
            let (w, h) = (n.width, n.height);
            let border = length(a, "border_width", 0., "pt", self.dpi) / 2.;
            let outline = self.css_box_path(a, w, h, 0.);
            let padding_box = self.css_box_path(a, w, h, border);
            let shadow_node = |inner: bool| -> std::sync::Arc<SceneNode> {
                let source = if inner { &padding_box } else { &outline };
                let mut shadow = path_scene_node(
                    source.clone(),
                    PaintValue::Solid("none".into()),
                    StrokeSpec {
                        color: "none".into(),
                        width: 0.,
                        opacity: 1.,
                        cap: "butt".into(),
                        join: "miter".into(),
                        miter_limit: 4.,
                        dash: Vec::new(),
                        dash_offset: 0.,
                        compound: None,
                        extra: Default::default(),
                    },
                );
                shadow.css_shadow_layer = true;
                let mut stack = vec![];
                for v in css_box.iter().rev() {
                    let mut e = v.json();
                    if (e["mode"] == "inner") != inner {
                        continue;
                    }
                    e["sourcePath"] = json!(source.to_svg());
                    e["knockout"] = json!(!inner);
                    stack.push(e);
                }
                shadow.details_mut().effects = stack;
                std::sync::Arc::new(shadow)
            };
            let mut children = vec![shadow_node(false)];
            let mut after: Vec<std::sync::Arc<SceneNode>> = vec![];
            let has_inner = css_box.iter().any(|v| v.json()["mode"] == "inner");
            let mut wrapper = SceneNode::new(NodeKind::Group, w, h);
            if let Some(det) = n.details() {
                let wdet = wrapper.details_mut();
                wdet.geometry_recipe = det.geometry_recipe.clone();
                wdet.plot_bounds = det.plot_bounds.clone();
                for key in [
                    "endpoints",
                    "zeroAngle",
                    "plotAxes",
                    "plotDecorations",
                    "plotProjection",
                ] {
                    if let Some(value) = det.extra.get(key) {
                        wdet.extra.insert(key.into(), value.clone());
                    }
                }
            }
            if !has_inner {
                after.push(std::sync::Arc::new(n));
            } else if n.kind == NodeKind::Group
                && n.children.len() == 2
                && n.children[0].kind == NodeKind::Path
            {
                let mut back = n.children[0].as_ref().clone();
                let mut stroke = back.clone();
                stroke
                    .details_mut()
                    .extra
                    .insert("__css_duplicate_path".into(), json!(true));
                stroke.fill = Some(PaintValue::Solid("none".into()));
                {
                    let bdet = back.details_mut();
                    bdet.extra.insert("strokeColor".into(), json!("none"));
                    bdet.stroke_width = Some(0.);
                    bdet.stroke_style = None;
                }
                children.push(std::sync::Arc::new(back));
                after.push(std::sync::Arc::new(stroke));
                after.push(n.children[1].clone());
            } else if n.kind == NodeKind::Path {
                let mut back = n.clone();
                let mut stroke = n;
                stroke
                    .details_mut()
                    .extra
                    .insert("__css_duplicate_path".into(), json!(true));
                stroke.fill = Some(PaintValue::Solid("none".into()));
                if let Some(sdet) = stroke.details.as_deref_mut() {
                    sdet.effects.clear();
                }
                {
                    let bdet = back.details_mut();
                    bdet.extra.insert("strokeColor".into(), json!("none"));
                    bdet.stroke_width = Some(0.);
                    bdet.stroke_style = None;
                }
                children.push(std::sync::Arc::new(back));
                after.push(std::sync::Arc::new(stroke));
            } else {
                after.push(std::sync::Arc::new(n));
            }
            children.push(shadow_node(true));
            children.extend(after);
            let wdet = wrapper.details_mut();
            wdet.content_width = Some(w);
            wdet.content_height = Some(h);
            wrapper.children = children;
            n = wrapper;
        }
        let css_drop = array(a, "filter");
        if !css_drop.is_empty() {
            n.details_mut().effects.extend(css_drop.iter().map(V::json));
        }
        n
    }
    pub fn shape(&self, o: &Object, a: &Args, size: [f64; 2]) -> Result<Json> {
        self.shape_node(o, a, size).map(|n| n.to_json())
    }
    pub fn shape_node(&self, o: &Object, a: &Args, size: [f64; 2]) -> Result<SceneNode> {
        let _profile = crate::session::profile("shape");
        if crate::arrows::is_arrow(&o.kind) {
            return crate::arrows::shape(self, o, a, size).map(|j| SceneNode::from_json(&j));
        }
        let l = o.loc;
        let g = |key: &str, d: f64| length(a, key, d, &self.unit, self.dpi);
        let (mut p, fixed, mut recipe) = crate::session::geometry::memo(self, o, a, size, || {
            let mut p = BezPath::new();
            let mut fixed = None;
            let mut recipe = Json::Null;
            match o.kind.as_str() {
                "rect" | "ellipse" => {
                    let (w, h) = (size[0], size[1]);
                    if !w.is_finite() || !h.is_finite() || w <= 0. || h <= 0. {
                        return Err(self.error("E_LAYOUT", "size 需要正尺寸", l));
                    }
                    p = if o.kind == "rect" {
                        self.css_box_path(a, w, h, 0.)
                    } else {
                        kurbo::Ellipse::new((w / 2., h / 2.), (w / 2., h / 2.), 0.).to_path(0.0001)
                    };
                    fixed = Some((w, h));
                    recipe =
                        json!({"kind":o.kind,"width":w,"height":h,"radius":g("border_radius",0.)});
                    if let Some(fraction) = a
                        .get("border_radius")
                        .map(V::json)
                        .and_then(|v| v["__css_fraction"].as_f64())
                    {
                        recipe["radiusFraction"] = json!(fraction);
                    }
                }
                "line" => {
                    let (dx, dy) = crate::endpoints::line_vector(self, a, l)?;
                    let (w, h) = (dx.abs(), dy.abs());
                    let start =
                        Point::new(if dx < 0. { w } else { 0. }, if dy < 0. { h } else { 0. });
                    let end =
                        Point::new(if dx < 0. { 0. } else { w }, if dy < 0. { 0. } else { h });
                    p.move_to(start);
                    p.line_to(end);
                    fixed = Some((w, h));
                }
                "polygon" | "polyline" => {
                    let vs = array(a, "points");
                    if vs.len() < 2 {
                        return Err(self.error("E_PATH", "至少需要两个点", l));
                    }
                    for (i, v) in vs.iter().enumerate() {
                        let v = v.list();
                        if v.len() != 2 {
                            return Err(self.error("E_PATH", "点需要两个坐标", l));
                        }
                        let q = (self.len(&v[0], l)?, self.len(&v[1], l)?);
                        if i == 0 { p.move_to(q) } else { p.line_to(q) }
                    }
                    if o.kind == "polygon" {
                        p.close_path();
                    }
                }
                "star" => {
                    let count = num(a, "points", 5.) as usize;
                    if !(3..=1000).contains(&count) {
                        return Err(self.error("E_PATH", "星形顶点数须为 3–1000", l));
                    }
                    let (outer, inner) = (g("outer_radius", 10.), g("inner_radius", 5.));
                    let rot = num(a, "rotation", 0.).to_radians() - std::f64::consts::FRAC_PI_2;
                    for i in 0..count * 2 {
                        let r = if i % 2 == 0 { outer } else { inner };
                        let theta = rot + i as f64 * std::f64::consts::PI / count as f64;
                        let q = (outer + r * theta.cos(), outer + r * theta.sin());
                        if i == 0 { p.move_to(q) } else { p.line_to(q) }
                    }
                    p.close_path();
                }
                "ring" => {
                    let (r, inner) = (g("outer_radius", 10.), g("inner_radius", 5.));
                    if inner < 0. || inner >= r {
                        return Err(self.error("E_PATH", "圆环半径无效", l));
                    }
                    p = kurbo::Circle::new((r, r), r).to_path(0.0001);
                    p.extend(kurbo::Circle::new((r, r), inner).to_path(0.0001).iter());
                    recipe = json!({"kind":"ring","radius":r,"inner":inner});
                }
                "arc" | "sector" => {
                    let r = g("radius", 10.);
                    let start = num(a, "start", 0.).to_radians();
                    let sweep = (num(a, "end", 360.) - num(a, "start", 0.)).to_radians();
                    let arc = kurbo::Arc::new((r, r), (r, r), start, sweep, 0.);
                    recipe = json!({"kind":o.kind,"radius":r,"start":start,"sweep":sweep});
                    p = arc.to_path(0.0001);
                    if o.kind == "sector" {
                        p.line_to((r, r));
                        p.close_path();
                    }
                }
                "path" => {
                    let cmds = array(a, "commands");
                    let mut commands = vec![];
                    if cmds.len() > 10_000 {
                        return Err(self.error("E_LIMIT", "路径命令超过上限", l));
                    }
                    for cmd in cmds {
                        let o = cmd
                            .object()
                            .ok_or_else(|| self.error("E_PATH", "无效路径命令", l))?;
                        let o = o.borrow();
                        let c = &o.args;
                        let coord = |k: &str| length(c, k, 0., &self.unit, self.dpi);
                        let mut command = args_json(c);
                        command["kind"] = json!(o.kind);
                        for key in ["x", "y", "cx", "cy", "c1x", "c1y", "c2x", "c2y", "rx", "ry"] {
                            if c.contains_key(key) {
                                command[key] = json!(coord(key));
                            }
                        }
                        command["rotation"] = json!(num(c, "rotation", 0.).to_radians());
                        commands.push(command);
                        match o.kind.as_str() {
                            "move_to" => p.move_to((coord("x"), coord("y"))),
                            "line_to" => p.line_to((coord("x"), coord("y"))),
                            "quad_to" => {
                                p.quad_to((coord("cx"), coord("cy")), (coord("x"), coord("y")))
                            }
                            "cubic_to" => p.curve_to(
                                (coord("c1x"), coord("c1y")),
                                (coord("c2x"), coord("c2y")),
                                (coord("x"), coord("y")),
                            ),
                            "close" => p.close_path(),
                            "arc_to" => {
                                let s = p
                                    .elements()
                                    .last()
                                    .and_then(|e| match e {
                                        PathEl::MoveTo(p)
                                        | PathEl::LineTo(p)
                                        | PathEl::QuadTo(_, p)
                                        | PathEl::CurveTo(_, _, p) => Some(*p),
                                        _ => None,
                                    })
                                    .unwrap_or(Point::ORIGIN);
                                let arc = kurbo::SvgArc {
                                    from: s,
                                    to: Point::new(coord("x"), coord("y")),
                                    radii: kurbo::Vec2::new(coord("rx"), coord("ry")),
                                    x_rotation: num(c, "rotation", 0.).to_radians(),
                                    large_arc: yes(c, "large_arc", false),
                                    sweep: yes(c, "sweep", false),
                                };
                                if let Some(arc) = kurbo::Arc::from_svg_arc(&arc) {
                                    arc.to_cubic_beziers(0.0001, |p1, p2, p3| {
                                        p.curve_to(p1, p2, p3)
                                    });
                                } else {
                                    p.line_to(arc.to);
                                }
                            }
                            _ => return Err(self.error("E_PATH", "无效路径命令", l)),
                        }
                    }
                    recipe = json!({"kind":"path","commands":commands});
                }
                _ => return Err(self.error("E_TYPE", format!("{} 不能作为图形放置", o.kind), l)),
            }
            Ok((p, fixed, recipe))
        })?;
        let b = crate::geometry_recipe::analytic_bounds(&recipe, &p);
        if fixed.is_none() {
            p = Affine::translate((-b.x0, -b.y0)) * p;
        }
        let line = matches!(o.kind.as_str(), "line" | "polyline" | "arc");
        let stroke_key = if line { "line_color" } else { "border_color" };
        let color = string(a, stroke_key, if line { "#000000" } else { "none" });
        let width = length(
            a,
            if line { "line_width" } else { "border_width" },
            if color == "none" { 0. } else { 0.3 },
            "pt",
            self.dpi,
        );
        let fill = a
            .get("fill")
            .or_else(|| a.get("background"))
            .map(value_paint)
            .unwrap_or_else(|| PaintValue::Solid("none".into()));
        let stroke = self.stroke_spec(a, line, width);
        let mut n = path_scene_node(p, fill, stroke);
        if let Some((w, h)) = fixed {
            n.width = w;
            n.height = h;
        } else {
            n.width = b.width();
            n.height = b.height();
            if size[0].is_finite() {
                if b.width() <= 0. {
                    return Err(self.error("E_PATH", "零尺寸路径不能缩放该方向", l));
                }
                n.width = size[0];
            }
            if size[1].is_finite() {
                if b.height() <= 0. {
                    return Err(self.error("E_PATH", "零尺寸路径不能缩放该方向", l));
                }
                n.height = size[1];
            }
        }
        let det = n.details_mut();
        if recipe.is_object() {
            recipe["origin"] = if fixed.is_none() {
                json!([b.x0, b.y0])
            } else {
                json!([0., 0.])
            };
            det.geometry_recipe = Some(Box::new(recipe));
        }
        if fixed.is_none() {
            det.intrinsic_width = Some(b.width());
            det.intrinsic_height = Some(b.height());
        }
        let mut has_zero_angle = false;
        if o.kind == "line" {
            let (dx, dy) = crate::endpoints::line_vector(self, a, l)?;
            if dx == 0. && dy == 0. {
                det.extra
                    .insert("zeroAngle".into(), json!(num(a, "angle", 0.)));
                has_zero_angle = true;
            }
            det.extra.insert(
                "endpoints".into(),
                json!([
                    [
                        if dx < 0. { dx.abs() } else { 0. },
                        if dy < 0. { dy.abs() } else { 0. }
                    ],
                    [
                        if dx < 0. { 0. } else { dx.abs() },
                        if dy < 0. { 0. } else { dy.abs() }
                    ]
                ]),
            );
        }
        det.fill_rule = Some(string(
            a,
            "fill_rule",
            if o.kind == "ring" {
                "evenodd"
            } else {
                "nonzero"
            },
        ));
        let has_endpoints = has_zero_angle
            || ["start_head", "end_head", "start_cap", "end_cap"]
                .iter()
                .any(|k| a.contains_key(*k));
        if has_endpoints {
            let mut raw = n.to_json();
            crate::endpoints::configure(self, &mut raw, a, l)?;
            if !raw["zeroAngle"].is_null() {
                crate::endpoints::zero_layout(&mut raw);
            }
            return Ok(SceneNode::from_json(&raw));
        }
        Ok(n)
    }
    pub fn stroke_spec(&self, a: &Args, line: bool, width: f64) -> StrokeSpec {
        let p = if line { "line" } else { "border" };
        let style = string(a, &format!("{p}_style"), "solid");
        let dash = if a.contains_key(&format!("{p}_dash")) {
            array(a, &format!("{p}_dash"))
                .iter()
                .filter_map(|v| value_length(v, "pt", self.dpi))
                .collect::<Vec<_>>()
        } else {
            match style.as_str() {
                "dashed" => vec![width * 4., width * 2.],
                "dotted" => vec![width * 0.01, width * 1.5],
                "dash_dot" => vec![width * 4., width * 2., width * 0.01, width * 2.],
                _ => vec![],
            }
        };
        StrokeSpec {
            color: string(
                a,
                &format!("{p}_color"),
                if width > 0. { "#000000" } else { "none" },
            ),
            width: if style == "none" { 0. } else { width },
            opacity: num(a, &format!("{p}_opacity"), 1.),
            cap: string(
                a,
                &format!("{p}_cap"),
                if style == "dotted" { "round" } else { "butt" },
            ),
            join: string(a, &format!("{p}_join"), "miter"),
            miter_limit: num(a, &format!("{p}_miter_limit"), 4.),
            dash,
            dash_offset: length(a, &format!("{p}_dash_offset"), 0., "pt", self.dpi),
            compound: Some(if matches!(style.as_str(), "double" | "triple") {
                style
            } else {
                "single".into()
            }),
            extra: Default::default(),
        }
    }
    pub fn stroke(&self, a: &Args, line: bool, width: f64) -> Json {
        self.stroke_spec(a, line, width).to_json()
    }
    pub fn fuse(
        &mut self,
        owner: Rc<RefCell<Object>>,
        pos: Vec<V>,
        mut a: Args,
        l: Loc,
    ) -> Result<V> {
        crate::session::checkpoint(&self.file, l)?;
        crate::session::queries::mutate(owner.borrow().id);
        owner.borrow_mut().cache_identity = 0;
        self.validate_args("fuse", &mut a, &pos, l)?;
        if owner.borrow().sealed {
            return Err(self.error("E_GROUP", "组合放置后不能融合", l));
        }
        if pos.len() != 2 {
            return Err(self.error("E_ARG", "fuse 需要两个实例", l));
        }
        let objects = pos
            .iter()
            .map(|v| {
                v.object()
                    .ok_or_else(|| self.error("E_FUSE", "需要实例", l))
            })
            .collect::<Result<Vec<_>>>()?;
        if Rc::ptr_eq(&objects[0], &objects[1]) {
            return Err(self.error("E_FUSE", "需要两个不同实例", l));
        }
        let mut paths = vec![];
        let mut ids = vec![];
        for o in &objects {
            let o = o.borrow();
            if o.parent != owner.borrow().id
                || o.kind != "instance"
                || yes(&o.args, "__consumed", false)
            {
                return Err(self.error("E_FUSE", "实例必须属于当前容器且尚未融合", l));
            }
            let n = o.node.as_ref().unwrap();
            if n.kind != NodeKind::Path {
                return Err(self.error("E_FUSE", "仅矢量形状和线条实例可以融合", l));
            }
            paths.push(visible(&n.to_json()));
            ids.push(n.id.clone());
        }
        let junction = string(&a, "junction", "miter");
        let radius = length(&a, "radius", 0., &self.unit, self.dpi);
        if !matches!(junction.as_str(), "miter" | "bevel" | "round")
            || (junction == "round" && radius <= 0.)
            || (junction != "round" && a.contains_key("radius"))
        {
            return Err(self.error(
                "E_FUSE",
                "round 连接需要正 radius；其他连接不能指定 radius",
                l,
            ));
        }
        let mut best = ([0., 0.], [0., 0.], f64::INFINITY);
        if a.contains_key("points") {
            let anchors = array(&a, "points");
            if anchors.len() != 2 {
                return Err(self.error("E_FUSE", "points 需要两个实例锚点", l));
            }
            for (i, v) in anchors.iter().enumerate() {
                let instance = match v {
                    V::Anchor {
                        reference: Some(r), ..
                    } => Some(r.instance),
                    V::Geometry(q) => q.instance,
                    _ => None,
                };
                let point = self.geometry_anchor(v, None, l)?;
                if point.owner != owner.borrow().id || instance != Some(objects[i].borrow().id) {
                    return Err(self.error("E_FUSE", "points 须依次引用两个融合实例的锚点", l));
                }
                if i == 0 {
                    best.0 = [point.point.x, point.point.y];
                } else {
                    best.1 = [point.point.x, point.point.y];
                }
            }
            best.2 = (best.0[0] - best.1[0]).hypot(best.0[1] - best.1[1]);
        } else {
            let pa = points(&paths[0], 0.0001);
            let pb = points(&paths[1], 0.0001);
            best = nearest::boundaries(&pa, &pb);
            if !intersection(&paths[0], &paths[1]).is_empty() {
                best.1 = best.0;
                best.2 = 0.;
            }
        }
        if !best.2.is_finite() {
            return Err(self.error("E_FUSE", "连接对象没有可用边界", l));
        }
        if best.2 > 1e-6 && !a.contains_key("bridge_width") {
            return Err(self.error("E_FUSE", "有间隙时需要 bridge_width", l));
        }
        let width = length(&a, "bridge_width", 0., &self.unit, self.dpi);
        if a.contains_key("bridge_width") && width <= 0. {
            return Err(self.error("E_VALUE", "连接宽度必须为正", l));
        }
        if junction == "round" && best.2 > 1e-6 && radius > best.2 / 2. {
            return Err(self.error("E_FUSE", "圆角半径超过连接长度", l));
        }
        let mut bridge = BezPath::new();
        if best.2 > 1e-8 {
            if junction == "bevel" {
                let ux = (best.1[0] - best.0[0]) / best.2;
                let uy = (best.1[1] - best.0[1]) / best.2;
                let nx = -uy * width / 2.;
                let ny = ux * width / 2.;
                let trim = (width / 2.).min(best.2 / 4.);
                let (s, t) = (best.0, best.1);
                for (i, q) in [
                    (s[0] - ux * trim, s[1] - uy * trim),
                    (s[0] + ux * trim + nx, s[1] + uy * trim + ny),
                    (t[0] - ux * trim + nx, t[1] - uy * trim + ny),
                    (t[0] + ux * trim, t[1] + uy * trim),
                    (t[0] - ux * trim - nx, t[1] - uy * trim - ny),
                    (s[0] + ux * trim - nx, s[1] + uy * trim - ny),
                ]
                .iter()
                .enumerate()
                {
                    if i == 0 {
                        bridge.move_to(*q)
                    } else {
                        bridge.line_to(*q)
                    }
                }
                bridge.close_path();
            } else {
                bridge.move_to((best.0[0], best.0[1]));
                bridge.line_to((best.1[0], best.1[1]));
                bridge = outline(
                    &bridge,
                    &json!({"width":width,"cap":if junction=="round"{"round"}else{"butt"}}),
                );
            }
        }
        if junction == "round" {
            let contact = if best.2 <= 1e-8 {
                kurbo::Circle::new((best.0[0], best.0[1]), 0.01).to_path(0.0001)
            } else {
                bridge.clone()
            };
            if paths
                .iter()
                .any(|p| intersection(p, &contact).area().abs() <= 1e-10)
            {
                return Err(self.error("E_FUSE", "轮廓与连接段没有接触；请使用自动最近轮廓点", l));
            }
        }
        let mut combined = union(&union(&paths[0], &paths[1]), &bridge);
        if junction == "round" {
            let stroke = json!({"width":radius*2.,"cap":"round","join":"round"});
            let expanded = union(&combined, &outline(&combined, &stroke));
            let closed = difference(&expanded, &outline(&expanded, &stroke));
            let additions = difference(&closed, &combined);
            let reach = width / 2. + radius * 2.;
            let region = union(
                &kurbo::Circle::new((best.0[0], best.0[1]), reach).to_path(0.0001),
                &kurbo::Circle::new((best.1[0], best.1[1]), reach).to_path(0.0001),
            );
            combined = union(&combined, &intersection(&additions, &region));
        }
        let bounds = combined.bounding_box();
        let mut n = path_node(
            Affine::translate((-bounds.x0, -bounds.y0)) * combined,
            a.get("fill").map(V::json).unwrap_or(json!("none")),
            "none",
            0.,
        );
        n["geometryRecipe"] = json!({"kind":"fuse","origin":[bounds.x0,bounds.y0],"nodes":[objects[0].borrow().node,objects[1].borrow().node],"points":[best.0,best.1],"width":width,"radius":radius,"junction":junction,"bevel":bridge.to_svg()});
        // Fusion has no outline unless the caller supplies one. Ordinary shape
        // defaults must not add a black border to a filled union.
        a.entry("border_color".into())
            .or_insert_with(|| V::text("none"));
        n["strokeStyle"] = self.stroke(&a, false, length(&a, "border_width", 0.3, "pt", self.dpi));
        n["fillRule"] = json!(string(&a, "fill_rule", "evenodd"));
        n["opacity"] = json!(num(&a, "opacity", 1.));
        n["x"] = json!(bounds.x0);
        n["y"] = json!(bounds.y0);
        self.serial += 1;
        n["id"] = json!(format!("fused-{}", self.serial));
        let fused = std::sync::Arc::new(SceneNode::from_json(&n));
        owner.borrow_mut().nodes.retain(|n| !ids.contains(&n.id));
        owner.borrow_mut().nodes.push(fused.clone());
        let mut record = a.clone();
        record.insert("__left".into(), V::num(objects[0].borrow().id as f64));
        record.insert("__right".into(), V::num(objects[1].borrow().id as f64));
        for o in objects {
            o.borrow_mut()
                .args
                .insert("__consumed".into(), V::Bool(true));
        }
        let v = self.object("instance", a, l);
        let o = v.object().unwrap();
        let mut o = o.borrow_mut();
        record.insert("__result_id".into(), V::num(o.id as f64));
        if owner.borrow().kind == "group" {
            owner.borrow_mut().layers.push(("__fuse".into(), record));
        }
        o.parent = owner.borrow().id;
        o.width = bounds.width();
        o.height = bounds.height();
        o.node = Some(fused);
        drop(o);
        Ok(v)
    }
}
