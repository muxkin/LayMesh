#!/usr/bin/env python3
"""Verify laymesh[desktop] extra, laymesh-desktop runtime, shortcuts, and wheel auditing."""
from __future__ import annotations

import os
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main() -> None:
    # 1. Verify release metadata consistency across main, desktop Cargo, and desktop Python
    subprocess.run([sys.executable, str(ROOT / "scripts/check-release.py")], check=True)

    # 2. Verify optional-dependencies extra in main python/pyproject.toml
    py_proj = tomllib.loads((ROOT / "python/pyproject.toml").read_text(encoding="utf-8"))["project"]
    desk_proj = tomllib.loads((ROOT / "desktop/python/pyproject.toml").read_text(encoding="utf-8"))["project"]
    assert py_proj["optional-dependencies"]["desktop"] == [f"laymesh-desktop=={py_proj['version']}"]
    assert desk_proj["name"] == "laymesh-desktop"
    assert desk_proj["version"] == py_proj["version"]

    # 3. Verify Python API imports & shortcut install/status/uninstall in isolated XDG dir
    sys.path.insert(0, str((ROOT / "desktop/python").resolve()))
    sys.path.insert(0, str((ROOT / "python").resolve()))
    import laymesh
    import laymesh_desktop

    assert callable(laymesh.open_desktop)
    assert callable(laymesh.install_desktop_shortcuts)
    assert callable(laymesh.uninstall_desktop_shortcuts)

    exe = laymesh_desktop.desktop_executable()
    assert exe.is_file(), f"Expected built desktop binary at {exe}"

    if sys.platform.startswith("linux"):
        with tempfile.TemporaryDirectory(prefix="laymesh-xdg-") as tmp:
            old = os.environ.get("XDG_DATA_HOME")
            os.environ["XDG_DATA_HOME"] = tmp
            try:
                created = laymesh.install_desktop_shortcuts()
                assert created["platform"] == "linux"
                assert len(created["created"]) == 2
                st = laymesh_desktop.shortcut_status()
                assert st["desktop_entry"] and Path(st["desktop_entry"]).is_file()
                assert st["icon"] and Path(st["icon"]).is_file()
                text = Path(st["desktop_entry"]).read_text(encoding="utf-8")
                assert "Name=LayMesh Desktop" in text
                assert "Icon=laymesh-desktop" in text
                assert str(exe.resolve()) in text
                removed = laymesh.uninstall_desktop_shortcuts()
                assert len(removed["removed"]) == 2
                st2 = laymesh_desktop.shortcut_status()
                assert st2["desktop_entry"] is None and st2["icon"] is None
            finally:
                if old is None:
                    os.environ.pop("XDG_DATA_HOME", None)
                else:
                    os.environ["XDG_DATA_HOME"] = old

    # 4. Verify CLI forwarding (`laymesh desktop --help`)
    env = os.environ.copy()
    env["PYTHONPATH"] = os.pathsep.join(
        [str((ROOT / "python").resolve()), str((ROOT / "desktop/python").resolve())]
    )
    out = subprocess.check_output(
        [sys.executable, "-m", "laymesh", "desktop", "--help"],
        env=env,
        text=True,
    )
    assert "--install-shortcut" in out and "--uninstall-shortcut" in out

    # 5. Audit any built desktop wheels in desktop/dist
    dist_dir = ROOT / "desktop/dist"
    if dist_dir.is_dir() and list(dist_dir.glob("laymesh_desktop-*.whl")):
        subprocess.run(
            [sys.executable, str(ROOT / "scripts/check-desktop-wheels.py"), str(dist_dir)],
            check=True,
        )

    print("ALL LAYMESH-DESKTOP PYTHON & WHEEL TESTS PASSED!")


if __name__ == "__main__":
    main()
