"""Python bridge for the LayMesh CLI."""

from .bridge import DocumentResult, LayMeshBridgeError, RenderResult, render_document, render_file, render_source
from .animation import AnimationResult, FFmpegDownloadRequired, animate_file, animate_source, ensure_ffmpeg, ffmpeg_status
from .desktop import install_desktop_shortcuts, open_desktop, uninstall_desktop_shortcuts

__all__ = [
    "DocumentResult",
    "LayMeshBridgeError",
    "RenderResult",
    "render_document",
    "render_file",
    "render_source",
    "AnimationResult",
    "FFmpegDownloadRequired",
    "animate_file",
    "animate_source",
    "ensure_ffmpeg",
    "ffmpeg_status",
    "open_desktop",
    "install_desktop_shortcuts",
    "uninstall_desktop_shortcuts",
]
