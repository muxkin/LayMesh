#!/usr/bin/env python3
"""Build the bilingual, GitHub-readable gallery from the curated catalogs."""
import argparse
import json
from pathlib import Path

from site_support import ROOT

EXAMPLE_DIR = ROOT / "examples"
DOCS = ROOT / "docs/gallery"
SITE = "https://muxkin.github.io/LayMesh/"
EXTRA_GROUPS = {
    "notebook": (
        ["Notebook 与 Matplotlib", "Notebook and Matplotlib"],
        ["查看 Python 生成的图形如何连同素材保存为可独立运行的 Lay 文件。",
         "See how Python figures and their assets become independently renderable Lay pages."],
    ),
    "comprehensive": (
        ["综合应用", "Complete applications"],
        ["从组件、照片和数据出发，组合双栏图版、局部放大图、示意图和组会幻灯片。",
         "Combine components, images and data into journal figures, enlarged details, diagrams and meeting slides."],
    ),
}


def read_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def collections(language):
    english = language == "en"
    locale = int(english)
    catalog = read_json(EXAMPLE_DIR / "gallery/catalog.json")
    translation = read_json(EXAMPLE_DIR / "gallery/catalog.en.json")
    groups = {}
    for group in catalog["categories"]:
        slug = group["slug"]
        labels = translation[slug] if english else group
        entries = []
        for item in group["items"]:
            key = item["slug"]
            title, description = translation[slug]["items"][key] if english else (
                item["title"], item["description"])
            entries.append({
                "slug": key, "title": title, "description": description,
                "section": labels["groups"][item["group"]] if english else item["group"],
                "source": item.get("source", f"examples/gallery/{slug}/{key}.lay"),
            })
        groups[slug] = (labels["title"], labels["intro"], entries)

    showcase = read_json(EXAMPLE_DIR / "showcase-list.json")
    for slug, (titles, intros) in EXTRA_GROUPS.items():
        groups[slug] = (titles[locale], intros[locale], [])
    for item in showcase:
        groups[item["group"]][2].append({
            "slug": item["slug"], "title": item["title"][locale],
            "description": item["description"][locale], "source": item["source"],
        })
    return groups


def render_collection(group, language, media):
    en = language == "en"
    title, intro, entries = group
    reproduce = (
        "Open an example to edit it in the browser. To reproduce it locally, keep the "
        "source and its relative assets together and run `laymesh render SOURCE -o figure.pdf`."
        if en else
        "点击「在线编辑」可修改示例。在本地保留源文件与依赖的相对路径，运行 "
        "`laymesh render 源文件 -o figure.pdf` 即可导出。"
    )
    if any(Path(entry["source"]).suffix == ".laydoc" for entry in entries):
        reproduce += (" For a single document page, add `--page 1`."
                      if en else " 导出多页文档中的一页时，加上 `--page 1`。")
    lines = [f"# {title}", "", intro, "", reproduce, ""]
    last_section = None
    anchors = set()
    for entry in entries:
        slug, source = entry["slug"], entry["source"]
        if slug in anchors:
            raise ValueError(f"Duplicate gallery anchor {slug} in {title}")
        anchors.add(slug)
        section = entry.get("section")
        if section and section != last_section:
            lines += [f"## {section}", ""]
        last_section = section
        variant = next(v for v in media[source]["variants"] if v["width"] == 960)
        page_id = Path(source).relative_to("examples").with_suffix("").as_posix().replace("/", "-")
        editor = SITE + ("en/" if en else "") + f"examples/{page_id}.html"
        name = entry["title"]
        lines += [
            f'<a id="{slug}"></a>', "", f"### {name}", "", entry["description"], "",
            f"![{name}](../../{variant['file']})", "",
            f"[{'Source' if en else '源码'}](../../{source}) · "
            f"[{'Open in editor' if en else '在线编辑'}]({editor})", "",
        ]
    lines += [f"[{'Gallery index' if en else '画廊目录'}](README.{language}.md)", ""]
    return "\n".join(lines)


def render_index(groups, language):
    en = language == "en"
    title = "Example gallery" if en else "示例画廊"
    intro = ("Browse the examples by task. Each collection pairs rendered figures with source files and a live editor."
             if en else "按任务浏览示例。每个分类页都提供渲染图、源文件和在线编辑入口。")
    lines = [f"# {title}", "", intro, ""]
    for slug, (name, description, _) in groups.items():
        lines += [f"- [{name}]({slug}.{language}.md) — {description}"]
    lines += ["", "<!-- gallery:examples -->", ""]
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="Report stale gallery pages")
    args = parser.parse_args()
    media = read_json(ROOT / "site/media/manifest.json")["items"]
    expected = {}
    for language in ("zh-CN", "en"):
        groups = collections(language)
        expected[DOCS / f"README.{language}.md"] = render_index(groups, language)
        for slug, collection in groups.items():
            expected[DOCS / f"{slug}.{language}.md"] = render_collection(collection, language, media)
    if args.check:
        stale = [str(path.relative_to(ROOT)) for path, expected_text in expected.items()
                 if not path.is_file() or path.read_text(encoding="utf-8") != expected_text]
        if stale:
            raise SystemExit("Run scripts/build-gallery-docs.py to update:\n" + "\n".join(stale))
    else:
        for path, content in expected.items():
            path.write_text(content, encoding="utf-8")
    print(f"{'Checked' if args.check else 'Wrote'} {len(expected)} curated gallery pages")


if __name__ == "__main__":
    main()
