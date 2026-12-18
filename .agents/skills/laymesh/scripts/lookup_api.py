#!/usr/bin/env python3
"""Standalone API lookup CLI for the LayMesh Agent Skill.

Usage:
  python3 lookup_api.py <symbol>           Look up a symbol, parameter path, or task (axis.grid, 网格, xlim)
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


def format_parameter(name, p, zh):
    parts = [f"- `{name}` ({p.get('type', 'value')})"]
    if p.get("unit"):
        parts.append(f"[unit: {p['unit']}]")
    if "default" in p:
        parts.append(f"[default: {p['default']}]")
    if p.get("values"):
        vals = ", ".join(str(v) for v in p["values"])
        parts.append(f"[choices: {vals}]")
    pdesc = (p.get("descZh") if zh else p.get("desc")) or p.get("desc", "")
    return " ".join(parts) + (f": {pdesc}" if pdesc else "")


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
        lines.extend("  " + format_parameter(p["name"], p, zh) for p in params)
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
    parser.add_argument("--json", action="store_true", help="Return structured lookup results")
    parser.add_argument("--brief", action="store_true", help="Omit full function signatures and usage")
    parser.add_argument("--examples", action="store_true", help="Include associated template source")
    parser.add_argument("--limit", type=int, default=12, help="Maximum ranked matches")
    parser.add_argument("--engine-version", help="Compare the target engine version with the index")
    args = parser.parse_args()
    if args.limit < 1:
        parser.error("--limit must be positive")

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

    query = (args.search or args.symbol or "").strip()
    if not query:
        parser.error("Provide a symbol or search query")
    topics = json.loads(INDEX_PATH.with_name("topics.json").read_text(encoding="utf-8"))
    matches, topic = lookup(data, topics, query, bool(args.search))
    if not matches:
        names = sorted({name for _, name, _ in entries(data)})
        suggestions = difflib.get_close_matches(query, names)
        if args.json:
            print(json.dumps({"results": [], "suggestions": suggestions}))
        else:
            print(f"Unknown symbol '{query}'. Closest: {', '.join(suggestions)}", file=sys.stderr)
        raise SystemExit(1)

    result = {"indexVersion": data["laymeshVersion"], "results": [], "total": len(matches)}
    if args.engine_version:
        result["engineVersion"] = args.engine_version
        result["compatibility"] = ("Version mismatch" if args.engine_version != data["laymeshVersion"]
                                   else "Matching version") + ". Per-feature support unknown. Validate with the target engine."
    for kind, name, info in matches[:args.limit]:
        item = {"kind": kind, "name": name, "description": description(info, args.zh)}
        if kind == "parameter":
            item["owner"] = name.rsplit(".", 1)[0]
            if args.brief:
                item.update({k: info[k] for k in ("type", "default", "values", "unit") if k in info})
        if args.json and not args.brief:
            item["details"] = info
        result["results"].append(item)
    if topic:
        if topic.get("note"):
            result["note"] = topic.get("noteZh", topic["note"]) if args.zh else topic["note"]
        if not args.brief and topic.get("usage"):
            result["usage"] = topic["usage"]
        examples = ["examples/" + stem + ".lay" for stem in topic.get("examples", [])]
        if examples:
            result["examples"] = examples
            if args.examples:
                result["sources"] = {p: (INDEX_PATH.parents[1] / p).read_text(encoding="utf-8") for p in examples}
    if args.json:
        print(json.dumps(result, ensure_ascii=False))
        return
    if "compatibility" in result:
        print(f"Engine {args.engine_version}, index {data['laymeshVersion']}: {result['compatibility']}")
    for kind, name, info in matches[:args.limit]:
        if kind == "parameter":
            print(format_parameter(name, info, args.zh))
        elif args.brief or args.search or len(matches) > 1:
            print(f"[{kind}] {name}: {description(info, args.zh)[:110]}")
        elif kind == "api":
            print(format_api(info, args.zh))
        elif kind == "css":
            print(format_css(info, args.zh))
        elif kind == "variable":
            print(f"Predefined string variable `{name}` = {json.dumps(info['value'])}")
        else:
            print(format_type(kind, name, info))
    if len(matches) > args.limit:
        print(f"... ({len(matches) - args.limit} more matches)")
    if "note" in result:
        print(result["note"])
    if "usage" in result:
        print("Usage:", result["usage"])
    if "examples" in result:
        print("Examples:", ", ".join(result["examples"]))
    for path, source in result.get("sources", {}).items():
        print(f"\n# {path}\n{source}")


def description(info, zh):
    return (zh and info.get("descZh")) or info.get("desc") or str(info.get("value", ""))


def entries(data):
    for api in data["api"]:
        yield "api", api["name"], api
        for p in api["parameters"]:
            yield "parameter", api["name"] + "." + p["name"], p
    for kind, key in (("css", "cssProperties"), ("variable", "predefinedVariables")):
        for entry in data[key]:
            yield kind, entry["name"], entry
    for kind, key in (("geometry", "geometryTypes"), ("value", "valueTypes")):
        for name, info in data[key].items():
            yield kind, name, info


def normalize(term):
    return "".join(term.casefold().split()).replace("_", "").replace("-", "")


def related_topic(topics, name):
    # Prefer a dedicated recipe over incidental use in a different one.
    for topic in topics:
        if name == topic["targets"][0]:
            return topic
    if "." in name or "-" in name:
        return next((t for t in topics if name in t["targets"]), None)
    return None


def lookup(data, topics, query, search=False):
    q = normalize(query)
    alias = next((t for t in topics if any(normalize(a) == q for a in t["aliases"])), None)
    targets = alias["targets"] if alias else []
    ranked = []
    for kind, name, info in entries(data):
        raw = name.casefold()
        leaf = info["name"] if kind == "parameter" else name
        if raw == query.casefold():
            if not search:
                topic = alias or related_topic(topics, name)
                return [(kind, name, info)], topic
            score = 1000
        elif name in targets:
            score = 900 - targets.index(name)
        elif (alias and not search) or not q:
            continue
        elif kind == "parameter" and "." not in q and leaf.casefold() == query.casefold():
            score = 800
        elif normalize(leaf) == q or normalize(name) == q:
            score = 700
        elif normalize(leaf).startswith(q):
            score = 600
        elif q in normalize(leaf) or (kind == "parameter" and "." in q and q in normalize(name)):
            score = 500
        elif any(q in normalize(term) for term in (description(info, False), description(info, True),
                                                  *info.get("members", {}), *info.get("methods", {}))):
            score = 400
        else:
            continue
        ranked.append((score, (kind, name, info)))
    ranked.sort(key=lambda row: -row[0])
    hits = [entry for _, entry in ranked]
    if not alias and hits and ranked[0][0] >= 700:
        alias = related_topic(topics, hits[0][1])
    return hits, alias


if __name__ == "__main__":
    main()
