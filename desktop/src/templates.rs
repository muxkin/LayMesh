use crate::{
    lmpk,
    state::AppState,
    workspace::{WorkspaceInfo, open_path_internal},
};
use serde::Serialize;
use std::{fs, path::Path};
use tauri::{AppHandle, Manager};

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

plt = plot(
  size=(152mm, 70mm),
  x=axis(range=(0, 10), label=r"Frequency $\omega / \omega_0$"),
  y=axis(range=(0, 1.05), label="Normalized amplitude"),
)
plt.line(x=xs, y=y1, line_color="#10a47f", line_width=1.8pt, label="η = 0.2")
plt.line(x=xs, y=y2, line_color="#d4ab73", line_width=1.8pt, label="η = 0.5")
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

panel_a = rect(size=(90mm, 48mm), fill="#ffffff", border_color="#d7ddd8", border_width=0.4mm, border_radius=2.5mm)
panel_b = rect(size=(90mm, 48mm), fill="#ffffff", border_color="#d7ddd8", border_width=0.4mm, border_radius=2.5mm)
panel_c = rect(size=(90mm, 48mm), fill="#ffffff", border_color="#d7ddd8", border_width=0.4mm, border_radius=2.5mm)
panel_d = rect(size=(90mm, 48mm), fill="#ffffff", border_color="#d7ddd8", border_width=0.4mm, border_radius=2.5mm)

a = page.add(panel_a, offset=(12mm, 28mm))
b = page.add(panel_b, target=a.top_right, offset=(6mm, 0mm))
c = page.add(panel_c, target=a.bottom_left, offset=(0mm, 6mm))
d = page.add(panel_d, target=c.top_right, offset=(6mm, 0mm))

page.add(text("A  Free-energy potential", font_size=9pt, font_weight=700, color="#163b33"), target=a.top_left, offset=(4mm, 4mm))
page.add(formula(r"F(q) = U(q) - T S(q)", font_size=14pt, color="#0f766e"), anchor=center, target=a.center, offset=(0mm, 4mm))

ps = plot_style(tick_font_size=7pt)

pb = plot(size=(82mm, 34mm), style=ps, x=axis(range=(0, 6), ticks=[0, 2, 4, 6]), y=axis(range=(0, 1.2), ticks=[0, 0.6, 1.2]))
pb.line(x=[0, 1, 2, 3, 4, 5, 6], y=[0.1, 0.35, 0.72, 0.95, 0.88, 0.62, 0.40], line_color="#10a47f", line_width=1.4pt)
page.add(text("B  Dispersion relation", font_size=9pt, font_weight=700, color="#163b33"), target=b.top_left, offset=(4mm, 4mm))
page.add(pb, target=b.top_left, offset=(4mm, 11mm))

pc = plot(size=(82mm, 34mm), style=ps, x=axis(range=(0, 5), ticks=[0, 2.5, 5]), y=axis(range=(0, 1.0), ticks=[0, 0.5, 1.0]))
pc.scatter(x=[0.6, 1.4, 2.2, 3.1, 4.0, 4.6], y=[0.22, 0.48, 0.61, 0.78, 0.71, 0.86], marker_fill="#d4ab73", marker_size=2.2mm)
page.add(text("C  Phase coherence", font_size=9pt, font_weight=700, color="#163b33"), target=c.top_left, offset=(4mm, 4mm))
page.add(pc, target=c.top_left, offset=(4mm, 11mm))

pd = plot(size=(82mm, 34mm), style=ps, x=axis(range=(0, 5), ticks=[1, 2, 3, 4]), y=axis(range=(0, 1.1), ticks=[0, 0.5, 1.0]))
pd.bar(positions=[1, 2, 3, 4], values=[0.42, 0.76, 0.94, 0.63], fill="#163b33")
page.add(text("D  Relaxation scaling", font_size=9pt, font_weight=700, color="#163b33"), target=d.top_left, offset=(4mm, 4mm))
page.add(pd, target=d.top_left, offset=(4mm, 11mm))
"##;
            fs::write(dir.join("plate.lay"), src).map_err(|e| e.to_string())?;
            Ok("plate.lay".into())
        }
        "academic-deck" => {
            fs::create_dir_all(dir.join("slides")).map_err(|e| e.to_string())?;
            let deck = r##"doc = document(
  name="Field Atlas 学术演讲",
  meta={
    "author": "LayMesh Lab",
    "venue": "FIELD STUDIES / 2026",
    "date": "2026-12",
    "accent": "#0f766e",
  },
  transition=transition(name="InvertedPageCurl", duration=650ms, easing="ease-in-out")
)
doc.add(page(src="slides/01-cover.lay", id="cover", name="研究概览", meta={"section": "OVERVIEW"}, transition="none"))
doc.add(page(src="slides/02-method.lay", id="method", name="能量景观", meta={"section": "METHODOLOGY"}, transition=transition(name="cube", duration=650ms)))
doc.add(page(src="slides/03-outlook.lay", id="outlook", name="总结与展望", meta={"section": "OUTLOOK"}, transition=transition(name="fade", duration=500ms)))
"##;
            let s1 = r##""""
1. 开场介绍研究背景与核心问题。
2. 使用 @laymesh/ppt/academic 标准库模板，自动承接 .laydoc 的 author / venue / accent 元信息。
"""
import "@laymesh/ppt/academic" as academic

p = academic.cover(
    title="Field Atlas",
    subtitle="Computational landscapes in coupled materials science",
)
card = p.add(rect(size=p.body.size, class="ppt-callout"), target=p.body.top_left)
p.add(formula(r"\mathcal{F}[q] = \int \left(\frac{\kappa}{2}|\nabla q|^2 + f(q)\right)\mathrm{d}V", font_size=13pt, color="#0f766e"), anchor=center, target=card.center)
"##;
            let s2 = r##""""
1. 结合公式说明双参数自由能模型。
2. p.left 与 p.right 由双栏模板自动划分，随标题高度自适应，无需手写魔法偏移。
"""
import "@laymesh/ppt/academic" as academic

p = academic.two_col(
    title="Energy landscape",
    subtitle="Coupled damping and order-parameter relaxation",
    ratio=0.42,
)
box_l = p.add(rect(size=p.left.size, class="ppt-callout"), target=p.left.top_left)
p.add(formula(r"F(q) = U(q) - T S(q)", font_size=20pt, color="#0f766e"), anchor=center, target=box_l.center)

xs = [0, 1, 2, 3, 4, 5, 6, 7, 8]
ys = [0.2, 0.45, 0.82, 0.65, 0.40, 0.72, 0.94, 0.58, 0.25]
plt = plot(
  size=p.right.size,
  x=axis(range=(0, 8), label="Order parameter q"),
  y=axis(range=(0, 1.05), label="$F / F_0$"),
)
plt.line(x=xs, y=ys, line_color="#0f766e", line_width=2.2pt, label="Coupled mode")
plt.legend(position="top_right")
p.add(plt, target=p.right.top_left)
"##;
            let s3 = r##""""
总结核心贡献，开放现场提问；按 G 键可随时调出全页网格跳回任意页。
"""
import "@laymesh/ppt/academic" as academic

academic.ending(
    title="Questions & Discussion",
    subtitle="Thank you for listening.",
    contact="https://github.com/muxkin/LayMesh",
)
"##;
            fs::write(dir.join("deck.laydoc"), deck).map_err(|e| e.to_string())?;
            fs::write(dir.join("slides/01-cover.lay"), s1).map_err(|e| e.to_string())?;
            fs::write(dir.join("slides/02-method.lay"), s2).map_err(|e| e.to_string())?;
            fs::write(dir.join("slides/03-outlook.lay"), s3).map_err(|e| e.to_string())?;
            Ok("deck.laydoc".into())
        }
        "live-dashboard" => {
            let src = r##"# 动态实时数据看板
page = canvas(size=(320mm, 180mm), background="#0f1216", stylesheet="@laymesh/animate.css")
page.add(text("LIVE TELEMETRY / LAYMESH", font_size=9pt, color="#66dbb4"), offset=(18mm, 14mm))
page.add(text("Real-time Signal Dashboard", font_size=22pt, font_weight=700, color="#e8ecef"), offset=(18mm, 24mm))

c1 = page.add(rect(size=(88mm, 46mm), fill="#151921", border_color="#243040", border_width=0.4mm, border_radius=4mm), offset=(18mm, 44mm))
c2 = page.add(rect(size=(88mm, 46mm), fill="#151921", border_color="#243040", border_width=0.4mm, border_radius=4mm), target=c1.top_right, offset=(10mm, 0mm))
c3 = page.add(rect(size=(88mm, 46mm), fill="#151921", border_color="#243040", border_width=0.4mm, border_radius=4mm), target=c2.top_right, offset=(10mm, 0mm))

v1 = page.add(text("0.842 a.u.", font_size=22pt, font_weight=700, color="#34d399"), target=c1.top_left, offset=(8mm, 20mm))
v2 = page.add(text("8.2 ms", font_size=22pt, font_weight=700, color="#e8ecef"), target=c2.top_left, offset=(8mm, 20mm))
v3 = page.add(text("4K · 120Hz", font_size=22pt, font_weight=700, color="#e6b675"), target=c3.top_left, offset=(8mm, 20mm))
page.add(text("AMPLITUDE", font_size=8pt, color="#82909c"), target=c1.top_left, offset=(8mm, 8mm))
page.add(text("FRAME BUDGET", font_size=8pt, color="#82909c"), target=c2.top_left, offset=(8mm, 8mm))
page.add(text("RESOLUTION", font_size=8pt, color="#82909c"), target=c3.top_left, offset=(8mm, 8mm))

bar = page.add(rect(size=(284mm, 62mm), fill="#151921", border_color="#243040", border_width=0.4mm, border_radius=4mm), offset=(18mm, 102mm))
page.add(text("Harmonic spectrum sweep", font_size=10pt, color="#aab3bd"), target=bar.top_left, offset=(8mm, 6mm))

sig = plot(
  size=(268mm, 42mm),
  x=axis(range=(0, 10)),
  y=axis(range=(0, 1.1)),
  style=plot_style(color="#82909c", line_color="#334155", grid_color="#1e293b"),
)
sig.line(
  x=[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
  y=[0.24, 0.62, 0.41, 0.88, 0.55, 0.94, 0.68, 0.79, 0.46, 0.72, 0.58],
  line_color="#34d399",
  line_width=1.8pt,
)
chart_inst = page.add(sig, target=bar.top_left, offset=(8mm, 16mm))

intro = page.step(name="KPI Entrance")
intro.animate(v1, class="animate__animated animate__fadeInUp", duration=450ms)
intro.animate(v2, class="animate__animated animate__fadeInUp", duration=450ms, delay=120ms, start="with-previous")
intro.animate(v3, class="animate__animated animate__fadeInUp", duration=450ms, delay=240ms, start="with-previous")
intro.animate(chart_inst, class="animate__animated animate__fadeIn", duration=550ms, delay=280ms, start="with-previous")
"##;
            fs::write(dir.join("dashboard.lay"), src).map_err(|e| e.to_string())?;
            Ok("dashboard.lay".into())
        }
        "vector-poster" => {
            let src = r##"# A4 矢量概念海报
page = canvas(size=(210mm, 297mm), background="#e6d3bd")
page.add(text("VECTOR STUDIES / 2026", font_size=9pt, color="#5f4a37"), offset=(20mm, 22mm))
page.add(text("Form &\nField", font_size=54pt, font_weight=700, color="#231c15"), offset=(20mm, 40mm))
page.add(ellipse(size=(110mm, 110mm), fill=radial_gradient(stops=[(0, "#10a47f"), (1, "#163b33")])), offset=(78mm, 130mm), opacity=0.92)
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
pub async fn open_template_draft(
    app: AppHandle,
    template_id: String,
) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        let now = lmpk::now_unix();
        let pid = std::process::id();
        let safe_id: String = template_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        let slug = if safe_id.is_empty() {
            "draft".to_string()
        } else {
            safe_id
        };
        let drafts_root = lmpk::drafts_root(&app_clone);
        let mut draft_id = format!("{slug}-{now:x}");
        let mut draft_dir = drafts_root.join(&draft_id);
        let mut suffix = 1u32;
        while draft_dir.exists() {
            draft_id = format!("{slug}-{now:x}-{pid}-{suffix}");
            draft_dir = drafts_root.join(&draft_id);
            suffix += 1;
        }

        let entry_name = write_template_files(&template_id, &draft_dir)?;
        let meta_title = catalog()
            .into_iter()
            .find(|t| t.id == template_id)
            .map(|t| t.title)
            .unwrap_or_else(|| "未命名草稿".into());
        lmpk::write_draft_meta(
            &draft_dir,
            &lmpk::DraftMeta {
                id: draft_id,
                template_id,
                title: meta_title,
                entry: entry_name.clone(),
                page_count: 1,
                width_mm: 160.0,
                height_mm: 90.0,
                created_unix: now,
                updated_unix: now,
            },
        );
        let info = open_path_internal(&app_clone, &state, &draft_dir.join(&entry_name))?;
        lmpk::update_draft_metadata_from_state(&state, &draft_dir, true);
        Ok(info)
    })
    .await
    .map_err(|e| format!("打开模板草稿失败: {e}"))?
}

#[tauri::command]
pub async fn create_from_template(
    app: AppHandle,
    template_id: String,
    target_path: String,
    as_lmpk: bool,
) -> Result<WorkspaceInfo, String> {
    let app_clone = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let state = app_clone.state::<AppState>();
        if as_lmpk {
            let lmpk_path = Path::new(&target_path);
            let stage_dir = lmpk::session_dir_for_lmpk(&app_clone, lmpk_path);
            // Release any active watcher before cleaning stage_dir on Windows.
            state.workspace.write().unwrap().watcher = None;
            if stage_dir.exists() {
                let _ = fs::remove_dir_all(&stage_dir);
            }
            let entry_name = write_template_files(&template_id, &stage_dir)?;
            let entry_abs = stage_dir.join(&entry_name);
            // Compile once to render cover preview.png into the new .lmpk!
            let _ = open_path_internal(&app_clone, &state, &entry_abs)?;
            lmpk::pack_directory_to_lmpk(&state, &stage_dir, Some(&entry_abs), lmpk_path)?;
            open_path_internal(&app_clone, &state, lmpk_path)
        } else {
            let dir = Path::new(&target_path);
            let entry_name = write_template_files(&template_id, dir)?;
            open_path_internal(&app_clone, &state, &dir.join(entry_name))
        }
    })
    .await
    .map_err(|e| format!("创建模板任务失败: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use laymesh_render::workspace_compiler::{CompileOutcome, WorkspaceCompiler};
    use std::{
        collections::BTreeMap,
        sync::{Arc, atomic::AtomicU64},
    };

    #[test]
    fn all_builtin_templates_compile_cleanly() {
        let root = std::env::temp_dir().join(format!("laymesh-tpl-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let compiler = WorkspaceCompiler::new();
        let latest_gen = Arc::new(AtomicU64::new(0));

        for tpl in catalog() {
            let dir = root.join(&tpl.id);
            let entry_name = write_template_files(&tpl.id, &dir)
                .unwrap_or_else(|e| panic!("write_template_files({}) failed: {e}", tpl.id));
            let entry = dir.join(&entry_name);
            let gen_id = latest_gen.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            let outcome = compiler
                .compile_entry(&entry, BTreeMap::new(), latest_gen.clone(), gen_id)
                .unwrap_or_else(|e| panic!("compile_entry({}) failed: {e}", tpl.id));
            let CompileOutcome::Ready(out) = outcome else {
                panic!("template {} unexpectedly cancelled", tpl.id);
            };
            assert!(
                out.error.is_none(),
                "template '{}' failed to compile: {:?}",
                tpl.id,
                out.error
            );
            assert!(
                !out.pages.is_empty(),
                "template '{}' produced 0 pages",
                tpl.id
            );
            for p in &out.pages {
                let non_font_warnings: Vec<_> = p
                    .warnings
                    .iter()
                    .filter(|w| w.code != "W_FONT")
                    .collect();
                assert!(
                    non_font_warnings.is_empty(),
                    "template '{}' page '{}' emitted warnings: {:?}",
                    tpl.id,
                    p.meta.name,
                    non_font_warnings
                );
            }
            if tpl.id == "academic-deck" {
                assert_eq!(out.pages.len(), 3);
                assert!(out.pages.iter().all(|p| p.meta.speaker_notes.is_some()));
                // Each slide imports the bundled academic module and must also work
                // as a standalone preview without the deck's metadata.
                for slide in ["01-cover.lay", "02-method.lay", "03-outlook.lay"] {
                    let entry = dir.join("slides").join(slide);
                    let generation =
                        latest_gen.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                    let CompileOutcome::Ready(preview) = compiler
                        .compile_entry(&entry, BTreeMap::new(), latest_gen.clone(), generation)
                        .unwrap_or_else(|e| panic!("compile {slide} standalone: {e}"))
                    else {
                        panic!("{slide} cancelled");
                    };
                    assert!(
                        preview.error.is_none(),
                        "{slide} standalone failed: {:?}",
                        preview.error
                    );
                    assert_eq!(preview.pages.len(), 1, "{slide} standalone page count");
                }
            }
            if tpl.id == "live-dashboard" {
                assert!(out.pages[0].meta.has_animation);
            }
        }
        let _ = fs::remove_dir_all(&root);
    }
}
