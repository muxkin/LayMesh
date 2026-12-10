#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod export;
mod language;
mod lmpk;
mod media_probe;
mod presentation;
mod protocol;
mod renderer;
mod state;
mod templates;
mod workspace;

use state::{AppConfig, AppState};
use std::path::PathBuf;
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};

#[tauri::command]
fn log_js(level: String, msg: String) {
    eprintln!("[js:{level}] {msg}");
}

#[tauri::command]
fn report_m1_verify(
    app: AppHandle,
    state: State<'_, AppState>,
    report: serde_json::Value,
) -> Result<(), String> {
    let pretty = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    println!("=== LAYMESH_DESKTOP_M1_VERIFY_START ===");
    println!("{pretty}");
    println!("=== LAYMESH_DESKTOP_M1_VERIFY_END ===");
    let out_name = if state.config.verify_m4 {
        "desktop/m4-report.json"
    } else if state.config.verify_m3 {
        "desktop/m3-report.json"
    } else if state.config.verify_m2 {
        "desktop/m2-report.json"
    } else {
        "desktop/m1-report.json"
    };
    let out_path = state.config.repo_root.join(out_name);
    let _ = std::fs::write(out_path, format!("{pretty}\n"));
    if state.config.verify_m1
        || state.config.verify_m2
        || state.config.verify_m3
        || state.config.verify_m4
    {
        app.exit(0);
    }
    Ok(())
}

fn parse_args(repo_root: &PathBuf) -> (bool, bool, bool, bool, Option<PathBuf>) {
    let mut verify_m1 = false;
    let mut verify_m2 = false;
    let mut verify_m3 = false;
    let mut verify_m4 = false;
    let mut initial_path: Option<PathBuf> = None;
    for arg in std::env::args().skip(1) {
        if arg == "--verify-m1" {
            verify_m1 = true;
        } else if arg == "--verify-m2" {
            verify_m2 = true;
        } else if arg == "--verify-m3" {
            verify_m3 = true;
        } else if arg == "--verify-m4" {
            verify_m4 = true;
        } else if !arg.starts_with('-') && initial_path.is_none() {
            let p = PathBuf::from(&arg);
            initial_path = Some(if p.is_absolute() {
                p
            } else {
                std::env::current_dir()
                    .unwrap_or_else(|_| repo_root.clone())
                    .join(p)
            });
        }
    }
    if initial_path.is_none() {
        if let Ok(env_path) = std::env::var("LAYMESH_DESKTOP_OPEN") {
            let p = PathBuf::from(env_path);
            initial_path = Some(if p.is_absolute() { p } else { repo_root.join(p) });
        }
    }
    if verify_m3 && initial_path.is_none() {
        initial_path = Some(repo_root.join("examples/animation/transitions/demo.laydoc"));
    } else if (verify_m1 || verify_m2 || verify_m4) && initial_path.is_none() {
        initial_path = Some(repo_root.join("examples/animation/complex-dashboard.lay"));
    }
    (verify_m1, verify_m2, verify_m3, verify_m4, initial_path)
}

fn main() {
    // Pre-warm system font database on a background thread immediately so the
    // ~500ms fontconfig scan overlaps with WebView startup instead of stalling first compile.
    std::thread::spawn(|| {
        let _ = laymesh_core::text::FontSystem::new(true);
    });

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().unwrap().to_path_buf();
    let (verify_m1, verify_m2, verify_m3, verify_m4, initial_path) = parse_args(&repo_root);

    let app_state = AppState::new(AppConfig {
        repo_root: repo_root.clone(),
        verify_m1,
        verify_m2,
        verify_m3,
        verify_m4,
    });

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(app_state)
        .register_uri_scheme_protocol("laymesh", |ctx, req| protocol::serve(ctx.app_handle(), req))
        .setup(move |app| {
            let handle = app.handle();
            let state = handle.state::<AppState>();
            let recent = workspace::load_recent(handle);
            {
                let mut ws = state.workspace.write().unwrap();
                ws.recent_paths = recent.clone();
            }

            let target = initial_path
                .clone()
                .or_else(|| recent.first().map(PathBuf::from))
                .or_else(|| {
                    let demo = repo_root.join("examples/animation/complex-dashboard.lay");
                    demo.is_file().then_some(demo)
                });
            if let Some(path) = target {
                if let Err(err) = workspace::open_path_internal(handle, &state, &path) {
                    eprintln!("[laymesh-desktop] initial open warning: {err}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            log_js,
            report_m1_verify,
            workspace::get_workspace_info,
            workspace::pick_open_file,
            workspace::pick_open_folder,
            workspace::open_workspace,
            workspace::set_entry_file,
            workspace::read_workspace_file,
            workspace::update_buffer,
            workspace::autosave_workspace,
            workspace::flush_lmpk_now,
            workspace::discard_lmpk_recovery,
            workspace::save_file,
            workspace::create_workspace_file,
            workspace::rename_workspace_file,
            workspace::delete_workspace_file,
            engine::compile_now,
            engine::set_active_page,
            engine::hit_test,
            engine::get_page_resource,
            export::probe_ffmpeg,
            export::pick_export_path,
            export::start_export,
            export::cancel_export,
            export::reveal_in_file_manager,
            language::lang_query,
            language::lang_color_presentations,
            language::lang_format,
            language::list_system_fonts,
            language::list_style_libraries,
            language::list_transitions,
            lmpk::pick_lmpk_save_path,
            lmpk::pack_to_lmpk,
            lmpk::unpack_lmpk_to_folder,
            lmpk::promote_draft_to_lmpk,
            lmpk::delete_draft,
            lmpk::list_recent_cards,
            templates::list_templates,
            templates::open_template_draft,
            templates::create_from_template,
            media_probe::probe_media_capabilities,
            renderer::render_frame_packed,
            renderer::render_page_thumbnail,
            presentation::get_monitors,
            presentation::identify_monitors,
            presentation::get_presentation_state,
            presentation::open_audience,
            presentation::close_audience,
            presentation::presentation_command,
            presentation::sync_presentation,
        ])
        .build(tauri::generate_context!())
        .expect("error while building LayMesh Desktop");

    app.run(|app_handle, event| match event {
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed,
            ..
        } if label == "main" => {
            workspace::flush_managed_workspace_sync(app_handle, &app_handle.state::<AppState>());
            if let Some(aud) = app_handle.get_webview_window("audience") {
                let _ = aud.close();
            }
        }
        #[cfg(any(target_os = "macos", target_os = "ios"))]
        RunEvent::Opened { urls } => {
            use tauri::Emitter;
            if let Some(path) = urls.into_iter().find_map(|u| u.to_file_path().ok()) {
                let handle = app_handle.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let state = handle.state::<AppState>();
                    if let Ok(info) = workspace::open_path_internal(&handle, &state, &path) {
                        let _ = handle.emit("workspace:opened", &info);
                    }
                });
            }
        }
        _ => {}
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_probe_returns_platform_info() {
        let caps = media_probe::probe();
        assert!(!caps.platform.is_empty());
        if !caps.video_supported {
            assert!(caps.install_hint.is_some());
            assert!(!caps.missing_plugins.is_empty());
        }
    }

    #[test]
    fn lang_format_normalizes_lay_source() {
        let raw = "p=canvas(size=(100mm,60mm))\n";
        let formatted = language::lang_format_sync("test.lay", raw).unwrap();
        assert!(formatted.contains("canvas("));
        assert_ne!(formatted, raw);
    }

    #[test]
    fn system_fonts_scan_succeeds() {
        let fonts = language::scan_system_fonts();
        // On desktop CI/dev hosts fontdb should succeed without panicking
        assert!(fonts.len() < 100_000);
    }

    #[test]
    fn lmpk_roundtrip_pack_and_extract() {
        let root = std::env::temp_dir().join(format!("laymesh-lmpk-test-{}", std::process::id()));
        let src_dir = root.join("src");
        let out_dir = root.join("unpacked");
        let pkg_path = root.join("demo.lmpk");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&src_dir).unwrap();
        let entry = src_dir.join("main.lay");
        std::fs::write(&entry, "p = canvas(size=(160mm, 90mm))\n").unwrap();

        let state = AppState::new(AppConfig {
            repo_root: root.clone(),
            verify_m1: false,
            verify_m2: false,
            verify_m3: false,
            verify_m4: false,
        });
        let manifest = lmpk::pack_directory_to_lmpk(&state, &src_dir, Some(&entry), &pkg_path).unwrap();
        assert_eq!(manifest.schema_version, lmpk::LMPK_SCHEMA_VERSION);
        assert_eq!(manifest.entry, "main.lay");

        let (dir, unpacked_entry) = lmpk::extract_lmpk(&pkg_path, &out_dir).unwrap();
        assert_eq!(dir, out_dir);
        assert_eq!(unpacked_entry, Some(out_dir.join("main.lay")));
        let text = std::fs::read_to_string(out_dir.join("main.lay")).unwrap();
        assert!(text.contains("canvas(size=(160mm, 90mm))"));

        let card = lmpk::read_lmpk_card(&pkg_path).unwrap();
        assert!(card.kind.contains(".lmpk"));
        assert!(!card.is_draft);

        // Verify shadow session metadata & draft card roundtrip without polluting archive
        let sess_meta = lmpk::LmpkSessionMeta {
            source_lmpk: pkg_path.to_string_lossy().to_string(),
            lmpk_mtime_unix: lmpk::file_mtime_unix(&pkg_path),
            entry_rel: Some("main.lay".into()),
            dirty_since_pack: true,
            last_autosave_unix: lmpk::now_unix(),
        };
        lmpk::write_session_meta(&out_dir, &sess_meta);
        let read_back = lmpk::read_session_meta(&out_dir).unwrap();
        assert!(read_back.dirty_since_pack);
        assert_eq!(read_back.entry_rel.as_deref(), Some("main.lay"));

        let draft_dir = root.join("draft-demo");
        std::fs::create_dir_all(&draft_dir).unwrap();
        lmpk::write_draft_meta(
            &draft_dir,
            &lmpk::DraftMeta {
                id: "draft-demo".into(),
                template_id: "blank-canvas".into(),
                title: "草稿测试".into(),
                entry: "main.lay".into(),
                page_count: 1,
                width_mm: 160.0,
                height_mm: 90.0,
                created_unix: 100,
                updated_unix: 200,
            },
        );
        let draft_card = lmpk::read_draft_card(&draft_dir).unwrap();
        assert!(draft_card.is_draft);
        assert_eq!(draft_card.name, "草稿测试");
        assert!(lmpk::is_within_dir(&draft_dir.join("main.lay"), &root));

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn incremental_and_multipage_compiler_benchmark() {
        use laymesh_render::workspace_compiler::{CompileOutcome, WorkspaceCompiler};
        use std::{
            collections::BTreeMap,
            sync::{Arc, atomic::AtomicU64},
        };

        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir.parent().unwrap();
        let compiler = WorkspaceCompiler::new();
        let latest_gen = Arc::new(AtomicU64::new(1));

        // 1. Heavy single-page dashboard (12 charts + 24 LaTeX equations)
        let dash = repo_root.join("examples/animation/complex-dashboard.lay");
        if dash.is_file() {
            let dash_canon = dunce::canonicalize(&dash).unwrap_or(dash.clone());
            let raw = std::fs::read_to_string(&dash_canon).unwrap();
            let CompileOutcome::Ready(cold) = compiler
                .compile_entry(&dash_canon, BTreeMap::new(), latest_gen.clone(), 1)
                .unwrap()
            else {
                panic!("cold dash cancelled");
            };
            assert!(cold.error.is_none());

            // Simulate user tweaking background color on line 2
            let edited = raw.replace("#f4f6fa", "#f8fafc");
            let mut overlay = BTreeMap::new();
            overlay.insert(
                dash_canon.to_string_lossy().to_string(),
                Arc::new(edited.into_bytes()),
            );
            latest_gen.store(2, std::sync::atomic::Ordering::SeqCst);
            let CompileOutcome::Ready(warm) = compiler
                .compile_entry(&dash_canon, overlay.clone(), latest_gen.clone(), 2)
                .unwrap()
            else {
                panic!("warm dash cancelled");
            };
            assert!(warm.error.is_none());

            // Unchanged re-check -> O(1) cache hit
            latest_gen.store(3, std::sync::atomic::Ordering::SeqCst);
            let CompileOutcome::Ready(hit) = compiler
                .compile_entry(&dash_canon, overlay, latest_gen.clone(), 3)
                .unwrap()
            else {
                panic!("hit dash cancelled");
            };
            assert_eq!(hit.cache_hits, 1);
            println!(
                "[bench] complex-dashboard.lay ({} workers): cold={:.1}ms, incremental_edit={:.1}ms ({:.1}x), unchanged_hit={:.2}ms",
                compiler.worker_count(),
                cold.compile_ms,
                warm.compile_ms,
                cold.compile_ms / warm.compile_ms.max(0.1),
                hit.compile_ms,
            );
        }

        // 2. Multi-page `.laydoc` (4 pages -> parallel cold + 1-page edit)
        let deck = repo_root.join("examples/animation/transitions/demo.laydoc");
        if deck.is_file() {
            let deck_canon = dunce::canonicalize(&deck).unwrap_or(deck.clone());
            latest_gen.store(4, std::sync::atomic::Ordering::SeqCst);
            let CompileOutcome::Ready(cold) = compiler
                .compile_entry(&deck_canon, BTreeMap::new(), latest_gen.clone(), 4)
                .unwrap()
            else {
                panic!("cold deck cancelled");
            };
            assert!(cold.error.is_none());
            assert_eq!(cold.pages.len(), 4);

            let p2_path = dunce::canonicalize(
                repo_root.join("examples/animation/transitions/pages/cube.lay"),
            )
            .unwrap();
            let p2_raw = std::fs::read_to_string(&p2_path).unwrap();
            let mut overlay = BTreeMap::new();
            overlay.insert(
                p2_path.to_string_lossy().to_string(),
                Arc::new(format!("{p2_raw}\n# edit\n").into_bytes()),
            );
            latest_gen.store(5, std::sync::atomic::Ordering::SeqCst);
            let CompileOutcome::Ready(warm) = compiler
                .compile_entry(&deck_canon, overlay, latest_gen.clone(), 5)
                .unwrap()
            else {
                panic!("warm deck cancelled");
            };
            assert!(warm.error.is_none());
            assert_eq!(warm.cache_hits, 3);
            assert_eq!(warm.pages[0].content_id, cold.pages[0].content_id);
            assert_eq!(warm.pages[1].content_id, cold.pages[1].content_id);
            assert_ne!(warm.pages[2].content_id, cold.pages[2].content_id);
            assert_eq!(warm.pages[3].content_id, cold.pages[3].content_id);
            println!(
                "[bench] transitions/demo.laydoc (4 pages, {} workers): cold_parallel={:.1}ms, edit_1_page={:.1}ms (cache_hits={}/4)",
                compiler.worker_count(),
                cold.compile_ms,
                warm.compile_ms,
                warm.cache_hits,
            );
        }
    }
}
