#!/usr/bin/env python3
"""Sync the compact standalone API index inside .agents/skills/laymesh/ from crates/laymesh-core/api.json."""
from __future__ import annotations

import argparse
import json
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "crates/laymesh-core/api.json"
REFERENCES = ROOT / ".agents/skills/laymesh/references"


def build_index() -> dict:
    raw = json.loads(SOURCE.read_text(encoding="utf-8"))
    with (ROOT / "Cargo.toml").open("rb") as config:
        version = tomllib.load(config)["workspace"]["package"]["version"]

    api_entries = []
    for entry in raw.get("api", []):
        params = []
        for p in entry.get("parameters", []):
            item: dict = {
                "name": p["name"],
                "type": p.get("type", "value"),
            }
            if p.get("unit") and p["unit"] != "none":
                item["unit"] = p["unit"]
            if "default" in p:
                item["default"] = p["default"]
            elif "defaultFrom" in p:
                item["default"] = f"inherits {p['defaultFrom']}"
            if p.get("values"):
                item["values"] = p["values"]
            item["desc"] = p.get("descriptionEn") or p.get("description", "")
            item["descZh"] = p.get("description", "")
            params.append(item)

        rec: dict = {
            "name": entry["name"],
            "desc": entry.get("descriptionEn") or entry.get("description", ""),
            "descZh": entry.get("description", ""),
            "returns": entry.get("returns", {}).get("en", ""),
            "parameters": params,
        }
        if entry.get("positional"):
            rec["positional"] = entry["positional"]
        if entry.get("required"):
            rec["required"] = entry["required"]
        api_entries.append(rec)

    css_entries = []
    for prop in raw.get("cssProperties", []):
        item = {
            "name": prop["name"],
            "type": prop.get("type", "value"),
            "desc": prop.get("descriptionEn") or prop.get("description", ""),
            "descZh": prop.get("description", ""),
        }
        if prop.get("unit") and prop["unit"] != "none":
            item["unit"] = prop["unit"]
        if prop.get("values"):
            item["values"] = prop["values"]
        if "default" in prop:
            item["default"] = prop["default"]
        elif "defaultFrom" in prop:
            item["default"] = f"inherits {prop['defaultFrom']}"
        css_entries.append(item)

    geometry_types = {}
    for name, info in raw.get("geometryTypes", {}).items():
        geometry_types[name] = {
            "desc": info.get("descriptionEn") or info.get("description", ""),
            "members": info.get("members", {}),
            "methods": info.get("methods", {}),
            **({"index": info["index"]} if info.get("index") else {}),
        }

    value_types = {}
    for name, info in raw.get("valueTypes", {}).items():
        value_types[name] = {
            "desc": info.get("descriptionEn") or info.get("description", ""),
            "members": info.get("members", {}),
            "methods": info.get("methods", {}),
            **({"index": info["index"]} if info.get("index") else {}),
        }

    predefined = [
        {"name": v["name"], "value": v["value"]}
        for v in raw.get("predefinedVariables", [])
    ]

    return {
        "laymeshVersion": version,
        "api": api_entries,
        "cssProperties": css_entries,
        "geometryTypes": geometry_types,
        "valueTypes": value_types,
        "predefinedVariables": predefined,
    }


# Select a characteristic message where a diagnostic has several call sites.
# The message itself comes from the engine so changed wording is visible in CI.
SAMPLES = {
    "E_STATEMENT": ("engine.rs", "独立语句", "Assign material to a name or place it on a page."),
    "E_ARG": ("engine.rs", "不支持参数", "Look up the constructor or method before choosing its arguments."),
    "E_PLOT": ("engine.rs", "已经放置", "Add layers and the legend before placing the plot."),
    "E_GROUP": ("geometry.rs", "组合放置后不能修改", "Add all children before placing the group."),
    "E_UNIT": ("engine.rs", "无单位数值", "Separate numeric data values from physical lengths."),
    "E_ASSET": ("assets.rs", "图片像素数", "Check the image dimensions and source file."),
    "E_NAME": ("engine.rs", "未知名称", "Check spelling, declaration order and module scope."),
    "E_CALL": ("engine.rs", "未知构造器", "Check the callable name and owning object."),
    "E_DOCUMENT": ("document.rs", "入口需要", "Use a document in a .laydoc and add pages with relative sources."),
    "E_ANCHOR": ("geometry.rs", "target 需要", "Pass an anchor from the container or a placed instance."),
    "E_INDEX": ("collections.rs", "索引超出范围", "Check zero-based or negative indices against the collection size."),
    "W_TEXT_OVERFLOW": ("text.rs", "文字宽度溢出", "Inspect measured overflow. The original content, font size and frame are preserved."),
    "W_PLOT_LAYOUT": ("plot/decorations.rs", "图例超出", "Make room for the legend or shorten its labels."),
    "W_FONT": ("text.rs", "公式缺少字形", "Choose a math font that covers the reported code point."),
}


def diagnostics() -> str:
    lines = [
        "# Compiler diagnostics",
        "",
        "Representative messages from the LayMesh engine. Braces mark values inserted at runtime.",
        "",
        "| Code | Example message | What to check |",
        "| --- | --- | --- |",
    ]
    for code, (filename, selector, advice) in SAMPLES.items():
        source = (ROOT / "crates/laymesh-core/src" / filename).read_text(encoding="utf-8")
        # Text shaping routes warnings through warn(), which supplies W_FONT.
        if code == "W_FONT":
            if 'Diagnostic::new("W_FONT", s, file, loc)' not in source:
                raise ValueError("W_FONT diagnostic helper changed")
            pattern = r'warn\(\s*w,\s*format!\(\s*"([^"\n]+)"'
        else:
            pattern = rf'"{code}",\s*(?:format!\(\s*)?"([^"\n]+)"'
        message = next((m for m in re.findall(pattern, source) if selector in m), None)
        if message is None:
            raise ValueError(f"No matching {code} diagnostic in {filename}")
        lines.append(f"| `{code}` | {message} | {advice} |")
    return "\n".join(lines) + "\n"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Fail on stale bundled references")
    args = parser.parse_args()
    payloads = {
        "api-index.json": json.dumps(build_index(), ensure_ascii=False, separators=(",", ":")) + "\n",
        "diagnostics.md": diagnostics(),
    }
    for name, content in payloads.items():
        path = REFERENCES / name
        if args.check:
            if not path.is_file() or path.read_text(encoding="utf-8") != content:
                raise SystemExit(f"Stale {name}: run python scripts/sync-skill-api.py")
        else:
            path.write_text(content, encoding="utf-8")
    print("Skill API index and diagnostics OK")


if __name__ == "__main__":
    main()
