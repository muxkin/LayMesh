use laymesh_core::{
    engine::compile_source,
    model::{Host, Scene},
};
fn scene(body: &str) -> Scene {
    let mut host = Host::default();
    host.files.insert(
        "/font.ttf".into(),
        include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
    );
    compile_source(
        &format!(
            "p=canvas(size=(160mm,90mm),font_family=\"/font.ttf\")\np.add({body},offset=(5mm,5mm))"
        ),
        "/text.lay",
        host,
    )
    .unwrap()
}
#[test]
fn overflow_preserves_frame_content_and_type_size() {
    let s = scene(r#"text("ABC",size=(1mm,2mm),font_size=10mm)"#);
    let n = s.nodes[0].to_json();
    assert_eq!(
        s.warnings
            .iter()
            .filter(|w| w.code == "W_TEXT_OVERFLOW")
            .count(),
        2
    );
    assert_eq!(n["width"], 1.);
    assert_eq!(n["height"], 2.);
    assert_eq!(n["content"], "ABC");
    assert_eq!(n["textLayout"]["lineCount"], 3);
    assert!(n["textLayout"]["height"].as_f64().unwrap() > 30.);
    for run in n["runs"].as_array().unwrap() {
        assert_eq!(run["fontSize"], 10.)
    }
}
#[test]
fn atomic_formula_can_overflow_without_replacement() {
    let s = scene(r#"text("$x^2+y^2$",size=(1mm,auto))"#);
    assert!(s.warnings.iter().any(|w| w.code == "W_TEXT_OVERFLOW"));
    assert_eq!(s.nodes[0].to_json()["runs"][0]["kind"], "formula");
}
#[test]
fn markdown_keeps_raw_dollars_code_and_math_separate() {
    let s = scene(
        r###"md("## Title\n\n**bold** and *light*\n\n1. Item\n2. Next\n\n`$x$` and $y^2$")"###,
    );
    let n = s.nodes[0].to_json();
    let text = n["content"].as_str().unwrap();
    assert!(
        text.contains("Title\nbold and light\n1. Item\n2. Next"),
        "{text:?}"
    );
    assert!(text.contains("$x$"));
    let runs = n["runs"].as_array().unwrap();
    assert_eq!(runs.iter().filter(|r| r["kind"] == "formula").count(), 1);
    assert!(runs[0]["fontSize"].as_f64().unwrap() > runs[1]["fontSize"].as_f64().unwrap());
}
#[test]
fn optimized_wrap_balances_lines_and_respects_hard_breaks() {
    let first = |mode: &str| {
        let s = scene(&format!(
            r#"text("aa aa aa a\nEND",font_size=5mm,size=(22mm,auto),linebreak={mode})"#
        ));
        let n = s.nodes[0].to_json();
        let runs = n["runs"].as_array().unwrap();
        assert_eq!(runs.last().unwrap()["content"], "END");
        runs[0]["content"].as_str().unwrap().to_owned()
    };
    assert_eq!(first("greedy"), "aa aa aa");
    assert_eq!(first("optimized"), "aa aa");
}
#[test]
fn justified_cjk_expands_legal_gaps_except_on_last_line() {
    let normal = scene(r#"text("中文排版",font_size=10mm,size=(15mm,auto))"#);
    let aligned = scene(r#"text("中文排版",font_size=10mm,size=(15mm,auto),align=justify)"#);
    let a = normal.nodes[0].to_json();
    let b = aligned.nodes[0].to_json();
    assert!(b["runs"][1]["x"].as_f64().unwrap() > a["runs"][1]["x"].as_f64().unwrap());
    assert_eq!(a["runs"][3]["x"], b["runs"][3]["x"]);
}
#[test]
fn invalid_dimensions_still_fail() {
    for size in ["(10mm,0mm)", "(-1mm,auto)"] {
        assert!(
            compile_source(
                &format!(
                    r#"p=canvas(size=(90mm,50mm))
p.add(text("x",size={size}))"#
                ),
                "/t.lay",
                Host::default()
            )
            .is_err()
        );
    }
}

#[test]
fn optimized_chinese_keeps_closing_punctuation_off_the_next_line() {
    let s = scene(r#"text("中文，排版",font_size=10mm,size=(15mm,auto),linebreak=optimized)"#);
    let node = s.nodes[0].to_json();
    // The fixture has no Chinese face, so each missing glyph is a 7 mm box.
    let runs = node["runs"].as_array().unwrap();
    assert_ne!(runs[0]["baseline"], runs[1]["baseline"]);
    assert_eq!(runs[1]["baseline"], runs[2]["baseline"]);
}

#[test]
fn markdown_triple_quotes_preserve_headings_and_relative_indentation() {
    for quote in ["'''", "\"\"\""] {
        for indent in ["", "    "] {
            let body = format!(
                "md(\n{indent}{quote}\n{indent}# Heading\n{indent}Body  \n{indent}Next\n{indent}{quote})"
            );
            let node = scene(&body).nodes[0].to_json();
            assert_eq!(node["content"], "Heading\nBody\nNext");
            assert!(
                node["runs"][0]["fontSize"].as_f64().unwrap()
                    > node["runs"][1]["fontSize"].as_f64().unwrap()
            );
        }
    }
    let n = scene("md('''\n    # Title\n\n        **literal**\n    ''')").nodes[0].to_json();
    assert!(n["content"].as_str().unwrap().contains("**literal**"));
}

#[test]
fn font_width_controls_measurement_and_wrapping_without_changing_height() {
    let normal = scene(r#"text("Wide")"#).nodes[0].to_json();
    for scale in ["80%", "0.8", "40% * 2"] {
        let narrow = scene(&format!(r#"text("Wide",font_width={scale})"#)).nodes[0].to_json();
        assert!(
            (narrow["width"].as_f64().unwrap() - normal["width"].as_f64().unwrap() * 0.8).abs()
                < 1e-8
        );
        assert_eq!(narrow["height"], normal["height"]);
        assert_eq!(narrow["runs"][0]["fontWidth"], 0.8);
    }
    for mode in ["greedy", "optimized"] {
        let layout = |scale| {
            scene(&format!(r#"text("XX XX",font_width={scale},font_size=10mm,size=(25mm,auto),linebreak={mode})"#)).nodes[0].to_json()
        };
        assert_eq!(layout("100%")["textLayout"]["lineCount"], 2);
        assert_eq!(layout("75%")["textLayout"]["lineCount"], 1);
    }
}
#[test]
fn font_width_keeps_run_boundaries_and_math() {
    let mixed = scene(r#"text(spans=[span("X"),span("X",font_width=120%)],font_width=80%)"#).nodes
        [0]
    .to_json();
    assert_eq!(mixed["runs"][0]["fontWidth"], 0.8);
    assert_eq!(mixed["runs"][1]["fontWidth"], 1.2);
    assert_eq!(mixed["runs"][0]["width"], mixed["runs"][1]["x"]);
    let a = scene(r#"md("**ABC** $x^2$",font_width=80%)"#).nodes[0].to_json();
    let b = scene(r#"md("**ABC** $x^2$")"#).nodes[0].to_json();
    assert_eq!(a["runs"][0]["fontWidth"], 0.8);
    let math = |n: &serde_json::Value| {
        n["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["kind"] == "formula")
            .unwrap()["width"]
            .clone()
    };
    assert_eq!(math(&a), math(&b));
}
#[test]
fn font_width_rejects_non_positive_scales_and_physical_dimensions() {
    for value in ["0%", "-1", "80mm", "\"80%\""] {
        let source = format!("p=canvas(size=(80mm,40mm))\np.add(text(\"x\",font_width={value}))");
        assert!(
            compile_source(&source, "/test.lay", Host::default()).is_err(),
            "{value}"
        );
    }
}

#[test]
fn distributed_lines_fill_the_frame_without_stretching_glyphs() {
    for body in [
        r#"text("ABCD\nXY",align=distributed,size=(40mm,auto))"#,
        r#"md("**AB**CD\n\nXY",align=distributed,size=(40mm,auto))"#,
    ] {
        let n = scene(body).nodes[0].to_json();
        let runs = n["runs"].as_array().unwrap();
        assert_eq!(runs.len(), 6);
        for line in [&runs[..4], &runs[4..]] {
            assert_eq!(line[0]["x"], 0.);
            let end = line.last().unwrap();
            assert!(
                (end["x"].as_f64().unwrap() + end["width"].as_f64().unwrap() - 40.).abs() < 1e-8
            );
            assert!(line.iter().all(|r| r["fontWidth"].is_null()));
            let gaps: Vec<_> = line
                .windows(2)
                .map(|pair| {
                    pair[1]["x"].as_f64().unwrap()
                        - pair[0]["x"].as_f64().unwrap()
                        - pair[0]["width"].as_f64().unwrap()
                })
                .collect();
            assert!(gaps.iter().all(|g| (*g - gaps[0]).abs() < 1e-8));
        }
    }
}
#[test]
fn distributed_keeps_clusters_formulas_and_overflow_intact() {
    let n = scene("text(\"e\u{301}$x^2$A\",size=(50mm,auto),align=distributed)").nodes[0].to_json();
    assert_eq!(n["runs"].as_array().unwrap().len(), 3);
    assert_eq!(n["runs"][1]["kind"], "formula");
    let n = scene(r#"text("A",size=(40mm,auto),align=distributed)"#).nodes[0].to_json();
    let r = &n["runs"][0];
    assert!((2. * r["x"].as_f64().unwrap() + r["width"].as_f64().unwrap() - 40.).abs() < 1e-8);
    let s = scene(r#"text("W",size=(1mm,auto),align=distributed,font_size=10mm)"#);
    assert!(s.warnings.iter().any(|d| d.code == "W_TEXT_OVERFLOW"));
    assert_eq!(s.nodes[0].to_json()["runs"][0]["x"], 0.);
    assert_eq!(
        scene(r#"text("AV",align=distributed)"#).nodes[0].width,
        scene(r#"text("AV")"#).nodes[0].width
    );
}
