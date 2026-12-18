use laymesh_core::{
    document::compile_document_source,
    engine::compile_source,
    model::Host,
};

#[test]
fn deprecated_js_import_and_non_variable_index_assign_are_cleanly_rejected() {
    let err = compile_source(
        "import { a } from \"./mod.lay\"\np = canvas(size=(40mm, 30mm))",
        "/main.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, "E_SYNTAX");
    assert!(err.message.contains("已废弃"), "{}", err.message);

    let err = compile_source(
        "p = canvas(size=(40mm, 30mm))\n[1, 2][0] = 3",
        "/main.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, "E_SYNTAX");
}

#[test]
fn function_scope_isolates_outer_module_bindings_while_preserving_local_loops() {
    let source = r##"
gap = 4mm
function compute_total(n) {
    gap = 50mm
    acc = 0mm
    for i in range(n) {
        if i > 0 {
            acc = acc + 5mm
        }
    }
    return acc
}
local_sum = compute_total(3)
p = canvas(size=(100mm, 60mm))
r = p.add(rect(size=(gap + local_sum, 20mm), fill="#0f766e"))
"##;
    let scene = compile_source(source, "/main.lay", Host::default()).unwrap();
    // Outer `gap` must remain 4mm (NOT overwritten by 50mm inside `compute_total`),
    // while `acc` inside `compute_total` accumulated 5mm + 5mm = 10mm -> width = 14mm.
    assert!((scene.nodes[0].width - 14.0).abs() < 1e-6, "width={}", scene.nodes[0].width);
}

#[test]
fn bare_enum_words_only_resolve_in_builtin_parameter_positions() {
    // Allowed in builtin enum / auto / none parameter positions:
    let ok_src = r#"
p = canvas(size=(100mm, 60mm), unit=mm, background=none)
t = p.add(text("Title", size=(60mm, auto), align=center, font_style=italic), anchor=center, target=p.center)
"#;
    assert!(compile_source(ok_src, "/main.lay", Host::default()).is_ok());

    // Rejected in ordinary expressions so typos / missing variables report E_NAME:
    for bad in [
        "p = canvas(size=(80mm, 50mm))\np.add(rect(size=(10mm, 10mm)), target=left.center)",
        "p = canvas(size=(80mm, 50mm))\nval = x + 1",
        "p = canvas(size=(80mm, 50mm))\nitems = [round]",
    ] {
        let err = compile_source(bad, "/main.lay", Host::default()).unwrap_err();
        assert_eq!(err.code, "E_NAME", "source: {bad} -> {err:?}");
    }
}

#[test]
fn unified_collections_tuple_unpacking_and_orthogonal_call_dispatch() {
    let mut host = Host::default();
    host.files.insert(
        "/data.csv".into(),
        b"x,y\n0,0.2\n1,0.8\n2,0.5\n".to_vec(),
    );
    let source = r##"
p = canvas(size=(160mm, 90mm))
w, h = p.size

xs = [10mm, 20mm].append(30mm)
cfg = {"title": "Spectrum"}.set("color", "#0f766e")
tbl = table(src="./data.csv")

function make_adder(delta) {
    function inner(v) {
        return v + delta
    }
    return inner
}
fns = [make_adder(5mm)]
extra = fns[0](15mm)

if 2cm in xs and "color" in cfg and "x" in tbl and "Spec" in cfg["title"] and len(tbl) == 2 {
    plots = [plot(size=(w - extra, h - 20mm), x=axis(range=(0, 2)), y=axis(range=(0, 1)))]
    plots[0].line(x=tbl["x"], y=tbl["y"], line_color=cfg["color"])
    p.add(plots[0], offset=(10mm, 10mm))
}
"##;
    let scene = compile_source(source, "/main.lay", host).unwrap();
    assert_eq!(scene.layout_dpi, 96.0);
    assert_eq!(scene.nodes.len(), 1);
}

#[test]
fn region_is_zero_ink_and_canvas_slots_are_functional_and_write_once() {
    let source = r##"
base = canvas(size=(200mm, 100mm))
box_a = base.add(region(size=(80mm, 60mm)), offset=(10mm, 20mm))
slotted = base.slots(left=box_a)

# `slotted` exposes `left` with exact anchors & `.size`, while `base` remains untouched.
card = slotted.add(rect(size=slotted.left.size, fill="#2563eb"), target=slotted.left.top_left)
"##;
    let scene = compile_source(source, "/main.lay", Host::default()).unwrap();
    // Only `card` enters `scene.nodes`; `region` produces zero rendered nodes!
    assert_eq!(scene.nodes.len(), 1);
    assert!((scene.nodes[0].x - 10.0).abs() < 1e-6);
    assert!((scene.nodes[0].y - 20.0).abs() < 1e-6);
    assert!((scene.nodes[0].width - 80.0).abs() < 1e-6);
    assert!((scene.nodes[0].height - 60.0).abs() < 1e-6);

    // Original `base` handle was not mutated in-place:
    let err = compile_source(
        "base = canvas(size=(100mm, 60mm))\nr = base.add(region(size=(20mm, 20mm)))\ns = base.slots(body=r)\nx = base.body",
        "/main.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, "E_NAME");

    // Reserved canvas member collision is rejected:
    let err = compile_source(
        "p = canvas(size=(100mm, 60mm))\nr = p.add(region(size=(20mm, 20mm)))\np2 = p.slots(center=r)",
        "/main.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, "E_NAME");

    // Overwriting an existing slot is rejected (write-once):
    let err = compile_source(
        "p = canvas(size=(100mm, 60mm))\nr = p.add(region(size=(20mm, 20mm)))\np2 = p.slots(body=r)\np3 = p2.slots(body=r)",
        "/main.lay",
        Host::default(),
    )
    .unwrap_err();
    assert_eq!(err.code, "E_BINDING");
}

#[test]
fn ppt_stdlib_academic_and_modern_dark_compile_full_deck_and_reflow_headers() {
    let mut host = Host::default();
    host.files.insert(
        "/deck/Latin-Regular.ttf".into(),
        include_bytes!("../../../tests/fonts/text/Latin-Regular.ttf").to_vec(),
    );
    host.files.insert(
        "/deck/Latin-Bold.ttf".into(),
        include_bytes!("../../../tests/fonts/text/Latin-Bold.ttf").to_vec(),
    );
    host.files.insert(
        "/deck/font.lcss".into(),
        br#":root {
    --ppt-font-sans: "./Latin-Regular.ttf";
}
.ppt-kicker, .ppt-title, .ppt-cover-kicker, .ppt-cover-title,
.ppt-section-num, .ppt-section-title, .ppt-ending-title,
.ppt-card-title, .ppt-footer-page {
    font-family: "./Latin-Bold.ttf";
}
"#
        .to_vec(),
    );
    host.files.insert(
        "/deck/slides/01-cover.lay".into(),
        br##"
import "@laymesh/ppt/academic" as academic
p = academic.cover(
    title="Coupled Field Topology",
    subtitle="Millimeter-exact presentation standard library",
    stylesheet="../font.lcss",
)
p.add(rect(size=p.body.size, class="ppt-callout"), target=p.body.top_left)
"##
        .to_vec(),
    );
    host.files.insert(
        "/deck/slides/02-section.lay".into(),
        br##"
import "@laymesh/ppt/academic"
academic.section(title="Methodology & Formulation", subtitle="Two-parameter free energy", stylesheet="../font.lcss")
"##
        .to_vec(),
    );
    host.files.insert(
        "/deck/slides/03-twocol-short.lay".into(),
        br##"
import "@laymesh/ppt/academic" as academic
p = academic.two_col(title="Short title", ratio=0.45, stylesheet="../font.lcss")
p.add(rect(size=p.left.size, class="ppt-card"), target=p.left.top_left)
p.add(rect(size=p.right.size, class="ppt-card"), target=p.right.top_left)
"##
        .to_vec(),
    );
    host.files.insert(
        "/deck/slides/04-twocol-wrapped.lay".into(),
        br##"
import "@laymesh/ppt/academic" as academic
p = academic.two_col(
    title="A deliberately long multi-line academic slide heading that wraps across two full lines to test automatic body height reflow",
    subtitle="Subtitle below wrapped heading",
    ratio=0.45,
    stylesheet="../font.lcss",
)
p.add(rect(size=p.left.size, class="ppt-card"), target=p.left.top_left)
p.add(rect(size=p.right.size, class="ppt-card"), target=p.right.top_left)
"##
        .to_vec(),
    );
    host.files.insert(
        "/deck/slides/05-dark-grid.lay".into(),
        br##"
import "@laymesh/ppt/modern_dark" as dark
p = dark.grid_2x2(title="Telemetry Matrix", kicker="BENCHMARK", stylesheet="../font.lcss")
for cell in [p.a, p.b, p.c, p.d] {
    p.add(rect(size=cell.size, class="ppt-card"), target=cell.top_left)
}
"##
        .to_vec(),
    );
    host.files.insert(
        "/deck/slides/06-ending.lay".into(),
        br##"
import "@laymesh/ppt/modern_dark" as dark
dark.ending(contact="lab@laymesh.org", stylesheet="../font.lcss")
"##
        .to_vec(),
    );

    let laydoc = r##"
doc = document(
    name="Unified PPT Stdlib Verification",
    meta={
        "author": "LayMesh Research",
        "venue": "SYMPOSIUM 2026",
        "date": "2026-12",
    },
)
doc.add(page(src="slides/01-cover.lay", id="cover"))
doc.add(page(src="slides/02-section.lay", id="sec"))
doc.add(page(src="slides/03-twocol-short.lay", id="short", meta={"section": "MODEL"}))
doc.add(page(src="slides/04-twocol-wrapped.lay", id="wrapped", meta={"section": "MODEL"}))
doc.add(page(src="slides/05-dark-grid.lay", id="grid"))
doc.add(page(src="slides/06-ending.lay", id="end"))
"##;

    let compiled = compile_document_source(laydoc, "/deck/talk.laydoc", host).unwrap();
    assert_eq!(compiled.pages.len(), 6);
    for page in &compiled.pages {
        assert_eq!([page.scene.width, page.scene.height], [320.0, 180.0]);
        assert!(
            page.scene.warnings.is_empty(),
            "unexpected warnings on {}: {:?}",
            page.page.id,
            page.scene.warnings
        );
    }
    // Verify multi-line wrapped title automatically reduced the placed card height in `p.left`!
    let short_card_h = compiled.pages[2].scene.nodes.last().unwrap().height;
    let wrapped_card_h = compiled.pages[3].scene.nodes.last().unwrap().height;
    assert!(
        wrapped_card_h < short_card_h - 10.0,
        "expected wrapped header to shrink body region: short={short_card_h}, wrapped={wrapped_card_h}"
    );
}

#[test]
fn all_five_collection_sugars_preserve_pure_value_semantics() {
    let mut host = Host::default();
    host.files.insert(
        "/cols.csv".into(),
        b"u,v\n1,2\n3,4\n".to_vec(),
    );
    host.files.insert(
        "/shared.lay".into(),
        b"export shared_cfg = {\"k\": 1}\nexport shared_num = 10\n".to_vec(),
    );

    let source = r##"
tbl = table(src="./cols.csv")

# 1. Operators (+, *) and compound rebinding (+=, -=, *=, /=)
xs = [1, 2] + [3]
rep = [5] * 3 + 2 * [1]
cnt = 10mm
cnt += 6mm
cnt -= 4mm
cnt *= 2
cnt /= 3
label = "Lay"
label += "Mesh中文"
xs += [4, 5]
merged = {"a": 1, "b": 2} + {"b": 20, "c": 30}
merged += {"d": 40}

# 2. Spread (...) in lists and dicts (including table spread)
spread_list = [0, ...xs, 99]
spread_dict = {"u": [0], ...tbl, ...merged, "b": 200}

# 3. Negative indexing and slicing on lists and UTF-8 strings
last_x = spread_list[-1]
rev_mid = xs[3:0:-1]
even_xs = spread_list[::2]
ch_neg = label[-2]
sub_zh = label[7:]
sub_rev = label[::-1]

# 4. List & dict comprehensions (tuple unpacking, multi-for, lexical scope isolation)
x = 777
k = "outer_k"
scaled = [x * 2mm for x in xs if x >= 3]
pairs_map = {k: v * 10 for k, v in merged.items() if v >= 20}
grid_comp = [i * 10 + j for i in [1, 2] for j in [3, 4] if i + j != 4]

# 5. Pure value-semantic subscript rebinding & list.set (never mutates aliases or outer scope)
orig = {"nested": {"x": 1}, "items": [10, 20]}
alias = orig
alias["nested"]["x"] = 99
alias["items"][-1] += 5
alias["extra"] = true

immut_list = [10, 20, 30]
updated_list = immut_list.set(-1, 99)

function try_mutate_outer() {
    orig["nested"]["x"] = 555
    orig += {"leaked": true}
    return orig["nested"]["x"]
}
local_inner = try_mutate_outer()

ok = (
    rep == [5, 5, 5, 1, 1]
    and cnt == 8mm
    and merged["b"] == 20 and merged["d"] == 40
    and spread_list == [0, 1, 2, 3, 4, 5, 99]
    and len(spread_dict["u"]) == 2 and spread_dict["b"] == 200
    and last_x == 99
    and rev_mid == [4, 3, 2]
    and even_xs == [0, 2, 4, 99]
    and ch_neg == "中" and sub_zh == "中文" and sub_rev == "文中hseMyaL"
    and x == 777 and k == "outer_k"
    and scaled == [6mm, 8mm, 10mm]
    and pairs_map["b"] == 200 and pairs_map["c"] == 300 and ("a" not in pairs_map)
    and grid_comp == [14, 23, 24]
    and orig["nested"]["x"] == 1 and orig["items"] == [10, 20] and ("extra" not in orig) and ("leaked" not in orig)
    and alias["nested"]["x"] == 99 and alias["items"] == [10, 25] and alias["extra"] == true
    and local_inner == 555
    and immut_list == [10, 20, 30] and updated_list == [10, 20, 99]
)

p = canvas(size=(100mm, 50mm))
if ok {
    p.add(rect(size=(42mm, 18mm), fill="#0f766e"))
}
"##;

    let scene = compile_source(source, "/main.lay", host.clone()).unwrap();
    assert_eq!(scene.nodes.len(), 1, "all 5 sugars must evaluate to ok=true");
    assert!((scene.nodes[0].width - 42.0).abs() < 1e-6);

    // Imported bindings remain strictly read-only under both `+=` and `d[k] = v`:
    for bad in [
        "from \"./shared.lay\" import shared_cfg\np = canvas(size=(40mm, 30mm))\nshared_cfg[\"k\"] = 2",
        "from \"./shared.lay\" import shared_num\np = canvas(size=(40mm, 30mm))\nshared_num += 1",
    ] {
        let err = compile_source(bad, "/main.lay", host.clone()).unwrap_err();
        assert_eq!(err.code, "E_BINDING", "source: {bad} -> {err:?}");
    }
}
