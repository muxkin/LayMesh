#!/usr/bin/env python3
"""Build a platform wheel for the optional `laymesh-desktop` package; never upload."""
from __future__ import annotations

import argparse
import hashlib
import json
import platform
import shutil
import struct
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DESKTOP_ROOT = ROOT / "desktop"
DESKTOP_PY = DESKTOP_ROOT / "python"

# Note: Linux desktop binary links libwebkit2gtk-4.1 / libgtk-3, so it uses the
# honest non-manylinux `linux_*` tag (for direct wheel / GitHub Release installs),
# while Windows (`win_amd64`) and macOS (`macosx_14_0_*`) wheels are PyPI-compliant.
TARGETS = {
    "win-x64": {
        "wheel_tag": "win_amd64",
        "executable": "laymesh-desktop.exe",
        "icon": "icon.ico",
        "default_binary": DESKTOP_ROOT / "target/x86_64-pc-windows-gnu/release/laymesh-desktop.exe",
        "alt_binary": DESKTOP_ROOT / "target/x86_64-pc-windows-msvc/release/laymesh-desktop.exe",
        "extra_files": ["WebView2Loader.dll"],
    },
    "linux-x64": {
        "wheel_tag": "linux_x86_64",
        "executable": "laymesh-desktop",
        "icon": "icon.png",
        "default_binary": DESKTOP_ROOT / "target/release/laymesh-desktop",
        "extra_files": [],
    },
    "linux-arm64": {
        "wheel_tag": "linux_aarch64",
        "executable": "laymesh-desktop",
        "icon": "icon.png",
        "default_binary": DESKTOP_ROOT / "target/release/laymesh-desktop",
        "extra_files": [],
    },
    "darwin-arm64": {
        "wheel_tag": "macosx_14_0_arm64",
        "executable": "laymesh-desktop",
        "icon": "icon.icns",
        "default_binary": DESKTOP_ROOT / "target/release/laymesh-desktop",
        "extra_files": [],
    },
    "darwin-x64": {
        "wheel_tag": "macosx_14_0_x86_64",
        "executable": "laymesh-desktop",
        "icon": "icon.icns",
        "default_binary": DESKTOP_ROOT / "target/release/laymesh-desktop",
        "extra_files": [],
    },
}


def host_target() -> str:
    system = {"Linux": "linux", "Darwin": "darwin", "Windows": "win"}.get(platform.system())
    arch = {"x86_64": "x64", "AMD64": "x64", "arm64": "arm64", "aarch64": "arm64"}.get(
        platform.machine()
    )
    name = f"{system}-{arch}"
    if name not in TARGETS:
        raise SystemExit(f"Unsupported desktop wheel host: {name}")
    return name


def sha256_file(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify_binary_format(name: str, data: bytes) -> None:
    if name.startswith("linux-"):
        assert data[:4] == b"\x7fELF" and data[4:6] == b"\x02\x01", "Expected 64-bit LE ELF binary"
        expected_machine = 62 if name.endswith("x64") else 183
        assert (
            struct.unpack_from("<H", data, 18)[0] == expected_machine
        ), "ELF architecture does not match target"
    elif name.startswith("darwin-"):
        assert data[:4] == b"\xcf\xfa\xed\xfe", "Expected 64-bit Mach-O binary"
        expected_cpu = 0x01000007 if name.endswith("x64") else 0x0100000C
        assert (
            struct.unpack_from("<I", data, 4)[0] == expected_cpu
        ), "Mach-O architecture does not match target"
    else:
        assert data[:2] == b"MZ", "Expected Windows PE executable"
        pe = struct.unpack_from("<I", data, 60)[0]
        assert data[pe : pe + 4] == b"PE\0\0" and struct.unpack_from("<H", data, pe + 4)[0] == 0x8664, (
            "Expected Windows x64 PE executable"
        )


def build(output: Path, target_name: str | None = None, binary: Path | None = None) -> Path:
    name = target_name or host_target()
    spec = TARGETS[name]

    if binary is None:
        candidate = spec["default_binary"]
        if not candidate.is_file() and "alt_binary" in spec and spec["alt_binary"].is_file():
            candidate = spec["alt_binary"]
        binary = candidate
    binary = binary.resolve()
    if not binary.is_file():
        raise SystemExit(f"Missing desktop binary for {name}: {binary}")

    data = binary.read_bytes()
    verify_binary_format(name, data)

    py_meta = tomllib.loads((DESKTOP_PY / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    cargo_meta = tomllib.loads((DESKTOP_ROOT / "Cargo.toml").read_text(encoding="utf-8"))["package"]
    version = py_meta["version"]
    if version != cargo_meta["version"]:
        raise SystemExit(
            f"Version mismatch: desktop/python/pyproject.toml={version} vs desktop/Cargo.toml={cargo_meta['version']}"
        )

    output.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="laymesh-desktop-wheel-") as tmp:
        stage = Path(tmp)
        for fname in ("pyproject.toml", "setup.py", "README.md"):
            shutil.copy2(DESKTOP_PY / fname, stage / fname)
        shutil.copy2(ROOT / "LICENSE", stage / "LICENSE")
        shutil.copytree(
            DESKTOP_PY / "laymesh_desktop",
            stage / "laymesh_desktop",
            ignore=shutil.ignore_patterns("__pycache__", "_vendor", "*.pyc"),
        )

        vendor = stage / "laymesh_desktop" / "_vendor"
        bin_dir = vendor / "bin"
        icons_dir = vendor / "icons"
        bin_dir.mkdir(parents=True)
        icons_dir.mkdir(parents=True)

        dst_bin = bin_dir / spec["executable"]
        shutil.copy2(binary, dst_bin)
        if not name.startswith("win-"):
            dst_bin.chmod(0o755)

        extra_copied: list[str] = []
        lower_exe = data.lower()
        for extra in spec["extra_files"]:
            src_extra = binary.parent / extra
            needed = extra.lower().encode("ascii") in lower_exe
            if src_extra.is_file():
                shutil.copy2(src_extra, bin_dir / extra)
                extra_copied.append(extra)
            elif needed:
                raise SystemExit(f"Missing required runtime companion file: {src_extra}")

        icon_src = DESKTOP_ROOT / "icons" / spec["icon"]
        if icon_src.is_file():
            shutil.copy2(icon_src, icons_dir / spec["icon"])

        shutil.copy2(ROOT / "LICENSE", vendor / "LICENSE")
        if (ROOT / "THIRD_PARTY_NOTICES.md").is_file():
            shutil.copy2(ROOT / "THIRD_PARTY_NOTICES.md", vendor / "THIRD_PARTY_NOTICES.md")

        manifest = {
            "package": "laymesh-desktop",
            "version": version,
            "target": name,
            "wheel_tag": spec["wheel_tag"],
            "executable": spec["executable"],
            "extra_files": extra_copied,
            "binary_sha256": sha256_file(binary),
        }
        (vendor / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")

        subprocess.run(
            [sys.executable, "-m", "build", "--wheel", "--no-isolation", "--outdir", str(output)],
            cwd=stage,
            check=True,
        )

    wheel = output / f"laymesh_desktop-{version}-py3-none-{spec['wheel_tag']}.whl"
    if not wheel.is_file():
        raise SystemExit(f"Expected wheel not produced: {wheel}")
    with zipfile.ZipFile(wheel) as z:
        installed = sum(i.file_size for i in z.infolist())
    print(
        json.dumps(
            {
                "wheel": wheel.name,
                "path": str(wheel),
                "compressed_bytes": wheel.stat().st_size,
                "installed_bytes": installed,
                "sha256": sha256_file(wheel),
            }
        )
    )
    return wheel


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True, help="Output directory for .whl")
    parser.add_argument("--target", choices=sorted(TARGETS), help="Target platform (defaults to host)")
    parser.add_argument("--binary", type=Path, help="Explicit path to laymesh-desktop binary")
    args = parser.parse_args()
    build(args.output.resolve(), args.target, args.binary)


if __name__ == "__main__":
    main()
