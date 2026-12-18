use laymesh_core::{
    engine::compile_source,
    model::{Host, Scene},
};

fn compile(expr: &str) -> laymesh_core::Result<Scene> {
    let mut host = Host::default();
    host.files.insert(
        "/font.ttf".into(),
        include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
    );
    host.files
        .insert("/data.csv".into(), b"name,value\nA,11\nB,22\n".to_vec());
    compile_source(
        &format!(
            "from \"@laymesh/table\" import tabular\np=canvas(size=(180mm,120mm),font_family=\"/font.ttf\")\np.add({expr})"
        ),
        "/main.lay",
        host,
    )
}
#[test]
fn table_reflows_rows_without_changing_columns() {
    let simple = compile(r#"tabular([["A",1],["B",null]],widths=[20mm,40mm])"#).unwrap();
    let tall =
        compile(r#"tabular([["A",1],["many words on several lines",null]],widths=[20mm,40mm])"#)
            .unwrap();
    assert_eq!(simple.nodes[0].width, 60.);
    assert_eq!(tall.nodes[0].width, 60.);
    assert!(tall.nodes[0].height > simple.nodes[0].height);
    assert!(
        tall.nodes[0]
            .to_json()
            .to_string()
            .contains("many words on several lines")
    );
}
#[test]
fn tables_accept_data_columns_markdown_and_equations() {
    for style in ["grid", "striped", "three-line"] {
        let expr = format!(
            r#"tabular(zip(table(src="data.csv")["name"],table(src="data.csv")["value"]),header=["**ID**","$x^2$"],markdown=true,align=["left","right"],style="{style}")"#
        );
        let s = compile(&expr).unwrap();
        let n = s.nodes[0].to_json();
        assert_eq!(n["kind"], "group");
        assert_eq!(s.nodes[0].width, 120.);
        let json = n.to_string();
        assert!(json.contains("\"kind\":\"formula\""));
        assert!(!json.contains("**ID**"));
        assert!(json.contains("\"content\":\"22\""));
    }
    assert!(compile(r#"tabular([],header=["A","B"],align="center")"#).is_ok());
}
#[test]
fn invalid_table_arguments_report_the_call_site() {
    for (args, msg) in [
        ("[]", "at least one"),
        ("[[1,2],[3]]", "row 2"),
        ("[[1]],widths=[4mm]", "padding"),
        ("[[1]],align=[\"left\",\"right\"]", "column count"),
        ("[[1]],style=\"bad\"", "style"),
        ("[[1]],align=[\"bad\"]", "alignment"),
    ] {
        let e = compile(&format!("tabular({args})")).unwrap_err();
        assert_eq!(e.code, "E_ARG");
        assert_eq!(e.file, "/main.lay");
        assert_eq!(e.loc.line, 3);
        assert!(e.message.contains(msg), "{e:?}");
    }
}

#[test]
fn atomic_content_still_warns_and_allows_placement() {
    let s = compile(r#"tabular([["$x^2+y^2$"]],width=5mm,padding=2mm)"#).unwrap();
    assert_eq!(s.nodes[0].width, 5.);
    assert_eq!(
        s.warnings
            .iter()
            .filter(|w| w.code == "W_TEXT_OVERFLOW")
            .count(),
        1
    );
    assert!(
        s.nodes[0]
            .to_json()
            .to_string()
            .contains("\"kind\":\"formula\"")
    );
}

#[test]
fn custom_argument_errors_are_available_to_user_functions_too() {
    for expr in [
        r#"fail("missing label")"#,
        r#"fail(message="missing label")"#,
    ] {
        let e = compile(expr).unwrap_err();
        assert_eq!(e.code, "E_ARG");
        assert_eq!(e.message, "missing label");
    }
}

#[test]
fn computed_style_resolves_ancestors_variables_relative_units_and_padding() {
    let src = r##"
style {
    .panel { --space: 1.5mm; font-size:4mm; color: #112233; }
    .panel .row > .cell { padding:var(--space) 1em 2mm 3mm; }
}
p=canvas(size=(100mm,100mm))
s=computed_style(class="cell",parent=["panel","row"])
if "__style_parent" in s { return fail("private cascade context leaked") }
p.add(rect(size=(s.padding_left+s.padding_right,s.padding_top+s.padding_bottom),fill=s.color))
"##;
    let s = compile_source(src, "/main.lay", Host::default()).unwrap();
    assert_eq!(s.nodes[0].width, 7.);
    assert_eq!(s.nodes[0].height, 3.5);
    assert!(s.nodes[0].to_json().to_string().contains("#112233"));
}

#[test]
fn table_presets_compose_without_changing_width() {
    let table = |classes: &str| {
        compile(&format!(
            r#"tabular([["a",1],["b",2]],header=["x","y"],class="{classes}")"#
        ))
        .unwrap()
    };
    let tight = table("table-compact table-striped table-dark table-bordered");
    let loose = table("table-spacious table-borderless");
    let regular = table("table-three-line");
    assert!(tight.nodes[0].height < regular.nodes[0].height);
    assert!(regular.nodes[0].height < loose.nodes[0].height);
    assert_eq!(loose.nodes[0].width, 120.);
    let json = tight.nodes[0].to_json().to_string();
    for color in ["#14263b", "#244562", "#1b344d", "#ecf4ff"] {
        assert!(json.contains(color), "{color}");
    }
    assert!(compile(r#"tabular([[1]], class="table-compact table-spacious")"#).is_err());
}

#[test]
fn custom_theme_controls_row_height_alignment_cell_background_and_rules() {
    let source = r##"from "@laymesh/table" import tabular, cell
style {
  .results .table-header {background:#123456; color:#ffffff}
  .results .table-odd {background:#eeeeee}
  .results .table-last-col {text-align:right}
  .results .hot {padding:6mm 2mm; background:#ffeecc; color:#991100}
  .results .table-rule {line-color:#334455}
}
p=canvas(size=(160mm,100mm),font_family="/font.ttf")
p.add(tabular([["A",cell("**best**",class="hot",markdown=true)]],header=["id","score"],class="results"))
"##;
    let render = |s: &str| {
        let mut h = Host::default();
        h.files.insert(
            "/font.ttf".into(),
            include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
        );
        compile_source(s, "/input.lay", h).unwrap()
    };
    let styled = render(source);
    let normal = render(&source.replace("6mm 2mm", "2mm"));
    assert!((styled.nodes[0].height - normal.nodes[0].height - 8.).abs() < 1e-6);
    let json = styled.nodes[0].to_json().to_string();
    for value in [
        "#123456",
        "#ffeecc",
        "#991100",
        "#334455",
        "#eeeeee",
        "\"align\":\"right\"",
        "\"content\":\"best\"",
    ] {
        assert!(json.contains(value), "{value}");
    }
    let explicit = render(&source.replace(
        "class=\"results\"",
        "class=\"results\",padding=2mm,color=\"#224466\"",
    ));
    assert_eq!(explicit.nodes[0].height, normal.nodes[0].height);
    assert!(!explicit.nodes[0].to_json().to_string().contains("#991100"));
}

#[test]
fn text_align_inherits_and_explicit_alignment_wins() {
    let src = r##"
style { .report { text-align: right; --accent: #334455; } }
p=canvas(size=(100mm,60mm),font_family="/font.ttf",class="report")
s=computed_style("tile")
if s["--accent"] != "#334455" { return fail("variable lookup failed") }
p.add(text("AB",size=(50mm,auto)))
p.add(md("AB",size=(50mm,auto),align=center),offset=(0mm,10mm))
"##;
    let mut h = Host::default();
    h.files.insert(
        "/font.ttf".into(),
        include_bytes!("../../../tests/fonts/DejaVuSans.ttf").to_vec(),
    );
    let scene = compile_source(src, "/text.lay", h).unwrap();
    assert_eq!(scene.nodes[0].to_json()["textLayout"]["align"], "right");
    assert_eq!(scene.nodes[1].to_json()["textLayout"]["align"], "center");
}
