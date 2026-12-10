"""Cross-platform per-user OS shortcut & icon registration (no admin required)."""
from __future__ import annotations

import os
import plistlib
import shutil
import stat
import subprocess
import sys
from pathlib import Path
from typing import Any

APP_NAME = "LayMesh Desktop"
APP_ID = "laymesh-desktop"
APP_DESC = "LayMesh scientific figure, slide deck, and animation desktop studio"


def _win_special_folder(kind: str) -> Path:
    """Resolve real Windows Desktop / Start Menu folder (respects OneDrive redirection)."""
    # Prefer Win32 SHGetFolderPathW via ctypes — zero subprocess overhead.
    try:
        import ctypes

        csidl = {"desktop": 0x0010, "programs": 0x0002}[kind]
        buf = ctypes.create_unicode_buffer(260)
        if ctypes.windll.shell32.SHGetFolderPathW(None, csidl, None, 0, buf) == 0 and buf.value:
            return Path(buf.value)
    except Exception:
        pass
    if kind == "programs":
        appdata = os.environ.get("APPDATA")
        if appdata:
            return Path(appdata) / "Microsoft" / "Windows" / "Start Menu" / "Programs"
    return Path.home() / ("Desktop" if kind == "desktop" else "AppData/Roaming/Microsoft/Windows/Start Menu/Programs")


def _ps_quote(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def _win_create_lnk(lnk_path: Path, target: Path, icon: str, workdir: Path) -> None:
    lnk_path.parent.mkdir(parents=True, exist_ok=True)
    script = (
        "$ws = New-Object -ComObject WScript.Shell; "
        f"$s = $ws.CreateShortcut({_ps_quote(str(lnk_path))}); "
        f"$s.TargetPath = {_ps_quote(str(target))}; "
        f"$s.WorkingDirectory = {_ps_quote(str(workdir))}; "
        f"$s.IconLocation = {_ps_quote(icon)}; "
        f"$s.Description = {_ps_quote(APP_DESC)}; "
        "$s.Save()"
    )
    creationflags = getattr(subprocess, "CREATE_NO_WINDOW", 0)
    subprocess.run(
        ["powershell", "-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script],
        check=True,
        capture_output=True,
        creationflags=creationflags,
    )


def _win_register_file_associations(exe: Path) -> None:
    import winreg

    assoc = [
        (".lmpk", "LayMesh.Package", "LayMesh Project Package (.lmpk)"),
        (".lay", "LayMesh.Scene", "LayMesh Layout Source (.lay)"),
        (".laydoc", "LayMesh.Document", "LayMesh Presentation Deck (.laydoc)"),
    ]
    base = r"Software\Classes"
    for ext, prog_id, label in assoc:
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, f"{base}\\{ext}") as k:
            winreg.SetValueEx(k, "", 0, winreg.REG_SZ, prog_id)
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, f"{base}\\{prog_id}") as k:
            winreg.SetValueEx(k, "", 0, winreg.REG_SZ, label)
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, f"{base}\\{prog_id}\\DefaultIcon") as k:
            winreg.SetValueEx(k, "", 0, winreg.REG_SZ, f"{exe},0")
        with winreg.CreateKey(winreg.HKEY_CURRENT_USER, f"{base}\\{prog_id}\\shell\\open\\command") as k:
            winreg.SetValueEx(k, "", 0, winreg.REG_SZ, f'"{exe}" "%1"')
    try:
        import ctypes

        ctypes.windll.shell32.SHChangeNotify(0x08000000, 0x0000, None, None)
    except Exception:
        pass


def _win_unregister_file_associations() -> bool:
    import winreg

    removed = False
    base = r"Software\Classes"
    for key_path in (
        f"{base}\\LayMesh.Package\\shell\\open\\command",
        f"{base}\\LayMesh.Package\\shell\\open",
        f"{base}\\LayMesh.Package\\shell",
        f"{base}\\LayMesh.Package\\DefaultIcon",
        f"{base}\\LayMesh.Package",
        f"{base}\\LayMesh.Scene\\shell\\open\\command",
        f"{base}\\LayMesh.Scene\\shell\\open",
        f"{base}\\LayMesh.Scene\\shell",
        f"{base}\\LayMesh.Scene\\DefaultIcon",
        f"{base}\\LayMesh.Scene",
        f"{base}\\LayMesh.Document\\shell\\open\\command",
        f"{base}\\LayMesh.Document\\shell\\open",
        f"{base}\\LayMesh.Document\\shell",
        f"{base}\\LayMesh.Document\\DefaultIcon",
        f"{base}\\LayMesh.Document",
    ):
        try:
            winreg.DeleteKey(winreg.HKEY_CURRENT_USER, key_path)
            removed = True
        except OSError:
            pass
    for ext, expected in (
        (".lmpk", "LayMesh.Package"),
        (".lay", "LayMesh.Scene"),
        (".laydoc", "LayMesh.Document"),
    ):
        try:
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER, f"{base}\\{ext}") as k:
                val, _ = winreg.QueryValueEx(k, "")
            if val == expected:
                winreg.DeleteKey(winreg.HKEY_CURRENT_USER, f"{base}\\{ext}")
                removed = True
        except OSError:
            pass
    if removed:
        try:
            import ctypes

            ctypes.windll.shell32.SHChangeNotify(0x08000000, 0x0000, None, None)
        except Exception:
            pass
    return removed


def _linux_paths() -> tuple[Path, Path]:
    data_home = Path(os.environ.get("XDG_DATA_HOME", Path.home() / ".local/share"))
    desktop_file = data_home / "applications" / f"{APP_ID}.desktop"
    icon_file = data_home / "icons" / "hicolor" / "256x256" / "apps" / f"{APP_ID}.png"
    return desktop_file, icon_file


def _macos_app_bundle() -> Path:
    return Path.home() / "Applications" / f"{APP_NAME}.app"


def install_shortcuts(
    *,
    desktop: bool = True,
    start_menu: bool = True,
    file_associations: bool = False,
) -> dict[str, Any]:
    """Install per-user Start Menu / Desktop / Application Launcher shortcuts with app icon."""
    from ._runtime import bundled_icon, desktop_executable

    exe = desktop_executable().resolve()
    created: list[str] = []

    if sys.platform == "win32":
        icon_ico = bundled_icon("ico")
        icon_loc = str(icon_ico) if icon_ico else f"{exe},0"
        if start_menu:
            lnk = _win_special_folder("programs") / f"{APP_NAME}.lnk"
            _win_create_lnk(lnk, exe, icon_loc, Path.home())
            created.append(str(lnk))
        if desktop:
            lnk = _win_special_folder("desktop") / f"{APP_NAME}.lnk"
            _win_create_lnk(lnk, exe, icon_loc, Path.home())
            created.append(str(lnk))
        if file_associations:
            _win_register_file_associations(exe)
        return {
            "platform": "windows",
            "executable": str(exe),
            "created": created,
            "file_associations": file_associations,
        }

    if sys.platform == "darwin":
        bundle = _macos_app_bundle()
        macos_dir = bundle / "Contents" / "MacOS"
        res_dir = bundle / "Contents" / "Resources"
        macos_dir.mkdir(parents=True, exist_ok=True)
        res_dir.mkdir(parents=True, exist_ok=True)
        launcher = macos_dir / APP_ID
        launcher.write_text(f'#!/bin/sh\nexec "{exe}" "$@"\n', encoding="utf-8")
        launcher.chmod(launcher.stat().st_mode | stat.S_IXUSR | stat.S_IXGRP | stat.S_IXOTH)
        icns = bundled_icon("icns")
        if icns:
            shutil.copy2(icns, res_dir / "icon.icns")
        try:
            from importlib.metadata import version as _pkg_version
            bundle_version = _pkg_version("laymesh-desktop")
        except Exception:
            bundle_version = "0.10.0"
        plist = {
            "CFBundleName": APP_NAME,
            "CFBundleDisplayName": APP_NAME,
            "CFBundleIdentifier": "io.laymesh.desktop",
            "CFBundleVersion": bundle_version,
            "CFBundleShortVersionString": bundle_version,
            "CFBundleExecutable": APP_ID,
            "CFBundlePackageType": "APPL",
            "CFBundleIconFile": "icon.icns",
            "NSHighResolutionCapable": True,
        }
        with (bundle / "Contents" / "Info.plist").open("wb") as fh:
            plistlib.dump(plist, fh)
        created.append(str(bundle))
        return {
            "platform": "macos",
            "executable": str(exe),
            "created": created,
            "file_associations": False,
        }

    # Linux / FreeDesktop XDG
    desktop_file, icon_file = _linux_paths()
    png = bundled_icon("png")
    if png:
        icon_file.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(png, icon_file)
        created.append(str(icon_file))
    desktop_file.parent.mkdir(parents=True, exist_ok=True)
    entry = (
        "[Desktop Entry]\n"
        "Type=Application\n"
        f"Name={APP_NAME}\n"
        f"Comment={APP_DESC}\n"
        f'Exec="{exe}" %U\n'
        f"Icon={APP_ID}\n"
        "Terminal=false\n"
        "Categories=Graphics;Science;Office;Presentation;\n"
        "MimeType=application/vnd.laymesh.package;text/x-laymesh;text/x-laymesh-document;\n"
        "StartupWMClass=laymesh-desktop\n"
    )
    desktop_file.write_text(entry, encoding="utf-8")
    created.append(str(desktop_file))
    for cmd in (
        ["update-desktop-database", str(desktop_file.parent)],
        ["gtk-update-icon-cache", "-q", "-t", "-f", str(icon_file.parents[2])],
    ):
        if shutil.which(cmd[0]):
            subprocess.run(cmd, check=False, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return {
        "platform": "linux",
        "executable": str(exe),
        "created": created,
        "file_associations": True,
    }


def uninstall_shortcuts() -> dict[str, Any]:
    """Remove per-user shortcuts and user-level file associations."""
    removed: list[str] = []
    if sys.platform == "win32":
        for folder in ("programs", "desktop"):
            lnk = _win_special_folder(folder) / f"{APP_NAME}.lnk"
            if lnk.is_file():
                lnk.unlink()
                removed.append(str(lnk))
        if _win_unregister_file_associations():
            removed.append("HKCU\\Software\\Classes\\(.lmpk/.lay/.laydoc)")
        return {"platform": "windows", "removed": removed}

    if sys.platform == "darwin":
        bundle = _macos_app_bundle()
        if bundle.exists():
            shutil.rmtree(bundle)
            removed.append(str(bundle))
        return {"platform": "macos", "removed": removed}

    desktop_file, icon_file = _linux_paths()
    for p in (desktop_file, icon_file):
        if p.is_file():
            p.unlink()
            removed.append(str(p))
    return {"platform": "linux", "removed": removed}


def shortcut_status() -> dict[str, Any]:
    """Report installed per-user shortcut paths."""
    if sys.platform == "win32":
        start_lnk = _win_special_folder("programs") / f"{APP_NAME}.lnk"
        desk_lnk = _win_special_folder("desktop") / f"{APP_NAME}.lnk"
        return {
            "platform": "windows",
            "start_menu": str(start_lnk) if start_lnk.is_file() else None,
            "desktop": str(desk_lnk) if desk_lnk.is_file() else None,
        }
    if sys.platform == "darwin":
        bundle = _macos_app_bundle()
        return {
            "platform": "macos",
            "app_bundle": str(bundle) if bundle.exists() else None,
        }
    desktop_file, icon_file = _linux_paths()
    return {
        "platform": "linux",
        "desktop_entry": str(desktop_file) if desktop_file.is_file() else None,
        "icon": str(icon_file) if icon_file.is_file() else None,
    }
