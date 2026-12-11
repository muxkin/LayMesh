use laymesh_core::{
    document::{compile_document_source, compile_page, plan_source},
    engine::compile_source,
    model::{CTX_DOC_META, CTX_PAGE_NUMBER, CTX_PAGE_TOTAL, Host, Scene},
    session::CompileSession,
};
use std::collections::BTreeMap;

fn text_contents(scene: &Scene) -> Vec<String> {
    let mut out = vec![];
    fn walk(nodes: &[std::sync::Arc<laymesh_core::model::SceneNode>], out: &mut Vec<String>) {
        for n in nodes {
            if let Some(d) = n.details() {
                if let Some(t) = &d.text {
                    if let Some(content) = &t.content {
                        out.push(content.clone());
                    }
                }
            }
            walk(&n.children, out);
        }
    }
    walk(&scene.nodes, &mut out);
    out
}

#[test]
fn standalone_ctx_defaults_and_equality() {
    let source = r#"
p = canvas(size=(80mm, 40mm))
eq1 = ctx == ctx
eq2 = ctx == null
eq3 = ctx.page == ctx.page
eq4 = ctx.page == ctx.doc
p.add(text(f"{ctx.is_main}|{ctx.in_document}|{ctx.page.number}|{ctx.page.index}|{ctx.page.total}|{ctx.page.progress}|{ctx.page.is_first}|{ctx.page.is_last}|'{ctx.page.id}'|'{ctx.page.name}'|'{ctx.doc.name}'|{len(ctx.page.meta)}|{len(ctx.doc.meta)}|{eq1}|{eq2}|{eq3}|{eq4}"))
"#;
    let scene = compile_source(source, "/project/solo.lay", Host::default()).unwrap();
    let texts = text_contents(&scene);
    assert_eq!(
        texts,
        vec!["true|false|1|0|1|1|true|true|''|''|''|0|0|true|false|true|false"]
    );
    assert_ne!(scene.ctx_reads & CTX_PAGE_NUMBER, 0);
    assert_ne!(scene.ctx_reads & CTX_PAGE_TOTAL, 0);
    assert_ne!(scene.ctx_reads & CTX_DOC_META, 0);
}

#[test]
fn is_main_is_lexical_for_imported_modules_and_enables_self_preview() {
    let theme = r#"
export function badge() {
    return text(f"{ctx.is_main}|{ctx.page.number}/{ctx.page.total}")
}
export function footer() {
    return text(f"{ctx.doc.name}:{ctx.page.number}/{ctx.page.total}")
}
if ctx.is_main {
    p = canvas(size=(60mm, 30mm))
    p.add(badge())
}
"#;
    let slide = r#"
import { badge, footer } from "./theme.lay"
p = canvas(size=(100mm, 50mm))
p.add(text(f"entry:{ctx.is_main}"))
p.add(badge())
p.add(footer())
"#;
    let deck = r#"
doc = document(name="Deck")
doc.add(page(src="slide.lay", id="s1"))
doc.add(page(src="slide.lay", id="s2"))
doc.add(page(src="slide.lay", id="s3"))
"#;
    let host = Host {
        files: BTreeMap::from([
            ("/project/theme.lay".into(), theme.as_bytes().to_vec()),
            ("/project/slide.lay".into(), slide.as_bytes().to_vec()),
        ]),
        ..Host::default()
    };

    // Standalone compilation of component library executes self-preview branch.
    let solo = compile_source(theme, "/project/theme.lay", host.clone()).unwrap();
    assert_eq!(text_contents(&solo), vec!["true|1/1"]);

    // Importing theme.lay from slides skips its self-preview block, keeps lexical is_main=false
    // inside badge(), while resolving dynamic page/doc context.
    let doc = compile_document_source(deck, "/project/deck.laydoc", host).unwrap();
    assert_eq!(doc.pages.len(), 3);
    assert_eq!(
        text_contents(&doc.pages[0].scene),
        vec!["entry:true", "false|1/3", "Deck:1/3"]
    );
    assert_eq!(
        text_contents(&doc.pages[1].scene),
        vec!["entry:true", "false|2/3", "Deck:2/3"]
    );
    assert_eq!(
        text_contents(&doc.pages[2].scene),
        vec!["entry:true", "false|3/3", "Deck:3/3"]
    );
}

#[test]
fn multipage_ctx_numbers_progress_meta_and_template_reuse() {
    let template = r#"
p = canvas(size=(120mm, 60mm))
margin = ctx.doc.meta["margin"]
author = ctx.doc.meta.get("author", "unknown")
fallback = ctx.doc.meta.get("missing", "fb")
section = ctx.page.meta.get("section", "none")
keys = ctx.doc.meta.keys()
p.add(
    text(f"{ctx.in_document}|{ctx.page.number}/{ctx.page.total}|i={ctx.page.index}|p={ctx.page.progress}|f={ctx.page.is_first}|l={ctx.page.is_last}|id={ctx.page.id}|name={ctx.page.name}|doc={ctx.doc.name}|a={author}|fb={fallback}|sec={section}|k={keys[0]},{keys[1]}"),
    offset=(margin, 5mm),
)
"#;
    let deck = r#"
doc = document(
    name="Quarterly",
    meta={"author": "Ada", "margin": 12mm, "tags": ["a", "b"], "accent": rgb(10, 20, 30)},
)
p1 = page(src="tpl.lay", id="cover", name="Cover", meta={"section": "Intro"})
p2 = page(src="tpl.lay", id="mid", name="Middle", meta={"section": "Methods"})
p3 = page(src="tpl.lay", id="end", name="Summary")
# Verify doc.meta and page.meta are also readable inside .laydoc
assert_ok = doc.meta["author"] == "Ada" and p1.meta["section"] == "Intro" and len(p3.meta) == 0
if assert_ok {
    doc.add(p1)
    doc.add(p2)
    doc.add(p3)
}
"#;
    let host = Host {
        files: BTreeMap::from([("/project/tpl.lay".into(), template.as_bytes().to_vec())]),
        ..Host::default()
    };
    let doc = compile_document_source(deck, "/project/deck.laydoc", host).unwrap();
    assert_eq!(doc.pages.len(), 3);
    assert!(!std::sync::Arc::ptr_eq(&doc.pages[0].scene, &doc.pages[1].scene));
    assert!(!std::sync::Arc::ptr_eq(&doc.pages[1].scene, &doc.pages[2].scene));
    assert_eq!(
        text_contents(&doc.pages[0].scene),
        vec!["true|1/3|i=0|p=0|f=true|l=false|id=cover|name=Cover|doc=Quarterly|a=Ada|fb=fb|sec=Intro|k=author,margin"]
    );
    assert_eq!(
        text_contents(&doc.pages[1].scene),
        vec!["true|2/3|i=1|p=0.5|f=false|l=false|id=mid|name=Middle|doc=Quarterly|a=Ada|fb=fb|sec=Methods|k=author,margin"]
    );
    assert_eq!(
        text_contents(&doc.pages[2].scene),
        vec!["true|3/3|i=2|p=1|f=false|l=true|id=end|name=Summary|doc=Quarterly|a=Ada|fb=fb|sec=none|k=author,margin"]
    );
    // Verify `margin = 12mm` preserved its physical unit when placed as offset x.
    assert!((doc.pages[0].scene.nodes[0].x - 12.0).abs() < 1e-6);
}

#[test]
fn ctx_shadowing_and_error_cases() {
    // User binding shadows built-in ctx cleanly.
    let shadowed = r#"
ctx = {"custom": "ok"}
p = canvas(size=(40mm, 20mm))
p.add(text(ctx["custom"]))
"#;
    let scene = compile_source(shadowed, "/project/shadow.lay", Host::default()).unwrap();
    assert_eq!(text_contents(&scene), vec!["ok"]);
    assert_eq!(scene.ctx_reads, 0);

    // Unknown ctx properties fail with E_NAME.
    for bad in ["ctx.nope", "ctx.page.nope", "ctx.doc.nope"] {
        let src = format!("p = canvas(size=(20mm, 20mm))\nx = {bad}");
        let err = compile_source(&src, "/project/bad.lay", Host::default()).unwrap_err();
        assert_eq!(err.code, "E_NAME", "{bad}: {err}");
    }

    // Non-dict or non-pure-data meta in .laydoc fails with E_TYPE.
    let host = Host {
        files: BTreeMap::from([(
            "/project/a.lay".into(),
            b"p = canvas(size=(10mm, 10mm))".to_vec(),
        )]),
        ..Host::default()
    };
    for bad_doc in [
        "d = document(meta=123)\nd.add(page(src=\"a.lay\"))",
        "d = document()\nd.add(page(src=\"a.lay\", meta=\"bad\"))",
        "d = document()\np = page(src=\"a.lay\")\nd.add(page(src=\"a.lay\", id=\"b\", meta={\"obj\": p}))",
    ] {
        let err = plan_source(bad_doc, "/project/deck.laydoc", host.clone()).unwrap_err();
        assert_eq!(err.code, "E_TYPE", "{bad_doc}: {err}");
    }
}

#[test]
fn compile_session_query_cache_respects_ctx_reads() {
    let tpl = r#"
p = canvas(size=(60mm, 30mm))
label = f"{ctx.page.number}/{ctx.page.total}"
p.add(text(label))
"#;
    let deck = r#"
d = document(name="S")
d.add(page(src="tpl.lay", id="a"))
d.add(page(src="tpl.lay", id="b"))
"#;
    let host = Host {
        files: BTreeMap::from([("/project/tpl.lay".into(), tpl.as_bytes().to_vec())]),
        ..Host::default()
    };
    let plan = plan_source(deck, "/project/deck.laydoc", host.clone()).unwrap();
    let mut session = CompileSession::new(false);
    session.sync_host(&host, 1).unwrap();
    let s1 = session.evaluate_page(plan.page(1).unwrap()).unwrap();
    let s2 = session.evaluate_page(plan.page(2).unwrap()).unwrap();
    let s1_again = session.evaluate_page(plan.page(1).unwrap()).unwrap();
    assert_eq!(text_contents(&s1), vec!["1/2"]);
    assert_eq!(text_contents(&s2), vec!["2/2"]);
    assert_eq!(text_contents(&s1_again), vec!["1/2"]);
    assert_ne!(s1_again.ctx_reads & CTX_PAGE_NUMBER, 0);
    assert_ne!(s1_again.ctx_reads & CTX_PAGE_TOTAL, 0);

    // Direct compile_page also honors PageContext.
    let direct = compile_page(plan.page(2).unwrap(), Host {
        files: BTreeMap::from([("/project/tpl.lay".into(), tpl.as_bytes().to_vec())]),
        ..Host::default()
    })
    .unwrap();
    assert_eq!(text_contents(&direct), vec!["2/2"]);
}
