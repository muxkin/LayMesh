"""Optional native Tauri v2 desktop studio package for LayMesh."""
from __future__ import annotations

from ._runtime import desktop_executable, launch
from .shortcuts import install_shortcuts, shortcut_status, uninstall_shortcuts

__all__ = [
    "desktop_executable",
    "launch",
    "install_shortcuts",
    "uninstall_shortcuts",
    "shortcut_status",
]
