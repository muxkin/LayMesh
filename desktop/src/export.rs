use crate::state::AppState;
use kurbo::Rect;
use laymesh_render::{ExportOptions, PdfDocument, pptx::PptxDocument, raster::PreparedRaster};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegInfo {
    pub available: bool,
    pub version: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub format: String,
    pub output_path: String,
    /// "active" | "all"
    pub scope: Option<String>,
    pub page_index: Option<usize>,
    pub dpi: Option<f64>,
    pub quality: Option<f32>,
    pub compression: Option<String>,
    /// Video options (mp4 / gif)
    pub width: Option<u32>,
    pub fps: Option<u32>,
    pub duration_sec: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportProgressEvent {
    pub job_id: u64,
    pub format: String,
    pub current: usize,
    pub total: usize,
    pub percent: u8,
    pub message: String,
    pub done: bool,
    pub cancelled: bool,
    pub error: Option<String>,
    pub outputs: Vec<String>,
}

fn hide_windows_console(cmd: &mut Command) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = cmd;
}

#[tauri::command]
pub async fn probe_ffmpeg() -> FfmpegInfo {
    tauri::async_runtime::spawn_blocking(|| {
        let mut cmd = Command::new("ffmpeg");
        hide_windows_console(&mut cmd);
        match cmd
            .arg("-version")
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
        {
            Ok(out) if out.status.success() => {
                let line = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .next()
                    .map(str::to_string);
                FfmpegInfo {
                    available: true,
                    version: line,
                }
            }
            _ => FfmpegInfo {
                available: false,
                version: None,
            },
        }
    })
    .await
    .unwrap_or(FfmpegInfo {
        available: false,
        version: None,
    })
}

#[tauri::command]
pub async fn pick_export_path(format: String, default_name: Option<String>) -> Option<String> {
    let ext = format.to_ascii_lowercase();
    let label = match ext.as_str() {
        "pdf" => "PDF Document",
        "pptx" => "PowerPoint Presentation",
        "svg" => "Scalable Vector Graphics",
        "png" => "PNG Image",
        "jpg" | "jpeg" => "JPEG Image",
        "webp" => "WebP Image",
        "tif" | "tiff" => "TIFF Image",
        "mp4" => "MP4 Video",
        "gif" => "Animated GIF",
        _ => "Output File",
    };
    let name = default_name.unwrap_or_else(|| format!("laymesh-export.{ext}"));
    rfd::AsyncFileDialog::new()
        .set_file_name(&name)
        .add_filter(label, &[ext.as_str()])
        .save_file()
        .await
        .map(|h| h.path().to_string_lossy().to_string())
}

#[tauri::command]
pub fn reveal_in_file_manager(path: String) -> Result<(), String> {
    let p = Path::new(&path);
    #[cfg(target_os = "linux")]
    {
        let dir = if p.is_dir() {
            p
        } else {
            p.parent().unwrap_or(Path::new("."))
        };
        Command::new("xdg-open")
            .arg(dir)
            .spawn()
            .map_err(|e| format!("无法打开文件管理器: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg("-R")
            .arg(p)
            .spawn()
            .map_err(|e| format!("无法在 Finder 中显示: {e}"))?;
    }
    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(format!("/select,{}", p.display()))
            .spawn()
            .map_err(|e| format!("无法在资源管理器中显示: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn cancel_export(state: State<'_, AppState>, job_id: u64) -> bool {
    let cancels = state.export_cancels.lock().unwrap();
    if let Some(flag) = cancels.get(&job_id) {
        flag.store(true, Ordering::SeqCst);
        true
    } else {
        false
    }
}

fn write_atomic(target: &Path, data: &[u8]) -> Result<(), String> {
    if let Some(parent) = target.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
        }
    }
    let tmp = target.with_extension(format!(
        "{}.tmp-{}",
        target.extension().and_then(|e| e.to_str()).unwrap_or("out"),
        std::process::id()
    ));
    fs::write(&tmp, data).map_err(|e| format!("写入临时文件失败: {e}"))?;
    fs::rename(&tmp, target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("替换输出文件失败: {e}")
    })
}

fn emit_progress(app: &AppHandle, ev: &ExportProgressEvent) {
    let _ = app.emit("export:progress", ev);
}

fn run_video_export(
    app: &AppHandle,
    job_id: u64,
    format: &str,
    out_path: &Path,
    page: &crate::state::CompiledPage,
    width: u32,
    fps: u32,
    duration_sec: f64,
    cancel: &AtomicBool,
) -> Result<Vec<String>, String> {
    let aspect = page.list.width / page.list.height.max(1.0);
    // H.264 requires even width/height
    let w = (width.clamp(160, 3840) / 2) * 2;
    let h = (((w as f64 / aspect).round() as u32).clamp(90, 2160) / 2) * 2;
    let fps = fps.clamp(5, 60);
    let dur = duration_sec.clamp(0.2, 300.0);
    let total_frames = ((dur * fps as f64).round() as usize).max(1);

    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("创建目录失败: {e}"))?;
        }
    }
    let tmp_path = out_path.with_extension(format!("tmp-{}.{format}", std::process::id()));

    let mut cmd = Command::new("ffmpeg");
    hide_windows_console(&mut cmd);
    cmd.args([
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgba",
        "-s",
        &format!("{w}x{h}"),
        "-r",
        &fps.to_string(),
        "-i",
        "-",
    ]);
    if format == "mp4" {
        cmd.args([
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-preset",
            "medium",
            "-crf",
            "18",
            "-movflags",
            "+faststart",
        ]);
    } else {
        // High-quality animated GIF with per-stream palette
        cmd.args([
            "-vf",
            "split[s0][s1];[s0]palettegen=stats_mode=diff[p];[s1][p]paletteuse=dither=bayer",
        ]);
    }
    cmd.arg(&tmp_path)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动 ffmpeg 失败（请确认已安装 ffmpeg）: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("无法获取 ffmpeg stdin")?;

    let raster = PreparedRaster::new(page.list.clone()).map_err(|e| e.to_string())?;
    let view = Rect::new(0.0, 0.0, page.list.width, page.list.height);

    for i in 0..total_frames {
        if cancel.load(Ordering::SeqCst) {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&tmp_path);
            return Err("__CANCELLED__".into());
        }
        let t = i as f64 / fps as f64;
        let states = page
            .retained
            .sample(t, false, false)
            .map_err(|e| e.to_string())?;
        let frame = raster
            .render_states(view, w, h, &states)
            .map_err(|e| e.to_string())?;
        if let Err(e) = stdin.write_all(&frame.rgba) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("写入 ffmpeg 帧数据失败: {e}"));
        }
        if i == 0 || (i + 1) % 3 == 0 || i + 1 == total_frames {
            let pct = (((i + 1) * 100) / total_frames).min(99) as u8;
            emit_progress(
                app,
                &ExportProgressEvent {
                    job_id,
                    format: format.to_string(),
                    current: i + 1,
                    total: total_frames,
                    percent: pct,
                    message: format!("正在编码第 {}/{total_frames} 帧 ({w}×{h} @{fps}fps)…", i + 1),
                    done: false,
                    cancelled: false,
                    error: None,
                    outputs: Vec::new(),
                },
            );
        }
    }

    drop(stdin);
    let output = child
        .wait_with_output()
        .map_err(|e| format!("等待 ffmpeg 完成失败: {e}"))?;
    if !output.status.success() {
        let _ = fs::remove_file(&tmp_path);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: String = stderr.lines().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(" | ");
        return Err(format!("ffmpeg 编码失败: {tail}"));
    }
    fs::rename(&tmp_path, out_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        format!("保存视频文件失败: {e}")
    })?;
    Ok(vec![out_path.to_string_lossy().to_string()])
}

#[tauri::command]
pub fn start_export(
    app: AppHandle,
    state: State<'_, AppState>,
    req: ExportRequest,
) -> Result<u64, String> {
    let (doc, default_page) = {
        let eng = state.engine.read().unwrap();
        (eng.doc.clone(), eng.active_page)
    };
    if doc.pages.is_empty() {
        return Err("当前没有可导出的已编译页面".into());
    }

    let format = req.format.to_ascii_lowercase();
    if !matches!(
        format.as_str(),
        "pdf" | "pptx" | "svg" | "png" | "jpg" | "jpeg" | "webp" | "tif" | "tiff" | "mp4" | "gif"
    ) {
        return Err(format!("不支持的导出格式: {format}"));
    }

    let job_id = state.export_seq.fetch_add(1, Ordering::SeqCst);
    let cancel = Arc::new(AtomicBool::new(false));
    {
        let mut cancels = state.export_cancels.lock().unwrap();
        cancels.insert(job_id, cancel.clone());
    }

    let handle = app.clone();
    std::thread::spawn(move || {
        let out_path = PathBuf::from(&req.output_path);
        let all_pages = req.scope.as_deref() == Some("all") && doc.pages.len() > 1;
        let target_idx = req
            .page_index
            .unwrap_or(default_page)
            .min(doc.pages.len() - 1);

        let mut opts = ExportOptions::default();
        opts.dpi = req.dpi;
        if matches!(format.as_str(), "jpg" | "jpeg" | "webp") {
            opts.quality = req.quality;
        }
        if matches!(format.as_str(), "png" | "tif" | "tiff") {
            opts.compression = req.compression.clone();
        }

        let result: Result<Vec<String>, String> = match format.as_str() {
            "mp4" | "gif" => {
                let page = &doc.pages[target_idx];
                let default_dur = if page.meta.duration > 0.0 {
                    page.meta.duration
                } else {
                    2.0
                };
                run_video_export(
                    &handle,
                    job_id,
                    &format,
                    &out_path,
                    page,
                    req.width.unwrap_or(1920),
                    req.fps.unwrap_or(30),
                    req.duration_sec.unwrap_or(default_dur),
                    &cancel,
                )
            }
            "pdf" if all_pages => {
                let total = doc.pages.len();
                let mut pdf = PdfDocument::new();
                let mut err = None;
                for (i, page) in doc.pages.iter().enumerate() {
                    if cancel.load(Ordering::SeqCst) {
                        err = Some("__CANCELLED__".to_string());
                        break;
                    }
                    emit_progress(
                        &handle,
                        &ExportProgressEvent {
                            job_id,
                            format: format.clone(),
                            current: i + 1,
                            total,
                            percent: (((i + 1) * 90) / total) as u8,
                            message: format!("正在导出 PDF 第 {}/{total} 页…", i + 1),
                            done: false,
                            cancelled: false,
                            error: None,
                            outputs: Vec::new(),
                        },
                    );
                    if let Err(e) = pdf.append(&page.scene, &opts) {
                        err = Some(e.to_string());
                        break;
                    }
                }
                if let Some(e) = err {
                    Err(e)
                } else {
                    pdf.finish()
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| write_atomic(&out_path, &bytes))
                        .map(|()| vec![out_path.to_string_lossy().to_string()])
                }
            }
            "pptx" if all_pages => {
                let total = doc.pages.len();
                let mut deck = PptxDocument::new();
                let mut err = None;
                for (i, page) in doc.pages.iter().enumerate() {
                    if cancel.load(Ordering::SeqCst) {
                        err = Some("__CANCELLED__".to_string());
                        break;
                    }
                    emit_progress(
                        &handle,
                        &ExportProgressEvent {
                            job_id,
                            format: format.clone(),
                            current: i + 1,
                            total,
                            percent: (((i + 1) * 90) / total) as u8,
                            message: format!("正在导出 PPTX 第 {}/{total} 页…", i + 1),
                            done: false,
                            cancelled: false,
                            error: None,
                            outputs: Vec::new(),
                        },
                    );
                    if let Err(e) = deck.append(&page.scene, &opts) {
                        err = Some(e.to_string());
                        break;
                    }
                }
                if let Some(e) = err {
                    Err(e)
                } else {
                    deck.finish()
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| write_atomic(&out_path, &bytes))
                        .map(|()| vec![out_path.to_string_lossy().to_string()])
                }
            }
            _ if all_pages => {
                let total = doc.pages.len();
                let stem = out_path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("export")
                    .to_string();
                let ext = out_path
                    .extension()
                    .and_then(|s| s.to_str())
                    .unwrap_or(&format)
                    .to_string();
                let mut outputs = Vec::with_capacity(total);
                let mut err = None;
                for (i, page) in doc.pages.iter().enumerate() {
                    if cancel.load(Ordering::SeqCst) {
                        err = Some("__CANCELLED__".to_string());
                        break;
                    }
                    let page_path = out_path.with_file_name(format!("{stem}-{:03}.{ext}", i + 1));
                    emit_progress(
                        &handle,
                        &ExportProgressEvent {
                            job_id,
                            format: format.clone(),
                            current: i + 1,
                            total,
                            percent: (((i + 1) * 95) / total) as u8,
                            message: format!("正在导出第 {}/{total} 页…", i + 1),
                            done: false,
                            cancelled: false,
                            error: None,
                            outputs: Vec::new(),
                        },
                    );
                    match laymesh_render::render_export(&page.scene, &format, &opts)
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| write_atomic(&page_path, &bytes))
                    {
                        Ok(()) => outputs.push(page_path.to_string_lossy().to_string()),
                        Err(e) => {
                            err = Some(e);
                            break;
                        }
                    }
                }
                if let Some(e) = err {
                    Err(e)
                } else {
                    Ok(outputs)
                }
            }
            _ => {
                let page = &doc.pages[target_idx];
                emit_progress(
                    &handle,
                    &ExportProgressEvent {
                        job_id,
                        format: format.clone(),
                        current: 1,
                        total: 1,
                        percent: 30,
                        message: format!("正在导出 {}…", format.to_uppercase()),
                        done: false,
                        cancelled: false,
                        error: None,
                        outputs: Vec::new(),
                    },
                );
                if cancel.load(Ordering::SeqCst) {
                    Err("__CANCELLED__".to_string())
                } else {
                    laymesh_render::render_export(&page.scene, &format, &opts)
                        .map_err(|e| e.to_string())
                        .and_then(|bytes| write_atomic(&out_path, &bytes))
                        .map(|()| vec![out_path.to_string_lossy().to_string()])
                }
            }
        };

        // Remove cancel token
        handle
            .state::<AppState>()
            .export_cancels
            .lock()
            .unwrap()
            .remove(&job_id);

        match result {
            Ok(outputs) => emit_progress(
                &handle,
                &ExportProgressEvent {
                    job_id,
                    format,
                    current: outputs.len(),
                    total: outputs.len().max(1),
                    percent: 100,
                    message: format!("导出完成（{} 个文件）", outputs.len()),
                    done: true,
                    cancelled: false,
                    error: None,
                    outputs,
                },
            ),
            Err(e) if e == "__CANCELLED__" => emit_progress(
                &handle,
                &ExportProgressEvent {
                    job_id,
                    format,
                    current: 0,
                    total: 1,
                    percent: 0,
                    message: "导出已取消".into(),
                    done: true,
                    cancelled: true,
                    error: None,
                    outputs: Vec::new(),
                },
            ),
            Err(e) => emit_progress(
                &handle,
                &ExportProgressEvent {
                    job_id,
                    format,
                    current: 0,
                    total: 1,
                    percent: 0,
                    message: "导出失败".into(),
                    done: true,
                    cancelled: false,
                    error: Some(e),
                    outputs: Vec::new(),
                },
            ),
        }
    });

    Ok(job_id)
}
