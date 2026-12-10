"""Optional desktop studio bridge (requires `pip install "laymesh[desktop]"`)."""
from __future__ import annotations

import os
import subprocess
from typing import Any, Sequence


def _import_desktop() -> Any:
    try:
        import laymesh_desktop  # type: ignore[import-not-found]
    except ImportError as exc:
        raise RuntimeError(
            "LayMesh Desktop is not installed. Install the optional desktop package with:\n"
            '  python -m pip install "laymesh[desktop]"'
        ) from exc
    return laymesh_desktop


def open_desktop(
    path: str | os.PathLike[str] | None = None,
    *,
    wait: bool = False,
    extra_args: Sequence[str] = (),
) -> subprocess.Popen[bytes] | int:
    """Launch the native LayMesh Desktop studio, optionally opening a file or folder."""
    return _import_desktop().launch(path, wait=wait, extra_args=extra_args)


def install_desktop_shortcuts(
    *,
    desktop: bool = True,
    start_menu: bool = True,
    file_associations: bool = False,
) -> dict[str, Any]:
    """Install per-user Start Menu / Desktop / Application Launcher shortcuts."""
    return _import_desktop().install_shortcuts(
        desktop=desktop,
        start_menu=start_menu,
        file_associations=file_associations,
    )


def uninstall_desktop_shortcuts() -> dict[str, Any]:
    """Remove per-user LayMesh Desktop shortcuts and file associations."""
    return _import_desktop().uninstall_shortcuts()
