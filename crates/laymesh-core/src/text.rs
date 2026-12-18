//! Font discovery, Unicode shaping and RaTeX layout. Ordinary fonts are never embedded in this crate.
use crate::{Diagnostic, Loc, Result, model::*};
use fontdb::{Database, ID};
use serde_json::{Value as Json, json};
use std::collections::{BTreeMap, BTreeSet};
use ttf_parser::OutlineBuilder;
use unicode_segmentation::UnicodeSegmentation;
mod formula_text;
mod linebreak;
mod markdown;
pub(crate) use formula_text::missing_path;
pub(crate) use formula_text::{TextFonts, TextStyle, literal_text, shape_text};
pub(crate) use markdown::expand as markdown_spans;

struct RetainedText {
    node: SceneNode,
    palette: Vec<String>,
    assets: BTreeMap<String, FontAsset>,
    requests: BTreeMap<(String, u16, bool), Json>,
    bytes: usize,
}
pub struct FontSystem {
    layouts: BTreeMap<String, RetainedText>,
    pub(crate) layout_bytes: usize,
    // Math is exported as outlines, so these faces must not be added to the
    // ordinary text assets embedded by SVG/PDF exporters.
    math_assets: BTreeMap<String, std::sync::Arc<FontAsset>>,
    outline_assets: BTreeMap<String, FontAsset>,
    pub(crate) glyph_paths: BTreeMap<(String, u16), kurbo::BezPath>,
    db: Database,
    name_index: Option<BTreeMap<String, Vec<ID>>>,
    fallback_candidates: BTreeMap<(u16, bool), Vec<ID>>,
    pub assets: BTreeMap<String, FontAsset>,
    pub requests: BTreeMap<(String, u16, bool), Json>,
    paths: BTreeMap<String, Vec<ID>>,
    choices: BTreeMap<String, Option<String>>,
    keys: BTreeMap<ID, String>,
    origins: BTreeMap<String, String>,
    face_names: BTreeMap<String, String>,
    host: Host,
    bindings: BTreeMap<String, String>,
    native_versions: BTreeMap<String, Option<(u64, Option<std::time::SystemTime>)>>,
}
fn warn(w: &mut Vec<Diagnostic>, s: impl Into<String>, file: &str, loc: Loc) {
    let s = s.into();
    if !w
        .iter()
        .any(|d| d.code == "W_FONT" && d.message == s && d.file == file && d.loc == loc)
    {
        w.push(Diagnostic::new("W_FONT", s, file, loc));
    }
}
pub(crate) fn warn_missing(w: &mut Vec<Diagnostic>, missing: &[u32], file: &str, loc: Loc) {
    if !missing.is_empty() {
        let codes: BTreeSet<_> = missing.iter().map(|c| format!("U+{c:04X}")).collect();
        warn(
            w,
            format!(
                "公式缺少字形 {}，使用矢量方框替代",
                codes.into_iter().collect::<Vec<_>>().join(" ")
            ),
            file,
            loc,
        );
    }
}
fn canonical(s: &str) -> String {
    s.to_lowercase()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn font_path(s: &str) -> bool {
    s.contains('/')
        || s.contains('\\')
        || [".ttf", ".otf", ".ttc", ".otc"].iter().any(|ext| {
            s.split('#')
                .next()
                .unwrap_or(s)
                .to_lowercase()
                .ends_with(ext)
        })
}
fn value_text(v: &Json) -> String {
    v.as_str()
        .or_else(|| v.get("value").and_then(Json::as_str))
        .unwrap_or("")
        .into()
}
// Keep the original font catalog's export contract: every selected face must
// permit embedding outlines and subsetting. Read the bits even on older OS/2
// versions, matching the previous catalog's conservative treatment of fsType.
fn embedding_restriction(face: &ttf_parser::Face<'_>) -> Option<&'static str> {
    let flags = face
        .raw_face()
        .table(ttf_parser::Tag::from_bytes(b"OS/2"))
        .and_then(|table| table.get(8..10))
        .map(|v| u16::from_be_bytes([v[0], v[1]]))
        .unwrap_or(0);
    if flags & 2 != 0 {
        Some("禁止嵌入")
    } else if flags & 0x100 != 0 {
        Some("禁止子集嵌入")
    } else if flags & 0x200 != 0 {
        Some("仅允许位图嵌入")
    } else if face.is_variable() {
        Some("尚不支持变量字体嵌入")
    } else {
        None
    }
}
/// Face metadata shared by portable packages and the offline font chooser.
pub fn font_metadata(data: &[u8]) -> Vec<serde_json::Value> {
    (0..ttf_parser::fonts_in_collection(data).unwrap_or(1)).filter_map(|index| {
        let face = ttf_parser::Face::parse(data, index).ok()?;
        let name = |id| face.names().into_iter().filter(|n| n.name_id == id).find_map(|n| n.to_string()).unwrap_or_default();
        let names: Vec<_> = face.names().into_iter().filter(|n| [1,2,4,6,16,17].contains(&n.name_id)).filter_map(|n| {
            let value = n.to_string()?;
            let language = match n.language_id { 0x0804|0x1004=>"zh-Hans", 0x0404|0x0c04|0x1404=>"zh-Hant",0x0409=>"en-US",_=>"und"};
            Some(json!({"nameID":n.name_id,"language":language,"value":value}))
        }).collect();
        Some(json!({"family":name(ttf_parser::name_id::FAMILY), "postscriptName":name(ttf_parser::name_id::POST_SCRIPT_NAME),
            "style":name(ttf_parser::name_id::SUBFAMILY), "names":names,"fontIndex":index, "weight":face.weight().to_number(), "italic":face.is_italic()}))
    }).collect()
}
impl FontSystem {
    pub fn new(native: bool) -> Self {
        #[allow(unused_mut)]
        let mut db = Database::new();
        #[cfg(feature = "system-fonts")]
        if native
            && !std::env::var("LAYMESH_NO_SYSTEM_FONTS")
                .is_ok_and(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
        {
            static SYSTEM_FONTS: std::sync::OnceLock<Database> = std::sync::OnceLock::new();
            db = SYSTEM_FONTS
                .get_or_init(|| {
                    let mut db = Database::new();
                    db.load_system_fonts();
                    db
                })
                .clone();
        }
        Self {
            layouts: BTreeMap::new(),
            layout_bytes: 0,
            math_assets: BTreeMap::new(),
            outline_assets: BTreeMap::new(),
            glyph_paths: BTreeMap::new(),
            db,
            name_index: None,
            fallback_candidates: BTreeMap::new(),
            assets: BTreeMap::new(),
            requests: BTreeMap::new(),
            paths: BTreeMap::new(),
            choices: BTreeMap::new(),
            keys: BTreeMap::new(),
            origins: BTreeMap::new(),
            face_names: BTreeMap::new(),
            host: Host {
                native,
                ..Host::default()
            },
            bindings: BTreeMap::new(),
            native_versions: BTreeMap::new(),
        }
    }
    /// Add user-provided font bytes (including TTC/OTC collections), without accessing the filesystem.
    pub(crate) fn retain_layouts(
        &mut self,
        live: &std::collections::HashSet<crate::session::lifetime::Key>,
    ) {
        self.layouts
            .retain(|key, _| live.contains(&crate::session::lifetime::Key::Text(key.clone())));
        self.layout_bytes = self.layouts.values().map(|v| v.bytes).sum();
    }
    pub fn register_font(&mut self, name: &str, data: Vec<u8>) {
        self.register_shared_font(name, std::sync::Arc::new(data));
    }
    pub(crate) fn register_shared_font(&mut self, name: &str, data: std::sync::Arc<Vec<u8>>) {
        if self.host.native && self.host.bytes(name).is_none() {
            self.native_versions
                .insert(name.into(), Self::native_version(name));
        }
        self.layouts.clear();
        self.layout_bytes = 0;
        self.math_assets.clear();
        self.glyph_paths.clear();
        self.choices.clear();
        self.name_index = None;
        self.fallback_candidates.clear();
        let ids = self.db.load_font_source(fontdb::Source::Binary(data));
        self.paths.insert(name.into(), ids.to_vec());
    }
    fn native_version(path: &str) -> Option<(u64, Option<std::time::SystemTime>)> {
        std::fs::metadata(path)
            .ok()
            .map(|m| (m.len(), m.modified().ok()))
    }
    pub(crate) fn native_inputs_changed(&self) -> bool {
        self.native_versions
            .iter()
            .any(|(path, version)| Self::native_version(path) != *version)
    }
    pub(crate) fn begin_evaluation(&mut self, host: &Host) {
        self.outline_assets.append(&mut self.assets);
        self.requests.clear();
        self.choices.clear();
        self.bind_host(host);
    }
    pub(crate) fn math_face(
        &mut self,
        request: &str,
        file: &str,
        loc: Loc,
        warnings: &mut Vec<Diagnostic>,
    ) -> Result<std::sync::Arc<FontAsset>> {
        let request = self
            .bindings
            .get(request)
            .cloned()
            .unwrap_or_else(|| request.into());
        let request = request.as_str();
        let cache_key = format!("{file}:{request}");
        if !self.math_assets.contains_key(&cache_key) {
            self.load_path(request, file, loc, warnings);
            let mut ids: Vec<ID> = if font_path(request) {
                self.paths
                    .get(&resolve(file, request.split('#').next().unwrap_or(request)))
                    .cloned()
                    .unwrap_or_default()
            } else {
                let name = canonical(request);
                self.db
                    .faces()
                    .filter(|f| {
                        canonical(&f.post_script_name) == name
                            || f.families.iter().any(|(s, _)| canonical(s) == name)
                    })
                    .map(|f| f.id)
                    .collect()
            };
            if let Some((_, name)) = request.split_once('#') {
                let name = canonical(name);
                ids.retain(|id| {
                    self.db.face(*id).is_some_and(|f| {
                        canonical(&f.post_script_name) == name
                            || f.families.iter().any(|(s, _)| canonical(s) == name)
                    })
                });
            }
            ids.sort_by_key(|id| {
                self.db.face(*id).map_or(u32::MAX, |f| {
                    u32::from(f.weight.0.abs_diff(400))
                        + if f.style == fontdb::Style::Normal {
                            0
                        } else {
                            2000
                        }
                })
            });
            let mut reason = "字体未安装或文件不可用";
            let mut selected = None;
            for id in ids {
                let result = self.db.with_face_data(id, |data, index| {
                    let face = ttf_parser::Face::parse(data, index).map_err(|_| "无效字体文件")?;
                    if let Some(reason) = embedding_restriction(&face) {
                        return Err(reason);
                    }
                    if face.tables().math.and_then(|m| m.constants).is_none() {
                        return Err("字体缺少有效的 OpenType MATH 表");
                    }
                    extract_face(data, index).ok_or("无法读取字体字面")
                });
                match result {
                    Some(Ok(data)) => {
                        selected = Some((id, data));
                        break;
                    }
                    Some(Err(r)) => reason = r,
                    None => {}
                }
            }
            let Some((id, data)) = selected else {
                return Err(Diagnostic::new(
                    "E_MATH_FONT",
                    format!("数学字体 {request} 不可用：{reason}"),
                    file,
                    loc,
                ));
            };
            let family = self
                .db
                .face(id)
                .and_then(|f| f.families.first())
                .map(|(s, _)| s.clone())
                .unwrap_or_else(|| request.into());
            self.math_assets.insert(
                cache_key.clone(),
                std::sync::Arc::new(FontAsset {
                    data: data.into(),
                    index: 0,
                    family,
                }),
            );
        }
        Ok(self.math_assets[&cache_key].clone())
    }
    pub fn load_requested(
        &mut self,
        v: &V,
        host: &Host,
        file: &str,
        loc: Loc,
        warnings: &mut Vec<Diagnostic>,
    ) {
        self.bind_host(host);
        self.load_bound_requested(v, file, loc, warnings);
    }
    /// Bind the immutable resource snapshot once per compilation, rather than
    /// copying all registered font and image bytes for every text object.
    pub(crate) fn bind_host(&mut self, host: &Host) {
        let same_journal = match (&self.host.dependencies, &host.dependencies) {
            (Some(a), Some(b)) => std::rc::Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if self.host.native == host.native
            && same_journal
            && self.host.files == host.files
            && self.host.shared_files == host.shared_files
        {
            return;
        }
        self.host = host.clone();
        let previous_bindings = self.bindings.clone();
        self.bindings = host
            .bytes("/@laymesh/font-bindings.json")
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or_default();
        if previous_bindings != self.bindings {
            self.layouts.clear();
            self.layout_bytes = 0;
        }
        self.choices.clear();
    }
    pub(crate) fn load_bound_requested(
        &mut self,
        v: &V,
        file: &str,
        loc: Loc,
        warnings: &mut Vec<Diagnostic>,
    ) {
        let requests = match v {
            V::Text(s, _) => vec![s.clone()],
            V::List(v) => v.iter().map(V::as_str).collect(),
            _ => vec![],
        };
        for s in requests {
            if font_path(&s) {
                let path = resolve(file, s.split('#').next().unwrap_or(&s));
                if !self.paths.contains_key(&path) {
                    if let Ok(data) = self.host.read(&path, file, loc) {
                        self.register_font(&path, data);
                    }
                }
            }
            self.load_path(&s, file, loc, warnings);
        }
    }
    fn load_path(&mut self, name: &str, file: &str, loc: Loc, w: &mut Vec<Diagnostic>) {
        if !font_path(name) {
            return;
        }
        let part = name.split('#').next().unwrap_or(name);
        let path = resolve(file, part);
        if let Some(dependencies) = &self.host.dependencies {
            dependencies.borrow_mut().insert(path.clone());
        }
        if self.paths.contains_key(&path) {
            return;
        }
        match self.host.read(&path, file, loc) {
            Ok(data) => self.register_font(&path, data),
            Err(_) => {
                if self.host.native {
                    self.native_versions
                        .insert(path.clone(), Self::native_version(&path));
                }
                self.paths.insert(path, vec![]);
                warn(w, format!("字体 {name} 不可用"), file, loc);
            }
        }
    }
    fn key(&mut self, id: ID, outlined: bool) -> Option<String> {
        if let Some(key) = self.keys.get(&id) {
            if !outlined && !self.assets.contains_key(key) {
                self.assets
                    .insert(key.clone(), self.outline_assets.get(key)?.clone());
            }
            return Some(key.clone());
        }
        let face = self.db.face(id)?.clone();
        let data = self
            .db
            .with_face_data(id, |data, index| extract_face(data, index))??;
        let key = format!(
            "LayMesh_{:016x}",
            data.iter()
                .fold(14695981039346656037u64, |h, b| (h ^ u64::from(*b))
                    .wrapping_mul(1099511628211))
        );
        #[allow(unused_mut)]
        let mut origin = self
            .paths
            .iter()
            .find(|(_, ids)| ids.contains(&id))
            .map(|(path, _)| path.clone())
            .unwrap_or_default();
        #[cfg(feature = "system-fonts")]
        if let fontdb::Source::File(path) = &face.source {
            origin = path.to_string_lossy().into_owned();
        }
        self.origins.insert(key.clone(), origin);
        self.face_names
            .insert(key.clone(), face.post_script_name.clone());
        let assets = if outlined {
            &mut self.outline_assets
        } else {
            &mut self.assets
        };
        assets.insert(
            key.clone(),
            FontAsset {
                data: data.into(),
                index: 0,
                family: face
                    .families
                    .first()
                    .map(|v| v.0.clone())
                    .unwrap_or_default(),
            },
        );
        self.keys.insert(id, key.clone());
        Some(key)
    }
    fn choose(
        &mut self,
        request: &Json,
        weight: u16,
        italic: bool,
        content: &str,
        file: &str,
        loc: Loc,
        w: &mut Vec<Diagnostic>,
    ) -> Option<String> {
        self.choose_mode(request, weight, italic, content, file, loc, w, false)
    }
    fn choose_mode(
        &mut self,
        request: &Json,
        weight: u16,
        italic: bool,
        content: &str,
        file: &str,
        loc: Loc,
        w: &mut Vec<Diagnostic>,
        outlined: bool,
    ) -> Option<String> {
        let requested: Vec<&str> = request
            .as_array()
            .map(|a| a.iter().filter_map(Json::as_str).collect())
            .unwrap_or_else(|| vec![request.as_str().unwrap_or("sans-serif")]);
        for name in requested {
            self.requests
                .entry((name.into(), weight, italic))
                .or_insert_with(|| json!({"family":name,"weight":weight,"italic":italic}));
        }
        let choice_key = format!(
            "{request}:{weight}:{italic}:{content}:{file}:{}:{}:{outlined}",
            loc.line, loc.column
        );
        if let Some(choice) = self.choices.get(&choice_key) {
            return choice.clone();
        }
        let explicit_list = request.is_array();
        let requests: Vec<String> = if let Some(a) = request.as_array() {
            a.iter()
                .filter_map(Json::as_str)
                .map(str::to_owned)
                .collect()
        } else if let Some(s) = request.as_str() {
            vec![s.into()]
        } else {
            vec![]
        };
        // Generic families denote the available font catalog, including in
        // WASM where fontdb's platform defaults (Arial/Times) may not exist.
        let has_generic = requests.iter().any(|name| {
            matches!(
                name.as_str(),
                "sans-serif"
                    | "serif"
                    | "monospace"
                    | "system-ui"
                    | "ui-sans-serif"
                    | "ui-serif"
                    | "ui-monospace"
            )
        });
        let mut candidates = Vec::new();
        for name in requests {
            let name = self.bindings.get(&name).cloned().unwrap_or(name);
            self.load_path(&name, file, loc, w);
            let mut ids: Vec<ID> = if font_path(&name) {
                let mut p = name.splitn(2, '#');
                let path = resolve(file, p.next().unwrap());
                let face = p.next();
                self.paths
                    .get(&path)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|id| {
                        face.is_none_or(|name| {
                            self.db.face(*id).is_some_and(|f| {
                                canonical(&f.post_script_name) == canonical(name)
                                    || f.families
                                        .iter()
                                        .any(|(n, _)| canonical(n) == canonical(name))
                            })
                        })
                    })
                    .collect()
            } else if matches!(
                name.as_str(),
                "sans-serif"
                    | "serif"
                    | "monospace"
                    | "system-ui"
                    | "ui-sans-serif"
                    | "ui-serif"
                    | "ui-monospace"
            ) {
                let family = match name.as_str() {
                    "serif" | "ui-serif" => fontdb::Family::Serif,
                    "monospace" | "ui-monospace" => fontdb::Family::Monospace,
                    _ => fontdb::Family::SansSerif,
                };
                self.db
                    .query(&fontdb::Query {
                        families: &[family],
                        weight: fontdb::Weight(weight),
                        style: if italic {
                            fontdb::Style::Italic
                        } else {
                            fontdb::Style::Normal
                        },
                        ..Default::default()
                    })
                    .map(|id| vec![id])
                    .unwrap_or_else(|| {
                        self.db
                            .faces()
                            .filter(|f| match name.as_str() {
                                "monospace" | "ui-monospace" => f.monospaced,
                                "serif" | "ui-serif" => f.families.iter().any(|(name, _)| {
                                    let n = canonical(name);
                                    (n.contains("serif") && !n.contains("sans"))
                                        || n.contains("times")
                                }),
                                _ => {
                                    !f.monospaced
                                        && f.families.iter().any(|(name, _)| {
                                            let n = canonical(name);
                                            n.contains("sans")
                                                || n.contains("arial")
                                                || n.contains("helvetica")
                                        })
                                }
                            })
                            .map(|f| f.id)
                            .collect()
                    })
            } else {
                // Preserve catalog order (including equal-weight ties), but
                // normalize each face name once instead of once per grapheme.
                let index = self.name_index.get_or_insert_with(|| {
                    let mut index: BTreeMap<String, Vec<ID>> = BTreeMap::new();
                    for face in self.db.faces() {
                        let mut names: BTreeSet<String> =
                            face.families.iter().map(|(s, _)| canonical(s)).collect();
                        names.insert(canonical(&face.post_script_name));
                        for name in names {
                            index.entry(name).or_default().push(face.id);
                        }
                    }
                    index
                });
                index.get(&canonical(&name)).cloned().unwrap_or_default()
            };
            if ids.is_empty() && !has_generic {
                warn(w, format!("字体 {name} 不可用"), file, loc);
            }
            ids.sort_by_key(|id| {
                let f = self.db.face(*id).unwrap();
                u32::from(f.weight.0.abs_diff(weight))
                    + 10000
                        * u32::from(
                            f.stretch
                                .to_number()
                                .abs_diff(fontdb::Stretch::Normal.to_number()),
                        )
                    + if (f.style != fontdb::Style::Normal) != italic {
                        2000
                    } else {
                        0
                    }
            });
            candidates.extend(ids);
        }
        if !explicit_list || has_generic {
            // Ranking depends on the catalog and style, not the grapheme or
            // diagnostic location. Keep glyph and embedding checks below live.
            let fallback = self
                .fallback_candidates
                .entry((weight, italic))
                .or_insert_with(|| {
                    let desired = self.db.query(&fontdb::Query {
                        families: &[fontdb::Family::SansSerif],
                        weight: fontdb::Weight(weight),
                        style: if italic {
                            fontdb::Style::Italic
                        } else {
                            fontdb::Style::Normal
                        },
                        ..Default::default()
                    });

                    let mut all: Vec<_> = self.db.faces().map(|f| f.id).collect();
                    all.sort_by_key(|id| {
                        let f = self.db.face(*id).unwrap();
                        u32::from(f.weight.0.abs_diff(weight))
                            + 10000
                                * u32::from(
                                    f.stretch
                                        .to_number()
                                        .abs_diff(fontdb::Stretch::Normal.to_number()),
                                )
                            + if (f.style != fontdb::Style::Normal) != italic {
                                2000
                            } else {
                                0
                            }
                    });
                    desired.into_iter().chain(all).collect()
                });
            candidates.extend(fallback.iter().copied());
        }
        for id in candidates {
            let (restriction, supports) = self
                .db
                .with_face_data(id, |data, index| {
                    ttf_parser::Face::parse(data, index)
                        .ok()
                        .map_or((None, false), |f| {
                            (
                                embedding_restriction(&f),
                                content.chars().all(|c| {
                                    c.is_whitespace()
                                        || c == '\u{200d}'
                                        || ('\u{fe00}'..='\u{fe0f}').contains(&c)
                                        || f.glyph_index(c).is_some()
                                }),
                            )
                        })
                })
                .unwrap_or((None, false));
            if let Some(reason) = restriction {
                let face = self.db.face(id).unwrap();
                warn(
                    w,
                    format!("字体 {} 不可用：{reason}", face.post_script_name),
                    file,
                    loc,
                );
                continue;
            }
            if supports {
                let f = self.db.face(id).unwrap();
                if weight != f.weight.0 || italic != (f.style != fontdb::Style::Normal) {
                    warn(
                        w,
                        format!(
                            "字体 {} 没有匹配的字重或斜体，使用字重 {}",
                            f.families.first().map(|x| x.0.as_str()).unwrap_or(""),
                            f.weight.0
                        ),
                        file,
                        loc,
                    );
                }
                let key = self.key(id, outlined);
                self.choices.insert(choice_key, key.clone());
                return key;
            }
        }
        self.choices.insert(choice_key, None);
        None
    }
}
/// Extract exactly one collection face. Avoid shipping a whole CJK collection in a generated SVG.
fn extract_face(data: &[u8], index: u32) -> Option<Vec<u8>> {
    if data.get(..4) != Some(b"ttcf") {
        return ttf_parser::Face::parse(data, index)
            .ok()
            .map(|_| data.to_vec());
    }
    let u16_at = |p: usize| data.get(p..p + 2).map(|x| u16::from_be_bytes([x[0], x[1]]));
    let u32_at = |p: usize| {
        data.get(p..p + 4)
            .map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]))
    };
    let start = u32_at(12 + index as usize * 4)? as usize;
    let count = u16_at(start + 4)? as usize;
    let mut out = data.get(start..start + 12 + count * 16)?.to_vec();
    let mut head = None;
    for i in 0..count {
        let src = start + 12 + i * 16;
        let offset = u32_at(src + 8)? as usize;
        let len = u32_at(src + 12)? as usize;
        let dst = out.len();
        out.extend_from_slice(data.get(offset..offset + len)?);
        while out.len() % 4 != 0 {
            out.push(0);
        }
        out[12 + i * 16 + 8..12 + i * 16 + 12].copy_from_slice(&(dst as u32).to_be_bytes());
        if data.get(src..src + 4) == Some(b"head") {
            head = Some(dst);
        }
    }
    if let Some(head) = head {
        out.get_mut(head + 8..head + 12)?.fill(0);
        let checksum = out.chunks_exact(4).fold(0u32, |sum, s| {
            sum.wrapping_add(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
        });
        out[head + 8..head + 12]
            .copy_from_slice(&0xB1B0AFBAu32.wrapping_sub(checksum).to_be_bytes());
    }
    Some(out)
}
#[derive(Default)]
pub(crate) struct Outline {
    pub(crate) d: String,
    pub(crate) scale: f64,
    pub(crate) x: f64,
    pub(crate) y: f64,
}
impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        self.d += &format!(
            "M{} {}",
            self.x + x as f64 * self.scale,
            self.y - y as f64 * self.scale
        );
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.d += &format!(
            "L{} {}",
            self.x + x as f64 * self.scale,
            self.y - y as f64 * self.scale
        );
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.d += &format!(
            "Q{} {} {} {}",
            self.x + x1 as f64 * self.scale,
            self.y - y1 as f64 * self.scale,
            self.x + x as f64 * self.scale,
            self.y - y as f64 * self.scale
        );
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.d += &format!(
            "C{} {} {} {} {} {}",
            self.x + x1 as f64 * self.scale,
            self.y - y1 as f64 * self.scale,
            self.x + x2 as f64 * self.scale,
            self.y - y2 as f64 * self.scale,
            self.x + x as f64 * self.scale,
            self.y - y as f64 * self.scale
        );
    }
    fn close(&mut self) {
        self.d.push('Z');
    }
}
fn css(c: ratex_types::Color) -> String {
    format!(
        "#{:02x}{:02x}{:02x}",
        (c.r * 255.).round() as u8,
        (c.g * 255.).round() as u8,
        (c.b * 255.).round() as u8
    )
}
fn missing_box(x: f64, y: f64, size: f64, color: &str) -> Json {
    json!({"kind":"box","content":"□","x":x,"y":y,"width":size*0.65,"height":size*0.8,"strokeWidth":size*0.045,"color":color})
}
pub fn formula(
    spec: &Json,
    fonts: &mut FontSystem,
    w: &mut Vec<Diagnostic>,
    file: &str,
    loc: Loc,
) -> Result<Json> {
    use ratex_types::{DisplayItem as D, PathCommand as P};
    let metadata = spec
        .get("content")
        .or_else(|| spec.get("source"))
        .unwrap_or(&Json::Null);
    let file = jstr(metadata, "file", jstr(spec, "file", file));
    let loc = metadata
        .get("loc")
        .or_else(|| spec.get("loc"))
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or(loc);
    let source = value_text(
        spec.get("content")
            .or_else(|| spec.get("source"))
            .unwrap_or(&Json::Null),
    );
    let size = jnum(spec, "font_size", 10. * PT);
    let style = jstr(spec, "style", "inline");
    if !["inline", "display"].contains(&style) {
        return Err(Diagnostic::new(
            "E_FORMULA",
            "公式 style 须为 inline 或 display",
            file,
            loc,
        ));
    }
    if !size.is_finite() || size <= 0. {
        return Err(Diagnostic::new("E_FORMULA", "公式字号须为正数", file, loc));
    }
    let font = jstr(spec, "math_font", "ratex-katex");
    if spec
        .get("math_text_fallback")
        .is_some_and(|v| !v.is_boolean())
    {
        return Err(Diagnostic::new(
            "E_FONT",
            "math_text_fallback 需要布尔值",
            file,
            loc,
        ));
    }
    let request = &spec["font_family"];
    if !request.is_null()
        && !(request.as_str().is_some_and(|s| !s.trim().is_empty())
            || request.as_array().is_some_and(|a| {
                !a.is_empty()
                    && a.iter()
                        .all(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
            }))
    {
        return Err(Diagnostic::new(
            "E_FONT",
            "font_family 需要非空字体名称、路径或字符串列表",
            file,
            loc,
        ));
    }
    let weight = jnum(spec, "font_weight", 400.);
    if (!spec["font_weight"].is_null() && !spec["font_weight"].is_number())
        || !weight.is_finite()
        || weight.fract() != 0.
        || !(100.0..=900.0).contains(&weight)
    {
        return Err(Diagnostic::new(
            "E_FONT",
            "字重须为 100 到 900 的整数",
            file,
            loc,
        ));
    }
    if !spec["font_style"].is_null()
        && spec["font_style"] != "normal"
        && spec["font_style"] != "italic"
    {
        return Err(Diagnostic::new(
            "E_FONT",
            "font_style 需要 normal 或 italic",
            file,
            loc,
        ));
    }
    let legacy_font = font.starts_with("mathjax-");
    if legacy_font {
        warn(w, format!("公式字体 {font} 映射到 ratex-katex"), file, loc);
    }
    if source.trim().is_empty() || source.chars().count() > 4000 {
        return Err(Diagnostic::new(
            "E_FORMULA",
            "公式不能为空且最多 4000 个字符",
            file,
            loc,
        ));
    }
    let disallowed=regex::Regex::new(r"\\(?:require|href|class|style|html|url|include|input|def|newcommand|renewcommand|let|write|special)\b").unwrap();
    if disallowed.is_match(&source) {
        return Err(Diagnostic::new(
            "E_FORMULA",
            "公式包含不允许的命令",
            file,
            loc,
        ));
    }
    let parsed = if font != "ratex-katex" && !legacy_font {
        crate::opentype_math::parse(&source)
    } else {
        ratex_parser::parse(&source)
    }
    .map_err(|e| Diagnostic::new("E_FORMULA", format!("RaTeX 公式解析失败：{e}"), file, loc))?;
    if font != "ratex-katex" && !legacy_font {
        if font.trim().is_empty() {
            return Err(Diagnostic::new(
                "E_MATH_FONT",
                "math_font 需要非空字体名称或路径",
                file,
                loc,
            ));
        }
        let asset = fonts.math_face(font, file, loc, w)?;
        return crate::opentype_math::formula(&parsed, &asset, fonts, w, spec, &source, file, loc);
    }
    let enabled = spec["math_text_fallback"].as_bool().unwrap_or(true);
    let provider = formula_text::KaTexText {
        fonts: std::cell::RefCell::new(&mut *fonts),
        warnings: std::cell::RefCell::new(&mut *w),
        used: std::cell::RefCell::new(TextFonts::default()),
        error: std::cell::RefCell::new(None),
        spec,
        file,
        loc,
    };
    let options = ratex_layout::LayoutOptions {
        text_layout: Some(&provider),
        style: if spec
            .get("display")
            .and_then(Json::as_bool)
            .unwrap_or(jstr(spec, "style", "inline") == "display")
        {
            ratex_types::MathStyle::Display
        } else {
            ratex_types::MathStyle::Text
        },
        color: ratex_types::Color::from_hex(jstr(spec, "color", "#000000"))
            .unwrap_or(ratex_types::Color::BLACK),
        ..Default::default()
    };
    let dl = ratex_layout::to_display_list(&ratex_layout::layout(&parsed, &options));
    if let Some(error) = provider.error.borrow().as_ref() {
        return Err(Diagnostic::new("E_FORMULA", error.clone(), file, loc));
    }
    let used = std::mem::take(&mut *provider.used.borrow_mut());
    drop(provider);
    let mut items = vec![];
    let mut missing = used.1;
    for item in dl.items {
        match item{
        D::GlyphPath{x,y,scale,font,char_code,color}=>{let name=format!("KaTeX_{font}.ttf");let char_=char::from_u32(char_code).unwrap_or('\u{fffd}');let data=ratex_katex_fonts::ttf_bytes(&name);let mut rendered=false;if let Some(data)=data{if let Ok(face)=ttf_parser::Face::parse(&data,0){if let Some(gid)=face.glyph_index(char_){let mut outline=Outline{scale:size*scale/face.units_per_em()as f64,x:x*size,y:y*size,..Default::default()};face.outline_glyph(gid,&mut outline);items.push(json!({"kind":"path","d":outline.d,"fill":css(color),"opacity":color.a}));rendered=true;}}}
            if !rendered{let ch=char_.to_string();if let Some(key)=enabled.then(|| fonts.choose(&spec["font_family"],400,false,&ch,file,loc,w)).flatten(){let asset=&fonts.assets[&key];let (advance,_,_)=measure(asset,&ch,size*scale);items.push(json!({"kind":"glyph","x":x*size,"baseline":y*size,"fontFamily":key,"fontSystemFamily":asset.family,"fontSize":size*scale,"content":ch,"width":advance,"color":css(color)}));}else{missing.push(char_code);let mut p=missing_path();p.apply_affine(kurbo::Affine::new([size*scale,0.,0.,-size*scale,x*size,y*size]));items.push(json!({"kind":"path","d":p.to_svg(),"fill":css(color),"opacity":color.a,"missingCodepoint":char_code}));}}
        },D::Line{x,y,width,thickness,color,dashed}=>items.push(json!({"kind":"rule","x":x*size,"y":(if dashed { y } else { y-thickness/2. })*size,"width":width*size,"height":thickness*size,"color":css(color),"opacity":color.a,"dashed":dashed})),D::Rect{x,y,width,height,color}=>items.push(json!({"kind":"rule","x":x*size,"y":y*size,"width":width*size,"height":height*size,"color":css(color),"opacity":color.a})),D::Path{x,y,commands,fill,color}=>{let mut d=String::new();for p in commands{d+=&match p{P::MoveTo{x:a,y:b}=>format!("M{} {}",(x+a)*size,(y+b)*size),P::LineTo{x:a,y:b}=>format!("L{} {}",(x+a)*size,(y+b)*size),P::CubicTo{x1,y1,x2,y2,x:a,y:b}=>format!("C{} {} {} {} {} {}",(x+x1)*size,(y+y1)*size,(x+x2)*size,(y+y2)*size,(x+a)*size,(y+b)*size),P::QuadTo{x1,y1,x:a,y:b}=>format!("Q{} {} {} {}",(x+x1)*size,(y+y1)*size,(x+a)*size,(y+b)*size),P::Close=>"Z".into()};}items.push(json!({"kind":"path","d":d,"fill":if fill{css(color)}else{"none".into()},"stroke":if fill{"none".into()}else{css(color)},"strokeWidth":size*0.04,"opacity":color.a}));}}
    }
    warn_missing(w, &missing, file, loc);
    let mut node = base("formula", dl.width * size, (dl.height + dl.depth) * size);
    node["mathTextFallback"] = json!(enabled);
    node["mathTextFonts"] = json!(used.0);
    node["mathMissingGlyphs"] = json!(missing);
    node["source"] = json!(source);
    node["mathSize"] = json!(size);
    node["mathFont"] = json!("ratex-katex");
    node["ascent"] = json!(dl.height * size);
    node["items"] = json!(items);
    if node["mathTextFonts"]
        .as_array()
        .is_some_and(|a| !a.is_empty())
        || !missing.is_empty()
    {
        fit_formula_ink(&mut node);
    }
    Ok(node)
}
/// Include actual outline overhangs in the formula box without changing the
/// relative placement performed by RaTeX. The shared baseline moves with ink.
fn fit_formula_ink(node: &mut Json) {
    use kurbo::Shape;
    let mut bounds = kurbo::Rect::new(0., 0., jnum(node, "width", 0.), jnum(node, "height", 0.));
    for item in node["items"].as_array().unwrap() {
        let ink = if item["kind"] == "path" {
            let Ok(path) = kurbo::BezPath::from_svg(jstr(item, "d", "")) else {
                continue;
            };
            if path.elements().is_empty() {
                continue;
            }
            path.bounding_box().inflate(
                if item["fill"] == "none" {
                    jnum(item, "strokeWidth", 0.) / 2.
                } else {
                    0.
                },
                if item["fill"] == "none" {
                    jnum(item, "strokeWidth", 0.) / 2.
                } else {
                    0.
                },
            )
        } else if item["kind"] == "rule" || item["kind"] == "box" {
            let (x, y) = (jnum(item, "x", 0.), jnum(item, "y", 0.));
            kurbo::Rect::new(
                x,
                y,
                x + jnum(item, "width", 0.),
                y + jnum(item, "height", 0.),
            )
        } else {
            continue;
        };
        bounds = bounds.union(ink);
    }
    let (dx, dy) = (-bounds.x0, -bounds.y0);
    if dx != 0. || dy != 0. {
        for item in node["items"].as_array_mut().unwrap() {
            if item["kind"] == "path" {
                if let Ok(mut path) = kurbo::BezPath::from_svg(jstr(item, "d", "")) {
                    path.apply_affine(kurbo::Affine::translate((dx, dy)));
                    item["d"] = json!(path.to_svg());
                }
            } else {
                if item.get("x").is_some() {
                    item["x"] = json!(jnum(item, "x", 0.) + dx);
                }
                if item.get("y").is_some() {
                    item["y"] = json!(jnum(item, "y", 0.) + dy);
                }
                if item.get("baseline").is_some() {
                    item["baseline"] = json!(jnum(item, "baseline", 0.) + dy);
                }
            }
        }
    }
    node["width"] = json!(bounds.width());
    node["height"] = json!(bounds.height());
    node["ascent"] = json!(jnum(node, "ascent", 0.) + dy);
}
/// Positioned glyphs in millimetres, shared by layout and every drawing backend.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PositionedGlyph {
    pub id: u16,
    pub x: f64,
    pub y: f64,
    pub advance: f64,
    pub source: std::ops::Range<usize>,
}

pub fn shape_glyphs(font: &FontAsset, text: &str, size: f64) -> Vec<PositionedGlyph> {
    let Some(face) = rustybuzz::Face::from_slice(&font.data, font.index) else {
        return Vec::new();
    };
    let scale = size / face.units_per_em() as f64;
    let bidi = unicode_bidi::BidiInfo::new(text, Some(unicode_bidi::Level::ltr()));
    let mut width = 0.;
    let mut glyphs = Vec::new();
    for paragraph in &bidi.paragraphs {
        let (levels, runs) = bidi.visual_runs(paragraph, paragraph.range.clone());
        for run in runs {
            let mut buffer = rustybuzz::UnicodeBuffer::new();
            buffer.push_str(&text[run.clone()]);
            buffer.guess_segment_properties();
            buffer.set_direction(if levels[run.start].is_rtl() {
                rustybuzz::Direction::RightToLeft
            } else {
                rustybuzz::Direction::LeftToRight
            });
            let shaped = rustybuzz::shape(&face, &[], buffer);
            let mut clusters: Vec<_> = shaped
                .glyph_infos()
                .iter()
                .map(|g| run.start + g.cluster as usize)
                .collect();
            clusters.push(run.end);
            clusters.sort_unstable();
            clusters.dedup();
            for (g, p) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                let start = run.start + g.cluster as usize;
                let end = clusters
                    .get(clusters.partition_point(|&c| c <= start))
                    .copied()
                    .unwrap_or(run.end);
                let advance = (p.x_advance as f64 * scale).abs();
                glyphs.push(PositionedGlyph {
                    id: g.glyph_id as u16,
                    x: width + p.x_offset as f64 * scale,
                    y: -(p.y_offset as f64 * scale),
                    advance,
                    source: start..end,
                });
                width += advance;
            }
        }
    }
    glyphs
}

fn measure(font: &FontAsset, text: &str, size: f64) -> (f64, f64, f64) {
    let Some(face) = rustybuzz::Face::from_slice(&font.data, font.index) else {
        return (size, 0.8 * size, 0.2 * size);
    };
    let scale = size / face.units_per_em() as f64;
    (
        shape_glyphs(font, text, size)
            .iter()
            .map(|g| g.advance)
            .sum(),
        face.ascender() as f64 * scale,
        -face.descender() as f64 * scale,
    )
}
// A name hint for editable exports; this never loads or chooses another font.
fn requested_family_name(fonts: &FontSystem, request: &Json, file: &str) -> String {
    let name = request
        .as_str()
        .or_else(|| {
            request
                .as_array()
                .and_then(|a| a.first())
                .and_then(Json::as_str)
        })
        .unwrap_or("sans-serif");
    if font_path(name) {
        let path = resolve(file, name.split('#').next().unwrap_or(name));
        return fonts
            .paths
            .get(&path)
            .and_then(|ids| ids.first())
            .and_then(|id| fonts.db.face(*id))
            .and_then(|face| face.families.first())
            .map(|(name, _)| name.clone())
            .unwrap_or_else(|| "sans-serif".into());
    }
    name.into()
}

#[derive(Clone)]
struct Unit {
    content: String,
    end: usize,
    key: Option<String>,
    requested_family: Json,
    size: f64,
    color: String,
    weight: u16,
    italic: bool,
    width: f64,
    stretch: f64,
    ascent: f64,
    descent: f64,
    formula: Option<Json>,
    art: Json,
}
fn text_parts(spec: &Json) -> Vec<Json> {
    if let Some(spans) = spec["spans"].as_array() {
        let mut base = spec.clone();
        base.as_object_mut().unwrap().remove("spans");
        spans
            .iter()
            .map(|s| {
                let mut v = base.clone();
                if s["__span_color_explicit"].as_bool() == Some(true) {
                    v.as_object_mut().unwrap().remove("text_fill");
                }
                if let Some(s) = s.as_object() {
                    for (k, val) in s {
                        v[k] = val.clone();
                    }
                } else {
                    v["content"] = s.clone();
                }
                v
            })
            .collect()
    } else {
        vec![spec.clone()]
    }
}

fn shifted(loc: Loc, text: &str, offset: usize) -> Loc {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let before = &text[..offset];
    let lines = before.bytes().filter(|b| *b == b'\n').count();
    Loc {
        line: loc.line + lines,
        column: if lines == 0 {
            loc.column + before.chars().count()
        } else {
            before.rsplit('\n').next().unwrap_or("").chars().count() + 1
        },
        offset: loc.offset + offset,
    }
}
fn expanded_parts(spec: &Json, file: &str, loc: Loc) -> Result<Vec<Json>> {
    let mut out = vec![];
    for mut part in text_parts(spec) {
        // Font selection belongs to the constructor; glyph/LaTeX diagnostics
        // belong to the literal. Keep both origins when expanding inline math.
        part["__font_file"] = json!(jstr(&part, "file", file));
        part["__font_loc"] = part.get("loc").cloned().unwrap_or_else(|| json!(loc));
        let content_meta = &part["content"];
        let part_file = jstr(content_meta, "file", jstr(&part, "file", file)).to_owned();
        let part_loc = content_meta
            .get("loc")
            .or_else(|| part.get("loc"))
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or(loc);
        part["file"] = json!(part_file);
        part["loc"] = json!(part_loc);
        if part["kind"] == "formula" || part["content"]["raw"].as_bool().unwrap_or(false) {
            out.push(part);
            continue;
        }
        let content = value_text(&part["content"]);
        let mut text = String::new();
        let mut cursor = 0;
        while cursor < content.len() {
            let tail = &content[cursor..];
            if tail.starts_with("\\$") {
                text.push('$');
                cursor += 2;
                continue;
            }
            if !tail.starts_with('$') {
                let c = tail.chars().next().unwrap();
                text.push(c);
                cursor += c.len_utf8();
                continue;
            }
            if !text.is_empty() {
                let mut p = part.clone();
                p["content"] = json!(std::mem::take(&mut text));
                out.push(p);
            }
            let display = tail.starts_with("$$");
            let len = if display { 2 } else { 1 };
            let start = cursor + len;
            cursor = start;
            while cursor < content.len()
                && !content[cursor..].starts_with(if display { "$$" } else { "$" })
            {
                let c = content[cursor..].chars().next().unwrap();
                cursor += c.len_utf8();
                if c == '\\' && cursor < content.len() {
                    cursor += content[cursor..].chars().next().unwrap().len_utf8();
                }
            }
            if cursor == content.len() {
                return Err(Diagnostic::new(
                    "E_FORMULA",
                    "公式缺少结束定界符；字面文本使用原样字符串或 \\$",
                    &part_file,
                    shifted(part_loc, &content, start - len),
                ));
            }
            if display && !out.is_empty() {
                let mut p = part.clone();
                p["content"] = json!("\n");
                out.push(p);
            }
            let mut p = part.clone();
            p["kind"] = json!("formula");
            p["content"] = json!(&content[start..cursor]);
            p["display"] = json!(display);
            p["loc"] = json!(shifted(part_loc, &content, start));
            out.push(p);
            cursor += len;
            if display {
                let mut p = part.clone();
                p["content"] = json!("\n");
                out.push(p);
            }
        }
        if !text.is_empty() || out.is_empty() {
            let mut p = part;
            p["content"] = json!(text);
            out.push(p);
        }
    }
    Ok(out)
}
// Color roles retain the original run boundaries. If two colors merge or
// split, the role pattern changes and shaping is recomputed, preserving the
// language's existing kerning and line-break semantics.
pub fn layout_text(
    spec: &Json,
    frame: Option<f64>,
    fonts: &mut FontSystem,
    w: &mut Vec<Diagnostic>,
    file: &str,
    loc: Loc,
) -> Result<Json> {
    layout_text_scene(spec, frame, fonts, w, file, loc).map(|n| n.to_json())
}

pub fn layout_text_scene(
    spec: &Json,
    frame: Option<f64>,
    fonts: &mut FontSystem,
    w: &mut Vec<Diagnostic>,
    file: &str,
    loc: Loc,
) -> Result<SceneNode> {
    if crate::session::active().is_none() || spec["kind"] == "formula" {
        return layout_text_uncached(spec, frame, fonts, w, file, loc);
    }
    let mut parts = expanded_parts(spec, file, loc)?;
    if parts.iter().any(|p| p["kind"] == "formula") {
        return layout_text_uncached(spec, frame, fonts, w, file, loc);
    }
    let mut palette = vec!["#000000".to_owned()];
    fn normalize(v: &mut Json, palette: &mut Vec<String>) {
        match v {
            Json::Object(m) => {
                for key in [
                    "loc",
                    "__font_loc",
                    "__call_origin",
                    "__arg_locations",
                    "__placement_origin",
                    "__style_parent",
                    "__style_variables",
                ] {
                    m.remove(key);
                }
                for (key, v) in m.iter_mut() {
                    if (key == "color" || key.ends_with("_color")) && v.is_string() {
                        let color = v.as_str().unwrap();
                        let index = palette.iter().position(|c| c == color).unwrap_or_else(|| {
                            palette.push(color.into());
                            palette.len() - 1
                        });
                        *v = json!(["color-role", index]);
                    } else {
                        normalize(v, palette);
                    }
                }
            }
            Json::Array(a) => {
                for v in a {
                    normalize(v, palette);
                }
            }
            _ => {}
        }
    }
    for part in &mut parts {
        normalize(part, &mut palette);
    }
    let key = json!([
        parts,
        frame,
        spec["font_size"],
        spec["line_height"],
        spec["align"],
        spec["linebreak"],
        file
    ])
    .to_string();
    if let Some(state) = crate::session::active() {
        state
            .borrow_mut()
            .lifetime
            .touch(crate::session::lifetime::Key::Text(key.clone()));
    }
    if let Some(cached) = fonts.layouts.get(&key) {
        let mut node = cached.node.clone();
        fn recolor_json(node: &mut Json, old: &[String], new: &[String]) {
            match node {
                Json::Object(m) => {
                    for (key, v) in m {
                        if matches!(key.as_str(), "color" | "fill" | "strokeColor")
                            || key.ends_with("_color")
                        {
                            if let Some(index) =
                                v.as_str().and_then(|s| old.iter().position(|c| c == s))
                            {
                                *v = json!(new[index]);
                            } else {
                                recolor_json(v, old, new);
                            }
                        } else {
                            recolor_json(v, old, new);
                        }
                    }
                }
                Json::Array(a) => {
                    for v in a {
                        recolor_json(v, old, new);
                    }
                }
                _ => {}
            }
        }
        fn recolor_scene(node: &mut SceneNode, old: &[String], new: &[String]) {
            if let Some(t) = node
                .details
                .as_deref_mut()
                .and_then(|d| d.text.as_deref_mut())
            {
                for run in &mut t.runs {
                    match run {
                        TextRun::Glyph { color, extra, .. } => {
                            if let Some(index) = old.iter().position(|c| c == color) {
                                *color = new[index].clone();
                            }
                            for (k, v) in extra.iter_mut() {
                                if matches!(k.as_str(), "color" | "fill" | "strokeColor")
                                    || k.ends_with("_color")
                                {
                                    if let Some(index) =
                                        v.as_str().and_then(|s| old.iter().position(|c| c == s))
                                    {
                                        *v = json!(new[index]);
                                    } else {
                                        recolor_json(v, old, new);
                                    }
                                } else {
                                    recolor_json(v, old, new);
                                }
                            }
                        }
                        TextRun::Raw(raw) => recolor_json(raw, old, new),
                    }
                }
            }
        }
        if cached.palette != palette {
            recolor_scene(&mut node, &cached.palette, &palette);
        }
        fonts.assets.extend(cached.assets.clone());
        fonts.requests.extend(cached.requests.clone());
        if let Some(state) = crate::session::active() {
            state.borrow_mut().metrics.reused_text_layouts += 1;
        }
        return Ok(node);
    }
    let warnings = w.len();
    let previous = std::mem::take(&mut fonts.requests);
    let result = layout_text_uncached(spec, frame, fonts, w, file, loc);
    let requested = fonts.requests.clone();
    fonts.requests.extend(previous);
    if let Some(state) = crate::session::active() {
        state.borrow_mut().metrics.rebuilt_text_layouts += 1;
    }
    if let Ok(node) = &result {
        if w.len() == warnings && !w.iter().any(|d| d.code == "W_FONT") {
            let bytes = key.len() + node.approx_bytes() + 512;
            {
                let mut keys = BTreeSet::new();
                fn collect_json(n: &Json, keys: &mut BTreeSet<String>) {
                    if let Some(k) = n["fontFamily"].as_str() {
                        keys.insert(k.into());
                    }
                    if let Some(r) = n["runs"].as_array() {
                        for n in r {
                            collect_json(n, keys);
                        }
                    }
                }
                if let Some(t) = node.details().and_then(NodeDetails::text) {
                    for r in &t.runs {
                        match r {
                            TextRun::Glyph { font_family, .. } => {
                                keys.insert(font_family.clone());
                            }
                            TextRun::Raw(raw) => collect_json(raw, &mut keys),
                        }
                    }
                }
                let assets = keys
                    .into_iter()
                    .filter_map(|k| fonts.assets.get(&k).cloned().map(|v| (k, v)))
                    .collect();
                if let Some(old) = fonts.layouts.remove(&key) {
                    fonts.layout_bytes -= old.bytes;
                }
                fonts.layouts.insert(
                    key,
                    RetainedText {
                        node: node.clone(),
                        palette,
                        assets,
                        requests: requested,
                        bytes,
                    },
                );
                fonts.layout_bytes += bytes;
            }
        }
    }
    result
}
fn layout_text_uncached(
    spec: &Json,
    frame: Option<f64>,
    fonts: &mut FontSystem,
    w: &mut Vec<Diagnostic>,
    file: &str,
    loc: Loc,
) -> Result<SceneNode> {
    if jstr(spec, "kind", "") == "formula" {
        return formula(spec, fonts, w, file, loc).map(|j| SceneNode::from_json(&j));
    }
    let size = jnum(spec, "font_size", 10. * PT);
    let line_height = jnum(spec, "line_height", size * 1.2);
    if !size.is_finite()
        || !line_height.is_finite()
        || size <= 0.
        || line_height <= 0.
        || frame.is_some_and(|v| !v.is_finite() || v <= 0.)
    {
        return Err(Diagnostic::new("E_LAYOUT", "文字尺寸必须为正", file, loc));
    }
    let mut units = vec![];
    let mut all = String::new();
    let mut missing: BTreeMap<(String, usize, usize, usize), (BTreeSet<String>, Vec<String>)> =
        BTreeMap::new();
    for part in expanded_parts(spec, file, loc)? {
        let mut part = part;
        let part_file = jstr(&part, "file", file).to_owned();
        let part_loc = part
            .get("loc")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or(loc);
        let font_file = jstr(&part, "__font_file", &part_file);
        let font_loc = part
            .get("__font_loc")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or(part_loc);
        let psize = jnum(&part, "font_size", size);
        let stretch = jnum(&part, "font_width", 1.);
        if !stretch.is_finite() || stretch <= 0. {
            return Err(Diagnostic::new(
                "E_LAYOUT",
                "font_width 需要正比例，例如 80% 或 0.8",
                &part_file,
                part_loc,
            ));
        }
        let color = jstr(&part, "color", "#000000").to_owned();
        let weight = jnum(&part, "font_weight", 400.) as u16;
        let italic = jstr(&part, "font_style", "normal") == "italic"
            || part["italic"].as_bool().unwrap_or(false)
            || part["font_style"].as_bool().unwrap_or(false);
        let request = &part["font_family"];
        if !(100..=900).contains(&weight) || jnum(&part, "font_weight", 400.).fract() != 0. {
            return Err(Diagnostic::new(
                "E_FONT",
                "字重须为 100 到 900 的整数",
                &part_file,
                part_loc,
            ));
        }
        if !psize.is_finite() || psize <= 0. {
            return Err(Diagnostic::new(
                "E_LAYOUT",
                "文字尺寸必须为正",
                &part_file,
                part_loc,
            ));
        }
        if !request.is_null()
            && !(request.as_str().is_some_and(|s| !s.trim().is_empty())
                || request.as_array().is_some_and(|a| {
                    !a.is_empty()
                        && a.iter()
                            .all(|v| v.as_str().is_some_and(|s| !s.trim().is_empty()))
                }))
        {
            return Err(Diagnostic::new(
                "E_FONT",
                "font_family 需要非空字体名称、路径或字符串列表",
                &part_file,
                part_loc,
            ));
        }
        if jstr(&part, "kind", "") == "formula" {
            part["font_size"] = json!(psize);
            let mut f = formula(&part, fonts, w, &part_file, part_loc)?;
            if let Some(paint) = part.get("text_fill") {
                f["text_fill"] = paint.clone();
            }
            all.push('\u{fffc}');
            units.push(Unit {
                content: "\u{fffc}".into(),
                end: all.len(),
                key: None,
                requested_family: Json::Null,
                size: psize,
                color,
                weight,
                italic,
                stretch: 1.,
                width: jnum(&f, "width", 0.),
                ascent: jnum(&f, "ascent", 0.),
                descent: jnum(&f, "height", 0.) - jnum(&f, "ascent", 0.),
                art: Json::Null,
                formula: Some(f),
            });
            continue;
        }
        let content = value_text(&part["content"])
            .replace("\r\n", "\n")
            .replace('\t', "    ");
        for grapheme in content.graphemes(true) {
            all += grapheme;
            let key = if grapheme == "\n" {
                None
            } else {
                fonts.choose(request, weight, italic, grapheme, font_file, font_loc, w)
            };
            let (width, ascent, descent) = if let Some(key) = &key {
                measure(&fonts.assets[key], grapheme, psize)
            } else if grapheme == "\n" {
                (0., psize * 0.8, psize * 0.2)
            } else if grapheme.chars().all(char::is_whitespace) {
                (psize * 0.33, psize * 0.8, psize * 0.2)
            } else {
                let absent = missing
                    .entry((
                        part_file.clone(),
                        part_loc.line,
                        part_loc.column,
                        part_loc.offset,
                    ))
                    .or_default();
                if absent.0.insert(grapheme.to_owned()) {
                    absent.1.push(grapheme.to_owned());
                }
                (psize * 0.7, psize * 0.8, psize * 0.2)
            };
            units.push(Unit {
                content: grapheme.into(),
                end: all.len(),
                key,
                requested_family: json!(requested_family_name(fonts, request, font_file)),
                size: psize,
                color: color.clone(),
                weight,
                italic,
                stretch,
                width: width * stretch,
                ascent,
                descent,
                art: {
                    let mut art = serde_json::Map::new();
                    for k in ["text_fill", "text_stroke_color", "text_stroke_width"] {
                        if let Some(v) = part.get(k) {
                            art.insert(k.into(), v.clone());
                        }
                    }
                    if art.is_empty() {
                        Json::Null
                    } else {
                        Json::Object(art)
                    }
                },
                formula: None,
            });
        }
    }
    for ((file, line, column, offset), (_, values)) in missing {
        warn(
            w,
            format!(
                "字体列表缺少字形 {}，使用矢量方框替代",
                values
                    .iter()
                    .map(|s| format!(
                        "{s:?} ({})",
                        s.chars()
                            .map(|c| format!("U+{:04X}", c as u32))
                            .collect::<Vec<_>>()
                            .join(" ")
                    ))
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            &file,
            Loc {
                line,
                column,
                offset,
            },
        );
    }
    let breaks: BTreeSet<_> = unicode_linebreak::linebreaks(&all)
        .map(|(p, _)| p)
        .collect();
    let lines = linebreak::lines(&units, frame, &breaks, spec["linebreak"] == "optimized");
    drop(units);
    let count = lines.len();
    let align = jstr(spec, "align", "left");
    if !["left", "center", "right", "justify", "distributed"].contains(&align) {
        return Err(Diagnostic::new(
            "E_LAYOUT",
            "align 须为 left、center、right、justify 或 distributed",
            file,
            loc,
        ));
    }
    let mut runs = vec![];
    let mut y = 0.;
    let mut widest = 0f64;
    let mut offsets = Vec::new();
    let mut distributed_lines = Vec::new();
    let mut first_ascent = line_height * 0.8;
    for (line_index, (line, hard)) in lines.into_iter().enumerate() {
        let ascent = line.iter().fold(line_height * 0.8, |a, u| a.max(u.ascent));
        let descent = line.iter().fold(line_height * 0.2, |a, u| a.max(u.descent));
        if line_index == 0 {
            first_ascent = ascent;
        }
        let baseline = y + ascent;
        let line_text = line.iter().map(|u| u.content.as_str()).collect::<String>();
        let bidi = unicode_bidi::BidiInfo::new(&line_text, Some(unicode_bidi::Level::ltr()));
        let mut group_levels: Vec<unicode_bidi::Level> = vec![];
        let justify = align == "justify" && !hard && line_index + 1 < count && frame.is_some();
        // Units are grapheme clusters or whole formulas. Spread even the last
        // line, but keep natural shaping if there is no target width.
        let distribute = align == "distributed" && frame.is_some();
        let cjk_gap = |a: &Unit, b: &Unit| {
            justify
                && breaks.contains(&a.end)
                && (linebreak::cjk(&a.content) || linebreak::cjk(&b.content))
        };
        let mut byte = 0;
        let mut groups: Vec<Vec<Unit>> = vec![];
        for u in line {
            let level = bidi
                .levels
                .get(byte)
                .copied()
                .unwrap_or(unicode_bidi::Level::ltr());
            byte += u.content.len();
            if let Some(group) = groups.last_mut() {
                let p = &group[0];
                if u.formula.is_none()
                    && p.formula.is_none()
                    && u.key.is_some()
                    && u.key == p.key
                    && u.size == p.size
                    && u.stretch == p.stretch
                    && u.color == p.color
                    && u.weight == p.weight
                    && u.italic == p.italic
                    && u.art == p.art
                    && group_levels.last() == Some(&level)
                    && !distribute
                    && !(justify && (u.content == " " || p.content == " "))
                    && !group.last().is_some_and(|v| cjk_gap(v, &u))
                {
                    group.push(u);
                    continue;
                }
            }
            groups.push(vec![u]);
            group_levels.push(level);
        }
        let order = unicode_bidi::BidiInfo::reorder_visual(&group_levels);
        let groups: Vec<Vec<Unit>> = order
            .into_iter()
            .map(|i| std::mem::take(&mut groups[i]))
            .collect();
        let widths: Vec<f64> = groups
            .iter()
            .map(|g| {
                if let Some(key) = &g[0].key {
                    measure(
                        &fonts.assets[key],
                        &g.iter().map(|u| u.content.as_str()).collect::<String>(),
                        g[0].size,
                    )
                    .0 * g[0].stretch
                } else {
                    g[0].width
                }
            })
            .collect();
        let natural = widths.iter().sum::<f64>();
        widest = widest.max(natural);
        let mut x = match (frame, align) {
            (Some(w), "right") => w - natural,
            (Some(w), "center") => (w - natural) / 2.,
            (Some(w), "distributed") if groups.len() == 1 => (w - natural).max(0.) / 2.,
            _ => 0.,
        };
        let gaps: Vec<bool> = groups
            .iter()
            .enumerate()
            .map(|(i, g)| {
                let Some(next) = groups.get(i + 1) else {
                    return false;
                };
                let tail = g.last().unwrap();
                distribute || (justify && tail.content == " ") || cjk_gap(tail, &next[0])
            })
            .collect();
        let spaces = gaps.iter().filter(|v| **v).count();
        let extra = if spaces > 0 {
            widest = widest.max(frame.unwrap_or(natural));
            (frame.unwrap_or(natural) - natural).max(0.) / spaces as f64
        } else {
            0.
        };
        if distribute {
            distributed_lines.push(json!({"count": groups.len(), "spacing": extra}));
        }
        for ((group, width), gap) in groups.into_iter().zip(widths).zip(gaps) {
            let u = &group[0];
            offsets.push(u.end - u.content.len());
            if let Some(f) = &u.formula {
                let mut f = f.clone();
                f["x"] = json!(x);
                f["y"] = json!(baseline - u.ascent);
                runs.push(TextRun::Raw(f));
            } else if let Some(key) = &u.key {
                let font = &fonts.assets[key];
                let face = ttf_parser::Face::parse(&font.data, font.index).ok();
                let weight = face
                    .as_ref()
                    .map(|f| f.weight().to_number())
                    .unwrap_or(u.weight);
                let italic = face.as_ref().map(|f| f.is_italic()).unwrap_or(u.italic);
                let mut extra = BTreeMap::new();
                if u.stretch != 1. {
                    extra.insert("fontWidth".into(), json!(u.stretch));
                }
                if let Some(art) = u.art.as_object() {
                    for (k, v) in art {
                        extra.insert(k.clone(), v.clone());
                    }
                }
                runs.push(TextRun::Glyph {
                    content: group.iter().map(|u| u.content.as_str()).collect(),
                    x,
                    baseline,
                    width,
                    font_size: u.size,
                    font_family: key.clone(),
                    font_system_family: Some(font.family.clone()),
                    font_path: fonts.origins.get(key).cloned(),
                    font_face: fonts.face_names.get(key).cloned(),
                    font_weight: weight,
                    font_italic: italic,
                    color: u.color.clone(),
                    extra,
                });
            } else if !u.content.chars().all(char::is_whitespace) {
                let mut item = missing_box(x, baseline - u.ascent, u.size, &u.color);
                if u.stretch != 1. {
                    item["width"] = json!(u.size * 0.65 * u.stretch);
                }
                // Retain source semantics for editable exports; native rendering
                // still draws the same font-independent missing-glyph box.
                item["sourceContent"] = json!(u.content);
                item["requestedFamily"] = u.requested_family.clone();
                item["baseline"] = json!(baseline);
                item["fontSize"] = json!(u.size);
                item["fontWeight"] = json!(u.weight);
                item["fontItalic"] = json!(u.italic);
                if let Some(art) = u.art.as_object() {
                    for (k, v) in art {
                        item[k] = v.clone();
                    }
                }
                runs.push(TextRun::Raw(item));
            }
            x += width + if gap { extra } else { 0. };
        }
        y += (ascent + descent).max(line_height);
    }
    let mut node = SceneNode::new(NodeKind::Text, frame.unwrap_or(widest), y);
    if let Some(width) = frame.filter(|&width| widest > width + 1e-6) {
        w.push(Diagnostic::new(
            "W_TEXT_OVERFLOW",
            format!(
                "文字宽度溢出：指定 {width:.3} mm，实际 {widest:.3} mm，超出 {:.3} mm",
                widest - width
            ),
            file,
            loc,
        ));
    }
    if count > 1 || runs.len() > 1 || frame.is_some() {
        // Source byte offsets distinguish soft wraps from authored breaks,
        // even after the visual ordering of bidirectional runs has changed.
        let mut layout = json!({
            "align":align, "wrap":frame.is_some(), "width":widest, "height":y,
            "lineCount":count, "fontSize":size, "offsets":offsets
        });
        if !distributed_lines.is_empty() {
            layout["distributedLines"] = Json::Array(distributed_lines);
        }
        node.details_mut().extra.insert("textLayout".into(), layout);
    }
    let t = node.details_mut().text_mut();
    t.runs = runs;
    t.ascent = Some(first_ascent);
    t.line_height = Some(line_height);
    t.content = Some(all);
    Ok(node)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_fonts_produces_vector_boxes() {
        let mut fonts = FontSystem::new(false);
        let mut warnings = vec![];
        let n = layout_text(
            &json!({"content":"A中\u{10ffff}","font_size":4.}),
            None,
            &mut fonts,
            &mut warnings,
            "test.lay",
            Loc {
                line: 2,
                column: 3,
                offset: 0,
            },
        )
        .unwrap();
        assert!(fonts.assets.is_empty());
        assert_eq!(n["runs"].as_array().unwrap().len(), 3);
        assert!(
            n["runs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["kind"] == "box")
        );
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].message.contains("U+10FFFF"));
        assert_eq!(warnings[0].loc.line, 2);
    }
    #[test]
    fn formula_corpus_has_outlines_without_body_fonts() {
        let corpus: Vec<String> =
            serde_json::from_str(include_str!("../../../migration/formulas.json")).unwrap();
        for source in corpus {
            let mut fonts = FontSystem::new(false);
            let mut w = vec![];
            let n = formula(
                &json!({"content":source,"font_size":4.}),
                &mut fonts,
                &mut w,
                "formula.lay",
                Loc::default(),
            )
            .unwrap();
            assert!(n["width"].as_f64().unwrap() > 0.);
            assert!(!n["items"].as_array().unwrap().is_empty());
            assert!(w.is_empty(), "{source}: {w:?}");
            assert!(fonts.assets.is_empty());
        }
    }
    #[test]
    fn font_collection_face_can_be_extracted() {
        let data = include_bytes!("../../../tests/assets/LayMeshTest.ttc");
        let a = extract_face(data, 0).unwrap();
        let b = extract_face(data, 1).unwrap();
        assert!(ttf_parser::Face::parse(&a, 0).is_ok());
        assert!(ttf_parser::Face::parse(&b, 0).is_ok());
        assert_ne!(a, b);
    }
    #[test]
    fn explicit_list_never_uses_unlisted_fonts() {
        let mut fonts = FontSystem::new(false);
        fonts.register_font(
            "test",
            include_bytes!("../../../tests/assets/GFSNeohellenic.otf").to_vec(),
        );
        let mut warnings = vec![];
        let n = layout_text(
            &json!({"content":"Hello","font_family":["Unavailable"]}),
            None,
            &mut fonts,
            &mut warnings,
            "x.lay",
            Loc::default(),
        )
        .unwrap();
        assert!(fonts.assets.is_empty());
        assert!(
            n["runs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["kind"] == "box")
        );
    }
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    #[test]
    fn inline_math_raw_text_and_delimiters() {
        let mut f = FontSystem::new(false);
        let mut w = vec![];
        let node = layout_text(
            &json!({"content":"before $E=mc^2$ after","font_size":4.}),
            None,
            &mut f,
            &mut w,
            "test.lay",
            Loc::default(),
        )
        .unwrap();
        assert_eq!(
            node["runs"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| r["kind"] == "formula")
                .count(),
            1
        );
        let raw = layout_text(
            &json!({"content":{"value":"$x$","raw":true},"font_size":4.}),
            None,
            &mut f,
            &mut w,
            "test.lay",
            Loc::default(),
        )
        .unwrap();
        assert!(
            raw["runs"]
                .as_array()
                .unwrap()
                .iter()
                .all(|r| r["kind"] != "formula")
        );
        assert_eq!(
            layout_text(
                &json!({"content":"$unfinished"}),
                None,
                &mut f,
                &mut w,
                "test.lay",
                Loc::default()
            )
            .unwrap_err()
            .code,
            "E_FORMULA"
        );
    }
    #[test]
    fn legacy_math_font_warns_and_maps() {
        let mut f = FontSystem::new(false);
        let mut w = vec![];
        let n = formula(
            &json!({"source":"x","math_font":"mathjax-newcm"}),
            &mut f,
            &mut w,
            "f.lay",
            Loc {
                line: 2,
                column: 3,
                offset: 0,
            },
        )
        .unwrap();
        assert_eq!(n["mathFont"], "ratex-katex");
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].code, "W_FONT");
        assert_eq!(w[0].loc.line, 2);
    }
    #[test]
    fn missing_formula_unicode_uses_vector_boxes_with_and_without_text_fallback() {
        let mut f = FontSystem::new(false);
        let mut w = vec![];
        for enabled in [true, false] {
            let n = formula(
                &json!({"source":r"\text{中文}","math_text_fallback":enabled}),
                &mut f,
                &mut w,
                "f.lay",
                Loc::default(),
            )
            .unwrap();
            assert_eq!(n["mathMissingGlyphs"], json!(['中' as u32, '文' as u32]));
            assert!(
                n["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|i| i["kind"] == "path")
            );
        }
        assert!(w.iter().any(|d| d.code == "W_FONT"));
        assert!(f.assets.is_empty());
    }
    #[test]
    fn collection_postscript_face_is_preserved() {
        for (ext, data) in [
            (
                "ttc",
                include_bytes!("../../../tests/assets/LayMeshTest.ttc").as_slice(),
            ),
            (
                "otc",
                include_bytes!("../../../tests/assets/LayMeshTest.otc").as_slice(),
            ),
        ] {
            let face = ttf_parser::Face::parse(data, 1).unwrap();
            let name = face
                .names()
                .into_iter()
                .find(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME)
                .unwrap()
                .to_string()
                .unwrap();
            let mut host = Host::default();
            host.files
                .insert(format!("/test/font.{ext}"), data.to_vec());
            let mut f = FontSystem::new(false);
            let request = V::text(format!("./font.{ext}#{name}"));
            let mut w = vec![];
            f.load_requested(&request, &host, "/test/x.lay", Loc::default(), &mut w);
            let n = layout_text(
                &json!({"content":"A","font_family":[request.as_str()],"font_size":4.}),
                None,
                &mut f,
                &mut w,
                "/test/x.lay",
                Loc::default(),
            )
            .unwrap();
            assert_eq!(n["runs"][0]["kind"], "glyph");
            let key = n["runs"][0]["fontFamily"].as_str().unwrap();
            let chosen = ttf_parser::Face::parse(&f.assets[key].data, 0).unwrap();
            let chosen_name = chosen
                .names()
                .into_iter()
                .find(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME)
                .unwrap()
                .to_string()
                .unwrap();
            assert_eq!(chosen_name, name);
            assert!(w.is_empty());
        }
    }
    #[test]
    fn wrapping_and_alignment_are_measured() {
        let mut f = FontSystem::new(false);
        f.register_font(
            "test",
            include_bytes!("../../../tests/assets/GFSNeohellenic.otf").to_vec(),
        );
        let mut w = vec![];
        let n = layout_text(
            &json!({"content":"alpha beta gamma delta","align":"right","font_size":4.}),
            Some(22.),
            &mut f,
            &mut w,
            "x",
            Loc::default(),
        )
        .unwrap();
        let runs = n["runs"].as_array().unwrap();
        assert!(runs.len() > 1);
        assert!(
            runs.iter()
                .all(|r| (jnum(r, "x", 0.) + jnum(r, "width", 0.) - 22.).abs() < 1e-6)
        );
        assert!(n["height"].as_f64().unwrap() > 4.8);
    }
}

#[cfg(test)]
mod matching_tests {
    use super::*;
    #[test]
    fn fallback_ranking_is_reused_without_caching_glyphs_or_warning_locations() {
        let mut fonts = FontSystem::new(false);
        fonts.register_font(
            "font.ttf",
            include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
        );
        let request = json!("Missing Family");
        let mut warnings = vec![];
        for file in ["a.lay", "b.lay"] {
            assert!(
                fonts
                    .choose(
                        &request,
                        400,
                        false,
                        "A",
                        file,
                        Loc::default(),
                        &mut warnings
                    )
                    .is_some()
            );
        }
        assert_eq!(fonts.fallback_candidates.len(), 1);
        assert!(warnings.iter().any(|w| w.file == "a.lay"));
        assert!(warnings.iter().any(|w| w.file == "b.lay"));
        assert!(
            fonts
                .choose(
                    &request,
                    400,
                    false,
                    "\u{10ffff}",
                    "a.lay",
                    Loc::default(),
                    &mut warnings
                )
                .is_none()
        );
        assert!(
            fonts
                .choose(
                    &json!(["Missing Family"]),
                    400,
                    false,
                    "A",
                    "a.lay",
                    Loc::default(),
                    &mut warnings
                )
                .is_none()
        );
        fonts.choose(
            &request,
            700,
            true,
            "B",
            "a.lay",
            Loc::default(),
            &mut warnings,
        );
        assert_eq!(fonts.fallback_candidates.len(), 2);
        fonts.register_font(
            "new.ttf",
            include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
        );
        assert!(fonts.fallback_candidates.is_empty());
    }

    #[test]
    fn portable_font_binding_is_explicit_and_does_not_change_source() {
        let mut host = Host::default();
        host.files.insert(
            "/@laymesh/font-bindings.json".into(),
            br#"{"Missing Family":"DejaVu Sans"}"#.to_vec(),
        );
        let mut fonts = FontSystem::new(false);
        fonts.bind_host(&host);
        fonts.register_font(
            "/project/face.ttf",
            include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
        );
        let request = json!("Missing Family");
        let key = fonts
            .choose(
                &request,
                400,
                false,
                "Test",
                "a.lay",
                Loc::default(),
                &mut vec![],
            )
            .unwrap();
        assert_eq!(fonts.assets[&key].family, "DejaVu Sans");
        assert_eq!(request, json!("Missing Family"));
    }

    #[test]
    fn named_lookup_preserves_aliases_order_and_newly_registered_faces() {
        let bytes = include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec();
        let mut fonts = FontSystem::new(false);
        let mut warnings = vec![];
        let request = json!(["  DEJAVU_sans  "]);
        assert!(
            fonts
                .choose(
                    &request,
                    400,
                    false,
                    "A",
                    "x.lay",
                    Loc::default(),
                    &mut warnings
                )
                .is_none()
        );
        fonts.register_font("first.ttf", bytes.clone());
        fonts.register_font("second.ttf", bytes);
        warnings.clear();
        let key = fonts
            .choose(
                &request,
                400,
                false,
                "A",
                "x.lay",
                Loc::default(),
                &mut warnings,
            )
            .unwrap();
        assert_eq!(fonts.origins[&key], "first.ttf");
        assert!(warnings.is_empty());
        let key_by_postscript = fonts
            .choose(
                &json!(["DejaVuSans"]),
                400,
                false,
                "B",
                "x.lay",
                Loc::default(),
                &mut warnings,
            )
            .unwrap();
        assert_eq!(key, key_by_postscript);
        // Registration after the first successful lookup invalidates the index.
        let bytes = include_bytes!("../../../tests/assets/GFSNeohellenic.otf").to_vec();
        fonts.register_font("added.otf", bytes);
        let id = fonts.paths["added.otf"][0];
        let family = fonts.db.face(id).unwrap().families[0].0.clone();
        let key = fonts
            .choose(
                &json!([family]),
                400,
                false,
                "Abc",
                "x.lay",
                Loc::default(),
                &mut warnings,
            )
            .unwrap();
        assert_eq!(fonts.origins[&key], "added.otf");
    }
    #[test]
    fn normal_stretch_wins_over_condensed_with_the_same_family_and_weight() {
        let bytes = include_bytes!("../../../tests/assets/GFSNeohellenic.otf").to_vec();
        let mut fs = FontSystem::new(false);
        fs.register_font("condensed.otf", bytes.clone());
        let id = fs.paths["condensed.otf"][0];
        let mut face = fs.db.face(id).unwrap().clone();
        let family = face.families[0].0.clone();
        face.stretch = fontdb::Stretch::Condensed;
        fs.db.remove_face(id);
        let id = fs.db.push_face_info(face);
        fs.paths.insert("condensed.otf".into(), vec![id]);
        fs.register_font("normal.otf", bytes);
        let mut warnings = vec![];
        let key = fs
            .choose(
                &json!([family]),
                400,
                false,
                "Abc",
                "x.lay",
                Loc::default(),
                &mut warnings,
            )
            .unwrap();
        assert_eq!(fs.origins[&key], "normal.otf");
    }
}
