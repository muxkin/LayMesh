"""MATLAB-style per-function reference page renderer and API categorization."""

from __future__ import annotations

import html
import re
from pathlib import Path

# Ordered categories covering every entry in crates/laymesh-core/api.json.
# Each category carries bilingual title, related topic keys, and explicit API names.
API_CATEGORIES = [
    {
        "key": "canvas-layout",
        "title": ("画布、容器与定位", "Canvas, containers and placement"),
        "topics": ("concepts", "anchors", "groups", "units"),
        "apis": ("canvas", "canvas.slots", "region", "group", "box", "add", "fuse", "instance.data", "instance.axis"),
    },
    {
        "key": "documents-transitions",
        "title": ("多页文档与转场", "Documents and page transitions"),
        "topics": ("documents", "page-transitions", "desktop"),
        "apis": ("document", "page", "document.add", "transition"),
    },
    {
        "key": "shapes-paths",
        "title": ("基本图形与路径命令", "Shapes and path commands"),
        "topics": ("shapes", "anchors"),
        "apis": (
            "rect", "ellipse", "line", "head", "polyline", "polygon", "path",
            "arc", "sector", "star", "ring",
            "move_to", "line_to", "quad_to", "cubic_to", "arc_to", "close",
        ),
    },
    {
        "key": "arrows",
        "title": ("形状箭头", "Filled arrows"),
        "topics": ("arrows", "anchors"),
        "apis": ("arrow", "arrow.arc", "arrow.bent", "arrow.uturn", "arrow.chevron", "arrow.path"),
    },
    {
        "key": "geometry-queries",
        "title": ("路径与几何查询", "Path and geometry queries"),
        "topics": ("anchors", "shapes"),
        "apis": (
            "ray", "path.at", "path.nearest", "path.extrema", "path.inflections",
            "path.corners", "path.intersections", "path.between", "path.in_space",
            "anchor.with_side",
        ),
    },
    {
        "key": "typography-effects",
        "title": ("文字、公式与艺术特效", "Typography, math and effects"),
        "topics": ("fonts", "formulas", "art-effects", "style-shadows"),
        "apis": (
            "text", "md", "span", "formula",
            "text_path", "text_warp", "text_extrude",
            "shadow", "glow", "reflection", "soft_edge", "three_d",
        ),
    },
    {
        "key": "color-paint",
        "title": ("颜色、填充与配色表", "Colors, paints and colormaps"),
        "topics": ("fills", "heatmaps", "legends"),
        "apis": (
            "rgb", "hsv", "oklch",
            "linear_gradient", "radial_gradient", "conic_gradient", "gradient",
            "hatch", "image_fill",
            "cmap", "cmap_names", "palette", "cmap.sample", "cmap.colors", "cmap.reversed",
        ),
    },
    {
        "key": "images-media",
        "title": ("图像与音视频媒体", "Images and media"),
        "topics": ("images", "media"),
        "apis": ("image", "video", "audio", "canvas.play", "step.play", "document.play"),
    },
    {
        "key": "plotting-core",
        "title": ("科研绘图：图表、坐标轴与装饰", "Plotting: charts, axes and decorations"),
        "topics": ("plot-reference", "plot-area", "axes", "legends", "annotations", "multi-axes"),
        "apis": (
            "plot", "axis", "plot_style", "color_scale",
            "legend", "colorbar", "plot.add_axis", "plot.legend", "plot.colorbar",
        ),
    },
    {
        "key": "plotting-layers",
        "title": ("科研绘图：数据图层", "Plotting: data layers"),
        "topics": ("line-scatter", "bars", "heatmaps", "hist-ecdf", "polar-projection"),
        "apis": (
            "plot.line", "plot.scatter", "plot.errorbar", "plot.band",
            "plot.hline", "plot.vline", "plot.bar", "plot.step", "plot.area",
            "plot.hist", "plot.boxplot", "plot.violin", "plot.ecdf",
            "plot.heatmap", "plot.contour", "plot.contourf",
        ),
    },
    {
        "key": "data-collections",
        "title": ("数据加载、字典与内置函数", "Data loaders, dicts and built-ins"),
        "topics": ("data", "language-reference"),
        "apis": (
            "table", "array", "dict", "dict.keys", "dict.values", "dict.items",
            "dict.get", "dict.set", "dict.update", "list.append", "list.set",
            "range", "len", "append", "is_dict", "computed_style", "fail", "str", "abs", "min", "max", "enumerate", "zip",
        ),
    },
    {
        "key": "animation",
        "title": ("动画与放映步骤", "Animation and presentation steps"),
        "topics": ("animation", "animation-keyframes", "animation-presentation", "animation-export"),
        "apis": ("step", "animate"),
    },
]

_API_TO_CAT = {
    name: cat for cat in API_CATEGORIES for name in cat["apis"]
}

PARAM_GROUPS = [
    (
        "data",
        ("数据与坐标轴", "Data and axes"),
        re.compile(
            r"^(x|y|z|c|r|theta|values|lower|upper|xerr|yerr|thetaerr|rerr|"
            r"x_axis|y_axis|x_edges|y_edges|theta_edges|r_edges|extent|origin|"
            r"levels|bins|weights|density|stat|cumulative|complementary|closed|"
            r"periodic|wrap|interpolation|zero_baseline|categories|ranges|"
            r"positions|widths|data_width|baseline|orientation|horizontal|vertical|"
            r"show_fliers|whis|bandwidth|points|scale|norm|center|boundaries|"
            r"vmin|vmax|under|over|projection|breaks|invert|reverse|domain|range|ticks|minor_ticks)$"
        ),
    ),
    (
        "geometry",
        ("几何、尺寸与定位", "Geometry, sizing and placement"),
        re.compile(
            r"^(size|width|height|offset|offset_space|anchor|target|rotation|rotate|"
            r"scale_x|scale_y|crop|fit|margins|plot_area|position|columns|gap|"
            r"length|thickness|radius|outer_radius|inner_radius|start|end|dx|dy|"
            r"angle|cx|cy|c1x|c1y|c2x|c2y|rx|ry|large_arc|sweep|commands|"
            r"shaft_width|head_width|head_length|bend|notch|bridge_width|junction|"
            r"start_offset|end_offset|start_space|end_space|clip|clip_path|frame)$"
        ),
    ),
    (
        "appearance",
        ("颜色、填充与描边", "Color, fill and stroke"),
        re.compile(
            r"^(color|colors|fill|fill_rule|background|opacity|alpha|cmap|color_scale|"
            r"border_.*|line_.*|marker.*|cap_size|start_head|end_head|head_.*|"
            r"stops|angle_unit|pattern|spacing|grid.*|spine.*|box_.*|whisker_.*|"
            r"median_.*|flier_.*|bar_.*|kde_.*|edge_.*)$"
        ),
    ),
    (
        "typography",
        ("文字、公式与标签", "Typography, math and labels"),
        re.compile(
            r"^(content|spans|source|font_.*|math_.*|line_height|letter_spacing|"
            r"align|valign|text_.*|wrap_width|max_width|label.*|tick_.*|"
            r"format|notation|exponent.*|title.*)$"
        ),
    ),
    (
        "style-effects",
        ("样式类、特效与动画", "Styling, effects and animation"),
        re.compile(
            r"^(class|style|stylesheet|effects|shadow.*|glow.*|reflection.*|"
            r"soft_edge.*|three_d|padding|duration|delay|easing|iterations|"
            r"direction|fill_mode|trigger|transition|params|textures|poster|"
            r"muted|loop|volume|fade_in|fade_out|trim_.*)$"
        ),
    ),
]


def api_slug(name: str) -> str:
    return name.replace(".", "-")


def api_category(name: str) -> dict:
    return _API_TO_CAT[name]


def validate_categories(api_entries: list[dict]) -> None:
    names = {e["name"] for e in api_entries}
    mapped = set(_API_TO_CAT)
    missing = sorted(names - mapped)
    extra = sorted(mapped - names)
    if missing or extra:
        raise ValueError(
            f"API_CATEGORIES mismatch: missing={missing}, extra={extra}"
        )


def format_param_type(param: dict, en: bool) -> str:
    t = param.get("type", "value")
    if param.get("values"):
        t = " | ".join(f'"{v}"' for v in param["values"])
        if "boolean" in param.get("type", ""):
            t += " | boolean"
        if param["name"] == "anchor" and "top_left" in param["values"]:
            t += " | self selector"
        if param["name"] == "position":
            t += " | (length,length)"
    unit = param.get("unit", "none")
    if unit != "none":
        unit_label = ("canvas unit" if en else "画布单位") if unit == "geometry" else unit
        t += f" / {unit_label}"
    return t


def receiver_prefix(name: str) -> tuple[str, str]:
    """Return (call_target, assign_prefix) for readable MATLAB-style syntax lines."""
    if "." in name:
        owner, method = name.split(".", 1)
        receiver = {
            "plot": "p",
            "document": "doc",
            "dict": "d",
            "list": "xs",
            "cmap": "cm",
            "path": "obj.path",
            "anchor": "pt",
            "instance": "inst",
            "canvas": "page",
            "step": "s",
            "arrow": "arrow",
        }.get(owner, owner)
        return f"{receiver}.{method}", "" if owner in {"document", "canvas", "step"} and method in {"add", "play"} else "res = "
    if name in {"add", "fuse"}:
        return f"page.{name}", "inst = "
    if name in {"step", "animate"}:
        return f"page.{name}", ""
    return name, "res = "


def build_syntax_lines(entry: dict) -> list[str]:
    name = entry["name"]
    target, assign = receiver_prefix(name)
    pos = entry.get("positional", [])
    req = entry.get("required", [])
    params = entry.get("parameters", [])
    param_names = [p["name"] for p in params]

    # Normalize required labels like "content / spans"
    req_named = [r for r in req if r in param_names and r not in pos]
    req_pos = [p for p in pos if p in req]

    lines: list[str] = []
    if not params:
        lines.append(f"{assign}{target}()")
        return lines

    # 1. Minimal required call
    min_args = list(req_pos) + [f"{r}=..." for r in req_named]
    if "content / spans" in req:
        lines.append(f'{assign}{target}("...")')
        lines.append(f"{assign}{target}(spans=[...])")
    elif min_args:
        lines.append(f"{assign}{target}({', '.join(min_args)})")
    elif pos:
        lines.append(f"{assign}{target}({', '.join(pos[:2])})")
    else:
        lines.append(f"{assign}{target}()")

    # 2. Full positional form if extra optional positional args exist
    if len(pos) > len(req_pos) and "content / spans" not in req:
        pos_line = f"{assign}{target}({', '.join(pos)})"
        if pos_line not in lines:
            lines.append(pos_line)

    # 3. Name-Value form
    has_optional_kv = len(params) > len(min_args)
    if has_optional_kv:
        prefix = ", ".join(min_args)
        kv_line = f"{assign}{target}({prefix + ', ' if prefix else ''}name=value, ...)"
        if kv_line not in lines:
            lines.append(kv_line)

    return lines


def group_parameters(entry: dict, en: bool) -> list[tuple[str, str, list[dict]]]:
    """Group parameters MATLAB-style: required/positional first, then semantic buckets."""
    params = entry.get("parameters", [])
    if not params:
        return []
    pos_set = set(entry.get("positional", []))
    req_tokens = set()
    for r in entry.get("required", []):
        for part in r.split("/"):
            req_tokens.add(part.strip())

    primary = [p for p in params if p["name"] in req_tokens or p["name"] in pos_set]
    rest = [p for p in params if p not in primary]

    groups: list[tuple[str, str, list[dict]]] = []
    if primary:
        groups.append(
            (
                "required-positional",
                "Required and positional arguments" if en else "必需与位置参数",
                primary,
            )
        )
    if not rest:
        return groups
    if len(rest) <= 10:
        groups.append(
            (
                "name-value",
                "Name-Value arguments" if en else "名称-值参数",
                rest,
            )
        )
        return groups

    buckets: dict[str, list[dict]] = {k: [] for k, _, _ in PARAM_GROUPS}
    other: list[dict] = []
    for p in rest:
        matched = False
        for key, _, pat in PARAM_GROUPS:
            if pat.match(p["name"]):
                buckets[key].append(p)
                matched = True
                break
        if not matched:
            other.append(p)
    for key, titles, _ in PARAM_GROUPS:
        if buckets[key]:
            groups.append((f"nv-{key}", titles[int(en)], buckets[key]))
    if other:
        groups.append(("nv-other", "Other options" if en else "其他选项", other))
    return groups


def render_param_table(params: list[dict], entry: dict, en: bool) -> str:
    key = "descriptionEn" if en else "description"
    req_tokens = {part.strip() for r in entry.get("required", []) for part in r.split("/")}
    pos_set = set(entry.get("positional", []))
    headers = (
        ("Parameter", "Type / unit", "Description and allowed values", "Default")
        if en
        else ("参数", "类型 / 单位", "含义与合法取值", "默认值 / 继承")
    )
    rows = []
    for p in params:
        pname = p["name"]
        badges = []
        if pname in req_tokens:
            badges.append('<span class="api-badge api-badge-req">' + ("required" if en else "必需") + "</span>")
        if pname in pos_set:
            badges.append('<span class="api-badge api-badge-pos">' + ("positional" if en else "位置") + "</span>")
        badge_html = (" " + " ".join(badges)) if badges else ""
        meaning = html.escape(p[key])
        if p.get("values"):
            val_items = "".join(
                f'<li><code>{html.escape(v)}</code>: {html.escape(p["valueDescriptions"][v]["en" if en else "zh"])}</li>'
                for v in p["values"]
            )
            meaning += f'<ul class="api-enum-list">{val_items}</ul>'
        default = p.get("default", "—")
        if p.get("defaultFrom"):
            default = ("inherits " if en else "继承 ") + p["defaultFrom"]
        rows.append(
            f'<tr id="param-{html.escape(pname)}">'
            f'<td><code>{html.escape(pname)}</code>{badge_html}</td>'
            f'<td><code>{html.escape(format_param_type(p, en))}</code></td>'
            f"<td>{meaning}</td>"
            f'<td><code>{html.escape(str(default))}</code></td>'
            f"</tr>"
        )
    return (
        '<table class="api-param-table"><thead><tr>'
        + "".join(f"<th>{h}</th>" for h in headers)
        + "</tr></thead><tbody>"
        + "".join(rows)
        + "</tbody></table>"
    )


def find_related_examples(name: str, manual_source: str, curated_examples: list[dict], root: Path) -> list[dict]:
    """Find up to 3 curated gallery examples that actually call this API."""
    leaf = name.split(".")[-1]
    is_method = "." in name or name in {"add", "fuse", "step", "animate"}
    pattern = re.compile(
        (r"\." if is_method else r"(?<![\w.])") + re.escape(leaf) + r"\s*\("
    )
    hits = []
    for ex in curated_examples:
        if not ex.get("listed") or ex["source"] == manual_source:
            continue
        path = root / ex["source"]
        if not path.is_file():
            continue
        if pattern.search(path.read_text(encoding="utf-8", errors="ignore")):
            hits.append(ex)
            if len(hits) >= 3:
                break
    return hits


def render_api_directory(page: dict, api_by_name: dict[str, dict], href_fn) -> str:
    """Render a categorized quick-jump directory of all 120 per-function reference pages."""
    en = page["lang"] == "en"
    cards = []
    for cat in API_CATEGORIES:
        links = []
        for name in cat["apis"]:
            if name not in api_by_name:
                continue
            url = href_fn("api-" + name)
            desc = api_by_name[name]["descriptionEn" if en else "description"]
            links.append(
                f'<a class="api-dir-link" href="{html.escape(url, quote=True)}" title="{html.escape(desc, quote=True)}">'
                f"<code>{html.escape(name)}</code></a>"
            )
        cards.append(
            f'<section class="api-dir-group" data-search="{html.escape(cat["title"][int(en)] + " " + " ".join(cat["apis"]), quote=True)}">'
            f"<h3>{html.escape(cat['title'][int(en)])}</h3>"
            f'<div class="api-dir-links">{"".join(links)}</div>'
            f"</section>"
        )
    heading = "Browse functions by category" if en else "按功能分类浏览独立函数参考页（120 项）"
    lead = (
        "Each function has a dedicated reference page with syntax signatures, an interactive live example, grouped arguments, and See Also links."
        if en
        else "每个公开接口均配有独立参考页，包含调用语法签名、在线可编辑交互示例、分组参数表与相关主题互链。"
    )
    return (
        f'<div class="api-directory">'
        f'<h2 id="function-directory">{heading}<a class="heading-anchor" href="#function-directory">#</a></h2>'
        f"<p>{lead}</p>"
        f'<div class="api-dir-grid">{"".join(cards)}</div>'
        f"</div>"
    )


def render_api_page(
    page: dict,
    entry: dict,
    *,
    api_by_name: dict[str, dict],
    manual_source: str,
    example_html: str,
    code_fn,
    picture_fn,
    href_fn,
    known_fn,
    title_fn,
    curated_examples: list[dict],
    root: Path,
) -> str:
    en = page["lang"] == "en"
    tr = lambda zh, eng: eng if en else zh
    name = entry["name"]
    slug = api_slug(name)
    cat = api_category(name)
    desc = entry["descriptionEn" if en else "description"]
    ret_text = entry["returns"]["en" if en else "zh"]
    ret_type = entry.get("returnType", "")

    # Breadcrumbs
    crumb = (
        '<nav class="api-breadcrumb" aria-label="Breadcrumb">'
        f'<a href="{href_fn("reference")}">{tr("参考与开发", "Reference")}</a>'
        ' <span aria-hidden="true">/</span> '
        f'<a href="{href_fn("interface-reference")}">{tr("公开接口参考", "Public API reference")}</a>'
        ' <span aria-hidden="true">/</span> '
        f'<span>{html.escape(cat["title"][int(en)])}</span>'
        "</nav>"
    )

    # Header
    kind_badge = (
        tr("方法", "Method")
        if ("." in name or name in {"add", "fuse", "step", "animate"})
        else tr("构造器 / 函数", "Function")
    )
    header = (
        f"{crumb}"
        f'<div class="api-header">'
        f'<h1><code>{html.escape(name)}</code></h1>'
        f'<span class="api-kind-badge">{kind_badge}</span>'
        f"</div>"
        f'<p class="api-lead">{html.escape(desc)}</p>'
    )

    # 1. Syntax
    syntax_code = "\n".join(build_syntax_lines(entry))
    syntax_section = (
        f'<h2 id="syntax">{tr("语法", "Syntax")}<a class="heading-anchor" href="#syntax">#</a></h2>'
        + code_fn(syntax_code, "lay", tr("调用语法", "Syntax"))
    )

    # 2. Description & Return value
    meta_rows = []
    if ret_type:
        meta_rows.append(
            f"<tr><th>{tr('返回类型', 'Return type')}</th><td><code>{html.escape(ret_type)}</code></td></tr>"
        )
    meta_rows.append(
        f"<tr><th>{tr('返回值说明', 'Returns')}</th><td>{html.escape(ret_text)}</td></tr>"
    )
    if entry.get("positional"):
        pos_str = ", ".join(f"<code>{html.escape(p)}</code>" for p in entry["positional"])
        meta_rows.append(
            f"<tr><th>{tr('位置参数顺序', 'Positional order')}</th><td>{pos_str}</td></tr>"
        )
    if entry.get("required"):
        req_str = ", ".join(f"<code>{html.escape(r)}</code>" for r in entry["required"])
        meta_rows.append(
            f"<tr><th>{tr('必需参数', 'Required')}</th><td>{req_str}</td></tr>"
        )
    desc_section = (
        f'<h2 id="description">{tr("说明与返回值", "Description and returns")}<a class="heading-anchor" href="#description">#</a></h2>'
        f'<table class="api-meta-table"><tbody>{"".join(meta_rows)}</tbody></table>'
    )

    # 3. Interactive Example + Related Curated Examples
    related_ex = find_related_examples(name, manual_source, curated_examples, root)
    related_ex_html = ""
    if related_ex:
        cards = []
        for ex in related_ex:
            ex_key = "example-" + ex["id"]
            if not known_fn(ex_key):
                continue
            cards.append(
                f'<a class="example-card" href="{href_fn(ex_key)}">'
                + picture_fn(page, ex["source"], ex["title"][int(en)])
                + f"<strong>{html.escape(ex['title'][int(en)])}</strong></a>"
            )
        if cards:
            related_ex_html = (
                f'<h3 id="more-examples">{tr("更多综合示例", "More examples")}<a class="heading-anchor" href="#more-examples">#</a></h3>'
                f'<div class="example-grid">{"".join(cards)}</div>'
            )

    examples_section = (
        f'<h2 id="examples">{tr("示例", "Examples")}<a class="heading-anchor" href="#examples">#</a></h2>'
        + example_html
        + related_ex_html
    )

    # 4. Grouped Arguments
    groups = group_parameters(entry, en)
    if groups:
        arg_blocks = []
        for gid, gtitle, gparams in groups:
            arg_blocks.append(
                f'<h3 id="{gid}">{html.escape(gtitle)} ({len(gparams)})<a class="heading-anchor" href="#{gid}">#</a></h3>'
                + render_param_table(gparams, entry, en)
            )
        args_section = (
            f'<h2 id="arguments">{tr("参数", "Arguments")}<a class="heading-anchor" href="#arguments">#</a></h2>'
            + "".join(arg_blocks)
        )
    else:
        args_section = (
            f'<h2 id="arguments">{tr("参数", "Arguments")}<a class="heading-anchor" href="#arguments">#</a></h2>'
            f"<p>{tr('此接口不接受参数。', 'This function takes no arguments.')}</p>"
        )

    # 5. See Also (Topic guides + Sibling APIs + Full table anchor)
    topic_links = [
        f'<a class="api-pill" href="{href_fn(t)}">{html.escape(title_fn(t))}</a>'
        for t in cat["topics"]
        if known_fn(t)
    ]
    sibling_links = [
        f'<a class="api-pill api-pill-code" href="{href_fn("api-" + s)}"><code>{html.escape(s)}</code></a>'
        for s in cat["apis"]
        if s != name and s in api_by_name and known_fn("api-" + s)
    ]
    all_ref_url = href_fn("interface-reference") + "#" + slug
    see_also = (
        f'<h2 id="see-also">{tr("另请参阅", "See also")}<a class="heading-anchor" href="#see-also">#</a></h2>'
        + (
            f'<p><strong>{tr("相关指南", "Related guides")}：</strong></p>'
            f'<div class="api-pill-row">{"".join(topic_links)}</div>'
            if topic_links
            else ""
        )
        + (
            f'<p><strong>{tr("同类接口", "Related functions")}：</strong></p>'
            f'<div class="api-pill-row">{"".join(sibling_links)}</div>'
            if sibling_links
            else ""
        )
        + f'<p><a href="{all_ref_url}">{tr("在公开接口总表中查看此条目 →", "View in the complete API table →")}</a></p>'
    )

    return header + syntax_section + examples_section + desc_section + args_section + see_also
