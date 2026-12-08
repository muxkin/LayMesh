#!/usr/bin/env python3
"""Standalone API lookup CLI for the LayMesh Agent Skill.

Usage:
  python3 lookup_api.py <symbol>           Exact or fuzzy lookup of a function, CSS property, or type
  python3 lookup_api.py --search <query>   Search across all APIs, parameters, CSS properties, and types
  python3 lookup_api.py --list [kind]      List symbols (kind: api | css | geometry | values | vars)
  python3 lookup_api.py --zh <symbol>      Show Chinese descriptions when available
"""
from __future__ import annotations

import argparse
import difflib
import json
import sys
from pathlib import Path

INDEX_PATH = Path(__file__).resolve().parents[1] / "references" / "api-index.json"


def load_index() -> dict:
    if not INDEX_PATH.is_file():
        raise SystemExit(f"API index not found: {INDEX_PATH}")
    return json.loads(INDEX_PATH.read_text(encoding="utf-8"))


def format_api(entry: dict, zh: bool = False) -> str:
    desc = (entry.get("descZh") if zh else entry.get("desc")) or entry.get("desc", "")
    lines = [f"## {entry['name']}", desc]
    if entry.get("returns") and entry["returns"] != desc:
        lines.append(f"Returns: {entry['returns']}")
    if entry.get("positional"):
        lines.append("Positional: " + ", ".join(entry["positional"]))
    if entry.get("required"):
        lines.append("Required: " + ", ".join(entry["required"]))
    params = entry.get("parameters", [])
    if params:
        lines.append("\nParameters:")
        for p in params:
            parts = [f"  - `{p['name']}` ({p.get('type', 'value')})"]
            if p.get("unit"):
                parts.append(f"[unit: {p['unit']}]")
            if "default" in p:
                parts.append(f"[default: {p['default']}]")
            if p.get("values"):
                vals = ", ".join(str(v) for v in p["values"])
                parts.append(f"[choices: {vals}]")
            pdesc = (p.get("descZh") if zh else p.get("desc")) or p.get("desc", "")
            lines.append(" ".join(parts) + (f": {pdesc}" if pdesc else ""))
    return "\n".join(lines)


def format_css(prop: dict, zh: bool = False) -> str:
    desc = (prop.get("descZh") if zh else prop.get("desc")) or prop.get("desc", "")
    meta = [f"type: {prop.get('type', 'value')}"]
    if prop.get("unit"):
        meta.append(f"unit: {prop['unit']}")
    if "default" in prop:
        meta.append(f"default: {prop['default']}")
    if prop.get("values"):
        meta.append("choices: " + ", ".join(prop["values"]))
    return f"## CSS `{prop['name']}` ({'; '.join(meta)})\n{desc}"


def format_type(kind: str, name: str, info: dict) -> str:
    lines = [f"## {kind} `{name}`", info.get("desc", "")]
    if info.get("members"):
        lines.append("Members: " + ", ".join(f"{k}: {v}" for k, v in info["members"].items()))
    if info.get("methods"):
        lines.append("Methods: " + ", ".join(f"{k}(): {v}" for k, v in info["methods"].items()))
    if info.get("index"):
        lines.append(f"Index: [i] -> {info['index']}")
    return "\n".join(lines)


def suggest(data: dict, query: str) -> None:
    names = {entry["name"] for kind in ("api", "cssProperties", "predefinedVariables") for entry in data[kind]}
    names.update(data["geometryTypes"])
    names.update(data["valueTypes"])
    candidates = difflib.get_close_matches(query, sorted(names))
    if candidates:
        print("Closest symbols: " + ", ".join(candidates), file=sys.stderr)


def main() -> None:
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    parser = argparse.ArgumentParser(description="Look up LayMesh API signatures and CSS properties.")
    parser.add_argument("symbol", nargs="?", help="Exact or partial symbol name (e.g. plot.bar, axis, box-shadow)")
    parser.add_argument("--search", "-s", metavar="QUERY", help="Full-text search across names, params, and descriptions")
    parser.add_argument("--list", "-l", nargs="?", const="api", choices=["api", "css", "geometry", "values", "vars"], help="List symbols by category")
    parser.add_argument("--zh", action="store_true", help="Prefer Chinese descriptions")
    parser.add_argument("--version", action="store_true", help="Print the LayMesh version of the bundled index")
    args = parser.parse_args()

    data = load_index()

    if args.version:
        print(data["laymeshVersion"])
        return

    if args.list:
        if args.list == "api":
            print("\n".join(e["name"] for e in data["api"]))
        elif args.list == "css":
            print("\n".join(p["name"] for p in data["cssProperties"]))
        elif args.list == "geometry":
            print("\n".join(data["geometryTypes"].keys()))
        elif args.list == "values":
            print("\n".join(data["valueTypes"].keys()))
        elif args.list == "vars":
            print("\n".join(f"{v['name']} = {json.dumps(v['value'])}" for v in data["predefinedVariables"]))
        return

    if args.search:
        q = args.search.lower()
        hits = []
        for e in data["api"]:
            hay = (e["name"] + " " + e["desc"] + " " + e.get("descZh", "") + " " + " ".join(p["name"] for p in e["parameters"])).lower()
            if q in hay:
                hits.append(("api", e["name"], e["descZh" if args.zh else "desc"]))
        for p in data["cssProperties"]:
            hay = (p["name"] + " " + p["desc"] + " " + p.get("descZh", "")).lower()
            if q in hay:
                hits.append(("css", p["name"], p["descZh" if args.zh else "desc"]))
        for kind, collection in (("geometry", "geometryTypes"), ("value", "valueTypes")):
            for name, info in data[collection].items():
                terms = [name, info["desc"], *info.get("members", {}), *info.get("methods", {})]
                if q in " ".join(terms).lower():
                    hits.append((kind, name, info["desc"]))
        for variable in data["predefinedVariables"]:
            if q in variable["name"].lower():
                hits.append(("variable", variable["name"], str(variable["value"])))
        if not hits:
            print(f"No matches for '{args.search}'.", file=sys.stderr)
            suggest(data, args.search)
            raise SystemExit(1)
        for kind, name, desc in hits[:30]:
            print(f"[{kind}] {name}: {desc[:110]}")
        if len(hits) > 30:
            print(f"... ({len(hits) - 30} more matches)")
        return

    if not args.symbol:
        parser.print_help()
        raise SystemExit(2)

    target = args.symbol.strip()
    lower = target.lower()

    # 1. Exact match
    for e in data["api"]:
        if e["name"].lower() == lower:
            print(format_api(e, args.zh))
            return
    for p in data["cssProperties"]:
        if p["name"].lower() == lower:
            print(format_css(p, args.zh))
            return
    for name, info in data["geometryTypes"].items():
        if name.lower() == lower:
            print(format_type("Geometry type", name, info))
            return
    for name, info in data["valueTypes"].items():
        if name.lower() == lower:
            print(format_type("Value type", name, info))
            return
    for v in data["predefinedVariables"]:
        if v["name"].lower() == lower:
            print(f"Predefined string variable `{v['name']}` = {json.dumps(v['value'])}")
            return

    # 2. Substring fallback on symbol names
    matches = [e for e in data["api"] if lower in e["name"].lower()]
    if len(matches) == 1:
        print(format_api(matches[0], args.zh))
        return
    if matches:
        print("Multiple matching APIs:")
        for e in matches[:15]:
            print(f"  - {e['name']}: {e['descZh' if args.zh else 'desc'][:90]}")
        return

    css_matches = [p for p in data["cssProperties"] if lower in p["name"].lower()]
    if len(css_matches) == 1:
        print(format_css(css_matches[0], args.zh))
        return
    if css_matches:
        print("Multiple matching CSS properties:")
        for p in css_matches[:15]:
            print(f"  - {p['name']}: {p['descZh' if args.zh else 'desc'][:90]}")
        return

    suggest(data, target)
    print(f"Unknown symbol '{target}'. Try: python3 lookup_api.py --search {target}", file=sys.stderr)
    raise SystemExit(1)


if __name__ == "__main__":
    main()
