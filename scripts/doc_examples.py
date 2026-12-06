"""The shared Markdown marker grammar for the synchronizer and static site."""

import os
import re
from pathlib import Path

from site_support import ROOT, dependencies

# Stop at another opener so a legacy single marker cannot consume a later block.
OPEN = r"<!-- (?P<kind>example|source):(?P<path>[^\s>]+)(?P<mods>(?: (?:collapse|static))*) -->"
BLOCK = re.compile(
    OPEN + r"\n(?:(?!<!-- (?:example|source):).)*?<!-- /(?P=kind) -->", re.S
)
SINGLE = re.compile(OPEN)
FONT_SUFFIXES = {".ttf", ".otf", ".ttc", ".otc", ".woff", ".woff2"}


def github_block(match, document, media):
    source = match["path"]
    path = ROOT / source
    english = document.name.endswith(".en.md")
    relative = lambda name: Path(
        os.path.relpath(ROOT / name, document.parent)
    ).as_posix()
    content = path.read_text(encoding="utf-8")
    ticks = max([2, *(len(run) for run in re.findall(r"`+", content))]) + 1
    fence = "`" * ticks
    body = content if content.endswith("\n") else content + "\n"
    code = f"{fence}{path.suffix[1:]}\n{body}{fence}"
    if "collapse" in match["mods"]:
        n = len(content.splitlines())
        label = f"Full source ({n} lines)" if english else f"完整源码（{n} 行）"
        code = f"<details><summary>{label}</summary>\n\n{code}\n\n</details>"
    parts = [match[0].split("-->", 1)[0] + "-->", code]
    if match["kind"] == "example":
        variants = media[source]["variants"]
        preview = min(variants, key=lambda v: abs(v["width"] - 960))["file"]
        alt = f"{path.name} preview" if english else f"{path.name} 渲染结果"
        parts.append(f"![{alt}]({relative(preview)})")
    files = [
        f
        for f in dependencies(source)
        if f != source and Path(f).suffix.lower() not in FONT_SUFFIXES
    ]
    sibling = path.with_suffix(".py")
    if match["kind"] == "example" and sibling.is_file():
        files.append(sibling.relative_to(ROOT).as_posix())
    label = "Source" if english else "源码"
    links = f"{label} · [{path.name}]({relative(source)})"
    if files:
        label = "Dependencies" if english else "依赖"
        links += (
            " · "
            + label
            + " · "
            + ", ".join(f"[{Path(f).name}]({relative(f)})" for f in files)
        )
    parts += [links, f"<!-- /{match['kind']} -->"]
    return "\n\n".join(parts)
