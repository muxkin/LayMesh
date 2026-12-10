#!/usr/bin/env python3
"""Audit `laymesh-desktop` platform wheels (structure, runtime imports, hashes); never upload."""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import struct
import tomllib
import zipfile
from email.parser import BytesParser
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DESKTOP_PY = ROOT / "desktop/python"


def _load_windows_checker():
    spec = importlib.util.spec_from_file_location("check_python_wheels", ROOT / "scripts/check-python-wheels.py")
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod.check_windows_runtime


def verify_binary_header(target: str, data: bytes) -> None:
    if target.startswith("linux-"):
        assert data[:4] == b"\x7fELF" and data[4:6] == b"\x02\x01", "Expected 64-bit LE ELF"
        expected = 62 if target.endswith("x64") else 183
        assert struct.unpack_from("<H", data, 18)[0] == expected, "ELF machine mismatch"
    elif target.startswith("darwin-"):
        assert data[:4] == b"\xcf\xfa\xed\xfe", "Expected 64-bit Mach-O"
        expected = 0x01000007 if target.endswith("x64") else 0x0100000C
        assert struct.unpack_from("<I", data, 4)[0] == expected, "Mach-O CPU mismatch"
    else:
        assert data[:2] == b"MZ", "Expected Windows PE executable"
        pe = struct.unpack_from("<I", data, 60)[0]
        assert data[pe : pe + 4] == b"PE\0\0" and struct.unpack_from("<H", data, pe + 4)[0] == 0x8664


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="Directory containing laymesh_desktop-*.whl files")
    parser.add_argument("--checksums", type=Path, help="Optional SHA256SUMS output path")
    args = parser.parse_args()

    check_windows_runtime = _load_windows_checker()
    project = tomllib.loads((DESKTOP_PY / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    version = project["version"]
    wheels = sorted(args.directory.glob("laymesh_desktop-*.whl"))
    assert wheels, f"No laymesh_desktop wheels found in {args.directory}"

    seen_targets: set[str] = set()
    checksums: list[str] = []

    for wheel in wheels:
        with zipfile.ZipFile(wheel) as z:
            assert z.testzip() is None, f"Corrupted zip: {wheel}"
            names = z.namelist()
            assert len(names) == len(set(names)), f"Duplicate zip entries in {wheel}"
            assert all(
                not n.startswith("/") and ".." not in Path(n).parts and not n.endswith(".pyc")
                for n in names
            ), f"Unsafe or compiled entry in {wheel}"

            manifests = [n for n in names if n.endswith("laymesh_desktop/_vendor/manifest.json")]
            assert len(manifests) == 1, f"Expected 1 manifest.json in {wheel}, got {manifests}"
            vendor = manifests[0].removesuffix("manifest.json")
            manifest = json.loads(z.read(manifests[0]))
            target = manifest["target"]
            assert target not in seen_targets, f"Duplicate wheel for target {target}"
            seen_targets.add(target)

            assert manifest["package"] == "laymesh-desktop"
            assert manifest["version"] == version
            assert wheel.name == f"laymesh_desktop-{version}-py3-none-{manifest['wheel_tag']}.whl"

            exe_rel = vendor + "bin/" + manifest["executable"]
            exe_bytes = z.read(exe_rel)
            assert hashlib.sha256(exe_bytes).hexdigest() == manifest["binary_sha256"]
            verify_binary_header(target, exe_bytes)

            if target.startswith("win-"):
                check_windows_runtime(exe_bytes)
                if b"webview2loader.dll" in exe_bytes.lower():
                    assert vendor + "bin/WebView2Loader.dll" in names, "Missing WebView2Loader.dll in Windows wheel"
                assert vendor + "icons/icon.ico" in names, "Missing icon.ico in Windows wheel"
            else:
                assert z.getinfo(exe_rel).external_attr >> 16 & 0o111, f"Missing +x bit on {exe_rel}"

            assert not any("node_modules" in n for n in names), "node_modules leaked into wheel"

            meta = BytesParser().parsebytes(z.read(f"laymesh_desktop-{version}.dist-info/METADATA"))
            assert meta["Name"] == "laymesh-desktop"
            assert meta["Version"] == version
            assert meta["Requires-Python"] == ">=3.10"
            assert z.read(f"laymesh_desktop-{version}.dist-info/licenses/LICENSE") == (ROOT / "LICENSE").read_bytes()

            wheel_meta = BytesParser().parsebytes(z.read(f"laymesh_desktop-{version}.dist-info/WHEEL"))
            assert wheel_meta["Root-Is-Purelib"] == "false"
            assert wheel_meta["Tag"] == "py3-none-" + manifest["wheel_tag"]

            home_bytes = str(Path.home()).encode()
            for n in names:
                if n.endswith((".py", ".json", ".md")):
                    assert home_bytes not in z.read(n), f"Local home path leaked in {n}"

            installed = sum(i.file_size for i in z.infolist())

        digest = hashlib.sha256(wheel.read_bytes()).hexdigest()
        checksums.append(f"{digest}  {wheel.name}")
        print(
            f"Checked {wheel.name}: wheel {wheel.stat().st_size / 1024**2:.2f} MiB, "
            f"installed {installed / 1024**2:.2f} MiB"
        )

    if args.checksums:
        args.checksums.parent.mkdir(parents=True, exist_ok=True)
        args.checksums.write_text("\n".join(checksums) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
