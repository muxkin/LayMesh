use crate::{
    Diagnostic, Loc, Result,
    parser::{Expr, Stmt},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    path::{Component, Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

pub const PT: f64 = 25.4 / 72.0;
pub type Args = BTreeMap<String, V>;
pub type Scope = Rc<RefCell<Environment>>;
#[derive(Default, Debug)]
pub struct Environment {
    pub(crate) birth: u64,
    pub(crate) is_main_module: Option<bool>,
    pub(crate) function_boundary: bool,
    pub values: BTreeMap<String, V>,
    pub readonly: Vec<String>,
    pub parent: Option<Scope>,
}
impl Environment {
    pub fn root() -> Scope {
        Self::root_entry()
    }
    pub fn root_entry() -> Scope {
        Rc::new(RefCell::new(Self {
            birth: crate::session::queries::birth(),
            is_main_module: Some(true),
            ..Self::default()
        }))
    }
    pub fn root_module() -> Scope {
        Rc::new(RefCell::new(Self {
            birth: crate::session::queries::birth(),
            is_main_module: Some(false),
            ..Self::default()
        }))
    }
    pub fn is_main(s: &Scope) -> bool {
        let mut cur = Some(s.clone());
        while let Some(scope) = cur {
            let b = scope.borrow();
            if let Some(is_main) = b.is_main_module {
                return is_main;
            }
            cur = b.parent.clone();
        }
        true
    }
    pub fn child(parent: &Scope) -> Scope {
        Rc::new(RefCell::new(Self {
            birth: crate::session::queries::birth(),
            parent: Some(parent.clone()),
            ..Self::default()
        }))
    }
    pub fn function_scope(parent: &Scope) -> Scope {
        Rc::new(RefCell::new(Self {
            birth: crate::session::queries::birth(),
            function_boundary: true,
            parent: Some(parent.clone()),
            ..Self::default()
        }))
    }
    fn has_in_current_frame(s: &Scope, key: &str) -> bool {
        let b = s.borrow();
        if b.values.contains_key(key) {
            return true;
        }
        if b.function_boundary {
            return false;
        }
        b.parent
            .as_ref()
            .is_some_and(|p| Self::has_in_current_frame(p, key))
    }
    pub fn get(s: &Scope, key: &str) -> Option<V> {
        let x = s.borrow();
        let value = x.values.get(key).cloned();
        crate::session::queries::read(s, Some(x.birth), key, value.as_ref());
        value.or_else(|| x.parent.as_ref().and_then(|p| Self::get(p, key)))
    }
    pub fn is_readonly(s: &Scope, key: &str) -> bool {
        let b = s.borrow();
        if b.values.contains_key(key) {
            return b.readonly.iter().any(|r| r == key);
        }
        b.parent
            .as_ref()
            .is_some_and(|p| Self::is_readonly(p, key))
    }
    pub fn set(s: &Scope, key: String, value: V) -> bool {
        if s.borrow().values.contains_key(&key) {
            if s.borrow().readonly.contains(&key) {
                return false;
            }
            let before = s.borrow().values.get(&key).cloned();
            crate::session::queries::write(s, &key, before.as_ref(), &value);
            s.borrow_mut().values.insert(key, value);
            return true;
        }
        if !s.borrow().function_boundary {
            let parent = s.borrow().parent.clone();
            if let Some(p) = parent {
                if Self::has_in_current_frame(&p, &key) {
                    return Self::set(&p, key, value);
                }
            }
        }
        crate::session::queries::write(s, &key, None, &value);
        s.borrow_mut().values.insert(key, value);
        true
    }
}
#[derive(Clone, Debug)]
pub struct AnchorReference {
    pub instance: usize,
    pub name: String,
}
pub const CTX_IS_MAIN: u32 = 1 << 0;
pub const CTX_IN_DOCUMENT: u32 = 1 << 1;
pub const CTX_PAGE_NUMBER: u32 = 1 << 2;
pub const CTX_PAGE_INDEX: u32 = 1 << 3;
pub const CTX_PAGE_TOTAL: u32 = 1 << 4;
pub const CTX_PAGE_PROGRESS: u32 = 1 << 5;
pub const CTX_PAGE_IS_FIRST: u32 = 1 << 6;
pub const CTX_PAGE_IS_LAST: u32 = 1 << 7;
pub const CTX_PAGE_ID: u32 = 1 << 8;
pub const CTX_PAGE_NAME: u32 = 1 << 9;
pub const CTX_PAGE_META: u32 = 1 << 10;
pub const CTX_DOC_NAME: u32 = 1 << 11;
pub const CTX_DOC_META: u32 = 1 << 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextView {
    Root { is_main: bool },
    Page,
    Doc,
}

/// Pure, deterministic, thread-safe metadata value passed from `.laydoc` into pages via `ctx.*.meta`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum MetaValue {
    Null,
    Bool(bool),
    Number(f64, String),
    Text(String, bool),
    Color(crate::color::Color),
    List(Vec<MetaValue>),
    Dict(indexmap::IndexMap<String, MetaValue>),
}

impl MetaValue {
    pub fn from_v(v: &V) -> Option<Self> {
        Some(match v.value() {
            V::Null => Self::Null,
            V::Bool(b) => Self::Bool(*b),
            V::Number(n, u) => Self::Number(*n, u.clone()),
            V::Text(s, raw) => Self::Text(s.clone(), *raw),
            V::Color(c) => Self::Color((**c).clone()),
            V::List(vs) => Self::List(vs.iter().map(Self::from_v).collect::<Option<Vec<_>>>()?),
            V::Dict(m) => Self::Dict(
                m.iter()
                    .map(|(k, v)| Some((k.clone(), Self::from_v(v)?)))
                    .collect::<Option<indexmap::IndexMap<_, _>>>()?,
            ),
            _ => return None,
        })
    }
    pub fn from_dict_v(v: &V) -> Option<indexmap::IndexMap<String, Self>> {
        let V::Dict(m) = v.value() else {
            return None;
        };
        m.iter()
            .map(|(k, v)| Some((k.clone(), Self::from_v(v)?)))
            .collect()
    }
    pub fn to_v(&self) -> V {
        match self {
            Self::Null => V::Null,
            Self::Bool(b) => V::Bool(*b),
            Self::Number(n, u) => V::Number(*n, u.clone()),
            Self::Text(s, raw) => V::Text(s.clone(), *raw),
            Self::Color(c) => V::Color(Rc::new(c.clone())),
            Self::List(vs) => V::List(vs.iter().map(Self::to_v).collect::<Vec<_>>().into()),
            Self::Dict(m) => Self::dict_to_v(m),
        }
    }
    pub fn dict_to_v(map: &indexmap::IndexMap<String, Self>) -> V {
        V::Dict(
            map.iter()
                .map(|(k, v)| (k.clone(), v.to_v()))
                .collect::<indexmap::IndexMap<_, _>>()
                .into(),
        )
    }
    fn hash_into(&self, h: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        std::mem::discriminant(self).hash(h);
        match self {
            Self::Null => {}
            Self::Bool(b) => b.hash(h),
            Self::Number(n, u) => {
                let bits = if *n == 0.0 { 0.0f64.to_bits() } else { n.to_bits() };
                bits.hash(h);
                u.hash(h);
            }
            Self::Text(s, raw) => {
                s.hash(h);
                raw.hash(h);
            }
            Self::Color(c) => {
                c.space.hash(h);
                for ch in c.channels {
                    ch.to_bits().hash(h);
                }
                c.alpha.to_bits().hash(h);
                c.mapped.hash(h);
            }
            Self::List(vs) => {
                vs.len().hash(h);
                for v in vs {
                    v.hash_into(h);
                }
            }
            Self::Dict(m) => hash_meta_map(m, h),
        }
    }
}

fn hash_meta_map(map: &indexmap::IndexMap<String, MetaValue>, h: &mut impl std::hash::Hasher) {
    use std::hash::Hash;
    map.len().hash(h);
    for (k, v) in map {
        k.hash(h);
        v.hash_into(h);
    }
}

/// Deterministic page and document context exposed to `.lay` code via the read-only `ctx` object.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageContext {
    pub in_document: bool,
    pub page_index: usize,
    pub page_number: usize,
    pub page_total: usize,
    pub page_id: String,
    pub page_name: String,
    #[serde(default, skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub page_meta: indexmap::IndexMap<String, MetaValue>,
    pub doc_name: String,
    #[serde(default, skip_serializing_if = "indexmap::IndexMap::is_empty")]
    pub doc_meta: indexmap::IndexMap<String, MetaValue>,
}

impl Default for PageContext {
    fn default() -> Self {
        Self {
            in_document: false,
            page_index: 0,
            page_number: 1,
            page_total: 1,
            page_id: String::new(),
            page_name: String::new(),
            page_meta: indexmap::IndexMap::new(),
            doc_name: String::new(),
            doc_meta: indexmap::IndexMap::new(),
        }
    }
}

impl PageContext {
    pub fn progress(&self) -> f64 {
        if self.page_total > 1 {
            self.page_index as f64 / (self.page_total - 1) as f64
        } else {
            1.0
        }
    }
    pub fn is_first(&self) -> bool {
        self.page_index == 0
    }
    pub fn is_last(&self) -> bool {
        self.page_number >= self.page_total
    }
    pub fn fingerprint(&self, mask: u32) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        mask.hash(&mut h);
        if mask & CTX_IN_DOCUMENT != 0 {
            self.in_document.hash(&mut h);
        }
        if mask & CTX_PAGE_NUMBER != 0 {
            self.page_number.hash(&mut h);
        }
        if mask & CTX_PAGE_INDEX != 0 {
            self.page_index.hash(&mut h);
        }
        if mask & CTX_PAGE_TOTAL != 0 {
            self.page_total.hash(&mut h);
        }
        if mask & CTX_PAGE_PROGRESS != 0 {
            self.progress().to_bits().hash(&mut h);
        }
        if mask & CTX_PAGE_IS_FIRST != 0 {
            self.is_first().hash(&mut h);
        }
        if mask & CTX_PAGE_IS_LAST != 0 {
            self.is_last().hash(&mut h);
        }
        if mask & CTX_PAGE_ID != 0 {
            self.page_id.hash(&mut h);
        }
        if mask & CTX_PAGE_NAME != 0 {
            self.page_name.hash(&mut h);
        }
        if mask & CTX_PAGE_META != 0 {
            hash_meta_map(&self.page_meta, &mut h);
        }
        if mask & CTX_DOC_NAME != 0 {
            self.doc_name.hash(&mut h);
        }
        if mask & CTX_DOC_META != 0 {
            hash_meta_map(&self.doc_meta, &mut h);
        }
        h.finish()
    }
}

#[derive(Clone, Debug)]
pub enum V {
    Null,
    Number(f64, String),
    Bool(bool),
    Text(String, bool),
    Color(Rc<crate::color::Color>),
    List(Shared<Vec<V>>),
    /// User dictionaries have insertion order and ordinary value semantics.
    Dict(Shared<indexmap::IndexMap<String, V>>),
    Cmap(crate::colormap::Colormap),
    Context(ContextView),
    Map(Shared<Args>),
    Module {
        path: String,
        exports: Shared<BTreeMap<String, V>>,
    },
    Object(Rc<RefCell<Object>>),
    Slotted(Rc<RefCell<Object>>, Shared<BTreeMap<String, V>>),
    Geometry(Rc<crate::geometry_query::Query>),
    /// A measured scalar/vector carries its selector for dependency replay.
    Measured(Rc<crate::geometry_query::Query>, Box<V>),
    Function {
        revision: u64,
        params: Rc<Vec<(String, Option<Expr>)>>,
        body: Rc<Vec<Stmt>>,
        scope: Scope,
        file: String,
    },
    Anchor {
        owner: usize,
        x: f64,
        y: f64,
        /// A named anchor retains identity even when another instance happens
        /// to have the same coordinates. Replaying a group resolves it again.
        reference: Option<AnchorReference>,
    },
}
/// Immutable object payloads are shared across transaction snapshots; a write
/// detaches only the payload it changes.
#[derive(Clone, Debug)]
pub struct Shared<T: Clone>(Rc<T>);
impl<T: Clone> Shared<T> {
    pub(crate) fn allocation(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }
}
impl<T: Clone + Default> Default for Shared<T> {
    fn default() -> Self {
        Self(Rc::new(T::default()))
    }
}
impl<T: Clone> From<T> for Shared<T> {
    fn from(value: T) -> Self {
        Self(Rc::new(value))
    }
}
impl<T: Clone> std::ops::Deref for Shared<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T: Clone> std::ops::DerefMut for Shared<T> {
    fn deref_mut(&mut self) -> &mut T {
        Rc::make_mut(&mut self.0)
    }
}
impl<A, T: Clone + FromIterator<A>> FromIterator<A> for Shared<T> {
    fn from_iter<I: IntoIterator<Item = A>>(iter: I) -> Self {
        T::from_iter(iter).into()
    }
}
impl<'a> IntoIterator for &'a Shared<Args> {
    type Item = (&'a String, &'a V);
    type IntoIter = std::collections::btree_map::Iter<'a, String, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl<'a, T: Clone> IntoIterator for &'a Shared<Vec<T>> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl<'a> IntoIterator for &'a Shared<indexmap::IndexMap<String, V>> {
    type Item = (&'a String, &'a V);
    type IntoIter = indexmap::map::Iter<'a, String, V>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
#[derive(Clone, Debug)]
pub struct Object {
    pub(crate) syntax_site: u64,
    pub(crate) cache_identity: u64,
    pub(crate) placed_key: Option<Arc<str>>,
    pub(crate) origin_revision: u64,
    pub(crate) origin_dependencies: Shared<Vec<(u64, u64)>>,
    pub kind: String,
    pub args: Shared<Args>,
    pub file: String,
    pub loc: Loc,
    pub id: usize,
    pub nodes: Vec<Arc<SceneNode>>,
    pub layers: Shared<Vec<(String, Args)>>,
    pub sealed: bool,
    pub width: f64,
    pub height: f64,
    pub node: Option<Arc<SceneNode>>,
    pub parent: usize,
}
impl V {
    pub fn value(&self) -> &V {
        match self {
            Self::Measured(_, v) => v.value(),
            _ => self,
        }
    }

    pub fn text(s: impl Into<String>) -> Self {
        Self::Text(s.into(), false)
    }
    pub fn num(n: f64) -> Self {
        Self::Number(n, String::new())
    }
    pub fn mm(n: f64) -> Self {
        Self::Number(n, "mm".into())
    }
    pub fn as_str(&self) -> String {
        match self.value() {
            Self::Text(s, _) => s.clone(),
            Self::Color(c) => c.css(),
            Self::Number(v, _) => v.to_string(),
            Self::Bool(b) => b.to_string(),
            Self::Null => "null".into(),
            _ => String::new(),
        }
    }
    pub fn number(&self) -> Option<f64> {
        if let Self::Number(n, _) = self.value() {
            Some(*n)
        } else {
            None
        }
    }
    pub fn list(&self) -> Vec<V> {
        if let Self::List(v) = self.value() {
            (**v).clone()
        } else {
            vec![]
        }
    }
    pub fn object(&self) -> Option<Rc<RefCell<Object>>> {
        match self {
            Self::Object(o) | Self::Slotted(o, _) => Some(o.clone()),
            _ => None,
        }
    }
    pub fn slots(&self) -> Option<&Shared<BTreeMap<String, V>>> {
        match self {
            Self::Slotted(_, s) => Some(s),
            _ => None,
        }
    }
    pub fn json(&self) -> Json {
        match self.value() {
            Self::Null => Json::Null,
            Self::Number(n, _) => {
                if n.fract() == 0. && n.abs() <= 9_007_199_254_740_991. {
                    json!(*n as i64)
                } else {
                    json!(n)
                }
            }
            Self::Bool(b) => json!(b),
            Self::Color(c) => json!(c.css()),
            Self::Text(s, raw) => {
                if *raw {
                    json!({"value":s,"raw":true})
                } else {
                    json!(s)
                }
            }
            Self::List(v) => json!(v.iter().map(Self::json).collect::<Vec<_>>()),
            Self::Dict(m) => Json::Object(m.iter().map(|(k, v)| (k.clone(), v.json())).collect()),
            Self::Cmap(c) => json!(c.name()),
            Self::Map(m) => json!(
                m.iter()
                    .map(|(k, v)| (k, v.json()))
                    .collect::<BTreeMap<_, _>>()
            ),
            Self::Module { path, .. } => json!({"module": path}),
            Self::Object(o) => {
                let o = o.borrow();
                let mut j = args_json(&o.args);
                j["kind"] = json!(o.kind);
                j["file"] = json!(o.file);
                j["loc"] = json!(o.loc);
                j
            }
            Self::Slotted(o, slots) => {
                let o = o.borrow();
                let mut j = args_json(&o.args);
                j["kind"] = json!(o.kind);
                j["file"] = json!(o.file);
                j["loc"] = json!(o.loc);
                j["slots"] = json!(
                    slots
                        .iter()
                        .map(|(k, v)| (k, v.json()))
                        .collect::<BTreeMap<_, _>>()
                );
                j
            }
            _ => Json::Null,
        }
    }
    pub fn from_json(v: &Json) -> Self {
        match v {
            Json::Null => Self::Null,
            Json::Bool(b) => Self::Bool(*b),
            Json::Number(n) => Self::num(n.as_f64().unwrap_or(f64::NAN)),
            Json::String(s) => Self::text(s),
            Json::Array(a) => Self::List(a.iter().map(Self::from_json).collect()),
            Json::Object(m) => Self::Map(
                m.iter()
                    .map(|(k, v)| (k.clone(), Self::from_json(v)))
                    .collect(),
            ),
        }
    }
}
pub fn args_json(args: &Args) -> Json {
    json!(
        args.iter()
            .map(|(k, v)| (k, v.json()))
            .collect::<BTreeMap<_, _>>()
    )
}
pub fn string(a: &Args, k: &str, default: &str) -> String {
    let s = a.get(k).map(V::as_str).unwrap_or_else(|| default.into());
    if k.ends_with("color") || matches!(k, "fill" | "background") {
        crate::color::css(&s)
    } else {
        s
    }
}
pub fn num(a: &Args, k: &str, default: f64) -> f64 {
    a.get(k).and_then(V::number).unwrap_or(default)
}
pub fn yes(a: &Args, k: &str, default: bool) -> bool {
    match a.get(k) {
        Some(V::Bool(v)) => *v,
        _ => default,
    }
}
pub fn array(a: &Args, k: &str) -> Vec<V> {
    a.get(k).map(V::list).unwrap_or_default()
}
pub fn nums(a: &Args, k: &str) -> Vec<f64> {
    array(a, k)
        .iter()
        .map(|v| v.number().unwrap_or(f64::NAN))
        .collect()
}
pub fn value_length(v: &V, unit: &str, dpi: f64) -> Option<f64> {
    if let V::Number(n, u) = v.value() {
        let u = if u.is_empty() { unit } else { u };
        Some(
            *n * match u {
                "mm" => 1.0,
                "cm" => 10.0,
                "in" | "inch" => 25.4,
                "pt" => PT,
                "px" => 25.4 / dpi,
                _ => return None,
            },
        )
    } else {
        None
    }
}
pub fn length(a: &Args, k: &str, default: f64, unit: &str, dpi: f64) -> f64 {
    a.get(k)
        .and_then(|v| value_length(v, unit, dpi))
        .unwrap_or(default)
}
pub fn pair(a: &Args, k: &str, default: [f64; 2], unit: &str, dpi: f64) -> [f64; 2] {
    let v = array(a, k);
    if v.len() == 2 {
        [
            value_length(&v[0], unit, dpi).unwrap_or(default[0]),
            value_length(&v[1], unit, dpi).unwrap_or(default[1]),
        ]
    } else {
        default
    }
}
pub fn normalize_path(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            _ => out.push(c.as_os_str()),
        }
    }
    out
}
/// Convert a filesystem or virtual path into a `Host` lookup key.
/// Trusts `dunce::simplified` on native platforms: normal Windows paths use `/`
/// as portable keys, while verbatim paths intentionally preserved by `dunce`
/// (UNC shares, >260 char paths, reserved names) are kept unmodified so Win32
/// filesystem APIs can always read them.
pub fn host_path_key(path: &Path) -> String {
    let norm = normalize_path(path);
    #[cfg(not(target_arch = "wasm32"))]
    let clean = dunce::simplified(&norm);
    #[cfg(target_arch = "wasm32")]
    let clean = norm.as_path();
    let s = clean.to_string_lossy().into_owned();
    #[cfg(windows)]
    {
        if matches!(
            clean.components().next(),
            Some(Component::Prefix(p)) if p.kind().is_verbatim()
        ) {
            s
        } else {
            s.replace('\\', "/")
        }
    }
    #[cfg(not(windows))]
    {
        s
    }
}

/// Canonicalize an existing path (or its parent directory for unsaved buffers)
/// with `dunce::canonicalize`, then convert it into a `Host` lookup key.
#[cfg(not(target_arch = "wasm32"))]
pub fn canonical_host_path_key(path: &Path) -> String {
    let resolved = if let Ok(canon) = dunce::canonicalize(path) {
        canon
    } else if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        if let Ok(canon_parent) = dunce::canonicalize(parent) {
            canon_parent.join(name)
        } else {
            normalize_path(path)
        }
    } else {
        normalize_path(path)
    };
    host_path_key(&resolved)
}

pub fn resolve(file: &str, relative: &str) -> String {
    if relative.starts_with("@laymesh/") {
        return relative.into();
    }
    let is_abs = Path::new(relative).is_absolute()
        || relative.starts_with('/')
        || (relative.len() > 2 && relative.as_bytes()[1] == b':');
    if !is_abs && let Some(rest) = file.strip_prefix("@laymesh/") {
        let joined = Path::new(rest)
            .parent()
            .unwrap_or(Path::new(""))
            .join(relative);
        let norm = normalize_path(&joined);
        let s = norm.to_string_lossy().replace('\\', "/");
        return format!("@laymesh/{}", s.trim_start_matches('/'));
    }
    let joined = Path::new(file)
        .parent()
        .unwrap_or(Path::new("."))
        .join(relative);
    host_path_key(&joined)
}

pub fn resolve_module(file: &str, module: &str) -> String {
    let resolved = resolve(file, module);
    if Path::new(&resolved).extension().is_none() {
        format!("{resolved}.lay")
    } else {
        resolved
    }
}

#[derive(Debug, Serialize)]
pub struct ObjectSource {
    pub file: String,
    /// One-based line and UTF-16 column in the authored placement.
    pub line: usize,
    pub column: usize,
}
pub type ObjectSources = BTreeMap<String, ObjectSource>;

#[derive(Clone, Default)]
pub struct Host {
    pub files: BTreeMap<String, Vec<u8>>,
    /// Immutable inputs owned by a persistent compilation session. The legacy
    /// byte-vector map remains available to one-shot/native callers.
    pub shared_files: BTreeMap<String, Arc<Vec<u8>>>,
    pub native: bool,
    /// Optional input image decode pixel cap (`None` = 1,000,000,000; `Some(0)` = unlimited).
    pub max_image_pixels: Option<u64>,
    pub media_ffmpeg: Option<String>,
    pub media_ffmpeg_resolver: Option<Rc<dyn Fn() -> Result<String>>>,
    /// Optional preview resource journal, shared by cloned hosts. Failed reads
    /// are included so creating a missing resource can refresh the preview.
    pub dependencies: Option<Rc<RefCell<BTreeSet<String>>>>,
    /// Optional editor metadata, kept separate from the scene and drawing cache.
    pub object_sources: Option<Rc<RefCell<ObjectSources>>>,
}
impl Host {
    pub fn bytes(&self, path: &str) -> Option<&[u8]> {
        self.files
            .get(path)
            .map(Vec::as_slice)
            .or_else(|| self.shared_files.get(path).map(|b| b.as_slice()))
    }
    pub fn read(&self, path: &str, file: &str, loc: Loc) -> Result<Vec<u8>> {
        if let Some(css) = crate::style::bundled_stylesheet(path) {
            crate::session::queries::resource(self, path, Some(css.as_bytes()));
            return Ok(css.as_bytes().to_vec());
        }
        if let Some(src) = crate::stdlib::bundled_file(path) {
            crate::session::queries::resource(self, path, Some(src.as_bytes()));
            return Ok(src.as_bytes().to_vec());
        }
        if let Some(dependencies) = &self.dependencies {
            dependencies.borrow_mut().insert(path.to_owned());
        }
        let value = self
            .files
            .get(path)
            .cloned()
            .or_else(|| self.shared_files.get(path).map(|b| b.as_ref().clone()))
            .or_else(|| {
                if self.native {
                    std::fs::read(path).ok()
                } else {
                    None
                }
            });
        crate::session::queries::resource(self, path, value.as_deref());
        value.ok_or_else(|| Diagnostic::new("E_ASSET", format!("无法读取资源：{path}"), file, loc))
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FontAsset {
    pub data: Arc<Vec<u8>>,
    pub index: u32,
    pub family: String,
}
pub use crate::scene_ir::{
    ClipRect, NodeDetails, NodeKind, PaintValue, PointsData, SceneNode, StrokeSpec, TextDetails,
    TextRun,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    #[serde(default, skip_serializing_if = "crate::media::Media::is_empty")]
    pub media: crate::media::Media,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker_notes: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_transition: Option<crate::page_transition::PageTransition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<crate::animation::Animation>,
    pub schema_version: u32,
    pub width: f64,
    pub height: f64,
    pub background: Json,
    pub layout_dpi: f64,
    #[serde(default = "default_canvas_unit")]
    pub canvas_unit: String,
    pub export_dpi: f64,
    pub nodes: Vec<Arc<SceneNode>>,
    pub warnings: Vec<Diagnostic>,
    #[serde(default)]
    pub fonts: BTreeMap<String, FontAsset>,
    #[serde(skip)]
    pub font_requests: Vec<Json>,
    #[serde(skip)]
    pub ctx_reads: u32,
}
impl Scene {
    /// Materialize the scene's node tree in the canonical JSON wire schema.
    pub fn nodes_json(&self) -> Vec<Json> {
        self.nodes.iter().map(|n| n.to_json()).collect()
    }
}
fn default_canvas_unit() -> String {
    "mm".into()
}
pub fn base(kind: &str, w: f64, h: f64) -> Json {
    json!({"kind":kind,"id":"","x":0.0,"y":0.0,"width":w,"height":h,"rotation":0.0,"opacity":1.0})
}
pub fn jnum(n: &Json, k: &str, d: f64) -> f64 {
    n.get(k).and_then(Json::as_f64).unwrap_or(d)
}
pub fn jstr<'a>(n: &'a Json, k: &str, d: &'a str) -> &'a str {
    n.get(k).and_then(Json::as_str).unwrap_or(d)
}
pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
pub fn anchor(name: &str) -> Option<[f64; 2]> {
    Some(match name {
        "top_left" => [0., 0.],
        "top_center" => [0.5, 0.],
        "top_right" => [1., 0.],
        "middle_left" => [0., 0.5],
        "center" => [0.5, 0.5],
        "middle_right" => [1., 0.5],
        "bottom_left" => [0., 1.],
        "bottom_center" => [0.5, 1.],
        "bottom_right" => [1., 1.],
        _ => return None,
    })
}
pub fn node_anchor(n: &Json, name: &str) -> [f64; 2] {
    let f = anchor(name).unwrap_or([0., 0.]);
    let (w, h, r) = (
        jnum(n, "width", 0.),
        jnum(n, "height", 0.),
        jnum(n, "rotation", 0.).to_radians(),
    );
    let (bw, bh) = (
        w * r.cos().abs() + h * r.sin().abs(),
        h * r.cos().abs() + w * r.sin().abs(),
    );
    [
        jnum(n, "x", 0.) + (w - bw) / 2. + f[0] * bw,
        jnum(n, "y", 0.) + (h - bh) / 2. + f[1] * bh,
    ]
}
