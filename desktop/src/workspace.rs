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
    pub is_draft: bool,
    pub dirty_since_pack: bool,
    pub recovered_autosave: bool,
    pub last_autosave_unix: Option<u64>,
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
pub struct AutosaveResult {
    pub saved: bool,
    pub dirty_since_pack: bool,
    pub last_autosave_unix: Option<u64>,
    pub written_files: usize,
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
    let Ok(text) = fs::read_to_string(&path) else {
        return Vec::new();
    };
    let raw = serde_json::from_str::<Vec<String>>(&text).unwrap_or_default();
    let mut cleaned = Vec::new();
    let mut seen = std::collections::HashSet::<String>::new();
    for item in &raw {
        let p = Path::new(item);
        if !p.exists()
            || lmpk::is_internal_session_path(app, p)
            || lmpk::draft_dir_for_path(app, p).is_some()
        {
            continue;
        }
        let canon = dunce::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
        if seen.insert(lmpk::normalized_path_key(&canon)) {
            cleaned.push(canon.to_string_lossy().to_string());
            if cleaned.len() >= MAX_RECENT {
                break;
            }
        }
    }
    if cleaned != raw {
        save_recent(app, &cleaned);
    }
    cleaned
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
    if lmpk::is_internal_session_path(app, item) || lmpk::draft_dir_for_path(app, item).is_some() {
        return;
    }
    let canon = dunce::canonicalize(item).unwrap_or_else(|_| item.to_path_buf());
    let key = lmpk::normalized_path_key(&canon);
    let s = canon.to_string_lossy().to_string();
    ws.recent_paths
        .retain(|p| lmpk::normalized_path_key(Path::new(p)) != key);
    ws.recent_paths.insert(0, s);
    ws.recent_paths.truncate(MAX_RECENT);
    save_recent(app, &ws.recent_paths);
}

/// Write all in-memory editor buffers for the active workspace to disk and clear dirty flags.
pub fn flush_buffers_to_disk(state: &AppState) -> Result<usize, String> {
    let pending: Vec<(PathBuf, String)> = {
        let ws = state.workspace.read().unwrap();
        ws.buffers
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    };
    if pending.is_empty() {
        return Ok(0);
    }
    let count = pending.len();
    for (path, text) in &pending {
        fs::write(path, text.as_bytes())
            .map_err(|e| format!("写入失败 {}: {e}", path.display()))?;
    }
    let now = Instant::now();
    let mut ws = state.workspace.write().unwrap();
    for (path, _) in pending {
        ws.dirty.remove(&path);
        ws.buffers.remove(&path);
        ws.last_internal_save.insert(path, now);
    }
    Ok(count)
}

/// Flush pending Draft or `.lmpk` shadow-session edits on normal exit / workspace switch.
/// Local source folders are NEVER touched (VS Code semantics: user owns disk & git).
pub fn flush_managed_workspace_sync(_app: &AppHandle, state: &AppState) {
    let (active_draft, active_lmpk, root_dir, entry_file, dirty_since_pack, has_buffers) = {
        let ws = state.workspace.read().unwrap();
        (
            ws.active_draft.clone(),
            ws.active_lmpk.clone(),
            ws.root_dir.clone(),
            ws.entry_file.clone(),
            ws.dirty_since_pack,
            !ws.buffers.is_empty(),
        )
    };

    if let Some(draft_dir) = active_draft {
        if has_buffers {
            let _ = flush_buffers_to_disk(state);
        }
        lmpk::update_draft_metadata_from_state(state, &draft_dir, true);
        return;
    }

    if let (Some(pkg_path), Some(session_dir)) = (active_lmpk, root_dir) {
        let written = if has_buffers {
            flush_buffers_to_disk(state).unwrap_or(0)
        } else {
            0
        };
        if written > 0 || dirty_since_pack {
            if lmpk::pack_directory_to_lmpk(state, &session_dir, entry_file.as_deref(), &pkg_path)
                .is_ok()
            {
                let entry_rel = entry_file
                    .as_ref()
                    .and_then(|e| e.strip_prefix(&session_dir).ok())
                    .map(|p| p.to_string_lossy().replace('\\', "/"));
                lmpk::write_session_meta(
                    &session_dir,
                    &lmpk::LmpkSessionMeta {
                        source_lmpk: pkg_path.to_string_lossy().to_string(),
                        lmpk_mtime_unix: lmpk::file_mtime_unix(&pkg_path),
                        entry_rel,
                        dirty_since_pack: false,
                        last_autosave_unix: lmpk::now_unix(),
                    },
                );
                let mut ws = state.workspace.write().unwrap();
                ws.dirty_since_pack = false;
                ws.recovered_autosave = false;
            }
        }
    }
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
                if p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('.'))
                {
                    continue;
                }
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
    open_path_with_options(app, state, raw_path, false)
}

pub fn open_path_with_options(
    app: &AppHandle,
    state: &AppState,
    raw_path: &Path,
    force_fresh_lmpk: bool,
) -> Result<WorkspaceInfo, String> {
    // Commit pending Draft or `.lmpk` edits cleanly before switching workspaces.
    if !force_fresh_lmpk {
        flush_managed_workspace_sync(app, state);
    }

    let canon = dunce::canonicalize(raw_path)
        .map_err(|e| format!("无法打开路径 {}: {e}", raw_path.display()))?;

    let is_lmpk = canon.is_file()
        && canon
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("lmpk"));

    let mut active_draft: Option<PathBuf> = None;
    let mut dirty_since_pack = false;
    let mut recovered_autosave = false;
    let mut last_autosave_unix: Option<u64> = None;

    let (root_dir, entry_file, active_lmpk) = if is_lmpk {
        // Release any existing directory watcher before touching session_dir,
        // so Windows ReadDirectoryChangesW handles never block remove_dir_all.
        state.workspace.write().unwrap().watcher = None;
        let session_dir = lmpk::session_dir_for_lmpk(app, &canon);
        let lmpk_mtime = lmpk::file_mtime_unix(&canon);
        let can_recover = !force_fresh_lmpk
            && session_dir.is_dir()
            && lmpk::read_session_meta(&session_dir).is_some_and(|meta| {
                meta.dirty_since_pack
                    && meta.last_autosave_unix > 0
                    && lmpk_mtime <= meta.last_autosave_unix.saturating_add(2)
            });

        if can_recover {
            let meta = lmpk::read_session_meta(&session_dir).unwrap();
            let entry = meta
                .entry_rel
                .as_deref()
                .map(|rel| session_dir.join(rel))
                .filter(|p| p.is_file())
                .or_else(|| detect_entry_in_dir(&session_dir));
            dirty_since_pack = true;
            recovered_autosave = true;
            last_autosave_unix = Some(meta.last_autosave_unix);
            (session_dir, entry, Some(canon.clone()))
        } else {
            let (unpacked_root, entry_opt) = lmpk::extract_lmpk(&canon, &session_dir)?;
            let entry = entry_opt.or_else(|| detect_entry_in_dir(&unpacked_root));
            let entry_rel = entry
                .as_ref()
                .and_then(|e| e.strip_prefix(&unpacked_root).ok())
                .map(|p| p.to_string_lossy().replace('\\', "/"));
            lmpk::write_session_meta(
                &unpacked_root,
                &lmpk::LmpkSessionMeta {
                    source_lmpk: canon.to_string_lossy().to_string(),
                    lmpk_mtime_unix: lmpk_mtime,
                    entry_rel,
                    dirty_since_pack: false,
                    last_autosave_unix: 0,
                },
            );
            (unpacked_root, entry, Some(canon.clone()))
        }
    } else if let Some(draft_dir) = lmpk::draft_dir_for_path(app, &canon) {
        let entry = if canon.is_file()
            && matches!(canon.extension().and_then(|e| e.to_str()), Some("lay" | "laydoc"))
        {
            Some(canon.clone())
        } else {
            lmpk::read_draft_meta(&draft_dir)
                .map(|m| draft_dir.join(m.entry))
                .filter(|p| p.is_file())
                .or_else(|| detect_entry_in_dir(&draft_dir))
        };
        active_draft = Some(draft_dir.clone());
        last_autosave_unix = lmpk::read_draft_meta(&draft_dir).map(|m| m.updated_unix);
        (draft_dir, entry, None)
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
        ws.active_draft = active_draft;
        ws.dirty_since_pack = dirty_since_pack;
        ws.recovered_autosave = recovered_autosave;
        ws.last_autosave_unix = last_autosave_unix;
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
        is_draft: ws.active_draft.is_some(),
        dirty_since_pack: ws.dirty_since_pack,
        recovered_autosave: ws.recovered_autosave,
        last_autosave_unix: ws.last_autosave_unix,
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
pub async fn autosave_workspace(app: AppHandle) -> Result<AutosaveResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let (active_draft, active_lmpk, root_dir, entry_file) = {
            let ws = state.workspace.read().unwrap();
            (
                ws.active_draft.clone(),
                ws.active_lmpk.clone(),
                ws.root_dir.clone(),
                ws.entry_file.clone(),
            )
        };

        // Local source folders use VS Code semantics: never shadow-autosave to disk.
        if active_draft.is_none() && active_lmpk.is_none() {
            return Ok(AutosaveResult {
                saved: false,
                dirty_since_pack: false,
                last_autosave_unix: None,
                written_files: 0,
            });
        }

        let written = flush_buffers_to_disk(&state)?;
        if written == 0 {
            let ws = state.workspace.read().unwrap();
            return Ok(AutosaveResult {
                saved: false,
                dirty_since_pack: ws.dirty_since_pack,
                last_autosave_unix: ws.last_autosave_unix,
                written_files: 0,
            });
        }

        let now = lmpk::now_unix();
        if let Some(draft_dir) = active_draft {
            lmpk::update_draft_metadata_from_state(&state, &draft_dir, false);
            let mut ws = state.workspace.write().unwrap();
            ws.last_autosave_unix = Some(now);
            return Ok(AutosaveResult {
                saved: true,
                dirty_since_pack: false,
                last_autosave_unix: Some(now),
                written_files: written,
            });
        }

        if let (Some(pkg_path), Some(session_dir)) = (active_lmpk, root_dir) {
            let entry_rel = entry_file
                .as_ref()
                .and_then(|e| e.strip_prefix(&session_dir).ok())
                .map(|p| p.to_string_lossy().replace('\\', "/"));
            lmpk::write_session_meta(
                &session_dir,
                &lmpk::LmpkSessionMeta {
                    source_lmpk: pkg_path.to_string_lossy().to_string(),
                    lmpk_mtime_unix: lmpk::file_mtime_unix(&pkg_path),
                    entry_rel,
                    dirty_since_pack: true,
                    last_autosave_unix: now,
                },
            );
            let mut ws = state.workspace.write().unwrap();
            ws.dirty_since_pack = true;
            ws.last_autosave_unix = Some(now);
            return Ok(AutosaveResult {
                saved: true,
                dirty_since_pack: true,
                last_autosave_unix: Some(now),
                written_files: written,
            });
        }

        Ok(AutosaveResult {
            saved: false,
            dirty_since_pack: false,
            last_autosave_unix: None,
            written_files: 0,
        })
    })
    .await
    .map_err(|e| format!("自动保存任务失败: {e}"))?
}

#[tauri::command]
pub async fn flush_lmpk_now(app: AppHandle) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let (pkg_path, session_dir, entry_file) = {
            let ws = state.workspace.read().unwrap();
            let pkg = ws
                .active_lmpk
                .clone()
                .ok_or_else(|| "当前工作区不是 .lmpk 工程包".to_string())?;
            let root = ws
                .root_dir
                .clone()
                .ok_or_else(|| "缺少会话工作目录".to_string())?;
            (pkg, root, ws.entry_file.clone())
        };
        flush_buffers_to_disk(&state)?;
        let summary = engine::recompile_and_emit(&app_clone, &state)?;
        lmpk::pack_directory_to_lmpk(&state, &session_dir, entry_file.as_deref(), &pkg_path)?;
        let now = lmpk::now_unix();
        let entry_rel = entry_file
            .as_ref()
            .and_then(|e| e.strip_prefix(&session_dir).ok())
            .map(|p| p.to_string_lossy().replace('\\', "/"));
        lmpk::write_session_meta(
            &session_dir,
            &lmpk::LmpkSessionMeta {
                source_lmpk: pkg_path.to_string_lossy().to_string(),
                lmpk_mtime_unix: lmpk::file_mtime_unix(&pkg_path),
                entry_rel,
                dirty_since_pack: false,
                last_autosave_unix: now,
            },
        );
        {
            let mut ws = state.workspace.write().unwrap();
            ws.dirty_since_pack = false;
            ws.recovered_autosave = false;
            ws.last_autosave_unix = Some(now);
        }
        Ok(snapshot_workspace_info(&state, summary))
    })
    .await
    .map_err(|e| format!("回写 .lmpk 任务失败: {e}"))?
}

#[tauri::command]
pub async fn discard_lmpk_recovery(app: AppHandle) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let pkg_path = {
            let ws = state.workspace.read().unwrap();
            ws.active_lmpk
                .clone()
                .ok_or_else(|| "当前工作区不是 .lmpk 工程包".to_string())?
        };
        open_path_with_options(&app_clone, &state, &pkg_path, true)
    })
    .await
    .map_err(|e| format!("放弃恢复失败: {e}"))?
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
                fs::read_to_string(&canon).map_err(|_| "没有可保存的缓冲区内容".to_string())?
            }
        };
        fs::write(&canon, text.as_bytes())
            .map_err(|e| format!("保存失败 {}: {e}", canon.display()))?;
        let (lmpk_repack, draft_dir) = {
            let mut ws = state.workspace.write().unwrap();
            ws.dirty.remove(&canon);
            ws.buffers.remove(&canon);
            ws.last_internal_save.insert(canon, Instant::now());
            (
                ws.active_lmpk
                    .clone()
                    .zip(ws.root_dir.clone())
                    .map(|(pkg, root)| (pkg, root, ws.entry_file.clone())),
                ws.active_draft.clone(),
            )
        };
        let summary = engine::recompile_and_emit(&app_clone, &state)?;
        if let Some(d_dir) = draft_dir {
            lmpk::update_draft_metadata_from_state(&state, &d_dir, true);
        }
        if let Some((pkg_path, root, entry)) = lmpk_repack {
            // Flush any other dirty buffers before packing so `.lmpk` is 100% consistent.
            let _ = flush_buffers_to_disk(&state);
            lmpk::pack_directory_to_lmpk(&state, &root, entry.as_deref(), &pkg_path)?;
            let now = lmpk::now_unix();
            let entry_rel = entry
                .as_ref()
                .and_then(|e| e.strip_prefix(&root).ok())
                .map(|p| p.to_string_lossy().replace('\\', "/"));
            lmpk::write_session_meta(
                &root,
                &lmpk::LmpkSessionMeta {
                    source_lmpk: pkg_path.to_string_lossy().to_string(),
                    lmpk_mtime_unix: lmpk::file_mtime_unix(&pkg_path),
                    entry_rel,
                    dirty_since_pack: false,
                    last_autosave_unix: now,
                },
            );
            let mut ws = state.workspace.write().unwrap();
            ws.dirty_since_pack = false;
            ws.recovered_autosave = false;
            ws.last_autosave_unix = Some(now);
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
