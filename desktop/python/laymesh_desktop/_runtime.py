"""Locate and launch the bundled LayMesh Desktop native executable."""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path
from typing import Sequence

from .shortcuts import install_shortcuts, shortcut_status, uninstall_shortcuts


def bundled_executable() -> Path | None:
    vendor = Path(__file__).resolve().parent / "_vendor"
    if not vendor.is_dir():
        return None
    name = "laymesh-desktop.exe" if sys.platform == "win32" else "laymesh-desktop"
    exe = vendor / "bin" / name
    if not exe.is_file():
        raise RuntimeError(
            "Incomplete laymesh-desktop installation. "
            "Reinstall with: python -m pip install --force-reinstall laymesh-desktop"
        )
    return exe


def development_executable() -> Path | None:
    # Editable source layout: <repo>/desktop/python/laymesh_desktop/_runtime.py
    try:
        desktop_dir = Path(__file__).resolve().parents[2]
    except IndexError:
        return None
    name = "laymesh-desktop.exe" if sys.platform == "win32" else "laymesh-desktop"
    candidates = [
        desktop_dir / "target" / "release" / name,
        desktop_dir / "target" / "debug" / name,
    ]
    if sys.platform == "win32":
        candidates.insert(0, desktop_dir / "target" / "x86_64-pc-windows-gnu" / "release" / name)
        candidates.insert(0, desktop_dir / "target" / "x86_64-pc-windows-msvc" / "release" / name)
    for exe in candidates:
        if exe.is_file():
            return exe
    return None


def override_executable() -> Path | None:
    configured = os.environ.get("LAYMESH_DESKTOP_BIN")
    if not configured:
        return None
    exe = Path(configured).expanduser().resolve()
    if not exe.is_file():
        raise RuntimeError(f"LAYMESH_DESKTOP_BIN 指向的文件不存在：{exe}")
    return exe


def desktop_executable() -> Path:
    exe = override_executable() or bundled_executable() or development_executable()
    if exe is None:
        raise RuntimeError(
            "No LayMesh Desktop binary found. Install a platform wheel for laymesh-desktop "
            "or build it with `cd desktop && cargo build --release`."
        )
    return exe


def bundled_icon(ext: str) -> Path | None:
    vendor = Path(__file__).resolve().parent / "_vendor" / "icons"
    candidate = vendor / f"icon.{ext}"
    if candidate.is_file():
        return candidate
    try:
        dev_icons = Path(__file__).resolve().parents[2] / "icons"
        dev_candidate = dev_icons / f"icon.{ext}"
        if dev_candidate.is_file():
            return dev_candidate
    except IndexError:
        pass
    return None


def launch(
    path: str | os.PathLike[str] | None = None,
    *,
    wait: bool = False,
    extra_args: Sequence[str] = (),
) -> subprocess.Popen[bytes] | int:
    """Launch LayMesh Desktop, optionally opening a .lmpk / .lay / .laydoc / folder."""
    exe = desktop_executable()
    cmd = [str(exe)]
    if path is not None:
        cmd.append(str(Path(path).expanduser()))
    cmd.extend(extra_args)

    if wait:
        return subprocess.call(cmd)

    kwargs: dict[str, object] = {}
    if sys.platform == "win32":
        # Detach cleanly so Python/Jupyter/CMD returns immediately without holding a console.
        kwargs["creationflags"] = getattr(subprocess, "DETACHED_PROCESS", 0) | getattr(
            subprocess, "CREATE_NEW_PROCESS_GROUP", 0
        )
    else:
        kwargs["start_new_session"] = True
    return subprocess.Popen(cmd, **kwargs)  # type: ignore[arg-type]


def _print_help() -> None:
    print(
        "LayMesh Desktop launcher\n"
        "\n"
        "Usage:\n"
        "  laymesh-desktop [PATH]                 Launch LayMesh Desktop (optionally open PATH)\n"
        "  laymesh-desktop --install-shortcut     Add Start Menu / Desktop / App Launcher icon\n"
        "      [--no-desktop] [--no-start-menu] [--register-files]\n"
        "  laymesh-desktop --uninstall-shortcut   Remove installed shortcuts and user file associations\n"
        "  laymesh-desktop --shortcut-status      Show shortcut installation status\n"
    )


def main(argv: Sequence[str] | None = None) -> int:
    args = list(sys.argv[1:] if argv is None else argv)
    try:
        if any(a in ("-h", "--help") for a in args):
            _print_help()
            return 0
        if "--install-shortcut" in args or (args and args[0] == "install-shortcut"):
            res = install_shortcuts(
                desktop="--no-desktop" not in args,
                start_menu="--no-start-menu" not in args,
                file_associations="--register-files" in args,
            )
            for item in res.get("created", []):
                print(f"Created: {item}")
            if res.get("file_associations"):
                print("Registered user file associations: .lmpk, .lay, .laydoc")
            return 0
        if "--uninstall-shortcut" in args or (args and args[0] == "uninstall-shortcut"):
            res = uninstall_shortcuts()
            for item in res.get("removed", []):
                print(f"Removed: {item}")
            if not res.get("removed"):
                print("No LayMesh Desktop shortcuts were installed.")
            return 0
        if "--shortcut-status" in args or (args and args[0] == "shortcut-status"):
            import json

            print(json.dumps(shortcut_status(), ensure_ascii=False, indent=2))
            return 0

        exe = desktop_executable()
        return subprocess.call([str(exe), *args])
    except (OSError, RuntimeError) as error:
        print(f"LayMesh Desktop: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
