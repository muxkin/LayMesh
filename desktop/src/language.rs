use crate::state::AppState;
use laymesh_language::{LanguageService, byte_offset, utf16_offset};
use serde::Serialize;
use serde_json::{Value as J, json};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    sync::OnceLock,
};
use tauri::{AppHandle, Manager};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemFontInfo {
    pub family: String,
    pub style: String,
    pub postscript_name: String,
    pub weight: u16,
    pub italic: bool,
    pub path: String,
    pub font_index: u32,
}

fn collect_language_documents(state: &AppState, focus_file: &str) -> BTreeMap<String, String> {
    let mut docs = BTreeMap::new();
    let ws = state.workspace.read().unwrap();

    // Load small source files from workspace root (so cross-file definitions/CSS work)
    if let Some(root) = &ws.root_dir {
        fn scan_dir(dir: &Path, depth: usize, out: &mut BTreeMap<String, String>) {
            if depth > 4 || out.len() > 128 {
                return;
            }
            let Ok(entries) = fs::read_dir(dir) else {
                return;
            };
            for entry in entries.flatten() {
                let p = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') || matches!(name.as_str(), "target" | "node_modules" | "dist") {
                    continue;
                }
                if p.is_dir() {
                    scan_dir(&p, depth + 1, out);
                } else if matches!(
                    p.extension().and_then(|e| e.to_str()),
                    Some("lay" | "laydoc" | "lcss" | "css")
                ) {
                    if let Ok(meta) = entry.metadata() {
                        if meta.len() <= 512 * 1024 {
                            if let Ok(text) = fs::read_to_string(&p) {
                                let key = dunce::canonicalize(&p)
                                    .unwrap_or(p)
                                    .to_string_lossy()
                                    .to_string();
                                out.insert(key, text);
                            }
                        }
                    }
                }
            }
        }
        scan_dir(root, 0, &mut docs);
    }

    // Overlay unsaved in-memory buffers
    for (path, text) in &ws.buffers {
        docs.insert(path.to_string_lossy().to_string(), text.clone());
    }

    // Ensure focus file is present even if outside workspace scan cap
    if !focus_file.is_empty() && !docs.contains_key(focus_file) {
        if let Ok(text) = fs::read_to_string(focus_file) {
            docs.insert(focus_file.to_string(), text);
        }
    }
    docs
}

fn convert_offsets_to_utf16(v: &mut J, source: &str, files: &BTreeMap<String, String>) {
    match v {
        J::Array(a) => {
            for x in a {
                convert_offsets_to_utf16(x, source, files);
            }
        }
        J::Object(m) => {
            let own = m
                .get("uri")
                .and_then(J::as_str)
                .and_then(|u| {
                    files
                        .get(u)
                        .map(String::as_str)
                        .or_else(|| laymesh_language::stylesheets::content(u))
                })
                .unwrap_or(source);
            for key in ["from", "to"] {
                if let Some(n) = m.get(key).and_then(J::as_u64) {
                    m.insert(key.into(), json!(utf16_offset(own, n as usize)));
                }
            }
            for child in m.values_mut() {
                convert_offsets_to_utf16(child, source, files);
            }
        }
        _ => {}
    }
}

#[tauri::command]
pub async fn lang_query(
    app: AppHandle,
    file: String,
    method: String,
    offset: Option<usize>,
    locale: Option<String>,
) -> Result<J, String> {
    if method == "stylesheetContent" {
        if let Some(text) = laymesh_language::stylesheets::content(&file) {
            return Ok(json!({ "text": text }));
        }
        return Ok(J::Null);
    }

    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let docs = collect_language_documents(&state, &file);
        let mut service = state.language.lock().unwrap();
        service.locale = locale.unwrap_or_else(|| "zh".into());
        service.documents = docs;

        let source = service
            .documents
            .get(&file)
            .cloned()
            .unwrap_or_default();
        let utf16_pos = offset.unwrap_or(0);
        let byte_pos = byte_offset(&source, utf16_pos);

        let mut result = if method == "colors" {
            service.document_colors(&file)
        } else {
            service.query(&method, &file, byte_pos)
        };
        convert_offsets_to_utf16(&mut result, &source, &service.documents);
        Ok(result)
    })
    .await
    .map_err(|e| format!("语言服务查询失败: {e}"))?
}

#[tauri::command]
pub async fn lang_color_presentations(
    app: AppHandle,
    file: String,
    from: usize,
    to: usize,
    rgba: [f64; 4],
) -> Result<J, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let docs = collect_language_documents(&state, &file);
        let mut service = state.language.lock().unwrap();
        service.documents = docs;
        let source = service
            .documents
            .get(&file)
            .cloned()
            .unwrap_or_default();
        let mut result = service.color_presentations(
            &file,
            byte_offset(&source, from),
            byte_offset(&source, to),
            rgba,
        );
        if let Some(arr) = result.as_array_mut() {
            for v in arr {
                v["from"] = json!(from);
                v["to"] = json!(to);
            }
        }
        Ok(result)
    })
    .await
    .map_err(|e| format!("颜色建议查询失败: {e}"))?
}

pub fn lang_format_sync(file: &str, content: &str) -> Result<String, String> {
    let mut service = LanguageService::new("zh");
    service.update(file, content);
    let edits = service.formatting(file, &json!({ "tabSize": 2, "insertSpaces": true }), None);
    let Some(arr) = edits.as_array() else {
        return Ok(content.to_string());
    };
    if arr.is_empty() {
        return Ok(content.to_string());
    }
    // Apply LSP TextEdits from end to start
    let mut out = content.to_string();
    let mut parsed: Vec<(usize, usize, String)> = Vec::new();
    for edit in arr {
        let Some(range) = edit.get("range") else { continue };
        let Some(start) = range.get("start") else { continue };
        let Some(end) = range.get("end") else { continue };
        let new_text = edit
            .get("newText")
            .and_then(J::as_str)
            .unwrap_or("")
            .to_string();
        let s = laymesh_language::offset(content, start);
        let e = laymesh_language::offset(content, end);
        parsed.push((s, e, new_text));
    }
    parsed.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
    for (s, e, text) in parsed {
        if s <= e && e <= out.len() && out.is_char_boundary(s) && out.is_char_boundary(e) {
            out.replace_range(s..e, &text);
        }
    }
    Ok(out)
}

#[tauri::command]
pub async fn lang_format(file: String, content: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || lang_format_sync(&file, &content))
        .await
        .map_err(|e| format!("格式化任务失败: {e}"))?
}

pub fn scan_system_fonts() -> Vec<SystemFontInfo> {
    static FONTS: OnceLock<Vec<SystemFontInfo>> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            let mut seen = std::collections::HashSet::<String>::new();
            let mut list = Vec::new();
            for face in db.faces() {
                let family = face
                    .families
                    .first()
                    .map(|(name, _)| name.clone())
                    .unwrap_or_default();
                if family.is_empty() {
                    continue;
                }
                let weight = face.weight.0;
                let italic = matches!(face.style, fontdb::Style::Italic | fontdb::Style::Oblique);
                let style = format!(
                    "{}{}",
                    match weight {
                        0..=250 => "Thin",
                        251..=350 => "Light",
                        351..=450 => "Regular",
                        451..=550 => "Medium",
                        551..=650 => "SemiBold",
                        651..=750 => "Bold",
                        _ => "Black",
                    },
                    if italic { " Italic" } else { "" }
                );
                let path = match &face.source {
                    fontdb::Source::File(p) | fontdb::Source::SharedFile(p, _) => {
                        p.to_string_lossy().to_string()
                    }
                    _ => String::new(),
                };
                let dedup = format!("{family}|{style}|{}", face.post_script_name);
                if !seen.insert(dedup) {
                    continue;
                }
                list.push(SystemFontInfo {
                    family,
                    style,
                    postscript_name: face.post_script_name.clone(),
                    weight,
                    italic,
                    path,
                    font_index: face.index,
                });
            }
            list.sort_by(|a, b| {
                a.family
                    .to_lowercase()
                    .cmp(&b.family.to_lowercase())
                    .then_with(|| a.weight.cmp(&b.weight))
            });
            list
        })
        .clone()
}

#[tauri::command]
pub async fn list_system_fonts() -> Result<Vec<SystemFontInfo>, String> {
    tauri::async_runtime::spawn_blocking(scan_system_fonts)
        .await
        .map_err(|e| format!("扫描系统字体失败: {e}"))
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StyleLibraryItem {
    pub name: String,
    pub path: String,
    pub version: String,
    pub license: String,
}

#[tauri::command]
pub fn list_style_libraries() -> Vec<StyleLibraryItem> {
    laymesh_core::style::bundled_stylesheets()
        .iter()
        .map(|s| StyleLibraryItem {
            name: s.name.clone(),
            path: s.path(),
            version: s.version.clone(),
            license: s.license.clone(),
        })
        .collect()
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransitionCatalogItem {
    pub name: String,
    pub has_textures: bool,
    pub param_count: usize,
}

#[tauri::command]
pub fn list_transitions() -> Vec<TransitionCatalogItem> {
    laymesh_core::page_transition::CATALOG
        .iter()
        .filter_map(|v| {
            let name = v.get("name")?.as_str()?.to_string();
            let has_textures = v
                .get("textures")
                .and_then(|t| t.as_array())
                .is_some_and(|a| !a.is_empty());
            let param_count = v
                .get("defaultParams")
                .and_then(|p| p.as_object())
                .map(|m| m.len())
                .unwrap_or(0);
            Some(TransitionCatalogItem {
                name,
                has_textures,
                param_count,
            })
        })
        .collect()
}
