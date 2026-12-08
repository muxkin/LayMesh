use crate::{
    lmpk,
    state::AppState,
    workspace::{WorkspaceInfo, open_path_internal},
};
use serde::Serialize;
use std::{fs, path::Path};
use tauri::{AppHandle, State};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TemplateMeta {
    pub id: String,
    pub title: String,
    pub badge: String,
    pub description: String,
    pub dimensions: String,
    pub entry_name: String,
}

pub fn catalog() -> Vec<TemplateMeta> {
    vec![
        TemplateMeta {
            id: "nature-figure".into(),
            title: "Nature 风格科研单图".into(),
            badge: "FIGURE".into(),
            description: "单栏/双栏毫米精确科研曲线图，内置坐标轴、误差区与图例".into(),
            dimensions: "180 × 110 mm".into(),
            entry_name: "figure.lay".into(),
        },
        TemplateMeta {
            id: "research-plate".into(),
            title: "多面板学术组图".into(),
            badge: "PLATE".into(),
            description: "A/B/C/D 四面板对齐出版级组图，含公式与物理标尺".into(),
            dimensions: "210 × 140 mm".into(),
            entry_name: "plate.lay".into(),
        },
        TemplateMeta {
            id: "academic-deck".into(),
            title: "16:9 学术演讲文稿".into(),
            badge: "DECK".into(),
            description: "多页 .laydoc 演讲套件，内置 WebGL2 翻页转场与演讲备注".into(),
            dimensions: "320 × 180 mm · 3 页".into(),
            entry_name: "deck.laydoc".into(),
        },
        TemplateMeta {
            id: "live-dashboard".into(),
            title: "动态数据看板".into(),
            badge: "DASHBOARD".into(),
            description: "深色实时监测仪表板，带时间轴平滑动画与指标卡片".into(),
            dimensions: "320 × 180 mm".into(),
            entry_name: "dashboard.lay".into(),
        },
        TemplateMeta {
            id: "vector-poster".into(),
            title: "矢量概念海报".into(),
            badge: "POSTER".into(),
            description: "高对比学术研讨会海报模板，渐变背景与几何构图".into(),
            dimensions: "210 × 297 mm (A4)".into(),
            entry_name: "poster.lay".into(),
        },
        TemplateMeta {
            id: "blank-canvas".into(),
            title: "空白毫米画布".into(),
            badge: "CANVAS".into(),
            description: "极简 160 × 90 mm 物理画布骨架，随时自由创作".into(),
            dimensions: "160 × 90 mm".into(),
            entry_name: "main.lay".into(),
        },
    ]
}

fn write_template_files(id: &str, dir: &Path) -> Result<String, String> {
    fs::create_dir_all(dir).map_err(|e| format!("创建模板目录失败: {e}"))?;
    match id {
        "nature-figure" => {
            let src = r##"# Nature 风格科研光谱图
page = canvas(size=(180mm, 110mm), background="#fbfaf6")

page.add(text("FIG. 01 / SPECTROSCOPY", font_size=7.5pt, color="#0f766e"), offset=(12mm, 8mm))
page.add(text("Spectral response under coupled damping", font_size=14pt, font_weight=700, color="#163b33"), offset=(12mm, 14mm))

xs = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
y1 = [0.10, 0.16, 0.42, 0.78, 0.54, 0.36, 0.68, 0.91, 0.62, 0.28, 0.14]
y2 = [0.08, 0.12, 0.25, 0.56, 0.72, 0.48, 0.44, 0.76, 0.80, 0.42, 0.18]

plt = plot(size=(152mm, 70mm), x=axis(range=(0, 10), label="Frequency ω / ω₀"), y=axis(range=(0, 1.05), label="Normalized amplitude"))
plt.line(x=xs, y=y1, color="#10a47f", stroke_width=1.8pt, label="η = 0.2")
plt.line(x=xs, y=y2, color="#d4ab73", stroke_width=1.8pt, label="η = 0.5")
plt.legend(position="top_right")
page.add(plt, offset=(14mm, 28mm))
"##;
            fs::write(dir.join("figure.lay"), src).map_err(|e| e.to_string())?;
            Ok("figure.lay".into())
        }
        "research-plate" => {
            let src = r##"# 多面板学术出版组图 (A–D)
page = canvas(size=(210mm, 140mm), background="#f6f4eb")
page.add(text("RESEARCH PLATE · MULTI-PANEL FIGURE", font_size=8pt, color="#10a47f"), offset=(12mm, 8mm))
page.add(text("Coupled field topology and spectral evolution", font_size=15pt, font_weight=700, color="#163b33"), offset=(12mm, 14mm))

panel_a = rect(size=(90mm, 48mm), fill="#ffffff", stroke="#d7ddd8", stroke_width=0.4mm, border_radius=2.5mm)
panel_b = rect(size=(90mm, 48mm), fill="#ffffff", stroke="#d7ddd8", stroke_width=0.4mm, border_radius=2.5mm)
panel_c = rect(size=(90mm, 48mm), fill="#ffffff", stroke="#d7ddd8", stroke_width=0.4mm, border_radius=2.5mm)
panel_d = rect(size=(90mm, 48mm), fill="#ffffff", stroke="#d7ddd8", stroke_width=0.4mm, border_radius=2.5mm)

a = page.add(panel_a, offset=(12mm, 28mm))
b = page.add(panel_b, target=a.top_right, offset=(6mm, 0mm))
c = page.add(panel_c, target=a.bottom_left, offset=(0mm, 6mm))
d = page.add(panel_d, target=c.top_right, offset=(6mm, 0mm))

page.add(text("A  Free-energy potential", font_size=9pt, font_weight=700, color="#163b33"), target=a.top_left, offset=(4mm, 4mm))
page.add(formula(r"F(q) = U(q) - T S(q)", font_size=14pt, color="#0f766e"), target=a.center, offset=(-24mm, -4mm))
page.add(text("B  Dispersion relation", font_size=9pt, font_weight=700, color="#163b33"), target=b.top_left, offset=(4mm, 4mm))
page.add(text("C  Phase coherence", font_size=9pt, font_weight=700, color="#163b33"), target=c.top_left, offset=(4mm, 4mm))
page.add(text("D  Relaxation scaling", font_size=9pt, font_weight=700, color="#163b33"), target=d.top_left, offset=(4mm, 4mm))
"##;
            fs::write(dir.join("plate.lay"), src).map_err(|e| e.to_string())?;
            Ok("plate.lay".into())
        }
        "academic-deck" => {
            fs::create_dir_all(dir.join("slides")).map_err(|e| e.to_string())?;
            let deck = r##"doc = document(
  name="Field Atlas 学术演讲",
  transition=transition(name="InvertedPageCurl", duration=650ms, easing="ease-in-out")
)
doc.add(page(src="slides/01-cover.lay", id="cover", name="研究概览", transition="none"))
doc.add(page(src="slides/02-method.lay", id="method", name="能量景观", transition=transition(name="cube", duration=650ms)))
doc.add(page(src="slides/03-outlook.lay", id="outlook", name="总结与展望", transition=transition(name="fade", duration=500ms)))
"##;
            let s1 = r##"page = canvas(size=(320mm, 180mm), background="#102925")
notes("1. 开场介绍研究背景与核心问题。\n2. 强调毫米级物理排版与 4K 硬件加速演示。")
page.add(text("FIELD STUDIES / 2026", font_size=10pt, color="#66dbb4"), offset=(26mm, 28mm))
page.add(text("Field Atlas", font_size=46pt, font_weight=700, color="#f6f4eb"), offset=(26mm, 46mm))
page.add(text("Computational landscapes in materials science", font_size=16pt, color="#a7d8c9"), offset=(26mm, 84mm))
page.add(rect(size=(64mm, 1.5mm), fill="#10a47f"), offset=(26mm, 102mm))
page.add(text("LayMesh Desktop · 4K Presentation Deck", font_size=11pt, color="#82b3a5"), offset=(26mm, 146mm))
"##;
            let s2 = r##"page = canvas(size=(320mm, 180mm), background="#f6f4eb")
notes("1. 结合公式说明双参数自由能模型。\n2. 按住画布拖动可使用激光笔或荧光笔标注重点。")
page.add(text("02 / METHODOLOGY", font_size=10pt, color="#10a47f"), offset=(24mm, 20mm))
page.add(text("Energy landscape", font_size=32pt, font_weight=700, color="#163b33"), offset=(24mm, 32mm))
page.add(formula(r"F(q) = U(q) - T S(q)", font_size=22pt, color="#0d9472"), offset=(24mm, 78mm))
xs = [0, 1, 2, 3, 4, 5, 6, 7, 8]
ys = [0.2, 0.45, 0.82, 0.65, 0.40, 0.72, 0.94, 0.58, 0.25]
plt = plot(size=(140mm, 92mm), x_label="Order parameter q", y_label="F / F₀")
plt.line(xs, ys, color="#10a47f", stroke_width=2.2pt, label="Coupled mode")
page.add(plt, offset=(154mm, 44mm))
"##;
            let s3 = r##"page = canvas(size=(320mm, 180mm), background="#102925")
notes("总结三点核心贡献，开放现场提问；按 G 键可随时调出全页网格跳回任意页。")
page.add(text("03 / OUTLOOK", font_size=10pt, color="#66dbb4"), offset=(26mm, 28mm))
page.add(text("Questions & Discussion", font_size=36pt, font_weight=700, color="#f6f4eb"), offset=(26mm, 54mm))
page.add(text("Thank you for listening.", font_size=16pt, color="#a7d8c9"), offset=(26mm, 92mm))
"##;
            fs::write(dir.join("deck.laydoc"), deck).map_err(|e| e.to_string())?;
            fs::write(dir.join("slides/01-cover.lay"), s1).map_err(|e| e.to_string())?;
            fs::write(dir.join("slides/02-method.lay"), s2).map_err(|e| e.to_string())?;
            fs::write(dir.join("slides/03-outlook.lay"), s3).map_err(|e| e.to_string())?;
            Ok("deck.laydoc".into())
        }
        "live-dashboard" => {
            let src = r##"# 动态实时数据看板
page = canvas(size=(320mm, 180mm), background="#0f1216")
page.add(text("LIVE TELEMETRY / LAYMESH", font_size=9pt, color="#66dbb4"), offset=(18mm, 14mm))
page.add(text("Real-time Signal Dashboard", font_size=22pt, font_weight=700, color="#e8ecef"), offset=(18mm, 24mm))

c1 = page.add(rect(size=(88mm, 46mm), fill="#151921", stroke="#243040", stroke_width=0.4mm, border_radius=4mm), offset=(18mm, 44mm))
c2 = page.add(rect(size=(88mm, 46mm), fill="#151921", stroke="#243040", stroke_width=0.4mm, border_radius=4mm), target=c1.top_right, offset=(10mm, 0mm))
c3 = page.add(rect(size=(88mm, 46mm), fill="#151921", stroke="#243040", stroke_width=0.4mm, border_radius=4mm), target=c2.top_right, offset=(10mm, 0mm))

page.add(text("AMPLITUDE", font_size=8pt, color="#82909c"), target=c1.top_left, offset=(8mm, 8mm))
page.add(text("0.842 a.u.", font_size=22pt, font_weight=700, color="#34d399"), target=c1.top_left, offset=(8mm, 20mm))
page.add(text("FRAME BUDGET", font_size=8pt, color="#82909c"), target=c2.top_left, offset=(8mm, 8mm))
page.add(text("8.2 ms", font_size=22pt, font_weight=700, color="#e8ecef"), target=c2.top_left, offset=(8mm, 20mm))
page.add(text("RESOLUTION", font_size=8pt, color="#82909c"), target=c3.top_left, offset=(8mm, 8mm))
page.add(text("4K · 120Hz", font_size=22pt, font_weight=700, color="#e6b675"), target=c3.top_left, offset=(8mm, 20mm))

bar = page.add(rect(size=(284mm, 62mm), fill="#151921", stroke="#243040", stroke_width=0.4mm, border_radius=4mm), offset=(18mm, 102mm))
page.add(text("Harmonic spectrum sweep", font_size=10pt, color="#aab3bd"), target=bar.top_left, offset=(8mm, 7mm))
"##;
            fs::write(dir.join("dashboard.lay"), src).map_err(|e| e.to_string())?;
            Ok("dashboard.lay".into())
        }
        "vector-poster" => {
            let src = r##"# A4 矢量概念海报
page = canvas(size=(210mm, 297mm), background="#e6d3bd")
page.add(text("VECTOR STUDIES / 2026", font_size=9pt, color="#5f4a37"), offset=(20mm, 22mm))
page.add(text("Form &\nField", font_size=54pt, font_weight=700, color="#231c15"), offset=(20mm, 40mm))
page.add(ellipse(size=(110mm, 110mm), fill=radial_gradient(stops=[(0, "#10a47f"), (1, "#163b33")]), opacity=0.92), offset=(78mm, 130mm))
page.add(rect(size=(170mm, 0.6mm), fill="#231c15"), offset=(20mm, 258mm))
page.add(text("LAYMESH DESKTOP · MILLIMETRE PRECISION", font_size=8.5pt, color="#3d3126"), offset=(20mm, 266mm))
"##;
            fs::write(dir.join("poster.lay"), src).map_err(|e| e.to_string())?;
            Ok("poster.lay".into())
        }
        _ => {
            let src = r##"# 空白毫米画布
page = canvas(size=(160mm, 90mm), background="#f6f4eb")
page.add(text("Hello LayMesh", font_size=18pt, font_weight=700, color="#163b33"), offset=(18mm, 34mm))
page.add(rect(size=(36mm, 2mm), fill="#10a47f"), offset=(18mm, 48mm))
"##;
            fs::write(dir.join("main.lay"), src).map_err(|e| e.to_string())?;
            Ok("main.lay".into())
        }
    }
}

#[tauri::command]
pub fn list_templates() -> Vec<TemplateMeta> {
    catalog()
}

#[tauri::command]
pub fn create_from_template(
    app: AppHandle,
    state: State<'_, AppState>,
    template_id: String,
    target_path: String,
    as_lmpk: bool,
) -> Result<WorkspaceInfo, String> {
    if as_lmpk {
        let lmpk_path = Path::new(&target_path);
        let stage_dir = lmpk::session_dir_for_lmpk(&app, lmpk_path);
        if stage_dir.exists() {
            let _ = fs::remove_dir_all(&stage_dir);
        }
        let entry_name = write_template_files(&template_id, &stage_dir)?;
        let entry_abs = stage_dir.join(&entry_name);
        // Compile once to render cover preview.png into the new .lmpk!
        let _ = open_path_internal(&app, &state, &entry_abs)?;
        lmpk::pack_directory_to_lmpk(&state, &stage_dir, Some(&entry_abs), lmpk_path)?;
        open_path_internal(&app, &state, lmpk_path)
    } else {
        let dir = Path::new(&target_path);
        let entry_name = write_template_files(&template_id, dir)?;
        open_path_internal(&app, &state, &dir.join(entry_name))
    }
}
