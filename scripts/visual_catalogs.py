"""Visual quick-reference catalogs: 87-colormap swatches and MATLAB-style Plot Types matrix."""

from __future__ import annotations

import html

PERCEPTUAL_CMAPS = {
    "viridis", "plasma", "inferno", "magma", "cividis",
    "twilight", "twilight_shifted", "berlin", "managua", "vanimo",
}

COLORBLIND_SAFE_CMAPS = {
    "viridis", "cividis", "plasma", "inferno", "magma",
    "okabe_ito", "RdBu", "BrBG", "PiYG", "PRGn", "PuOr",
    "berlin", "managua", "vanimo", "Blues", "Greys", "Oranges", "Purples",
}

CMAP_CATEGORIES = [
    ("sequential", ("顺序连续（Sequential）", "Sequential")),
    ("diverging", ("发散对称（Diverging）", "Diverging")),
    ("cyclic", ("周期循环（Cyclic）", "Cyclic")),
    ("qualitative", ("分类离散（Qualitative）", "Qualitative")),
    ("misc", ("其他预设（Misc）", "Miscellaneous")),
]

PLOT_TYPE_GROUPS = [
    {
        "key": "trends",
        "title": ("趋势、散点与不确定度", "Trends, scatter and uncertainty"),
        "items": [
            ("plot.line", "折线图", "Line plot", "按顺序连接采样点，支持虚线与标记"),
            ("plot.scatter", "散点图", "Scatter plot", "逐点颜色/尺寸/透明度映射第三变量"),
            ("plot.errorbar", "误差棒", "Error bars", "对称或非对称 xerr/yerr 测量不确定度"),
            ("plot.band", "置信/误差带", "Shaded band", "在 lower 与 upper 区间之间半透明填充"),
            ("plot.hline", "水平参考线", "Horizontal line", "跨绘图区常数值基线或阈值线"),
            ("plot.vline", "竖直参考线", "Vertical line", "标记临界时刻、波长或分界点"),
        ],
    },
    {
        "key": "categorical",
        "title": ("柱图、阶梯与面积", "Bars, steps and areas"),
        "items": [
            ("plot.bar", "柱状图", "Bar chart", "数据单位宽度的竖直/水平/分组柱形"),
            ("plot.step", "阶梯图", "Step plot", "pre / mid / post 离散分段变化"),
            ("plot.area", "面积图", "Area plot", "曲线至基线或极坐标/雷达闭合填充"),
        ],
    },
    {
        "key": "statistics",
        "title": ("统计分布", "Statistical distributions"),
        "items": [
            ("plot.hist", "直方图", "Histogram", "计数、密度或概率分布分箱"),
            ("plot.ecdf", "经验累积分布", "ECDF", "无需选箱宽的精确累积分布曲线"),
            ("plot.boxplot", "箱线图", "Box plot", "四分位数、须线与异常值汇总"),
            ("plot.violin", "小提琴图", "Violin plot", "核密度估计展示多峰与分布形态"),
        ],
    },
    {
        "key": "fields",
        "title": ("二维标量场与等值面", "2D scalar fields and contours"),
        "items": [
            ("plot.heatmap", "热图", "Heatmap", "均匀或非均匀网格的二维矩阵着色"),
            ("plot.contour", "等高线", "Contour lines", "规则采样场的显式级别等值线"),
            ("plot.contourf", "填充等高线", "Filled contours", "互不叠加的等值色带与共享色标"),
        ],
    },
    {
        "key": "decorations",
        "title": ("图表框架、多轴与装饰", "Charts, multiple axes and decorations"),
        "items": [
            ("plot", "图表画框", "Plot frame", "直角、极坐标或雷达投影与固定绘图区"),
            ("plot.add_axis", "命名辅助轴", "Named axis", "双轴、多轴与独立断轴绑定"),
            ("plot.legend", "图例", "Legend", "四角或物理坐标定位的多列图例"),
            ("plot.colorbar", "色标", "Colorbar", "四侧或手动定位的连续/离散色带"),
        ],
    },
]


def _hex_colors(packed: str) -> list[str]:
    return [f"#{packed[i:i + 6]}" for i in range(0, len(packed), 6)]


def _css_gradient(packed: str, category: str) -> str:
    colors = _hex_colors(packed)
    if not colors:
        return "#888888"
    if category == "qualitative" and len(colors) <= 24:
        n = len(colors)
        stops = []
        for idx, c in enumerate(colors):
            p0 = idx * 100.0 / n
            p1 = (idx + 1) * 100.0 / n
            stops.append(f"{c} {p0:.2f}%, {c} {p1:.2f}%")
        return f"linear-gradient(to right, {', '.join(stops)})"
    # Sample up to 20 evenly spaced stops for compact, smooth CSS rendering
    n = len(colors)
    samples = min(20, n)
    if samples <= 1:
        return colors[0]
    stops = []
    for i in range(samples):
        idx = round(i * (n - 1) / (samples - 1))
        pct = i * 100.0 / (samples - 1)
        stops.append(f"{colors[idx]} {pct:.1f}%")
    return f"linear-gradient(to right, {', '.join(stops)})"


def render_cmap_catalog(page: dict, cmaps_registry: dict) -> str:
    en = page["lang"] == "en"
    tr = lambda zh, eng: eng if en else zh
    presets = cmaps_registry.get("presets", [])
    aliases_by_target: dict[str, list[str]] = {}
    for alias, target in cmaps_registry.get("aliases", {}).items():
        aliases_by_target.setdefault(target, []).append(alias)

    filter_buttons = [
        ("all", tr(f"全部 ({len(presets)})", f"All ({len(presets)})")),
        ("colorblind", tr("色盲友好推荐", "Colorblind-safe")),
        ("perceptual", tr("感知均匀", "Perceptually uniform")),
        *[(k, t[int(en)]) for k, t in CMAP_CATEGORIES],
    ]
    btn_html = "".join(
        f'<button type="button" class="cmap-filter-btn" data-cmap-filter="{k}" '
        f'aria-pressed="{str(k == "all").lower()}">{html.escape(label)}</button>'
        for k, label in filter_buttons
    )

    sections = []
    for cat_key, cat_titles in CMAP_CATEGORIES:
        cat_presets = [p for p in presets if p.get("category") == cat_key]
        cards = []
        for preset in cat_presets:
            name = preset["name"]
            grad = _css_gradient(preset["colors"], cat_key)
            aliases = aliases_by_target.get(name, [])
            is_perc = name in PERCEPTUAL_CMAPS
            is_cb = name in COLORBLIND_SAFE_CMAPS
            badges = []
            if is_perc:
                badges.append(
                    f'<span class="cmap-badge cmap-badge-perc">{tr("感知均匀", "Perceptual")}</span>'
                )
            if is_cb:
                badges.append(
                    f'<span class="cmap-badge cmap-badge-cb">{tr("色盲友好", "Colorblind-safe")}</span>'
                )
            alias_note = (
                f'<span class="cmap-alias">{tr("别名", "alias")}: {", ".join(aliases)}</span>'
                if aliases
                else ""
            )
            search_str = " ".join([name, f"{name}_r", cat_key, *aliases]).lower()
            snippet = f'cmap("{name}")'
            cards.append(
                f'<div class="cmap-card" id="cmap-{html.escape(name)}" '
                f'data-cmap-cat="{html.escape(cat_key)}" '
                f'data-cmap-cb="{str(is_cb).lower()}" '
                f'data-cmap-perc="{str(is_perc).lower()}" '
                f'data-cmap-search="{html.escape(search_str, quote=True)}">'
                f'<div class="cmap-bar" style="background:{grad}" aria-hidden="true"></div>'
                f'<div class="cmap-meta">'
                f'<div class="cmap-head">'
                f'<code>{html.escape(name)}</code>'
                f'<button type="button" class="cmap-copy" data-copy="{html.escape(snippet, quote=True)}" '
                f'title="{html.escape(snippet, quote=True)}">{tr("复制", "Copy")}</button>'
                f"</div>"
                f'<div class="cmap-sub">'
                f'<span class="cmap-rev">{html.escape(name)}_r</span>'
                f"{alias_note}"
                f"{''.join(badges)}"
                f"</div>"
                f"</div>"
                f"</div>"
            )
        sections.append(
            f'<section class="cmap-section" data-cmap-section="{html.escape(cat_key)}">'
            f'<h4>{html.escape(cat_titles[int(en)])} ({len(cat_presets)})</h4>'
            f'<div class="cmap-grid">{"".join(cards)}</div>'
            f"</section>"
        )

    return (
        '<div class="cmap-catalog">'
        '<div class="cmap-toolbar">'
        f'<input type="search" id="cmap-filter" placeholder="{tr("筛选色图名称或别名（如 viridis、RdBu、okabe_ito）…", "Filter colormap name or alias (e.g. viridis, RdBu, okabe_ito)…")}">'
        '<output class="cmap-count" aria-live="polite"></output>'
        "</div>"
        f'<div class="cmap-filters">{btn_html}</div>'
        + "".join(sections)
        + "</div>"
    )


def render_plot_types_gallery(
    page: dict, api_by_name: dict[str, dict], picture_fn, href_fn, known_fn
) -> str:
    en = page["lang"] == "en"
    groups_html = []
    for group in PLOT_TYPE_GROUPS:
        cards = []
        for api_name, zh_label, en_label, zh_hint in group["items"]:
            entry = api_by_name.get(api_name)
            if not entry:
                continue
            slug = api_name.replace(".", "-")
            manual_src = f"examples/manual/{slug}.lay"
            target_key = "api-" + api_name
            href = href_fn(target_key) if known_fn(target_key) else href_fn("interface-reference") + "#" + slug
            label = en_label if en else zh_label
            hint = entry["descriptionEn"] if en else zh_hint
            cards.append(
                f'<a class="plot-type-card" href="{html.escape(href, quote=True)}">'
                + picture_fn(page, manual_src, f"{api_name} — {label}")
                + '<div class="plot-type-info">'
                + f'<strong><code>{html.escape(api_name)}</code> · {html.escape(label)}</strong>'
                + f"<span>{html.escape(hint)}</span>"
                + "</div>"
                + "</a>"
            )
        groups_html.append(
            f'<section class="plot-types-group">'
            f'<h3 id="plot-types-{group["key"]}">{html.escape(group["title"][int(en)])}'
            f'<a class="heading-anchor" href="#plot-types-{group["key"]}">#</a></h3>'
            f'<div class="plot-types-grid">{"".join(cards)}</div>'
            f"</section>"
        )
    return '<div class="plot-types-gallery">' + "".join(groups_html) + "</div>"
