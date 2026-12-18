use laymesh_core::{
    engine::{compile_source, predefined_variables},
    model::Host,
};
#[test]
fn strings_and_predefined_variables_have_identical_runtime_values() {
    let bare = "page=canvas(size=(80mm,60mm))\npage.add(line(length=20mm,start_cap=round,end_head=head(shape=triangle,size=(4mm,3mm))),anchor=top_left)";
    let quoted = "page=canvas(size=(80mm,60mm))\npage.add(line(length=20mm,start_cap=\"round\",end_head=head(shape=\"triangle\",size=(4mm,3mm))),anchor=\"top_left\")";
    let a = compile_source(bare, "/test.lay", Host::default()).unwrap();
    let b = compile_source(quoted, "/test.lay", Host::default()).unwrap();
    assert_eq!(a.nodes, b.nodes);
    let a = compile_source(
        "page=canvas(size=(80mm,60mm))\nround=\"square\"\npage.add(line(length=20mm,start_cap=round))",
        "/test.lay",
        Host::default(),
    )
    .unwrap();
    let b = compile_source(
        "page=canvas(size=(80mm,60mm))\npage.add(line(length=20mm,start_cap=\"square\"))",
        "/test.lay",
        Host::default(),
    )
    .unwrap();
    assert_eq!(a.nodes, b.nodes);
    let err = compile_source(
        "page=canvas(size=(80mm,60mm))\nopts=[round,triangle,top_left]",
        "/test.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, "E_NAME");
}
#[test]
fn registry_variables_are_unique_and_aliases_keep_string_values() {
    let mut names = std::collections::BTreeSet::new();
    for v in predefined_variables() {
        assert!(names.insert(v["name"].as_str().unwrap()));
        assert_eq!(v["type"], "string");
    }
    assert_eq!(
        laymesh_core::engine::predefined_value("ratex_katex"),
        Some("ratex-katex")
    );
    let e = compile_source(
        "page=canvas(size=(80mm,60mm))\nvalue=not_a_builtin",
        "/test.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(e.code, "E_NAME");
}

#[test]
fn module_functions_share_predefined_values_and_keep_local_scope() {
    let mut host = Host::default();
    host.files.insert(
        "/parts.lay".into(),
        b"export caps=[\"round\",\"square\"]\nexport function make_line(c) { return line(length=20mm,start_cap=c) }".to_vec(),
    );
    let source = "from \"parts.lay\" import caps, make_line\npage=canvas(size=(80mm,60mm))\npage.add(make_line(caps[1]), anchor=top_left)";
    let scene = compile_source(source, "/test.lay", host).unwrap();
    assert_eq!(scene.nodes.len(), 1);
}
