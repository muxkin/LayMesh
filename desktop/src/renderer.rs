use crate::state::{AppState, WindowRaster};
use kurbo::Rect;
use laymesh_render::raster::{PreparedRaster, encode_png_rgba};
use std::time::Instant;
use tauri::{AppHandle, Manager, ipc::Response as IpcResponse};

/// Single-round-trip packed binary frame command.
///
/// Binary layout (little-endian):
/// - `[0..8]`   f64 sample_ms
/// - `[8..16]`  f64 plan_ms
/// - `[16..24]` f64 pack_ms
/// - `[24..28]` u32 json_len
/// - `[28..32]` u32 upload_count
/// - `[32..36]` u32 page_index
/// - `[36..44]` u64 revision
/// - `[44 .. 44 + upload_count * 4]` u32[upload_count] upload byte lengths
/// - `[header_end .. header_end + json_len]` UTF-8 plan_json
/// - concatenated premultiplied RGBA upload bytes
#[tauri::command]
pub async fn render_frame_packed(
    app: AppHandle,
    label: String,
    page_index: Option<usize>,
    width: u32,
    height: u32,
    time_sec: f64,
    reset_textures: bool,
) -> Result<IpcResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let (doc, default_page) = {
            let eng = state.engine.read().unwrap();
            (eng.doc.clone(), eng.active_page)
        };
        if doc.pages.is_empty() {
            return Err("尚未编译任何页面".into());
        }
        let idx = page_index.unwrap_or(default_page).min(doc.pages.len() - 1);
        let page = &doc.pages[idx];
        let revision = doc.revision;

        let t0 = Instant::now();
        let states = page
            .retained
            .sample(time_sec, false, false)
            .map_err(|e| e.to_string())?;
        let sample_ms = t0.elapsed().as_secs_f64() * 1000.0;

        let view = Rect::new(0.0, 0.0, page.list.width, page.list.height);
        let slot = state.renders.window_slot(&label, idx);
        let mut guard = slot.lock().unwrap();

        let content_id = page.content_id;
        let needs_rebuild = match guard.as_ref() {
            Some(wr) => wr.content_id != content_id || wr.page_index != idx,
            None => true,
        };
        if needs_rebuild {
            let mut r = PreparedRaster::new(page.list.clone()).map_err(|e| e.to_string())?;
            r.set_cache_budget(256);
            *guard = Some(WindowRaster {
                content_id,
                page_index: idx,
                raster: r,
            });
        }

        let switched_surface = state.renders.mark_rendered(&label, idx, content_id);
        let wr = guard.as_mut().unwrap();
        let t1 = Instant::now();
        if reset_textures || needs_rebuild || switched_surface {
            wr.raster.reset_gpu_textures();
        }
        let plan_json = wr
            .raster
            .plan_gpu_frame_json(view, width.max(1), height.max(1), &states)
            .map_err(|e| e.to_string())?;
        let plan_ms = t1.elapsed().as_secs_f64() * 1000.0;

        let t2 = Instant::now();
        let mut uploads: Vec<Vec<u8>> = Vec::new();
        let mut total_upload_bytes: usize = 0;
        while let Some(bytes) = wr.raster.gpu_upload_premul_rgba(uploads.len()) {
            total_upload_bytes += bytes.len();
            uploads.push(bytes);
        }
        wr.raster.clear_gpu_uploads();

        let json_bytes = plan_json.as_bytes();
        let header_len = 44 + uploads.len() * 4;
        let mut out = Vec::with_capacity(header_len + json_bytes.len() + total_upload_bytes);
        out.extend_from_slice(&sample_ms.to_le_bytes());
        out.extend_from_slice(&plan_ms.to_le_bytes());
        let pack_ms_offset = out.len();
        out.extend_from_slice(&0f64.to_le_bytes());
        out.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
        out.extend_from_slice(&(uploads.len() as u32).to_le_bytes());
        out.extend_from_slice(&(idx as u32).to_le_bytes());
        out.extend_from_slice(&revision.to_le_bytes());
        for u in &uploads {
            out.extend_from_slice(&(u.len() as u32).to_le_bytes());
        }
        out.extend_from_slice(json_bytes);
        for u in &uploads {
            out.extend_from_slice(u);
        }
        let pack_ms = t2.elapsed().as_secs_f64() * 1000.0;
        out[pack_ms_offset..pack_ms_offset + 8].copy_from_slice(&pack_ms.to_le_bytes());

        Ok(IpcResponse::new(out))
    })
    .await
    .map_err(|e| format!("帧渲染任务失败: {e}"))?
}

#[tauri::command]
pub async fn render_page_thumbnail(
    app: AppHandle,
    page_index: usize,
    width: Option<u32>,
) -> Result<IpcResponse, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let doc = { state.engine.read().unwrap().doc.clone() };
        let page = doc
            .pages
            .get(page_index)
            .ok_or_else(|| format!("无效页码: {page_index}"))?;
        let target_w = width.unwrap_or(360).clamp(120, 960);
        let cache_key = (page.content_id, target_w);

        if let Some(cached) = state.thumbnails.lock().unwrap().get(&cache_key).cloned() {
            return Ok(IpcResponse::new(cached));
        }

        let aspect = page.list.width / page.list.height.max(1.0);
        let target_h = ((target_w as f64 / aspect).round() as u32).clamp(64, 720);
        let mut raster = PreparedRaster::new(page.list.clone()).map_err(|e| e.to_string())?;
        let frame = raster
            .render_region(
                Rect::new(0.0, 0.0, page.list.width, page.list.height),
                target_w,
                target_h,
            )
            .map_err(|e| e.to_string())?;
        let png =
            encode_png_rgba(frame.width, frame.height, &frame.rgba).map_err(|e| e.to_string())?;

        {
            let mut cache = state.thumbnails.lock().unwrap();
            if cache.len() > 128 {
                let live_ids: std::collections::HashSet<u64> =
                    doc.pages.iter().map(|p| p.content_id).collect();
                cache.retain(|(cid, _), _| live_ids.contains(cid));
            }
            cache.insert(cache_key, png.clone());
        }
        Ok(IpcResponse::new(png))
    })
    .await
    .map_err(|e| format!("缩略图渲染任务失败: {e}"))?
}
