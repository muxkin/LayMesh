use crate::state::AppState;
use std::{
    fs,
    path::{Path, PathBuf},
};
use tauri::{
    Manager,
    http::{Request, Response as HttpResponse, StatusCode, header},
};

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("mjs" | "js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("ogg") => "audio/ogg",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "application/octet-stream",
    }
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

pub fn serve(app: &tauri::AppHandle, req: Request<Vec<u8>>) -> HttpResponse<Vec<u8>> {
    let raw_path = percent_decode(req.uri().path().trim_start_matches('/'));
    if raw_path.contains("..") {
        return HttpResponse::builder()
            .status(StatusCode::FORBIDDEN)
            .body(Vec::new())
            .unwrap();
    }

    let state = app.state::<AppState>();
    let target: Option<PathBuf> = if let Some(rest) = raw_path.strip_prefix("project/") {
        let ws = state.workspace.read().unwrap();
        ws.root_dir.as_ref().and_then(|root| {
            let candidate = root.join(rest);
            let root_c = dunce::canonicalize(root).ok()?;
            let cand_c = dunce::canonicalize(&candidate).ok()?;
            if cand_c.starts_with(&root_c) {
                Some(cand_c)
            } else {
                None
            }
        })
    } else {
        None
    };

    let Some(file_path) = target else {
        return HttpResponse::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new())
            .unwrap();
    };
    let Ok(bytes) = fs::read(&file_path) else {
        return HttpResponse::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new())
            .unwrap();
    };
    let mime = mime_for(&file_path);
    let total = bytes.len();

    if let Some(range_val) = req.headers().get(header::RANGE).and_then(|v| v.to_str().ok()) {
        if let Some(spec) = range_val.strip_prefix("bytes=") {
            let mut parts = spec.split('-');
            let start: usize = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
            let end: usize = parts
                .next()
                .and_then(|s| if s.is_empty() { None } else { s.parse().ok() })
                .unwrap_or(total.saturating_sub(1))
                .min(total.saturating_sub(1));
            if start <= end && start < total {
                let slice = bytes[start..=end].to_vec();
                return HttpResponse::builder()
                    .status(StatusCode::PARTIAL_CONTENT)
                    .header(header::CONTENT_TYPE, mime)
                    .header(header::ACCEPT_RANGES, "bytes")
                    .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{total}"))
                    .header(header::CONTENT_LENGTH, slice.len().to_string())
                    .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                    .body(slice)
                    .unwrap();
            }
        }
    }

    HttpResponse::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, total.to_string())
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(bytes)
        .unwrap()
}
