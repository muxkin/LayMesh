use crate::state::{AppState, InkStroke, PresentationState};
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, State, WebviewUrl,
    WebviewWindowBuilder, WindowEvent, window::Color,
};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MonitorInfo {
    pub index: usize,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub scale_factor: f64,
    pub primary: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudienceOpenResult {
    pub opened: bool,
    pub method: String,
    pub monitor_name: Option<String>,
    pub monitor_pos: Option<(i32, i32)>,
    pub fullscreen_requested: bool,
    pub is_fullscreen: bool,
    pub state: PresentationState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationSyncPayload {
    pub page_index: usize,
    pub time_sec: f64,
    pub playing: bool,
    pub blackout: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresentationCommandInput {
    pub action: String,
    pub page_index: Option<usize>,
    pub time_sec: Option<f64>,
    pub laser: Option<[f64; 2]>,
    pub stroke: Option<InkStroke>,
    pub target_minutes: Option<u32>,
    pub monitor_index: Option<usize>,
    pub fullscreen: Option<bool>,
}

fn collect_monitors(app: &AppHandle) -> Result<Vec<MonitorInfo>, String> {
    let win = app
        .get_webview_window("main")
        .ok_or_else(|| "main window missing".to_string())?;
    let primary = win.primary_monitor().map_err(|e| e.to_string())?;
    let primary_key = primary
        .as_ref()
        .map(|m| (m.position().x, m.position().y, m.size().width, m.size().height));
    let monitors = win.available_monitors().map_err(|e| e.to_string())?;
    Ok(monitors
        .into_iter()
        .enumerate()
        .map(|(index, m)| {
            let pos = m.position();
            let sz = m.size();
            let key = (pos.x, pos.y, sz.width, sz.height);
            MonitorInfo {
                index,
                name: m
                    .name()
                    .cloned()
                    .unwrap_or_else(|| format!("Monitor {}", index + 1)),
                width: sz.width,
                height: sz.height,
                x: pos.x,
                y: pos.y,
                scale_factor: m.scale_factor(),
                primary: primary_key == Some(key),
            }
        })
        .collect())
}

#[tauri::command]
pub async fn get_monitors(app: AppHandle) -> Result<Vec<MonitorInfo>, String> {
    collect_monitors(&app)
}

#[tauri::command]
pub async fn identify_monitors(app: AppHandle) -> Result<usize, String> {
    let monitors = collect_monitors(&app)?;
    let count = monitors.len();
    for m in monitors {
        let label = format!("identify-{}", m.index);
        if let Some(old) = app.get_webview_window(&label) {
            let _ = old.close();
        }
        let url = format!(
            "identify.html?index={}&name={}&w={}&h={}",
            m.index + 1,
            m.name.replace('&', "").replace('#', ""),
            m.width,
            m.height
        );
        if let Ok(win) = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(url.into()))
            .title(format!("Screen {}", m.index + 1))
            .inner_size(280.0, 150.0)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .decorations(false)
            .visible(false)
            .background_color(Color(15, 20, 27, 255))
            .build()
        {
            let _ = win.set_position(PhysicalPosition::new(
                m.x + (m.width as i32 / 2) - 140,
                m.y + (m.height as i32 / 2) - 75,
            ));
            let _ = win.show();
            let handle = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(std::time::Duration::from_millis(2200));
                if let Some(w) = handle.get_webview_window(&label) {
                    let _ = w.close();
                }
            });
        }
    }
    Ok(count)
}

async fn settle_ms(ms: u64) {
    let _ = tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    })
    .await;
}

async fn fullscreen_window_on_monitor(win: &tauri::WebviewWindow, m: &tauri::Monitor) -> String {
    let pos = m.position();
    let sz = m.size();
    // If switching monitors while already fullscreen, detach cleanly first so
    // GTK3 / Windows re-apply fullscreen bounds on the new monitor.
    if win.is_fullscreen().unwrap_or(false) {
        let _ = win.set_fullscreen(false);
        settle_ms(50).await;
    }
    // Move to target monitor while hidden/windowed and let cross-monitor
    // WM_DPICHANGED settle BEFORE entering fullscreen.
    let _ = win.set_position(PhysicalPosition::new(pos.x, pos.y));
    settle_ms(30).await;
    let _ = win.show();
    let _ = win.set_focus();
    settle_ms(30).await;

    // Use monitor center (not top-left edge) so find_monitor_for_position
    // never misses due to 1px DPI rounding across Windows / Linux / macOS.
    let center = PhysicalPosition::new(
        pos.x as f64 + (sz.width as f64) * 0.5,
        pos.y as f64 + (sz.height as f64) * 0.5,
    );
    let _ = win.set_fullscreen_on_monitor(center);
    settle_ms(100).await;

    if win.is_fullscreen().unwrap_or(false) {
        "set_fullscreen_on_monitor".to_string()
    } else {
        // set_fullscreen_on_monitor is fire-and-forget and silently no-ops
        // if monitor lookup misses; verify actual state and fall back.
        let _ = win.set_position(PhysicalPosition::new(pos.x, pos.y));
        let _ = win.set_size(PhysicalSize::new(sz.width, sz.height));
        let _ = win.set_fullscreen(true);
        settle_ms(80).await;
        "set_fullscreen_fallback".to_string()
    }
}

fn monitor_key(m: &tauri::Monitor) -> (i32, i32, u32, u32) {
    let pos = m.position();
    let sz = m.size();
    (pos.x, pos.y, sz.width, sz.height)
}

async fn position_presenter_window(
    app: &AppHandle,
    audience_monitor_index: usize,
    preferred_presenter_index: Option<usize>,
    fullscreen: bool,
) {
    if !fullscreen {
        return;
    }
    let Some(main_win) = app.get_webview_window("main") else {
        return;
    };
    let monitors = main_win.available_monitors().unwrap_or_default();
    if monitors.len() <= 1 {
        let _ = main_win.set_fullscreen(true);
        return;
    }

    let aud_idx = audience_monitor_index.min(monitors.len() - 1);
    let target_idx = if let Some(pref) = preferred_presenter_index {
        let idx = pref.min(monitors.len() - 1);
        if idx != aud_idx {
            idx
        } else {
            (aud_idx + 1) % monitors.len()
        }
    } else {
        // Prefer keeping the presenter console on its current monitor unless
        // that monitor is the one chosen for the audience screen.
        let current_idx = main_win.current_monitor().ok().flatten().and_then(|cur| {
            let key = monitor_key(&cur);
            monitors.iter().position(|m| monitor_key(m) == key)
        });
        match current_idx {
            Some(idx) if idx != aud_idx => idx,
            _ => (aud_idx + 1) % monitors.len(),
        }
    };

    if let Some(m) = monitors.get(target_idx) {
        let _ = fullscreen_window_on_monitor(&main_win, m).await;
    } else {
        let _ = main_win.set_fullscreen(true);
    }
}

async fn position_audience_window(
    app: &AppHandle,
    audience: &tauri::WebviewWindow,
    monitor_index: usize,
    fullscreen: bool,
) -> Result<(Option<String>, Option<(i32, i32)>, String), String> {
    let main_win = app
        .get_webview_window("main")
        .ok_or_else(|| "main window missing".to_string())?;
    let monitors = main_win.available_monitors().map_err(|e| e.to_string())?;
    let target = monitors.get(monitor_index).or_else(|| monitors.first());
    let res = if let Some(m) = target {
        let pos = m.position();
        let sz = m.size();
        let name = m
            .name()
            .cloned()
            .unwrap_or_else(|| format!("Monitor {}", monitor_index + 1));
        if fullscreen {
            let method = fullscreen_window_on_monitor(audience, m).await;
            (Some(name), Some((pos.x, pos.y)), method)
        } else {
            let _ = audience.set_fullscreen(false);
            let _ = audience.set_position(PhysicalPosition::new(pos.x, pos.y));
            let _ = audience.set_size(PhysicalSize::new(sz.width.min(1600), sz.height.min(900)));
            let _ = audience.show();
            (Some(name), Some((pos.x, pos.y)), "windowed".to_string())
        }
    } else {
        let _ = audience.show();
        let _ = audience.set_focus();
        settle_ms(30).await;
        let _ = audience.set_fullscreen(fullscreen);
        settle_ms(80).await;
        (None, None, "set_fullscreen_fallback".to_string())
    };
    Ok(res)
}

#[tauri::command]
pub fn get_presentation_state(state: State<'_, AppState>) -> PresentationState {
    state.presentation.lock().unwrap().clone()
}

fn restore_presenter_fullscreen(app: &AppHandle, was_fullscreen: bool) {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.set_fullscreen(was_fullscreen);
        let _ = main_win.set_focus();
    }
}

fn close_audience_inner(app: &AppHandle) -> PresentationState {
    if let Some(win) = app.get_webview_window("audience") {
        let _ = win.close();
    }
    let state = app.state::<AppState>();
    state.renders.remove("audience");
    let (snap, was_fs) = {
        let mut p = state.presentation.lock().unwrap();
        let was_fs = p.presenter_was_fullscreen;
        p.active = false;
        p.playing = false;
        p.blackout = None;
        p.laser = None;
        p.presenter_was_fullscreen = false;
        p.sequence += 1;
        (p.clone(), was_fs)
    };
    restore_presenter_fullscreen(app, was_fs);
    let _ = app.emit("presentation:state", &snap);
    snap
}

/// Async command is REQUIRED on Windows: calling `WebviewWindowBuilder::build()`
/// inside a synchronous Tauri command deadlocks the Win32 / WebView2 COM STA thread.
#[tauri::command]
pub async fn open_audience(
    app: AppHandle,
    monitor_index: usize,
    fullscreen: bool,
    start_page: Option<usize>,
) -> Result<AudienceOpenResult, String> {
    let (page_count, active_page) = {
        let state = app.state::<AppState>();
        let eng = state.engine.read().unwrap();
        (eng.doc.pages.len(), eng.active_page)
    };
    let audience = if let Some(existing) = app.get_webview_window("audience") {
        existing
    } else {
        let win = WebviewWindowBuilder::new(&app, "audience", WebviewUrl::App("audience.html".into()))
            .title("LayMesh Audience")
            .resizable(true)
            .visible(false)
            .background_color(Color(0, 0, 0, 255))
            .build()
            .map_err(|e| e.to_string())?;
        let handle = app.clone();
        win.on_window_event(move |event| {
            if let WindowEvent::Destroyed = event {
                let st = handle.state::<AppState>();
                st.renders.remove("audience");
                let (snap, was_fs) = {
                    let mut p = st.presentation.lock().unwrap();
                    if !p.active {
                        return;
                    }
                    let was_fs = p.presenter_was_fullscreen;
                    p.active = false;
                    p.playing = false;
                    p.blackout = None;
                    p.laser = None;
                    p.presenter_was_fullscreen = false;
                    p.sequence += 1;
                    (p.clone(), was_fs)
                };
                restore_presenter_fullscreen(&handle, was_fs);
                let _ = handle.emit("presentation:state", &snap);
            }
        });
        win
    };

    // Record whether the main Studio window was already fullscreen before presentation
    // so we restore it accurately when presentation ends.
    let presenter_was_fs = {
        let state = app.state::<AppState>();
        let p = state.presentation.lock().unwrap();
        if p.active {
            p.presenter_was_fullscreen
        } else {
            app.get_webview_window("main")
                .and_then(|w| w.is_fullscreen().ok())
                .unwrap_or(false)
        }
    };

    let (monitor_name, monitor_pos, method) =
        position_audience_window(&app, &audience, monitor_index, fullscreen).await?;
    let is_fullscreen = audience.is_fullscreen().unwrap_or(false);

    // Put the Presenter Console (main window) into fullscreen too when presenting fullscreen,
    // placing it on a separate monitor on multi-monitor setups and restoring it on exit.
    if fullscreen {
        position_presenter_window(&app, monitor_index, None, true).await;
    }

    // On multi-monitor, keep presenter console focused; on single-monitor, focus audience so keys work immediately.
    if let Some(main_win) = app.get_webview_window("main") {
        let count = main_win.available_monitors().map(|v| v.len()).unwrap_or(1);
        if count > 1 {
            settle_ms(60).await;
            let _ = main_win.set_focus();
        } else {
            let _ = audience.set_focus();
        }
    } else {
        let _ = audience.set_focus();
    }

    let snap = {
        let state = app.state::<AppState>();
        let mut p = state.presentation.lock().unwrap();
        let target_page = start_page
            .unwrap_or(active_page)
            .min(page_count.saturating_sub(1));
        p.active = true;
        p.page_index = target_page;
        p.page_count = page_count;
        p.direction = 1;
        p.time_sec = 0.0;
        p.playing = false;
        p.blackout = None;
        p.timer_paused = false;
        p.laser = None;
        p.ink_strokes.clear();
        p.monitor_index = monitor_index;
        p.fullscreen = fullscreen;
        p.presenter_was_fullscreen = presenter_was_fs;
        p.sequence += 1;
        p.clone()
    };

    let _ = app.emit("presentation:state", &snap);
    Ok(AudienceOpenResult {
        opened: true,
        method,
        monitor_name,
        monitor_pos,
        fullscreen_requested: fullscreen,
        is_fullscreen,
        state: snap,
    })
}

#[tauri::command]
pub async fn close_audience(app: AppHandle) -> Result<PresentationState, String> {
    Ok(close_audience_inner(&app))
}

#[tauri::command]
pub async fn presentation_command(
    app: AppHandle,
    cmd: PresentationCommandInput,
) -> Result<PresentationState, String> {
    let state = app.state::<AppState>();
    let page_count = {
        let eng = state.engine.read().unwrap();
        eng.doc.pages.len()
    };

    if cmd.action == "end" {
        return Ok(close_audience_inner(&app));
    }
    if cmd.action == "switch-monitor" || cmd.action == "swap-screens" {
        if let Some(aud) = app.get_webview_window("audience") {
            let monitors = collect_monitors(&app).unwrap_or_default();
            let cur_idx = state.presentation.lock().unwrap().monitor_index;
            let m_idx = if cmd.action == "swap-screens" && monitors.len() > 1 {
                (cur_idx + 1) % monitors.len()
            } else {
                cmd.monitor_index.unwrap_or(0)
            };
            let fs = cmd.fullscreen.unwrap_or(true);
            let _ = position_audience_window(&app, &aud, m_idx, fs).await?;
            if fs && monitors.len() > 1 {
                let preferred_presenter = if cmd.action == "swap-screens" {
                    Some(cur_idx)
                } else {
                    None
                };
                position_presenter_window(&app, m_idx, preferred_presenter, true).await;
            }
            let mut p = state.presentation.lock().unwrap();
            p.monitor_index = m_idx;
            p.fullscreen = fs;
            p.sequence += 1;
            let snap = p.clone();
            let _ = app.emit("presentation:state", &snap);
            return Ok(snap);
        }
    }

    let snap = {
        let mut p = state.presentation.lock().unwrap();
        p.page_count = page_count;
        match cmd.action.as_str() {
            "next" => {
                if page_count > 0 && p.page_index + 1 < page_count {
                    p.page_index += 1;
                    p.direction = 1;
                    p.time_sec = 0.0;
                    p.blackout = None;
                }
            }
            "prev" | "previous" => {
                if p.page_index > 0 {
                    p.page_index -= 1;
                    p.direction = -1;
                    p.time_sec = 0.0;
                    p.blackout = None;
                }
            }
            "go" => {
                if let Some(idx) = cmd.page_index {
                    if page_count > 0 {
                        let clamped = idx.min(page_count - 1);
                        p.direction = if clamped < p.page_index { -1 } else { 1 };
                        p.page_index = clamped;
                        p.time_sec = 0.0;
                        p.blackout = None;
                    }
                }
            }
            "play" => {
                p.playing = true;
            }
            "pause" => {
                p.playing = false;
            }
            "toggle-play" => {
                p.playing = !p.playing;
            }
            "replay" => {
                p.time_sec = 0.0;
                p.playing = true;
            }
            "seek" => {
                if let Some(t) = cmd.time_sec {
                    p.time_sec = t.max(0.0);
                }
            }
            "black" => {
                p.blackout = if p.blackout.as_deref() == Some("black") {
                    None
                } else {
                    Some("black".into())
                };
            }
            "white" => {
                p.blackout = if p.blackout.as_deref() == Some("white") {
                    None
                } else {
                    Some("white".into())
                };
            }
            "timer-toggle" => {
                p.timer_paused = !p.timer_paused;
            }
            "laser" => {
                p.laser = cmd.laser;
            }
            "laser-off" => {
                p.laser = None;
            }
            "ink-add" => {
                if let Some(stroke) = cmd.stroke {
                    p.ink_strokes.push(stroke);
                }
            }
            "ink-clear" => {
                let cur = p.page_index;
                p.ink_strokes.retain(|s| s.page_index != cur);
            }
            "set-target-minutes" => {
                if let Some(mins) = cmd.target_minutes {
                    p.target_minutes = mins.clamp(1, 240);
                }
            }
            _ => {}
        }
        p.sequence += 1;
        p.clone()
    };

    // Keep EngineState.active_page aligned
    {
        let mut eng = state.engine.write().unwrap();
        if !eng.doc.pages.is_empty() {
            eng.active_page = snap.page_index.min(eng.doc.pages.len() - 1);
        }
    }

    let _ = app.emit("presentation:state", &snap);
    Ok(snap)
}

#[tauri::command]
pub fn sync_presentation(
    app: AppHandle,
    payload: PresentationSyncPayload,
) -> Result<(), String> {
    app.emit("presentation:sync", payload)
        .map_err(|e| e.to_string())
}
