//! Built-in `@laymesh/...` standard library modules and stylesheets.
//! Bundled offline into native, Python, Desktop, and WASM targets.

pub struct StdlibFile {
    pub path: &'static str,
    pub summary_zh: &'static str,
    pub summary_en: &'static str,
    pub source: &'static str,
}

pub const STDLIB_FILES: &[StdlibFile] = &[
    StdlibFile {
        path: "@laymesh/table.lcss",
        summary_zh: "表格标准库主题与间距预设",
        summary_en: "Table themes and spacing presets",
        source: include_str!("../assets/stdlib/table.lcss"),
    },
    StdlibFile {
        path: "@laymesh/table.lay",
        summary_zh: "自适应行高的网格表、斑马纹表和三线表",
        summary_en: "Grid, striped and three-rule tables with content-sized rows",
        source: include_str!("../assets/stdlib/table.lay"),
    },
    StdlibFile {
        path: "@laymesh/ppt/base.lcss",
        summary_zh: "PPT 标准库公共排版与语义基础样式",
        summary_en: "Shared base typography and semantic styles for PPT templates",
        source: include_str!("../assets/stdlib/ppt/base.lcss"),
    },
    StdlibFile {
        path: "@laymesh/ppt/academic.lcss",
        summary_zh: "清爽学术汇报主题样式表",
        summary_en: "Clean light academic presentation stylesheet",
        source: include_str!("../assets/stdlib/ppt/academic.lcss"),
    },
    StdlibFile {
        path: "@laymesh/ppt/modern_dark.lcss",
        summary_zh: "现代科技深色汇报主题样式表",
        summary_en: "Modern dark tech presentation stylesheet",
        source: include_str!("../assets/stdlib/ppt/modern_dark.lcss"),
    },
    StdlibFile {
        path: "@laymesh/ppt/common.lay",
        summary_zh: "PPT 标准库可组合母版挂件与版心分栏工具",
        summary_en: "Composable slide chrome widgets and region partitioners",
        source: include_str!("../assets/stdlib/ppt/common.lay"),
    },
    StdlibFile {
        path: "@laymesh/ppt/academic.lay",
        summary_zh: "清爽学术浅色 PPT 模板库（封面、章节、单栏、双栏、四宫格、致谢）",
        summary_en: "Academic light PPT template library (cover, section, slide, two_col, grid_2x2, ending)",
        source: include_str!("../assets/stdlib/ppt/academic.lay"),
    },
    StdlibFile {
        path: "@laymesh/ppt/modern_dark.lay",
        summary_zh: "现代深色科技 PPT 模板库（封面、章节、单栏、双栏、四宫格、致谢）",
        summary_en: "Modern dark PPT template library (cover, section, slide, two_col, grid_2x2, ending)",
        source: include_str!("../assets/stdlib/ppt/modern_dark.lay"),
    },
];

pub fn bundled_file(path: &str) -> Option<&'static str> {
    let normalized = if path.starts_with("@laymesh/")
        && std::path::Path::new(path).extension().is_none()
    {
        format!("{path}.lay")
    } else {
        path.to_owned()
    };
    STDLIB_FILES
        .iter()
        .find(|f| f.path == normalized)
        .map(|f| f.source)
}

pub fn bundled_modules() -> impl Iterator<Item = &'static StdlibFile> {
    STDLIB_FILES.iter().filter(|f| f.path.ends_with(".lay"))
}

pub fn bundled_lcss() -> impl Iterator<Item = &'static StdlibFile> {
    STDLIB_FILES
        .iter()
        .filter(|f| f.path.ends_with(".lcss") || f.path.ends_with(".css"))
}
