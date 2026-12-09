use crate::{
    engine, lmpk,
    state::{AppState, CompileSummary},
};
use notify::{EventKind, RecursiveMode, Watcher};
use serde::Serialize;
use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

const MAX_TREE_DEPTH: usize = 5;
const MAX_RECENT: usize = 12;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    pub name: String,
    pub path: String,
    pub rel_path: String,
    pub is_dir: bool,
    pub ext: String,
    pub children: Vec<TreeNode>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceInfo {
    pub root_dir: Option<String>,
    pub entry_file: Option<String>,
    pub active_lmpk: Option<String>,
    pub tree: Vec<TreeNode>,
    pub dirty_files: Vec<String>,
    pub recent_paths: Vec<String>,
    pub session_type: String,
    pub initial_view: Option<String>,
    pub verify_m1: bool,
    pub verify_m2: bool,
    pub verify_m3: bool,
    pub verify_m4: bool,
    pub summary: CompileSummary,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileContent {
    pub path: String,
    pub name: String,
    pub content: String,
    pub dirty: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalChangePayload {
    pub paths: Vec<String>,
    pub affects_entry: bool,
}

fn should_skip_dir(name: &str) -> bool {
    matches!(
        name,
        ".git" | "target" | "node_modules" | "__pycache__" | ".venv" | "dist" | ".DS_Store"
    )
}

fn build_tree(root: &Path, dir: &Path, depth: usize) -> Vec<TreeNode> {
    if depth > MAX_TREE_DEPTH {
        return Vec::new();
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut nodes = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || should_skip_dir(&name) {
            continue;
        }
        let is_dir = path.is_dir();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let rel_path = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let children = if is_dir {
            build_tree(root, &path, depth + 1)
        } else {
            Vec::new()
        };
        nodes.push(TreeNode {
            name,
            path: path.to_string_lossy().to_string(),
            rel_path,
            is_dir,
            ext,
            children,
        });
    }
    nodes.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    nodes
}

fn detect_entry_in_dir(dir: &Path) -> Option<PathBuf> {
    let preferred = ["deck.laydoc", "main.laydoc", "main.lay", "index.lay"];
    for name in preferred {
        let p = dir.join(name);
        if p.is_file() {
            return Some(p);
        }
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return None;
    };
    let mut laydocs = Vec::new();
    let mut lays = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        match p.extension().and_then(|e| e.to_str()) {
            Some("laydoc") => laydocs.push(p),
            Some("lay") => lays.push(p),
            _ => {}
        }
    }
    laydocs.sort();
    lays.sort();
    laydocs.into_iter().next().or_else(|| lays.into_iter().next())
}

fn recent_store_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("recent.json"))
}

pub fn load_recent(app: &AppHandle) -> Vec<String> {
    let Some(path) = recent_store_path(app) else {
        return Vec::new();
    };
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&text)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| Path::new(p).exists())
        .take(MAX_RECENT)
        .collect()
}

fn save_recent(app: &AppHandle, recent: &[String]) {
    let Some(path) = recent_store_path(app) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(recent) {
        let _ = fs::write(path, json);
    }
}

fn push_recent(app: &AppHandle, ws: &mut crate::state::WorkspaceState, item: &Path) {
    let s = item.to_string_lossy().to_string();
    ws.recent_paths.retain(|p| p != &s);
    ws.recent_paths.insert(0, s);
    ws.recent_paths.truncate(MAX_RECENT);
    save_recent(app, &ws.recent_paths);
}

fn install_watcher(app: &AppHandle, root: &Path) -> Option<notify::RecommendedWatcher> {
    let handle = app.clone();
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        let Ok(event) = res else { return };
        match event.kind {
            EventKind::Modify(_) | EventKind::Create(_) | EventKind::Remove(_) => {}
            _ => return,
        }
        let state = handle.state::<AppState>();
        let now = Instant::now();
        let mut changed = Vec::new();
        let mut affects_entry = false;
        {
            let ws = state.workspace.read().unwrap();
            for p in event.paths {
                let canon = dunce::canonicalize(&p).unwrap_or(p);
                if let Some(ts) = ws.last_internal_save.get(&canon) {
                    if now.duration_since(*ts) < Duration::from_millis(400) {
                        continue;
                    }
                }
                if ws.entry_file.as_ref() == Some(&canon) || ws.dependencies.contains(&canon) {
                    affects_entry = true;
                }
                changed.push(canon.to_string_lossy().to_string());
            }
        }
        if changed.is_empty() {
            return;
        }
        let _ = handle.emit(
            "workspace:external-change",
            ExternalChangePayload {
                paths: changed,
                affects_entry,
            },
        );
        if affects_entry {
            let _ = engine::recompile_and_emit(&handle, &state);
        }
    })
    .ok()?;
    if watcher.watch(root, RecursiveMode::Recursive).is_err() {
        return None;
    }
    Some(watcher)
}

pub fn open_path_internal(
    app: &AppHandle,
    state: &AppState,
    raw_path: &Path,
) -> Result<WorkspaceInfo, String> {
    let canon = dunce::canonicalize(raw_path)
        .map_err(|e| format!("无法打开路径 {}: {e}", raw_path.display()))?;

    let is_lmpk = canon.is_file()
        && canon
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lmpk"));

    let (root_dir, entry_file, active_lmpk) = if is_lmpk {
        // Release any existing directory watcher before extracting into session_dir,
        // so Windows ReadDirectoryChangesW handles never block remove_dir_all.
        state.workspace.write().unwrap().watcher = None;
        let session_dir = lmpk::session_dir_for_lmpk(app, &canon);
        let (unpacked_root, entry_opt) = lmpk::extract_lmpk(&canon, &session_dir)?;
        let entry = entry_opt.or_else(|| detect_entry_in_dir(&unpacked_root));
        (unpacked_root, entry, Some(canon.clone()))
    } else if canon.is_dir() {
        let entry = detect_entry_in_dir(&canon);
        (canon.clone(), entry, None)
    } else {
        let parent = canon
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        let entry = match canon.extension().and_then(|e| e.to_str()) {
            Some("lay" | "laydoc") => Some(canon.clone()),
            _ => detect_entry_in_dir(&parent),
        };
        (parent, entry, None)
    };

    let watcher = install_watcher(app, &root_dir);
    {
        let mut ws = state.workspace.write().unwrap();
        ws.root_dir = Some(root_dir.clone());
        ws.entry_file = entry_file.clone();
        ws.active_lmpk = active_lmpk;
        ws.buffers.clear();
        ws.dirty.clear();
        ws.dependencies.clear();
        ws.watcher = watcher;
        push_recent(app, &mut ws, &canon);
    }

    // Reset active page & thumbnail cache when switching entry
    {
        let mut eng = state.engine.write().unwrap();
        eng.active_page = 0;
    }
    state.thumbnails.lock().unwrap().clear();

    state.compiler.notify_root(Some(&root_dir));
    let summary = engine::recompile_and_emit(app, state)?;
    Ok(snapshot_workspace_info(state, summary))
}

pub fn snapshot_workspace_info(state: &AppState, summary: CompileSummary) -> WorkspaceInfo {
    let ws = state.workspace.read().unwrap();
    let tree = ws
        .root_dir
        .as_ref()
        .map(|r| build_tree(r, r, 0))
        .unwrap_or_default();
    let dirty_files = ws
        .dirty
        .iter()
        .map(|p| p.to_string_lossy().to_string())
        .collect();
    WorkspaceInfo {
        root_dir: ws.root_dir.as_ref().map(|p| p.to_string_lossy().to_string()),
        entry_file: ws.entry_file.as_ref().map(|p| p.to_string_lossy().to_string()),
        active_lmpk: ws.active_lmpk.as_ref().map(|p| p.to_string_lossy().to_string()),
        tree,
        dirty_files,
        recent_paths: ws.recent_paths.clone(),
        session_type: platform_label(),
        initial_view: std::env::var("LAYMESH_DESKTOP_VIEW").ok(),
        verify_m1: state.config.verify_m1,
        verify_m2: state.config.verify_m2,
        verify_m3: state.config.verify_m3,
        verify_m4: state.config.verify_m4,
        summary,
    }
}

fn platform_label() -> String {
    match std::env::consts::OS {
        "windows" => "Windows".into(),
        "macos" => "macOS".into(),
        "linux" => match std::env::var("XDG_SESSION_TYPE")
            .ok()
            .filter(|s| !s.is_empty())
        {
            Some(sess) => sess,
            None => "Linux".into(),
        },
        other => other.into(),
    }
}

fn ensure_within_workspace(state: &AppState, raw: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(raw);
    let canon = dunce::canonicalize(&p).unwrap_or(p);
    let ws = state.workspace.read().unwrap();
    if let Some(root) = &ws.root_dir {
        let root_canon = dunce::canonicalize(root).unwrap_or_else(|_| root.clone());
        if !canon.starts_with(&root_canon) {
            return Err(format!("路径不在当前工作区内: {}", canon.display()));
        }
    }
    Ok(canon)
}

#[tauri::command]
pub async fn get_workspace_info(app: AppHandle) -> Result<WorkspaceInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let summary = {
            let eng = state.engine.read().unwrap();
            eng.doc.summary(eng.active_page)
        };
        snapshot_workspace_info(&state, summary)
    })
    .await
    .map_err(|e| format!("读取工作区信息失败: {e}"))
}

#[tauri::command]
pub async fn pick_open_file() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .add_filter("LayMesh", &["lmpk", "lay", "laydoc", "lcss"])
        .pick_file()
        .await
        .map(|h| h.path().to_string_lossy().to_string())
}

#[tauri::command]
pub async fn pick_open_folder() -> Option<String> {
    rfd::AsyncFileDialog::new()
        .pick_folder()
        .await
        .map(|h| h.path().to_string_lossy().to_string())
}

#[tauri::command]
pub async fn open_workspace(app: AppHandle, path: String) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        open_path_internal(&app_clone, &state, Path::new(&path))
    })
    .await
    .map_err(|e| format!("打开工作区失败: {e}"))?
}

#[tauri::command]
pub async fn set_entry_file(app: AppHandle, path: String) -> Result<CompileSummary, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let canon = ensure_within_workspace(&state, &path)?;
        {
            let mut ws = state.workspace.write().unwrap();
            ws.entry_file = Some(canon);
        }
        {
            let mut eng = state.engine.write().unwrap();
            eng.active_page = 0;
        }
        engine::recompile_and_emit(&app_clone, &state)
    })
    .await
    .map_err(|e| format!("切换入口文件失败: {e}"))?
}

#[tauri::command]
pub async fn read_workspace_file(app: AppHandle, path: String) -> Result<FileContent, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let canon = ensure_within_workspace(&state, &path)?;
        let ws = state.workspace.read().unwrap();
        let dirty = ws.dirty.contains(&canon);
        let content = if let Some(buf) = ws.buffers.get(&canon) {
            buf.clone()
        } else {
            fs::read_to_string(&canon)
                .map_err(|e| format!("读取失败 {}: {e}", canon.display()))?
        };
        let name = canon
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.clone());
        Ok(FileContent {
            path: canon.to_string_lossy().to_string(),
            name,
            content,
            dirty,
        })
    })
    .await
    .map_err(|e| format!("读取文件任务失败: {e}"))?
}

#[tauri::command]
pub async fn update_buffer(
    app: AppHandle,
    path: String,
    content: String,
    recompile: bool,
) -> Result<Option<CompileSummary>, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let canon = ensure_within_workspace(&state, &path)?;
        {
            let mut ws = state.workspace.write().unwrap();
            ws.buffers.insert(canon.clone(), content);
            ws.dirty.insert(canon);
        }
        if recompile {
            Ok(Some(engine::recompile_and_emit(&app_clone, &state)?))
        } else {
            Ok(None)
        }
    })
    .await
    .map_err(|e| format!("更新缓冲区任务失败: {e}"))?
}

#[tauri::command]
pub async fn save_file(
    app: AppHandle,
    path: String,
    content: Option<String>,
) -> Result<CompileSummary, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let canon = ensure_within_workspace(&state, &path)?;
        let text = {
            let mut ws = state.workspace.write().unwrap();
            if let Some(c) = content {
                ws.buffers.insert(canon.clone(), c.clone());
                c
            } else if let Some(c) = ws.buffers.get(&canon) {
                c.clone()
            } else {
                return Err("没有可保存的缓冲区内容".into());
            }
        };
        fs::write(&canon, text.as_bytes())
            .map_err(|e| format!("保存失败 {}: {e}", canon.display()))?;
        let lmpk_repack = {
            let mut ws = state.workspace.write().unwrap();
            ws.dirty.remove(&canon);
            ws.buffers.remove(&canon);
            ws.last_internal_save.insert(canon, Instant::now());
            ws.active_lmpk
                .clone()
                .zip(ws.root_dir.clone())
                .map(|(pkg, root)| (pkg, root, ws.entry_file.clone()))
        };
        let summary = engine::recompile_and_emit(&app_clone, &state)?;
        if let Some((pkg_path, root, entry)) = lmpk_repack {
            let _ = lmpk::pack_directory_to_lmpk(&state, &root, entry.as_deref(), &pkg_path);
        }
        Ok(summary)
    })
    .await
    .map_err(|e| format!("保存任务失败: {e}"))?
}

#[tauri::command]
pub async fn create_workspace_file(
    app: AppHandle,
    rel_path: String,
    initial_content: Option<String>,
) -> Result<WorkspaceInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        if rel_path.contains("..") || rel_path.starts_with('/') || rel_path.starts_with('\\') {
            return Err("非法相对路径".into());
        }
        let target = {
            let ws = state.workspace.read().unwrap();
            let root = ws
                .root_dir
                .as_ref()
                .ok_or_else(|| "尚未打开工作区".to_string())?;
            root.join(&rel_path)
        };
        if target.exists() {
            return Err(format!("文件已存在: {rel_path}"));
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
        }
        let body = initial_content.unwrap_or_else(|| {
            if rel_path.ends_with(".lay") {
                "p = canvas(size=(160mm, 90mm))\np.add(text(\"Hello LayMesh\", font_size=12mm), offset=(20mm, 36mm))\n".into()
            } else {
                String::new()
            }
        });
        fs::write(&target, body.as_bytes()).map_err(|e| format!("创建文件失败: {e}"))?;
        let summary = {
            let eng = state.engine.read().unwrap();
            eng.doc.summary(eng.active_page)
        };
        Ok(snapshot_workspace_info(&state, summary))
    })
    .await
    .map_err(|e| format!("创建文件任务失败: {e}"))?
}

#[tauri::command]
pub async fn rename_workspace_file(
    app: AppHandle,
    old_path: String,
    new_name: String,
) -> Result<WorkspaceInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        if new_name.is_empty()
            || new_name.contains('/')
            || new_name.contains('\\')
            || new_name.contains("..")
        {
            return Err("无效的文件名".into());
        }
        let old = ensure_within_workspace(&state, &old_path)?;
        let new_path = old
            .parent()
            .ok_or_else(|| "无法解析父目录".to_string())?
            .join(&new_name);
        if new_path.exists() {
            return Err(format!("目标已存在: {new_name}"));
        }
        fs::rename(&old, &new_path).map_err(|e| format!("重命名失败: {e}"))?;
        {
            let mut ws = state.workspace.write().unwrap();
            if ws.entry_file.as_ref() == Some(&old) {
                ws.entry_file = Some(new_path.clone());
            }
            if let Some(buf) = ws.buffers.remove(&old) {
                ws.buffers.insert(new_path.clone(), buf);
            }
            if ws.dirty.remove(&old) {
                ws.dirty.insert(new_path);
            }
        }
        let summary = {
            let eng = state.engine.read().unwrap();
            eng.doc.summary(eng.active_page)
        };
        Ok(snapshot_workspace_info(&state, summary))
    })
    .await
    .map_err(|e| format!("重命名文件任务失败: {e}"))?
}

#[tauri::command]
pub async fn delete_workspace_file(
    app: AppHandle,
    path: String,
) -> Result<WorkspaceInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let target = ensure_within_workspace(&state, &path)?;
        if target.is_dir() {
            fs::remove_dir_all(&target).map_err(|e| format!("删除目录失败: {e}"))?;
        } else {
            fs::remove_file(&target).map_err(|e| format!("删除文件失败: {e}"))?;
        }
        {
            let mut ws = state.workspace.write().unwrap();
            ws.buffers.remove(&target);
            ws.dirty.remove(&target);
            if ws.entry_file.as_ref() == Some(&target) {
                ws.entry_file = ws.root_dir.as_deref().and_then(detect_entry_in_dir);
            }
        }
        let summary = {
            let eng = state.engine.read().unwrap();
            eng.doc.summary(eng.active_page)
        };
        Ok(snapshot_workspace_info(&state, summary))
    })
    .await
    .map_err(|e| format!("删除文件任务失败: {e}"))?
}
