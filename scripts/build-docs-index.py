#!/usr/bin/env python3
"""Write the bilingual GitHub documentation directories from navigation metadata."""

import argparse
import json
import posixpath
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    navigation = json.loads((ROOT / "site/navigation.json").read_text())
    topics = {t["key"]: t for t in navigation["topics"]}
    for i, lang in enumerate(("zh-CN", "en")):
        lines = [
            "# " + ["LayMesh 文档", "LayMesh documentation"][i],
            "",
            ["[English](README.en.md)", "[中文](README.zh-CN.md)"][i],
            "",
        ]
        for area in navigation["areas"]:
            lines.extend(["## " + area["title"][i], "", area["intro"][i], ""])
            for group in area["groups"]:
                lines.extend(["### " + group["title"][i], ""])
                for key in group["pages"]:
                    topic = topics[key]
                    source = (
                        topic["sources"][i]
                        if "sources" in topic
                        else topic.get("stem", "docs/topics/" + key)
                        + "."
                        + lang
                        + ".md"
                    )
                    link = posixpath.relpath(source, "docs")
                    lines.append(
                        f"- [{topic['title'][i]}]({link}) — {topic['summary'][i]}"
                    )
                lines.append("")
        path = ROOT / f"docs/README.{lang}.md"
        content = "\n".join(lines)
        if args.check:
            if path.read_text() != content:
                raise SystemExit(f"Stale documentation directory: {path}")
        else:
            path.write_text(content)
    print(
        f"{'Checked' if args.check else 'Generated'} two directories with {len(topics)} entries"
    )


if __name__ == "__main__":
    main()
