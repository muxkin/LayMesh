#!/usr/bin/env python3
"""Build bilingual static docs and live Rust/WASM examples without Node.js."""

from __future__ import annotations

import argparse
import hashlib
import html
import importlib.util
import json
import posixpath
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import api_pages
import page_fonts
import visual_catalogs
from doc_examples import BLOCK, SINGLE
from doc_urls import DATA as REDIRECT_DATA
from doc_urls import check_urls, published_urls, verify_url, write_redirects
from jinja2 import Environment, FileSystemLoader, select_autoescape
from markdown_it import MarkdownIt
from site_support import ROOT, dependencies, examples

OUT = ROOT / "site/dist"
ENV = Environment(
    loader=FileSystemLoader(ROOT / "site/templates"), autoescape=select_autoescape()
)
NAV = json.loads((ROOT / "site/navigation.json").read_text())
API_REGISTRY = json.loads((ROOT / "crates/laymesh-core/api.json").read_text())
API_BY_NAME = {entry["name"]: entry for entry in API_REGISTRY["api"]}
CMAPS_REGISTRY = json.loads((ROOT / "crates/laymesh-core/cmaps.json").read_text())
EXAMPLES = examples()
EX = {e["source"]: e for e in EXAMPLES}
PAGES = []
BY_KEY = {}
BY_SOURCE = {}
MEDIA = json.loads((ROOT / "site/media/manifest.json").read_text())
STYLESHEET_VERSIONS = {
    name: hashlib.sha256((ROOT / "site" / name).read_bytes()).hexdigest()[:16]
    for name in ["styles.css", "live/presentation.css"]
}


def relative(page, target):
    return posixpath.relpath(str(target), posixpath.dirname(page["output"]) or ".")


def asset(page, name):
    url = relative(page, "site/" + name)
    return (
        url + "?v=" + STYLESHEET_VERSIONS[name] if name in STYLESHEET_VERSIONS else url
    )


def output_name(source, en):
    if source == "README.md":
        return "index.html"
    if source == "README.en.md":
        return "en/index.html"
    if source == "docs/README.zh-CN.md":
        return "docs/index.html"
    if source == "docs/gallery/README.zh-CN.md":
        return "docs/gallery/index.html"
    name = (
        source.replace(".en.md", ".html")
        .replace(".md", ".html")
        .replace("README.html", "index.html")
    )
    return ("en/" if en else "") + name


def register(page):
    PAGES.append(page)
    BY_KEY[(page["key"], page["lang"])] = page
    BY_SOURCE[page.get("source", page["key"] + page["lang"])] = page


def paired(key, stem, titles, **extra):
    sources = stem if isinstance(stem, list) else [stem + ".zh-CN.md", stem + ".en.md"]
    for i, lang in enumerate(["zh-CN", "en"]):
        source = sources[i]
        if not (ROOT / source).is_file():
            continue
        register(
            dict(
                key=key,
                source=source,
                lang=lang,
                title=titles[i],
                output=output_name(source, i == 1),
                **extra,
            )
        )


def discover():
    api_pages.validate_categories(API_REGISTRY["api"])
    paired("home", ["README.md", "README.en.md"], ["首页", "Home"], kind="home")
    topics = {topic["key"]: topic for topic in NAV["topics"]}
    for area in NAV["areas"]:
        for i, lang in enumerate(("zh-CN", "en")):
            stem = "docs/sections/" + area["key"]
            register(
                dict(
                    key=area["key"],
                    lang=lang,
                    title=area["title"][i],
                    output=output_name(stem + "." + lang + ".md", i == 1),
                    area=area["key"],
                    kind="section",
                    summary=area["intro"][i],
                )
            )
        for group in area["groups"]:
            for key in group["pages"]:
                topic = topics[key]
                stem = topic.get("sources") or topic.get("stem", "docs/topics/" + key)
                paired(
                    key,
                    stem,
                    topic["title"],
                    area=area["key"],
                    group=group["key"],
                    summary=topic["summary"],
                )
    for doc in sorted((ROOT / "docs").rglob("*.md")):
        source = doc.relative_to(ROOT).as_posix()
        if source in BY_SOURCE:
            continue
        en = source.endswith(".en.md")
        key = (
            source.removesuffix(".en.md").removesuffix(".zh-CN.md").removesuffix(".md")
        )
        title = next(
            (
                line.lstrip("# ").strip()
                for line in doc.read_text().splitlines()
                if line.startswith("# ")
            ),
            doc.stem,
        )
        register(
            dict(
                key=key,
                source=source,
                lang="en" if en else "zh-CN",
                title=title,
                output=output_name(source, en),
                area="reference",
            )
        )
    for entry in API_REGISTRY["api"]:
        name = entry["name"]
        slug = api_pages.api_slug(name)
        manual_source = next(
            (
                f"examples/manual/{slug}.{ext}"
                for ext in ("lay", "laydoc")
                if (ROOT / f"examples/manual/{slug}.{ext}").is_file()
            ),
            "",
        )
        for i, lang in enumerate(["zh-CN", "en"]):
            register(
                dict(
                    key="api-" + name,
                    lang=lang,
                    title=name,
                    output=("en/" if i else "")
                    + f"docs/api/{slug}{'' if i else '.zh-CN'}.html",
                    kind="api",
                    api_entry=entry,
                    manual_source=manual_source,
                    area="reference",
                    group="interfaces",
                )
            )
    for e in EXAMPLES:
        for i, lang in enumerate(["zh-CN", "en"]):
            register(
                dict(
                    key="example-" + e["id"],
                    lang=lang,
                    title=e["title"][i],
                    output=("en/" if i else "") + "examples/" + e["id"] + ".html",
                    example=e["source"],
                    listed=e["listed"],
                    group="gallery",
                    kind="example",
                    area="examples",
                )
            )
    for page in list(PAGES):
        if "source" not in page:
            continue
        text = (ROOT / page["source"]).read_text()
        for link in re.findall(r"(?<!!)\[[^]]*\]\(([^)]+)\)", text):
            target = posixpath.normpath(
                posixpath.join(posixpath.dirname(page["source"]), link.split("#")[0])
            )
            if (
                (ROOT / target).is_file()
                and target not in BY_SOURCE
                and target not in EX
                and Path(target).suffix.lower()
                in (
                    ".py",
                    ".rs",
                    ".toml",
                    ".json",
                    ".csv",
                    ".lay",
                    ".laydoc",
                    ".lcss",
                    ".css",
                    ".txt",
                    ".yml",
                    ".yaml",
                    ".mjs",
                    ".ts",
                    ".md",
                )
            ):
                for lang in ["zh-CN", "en"]:
                    key = "source-" + target
                    if (key, lang) not in BY_KEY:
                        register(
                            dict(
                                key=key,
                                file=target,
                                lang=lang,
                                title=Path(target).name,
                                output=("en/" if lang == "en" else "")
                                + "source/"
                                + target
                                + ".html",
                                kind="source",
                                area="reference",
                            )
                        )
    # Source views linked from the original manual keep their own URLs.
    for output in published_urls():
        if not output.startswith("source/"):
            continue
        file = output.removeprefix("source/").removesuffix(".html")
        key = "source-" + file
        if (ROOT / file).is_file() and (key, "zh-CN") not in BY_KEY:
            for lang in ("zh-CN", "en"):
                register(
                    dict(
                        key=key,
                        file=file,
                        lang=lang,
                        title=Path(file).name,
                        output=("en/" if lang == "en" else "") + output,
                        kind="source",
                        area="reference",
                    )
                )


def code(text, language="lay", name="", line=0):
    rows = "".join(
        f'<span class="code-line"><span class="line-number" aria-hidden="true">{i + 1 + line}</span><span class="line-text">{html.escape(s) or " "}</span></span>'
        for i, s in enumerate(text.rstrip("\n").split("\n"))
    )
    return f'<div class="code-block wrap"><div class="code-topbar"><span>{html.escape(name or language)}</span><div><button type="button" class="wrap-code" aria-pressed="true">Wrap</button><button type="button" class="copy-code">Copy</button></div></div><pre><code>{rows}</code></pre><textarea class="code-raw" hidden>{html.escape(text)}</textarea></div>'


def picture(page, source, alt=""):
    item = MEDIA["items"].get(source) or MEDIA["items"].get(
        re.sub(r"(?:-preview)?\.(png|jpe?g|webp)$", ".lay", source)
    )
    if item:
        variants = item["variants"]
        full = variants[-1]
        src = relative(page, variants[min(1, len(variants) - 1)]["file"])
        srcset = ", ".join(
            relative(page, v["file"]) + " " + str(v["width"]) + "w" for v in variants
        )
        return f'<img class="preview-image" src="{src}" srcset="{srcset}" sizes="(min-width:900px) 45vw, 90vw" width="{full["width"]}" height="{full["height"]}" data-full="{relative(page, full["file"])}" alt="{html.escape(alt)}" loading="lazy" decoding="async">'
    if (ROOT / source).is_file():
        return f'<img class="preview-image" src="{relative(page, source)}" alt="{html.escape(alt)}">'
    return '<div class="preview-image">' + html.escape(alt or source) + "</div>"


def context(page):
    en = page["lang"] == "en"

    def get(key):
        return BY_KEY.get((key, page["lang"])) or BY_KEY.get(("home", page["lang"]))

    return dict(
        page=page,
        navigation=NAV,
        tr=lambda zh, en_text: en_text if en else zh,
        translated=lambda values: values[int(en)],
        href=lambda key: relative(page, get(key)["output"]),
        known=lambda key: (key, page["lang"]) in BY_KEY,
        title=lambda key: get(key)["title"],
        asset=lambda f: asset(page, f),
        counterpart=relative(
            page,
            BY_KEY.get(
                (page["key"], "zh-CN" if en else "en"),
                BY_KEY[("home", "zh-CN" if en else "en")],
            )["output"],
        ),
        search_base=json.dumps({"base": relative(page, "index.html")}),
    )


def example_module(page, source):
    e = EX.get(source)
    if not e:
        return ""
    deps = [
        f
        for f in dependencies(source)
        if Path(f).suffix.lower()
        not in (".ttf", ".otf", ".ttc", ".otc", ".woff", ".woff2")
    ]
    files = sorted(
        [
            f
            for f in deps
            if Path(f).suffix in (".lay", ".laydoc", ".lcss", ".css", ".csv", ".json")
        ],
        key=lambda f: (f != source, f),
    )
    python = source.removesuffix(".lay") + ".py"
    if (ROOT / python).is_file() and python not in files:
        files.append(python)
    panels = []
    for i, file in enumerate(files):
        panels.append(
            dict(
                file=file,
                editable=Path(file).suffix
                in (".lay", ".laydoc", ".lcss", ".css", ".csv", ".json"),
                name=Path(file).name,
                id="example-"
                + e["id"]
                + (
                    "-source"
                    if i == 0
                    else "-" + re.sub(r"[^\w-]", "-", Path(file).name)
                ),
                code=code(
                    (ROOT / file).read_text(), Path(file).suffix[1:], Path(file).name
                ),
            )
        )
    has_animation = any(
        re.search(r"\.animate\s*\(", (ROOT / f).read_text())
        for f in deps
        if Path(f).suffix == ".lay"
    )
    return ENV.get_template("example.html").render(
        **context(page),
        example=e,
        has_animation=has_animation,
        panels=panels,
        preview=picture(page, source, e["title"][page["lang"] == "en"]),
        dependencies=deps,
    )


def gallery(page):
    i = int(page["lang"] == "en")
    curated = [e for e in EXAMPLES if e["listed"]]
    filters = {"all": ["全部", "All"][i]}
    for group in dict.fromkeys(e["group"] for e in curated):
        filters[group] = BY_KEY["gallery-" + group, page["lang"]]["title"]
    buttons = "".join(
        f'<button type="button" data-filter="{key}" aria-pressed="{str(key == "all").lower()}">{html.escape(label)}</button>'
        for key, label in filters.items()
    )
    cards = []
    for e in curated:
        url = relative(page, BY_KEY["example-" + e["id"], page["lang"]]["output"])
        cards.append(
            f'<a class="example-card" data-category="{e["group"]}" href="{url}">'
            + picture(page, e["source"], e["title"][i])
            + f"<strong>{html.escape(e['title'][i])}</strong></a>"
        )
    return f'<div class="gallery-filters">{buttons}</div><div class="example-grid gallery-grid">{"".join(cards)}</div>'


def rewrite(page, url):
    prefix = "https://muxkin.github.io/LayMesh/"
    if url.startswith(prefix):
        target = url.removeprefix(prefix)
        if not target or target.endswith("/"):
            target += "index.html"
        return relative(page, target)
    if not url or re.match(r"(?:#|[a-z]+:|//)", url, re.I):
        return url
    parts = url.split("#", 1)
    target = posixpath.normpath(
        posixpath.join(
            posixpath.dirname(page.get("source", page.get("file", "README.md"))),
            parts[0],
        )
    )
    dest = BY_SOURCE.get(target, {}).get("output")
    if target in EX and page.get("area") == "examples":
        return relative(page, target)
    if target in EX:
        dest = BY_KEY[("example-" + EX[target]["id"], page["lang"])]["output"]
    if not dest and ("source-" + target, page["lang"]) in BY_KEY:
        dest = BY_KEY[("source-" + target, page["lang"])]["output"]
    return relative(page, dest or target) + ("#" + parts[1] if len(parts) > 1 else "")


def markdown(page, text):
    placeholders = {}

    def catalog_embed(_):
        effects = json.loads((ROOT / "site/animation-effects.json").read_text())
        en = page["lang"] == "en"
        index = int(en)
        options = []
        for group in dict.fromkeys(e["group"][index] for e in effects):
            options.append('<optgroup label="' + html.escape(group, quote=True) + '">')
            for e in effects:
                if e["group"][index] == group:
                    options.append(
                        '<option value="'
                        + e["name"]
                        + '"'
                        + (" selected" if e["name"] == "fadeInUp" else "")
                        + ">"
                        + e["class"]
                        + "</option>"
                    )
            options.append("</optgroup>")
        key = f"LAYMESHBLOCK{len(placeholders)}"
        controls = (
            '<div class="effect-controls"><label>'
            + ("效果 " if not en else "Effect ")
            + '<select class="effect-select" aria-label="'
            + ("动画效果" if not en else "Animation effect")
            + '">'
            + "".join(options)
            + '</select></label><button type="button" class="effect-play">'
            + ("播放 / 重播" if not en else "Play / Replay")
            + '</button><button type="button" class="effect-static">'
            + ("完整排版" if not en else "Static")
            + '</button></div><p class="effect-description" aria-live="polite"></p>'
        )
        metadata = (
            '<script type="application/json" class="effect-data">'
            + json.dumps(effects, ensure_ascii=False).replace("<", "\\u003c")
            + "</script>"
        )
        placeholders[key] = (
            '<section class="animation-catalog">'
            + controls
            + metadata
            + example_module(page, "examples/animation/catalog.lay")
            + "</section>"
        )
        return "\n\n" + key + "\n\n"

    text = re.sub(r"<!-- animation-catalog -->", catalog_embed, text)

    def library_embed(match):
        lib = next(
            l
            for l in json.loads((ROOT / "site/style-libraries.json").read_text())[
                "libraries"
            ]
            if l["name"] == match[1]
        )
        en = page["lang"] == "en"
        tr = lambda zh, eng: eng if en else zh
        default = {
            "bootstrap": "bg-primary",
            "open-props": "--gradient-7",
            "animate": "animate__fadeInUp",
            "effects": "fx-bevel-button",
        }[lib["name"]]
        status = [
            ("", tr("所有状态", "All statuses")),
            ("supported", tr("可用", "Supported")),
            ("partial", tr("部分支持", "Partial")),
            ("resources", tr("需要字体等资源", "Needs resources")),
            ("unsupported", tr("不支持 / 未验证", "Unsupported / unverified")),
        ]
        kinds = [
            ("", tr("所有类型", "All kinds")),
            ("class", tr("类", "Classes")),
            ("variable", tr("变量", "Variables")),
            ("keyframe", tr("关键帧", "Keyframes")),
        ]
        select = lambda cls, values: (
            '<select class="'
            + cls
            + '" aria-label="'
            + cls
            + '">'
            + "".join(
                '<option value="' + v + '">' + label + "</option>"
                for v, label in values
            )
            + "</select>"
        )
        controls = (
            '<div class="library-filter"><label>'
            + tr("检索", "Search")
            + '<input class="library-search" type="search" placeholder="'
            + tr("类名、变量、属性或类别", "Class, variable, property or category")
            + '"></label>'
            + select("library-kind", kinds)
            + select("library-status", status)
            + '</div><p class="library-count" aria-live="polite"></p><div class="library-browser"><select class="library-items" size="9" aria-label="'
            + tr("库条目", "Library entries")
            + '"></select><div class="library-detail" aria-live="polite"></div></div>'
        )
        properties = [
            "background-color",
            "border-radius",
            "box-shadow-blur",
            "box-shadow-spread",
            "box-shadow-offset",
            "box-shadow-color",
            "color",
            "font-size",
            "opacity",
            "padding",
            "animation-duration",
            "animation-delay",
            "animation-iteration-count",
        ]
        if lib["name"] == "effects":
            properties = ["three-d", "effects", *properties]
        controls += (
            '<details class="library-tuning"><summary>'
            + tr(
                "调参：选择属性并输入项目单位", "Adjust a property using project units"
            )
            + '</summary><div class="library-parameters"><label>layout_dpi<input class="library-dpi" type="number" min="1" placeholder="96"></label><label>'
            + tr("覆盖属性", "Override property")
            + select("library-property", [(v, v) for v in properties])
            + "</label><label>"
            + tr("值", "Value")
            + '<input class="library-value" placeholder="'
            + tr("例如 2mm、#e8590c、0.8s", "e.g. 2mm, #e8590c, 0.8s")
            + '"></label><button type="button" class="library-apply">'
            + tr("应用覆盖", "Apply override")
            + "</button></div><p>"
            + tr(
                "完整源码可继续编辑。切换条目会载入该项的原始案例；恢复清除修改。动画时间定位位于预览的“更多 → 播放控制”。",
                "Edit the full source too. Selecting an entry loads its original recipe; Restore clears edits. Seek animation time under More → Playback controls.",
            )
            + "</p></details>"
        )
        controls += (
            '<div class="effect-controls"><button type="button" class="library-play">'
            + tr("播放 / 重播", "Play / Replay")
            + '</button><button type="button" class="library-static">'
            + tr("完整排版", "Static")
            + "</button></div>"
        )
        metadata = (
            '<script type="application/json" class="library-data">'
            + json.dumps(lib, ensure_ascii=False, separators=(",", ":")).replace(
                "<", "\\u003c"
            )
            + "</script>"
        )
        key = f"LAYMESHBLOCK{len(placeholders)}"
        placeholders[key] = (
            '<section class="style-library-catalog" data-default="'
            + default
            + '">'
            + controls
            + metadata
            + example_module(page, "examples/libraries/catalog-" + lib["name"] + ".lay")
            + "</section>"
        )
        return "\n\n" + key + "\n\n"

    text = re.sub(
        r"<!-- style-catalog:(bootstrap|open-props|animate|effects) -->",
        library_embed,
        text,
    )

    def embed(m):
        key = f"LAYMESHBLOCK{len(placeholders)}"
        kind, source = m[1], m[2]
        if kind == "source":
            path = ROOT / source
            result = code(path.read_text(), path.suffix[1:], path.name)
        elif kind == "example" and "static" in m["mods"]:
            example = EX[source]
            dest = relative(
                page, BY_KEY[("example-" + example["id"], page["lang"])]["output"]
            )
            label = "Open in workspace" if page["lang"] == "en" else "在工作区中打开"
            result = (
                picture(page, source, example["title"][page["lang"] == "en"])
                + f'<p><a href="{dest}">{label} →</a></p>'
            )
        elif kind == "example":
            result = example_module(page, source)
        else:
            result = gallery(page) if source == "examples" else overview(page, source)
        placeholders[key] = result
        return "\n\n" + key + "\n\n"

    if "<!-- api-filter -->" in text:
        label = "Filter API entries" if page["lang"] == "en" else "筛选接口条目"
        text = text.replace(
            "<!-- api-filter -->",
            f'<div class="api-filter-bar"><label>{label} <input type="search" id="api-filter"></label><output aria-live="polite"></output></div>',
        )
    if "<!-- api-directory -->" in text:
        ctx = context(page)
        key = f"LAYMESHBLOCK{len(placeholders)}"
        placeholders[key] = api_pages.render_api_directory(
            page, API_BY_NAME, ctx["href"]
        )
        text = text.replace("<!-- api-directory -->", "\n\n" + key + "\n\n")

    def api_page_link(match):
        name = match[1]
        if ("api-" + name, page["lang"]) not in BY_KEY:
            return ""
        ctx = context(page)
        label = (
            "Dedicated reference page (Syntax · Live example · Grouped arguments) →"
            if page["lang"] == "en"
            else "独立参考页（语法 · 在线示例 · 分组参数）→"
        )
        key = f"LAYMESHBLOCK{len(placeholders)}"
        placeholders[key] = (
            f'<p class="api-page-link"><a href="{html.escape(ctx["href"]("api-" + name), quote=True)}">{label}</a></p>'
        )
        return "\n\n" + key + "\n\n"

    if "<!-- cmap-visual-catalog -->" in text:
        key = f"LAYMESHBLOCK{len(placeholders)}"
        placeholders[key] = visual_catalogs.render_cmap_catalog(page, CMAPS_REGISTRY)
        text = text.replace("<!-- cmap-visual-catalog -->", "\n\n" + key + "\n\n")
    if "<!-- plot-types-gallery -->" in text:
        ctx = context(page)
        key = f"LAYMESHBLOCK{len(placeholders)}"
        placeholders[key] = visual_catalogs.render_plot_types_gallery(
            page, API_BY_NAME, picture, ctx["href"], ctx["known"]
        )
        text = text.replace("<!-- plot-types-gallery -->", "\n\n" + key + "\n\n")
    text = re.sub(r"<!-- api-page:([A-Za-z0-9_.]+) -->", api_page_link, text)
    text = BLOCK.sub(embed, text)
    text = SINGLE.sub(embed, text)
    text = re.sub(r"<!-- (overview|gallery):([^ ]+) -->", embed, text)
    md = MarkdownIt("commonmark", {"html": True, "linkify": False}).enable("table")

    def fence(tokens, i, options, env):
        return code(tokens[i].content, (tokens[i].info.split() or ["text"])[0])

    md.renderer.rules["fence"] = fence
    rendered = md.render(text)
    rendered = re.sub(
        r'<a href="([^"]+)"',
        lambda m: (
            '<a href="'
            + html.escape(rewrite(page, html.unescape(m[1])), quote=True)
            + '"'
        ),
        rendered,
    )

    def image(m):
        src = html.unescape(m[1])
        alt = html.unescape(m[2] or "")
        if re.match(r"(?:https?:|data:)", src):
            return m[0]
        source = posixpath.normpath(
            posixpath.join(posixpath.dirname(page.get("source", "README.md")), src)
        )
        return picture(page, source, alt)

    rendered = re.sub(r'<img src="([^"]+)" alt="([^"]*)"[^>]*>', image, rendered)
    used = set(re.findall(r'\bid="([^"]+)"', rendered))

    def heading(m):
        raw = re.sub(r"<[^>]+>", "", m[2])
        raw = raw.replace(".", "-") if re.fullmatch(r"[A-Za-z_]\w*\.\w+", raw) else raw
        slug = re.sub(r"[^\w\s-]", "", html.unescape(raw)).strip().lower()
        slug = re.sub(r"\s+", "-", slug)
        base = slug
        i = 1
        while slug in used:
            i += 1
            slug = f"{base}-{i}"
        used.add(slug)
        return f'<h{m[1]} id="{slug}">{m[2]}<a class="heading-anchor" href="#{slug}">#</a></h{m[1]}>'

    rendered = re.sub(r"<h([1-6])>(.*?)</h\1>", heading, rendered, flags=re.S)
    for key, value in placeholders.items():
        rendered = rendered.replace("<p>" + key + "</p>", value)
    if page.get("key") == "diagnostics":
        rendered = re.sub(
            r"<tr>(\s*<td><code>((?:E|W)_[A-Z0-9_]+)</code></td>)",
            r'<tr id="\2">\1',
            rendered,
        )
    return rendered


def overview(page, key):
    area = next((a for a in NAV["areas"] if a["key"] == key), None)
    if not area:
        return ""
    ctx = context(page)
    return (
        '<div class="directory">'
        + "".join(
            '<section class="directory-row"><h2>'
            + html.escape(ctx["translated"](g["title"]))
            + "</h2><div>"
            + "".join(
                f'<a href="{ctx["href"](k)}">{html.escape(ctx["title"](k))}<small>{html.escape(ctx["translated"](BY_KEY[k, page["lang"]]["summary"]))}</small></a>'
                for k in g["pages"]
                if ctx["known"](k)
            )
            + "</div></section>"
            for g in area["groups"]
        )
        + "</div>"
    )


def body(page):
    kind = page.get("kind")
    if kind == "section":
        content = (
            "<h1>"
            + html.escape(page["title"])
            + "</h1><p>"
            + html.escape(page["summary"])
            + "</p>"
        )
        content += overview(page, page["area"])
        if page["area"] == "catalogs":
            label = (
                "Gradient comparison gallery"
                if page["lang"] == "en"
                else "渐变对照画廊"
            )
            content += f'<p><a href="{relative(page, "gradient-gallery.html")}">{label}</a></p>'
        return content + (gallery(page) if page["area"] == "examples" else "")
    if kind == "example":
        return (
            "<h1>"
            + html.escape(page["title"])
            + "</h1>"
            + example_module(page, page["example"])
            + '<h2 id="reproduce">'
            + ("Reproduce" if page["lang"] == "en" else "复现")
            + "</h2>"
            + code(
                "laymesh validate "
                + page["example"]
                + "\nlaymesh render "
                + page["example"]
                + " -o figure.svg"
                + (" --page 1" if page["example"].endswith(".laydoc") else "")
                + "\nlaymesh render "
                + page["example"]
                + " -o figure.pdf\nlaymesh render "
                + page["example"]
                + " -o figure.png --dpi 300"
                + (" --page 1" if page["example"].endswith(".laydoc") else ""),
                "sh",
            )
        )
    if kind == "api":
        ctx = context(page)
        return api_pages.render_api_page(
            page,
            page["api_entry"],
            api_by_name=API_BY_NAME,
            manual_source=page["manual_source"],
            example_html=example_module(page, page["manual_source"])
            if page["manual_source"]
            else "",
            code_fn=code,
            picture_fn=picture,
            href_fn=ctx["href"],
            known_fn=ctx["known"],
            title_fn=ctx["title"],
            curated_examples=EXAMPLES,
            root=ROOT,
        )
    if kind == "source":
        return (
            "<h1>"
            + html.escape(page["file"])
            + "</h1>"
            + code(
                (ROOT / page["file"]).read_text(),
                Path(page["file"]).suffix[1:],
                page["file"],
            )
        )
    return markdown(page, (ROOT / page["source"]).read_text())


def check():
    subprocess.run(
        [sys.executable, str(ROOT / "scripts/build-docs-media.py"), "--check"],
        cwd=ROOT,
        check=True,
    )
    count = 0
    for p in OUT.rglob("*.html"):
        text = p.read_text()
        modules = text.count('<section class="example-module"')
        assert modules <= 4, f"Workspace limit exceeded on {p}: {modules}"
        if modules:
            head = text.split("</head>", 1)[0]
            for name, version in STYLESHEET_VERSIONS.items():
                assert (
                    f'href="{relative({"output": p.relative_to(OUT).as_posix()}, "site/" + name)}?v={version}"'
                    in head
                ), f"Missing or stale preview stylesheet: {p} -> {name}"
        for workspace in re.findall(
            r'<section class="example-module".*?(?=<div class="workspace-splitter")',
            text,
            re.S,
        ):
            assert (
                'data-mode="source"' in workspace
                and "data-source-mode=" not in workspace
                and 'class="summary-panel"' not in workspace
            ), f"Tutorial must show full source: {p}"
            entry = re.search(r'data-entry="([^"]+)"', workspace)[1]
            panels = list(
                re.finditer(
                    r'<div class="source-panel"([^>]*)>.*?<textarea class="code-raw" hidden>(.*?)</textarea>',
                    workspace,
                    re.S,
                )
            )
            assert panels and " hidden" not in panels[0][1], (
                f"Initial source is hidden: {p}"
            )
            for panel in panels:
                label = re.search(r'aria-labelledby="([^"]+)"', panel[1])[1]
                tab = re.search(
                    r'<button\b[^>]*id="' + re.escape(label) + r'"[^>]*title="([^"]+)"',
                    workspace,
                )
                source = html.unescape(tab[1])
                assert html.unescape(panel[2]) == (ROOT / source).read_text(), (
                    f"Truncated or stale source: {p} -> {source}"
                )
            assert (
                html.unescape(panels[0][2]) == (ROOT / html.unescape(entry)).read_text()
            ), f"Wrong initial file: {p}"
        if p.relative_to(OUT).as_posix() in (
            "render-benchmark.html",
            "tests/render/benchmark.html",
        ):
            assert text == (ROOT / "tests/render/benchmark.html").read_text(), (
                f"Stale standalone benchmark: {p}"
            )
        elif p.relative_to(OUT).as_posix() in (
            "presentation-test.html",
            "tests/render/presentation.html",
        ):
            assert text == (ROOT / "tests/render/presentation.html").read_text(), (
                f"Stale presentation test: {p}"
            )
        elif (
            p.relative_to(OUT).as_posix()
            == "docs/benchmarks/gradients-2026-10-19/gallery.html"
        ):
            assert (
                text
                == (
                    ROOT / "docs/benchmarks/gradients-2026-10-19/gallery.html"
                ).read_text()
            ), "Stale gradient gallery"
            assert (
                text.count("<article ") == 119
                and "原式不被接受" in text
                and "正常暗色配方" in text
            )
        elif p.relative_to(OUT).as_posix() == "gradient-gallery.html":
            assert "docs/benchmarks/gradients-2026-10-19/gallery.html" in text
        elif (
            p.relative_to(OUT).as_posix().startswith("docs/benchmarks/")
            and (ROOT / p.relative_to(OUT)).suffix == ".html"
            and (ROOT / p.relative_to(OUT)).is_file()
        ):
            assert text == (ROOT / p.relative_to(OUT)).read_text(), (
                f"Stale standalone validation report: {p}"
            )
        elif not REDIRECT_DATA.search(text):
            assert 'class="lang-switch"' in text, p
        # Inline scripts may construct markup with template expressions; validate
        # actual HTML attributes, including script src, rather than JS string data.
        text = re.sub(
            r"(<script\b[^>]*>).*?</script>", r"\1</script>", text, flags=re.S | re.I
        )
        for value in re.findall(r'(?:src|href|data-full)="([^"]+)"', text):
            value = html.unescape(value).split("#")[0].split("?")[0]
            if not value or re.match(r"(?:[a-z]+:|//)", value, re.I):
                continue
            target = (p.parent / value).resolve()
            if not target.is_file():
                raise RuntimeError(f"Broken link {p.relative_to(OUT)} → {value}")
        for href in re.findall(r'href="([^"]+)"', text):
            href = html.unescape(href)
            if "#" not in href or re.match(r"(?:[a-z]+:|//)", href, re.I):
                continue
            link, fragment = href.split("#", 1)
            target = (p.parent / link).resolve() if link else p
            if fragment and target.suffix == ".html":
                verify_url(target.relative_to(OUT).as_posix() + "#" + fragment)
        count += 1
    for en in (False, True):
        interface = (
            OUT
            / (
                "en/docs/topics/interface-reference.html"
                if en
                else "docs/topics/interface-reference.zh-CN.html"
            )
        ).read_text()
        for entry in json.loads((ROOT / "crates/laymesh-core/api.json").read_text())[
            "api"
        ]:
            slug = entry["name"].replace(".", "-")
            assert f'id="{slug}"' in interface, (
                f"Missing language-service documentation anchor: {entry['name']}"
            )
            api_page = OUT / (
                f"en/docs/api/{slug}.html" if en else f"docs/api/{slug}.zh-CN.html"
            )
            assert api_page.is_file(), f"Missing per-function reference page: {api_page}"
            api_html = api_page.read_text()
            assert (
                'class="example-module"' in api_html
                and 'id="syntax"' in api_html
                and 'id="arguments"' in api_html
                and 'id="see-also"' in api_html
            ), f"Incomplete per-function reference page: {api_page}"

    for entry in API_REGISTRY["api"]:
        name = entry["name"]
        slug = api_pages.api_slug(name)
        manual_source = next(
            (
                f"examples/manual/{slug}.{ext}"
                for ext in ("lay", "laydoc")
                if (ROOT / f"examples/manual/{slug}.{ext}").is_file()
            ),
            "",
        )
        for i, lang in enumerate(["zh-CN", "en"]):
            register(
                dict(
                    key="api-" + name,
                    lang=lang,
                    title=name,
                    output=("en/" if i else "")
                    + f"docs/api/{slug}{'' if i else '.zh-CN'}.html",
                    kind="api",
                    api_entry=entry,
                    manual_source=manual_source,
                    area="reference",
                    group="interfaces",
                )
            )
    for e in EXAMPLES:
        sibling = e["source"].removesuffix(".lay") + ".py"
        if (ROOT / sibling).is_file():
            for prefix in ("", "en/"):
                page = (OUT / (prefix + "examples/" + e["id"] + ".html")).read_text()
                assert (
                    f'title="{sibling}"' in page
                    and f'data-edit-file="{sibling}"' not in page
                ), f"Missing read-only Python tab: {sibling}"

    inventory = json.loads((ROOT / "site/style-libraries.json").read_text())
    for lib in inventory["libraries"]:
        topic = {
            "bootstrap": "style-bootstrap",
            "open-props": "style-open-props",
            "animate": "style-animate-library",
            "effects": "art-effects",
        }[lib["name"]]
        for prefix, suffix in [("", ".zh-CN"), ("en/", "")]:
            text = (
                OUT / (prefix + "docs/topics/" + topic + suffix + ".html")
            ).read_text()
            assert text.count('class="style-library-catalog"') == 1
            assert text.count('<section class="example-module"') == 1
            assert (
                text.count(f'data-entry="examples/libraries/catalog-{lib["name"]}.lay"')
                == 1
            ), "Catalog must have one live workspace"
            embedded = re.search(
                r'<script type="application/json" class="library-data">(.*?)</script>',
                text,
                re.S,
            )
            assert embedded and json.loads(embedded[1]) == lib, (
                "Stale catalog inventory"
            )
    topics = {t["key"]: t for t in NAV["topics"]}
    for i, lang in enumerate(("zh-CN", "en")):
        prefix = "en/" if i else ""
        suffix = "" if i else ".zh-CN"
        listed = {e["id"] for e in EXAMPLES if e["listed"]}
        unlisted = {e["id"] for e in EXAMPLES if not e["listed"]}
        for gallery_page in (
            f"{prefix}docs/sections/examples{suffix}.html",
            f"{prefix}docs/gallery/index.html",
        ):
            content = (OUT / gallery_page).read_text()
            cards = re.findall(
                r'<a class="example-card"[^>]+href="[^"]*examples/([^"/]+)\.html"',
                content,
            )
            assert len(cards) == len(listed) and set(cards) == listed, (
                f"Incorrect curated cards in {gallery_page}"
            )
            sidebar = content.split('id="site-nav"', 1)[1].split("</aside>", 1)[0]
            assert not re.search(
                r'href="[^"]*(?:^|/)examples/[^"/]+\.html"', sidebar
            ), "Sidebar must list categories"
        search_text = (OUT / f"site/search.{lang}.js").read_text()
        search = json.loads(
            search_text.removeprefix("window.LAYMESH_SEARCH=").removesuffix(";\n")
        )
        urls = {row["url"] for row in search}
        assert not any(f"{prefix}examples/{name}.html" in urls for name in unlisted), (
            "Unlisted example in search"
        )
        kinds = {row.get("kind") for row in search}
        assert {"api", "css", "diagnostic", "cmap", "topic", "example"} <= kinds, (
            f"Missing symbol search kinds for {lang}: {kinds}"
        )
        api_hits = sum(1 for row in search if row.get("kind") == "api")
        diag_hits = sum(1 for row in search if row.get("kind") == "diagnostic")
        assert api_hits == len(API_REGISTRY["api"]), f"Expected {len(API_REGISTRY['api'])} API search records, got {api_hits}"
        assert diag_hits >= 64, f"Expected >=64 diagnostic search records, got {diag_hits}"
        heat_html = (OUT / f"{prefix}docs/topics/heatmaps{suffix}.html").read_text()
        for preset in CMAPS_REGISTRY["presets"]:
            assert f'id="cmap-{preset["name"]}"' in heat_html, f"Missing colormap swatch: {preset['name']}"
        plot_ref_html = (OUT / f"{prefix}docs/topics/plot-reference{suffix}.html").read_text()
        assert 'class="plot-types-gallery"' in plot_ref_html, "Missing Plot Types visual gallery"
        entries = []
        for area in NAV["areas"]:
            for group in area["groups"]:
                for key in group["pages"]:
                    topic = topics[key]
                    source = topic.get(
                        "sources",
                        [
                            topic.get("stem", "docs/topics/" + key) + "." + lng + ".md"
                            for lng in ("zh-CN", "en")
                        ],
                    )[i]
                    path = OUT / output_name(source, bool(i))
                    assert path.is_file(), f"Missing navigation page {path}"
                    body = path.read_text()
                    actual = re.findall(
                        r'<section class="example-module"[^>]+data-entry="([^"]+)"',
                        body,
                    )
                    if area["key"] in ("plotting", "layout", "recipes"):
                        assert actual, f"No live workspace in {source}"
                    entries.extend(
                        m["path"]
                        for m in BLOCK.finditer((ROOT / source).read_text())
                        if m["kind"] == "example"
                        and "static" not in m["mods"]
                        and m["path"] in actual
                    )
        assert len(entries) >= 90 and len(set(entries)) >= 70, (
            f"Insufficient live example coverage for {lang}"
        )
        print(
            f"{lang}: {len(entries)} live example blocks, {len(set(entries))} distinct entries, {len(listed)} curated examples"
        )

    live = OUT / "site/live"
    manifest = json.loads((live / "manifest.json").read_text())
    page_fonts.validate(live, manifest)
    assert (
        live / "wasm" / json.loads((live / "wasm/manifest.json").read_text())["wasm"]
    ).is_file()
    print(f"Checked {count} documentation pages, startup fonts and full editing fonts")
    spec = importlib.util.spec_from_file_location(
        "check_live", ROOT / "scripts/build-docs-live.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.validate_runtime(live)
    check_urls()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--skip-wasm", action="store_true")
    parser.add_argument("--prebuilt-wasm", type=Path, help="Directory containing prebuilt laymesh_wasm_bg.wasm and laymesh_wasm.js")
    a = parser.parse_args()
    if a.check:
        check()
        return
    discover()
    with tempfile.TemporaryDirectory(prefix="laymesh-wasm-preserve-") as cache:
        cached = Path(cache) / "wasm"
        if a.skip_wasm and (OUT / "site/live/wasm").is_dir():
            shutil.copytree(OUT / "site/live/wasm", cached)
        if OUT.exists():
            shutil.rmtree(OUT)
        (OUT / "site").mkdir(parents=True)
        if cached.is_dir():
            shutil.copytree(cached, OUT / "site/live/wasm")
    excluded = shutil.ignore_patterns(
        "node_modules",
        "dist",
        "__pycache__",
        "*.ttf",
        "*.otf",
        "*.ttc",
        "*.otc",
        "*.woff",
        "*.woff2",
        "*.pyc",
        "_vendor",
        ".venv",
        "target",
        "*.egg-info",
        "output",
    )
    for folder in [
        "examples",
        "python",
        "scripts",
        "tests",
        ".github",
        "crates",
        "extensions/vscode/src",
        "packaging/licenses",
    ]:
        if (ROOT / folder).is_dir():
            shutil.copytree(
                ROOT / folder, OUT / folder, dirs_exist_ok=True, ignore=excluded
            )
    for name in ["LICENSE", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]:
        if (ROOT / name).is_file():
            shutil.copy2(ROOT / name, OUT / name)
    for name in ["styles.css", "app.js", "logo.svg"]:
        shutil.copy2(ROOT / "site" / name, OUT / "site" / name)
    shutil.copytree(ROOT / "site/media", OUT / "site/media", dirs_exist_ok=True)
    # Keep the measured gallery and its downloadable evidence as real Pages
    # assets; Markdown rendering alone does not copy standalone HTML/JSON/PNG.
    gallery_dir = Path("docs/benchmarks/gradients-2026-10-19")
    for source in (ROOT / gallery_dir).iterdir():
        if source.suffix in (".html", ".json", ".png"):
            target = OUT / gallery_dir / source.name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(source, target)
    (OUT / "gradient-gallery.html").write_text(
        '<!doctype html><html lang="zh-CN"><meta charset="utf-8"><meta http-equiv="refresh" content="0;url=docs/benchmarks/gradients-2026-10-19/gallery.html"><title>LayMesh 渐变对照画廊</title><a href="docs/benchmarks/gradients-2026-10-19/gallery.html">打开渐变对照画廊</a></html>'
    )
    for page in PAGES:
        page["body"] = body(page)
        page["sections"] = [
            {
                "depth": int(m[1]),
                "id": m[2],
                "title": html.unescape(
                    re.sub(
                        r"<[^>]+>",
                        "",
                        re.sub(r'<a class="heading-anchor".*?</a>', "", m[3]),
                    )
                ),
            }
            for m in re.finditer(
                r'<h([23]) id="([^"]+)">(.*?)</h\1>', page["body"], re.S
            )
        ]
    # Only carry article fragments across translations when the target really has that ID.
    for page in PAGES:
        other_language = "en" if page["lang"] == "zh-CN" else "zh-CN"
        other = BY_KEY.get((page["key"], other_language), {})
        ids = set(re.findall(r'<a id="([^"]+)"', page["body"]))
        other_ids = set(re.findall(r'<a id="([^"]+)"', other.get("body", "")))
        page["paired_fragments"] = sorted(ids & other_ids)
    area_titles = {a["key"]: a["title"] for a in NAV["areas"]}
    cmap_aliases: dict[str, list[str]] = {}
    for alias, target in CMAPS_REGISTRY.get("aliases", {}).items():
        cmap_aliases.setdefault(target, []).append(alias)

    for lang in ["zh-CN", "en"]:
        en = lang == "en"
        search = []
        # 1. Dedicated per-function API entries (120)
        for entry in API_REGISTRY["api"]:
            name = entry["name"]
            api_page = BY_KEY.get(("api-" + name, lang))
            if not api_page:
                continue
            cat = api_pages.api_category(name)
            desc = entry["descriptionEn" if en else "description"]
            param_names = " ".join(p["name"] for p in entry.get("parameters", []))
            search.append(
                dict(
                    kind="api",
                    title=name,
                    leaf=name.split(".")[-1],
                    group=cat["title"][int(en)],
                    desc=desc,
                    url=api_page["output"],
                    terms=f"{name.replace('.', '_')} {name.replace('.', '-')} {param_names}",
                )
            )

        # 2. CSS / LCSS properties (86)
        sp_page = BY_KEY.get(("style-properties", lang))
        sp_ids = set(re.findall(r'\bid="([^"]+)"', sp_page["body"])) if sp_page else set()
        anim_page = BY_KEY.get(("animation-keyframes", lang))
        trans_page = BY_KEY.get(("page-transitions", lang))
        iface_page = BY_KEY.get(("interface-reference", lang))
        for prop in API_REGISTRY.get("cssProperties", []):
            pname = prop["name"]
            if sp_page and pname in sp_ids:
                url = sp_page["output"] + "#" + pname
            elif pname.startswith("-laymesh-transition") and trans_page:
                url = trans_page["output"]
            elif (pname.startswith("animation") or pname.startswith("transform") or pname in {"backface-visibility", "visibility"}) and anim_page:
                url = anim_page["output"]
            elif iface_page:
                url = iface_page["output"] + "#css-properties"
            else:
                continue
            desc = prop["descriptionEn" if en else "description"]
            search.append(
                dict(
                    kind="css",
                    title=pname,
                    leaf=pname,
                    group="LCSS property" if en else "LCSS 样式属性",
                    desc=desc,
                    url=url,
                    terms=f"{pname.replace('-', '_')} {prop.get('type', '')} {prop.get('unit', '')}",
                )
            )

        # 3. Diagnostic codes E_* / W_* (64) with exact row anchors
        diag_page = BY_KEY.get(("diagnostics", lang))
        if diag_page:
            for m in re.finditer(
                r'<tr id="((?:E|W)_[A-Z0-9_]+)">\s*<td><code>\1</code></td>\s*<td>(.*?)</td>\s*<td>(.*?)</td>',
                diag_page["body"],
                re.S,
            ):
                code_id = m[1]
                cause = html.unescape(re.sub(r"<[^>]+>", "", m[2])).strip()
                fix = html.unescape(re.sub(r"<[^>]+>", "", m[3])).strip()
                is_warn = code_id.startswith("W_")
                search.append(
                    dict(
                        kind="diagnostic",
                        title=code_id,
                        leaf=code_id,
                        group=("Warning" if is_warn else "Error") if en else ("警告代码" if is_warn else "错误代码"),
                        desc=cause[:160],
                        url=diag_page["output"] + "#" + code_id,
                        terms=f"{code_id.lower()} {cause} {fix}"[:420],
                    )
                )

        # 4. Colormap presets (87)
        heat_page = BY_KEY.get(("heatmaps", lang))
        if heat_page:
            for preset in CMAPS_REGISTRY.get("presets", []):
                cname = preset["name"]
                ccat = preset.get("category", "")
                aliases = cmap_aliases.get(cname, [])
                alias_str = (" · " + ", ".join(aliases)) if aliases else ""
                search.append(
                    dict(
                        kind="cmap",
                        title=cname,
                        leaf=cname,
                        group=(f"Colormap · {ccat}" if en else f"色图预设 · {ccat}"),
                        desc=(f"Matplotlib 3.11.2 {ccat} colormap{alias_str}" if en else f"Matplotlib 3.11.2 {ccat} 色图预设{alias_str}"),
                        url=heat_page["output"] + "#cmap-" + cname,
                        terms=f"cmap colormap palette {ccat} {' '.join(aliases)} {cname}_r",
                    )
                )

        # 5. Topics, guides, sections and curated examples (compact prose without duplicated raw code)
        for page in PAGES:
            if page["lang"] != lang or page.get("listed") is False:
                continue
            pkind = page.get("kind")
            if pkind in ("api", "source"):
                continue
            prose = re.sub(r"<script\b[^>]*>[\s\S]*?</script>", "", page["body"])
            prose = re.sub(r"<textarea\b[^>]*>[\s\S]*?</textarea>", "", prose)
            prose = re.sub(r"<pre\b[^>]*>[\s\S]*?</pre>", "", prose)
            headings = " ".join(section["title"] for section in page["sections"])
            identifiers = " ".join(
                dict.fromkeys(
                    html.unescape(re.sub(r"<[^>]+>", " ", item))
                    for item in re.findall(r"<code>(.*?)</code>", prose, re.S)
                    if 1 < len(item) < 60
                )
            )[:600]
            clean_text = re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", prose))).strip()
            summary = page.get("summary")
            if isinstance(summary, list):
                desc = summary[int(en)]
            elif isinstance(summary, str):
                desc = summary
            else:
                desc = clean_text[:140]
            area_key = page.get("area", "")
            group_label = area_titles[area_key][int(en)] if area_key in area_titles else area_key
            rec_kind = "example" if pkind == "example" else "topic"
            search.append(
                dict(
                    kind=rec_kind,
                    title=page["title"],
                    leaf=page["key"],
                    group=group_label,
                    desc=desc[:160],
                    url=page["output"],
                    terms=f"{page['key']} {page['key'].replace('-', '_')} {headings} {identifiers} {clean_text[:700]}",
                )
            )
        (OUT / f"site/search.{lang}.js").write_text(
            "window.LAYMESH_SEARCH="
            + json.dumps(search, ensure_ascii=False, separators=(",", ":")).replace("<", "\\u003c")
            + ";\n"
        )
    for page in PAGES:
        target = OUT / page["output"]
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(
            ENV.get_template("page.html").render(
                **context(page),
                body=page["body"],
                sections=page["sections"],
                has_preview='class="example-module"' in page["body"],
            )
        )
    write_redirects(BY_KEY)
    spec = importlib.util.spec_from_file_location(
        "build_live", ROOT / "scripts/build-docs-live.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.build(OUT / "site/live", a.skip_wasm, a.prebuilt_wasm)
    (OUT / ".nojekyll").write_text("")
    print(f"Built {len(PAGES)} documentation pages")
    check()


if __name__ == "__main__":
    main()
