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
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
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
    lmpk_path.to_string_lossy().hash(&mut hasher);
    let key = format!("{:016x}", hasher.finish());
    let base = app
        .path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("laymesh-desktop"));
    base.join("lmpk-sessions").join(key)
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
pub async fn list_recent_cards(app: AppHandle) -> Result<Vec<RecentCard>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let recent = { state.workspace.read().unwrap().recent_paths.clone() };
        let mut cards = Vec::new();
        for raw in recent {
            let p = Path::new(&raw);
            if !p.exists() {
                continue;
            }
            if p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("lmpk"))
            {
                if let Some(card) = read_lmpk_card(p) {
                    cards.push(card);
                    continue;
                }
            }
            let mtime = fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let ext = p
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
            let name = p
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| raw.clone());
            cards.push(RecentCard {
                path: raw,
                name,
                kind,
                dimensions: "本地源码".into(),
                page_count: None,
                updated_unix: mtime,
                preview_data_url: None,
            });
        }
        cards
    })
    .await
    .map_err(|e| format!("读取最近项目失败: {e}"))
}
