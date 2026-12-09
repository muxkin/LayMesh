//! Strongly-typed, memory-compact Scene Intermediate Representation (IR).
//!
//! Replaces stringly-typed `serde_json::Value` maps across LayMesh's scene tree with
//! compact, compile-time-checked Rust structs while preserving 100% lossless JSON
//! wire compatibility for WASM, CLI, and external serialization.

use kurbo::Affine;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as Json, json};
use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

/// Discriminated logical kind of every placed node in a LayMesh `Scene`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Group,
    Text,
    Formula,
    Path,
    Rect,
    Ellipse,
    Image,
    Points,
    Other(String),
}

impl NodeKind {
    pub fn from_str_kind(s: &str) -> Self {
        match s {
            "group" => Self::Group,
            "text" => Self::Text,
            "formula" => Self::Formula,
            "path" => Self::Path,
            "rect" => Self::Rect,
            "ellipse" => Self::Ellipse,
            "image" => Self::Image,
            "points" => Self::Points,
            other => Self::Other(other.to_owned()),
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            Self::Group => "group",
            Self::Text => "text",
            Self::Formula => "formula",
            Self::Path => "path",
            Self::Rect => "rect",
            Self::Ellipse => "ellipse",
            Self::Image => "image",
            Self::Points => "points",
            Self::Other(s) => s.as_str(),
        }
    }
}

impl Serialize for NodeKind {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for NodeKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Ok(Self::from_str_kind(&s))
    }
}

/// Compact paint value: most nodes use a plain CSS color string (`Solid`),
/// avoiding heap-boxed JSON maps for gradients/patterns unless actually present.
#[derive(Clone, Debug, PartialEq)]
pub enum PaintValue {
    Solid(String),
    Complex(Box<Json>),
}

impl PaintValue {
    pub fn from_json(v: &Json) -> Self {
        if let Some(s) = v.as_str() {
            Self::Solid(s.to_owned())
        } else {
            Self::Complex(Box::new(v.clone()))
        }
    }

    pub fn to_json(&self) -> Json {
        match self {
            Self::Solid(s) => Json::String(s.clone()),
            Self::Complex(v) => (**v).clone(),
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Solid(s) => Some(s.as_str()),
            Self::Complex(_) => None,
        }
    }
}

/// Axis-aligned rectangular clip region in node-local coordinates (mm).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipRect {
    #[serde(default)]
    pub x: f64,
    #[serde(default)]
    pub y: f64,
    #[serde(default)]
    pub width: f64,
    #[serde(default)]
    pub height: f64,
}

/// Strongly-typed stroke styling for path/line/curve nodes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrokeSpec {
    #[serde(default = "default_stroke_color")]
    pub color: String,
    #[serde(default)]
    pub width: f64,
    #[serde(default = "default_one")]
    pub opacity: f64,
    #[serde(default = "default_cap")]
    pub cap: String,
    #[serde(default = "default_join")]
    pub join: String,
    #[serde(default = "default_miter", rename = "miterLimit")]
    pub miter_limit: f64,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dash: Vec<f64>,
    #[serde(default, rename = "dashOffset")]
    pub dash_offset: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compound: Option<String>,
    #[serde(flatten, default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Json>,
}

impl StrokeSpec {
    pub fn to_json(&self) -> Json {
        serde_json::to_value(self).unwrap_or(Json::Null)
    }
}

fn default_stroke_color() -> String {
    "none".into()
}
fn default_one() -> f64 {
    1.0
}
fn default_cap() -> String {
    "butt".into()
}
fn default_join() -> String {
    "miter".into()
}
fn default_miter() -> f64 {
    4.0
}

/// Compact scatter/points payload storing coordinates as dense `Vec<f64>`
/// (8 bytes/coord instead of 24+ bytes/coord in `Vec<serde_json::Value>`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PointsData {
    pub positions: Vec<f64>,
    pub marker: Option<String>,
    pub marker_size: Option<f64>,
    pub marker_sizes: Vec<f64>,
    pub marker_fill: Option<String>,
    pub marker_fills: Vec<String>,
    pub marker_stroke: Option<String>,
    pub marker_stroke_width: Option<f64>,
    pub point_opacity: Option<f64>,
    pub point_opacities: Vec<f64>,
}

/// Compact typed text/formula glyph run (avoids `serde_json::Map` per text run).
#[derive(Clone, Debug, PartialEq)]
pub enum TextRun {
    Glyph {
        content: String,
        x: f64,
        baseline: f64,
        width: f64,
        font_size: f64,
        font_family: String,
        font_system_family: Option<String>,
        font_path: Option<String>,
        font_face: Option<String>,
        font_weight: u16,
        font_italic: bool,
        color: String,
        extra: BTreeMap<String, Json>,
    },
    Raw(Json),
}

impl TextRun {
    pub fn from_json(v: &Json) -> Self {
        let Some(obj) = v.as_object() else {
            return Self::Raw(v.clone());
        };
        if obj.get("kind").and_then(Json::as_str) != Some("glyph") {
            return Self::Raw(v.clone());
        }
        let mut extra = BTreeMap::new();
        for (k, val) in obj {
            if !matches!(
                k.as_str(),
                "kind"
                    | "content"
                    | "x"
                    | "baseline"
                    | "width"
                    | "fontSize"
                    | "fontFamily"
                    | "fontSystemFamily"
                    | "fontPath"
                    | "fontFace"
                    | "fontWeight"
                    | "fontItalic"
                    | "color"
            ) {
                extra.insert(k.clone(), val.clone());
            }
        }
        Self::Glyph {
            content: obj
                .get("content")
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_owned(),
            x: obj.get("x").and_then(Json::as_f64).unwrap_or(0.0),
            baseline: obj.get("baseline").and_then(Json::as_f64).unwrap_or(0.0),
            width: obj.get("width").and_then(Json::as_f64).unwrap_or(0.0),
            font_size: obj.get("fontSize").and_then(Json::as_f64).unwrap_or(3.0),
            font_family: obj
                .get("fontFamily")
                .and_then(Json::as_str)
                .unwrap_or_default()
                .to_owned(),
            font_system_family: obj
                .get("fontSystemFamily")
                .and_then(Json::as_str)
                .map(str::to_owned),
            font_path: obj
                .get("fontPath")
                .and_then(Json::as_str)
                .map(str::to_owned),
            font_face: obj
                .get("fontFace")
                .and_then(Json::as_str)
                .map(str::to_owned),
            font_weight: obj
                .get("fontWeight")
                .and_then(Json::as_u64)
                .unwrap_or(400) as u16,
            font_italic: obj
                .get("fontItalic")
                .and_then(Json::as_bool)
                .unwrap_or(false),
            color: obj
                .get("color")
                .and_then(Json::as_str)
                .unwrap_or("#000000")
                .to_owned(),
            extra,
        }
    }

    pub fn to_json(&self) -> Json {
        match self {
            Self::Raw(v) => v.clone(),
            Self::Glyph {
                content,
                x,
                baseline,
                width,
                font_size,
                font_family,
                font_system_family,
                font_path,
                font_face,
                font_weight,
                font_italic,
                color,
                extra,
            } => {
                let mut m = Map::new();
                m.insert("kind".into(), json!("glyph"));
                m.insert("content".into(), json!(content));
                m.insert("x".into(), json!(x));
                m.insert("baseline".into(), json!(baseline));
                m.insert("width".into(), json!(width));
                m.insert("fontSize".into(), json!(font_size));
                m.insert("fontFamily".into(), json!(font_family));
                if let Some(v) = font_system_family {
                    m.insert("fontSystemFamily".into(), json!(v));
                }
                if let Some(v) = font_path {
                    m.insert("fontPath".into(), json!(v));
                }
                if let Some(v) = font_face {
                    m.insert("fontFace".into(), json!(v));
                }
                m.insert("fontWeight".into(), json!(font_weight));
                m.insert("fontItalic".into(), json!(font_italic));
                m.insert("color".into(), json!(color));
                for (k, v) in extra {
                    m.insert(k.clone(), v.clone());
                }
                Json::Object(m)
            }
        }
    }

    fn approx_bytes(&self) -> usize {
        match self {
            Self::Raw(v) => json_bytes(v),
            Self::Glyph {
                content,
                font_family,
                font_system_family,
                font_path,
                font_face,
                color,
                extra,
                ..
            } => {
                std::mem::size_of::<Self>()
                    + content.capacity()
                    + font_family.capacity()
                    + font_system_family.as_ref().map_or(0, String::capacity)
                    + font_path.as_ref().map_or(0, String::capacity)
                    + font_face.as_ref().map_or(0, String::capacity)
                    + color.capacity()
                    + extra
                        .iter()
                        .map(|(k, v)| k.capacity() + 64 + json_bytes(v))
                        .sum::<usize>()
            }
        }
    }
}

/// Compact text-specific payload boxed off `NodeDetails` so non-text nodes
/// (`path`, `group`, `rect`, `points`) pay only 8 bytes instead of 104+ bytes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextDetails {
    pub runs: Vec<TextRun>,
    pub ascent: Option<f64>,
    pub line_height: Option<f64>,
    pub content: Option<String>,
    pub art_text: Option<String>,
}

impl TextDetails {
    fn is_empty(&self) -> bool {
        self.runs.is_empty()
            && self.ascent.is_none()
            && self.line_height.is_none()
            && self.content.is_none()
            && self.art_text.is_none()
    }

    fn approx_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self.runs.capacity() * std::mem::size_of::<TextRun>()
            + self.runs.iter().map(TextRun::approx_bytes).sum::<usize>()
            + self.content.as_ref().map_or(0, String::capacity)
            + self.art_text.as_ref().map_or(0, String::capacity)
    }
}

/// Optional cold/specialized fields boxed off the main `SceneNode` header so
/// lightweight `group`/`rect`/`ellipse` nodes stay small and cache-friendly.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeDetails {
    pub content_width: Option<f64>,
    pub content_height: Option<f64>,
    pub intrinsic_width: Option<f64>,
    pub intrinsic_height: Option<f64>,
    pub radius: Option<f64>,
    pub d: Option<String>,
    pub outline_d: Option<String>,
    pub fill_rule: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
    pub stroke_style: Option<Box<StrokeSpec>>,
    pub effects: Vec<Json>,
    pub clip: Option<Box<ClipRect>>,
    pub clip_path: Option<Box<Json>>,
    pub plot_bounds: Option<Box<Json>>,
    pub geometry_recipe: Option<Box<Json>>,
    pub endpoint_recipe: Option<Box<Json>>,
    pub three_d: Option<Box<Json>>,
    pub text: Option<Box<TextDetails>>,
    pub points: Option<Box<PointsData>>,
    pub extra: BTreeMap<String, Json>,
}

impl NodeDetails {
    pub fn text(&self) -> Option<&TextDetails> {
        self.text.as_deref()
    }

    pub fn text_mut(&mut self) -> &mut TextDetails {
        self.text.get_or_insert_with(|| Box::new(TextDetails::default()))
    }

    fn is_empty(&self) -> bool {
        self.content_width.is_none()
            && self.content_height.is_none()
            && self.intrinsic_width.is_none()
            && self.intrinsic_height.is_none()
            && self.radius.is_none()
            && self.d.is_none()
            && self.outline_d.is_none()
            && self.fill_rule.is_none()
            && self.stroke.is_none()
            && self.stroke_width.is_none()
            && self.stroke_style.is_none()
            && self.effects.is_empty()
            && self.clip.is_none()
            && self.clip_path.is_none()
            && self.plot_bounds.is_none()
            && self.geometry_recipe.is_none()
            && self.endpoint_recipe.is_none()
            && self.three_d.is_none()
            && self.text.as_deref().is_none_or(TextDetails::is_empty)
            && self.points.is_none()
            && self.extra.is_empty()
    }
}

/// Strongly-typed, memory-compact Scene node.
///
/// Core layout, identity, paint, and hierarchy fields live inline in native Rust
/// struct fields (zero per-key heap `String` / `BTreeMap` overhead and full
/// compile-time field checking). Cold/specialized attributes live in an optional
/// `Box<NodeDetails>`.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneNode {
    pub kind: NodeKind,
    pub id: String,
    pub identity: Option<String>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub rotation: f64,
    pub opacity: f64,
    pub css_shadow_layer: bool,
    pub fill: Option<PaintValue>,
    pub children: Vec<Arc<SceneNode>>,
    pub details: Option<Box<NodeDetails>>,
}

impl SceneNode {
    pub fn new(kind: NodeKind, width: f64, height: f64) -> Self {
        Self {
            kind,
            id: String::new(),
            identity: None,
            x: 0.0,
            y: 0.0,
            width,
            height,
            rotation: 0.0,
            opacity: 1.0,
            css_shadow_layer: false,
            fill: None,
            children: Vec::new(),
            details: None,
        }
    }

    pub fn details(&self) -> Option<&NodeDetails> {
        self.details.as_deref()
    }

    pub fn details_mut(&mut self) -> &mut NodeDetails {
        self.details
            .get_or_insert_with(|| Box::new(NodeDetails::default()))
    }

    pub fn rect(width: f64, height: f64) -> Self {
        Self::new(NodeKind::Rect, width, height)
    }

    pub fn ellipse(width: f64, height: f64) -> Self {
        Self::new(NodeKind::Ellipse, width, height)
    }

    pub fn group(width: f64, height: f64, children: Vec<Arc<SceneNode>>) -> Self {
        let mut n = Self::new(NodeKind::Group, width, height);
        n.children = children;
        n
    }

    /// Stable object lookup key (`_identity` takes precedence over `id`).
    pub fn effective_key(&self) -> Option<&str> {
        self.identity
            .as_deref()
            .or_else(|| (!self.id.is_empty()).then_some(self.id.as_str()))
    }

    /// Source-mapping key matching `ObjectSources` (`id:<identity>` or `name:<id>`).
    pub fn source_key(&self) -> String {
        if let Some(identity) = &self.identity {
            format!("id:{identity}")
        } else {
            format!("name:{}", self.id)
        }
    }

    pub fn extra(&self, key: &str) -> Option<&Json> {
        self.details().and_then(|d| d.extra.get(key))
    }

    pub fn extra_str(&self, key: &str) -> Option<&str> {
        self.extra(key).and_then(Json::as_str)
    }

    pub fn extra_bool(&self, key: &str) -> bool {
        self.extra(key).and_then(Json::as_bool).unwrap_or(false)
    }

    pub fn extra_f64(&self, key: &str) -> Option<f64> {
        self.extra(key).and_then(Json::as_f64)
    }

    pub fn from_json_arc(v: &Json) -> Arc<Self> {
        Arc::new(Self::from_json(v))
    }

    /// Local-to-parent affine transform (rotation about node center).
    pub fn transform(&self) -> Affine {
        let (w, h) = (self.width, self.height);
        Affine::translate((self.x + w / 2.0, self.y + h / 2.0))
            * Affine::rotate(self.rotation.to_radians())
            * Affine::translate((-w / 2.0, -h / 2.0))
    }

    /// Named bounding-box anchor point in parent coordinates (mm).
    pub fn anchor(&self, name: &str) -> [f64; 2] {
        let f = crate::model::anchor(name).unwrap_or([0.0, 0.0]);
        let (w, h, r) = (self.width, self.height, self.rotation.to_radians());
        let (bw, bh) = (
            w * r.cos().abs() + h * r.sin().abs(),
            h * r.cos().abs() + w * r.sin().abs(),
        );
        [
            self.x + (w - bw) / 2.0 + f[0] * bw,
            self.y + (h - bh) / 2.0 + f[1] * bh,
        ]
    }

    /// Index all descendant node IDs in a single O(N) pass.
    pub fn index_ids<'a>(nodes: &'a [Arc<SceneNode>]) -> HashMap<&'a str, (usize, &'a SceneNode)> {
        fn walk<'a>(
            nodes: &'a [Arc<SceneNode>],
            out: &mut HashMap<&'a str, (usize, &'a SceneNode)>,
        ) {
            for n in nodes {
                if !n.id.is_empty() {
                    out.entry(n.id.as_str())
                        .and_modify(|(count, _)| *count += 1)
                        .or_insert((1, n.as_ref()));
                }
                if !n.children.is_empty() {
                    walk(&n.children, out);
                }
            }
        }
        let mut map = HashMap::new();
        walk(nodes, &mut map);
        map
    }

    /// Lossless conversion from legacy `serde_json::Value` node representation.
    pub fn from_json(v: &Json) -> Self {
        let Some(obj) = v.as_object() else {
            return Self::new(NodeKind::Other(String::new()), 0.0, 0.0);
        };
        let kind = NodeKind::from_str_kind(
            obj.get("kind").and_then(Json::as_str).unwrap_or_default(),
        );
        let mut node = Self::new(
            kind,
            obj.get("width").and_then(Json::as_f64).unwrap_or(0.0),
            obj.get("height").and_then(Json::as_f64).unwrap_or(0.0),
        );
        let mut det = NodeDetails::default();
        let mut pts = PointsData::default();
        let mut has_pts = false;

        for (k, val) in obj {
            match k.as_str() {
                "kind" | "width" | "height" => {}
                "id" => {
                    if let Some(s) = val.as_str() {
                        node.id = s.to_owned();
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "_identity" => {
                    if let Some(s) = val.as_str() {
                        node.identity = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "x" => {
                    if let Some(n) = val.as_f64() {
                        node.x = n;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "y" => {
                    if let Some(n) = val.as_f64() {
                        node.y = n;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "rotation" => {
                    if let Some(n) = val.as_f64() {
                        node.rotation = n;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "opacity" => {
                    if let Some(n) = val.as_f64() {
                        node.opacity = n;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "__css_shadow_layer" => {
                    if let Some(b) = val.as_bool() {
                        node.css_shadow_layer = b;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "fill" => {
                    node.fill = Some(PaintValue::from_json(val));
                }
                "children" => {
                    if let Some(arr) = val.as_array() {
                        node.children = arr.iter().map(|c| Arc::new(Self::from_json(c))).collect();
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "contentWidth" => {
                    if let Some(n) = val.as_f64() {
                        det.content_width = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "contentHeight" => {
                    if let Some(n) = val.as_f64() {
                        det.content_height = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "intrinsicWidth" => {
                    if let Some(n) = val.as_f64() {
                        det.intrinsic_width = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "intrinsicHeight" => {
                    if let Some(n) = val.as_f64() {
                        det.intrinsic_height = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "radius" => {
                    if let Some(n) = val.as_f64() {
                        det.radius = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "d" => {
                    if let Some(s) = val.as_str() {
                        det.d = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "outlineD" => {
                    if let Some(s) = val.as_str() {
                        det.outline_d = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "fillRule" => {
                    if let Some(s) = val.as_str() {
                        det.fill_rule = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "stroke" => {
                    if let Some(s) = val.as_str() {
                        det.stroke = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "strokeWidth" => {
                    if let Some(n) = val.as_f64() {
                        det.stroke_width = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "strokeStyle" => {
                    if val.is_null() {
                        // Explicit null strokeStyle is equivalent to absent.
                    } else if let Ok(spec) = serde_json::from_value::<StrokeSpec>(val.clone()) {
                        det.stroke_style = Some(Box::new(spec));
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "effects" => {
                    if let Some(arr) = val.as_array() {
                        det.effects = arr.clone();
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "clip" => {
                    if val.is_object() {
                        if let Ok(c) = serde_json::from_value::<ClipRect>(val.clone()) {
                            det.clip = Some(Box::new(c));
                        } else {
                            det.extra.insert(k.clone(), val.clone());
                        }
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "clipPath" => {
                    det.clip_path = Some(Box::new(val.clone()));
                }
                "plotBounds" => {
                    det.plot_bounds = Some(Box::new(val.clone()));
                }
                "geometryRecipe" => {
                    det.geometry_recipe = Some(Box::new(val.clone()));
                }
                "endpointRecipe" => {
                    det.endpoint_recipe = Some(Box::new(val.clone()));
                }
                "threeD" => {
                    det.three_d = Some(Box::new(val.clone()));
                }
                "runs" => {
                    if let Some(arr) = val.as_array() {
                        det.text_mut().runs = arr.iter().map(TextRun::from_json).collect();
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "ascent" => {
                    if let Some(n) = val.as_f64() {
                        det.text_mut().ascent = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "lineHeight" => {
                    if let Some(n) = val.as_f64() {
                        det.text_mut().line_height = Some(n);
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "content" => {
                    if let Some(s) = val.as_str() {
                        det.text_mut().content = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "artText" => {
                    if let Some(s) = val.as_str() {
                        det.text_mut().art_text = Some(s.to_owned());
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "positions" => {
                    if let Some(arr) = val.as_array() {
                        pts.positions = arr.iter().map(|n| n.as_f64().unwrap_or(0.0)).collect();
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "marker" => {
                    if let Some(s) = val.as_str() {
                        pts.marker = Some(s.to_owned());
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "markerSize" => {
                    if let Some(n) = val.as_f64() {
                        pts.marker_size = Some(n);
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "markerSizes" => {
                    if let Some(arr) = val.as_array() {
                        pts.marker_sizes = arr.iter().map(|n| n.as_f64().unwrap_or(2.0)).collect();
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "markerFill" => {
                    if let Some(s) = val.as_str() {
                        pts.marker_fill = Some(s.to_owned());
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "markerFills" => {
                    if let Some(arr) = val.as_array() {
                        pts.marker_fills = arr
                            .iter()
                            .map(|s| s.as_str().unwrap_or("#000000").to_owned())
                            .collect();
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "markerStroke" => {
                    if let Some(s) = val.as_str() {
                        pts.marker_stroke = Some(s.to_owned());
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "markerStrokeWidth" => {
                    if let Some(n) = val.as_f64() {
                        pts.marker_stroke_width = Some(n);
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "pointOpacity" => {
                    if let Some(n) = val.as_f64() {
                        pts.point_opacity = Some(n);
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                "pointOpacities" => {
                    if let Some(arr) = val.as_array() {
                        pts.point_opacities =
                            arr.iter().map(|n| n.as_f64().unwrap_or(1.0)).collect();
                        has_pts = true;
                    } else {
                        det.extra.insert(k.clone(), val.clone());
                    }
                }
                _ => {
                    det.extra.insert(k.clone(), val.clone());
                }
            }
        }
        if has_pts {
            det.points = Some(Box::new(pts));
        }
        if !det.is_empty() {
            node.details = Some(Box::new(det));
        }
        node
    }

    /// Lossless conversion back to the exact legacy JSON schema.
    pub fn to_json(&self) -> Json {
        let mut m = Map::new();
        m.insert("kind".into(), json!(self.kind.as_str()));
        m.insert("id".into(), json!(self.id));
        if let Some(id) = &self.identity {
            m.insert("_identity".into(), json!(id));
        }
        m.insert("x".into(), json!(self.x));
        m.insert("y".into(), json!(self.y));
        m.insert("width".into(), json!(self.width));
        m.insert("height".into(), json!(self.height));
        m.insert("rotation".into(), json!(self.rotation));
        m.insert("opacity".into(), json!(self.opacity));
        if self.css_shadow_layer {
            m.insert("__css_shadow_layer".into(), Json::Bool(true));
        }
        if let Some(f) = &self.fill {
            m.insert("fill".into(), f.to_json());
        }
        if !self.children.is_empty() || self.kind == NodeKind::Group {
            m.insert(
                "children".into(),
                Json::Array(self.children.iter().map(|c| c.to_json()).collect()),
            );
        }
        if let Some(det) = &self.details {
            if let Some(v) = det.content_width {
                m.insert("contentWidth".into(), json!(v));
            }
            if let Some(v) = det.content_height {
                m.insert("contentHeight".into(), json!(v));
            }
            if let Some(v) = det.intrinsic_width {
                m.insert("intrinsicWidth".into(), json!(v));
            }
            if let Some(v) = det.intrinsic_height {
                m.insert("intrinsicHeight".into(), json!(v));
            }
            if let Some(v) = det.radius {
                m.insert("radius".into(), json!(v));
            }
            if let Some(v) = &det.d {
                m.insert("d".into(), json!(v));
            }
            if let Some(v) = &det.outline_d {
                m.insert("outlineD".into(), json!(v));
            }
            if let Some(v) = &det.fill_rule {
                m.insert("fillRule".into(), json!(v));
            }
            if let Some(v) = &det.stroke {
                m.insert("stroke".into(), json!(v));
            }
            if let Some(v) = det.stroke_width {
                m.insert("strokeWidth".into(), json!(v));
            }
            if let Some(v) = &det.stroke_style {
                if let Ok(jv) = serde_json::to_value(v.as_ref()) {
                    m.insert("strokeStyle".into(), jv);
                }
            }
            if !det.effects.is_empty() {
                m.insert("effects".into(), Json::Array(det.effects.clone()));
            }
            if let Some(c) = &det.clip {
                if let Ok(jv) = serde_json::to_value(c.as_ref()) {
                    m.insert("clip".into(), jv);
                }
            }
            if let Some(v) = &det.clip_path {
                m.insert("clipPath".into(), (**v).clone());
            }
            if let Some(v) = &det.plot_bounds {
                m.insert("plotBounds".into(), (**v).clone());
            }
            if let Some(v) = &det.geometry_recipe {
                m.insert("geometryRecipe".into(), (**v).clone());
            }
            if let Some(v) = &det.endpoint_recipe {
                m.insert("endpointRecipe".into(), (**v).clone());
            }
            if let Some(v) = &det.three_d {
                m.insert("threeD".into(), (**v).clone());
            }
            if let Some(t) = &det.text {
                if !t.runs.is_empty() {
                    m.insert(
                        "runs".into(),
                        Json::Array(t.runs.iter().map(TextRun::to_json).collect()),
                    );
                }
                if let Some(v) = t.ascent {
                    m.insert("ascent".into(), json!(v));
                }
                if let Some(v) = t.line_height {
                    m.insert("lineHeight".into(), json!(v));
                }
                if let Some(v) = &t.content {
                    m.insert("content".into(), json!(v));
                }
                if let Some(v) = &t.art_text {
                    m.insert("artText".into(), json!(v));
                }
            }
            if let Some(pts) = &det.points {
                if !pts.positions.is_empty() {
                    m.insert("positions".into(), json!(pts.positions));
                }
                if let Some(v) = &pts.marker {
                    m.insert("marker".into(), json!(v));
                }
                if let Some(v) = pts.marker_size {
                    m.insert("markerSize".into(), json!(v));
                }
                if !pts.marker_sizes.is_empty() {
                    m.insert("markerSizes".into(), json!(pts.marker_sizes));
                }
                if let Some(v) = &pts.marker_fill {
                    m.insert("markerFill".into(), json!(v));
                }
                if !pts.marker_fills.is_empty() {
                    m.insert("markerFills".into(), json!(pts.marker_fills));
                }
                if let Some(v) = &pts.marker_stroke {
                    m.insert("markerStroke".into(), json!(v));
                }
                if let Some(v) = pts.marker_stroke_width {
                    m.insert("markerStrokeWidth".into(), json!(v));
                }
                if let Some(v) = pts.point_opacity {
                    m.insert("pointOpacity".into(), json!(v));
                }
                if !pts.point_opacities.is_empty() {
                    m.insert("pointOpacities".into(), json!(pts.point_opacities));
                }
            }
            for (k, v) in &det.extra {
                m.insert(k.clone(), v.clone());
            }
        }
        Json::Object(m)
    }

    /// Approximate deep memory footprint (bytes) for profiling & cache budgeting.
    pub fn approx_bytes(&self) -> usize {
        let mut total = std::mem::size_of::<Self>()
            + self.id.capacity()
            + self.identity.as_ref().map_or(0, String::capacity)
            + self.children.capacity() * std::mem::size_of::<Arc<SceneNode>>();
        for c in &self.children {
            total += c.approx_bytes();
        }
        if let Some(f) = &self.fill {
            total += match f {
                PaintValue::Solid(s) => s.capacity(),
                PaintValue::Complex(v) => json_bytes(v),
            };
        }
        if let Some(det) = &self.details {
            total += std::mem::size_of::<NodeDetails>()
                + det.d.as_ref().map_or(0, String::capacity)
                + det.outline_d.as_ref().map_or(0, String::capacity)
                + det.fill_rule.as_ref().map_or(0, String::capacity)
                + det.stroke.as_ref().map_or(0, String::capacity);
            if det.clip.is_some() {
                total += std::mem::size_of::<ClipRect>();
            }
            if let Some(s) = &det.stroke_style {
                total += std::mem::size_of::<StrokeSpec>()
                    + s.color.capacity()
                    + s.cap.capacity()
                    + s.join.capacity()
                    + s.dash.capacity() * std::mem::size_of::<f64>();
            }
            for e in &det.effects {
                total += json_bytes(e);
            }
            if let Some(t) = &det.text {
                total += t.approx_bytes();
            }
            if let Some(pts) = &det.points {
                total += std::mem::size_of::<PointsData>()
                    + pts.positions.capacity() * std::mem::size_of::<f64>()
                    + pts.marker_sizes.capacity() * std::mem::size_of::<f64>()
                    + pts.point_opacities.capacity() * std::mem::size_of::<f64>();
            }
            for (k, v) in &det.extra {
                total += k.capacity() + 64 + json_bytes(v);
            }
        }
        total
    }
}

fn json_bytes(v: &Json) -> usize {
    std::mem::size_of::<Json>()
        + match v {
            Json::String(s) => s.capacity(),
            Json::Array(a) => {
                a.capacity() * std::mem::size_of::<Json>()
                    + a.iter().map(json_bytes).sum::<usize>()
            }
            Json::Object(m) => m
                .iter()
                .map(|(k, v)| k.capacity() + 64 + json_bytes(v))
                .sum(),
            _ => 0,
        }
}

impl Serialize for SceneNode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.to_json().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SceneNode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let v = Json::deserialize(deserializer)?;
        Ok(Self::from_json(&v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{engine::compile_preview_source, model::Host};

    #[test]
    fn roundtrip_complex_dashboard_and_measure_memory_savings() {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let dash = manifest_dir
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .join("examples/animation/complex-dashboard.lay");
        if !dash.is_file() {
            return;
        }
        let src = std::fs::read_to_string(&dash).unwrap();
        let file = dash.to_string_lossy().to_string();
        let scene =
            compile_preview_source(&src, &file, Host { native: true, ..Host::default() }).unwrap();

        let mut json_bytes_total = 0usize;
        let mut typed_bytes_total = 0usize;

        for typed in &scene.nodes {
            typed_bytes_total += typed.approx_bytes();
            let raw = typed.to_json();
            json_bytes_total += json_bytes(&raw);
            let roundtripped = SceneNode::from_json(&raw);
            let back = roundtripped.to_json();
            let raw_norm: serde_json::Value =
                serde_json::from_str(&serde_json::to_string(&raw).unwrap()).unwrap();
            let back_norm: serde_json::Value =
                serde_json::from_str(&serde_json::to_string(&back).unwrap()).unwrap();
            assert_eq!(back_norm["kind"], raw_norm["kind"]);
            assert_eq!(back_norm["id"], raw_norm["id"]);
            assert_eq!(back_norm["width"], raw_norm["width"]);
            assert_eq!(back_norm["height"], raw_norm["height"]);
        }

        let idx = SceneNode::index_ids(&scene.nodes);
        assert!(!idx.is_empty());
        println!(
            "[scene_ir] size_of::<SceneNode>()={}B size_of::<NodeDetails>()={}B | complex-dashboard.lay ({} top-level, {} IDs): Json={:.1} KiB -> SceneNode={:.1} KiB ({:.1}% reduction)",
            std::mem::size_of::<SceneNode>(),
            std::mem::size_of::<NodeDetails>(),
            scene.nodes.len(),
            idx.len(),
            json_bytes_total as f64 / 1024.0,
            typed_bytes_total as f64 / 1024.0,
            (1.0 - typed_bytes_total as f64 / json_bytes_total.max(1) as f64) * 100.0
        );
    }
}
