"""Shared documentation inputs for Python-only build tools."""

import hashlib
import json
import posixpath
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def examples():
    catalog = json.loads((ROOT / "examples/gallery/catalog.json").read_text())
    english = json.loads((ROOT / "examples/gallery/catalog.en.json").read_text())
    curated = {}
    for category in catalog["categories"]:
        group = category["slug"]
        for item in category["items"]:
            name = item["slug"]
            source = item.get("source", f"examples/gallery/{group}/{name}.lay")
            translation = english[group]["items"][name]
            curated[source] = dict(
                group=group,
                slug=name,
                title=[item["title"], translation[0]],
                description=[item["description"], translation[1]],
            )
    for item in json.loads((ROOT / "examples/showcase-list.json").read_text()):
        source = item["source"]
        if source in curated or not (ROOT / source).is_file():
            raise ValueError(f"Invalid or duplicate showcase source: {source}")
        curated[source] = {key: value for key, value in item.items() if key != "source"}

    sources = dict.fromkeys(curated)
    for path in sorted((ROOT / "examples").rglob("*.lay*")):
        if (
            path.suffix not in (".lay", ".laydoc")
            or "output" in path.relative_to(ROOT).parts
        ):
            continue
        if path.suffix == ".laydoc" or "canvas(" in path.read_text():
            sources[path.relative_to(ROOT).as_posix()] = None
    entries = []
    for source in sources:
        path = Path(source)
        name = path.stem.replace("-", " ").title()
        metadata = curated.get(
            source, dict(group="applications", title=[name, name], description=["", ""])
        )
        entries.append(
            dict(
                id=path.relative_to("examples")
                .with_suffix("")
                .as_posix()
                .replace("/", "-"),
                source=source,
                listed=source in curated,
                category=metadata["group"],
                **metadata,
            )
        )
    return entries


def dependencies(source, seen=None):
    if seen is None:
        seen = set()
    if source in seen:
        return sorted(seen)
    seen.add(source)
    p = ROOT / source
    if p.suffix.lower() not in (
        ".lay",
        ".laydoc",
        ".lcss",
        ".css",
        ".py",
        ".ipynb",
        ".svg",
    ):
        return sorted(seen)
    text = p.read_text()
    text = re.sub(r'url\(\s*([^\'"()\s]+)\s*\)', r'url("\1")', text)
    for value in re.findall(
        r"""["']([^"'\n]+\.(?:lay|laydoc|lcss|css|png|jpg|jpeg|tif|tiff|bmp|webp|gif|ico|pnm|pbm|pgm|ppm|pam|tga|svg|mp4|m4a|mp3|wav|json|csv|ttf|otf|ttc|otc)(?:#[^"'\n]*)?)["']""",
        text,
    ):
        value = re.sub(r"(\.(?:ttf|otf|ttc|otc))#[^/]*$", r"\1", value)
        target = posixpath.normpath(posixpath.join(posixpath.dirname(source), value))
        if target.startswith("../") or value.startswith("/"):
            continue
        if (ROOT / target).is_file():
            dependencies(target, seen)
    return sorted(seen)


def fingerprint(files):
    h = hashlib.sha256()
    for f in sorted(set(files)):
        h.update(str(f).encode())
        h.update((ROOT / f).read_bytes())
    return h.hexdigest()


def engine_files():
    # Renderer provenance covers runtime crate sources and build settings. Test
    # fixtures and catalog/benchmark example executables do not ship in the engine.
    # Standalone test
    # fixtures do not change rendered media when their platform paths are corrected.
    return [".cargo/config.toml", "Cargo.lock", "Cargo.toml", "rust-toolchain.toml"] + [
        p.relative_to(ROOT).as_posix()
        for p in sorted((ROOT / "crates").rglob("*"))
        if p.is_file()
        and p.suffix in (".rs", ".toml", ".json")
        and "laymesh-wasm" not in p.parts
        and "tests" not in p.relative_to(ROOT / "crates").parts
        and "examples" not in p.relative_to(ROOT / "crates").parts
    ]
