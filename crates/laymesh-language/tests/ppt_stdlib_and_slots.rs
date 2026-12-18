use laymesh_language::LanguageService;

#[test]
fn stdlib_namespace_import_completes_exports_slots_and_theme_classes() {
    let mut svc = LanguageService::new("zh-CN");
    let uri = "/project/slide.lay";
    let src_mod = "import \"@laymesh/ppt/academic\" as academic\nacademic.";
    svc.update(uri, src_mod);
    let mod_items = svc.completions(uri, src_mod.len());
    let labels: Vec<&str> = mod_items
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["label"].as_str())
        .collect();
    for expected in ["cover", "section", "slide", "two_col", "grid_2x2", "ending"] {
        assert!(labels.contains(&expected), "missing {expected} in {labels:?}");
    }

    let src_slots = "import \"@laymesh/ppt/academic\" as academic\np = academic.two_col(title=\"Model\")\np.";
    svc.update(uri, src_slots);
    let p_items = svc.completions(uri, src_slots.len());
    let p_labels: Vec<&str> = p_items
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["label"].as_str())
        .collect();
    for expected in ["add", "step", "slots", "size", "header", "body", "footer", "left", "right"] {
        assert!(p_labels.contains(&expected), "missing {expected} in {p_labels:?}");
    }
    assert!(!p_labels.contains(&"plot_center"), "canvas must not autocomplete plot_center");

    let src_sub = "import \"@laymesh/ppt/academic\" as academic\np = academic.two_col(title=\"Model\")\np.right.";
    svc.update(uri, src_sub);
    let right_items = svc.completions(uri, src_sub.len());
    let right_labels: Vec<&str> = right_items
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["label"].as_str())
        .collect();
    for expected in ["size", "width", "height", "top_left", "center", "bounds"] {
        assert!(right_labels.contains(&expected), "missing {expected} in {right_labels:?}");
    }

    // CSS classes from @laymesh/ppt/academic.lcss complete inside the importing slide:
    let src_css = "import \"@laymesh/ppt/academic\" as academic\np = academic.two_col(title=\"Model\")\np.add(rect(size=p.left.size, class=\"ppt-";
    svc.update(uri, src_css);
    let css_items = svc.completions(uri, src_css.len());
    let css_labels: Vec<&str> = css_items
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["label"].as_str())
        .collect();
    for expected in ["ppt-card", "ppt-callout", "ppt-badge", "ppt-caption"] {
        assert!(css_labels.contains(&expected), "missing {expected} in {css_labels:?}");
    }
}

#[test]
fn unplaced_materials_have_no_fake_completions_and_bare_enums_are_context_checked() {
    let mut svc = LanguageService::new("zh-CN");
    let uri = "/project/check.lay";
    let src = "r = rect(size=(20mm, 10mm))\nr.";
    svc.update(uri, src);
    let items = svc.completions(uri, src.len());
    assert_eq!(items.as_array().unwrap().len(), 0, "unexpected material members: {items}");

    let valid = "p = canvas(size=(100mm, 60mm), background=none)\np.add(text(\"Hi\", size=(40mm, auto), align=center), anchor=center, target=p.center)";
    svc.update(uri, valid);
    assert_eq!(svc.diagnostics(uri).as_array().unwrap().len(), 0, "{}", svc.diagnostics(uri));

    let invalid = "p = canvas(size=(100mm, 60mm))\np.add(rect(size=(10mm, 10mm)), target=left.center)";
    svc.update(uri, invalid);
    let diags = svc.diagnostics(uri);
    assert!(
        diags.as_array().unwrap().iter().any(|d| d["code"] == "E_NAME"),
        "expected E_NAME for undefined `left`: {diags}"
    );
}

#[test]
fn collection_sugars_support_lsp_diagnostics_completions_and_formatting() {
    let mut svc = LanguageService::new("zh-CN");
    let uri = "/project/sugars.lay";
    let valid = r#"base = {"a": 1, "b": 2}
cfg = {...base, "c": 3}
cfg["a"] += 4
xs = [0, ...[1, 2, 3], 4]
ys = [x * 2 for x in xs[1:4] if x > 1]
zs = {k: v * 10 for k, v in cfg.items() if v > 1}
p = canvas(size = (80 mm, 50 mm))
"#;
    svc.update(uri, valid);
    assert_eq!(
        svc.diagnostics(uri).as_array().unwrap().len(),
        0,
        "unexpected diagnostics on valid sugars: {}",
        svc.diagnostics(uri)
    );

    // Formatting normalizes unformatted sugars cleanly and is idempotent on canonical code:
    assert_eq!(
        svc.formatting(uri, &serde_json::json!({}), None),
        serde_json::json!([]),
        "canonical sugar source should produce zero formatting edits"
    );
    let messy = "base={\"a\":1,\"b\":2}\ncfg={...base,\"c\":3}\ncfg[\"a\"]+=4\nys=[x*2 for x in [0,...[1,2,3],4][1:4] if x>1]\n";
    svc.update(uri, messy);
    let edits = svc.formatting(uri, &serde_json::json!({}), None);
    let edit_arr = edits.as_array().unwrap();
    assert_eq!(edit_arr.len(), 1, "expected formatting edit for messy sugar source: {edits}");
    let new_text = edit_arr[0]["newText"].as_str().unwrap();
    assert!(new_text.contains("...base, \"c\": 3"), "new_text: {new_text}");
    assert!(new_text.contains("cfg[\"a\"] += 4"), "new_text: {new_text}");
    assert!(new_text.contains("[1:4]"), "new_text: {new_text}");

    // Comprehension variables must not leak out of `[...]` scope:
    let leaked = "ys = [item * 2 for item in [1, 2]]\nz = item\np = canvas(size=(40mm, 30mm))";
    svc.update(uri, leaked);
    assert!(
        svc.diagnostics(uri)
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "expected E_NAME for leaked comprehension var: {}",
        svc.diagnostics(uri)
    );

    // Undeclared AssignPath root reports E_NAME:
    let undeclared_root = "missing_dict[\"a\"] = 1\np = canvas(size=(40mm, 30mm))";
    svc.update(uri, undeclared_root);
    assert!(
        svc.diagnostics(uri)
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "E_NAME"),
        "expected E_NAME for undeclared AssignPath root: {}",
        svc.diagnostics(uri)
    );

    // List completions include both `append` and `set` on slices and list repetitions:
    let comp_src = "xs = ([1, 2] * 2)[1:3]\nxs.";
    svc.update(uri, comp_src);
    let items = svc.completions(uri, comp_src.len());
    let labels: Vec<&str> = items
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| v["label"].as_str())
        .collect();
    assert!(labels.contains(&"append") && labels.contains(&"set"), "labels={labels:?}");
}

#[test]
fn lsp_lexical_scope_method_receivers_stdlib_uris_and_comp_renames_are_exact() {
    let mut svc = LanguageService::new("zh-CN");

    // 1. Indexed plot receiver `plots[0].line(...)` and user-shadowed `function rect(custom=1)` produce zero false E_ARG:
    let clean_src = r#"
function rect(custom=10mm) {
    return custom
}
val = rect(custom=20mm)
p = canvas(size=(100mm, 60mm))
plots = [plot(size=(80mm, 40mm), x=axis(range=(0, 1)), y=axis(range=(0, 1)))]
plots[0].line(x=[0, 1], y=[0, 1], line_style=dashed)
"#;
    svc.update("/project/clean.lay", clean_src);
    assert_eq!(
        svc.diagnostics("/project/clean.lay"),
        serde_json::json!([]),
        "unexpected diagnostics: {}",
        svc.diagnostics("/project/clean.lay")
    );

    // 2. Function locals & parameters must not leak to outer module scope, and unknown module export reports E_NAME:
    let leak_src = r#"
import "@laymesh/ppt/academic" as academic
function helper(secret_param) {
    secret_local = 1
    return secret_param + secret_local
}
bad1 = secret_param
bad2 = secret_local
bad3 = academic.no_such_template()
"#;
    svc.update("/project/leak.lay", leak_src);
    let leak_diags = svc.diagnostics("/project/leak.lay");
    let e_names = leak_diags
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["code"] == "E_NAME")
        .count();
    assert_eq!(e_names, 3, "expected 3 E_NAME diagnostics, got: {leak_diags}");

    // 3. Stdlib `from "@laymesh/ppt/academic" import cover` Go-to-Definition returns `laymesh-library:/...` with `laymesh` languageId,
    //    and hovering `"@laymesh/ppt/academic"` returns bilingual stdlib documentation:
    let stdlib_src = "from \"@laymesh/ppt/academic\" import cover\np = cover(title=\"Hi\")\n";
    svc.update("/project/stdlib_def.lay", stdlib_src);
    let hover = svc.hover("/project/stdlib_def.lay", stdlib_src.find("@laymesh/ppt/academic").unwrap() + 5);
    assert!(hover["contents"].as_str().unwrap_or("").contains("@laymesh/ppt/academic.lay"), "{hover}");
    let def = svc.definition("/project/stdlib_def.lay", stdlib_src.find("cover(").unwrap() + 1);
    assert_eq!(def["uri"], "laymesh-library:/ppt/academic.lay", "{def}");
    let vdoc = svc.stylesheet_content("laymesh-library:/ppt/academic.lay");
    assert_eq!(vdoc["languageId"], "laymesh", "{vdoc}");

    // 4. Comprehension variable rename isolates `[x * 2 for x in x if x > 1]` from outer `x`:
    let comp_src = "x = [1, 2, 3]\nys = [x * 2 for x in x if x > 1]\n";
    svc.update("/project/comp_rename.lay", comp_src);
    let comp_x_at = comp_src.find("for x").unwrap() + 4;
    let edits = svc.rename("/project/comp_rename.lay", comp_x_at, "item").unwrap();
    let mut updated = comp_src.to_string();
    let mut spans: Vec<(usize, usize)> = edits
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["from"].as_u64().unwrap() as usize, e["to"].as_u64().unwrap() as usize))
        .collect();
    spans.sort_by_key(|s| std::cmp::Reverse(s.0));
    for (from, to) in spans {
        updated.replace_range(from..to, "item");
    }
    assert_eq!(updated, "x = [1, 2, 3]\nys = [item * 2 for item in x if item > 1]\n");

    // 5. Cross-module namespace call references & `.laydoc` binding highlights:
    svc.update("/project/theme.lay", "export function card(heading=\"A\") {\n    return text(heading)\n}\n");
    let slide_src = "import \"./theme\" as theme\nt = theme.card(heading=\"Hello\")\n";
    svc.update("/project/slide.lay", slide_src);
    let refs = svc.references("/project/theme.lay", 17, true);
    assert_eq!(refs.as_array().unwrap().len(), 2, "expected decl + theme.card call: {refs}");

    let doc_src = "doc = document(name=\"Talk\")\ndoc.add(page(src=\"slide.lay\"))\n";
    svc.update("/project/talk.laydoc", doc_src);
    assert_eq!(svc.highlights("/project/talk.laydoc", 1).as_array().unwrap().len(), 2);
}

#[test]
fn table_module_is_discoverable_and_coexists_with_data_loader() {
    let mut s = LanguageService::new("en");
    let uri = "/project/table.lay";
    let src = "import \"@laymesh/table\" as tables\ntables.";
    s.update(uri, src);
    let items = s.completions(uri, src.len());
    assert!(items.as_array().unwrap().iter().any(|v| v["label"] == "tabular"));
    let src = include_str!("../../../examples/manual/tabular.lay");
    s.update(uri, src);
    let diagnostics = s.diagnostics(uri);
    assert!(!diagnostics.as_array().unwrap().iter().any(|d| d["severity"] == 1), "{diagnostics}");
}

#[test]
fn table_class_completion_and_cell_import() {
    let mut svc = LanguageService::new("en");
    let uri = "/project/slide.lay";
    let source = "from \"@laymesh/table\" import tabular, cell\np=canvas(size=(160mm,90mm))\np.add(tabular([[cell(12)]], class=\"table-";
    svc.update(uri, source);
    let items = svc.completions(uri, source.len());
    let labels: Vec<_> = items.as_array().unwrap().iter().filter_map(|v|v["label"].as_str()).collect();
    for class in ["table-dark", "table-striped", "table-three-line", "table-compact", "table-borderless", "table-bordered"] {
        assert!(labels.contains(&class),"{class}: {labels:?}");
    }
}
