//! Thin Tauri adapter delegating all incremental compilation, lowering,
//! page-caching, and cancellation to the shared `laymesh_render::workspace_compiler`.

use crate::state::{AppState, CompileSummary, CompiledDoc, HitBox};
use laymesh_render::workspace_compiler::CompileOutcome;
use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::{Arc, atomic::Ordering},
};
use tauri::{AppHandle, Emitter, Manager, State};

fn collect_overlay_files(state: &AppState) -> (Option<PathBuf>, BTreeMap<String, Arc<Vec<u8>>>) {
    let ws = state.workspace.read().unwrap();
    let entry = ws.entry_file.clone();
    let mut files = BTreeMap::new();
    for (path, text) in &ws.buffers {
        let bytes = Arc::new(text.as_bytes().to_vec());
        let abs_str = path.to_string_lossy().to_string();
        files.insert(abs_str.clone(), Arc::clone(&bytes));
        let slash = abs_str.replace('\\', "/");
        if slash != abs_str {
            files.insert(slash, Arc::clone(&bytes));
        }
        // On Windows, fs::canonicalize yields verbatim \\?\C:\... paths whereas
        // laymesh_core::model::resolve strips \\?\ and normalizes to forward slashes.
        let stripped = if let Some(unc) = abs_str.strip_prefix(r"\\?\UNC\") {
            Some(format!("//{unc}").replace('\\', "/"))
        } else {
            abs_str
                .strip_prefix(r"\\?\")
                .map(|s| s.replace('\\', "/"))
        };
        if let Some(clean) = stripped {
            files.insert(clean.clone(), Arc::clone(&bytes));
            let win_clean = clean.replace('/', "\\");
            if win_clean != clean {
                files.insert(win_clean, Arc::clone(&bytes));
            }
        }
    }
    (entry, files)
}

pub fn recompile_and_emit(app: &AppHandle, state: &AppState) -> Result<CompileSummary, String> {
    let (entry_opt, overlay_files) = collect_overlay_files(state);
    let Some(entry_path) = entry_opt else {
        let eng = state.engine.read().unwrap();
        let summary = eng.doc.summary(eng.active_page);
        let _ = app.emit("compile:updated", &summary);
        return Ok(summary);
    };

    let my_gen = state.compile_gen.fetch_add(1, Ordering::SeqCst) + 1;
    let outcome = state.compiler.compile_entry(
        &entry_path,
        overlay_files,
        state.compile_gen.clone(),
        my_gen,
    )?;

    let out = match outcome {
        CompileOutcome::Cancelled => {
            let eng = state.engine.read().unwrap();
            return Ok(eng.doc.summary(eng.active_page));
        }
        CompileOutcome::Ready(o) => o,
    };

    // Never overwrite newer compilation results if superseded right before commit.
    if state.compile_gen.load(Ordering::SeqCst) != my_gen {
        let eng = state.engine.read().unwrap();
        return Ok(eng.doc.summary(eng.active_page));
    }

    // Record resolved dependency paths for the native file watcher.
    {
        let mut ws = state.workspace.write().unwrap();
        ws.dependencies.clear();
        ws.dependencies.insert(entry_path.clone());
        for raw in &out.dependencies {
            let p = PathBuf::from(raw);
            if p.exists() {
                ws.dependencies.insert(fs::canonicalize(&p).unwrap_or(p));
            }
        }
    }

    let entry_str = entry_path.to_string_lossy().to_string();
    let summary = {
        let mut eng = state.engine.write().unwrap();
        let revision = eng.next_revision;
        eng.next_revision += 1;

        match out.error {
            None => {
                let all_warnings = out
                    .pages
                    .iter()
                    .flat_map(|p| p.warnings.iter().cloned())
                    .collect();
                let new_doc = Arc::new(CompiledDoc {
                    revision,
                    entry_path: Some(entry_str),
                    is_document: out.is_document,
                    doc_name: out.doc_name,
                    compile_ms: out.compile_ms,
                    pages: out.pages,
                    warnings: all_warnings,
                    error: None,
                });
                if !new_doc.pages.is_empty() && eng.active_page >= new_doc.pages.len() {
                    eng.active_page = new_doc.pages.len() - 1;
                }
                eng.doc = new_doc;
            }
            Some(diag) => {
                let prev = eng.doc.clone();
                eng.doc = Arc::new(CompiledDoc {
                    revision,
                    entry_path: Some(entry_str),
                    is_document: out.is_document,
                    doc_name: if prev.doc_name.is_empty() {
                        out.doc_name
                    } else {
                        prev.doc_name.clone()
                    },
                    compile_ms: out.compile_ms,
                    pages: prev.pages.clone(),
                    warnings: prev.warnings.clone(),
                    error: Some(diag),
                });
            }
        }
        eng.doc.summary(eng.active_page)
    };

    let _ = app.emit("compile:updated", &summary);
    Ok(summary)
}

#[tauri::command]
pub async fn compile_now(app: AppHandle) -> Result<CompileSummary, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        recompile_and_emit(&app_clone, &state)
    })
    .await
    .map_err(|e| format!("编译任务调度失败: {e}"))?
}

#[tauri::command]
pub fn set_active_page(
    app: AppHandle,
    state: State<'_, AppState>,
    page_index: usize,
) -> Result<CompileSummary, String> {
    let summary = {
        let mut eng = state.engine.write().unwrap();
        let len = eng.doc.pages.len();
        if len == 0 {
            return Err("当前没有已编译的页面".into());
        }
        eng.active_page = page_index.min(len - 1);
        eng.doc.summary(eng.active_page)
    };
    let _ = app.emit("doc:page-changed", summary.active_page);
    Ok(summary)
}

#[tauri::command]
pub fn hit_test(
    state: State<'_, AppState>,
    page_index: Option<usize>,
    x_mm: f64,
    y_mm: f64,
) -> Option<HitBox> {
    let eng = state.engine.read().unwrap();
    if eng.doc.pages.is_empty() {
        return None;
    }
    let idx = page_index
        .unwrap_or(eng.active_page)
        .min(eng.doc.pages.len() - 1);
    let page = &eng.doc.pages[idx];
    page.hit_boxes
        .iter()
        .rev()
        .find(|b| x_mm >= b.x && x_mm <= b.x + b.width && y_mm >= b.y && y_mm <= b.y + b.height)
        .cloned()
}

#[tauri::command]
pub fn get_page_resource(
    state: State<'_, AppState>,
    page_index: usize,
    resource_id: String,
) -> Result<tauri::ipc::Response, String> {
    let eng = state.engine.read().unwrap();
    let page = eng
        .doc
        .pages
        .get(page_index)
        .ok_or_else(|| format!("无效页码: {page_index}"))?;
    let res = page
        .list
        .resources
        .get(&resource_id)
        .ok_or_else(|| format!("找不到资源: {resource_id}"))?;
    Ok(tauri::ipc::Response::new(res.data.as_ref().clone()))
}
