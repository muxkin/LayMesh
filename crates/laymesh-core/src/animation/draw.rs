//! Geometry eligibility shared by diagnostics and retained drawing.
use crate::scene_ir::{NodeKind, PaintValue, SceneNode};
use kurbo::{BezPath, ParamCurveArclen};

pub fn eligible(node: &SceneNode) -> bool {
    if node.kind == NodeKind::Group {
        return node.children.iter().any(|c| eligible(c));
    }
    if node.kind != NodeKind::Path {
        return false;
    }
    let fill_str = node.fill.as_ref().and_then(PaintValue::as_str).unwrap_or("none");
    let Some(det) = node.details() else {
        return false;
    };
    let Some(st) = det.stroke_style.as_deref() else {
        return false;
    };
    !crate::color::visible(fill_str)
        && crate::color::visible(&st.color)
        && st.width > 0.
        && st.opacity > 0.
        && det
            .d
            .as_deref()
            .and_then(|d| BezPath::from_svg(d).ok())
            .is_some_and(|p| p.segments().map(|s| s.arclen(1e-6)).sum::<f64>() > 1e-10)
}
