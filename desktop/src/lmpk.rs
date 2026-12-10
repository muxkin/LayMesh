use crate::{
    state::AppState,
    workspace::{WorkspaceInfo, open_path_internal},
};
use base64::Engine as _;
use kurbo::Rect;
use laymesh_render::raster::{PreparedRaster, encode_png_rgba};
use serde::{Deserialize, Serialize};
use std::{
    collections::hash_map::DefaultHasher,
    fs::{self, File},
    hash::{Hash, Hasher},
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Manager};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

pub const LMPK_SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LmpkManifest {
    pub schema_version: u32,
    pub app_version: String,
    pub title: String,
    pub entry: String,
    pub is_document: bool,
    pub page_count: usize,
    pub width_mm: f64,
    pub height_mm: f64,
    pub updated_unix: u64,
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub desktop_state: serde_json::Value,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LmpkSessionMeta {
    pub source_lmpk: String,
    pub lmpk_mtime_unix: u64,
    #[serde(default)]
    pub entry_rel: Option<String>,
    #[serde(default)]
    pub dirty_since_pack: bool,
    #[serde(default)]
    pub last_autosave_unix: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DraftMeta {
    pub id: String,
    pub template_id: String,
    pub title: String,
    pub entry: String,
    pub page_count: usize,
    pub width_mm: f64,
    pub height_mm: f64,
    pub created_unix: u64,
    pub updated_unix: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentCard {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub dimensions: String,
    pub page_count: Option<usize>,
    pub updated_unix: u64,
    pub preview_data_url: Option<String>,
    pub is_draft: bool,
    pub draft_id: Option<String>,
}

pub fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn file_mtime_unix(path: &Path) -> u64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn sessions_root(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("laymesh-desktop"))
        .join("lmpk-sessions")
}

pub fn drafts_root(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("laymesh-desktop"))
        .join("drafts")
}

fn canonicalize_with_ancestor(path: &Path) -> PathBuf {
    if let Ok(canon) = dunce::canonicalize(path) {
        return canon;
    }
    let mut missing = Vec::new();
    let mut cur = path;
    while let Some(name) = cur.file_name() {
        missing.push(name.to_os_string());
        let Some(parent) = cur.parent() else {
            break;
        };
        cur = parent;
        if let Ok(mut canon) = dunce::canonicalize(cur) {
            for part in missing.into_iter().rev() {
                canon.push(part);
            }
            return canon;
        }
    }
    dunce::simplified(path).to_path_buf()
}

pub fn normalized_path_key(path: &Path) -> String {
    let clean = canonicalize_with_ancestor(path);
    let s = clean.to_string_lossy().replace('\\', "/");
    if cfg!(windows) {
        s.to_ascii_lowercase()
    } else {
        s
    }
}

pub fn is_within_dir(path: &Path, dir: &Path) -> bool {
    let p_key = normalized_path_key(path);
    let d_key = normalized_path_key(dir);
    let prefix = if d_key.ends_with('/') {
        d_key.clone()
    } else {
        format!("{d_key}/")
    };
    p_key == d_key || p_key.starts_with(&prefix)
}

pub fn is_internal_session_path(app: &AppHandle, path: &Path) -> bool {
    is_within_dir(path, &sessions_root(app))
}

pub fn draft_dir_for_path(app: &AppHandle, path: &Path) -> Option<PathBuf> {
    let root = drafts_root(app);
    if !is_within_dir(path, &root) {
        return None;
    }
    let clean_root = dunce::canonicalize(&root).unwrap_or(root);
    let clean_path = dunce::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let rel = clean_path.strip_prefix(&clean_root).ok()?;
    let first = rel.components().next()?;
    let candidate = clean_root.join(first.as_os_str());
    candidate.is_dir().then_some(candidate)
}

pub const SESSION_META_FILE: &str = ".laymesh-session.json";
pub const DRAFT_META_FILE: &str = ".laymesh-draft.json";
pub const DRAFT_PREVIEW_FILE: &str = ".laymesh-preview.png";

pub fn read_session_meta(session_dir: &Path) -> Option<LmpkSessionMeta> {
    let text = fs::read_to_string(session_dir.join(SESSION_META_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_session_meta(session_dir: &Path, meta: &LmpkSessionMeta) {
    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let _ = fs::write(session_dir.join(SESSION_META_FILE), json);
    }
}

pub fn read_draft_meta(draft_dir: &Path) -> Option<DraftMeta> {
    let text = fs::read_to_string(draft_dir.join(DRAFT_META_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn write_draft_meta(draft_dir: &Path, meta: &DraftMeta) {
    if let Ok(json) = serde_json::to_string_pretty(meta) {
        let _ = fs::write(draft_dir.join(DRAFT_META_FILE), json);
    }
}

pub fn update_draft_metadata_from_state(state: &AppState, draft_dir: &Path, render_preview: bool) {
    let (title, page_count, width_mm, height_mm) = {
        let eng = state.engine.read().unwrap();
        let p0 = eng.doc.pages.first();
        (
            eng.doc.doc_name.clone(),
            eng.doc.pages.len(),
            p0.map(|p| p.meta.width).unwrap_or(320.0),
            p0.map(|p| p.meta.height).unwrap_or(180.0),
        )
    };
    let entry_rel = {
        let ws = state.workspace.read().unwrap();
        ws.entry_file
            .as_ref()
            .and_then(|e| e.strip_prefix(draft_dir).ok())
            .map(|p| p.to_string_lossy().replace('\\', "/"))
    };
    let mut meta = read_draft_meta(draft_dir).unwrap_or_else(|| DraftMeta {
        id: draft_dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "draft".into()),
        template_id: "custom".into(),
        title: "未命名草稿".into(),
        entry: "main.lay".into(),
        page_count: 1,
        width_mm: 160.0,
        height_mm: 90.0,
        created_unix: now_unix(),
        updated_unix: now_unix(),
    });
    if !title.is_empty() {
        meta.title = title;
    }
    if let Some(rel) = entry_rel {
        meta.entry = rel;
    }
    if page_count > 0 {
        meta.page_count = page_count;
        meta.width_mm = width_mm;
        meta.height_mm = height_mm;
    }
    meta.updated_unix = now_unix();
    write_draft_meta(draft_dir, &meta);

    if render_preview {
        if let Some(png) = render_cover_png(state, 480) {
            let _ = fs::write(draft_dir.join(DRAFT_PREVIEW_FILE), png);
        }
    }
}

fn is_precompressed_ext(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .as_deref(),
        Some("png" | "jpg" | "jpeg" | "webp" | "gif" | "mp4" | "webm" | "mp3" | "woff2" | "zip" | "lmpk")
    )
}

fn is_safe_archive_rel(rel: &str) -> bool {
    if rel.is_empty() || rel.starts_with('/') || rel.starts_with('\\') {
        return false;
    }
    Path::new(rel)
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
}

fn should_skip_pack_entry(name: &str) -> bool {
    name.starts_with('.')
        || matches!(
            name,
            "target" | "node_modules" | "__pycache__" | ".git" | "dist"
        )
        || name.ends_with(".lmpk")
}

fn collect_files_recursive(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if should_skip_pack_entry(&name) {
            continue;
        }
        if path.is_dir() {
            collect_files_recursive(root, &path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

pub fn render_cover_png(state: &AppState, max_width: u32) -> Option<Vec<u8>> {
    let doc = { state.engine.read().unwrap().doc.clone() };
    let page = doc.pages.first()?;
    let aspect = page.list.width / page.list.height.max(1.0);
    let w = max_width.clamp(160, 1280);
    let h = ((w as f64 / aspect).round() as u32).clamp(90, 720);
    let mut raster = PreparedRaster::new(page.list.clone()).ok()?;
    let frame = raster
        .render_region(Rect::new(0.0, 0.0, page.list.width, page.list.height), w, h)
        .ok()?;
    encode_png_rgba(frame.width, frame.height, &frame.rgba).ok()
}

/// Pack a workspace directory + live compilation metadata into a portable `.lmpk` archive.
pub fn pack_directory_to_lmpk(
    state: &AppState,
    root_dir: &Path,
    entry_file: Option<&Path>,
    output_lmpk: &Path,
) -> Result<LmpkManifest, String> {
    let (title, is_document, page_count, width_mm, height_mm) = {
        let eng = state.engine.read().unwrap();
        let p0 = eng.doc.pages.first();
        (
            if eng.doc.doc_name.is_empty() {
                output_lmpk
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "LayMesh Project".into())
            } else {
                eng.doc.doc_name.clone()
            },
            eng.doc.is_document,
            eng.doc.pages.len(),
            p0.map(|p| p.meta.width).unwrap_or(320.0),
            p0.map(|p| p.meta.height).unwrap_or(180.0),
        )
    };

    let entry_rel = entry_file
        .and_then(|e| e.strip_prefix(root_dir).ok())
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_else(|| "main.lay".into());

    let cover_png = render_cover_png(state, 640);
    let manifest = LmpkManifest {
        schema_version: LMPK_SCHEMA_VERSION,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        title,
        entry: entry_rel,
        is_document,
        page_count,
        width_mm,
        height_mm,
        updated_unix: now_unix(),
        thumbnail: cover_png.as_ref().map(|_| "preview.png".to_string()),
        desktop_state: serde_json::json!({}),
    };

    if let Some(parent) = output_lmpk.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("创建目标目录失败: {e}"))?;
        }
    }
    let tmp_path = output_lmpk.with_extension(format!("tmp-{}.lmpk", std::process::id()));
    let file = File::create(&tmp_path).map_err(|e| format!("创建 .lmpk 临时文件失败: {e}"))?;
    let mut zip = ZipWriter::new(file);

    // 1. Write manifest.json
    let manifest_bytes =
        serde_json::to_vec_pretty(&manifest).map_err(|e| format!("序列化 manifest 失败: {e}"))?;
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    zip.start_file("manifest.json", deflated)
        .map_err(|e| e.to_string())?;
    zip.write_all(&manifest_bytes).map_err(|e| e.to_string())?;

    // 2. Write preview.png cover thumbnail (stored for instant Welcome Hub read)
    if let Some(png) = &cover_png {
        zip.start_file("preview.png", stored)
            .map_err(|e| e.to_string())?;
        zip.write_all(png).map_err(|e| e.to_string())?;
    }

    // 3. Collect disk files + overlay any unsaved editor buffers
    let dirty_buffers = { state.workspace.read().unwrap().buffers.clone() };
    let mut files = Vec::new();
    collect_files_recursive(root_dir, root_dir, &mut files);
    files.sort();

    for abs in files {
        let Ok(rel) = abs.strip_prefix(root_dir) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if rel_str == "manifest.json" || rel_str == "preview.png" || !is_safe_archive_rel(&rel_str) {
            continue;
        }
        let canon = dunce::canonicalize(&abs).unwrap_or_else(|_| abs.clone());
        let data = if let Some(buf) = dirty_buffers.get(&canon) {
            buf.as_bytes().to_vec()
        } else {
            match fs::read(&abs) {
                Ok(b) => b,
                Err(_) => continue,
            }
        };
        let opts = if is_precompressed_ext(&abs) {
            stored
        } else {
            deflated
        };
        zip.start_file(&rel_str, opts).map_err(|e| e.to_string())?;
        zip.write_all(&data).map_err(|e| e.to_string())?;
    }

    zip.finish().map_err(|e| format!("完成 .lmpk 打包失败: {e}"))?;
    fs::rename(&tmp_path, output_lmpk).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("保存 .lmpk 失败: {e}")
    })?;
    Ok(manifest)
}

/// Extract a `.lmpk` package into a clean working directory and return `(work_dir, entry_abs)`.
pub fn extract_lmpk(lmpk_path: &Path, dest_dir: &Path) -> Result<(PathBuf, Option<PathBuf>), String> {
    let file = File::open(lmpk_path)
        .map_err(|e| format!("无法打开 .lmpk 文件 {}: {e}", lmpk_path.display()))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| format!("无效的 .lmpk 压缩包: {e}"))?;

    if dest_dir.exists() {
        let _ = fs::remove_dir_all(dest_dir);
    }
    fs::create_dir_all(dest_dir).map_err(|e| format!("创建解包目录失败: {e}"))?;

    let mut manifest: Option<LmpkManifest> = None;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().replace('\\', "/");
        if entry.is_dir() || !is_safe_archive_rel(&name) {
            continue;
        }
        let mut buf = Vec::new();
        entry.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        if name == "manifest.json" {
            manifest = serde_json::from_slice::<LmpkManifest>(&buf).ok();
            continue;
        }
        if name == "preview.png" {
            continue;
        }
        let out = dest_dir.join(&name);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&out, &buf).map_err(|e| e.to_string())?;
    }

    let entry_abs = manifest
        .and_then(|m| {
            if is_safe_archive_rel(&m.entry) {
                let candidate = dest_dir.join(&m.entry);
                candidate.is_file().then_some(candidate)
            } else {
                None
            }
        });
    Ok((dest_dir.to_path_buf(), entry_abs))
}

pub fn session_dir_for_lmpk(app: &AppHandle, lmpk_path: &Path) -> PathBuf {
    let mut hasher = DefaultHasher::new();
    normalized_path_key(lmpk_path).hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());
    sessions_root(app).join(key)
}

pub fn read_lmpk_card(path: &Path) -> Option<RecentCard> {
    let file = File::open(path).ok()?;
    let mut archive = ZipArchive::new(file).ok()?;
    let manifest: Option<LmpkManifest> = archive.by_name("manifest.json").ok().and_then(|mut f| {
        let mut s = String::new();
        f.read_to_string(&mut s).ok()?;
        serde_json::from_str(&s).ok()
    });
    let preview_data_url = archive.by_name("preview.png").ok().and_then(|mut f| {
        let mut bytes = Vec::new();
        f.read_to_end(&mut bytes).ok()?;
        Some(format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        ))
    });
    let fallback_name = path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Package".into());
    let mtime = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (name, dimensions, page_count, updated_unix) = match manifest {
        Some(m) => (
            m.title,
            format!("{:.0} × {:.0} mm", m.width_mm, m.height_mm),
            Some(m.page_count),
            m.updated_unix.max(mtime),
        ),
        None => (fallback_name, "LayMesh Package".into(), None, mtime),
    };
    Some(RecentCard {
        path: path.to_string_lossy().to_string(),
        name,
        kind: "LayMesh Package (.lmpk)".into(),
        dimensions,
        page_count,
        updated_unix,
        preview_data_url,
        is_draft: false,
        draft_id: None,
    })
}

pub fn read_draft_card(draft_dir: &Path) -> Option<RecentCard> {
    if !draft_dir.is_dir() {
        return None;
    }
    let meta = read_draft_meta(draft_dir)?;
    let preview_data_url = fs::read(draft_dir.join(DRAFT_PREVIEW_FILE)).ok().map(|bytes| {
        format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        )
    });
    let updated_unix = meta.updated_unix.max(file_mtime_unix(draft_dir));
    Some(RecentCard {
        path: draft_dir.to_string_lossy().to_string(),
        name: meta.title,
        kind: "未归档草稿".into(),
        dimensions: format!("{:.0} × {:.0} mm", meta.width_mm, meta.height_mm),
        page_count: Some(meta.page_count),
        updated_unix,
        preview_data_url,
        is_draft: true,
        draft_id: Some(meta.id),
    })
}

#[tauri::command]
pub async fn pick_lmpk_save_path(default_name: Option<String>) -> Option<String> {
    let name = default_name.unwrap_or_else(|| "project.lmpk".into());
    rfd::AsyncFileDialog::new()
        .set_file_name(&name)
        .add_filter("LayMesh Package", &["lmpk"])
        .save_file()
        .await
        .map(|h| h.path().to_string_lossy().to_string())
}

#[tauri::command]
pub async fn pack_to_lmpk(
    app: AppHandle,
    output_path: String,
) -> Result<LmpkManifest, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let (root, entry) = {
            let ws = state.workspace.read().unwrap();
            let root = ws
                .root_dir
                .clone()
                .ok_or_else(|| "尚未打开可打包的工作区".to_string())?;
            (root, ws.entry_file.clone())
        };
        pack_directory_to_lmpk(&state, &root, entry.as_deref(), Path::new(&output_path))
    })
    .await
    .map_err(|e| format!("打包任务失败: {e}"))?
}

#[tauri::command]
pub async fn unpack_lmpk_to_folder(
    app: AppHandle,
    lmpk_path: String,
    dest_dir: String,
) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let (dir, entry_opt) = extract_lmpk(Path::new(&lmpk_path), Path::new(&dest_dir))?;
        let target = entry_opt.unwrap_or(dir);
        open_path_internal(&app_clone, &state, &target)
    })
    .await
    .map_err(|e| format!("解包任务失败: {e}"))?
}

#[tauri::command]
pub async fn promote_draft_to_lmpk(
    app: AppHandle,
    output_path: String,
) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let (draft_dir, entry) = {
            let ws = state.workspace.read().unwrap();
            let draft = ws
                .active_draft
                .clone()
                .ok_or_else(|| "当前工作区不是草稿".to_string())?;
            (draft, ws.entry_file.clone())
        };
        // Flush any dirty in-memory buffers to draft_dir before packing.
        crate::workspace::flush_buffers_to_disk(&state)?;
        let out_path = PathBuf::from(&output_path);
        pack_directory_to_lmpk(&state, &draft_dir, entry.as_deref(), &out_path)?;

        // Clear active_draft + watcher before deleting the temporary draft folder.
        {
            let mut ws = state.workspace.write().unwrap();
            ws.watcher = None;
            ws.active_draft = None;
            ws.dirty_since_pack = false;
            ws.recovered_autosave = false;
        }
        let info = open_path_internal(&app_clone, &state, &out_path)?;
        let _ = fs::remove_dir_all(&draft_dir);
        Ok(info)
    })
    .await
    .map_err(|e| format!("保存草稿为 .lmpk 失败: {e}"))?
}

#[tauri::command]
pub async fn delete_draft(app: AppHandle, path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let target = PathBuf::from(&path);
        let Some(draft_dir) = draft_dir_for_path(&app, &target) else {
            return Err("只能删除草稿目录内的项目".into());
        };
        let state = app.state::<AppState>();
        let is_active = {
            let ws = state.workspace.read().unwrap();
            ws.active_draft
                .as_ref()
                .is_some_and(|cur| normalized_path_key(cur) == normalized_path_key(&draft_dir))
        };
        if is_active {
            let mut ws = state.workspace.write().unwrap();
            ws.watcher = None;
            ws.root_dir = None;
            ws.entry_file = None;
            ws.active_draft = None;
            ws.buffers.clear();
            ws.dirty.clear();
            ws.dependencies.clear();
        }
        fs::remove_dir_all(&draft_dir).map_err(|e| format!("删除草稿失败: {e}"))
    })
    .await
    .map_err(|e| format!("删除草稿任务失败: {e}"))?
}

#[tauri::command]
pub async fn list_recent_cards(app: AppHandle) -> Result<Vec<RecentCard>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let recent = { state.workspace.read().unwrap().recent_paths.clone() };
        let mut cards = Vec::new();
        let mut seen = std::collections::HashSet::<String>::new();

        // 1. Include all unarchived persistent drafts first.
        let drafts_dir = drafts_root(&app);
        if let Ok(entries) = fs::read_dir(&drafts_dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if let Some(card) = read_draft_card(&p) {
                    if seen.insert(normalized_path_key(&p)) {
                        cards.push(card);
                    }
                }
            }
        }

        // 2. Include user's recent projects (filtering out internal session/draft paths).
        for raw in recent {
            let p = Path::new(&raw);
            if !p.exists() || is_internal_session_path(&app, p) || draft_dir_for_path(&app, p).is_some() {
                continue;
            }
            if !seen.insert(normalized_path_key(p)) {
                continue;
            }
            let clean = dunce::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
            if clean
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lmpk"))
            {
                if let Some(card) = read_lmpk_card(&clean) {
                    cards.push(card);
                    continue;
                }
            }
            let mtime = file_mtime_unix(&clean);
            let ext = clean
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let kind = match ext.as_str() {
                "laydoc" => "LayMesh Deck (.laydoc)",
                "lay" => "LayMesh Scene (.lay)",
                _ => "Workspace Folder",
            }
            .to_string();
            let name = clean
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| clean.to_string_lossy().to_string());
            cards.push(RecentCard {
                path: clean.to_string_lossy().to_string(),
                name,
                kind,
                dimensions: "本地源码".into(),
                page_count: None,
                updated_unix: mtime,
                preview_data_url: None,
                is_draft: false,
                draft_id: None,
            });
        }
        cards.sort_by(|a, b| b.updated_unix.cmp(&a.updated_unix));
        cards
    })
    .await
    .map_err(|e| format!("读取最近项目失败: {e}"))
}
