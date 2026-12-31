#!/usr/bin/env python3
"""Check release metadata before building platform wheels; never upload."""
from __future__ import annotations

import json
from pathlib import Path
import tomllib

from packaging.version import Version

ROOT = Path(__file__).resolve().parents[1]


def check(root: Path = ROOT) -> str:
    project = tomllib.loads((root / "python/pyproject.toml").read_text())["project"]
    rust = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["package"]
    runtime = json.loads((root / "packaging/runtime.json").read_text())
    extension = json.loads((root / "extensions/vscode/package.json").read_text())
    version = Version(project["version"])
    if str(version) != project["version"] or version != Version(rust["version"]):
        raise ValueError("Python and Rust versions must describe the same canonical release")
    if runtime["rust_version"] != rust["version"] or runtime["engine"] != "rust":
        raise ValueError("packaging/runtime.json must match the Rust workspace version and engine")
    if extension["version"] != project["version"]:
        raise ValueError("VS Code extension version must match the Python and Rust release")
    typst = tomllib.loads((root / "typst/typst.toml").read_text(encoding="utf-8"))["package"]
    if typst["version"] != project["version"]:
        raise ValueError("Local Typst package version must match the engine")
    for name in ("main.typ", "inline.typ"):
        if f'@local/laymesh:{version}"' not in (root / "examples/typst" / name).read_text(encoding="utf-8"):
            raise ValueError(f"Update the LayMesh import in {name} for this release")
    if version.pre:
        status = {"a": "3 - Alpha", "b": "4 - Beta", "rc": "4 - Beta"}[version.pre[0]]
        if f"Development Status :: {status}" not in project["classifiers"]:
            raise ValueError("Development Status classifier must match the prerelease stage")
    elif "Development Status :: 5 - Production/Stable" not in project["classifiers"]:
        raise ValueError("Stable releases must use the Production/Stable classifier")
    readme = root / "python" / project["readme"]
    if not readme.is_file() or not readme.read_text(encoding="utf-8").strip():
        raise ValueError("The PyPI README must exist and contain content")
    if (root / "python/LICENSE").read_bytes() != (root / "LICENSE").read_bytes():
        raise ValueError("The Python package and repository licenses must match")
    if project["scripts"].get("laymesh") != "laymesh._runtime:main":
        raise ValueError("The Python package must expose the native CLI entry point")
    desktop_cargo = root / "desktop/Cargo.toml"
    desktop_py = root / "desktop/python/pyproject.toml"
    if desktop_cargo.is_file():
        desk_ver = tomllib.loads(desktop_cargo.read_text())["package"]["version"]
        if desk_ver != project["version"]:
            raise ValueError("desktop/Cargo.toml version must match the Python and Rust release")
    if desktop_py.is_file():
        desk_proj = tomllib.loads(desktop_py.read_text())["project"]
        if desk_proj["version"] != project["version"]:
            raise ValueError("desktop/python/pyproject.toml version must match the Python and Rust release")
        if (root / "desktop/python/LICENSE").read_bytes() != (root / "LICENSE").read_bytes():
            raise ValueError("desktop/python/LICENSE must match the repository LICENSE")
        desk_readme = root / "desktop/python" / desk_proj["readme"]
        if not desk_readme.is_file() or not desk_readme.read_text(encoding="utf-8").strip():
            raise ValueError("desktop/python README must exist and contain content")
    optional = project.get("optional-dependencies", {})
    if "desktop" in optional and optional["desktop"] != [f"laymesh-desktop=={project['version']}"]:
        raise ValueError("python/pyproject.toml [desktop] extra must pin the matching laymesh-desktop version")
    return project["version"]


if __name__ == "__main__":
    try:
        print(f"Release metadata verified: {check()}")
    except (KeyError, OSError, ValueError) as error:
        raise SystemExit(f"Release metadata error: {error}") from error
