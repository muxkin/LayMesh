#!/usr/bin/env python3
"""Check bilingual navigation, source links, executable documentation and the portable skill."""
from __future__ import annotations

import argparse
import ast
from collections import Counter
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from urllib.parse import unquote, urlsplit

from api_pages import validate_categories
from doc_examples import BLOCK, ROOT

SKILL = ROOT / ".agents/skills/laymesh"
REGISTRY = ROOT / "crates/laymesh-core/api.json"
FENCE = re.compile(
    r"^[ \t]*(?P<ticks>`{3,}|~{3,})(?P<info>[^\n]*)\n(?P<code>.*?)^[ \t]*(?P=ticks)[ \t]*$",
    re.MULTILINE | re.DOTALL,
)
INLINE_CODE = re.compile(r"(?<!`)(`+)(?!`)(.*?)\1(?!`)", re.S)
LINK = re.compile(r"!?\[(?:[^\]\n]|\\.)*\]\(\s*(?:<([^>]+)>|([^\s)]+))(?:\s+[\"'][^\"']*[\"'])?\s*\)")
# Tokenize call nesting so parameters of an inner constructor aren't attributed to the outer call.
TOKEN = re.compile(
    r'''\#[^\n]*|(?:rf|fr|r|f)?(?:"""[\s\S]*?"""|\'\'\'[\s\S]*?\'\'\'|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*')'''
    r"|[A-Za-z_][A-Za-z_0-9]*|==|!=|<=|>=|[^\s]"
)
BANNED = (
    "本流程的完整源码", "[最小完整源码]", "本页保留原地址",
    "[Minimum complete source]", "This page preserves the original address",
)
REPEATABLE_HEADINGS = {
    "操作流程", "参数", "常见用法", "限制与相关主题",
    "Workflow", "Parameters", "Common usage", "Limits and related topics",
}
DIAGNOSTIC_CODE = re.compile(r'"((?:E|W)_[A-Z0-9_]+)"')
CLI_FLAG = re.compile(r'"(--[a-z][a-z0-9-]*[a-z0-9])"')


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def markdown_pages() -> list[Path]:
    docs = [p for p in sorted((ROOT / "docs").rglob("*.md"))
            if "benchmarks" not in p.relative_to(ROOT / "docs").parts]
    return [ROOT / "README.md", ROOT / "README.en.md", ROOT / "site/README.md",
            ROOT / "site/README.en.md", *docs, *sorted(SKILL.rglob("*.md"))]


def check_navigation() -> list[str]:
    nav = json.loads(read(ROOT / "site/navigation.json"))
    topics = {t["key"]: t for t in nav["topics"]}
    problems = []
    uses = Counter(key for area in nav["areas"] for group in area["groups"] for key in group["pages"])
    for key in sorted(topics.keys() ^ uses.keys()):
        problems.append(f"Topic {key} must be defined and linked in navigation")
    if len(topics) != len(nav["topics"]):
        problems.append("Duplicate topic definition in site/navigation.json")
    registered = {ROOT / f"docs/README.{lang}.md" for lang in ("zh-CN", "en")}
    for key, topic in topics.items():
        if any(len(topic.get(k, [])) != 2 or not all(topic[k]) for k in ("title", "summary")):
            problems.append(f"Missing bilingual title or summary for {key}")
        stem = topic.get("stem", f"docs/topics/{key}")
        for source in topic.get("sources", [stem + ".zh-CN.md", stem + ".en.md"]):
            path = ROOT / source
            registered.add(path)
            if not path.is_file():
                problems.append(f"Missing navigation source {source}")
    for path in markdown_pages():
        if path.is_relative_to(ROOT / "docs") and path not in registered:
            problems.append(f"Orphan documentation page {path.relative_to(ROOT)}")
    return problems


def check_markdown(pages: list[Path]) -> list[str]:
    problems = []
    for page in pages:
        raw_text = read(page)
        prose = FENCE.sub("", raw_text)
        prose = INLINE_CODE.sub("", prose)
        label = page.relative_to(ROOT)
        for match in LINK.finditer(prose):
            target = match[1] or match[2]
            url = urlsplit(target)
            if url.scheme or url.netloc or not url.path:
                continue
            if not (page.parent / unquote(url.path)).exists():
                problems.append(f"{label}: broken local link/image {target}")
        if page.is_relative_to(ROOT / "docs"):
            for heading in re.findall(r"^## [a-z_-]+$", prose, re.M):
                problems.append(f"{label}: use a descriptive heading for {heading}")
            for phrase in BANNED:
                if phrase in prose:
                    problems.append(f"{label}: obsolete wording {phrase}")
            # Detect empty sections and accidentally duplicated headings outside code fences.
            lines = raw_text.splitlines()
            in_fence = False
            seen_headings: dict[str, int] = {}
            for idx, line in enumerate(lines):
                if re.match(r"^[ \t]*(?:`{3,}|~{3,})", line):
                    in_fence = not in_fence
                    continue
                if in_fence:
                    continue
                hm = re.match(r"^(#{1,6})\s+(.+?)\s*$", line)
                if not hm:
                    continue
                level, text = len(hm.group(1)), hm.group(2)
                nxt = idx + 1
                while nxt < len(lines) and (not lines[nxt].strip() or lines[nxt].strip().startswith("<a ")):
                    nxt += 1
                if nxt < len(lines) and not re.match(r"^[ \t]*(?:`{3,}|~{3,})", lines[nxt]):
                    nhm = re.match(r"^(#{1,6})\s+", lines[nxt])
                    if nhm and len(nhm.group(1)) <= level:
                        problems.append(f"{label}:{idx + 1}: empty section {line}")
                if text not in REPEATABLE_HEADINGS and text in seen_headings:
                    problems.append(f"{label}:{idx + 1}: duplicate heading '{text}' (first at line {seen_headings[text]})")
                seen_headings.setdefault(text, idx + 1)
    return problems


def check_diagnostics() -> list[str]:
    problems = []
    codes: set[str] = set()
    for path in sorted((ROOT / "crates").glob("*/src/**/*.rs")):
        codes.update(DIAGNOSTIC_CODE.findall(read(path)))
    for lang in ("zh-CN", "en"):
        doc = ROOT / f"docs/topics/diagnostics.{lang}.md"
        text = read(doc)
        missing = sorted(c for c in codes if f"`{c}`" not in text)
        if missing:
            problems.append(f"{doc.relative_to(ROOT)}: undocumented diagnostic codes: {', '.join(missing)}")
    return problems


def check_python_exports() -> list[str]:
    problems = []
    tree = ast.parse(read(ROOT / "python/laymesh/__init__.py"))
    exports: list[str] = []
    for node in tree.body:
        if isinstance(node, ast.Assign):
            for target in node.targets:
                if isinstance(target, ast.Name) and target.id == "__all__":
                    exports = list(ast.literal_eval(node.value))
    if not exports:
        return ["python/laymesh/__init__.py: missing __all__"]
    for lang in ("zh-CN", "en"):
        doc = ROOT / f"docs/topics/python-reference.{lang}.md"
        text = read(doc)
        missing = [sym for sym in exports if f"`{sym}`" not in text]
        if missing:
            problems.append(f"{doc.relative_to(ROOT)}: undocumented Python exports: {', '.join(missing)}")
    return problems


def check_cli_flags() -> list[str]:
    problems = []
    flags: set[str] = set()
    for path in sorted((ROOT / "crates/laymesh-cli/src").glob("*.rs")):
        flags.update(CLI_FLAG.findall(read(path)))
    for lang in ("zh-CN", "en"):
        doc = ROOT / f"docs/topics/cli.{lang}.md"
        text = read(doc)
        missing = sorted(f for f in flags if f not in text)
        if missing:
            problems.append(f"{doc.relative_to(ROOT)}: undocumented CLI flags: {', '.join(missing)}")
    return problems


def check_registry(registry: dict) -> tuple[set[Path], list[str]]:
    problems = []
    variables = registry["predefinedVariables"]
    enums = {v["value"] for v in variables}
    if len({v["name"] for v in variables}) != len(variables):
        problems.append("Duplicate predefined variable")
    manual = ROOT / "examples/manual"
    sources = set()
    for entry in registry["api"]:
        name = entry["name"]
        if not entry.get("returns") or len(entry["descriptionEn"]) <= 20:
            problems.append(f"{name}: incomplete function metadata")
        elif (entry["returns"].get("zh") == entry.get("description")
              or entry["returns"].get("en") == entry.get("descriptionEn")):
            problems.append(f"{name}: returns description duplicates function description")
        for param in entry["parameters"]:
            if not all(param.get(k) for k in ("type", "description", "descriptionEn")):
                problems.append(f"{name}.{param['name']}: incomplete parameter metadata")
            for value in param.get("values", []):
                if not all(param.get("valueDescriptions", {}).get(value, {}).get(k) for k in ("zh", "en")):
                    problems.append(f"{name}.{param['name']}: missing description of {value}")
                if not param.get("quotedValues") and value not in enums:
                    problems.append(f"{name}.{param['name']}: undeclared enum {value}")
        stem = manual / name.replace(".", "-")
        files = [stem.with_suffix(ext) for ext in (".lay", ".laydoc") if stem.with_suffix(ext).exists()]
        if len(files) != 1:
            problems.append(f"{name}: expected one manual .lay or .laydoc at {stem}")
            continue
        path = files[0]
        sources.add(path)
        # Ignore strings and comments. Method receivers in user code have arbitrary names.
        tokens = [t for t in TOKEN.findall(read(path)) if not t.startswith("#")]
        leaf = name.split(".")[-1]
        is_method = "." in name or name in {"add", "fuse", "step", "animate"}
        if not any(tokens[i:i+2] == [leaf, "("] and (i > 0 and tokens[i-1] == ".") == is_method
                   for i in range(len(tokens))):
            problems.append(f"{path.relative_to(ROOT)} does not call {name}")
    return sources, problems


def keyword_errors(code: str, signature: dict[str, set[str]]) -> list[str]:
    tokens = TOKEN.findall(code)
    stack = []
    errors = []
    for i, token in enumerate(tokens):
        if token in ("(", "{", "["):
            function = tokens[i - 1] if token == "(" and i else None
            stack.append(function if function in signature else None)
        elif token in (")", "}", "]") and stack:
            stack.pop()
        elif token == "=" and stack and stack[-1] and i:
            function = stack[-1]
            name = tokens[i - 1]
            if name.isidentifier() and name not in signature[function]:
                errors.append(f"{function} has no parameter {name}")
    return errors


def check_skill(registry: dict) -> list[str]:
    problems = []
    required = ["SKILL.md", "LICENSE", "scripts/lookup_api.py", "references/api-index.json",
                "references/diagnostics.md", "references/syntax-and-layout.md",
                "references/figures-and-media.md", "references/plotting-recipes.md",
                "references/styling-and-export.md", "evals/cases.json", "scripts/doctor.py",
                "references/topics.json", "evals/check_lookup.py"]
    for name in required:
        if not (SKILL / name).is_file():
            problems.append(f"Missing portable skill file {name}")
    if problems:
        return problems
    cases = json.loads(read(SKILL / "evals/cases.json"))
    if not 6 <= len(cases) <= 8 or len({c["id"] for c in cases}) != len(cases):
        problems.append("Expected 6–8 uniquely identified skill eval cases")
    for case in cases:
        criteria = case.get("acceptance", {})
        if (not case.get("prompt") or not (SKILL / case["template"]).is_file()
                or criteria.get("validate") is not True
                or not isinstance(criteria.get("inspect_equals"), dict)
                or not criteria.get("exports")):
            problems.append(f"Invalid skill eval case {case.get('id')}")
    sig = {e["name"]: {p["name"] for p in e["parameters"]} for e in registry["api"]
           if e["name"] in ("add", "plot", "axis", "text", "canvas")}
    for path in sorted((SKILL / "references").glob("*.md")):
        source = read(path)
        code = [m["code"] for m in FENCE.finditer(source)]
        code += [m[2] for m in INLINE_CODE.finditer(FENCE.sub("", source))]
        for snippet in code:
            problems.extend(f"{path.name}: {e}" for e in keyword_errors(snippet, sig))
    # A user's installation may contain just the skill, with no checkout or extra packages.
    with tempfile.TemporaryDirectory(prefix="laymesh-portable-skill-") as tmp:
        copy = Path(tmp) / "laymesh"
        shutil.copytree(SKILL, copy)
        suite = subprocess.run([sys.executable, "-I", "-S", "-B", str(copy / "evals/check_lookup.py")],
                               cwd=tmp, capture_output=True, text=True, encoding="utf-8")
        if suite.returncode:
            problems.append(f"Portable lookup regression: {suite.stderr.strip()}")
        for args, expected in ((["plot.bar"], "data_width"), (["--search", "shadow"], "shadow"),
                               (["--zh", "--search", "网格"], "axis.grid"),
                               (["axis.grid"], "none, major, both"),
                               (["xlim", "--brief"], "axis.range"),
                               (["grid", "--json", "--limit", "1"], "axis.grid"),
                               (["误差棒", "--examples"], "chart.errorbar("),
                               (["--list", "geometry"], "path"), (["--version"], "laymeshVersion")):
            if expected == "laymeshVersion":
                expected = json.loads(read(copy / "references/api-index.json"))[expected]
            run = subprocess.run([sys.executable, "-I", "-S", "-X", "utf8", str(copy / "scripts/lookup_api.py"), *args],
                                 cwd=tmp, capture_output=True, text=True, encoding="utf-8")
            if run.returncode or expected not in run.stdout:
                problems.append(f"Portable lookup failed for {' '.join(args)}: {run.stderr.strip()}")
    return problems


def external_resource(code: str) -> str | None:
    """Find file reads even in branches that an example's initial data never takes."""
    tokens = [t for t in TOKEN.findall(code) if not t.startswith("#")]
    for i, token in enumerate(tokens):
        if token == "import" and tokens[i + 1:i + 2] == ["{"]:
            return "module import"
        if token == "from" and i + 2 < len(tokens) and tokens[i + 1][:1] in ('"', "'") and tokens[i + 2] == "import":
            # Bundled modules are available in the isolated example directory.
            module = tokens[i + 1][1:-1]
            if not re.fullmatch(r"@laymesh/[a-zA-Z0-9_/-]+(?:\.lay)?", module):
                return "module import"
        if tokens[i + 1:i + 2] == ["("]:
            if token in {"image", "image_fill", "audio", "video", "table", "page"}:
                return token
        if tokens[i + 1:i + 2] != ["="]:
            continue
        if token == "src":
            return token
        if token == "stylesheet":
            # Bundled @laymesh styles resolve from the engine, including an entire list of them.
            tail = tokens[i + 2:]
            values = tail[1:tail.index("]")] if tail[:1] == ["["] and "]" in tail else tail[:1]
            if any(value != "," and not value.startswith(('"@laymesh/', "'@laymesh/")) for value in values):
                return token
        if token in ("font_family", "math_font"):
            tail = tokens[i + 2:]
            values = tail[1:tail.index("]")] if tail[:1] == ["["] and "]" in tail else tail[:1]
            if any(re.search(r"\.(?:ttf|otf|ttc|otc)(?:#.*)?$", value.strip(chr(34) + chr(39)), re.I) for value in values):
                return token
    return None


def validate_examples(binary: Path, pages: list[Path], manual: set[Path]) -> tuple[int, list[str]]:
    if sys.platform == "win32" and not binary.suffix and not binary.is_file():
        binary = binary.with_suffix(".exe")
    if not binary.is_file():
        return 0, [f"LayMesh binary missing: {binary}"]
    problems = []
    paths = set(manual)
    snippets = {}
    templates = {p for p in (SKILL / "examples").rglob("*") if p.suffix in (".lay", ".laydoc")}
    paths.update(templates)
    for page in pages:
        source = read(page)
        for match in BLOCK.finditer(source):
            path = ROOT / match["path"]
            if path.suffix in (".lay", ".laydoc"):
                paths.add(path)
        prose = BLOCK.sub(lambda m: "\n" * m[0].count("\n"), source)
        for match in FENCE.finditer(prose):
            info = match["info"].strip().split()
            if info[:1] not in (["lay"], ["laydoc"]):
                continue
            if info[1:] not in ([], ["fragment"]):
                problems.append(f"{page.name}: unknown LayMesh code fence modifier {info}")
                continue
            label = f"{page.relative_to(ROOT)}:{prose.count(chr(10), 0, match.start()) + 1}"
            if len(info) == 1:
                resource = external_resource(match["code"])
                if resource:
                    problems.append(f"{label}: use a synchronized example for external resource {resource}")
            snippets.setdefault((match["code"], *info), []).append(label)
    checked = 0
    with tempfile.TemporaryDirectory(prefix="laymesh-doc-examples-") as temp:
        directory = Path(temp)
        def validate(path: Path, label: str, fragment: bool = False) -> None:
            nonlocal checked
            run = subprocess.run([str(binary), "validate", str(path), "--warnings", "show"],
                                 capture_output=True, text=True, encoding="utf-8")
            checked += 1
            report = run.stderr + run.stdout
            # Fragments may need declarations from the surrounding text. Parsing precedes evaluation.
            if run.returncode and (not fragment or "E_SYNTAX" in report or not re.search(r"\bE_[A-Z_]+\b", report)):
                problems.append(f"{label}: {report.strip()}")
        for i, (entry, locations) in enumerate(snippets.items()):
            code, lang, *mods = entry
            snippet = directory / f"block-{i}.{lang}"
            snippet.write_text(code, encoding="utf-8")
            validate(snippet, ", ".join(locations), bool(mods))
        for path in sorted(paths):
            validate(path, str(path.relative_to(ROOT)))
        for i, template in enumerate(sorted(templates)):
            output = directory / f"template-{i}.png"
            cmd = [str(binary), "render", str(template), "-o", str(output), "--dpi", "150"]
            if template.suffix == ".laydoc":
                cmd.extend(["--page", "1"])
            run = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8")
            if run.returncode or not output.is_file() or not output.read_bytes().startswith(b"\x89PNG\r\n\x1a\n"):
                problems.append(f"{template.name}: PNG render failed: {run.stderr.strip()}")
    return checked, problems


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--validate-examples", action="store_true", help="Run the native CLI on programs and fragments")
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release" / ("laymesh.exe" if sys.platform == "win32" else "laymesh"))
    args = parser.parse_args()
    pages = markdown_pages()
    registry = json.loads(read(REGISTRY))
    validate_categories(registry["api"])
    sources, problems = check_registry(registry)
    problems.extend(check_navigation())
    problems.extend(check_markdown(pages))
    problems.extend(check_diagnostics())
    problems.extend(check_python_exports())
    problems.extend(check_cli_flags())
    problems.extend(check_skill(registry))
    checked = 0
    if args.validate_examples:
        checked, failures = validate_examples(args.binary.resolve(), pages, sources)
        problems.extend(failures)
    if problems:
        raise SystemExit("Documentation checks failed:\n" + "\n".join(f"- {p}" for p in problems))
    print(f"Checked {len(pages)} Markdown files, {len(sources)} API examples and the portable skill"
          + (f"; validated {checked} programs/fragments and rendered all skill templates" if checked else ""))


if __name__ == "__main__":
    main()
