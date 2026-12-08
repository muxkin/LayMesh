use serde::Serialize;
use std::sync::OnceLock;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaCapabilities {
    pub platform: String,
    pub video_supported: bool,
    pub missing_plugins: Vec<String>,
    pub install_hint: Option<String>,
}

/// Safe out-of-process / library probe so missing GStreamer plugins on Linux
/// never crash WebKitGTK's WebKitWebProcess when a slide contains `<video>`.
pub fn probe() -> MediaCapabilities {
    static CACHED: OnceLock<MediaCapabilities> = OnceLock::new();
    CACHED
        .get_or_init(|| {
            #[cfg(target_os = "linux")]
            {
                let required = ["autoaudiosink", "qtdemux"];
                let mut missing = Vec::new();
                for elem in required {
                    let ok = std::process::Command::new("gst-inspect-1.0")
                        .arg(elem)
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .status()
                        .is_ok_and(|s| s.success());
                    if !ok {
                        missing.push(elem.to_string());
                    }
                }
                let video_supported = missing.is_empty();
                let install_hint = if video_supported {
                    None
                } else {
                    Some(
                        "Linux WebKitGTK 播放 MP4 视频需要 GStreamer 插件（gst-plugins-good / gst-libav）。\
                         Arch: sudo pacman -S gst-plugins-good gst-libav；\
                         Debian/Ubuntu: sudo apt install gstreamer1.0-plugins-good gstreamer1.0-libav"
                            .to_string(),
                    )
                };
                MediaCapabilities {
                    platform: "linux".into(),
                    video_supported,
                    missing_plugins: missing,
                    install_hint,
                }
            }
            #[cfg(not(target_os = "linux"))]
            {
                MediaCapabilities {
                    platform: std::env::consts::OS.to_string(),
                    video_supported: true,
                    missing_plugins: Vec::new(),
                    install_hint: None,
                }
            }
        })
        .clone()
}

#[tauri::command]
pub fn probe_media_capabilities() -> MediaCapabilities {
    probe()
}
