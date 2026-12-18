//! Static, non-evaluating language services shared by native LSP and WebAssembly.
mod bindings;
mod colors;
mod connections;
mod file_references;
mod formatting;
mod index;
pub mod inspect;
pub mod lsp;
pub mod stylesheets;
use index::{Symbol, Token, index, tokens};
use laymesh_core::{
    engine::{API, predefined_value, predefined_variables},
    parser::{self, Expr, ExprKind, Stmt, StmtKind},
};
use regex::Regex;
use serde_json::{Value as J, json};
use std::collections::{BTreeMap, BTreeSet};
use std::{
    cell::RefCell,
    hash::{Hash, Hasher},
};
#[derive(Default)]
pub struct LanguageService {
    pub documents: BTreeMap<String, String>,
    pub locale: String,
    stylesheet_indexes: RefCell<BTreeMap<String, (u64, std::sync::Arc<stylesheets::Index>)>>,
    indexes: RefCell<BTreeMap<String, (u64, bool, index::Index)>>,
    parsed_cache: RefCell<
        BTreeMap<
            String,
            (
                u64,
                std::sync::Arc<Vec<Token>>,
                std::sync::Arc<Result<Vec<Stmt>, laymesh_core::Diagnostic>>,
            ),
        >,
    >,
    bindings: RefCell<Option<(u64, bindings::Graph)>>,
}
#[derive(Default)]
struct Context {
    name: String,
    receiver: String,
    parameter: String,
    used: Vec<String>,
    positional: usize,
    prefix: String,
}
// Restrict library suggestions to stylesheet arguments and CSS import paths;
// arbitrary strings and comments must keep their ordinary editor behavior.
fn stylesheet_range(source: &str, offset: usize, css: bool) -> Option<(usize, usize, bool)> {
    let offset = offset.min(source.len());
    if let Some(t) = tokens(source)
        .into_iter()
        .find(|t| t.kind == "string" && t.from < offset && offset <= t.to)
    {
        let quote = t.text.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        let import = css
            && Regex::new(r"(?s)@import\s+(?:url\(\s*)?$")
                .unwrap()
                .is_match(&source[..t.from]);
        let argument = !css && context(source, t.from).is_some_and(|c| c.parameter == "stylesheet");
        if import || argument {
            return Some((
                t.from + 1,
                t.to - usize::from(t.text.len() > 1 && t.text.ends_with(quote)),
                true,
            ));
        }
    }
    if css
        && Regex::new(r"(?s)@import\s+(?:url\(\s*)?$")
            .unwrap()
            .is_match(&source[..offset])
    {
        return Some((offset, offset, false));
    }
    if !css
        && context(source, offset).is_some_and(|c| c.parameter == "stylesheet")
        && source[..offset].trim_end().ends_with(['=', '[', ','])
    {
        return Some((offset, offset, false));
    }
    None
}
fn stylesheet_doc(library: &laymesh_core::style::StylesheetMetadata, en: bool) -> String {
    format!(
        "**{} {}** · {}\n\n`{}`\n\n{}\n\nSHA-256: `{}`",
        library.name,
        library.version,
        library.license,
        library.path(),
        if en {
            "Bundled offline. Explicitly import with canvas(stylesheet=...) or CSS @import. Inline style blocks allow one .lay file; shared themes are optional."
        } else {
            "离线内置，需通过 canvas(stylesheet=...) 或 CSS @import 显式导入。内嵌 style 可使用单个 .lay 文件；共享主题是可选的。"
        },
        library.sha256
    ) + &format!(
        "\n\n[{}]({})",
        if en {
            "Upstream source"
        } else {
            "上游来源"
        },
        library.source
    )
}
pub(crate) fn resolve(uri: &str, relative: &str) -> String {
    if relative.starts_with("@laymesh/") {
        return relative.into();
    }
    if let Some(path) = uri.strip_prefix("file://") {
        // URI paths are independent of the host filesystem's separators.
        let (authority, path) = if path.starts_with('/') {
            ("", path)
        } else {
            path.split_once('/').unwrap_or((path, ""))
        };
        let relative = if cfg!(windows) {
            relative.replace('\\', "/")
        } else {
            relative.to_owned()
        };
        let mut encoded = String::new();
        for byte in relative.bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~/:".contains(&byte) {
                encoded.push(byte as char);
            } else {
                encoded.push_str(&format!("%{byte:02X}"));
            }
        }
        let drive_path = relative.as_bytes().get(1) == Some(&b':')
            && relative
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphabetic);
        let joined = if drive_path {
            format!("/{encoded}")
        } else if encoded.starts_with('/') {
            encoded
        } else {
            format!(
                "{}/{encoded}",
                path.rsplit_once('/')
                    .map(|(parent, _)| parent)
                    .unwrap_or("")
            )
        };
        let mut parts: Vec<&str> = Vec::new();
        for part in joined.split('/') {
            match part {
                "" | "." => {}
                ".." => {
                    if !(parts.len() == 1 && parts[0].ends_with(':')) {
                        parts.pop();
                    }
                }
                _ => parts.push(part),
            }
        }
        format!("file://{authority}/{}", parts.join("/"))
    } else {
        laymesh_core::model::resolve(uri, relative)
    }
}
pub(crate) fn resolve_module(uri: &str, relative: &str) -> String {
    let r = resolve(uri, relative);
    if std::path::Path::new(&r).extension().is_none() {
        format!("{r}.lay")
    } else {
        r
    }
}
fn import_path_range(source: &str, offset: usize) -> Option<(usize, usize, bool)> {
    let offset = offset.min(source.len());
    let ts: Vec<Token> = tokens(source)
        .into_iter()
        .filter(|t| t.kind != "comment")
        .collect();
    for (idx, t) in ts.iter().enumerate() {
        if t.kind == "string" && t.from < offset && offset <= t.to {
            let prev = idx.checked_sub(1).map(|j| ts[j].text.as_str());
            if matches!(prev, Some("import" | "from")) {
                let quote = t.text.chars().next()?;
                if matches!(quote, '\'' | '"') {
                    return Some((
                        t.from + 1,
                        t.to - usize::from(t.text.len() > 1 && t.text.ends_with(quote)),
                        true,
                    ));
                }
            }
        }
    }
    None
}
fn strs(j: &J) -> Vec<String> {
    j.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}
fn api() -> &'static J {
    &laymesh_core::engine::API
}
fn entries() -> &'static Vec<J> {
    API["api"].as_array().unwrap()
}
fn entry(name: &str) -> Option<J> {
    entries().iter().find(|a| a["name"] == name).cloned()
}
fn desc<'a>(p: &'a J, en: bool) -> &'a str {
    p[if en { "descriptionEn" } else { "description" }]
        .as_str()
        .unwrap_or("")
}
pub fn api_doc_url(name: &str, param: Option<&str>, en: bool) -> String {
    let base = format!(
        "https://muxkin.github.io/LayMesh/{}docs/api/{}{}.html",
        if en { "en/" } else { "" },
        name.replace('.', "-"),
        if en { "" } else { ".zh-CN" },
    );
    match param {
        Some(p) if !p.is_empty() => format!("{base}#param-{p}"),
        _ => base,
    }
}
pub fn diagnostic_doc_url(code: &str, en: bool) -> Option<String> {
    if !(code.starts_with("E_") || code.starts_with("W_"))
        || !code
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return None;
    }
    Some(format!(
        "https://muxkin.github.io/LayMesh/{}docs/topics/diagnostics{}.html#{code}",
        if en { "en/" } else { "" },
        if en { "" } else { ".zh-CN" },
    ))
}
fn link(name: &str, en: bool) -> String {
    format!(
        "[{}]({})",
        if en { "Documentation" } else { "文档" },
        api_doc_url(name, None, en),
    )
}
fn param_link(owner: &str, param: Option<&str>, en: bool) -> String {
    format!(
        "[{}]({})",
        if en { "Documentation" } else { "文档" },
        api_doc_url(owner, param, en),
    )
}
fn parameter_doc(p: &J, en: bool, owner: &str) -> String {
    let mut out = vec![
        format!(
            "**{}** — `{}`",
            p["name"].as_str().unwrap_or(""),
            parameter_type(p)
        ),
        desc(p, en).into(),
    ];
    for value in strs(&p["values"]) {
        let explanation = p["valueDescriptions"][&value][if en { "en" } else { "zh" }]
            .as_str()
            .unwrap_or("");
        out.push(format!("`{value}`: {explanation}"));
    }
    if let Some(parent) = p["defaultFrom"].as_str() {
        out.push(format!(
            "{} `{parent}`",
            if en {
                "Default inherits"
            } else {
                "默认继承"
            }
        ));
    }
    if p["unit"] != "none" {
        out.push(format!(
            "{}: {}",
            if en { "Unit" } else { "单位" },
            if p["unit"] == "geometry" {
                "figure unit (default mm)"
            } else {
                p["unit"].as_str().unwrap_or("")
            }
        ))
    }
    if let Some(d) = p["default"].as_str() {
        out.push(format!("{}: `{d}`", if en { "Default" } else { "默认" }))
    }
    if let Some(e) = p["example"].as_str() {
        out.push(format!("```lay\n{e}\n```"))
    }
    if !owner.is_empty() {
        out.push(param_link(owner, p["name"].as_str(), en));
    }
    out.into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}
fn parameter_type(p: &J) -> String {
    let values = strs(&p["values"]);
    if values.is_empty() {
        return p["type"].as_str().unwrap_or("value").into();
    }
    let mut typ = values
        .iter()
        .map(|v| format!("\"{v}\""))
        .collect::<Vec<_>>()
        .join(" | ");
    if p["name"] == "anchor" && values.contains(&"top_left".into()) {
        typ.push_str(" | self selector");
    }
    if p["type"].as_str().is_some_and(|t| t.contains("boolean")) {
        typ.push_str(" | boolean");
    }
    if p["name"] == "position" {
        typ.push_str(" | (length, length)");
    }
    typ
}
fn variable_doc(name: &str, value: &str) -> String {
    format!("```lay\n{name}: string = {}\n```", json!(value))
}
fn builtin(name: &str, en: bool) -> Option<J> {
    let e = entry(name)?;
    let mut names = strs(&e["positional"]);
    for p in e["parameters"].as_array().unwrap() {
        let n = p["name"].as_str().unwrap().to_string();
        if !names.contains(&n) {
            names.push(n)
        }
    }
    let ps:Vec<J>=names.iter().map(|n|{let p=e["parameters"].as_array().unwrap().iter().find(|p|p["name"]==*n).cloned().or_else(||if n=="material"{None}else{entries().iter().flat_map(|a|a["parameters"].as_array().unwrap()).find(|p|p["name"]==*n).cloned()}).unwrap_or(json!({"name":n,"type":"material","description":"需要放置的素材。","descriptionEn":"Material to place."}));let positional=strs(&e["positional"]).contains(n);let named=e["parameters"].as_array().unwrap().iter().any(|p|p["name"]==*n);json!({"name":n,"type":parameter_type(&p),"description":desc(&p,en),"unit":p["unit"],"example":p["example"],"documentation":parameter_doc(&p,en,name),"default":p["default"],"required":strs(&e["required"]).contains(n),"kind":if positional{if named{"either"}else{"positional"}}else{"named"},"label":[0,0]})}).collect();
    Some(
        json!({"name":name,"summary":desc(&e,en),"returns":e["returns"][if en{"en"}else{"zh"}],"documentation":format!("{}\n\n{}",desc(&e,en),link(name,en)),"parameters":ps}),
    )
}
fn authored(s: &Symbol, name: &str, en: bool) -> J {
    let d = s.doc.select(en);
    let ps:Vec<J>=s.parameters.iter().map(|p|{let n=p["name"].as_str().unwrap();let info=d.parameters.get(n).cloned().unwrap_or(json!({}));let default=p["default"].clone();json!({"name":n,"type":info["type"].as_str().unwrap_or("value"),"description":info["description"].as_str().unwrap_or(""),"default":default,"required":default.is_null(),"kind":"either","documentation":format!("**{n}**\n\n{}{}",info["description"].as_str().unwrap_or(""),default.as_str().map(|s|format!("\n\n{}: `{s}`",if en{"Default"}else{"默认"})).unwrap_or_default()),"label":[0,0]})}).collect();
    json!({"name":name,"summary":d.body.split("\n\n").next().unwrap_or(""),"documentation":s.doc.markdown(en),"parameters":ps})
}
fn word(source: &str, offset: usize) -> (usize, usize, String) {
    let mut a = offset.min(source.len());
    while a > 0
        && source.as_bytes()[a - 1].is_ascii()
        && (source.as_bytes()[a - 1].is_ascii_alphanumeric()
            || b"_-".contains(&source.as_bytes()[a - 1]))
    {
        a -= 1
    }
    let mut b = offset.min(source.len());
    while b < source.len()
        && (source.as_bytes()[b].is_ascii_alphanumeric() || b"_-".contains(&source.as_bytes()[b]))
    {
        b += 1
    }
    (a, b, source[a..b].into())
}
fn receiver_before(source: &str, offset: usize) -> Option<String> {
    let ts: Vec<Token> = tokens(&source[..offset.min(source.len())])
        .into_iter()
        .filter(|t| t.kind != "comment")
        .collect();
    if ts.last()?.text != "." {
        return None;
    }
    let end = ts.last()?.from;
    let mut depth = 0;
    let mut start = end;
    for t in ts[..ts.len() - 1].iter().rev() {
        if depth == 0 && start < end && source[t.to..start].contains('\n') {
            break;
        }
        match t.text.as_str() {
            ")" | "]" | "}" => depth += 1,
            "(" | "[" | "{" if depth > 0 => depth -= 1,
            "(" | "[" | "{" => break,
            _ if depth == 0 && t.text != "." && t.kind != "name" => break,
            _ => {}
        }
        if depth == 0 && start < end && source[t.to..start].contains('\n') {
            break;
        }
        start = t.from;
    }
    (start < end).then(|| source[start..end].trim().to_string())
}
fn expression(source: &str) -> Option<Expr> {
    let stmts = parser::parse(&format!("__probe={source}"), "<completion>").ok()?;
    match stmts.into_iter().next()?.kind {
        StmtKind::Bind(_, e, _) => Some(e),
        _ => None,
    }
}
fn type_info(typ: &str) -> &'static J {
    let typ = if typ == "table" { "dict" } else { typ };
    if API["valueTypes"].get(typ).is_some() {
        &API["valueTypes"][typ]
    } else {
        &API["geometryTypes"][typ]
    }
}
fn geometry_member_type(typ: &str, name: &str) -> Option<String> {
    type_info(typ)["members"][name].as_str().map(str::to_string)
}
fn member_doc(parent_typ: &str, name: &str, member_typ: &str, en: bool) -> String {
    let entry = &type_info(parent_typ)["memberDocs"][name];
    if entry.is_object() {
        let text = desc(entry, en);
        if !text.is_empty() {
            return text.to_string();
        }
    }
    desc(type_info(member_typ), en).to_string()
}
fn geometry_surface(name: &str) -> Option<String> {
    entries()
        .iter()
        .find(|e| {
            e["geometryMethod"] == true
                && e["name"].as_str().unwrap().rsplit('.').next() == Some(name)
        })
        .and_then(|e| e["name"].as_str().map(str::to_string))
}
fn expression_type(e: &Expr, lookup: &impl Fn(&str) -> Option<String>) -> Option<String> {
    match &e.kind {
        ExprKind::Number(_, _) => Some("number".into()),
        ExprKind::String(_, _, _) => Some("string".into()),
        ExprKind::Bool(_) => Some("bool".into()),
        ExprKind::Unary(op, value) => {
            if op == "not" {
                Some("bool".into())
            } else {
                expression_type(value, lookup)
            }
        }
        ExprKind::Binary(op, a, b) => {
            if ["==", "!=", "<", ">", "<=", ">=", "and", "or", "in", "not in"]
                .contains(&op.as_str())
            {
                Some("bool".into())
            } else if op == "*" {
                let a = expression_type(a, lookup);
                let b = expression_type(b, lookup);
                if a.as_deref() == Some("list") || b.as_deref() == Some("list") {
                    Some("list".into())
                } else if a == b {
                    a
                } else {
                    None
                }
            } else {
                let a = expression_type(a, lookup)?;
                let b = expression_type(b, lookup)?;
                (a == b).then_some(a)
            }
        }
        ExprKind::Dict(_) | ExprKind::DictComp(..) => Some("dict".into()),
        ExprKind::List(_) | ExprKind::ListComp(..) => Some("list".into()),
        ExprKind::Slice(receiver, ..) => expression_type(receiver, lookup),
        ExprKind::Ref(ps) => {
            let mut typ = lookup(&ps[0]).or_else(|| match ps[0].as_str() {
                "self" => Some("instance".into()),
                "ctx" => Some("context".into()),
                _ => None,
            })?;
            for member in &ps[1..] {
                typ = geometry_member_type(&typ, member)?;
            }
            Some(typ)
        }
        ExprKind::Member(receiver, name) => {
            geometry_member_type(&expression_type(receiver, lookup)?, name)
        }
        ExprKind::Index(receiver, _) => type_info(&expression_type(receiver, lookup)?)["index"]
            .as_str()
            .map(str::to_string),
        ExprKind::Method(receiver, name, _) => {
            let typ = expression_type(receiver, lookup)?;
            if typ == "canvas" && name == "slots" {
                return Some("canvas".into());
            }
            if typ == "canvas" && name == "step" {
                return Some("step".into());
            }
            if (name == "add" || name == "fuse") && matches!(typ.as_str(), "canvas" | "group" | "document") {
                return Some(if typ == "document" { "page" } else { "instance" }.into());
            }
            type_info(&typ)["methods"][name]
                .as_str()
                .map(str::to_string)
        }
        ExprKind::Invoke(_, _) => None,
        ExprKind::Call(ps, _) => {
            if ps.len() == 2
                && lookup(&ps[0]).is_none()
                && entry(&ps.join(".")).is_some_and(|e| e["namespaceConstructor"] == true)
            {
                return Some(ps.join("."));
            }
            if ps.len() == 1 {
                if ps[0] == "add" && lookup("add").is_none() {
                    return Some("instance".into());
                }
                return Some(
                    entry(&ps[0])
                        .and_then(|a| a["returnType"].as_str().map(str::to_string))
                        .unwrap_or_else(|| ps[0].clone()),
                );
            }
            let mut typ = lookup(&ps[0]).or_else(|| match ps[0].as_str() {
                "self" => Some("instance".into()),
                "ctx" => Some("context".into()),
                _ => None,
            })?;
            if ps.len() == 2 && typ.starts_with("module:") {
                return Some(format!("{}::{}", typ, ps[1]));
            }
            for member in &ps[1..ps.len() - 1] {
                typ = geometry_member_type(&typ, member)?;
            }
            let method = ps.last()?;
            if typ == "canvas" && method == "slots" {
                return Some("canvas".into());
            }
            if typ == "canvas" && method == "step" {
                return Some("step".into());
            }
            if method == "add" || method == "fuse" {
                return Some(
                    if typ == "document" {
                        "page"
                    } else {
                        "instance"
                    }
                    .into(),
                );
            }
            type_info(&typ)["methods"][method]
                .as_str()
                .map(str::to_string)
                .or_else(|| matches!(method.as_str(), "data" | "axis").then(|| "anchor".into()))
        }
        ExprKind::Spread(_) => None,
    }
}
fn context(source: &str, offset: usize) -> Option<Context> {
    let ts: Vec<Token> = tokens(&source[..offset.min(source.len())])
        .into_iter()
        .filter(|t| t.kind != "comment")
        .collect();
    let mut stack = vec![];
    for (i, t) in ts.iter().enumerate() {
        if ["(", "[", "{"].contains(&t.text.as_str()) {
            stack.push(i)
        } else if [")", "]", "}"].contains(&t.text.as_str()) {
            let open = match t.text.as_str() {
                ")" => "(",
                "]" => "[",
                _ => "{",
            };
            if let Some(at) = stack.iter().rposition(|&j| ts[j].text == open) {
                stack.truncate(at)
            }
        }
    }
    let &at = stack.iter().rev().find(|&&i| {
        ts[i].text == "("
            && i > 0
            && ts[i - 1].kind == "name"
            && (i < 2 || ts[i - 2].text != "function")
    })?;
    let mut c = Context {
        name: ts[at - 1].text.clone(),
        ..Context::default()
    };
    if at >= 3 && ts[at - 2].text == "." {
        c.receiver = receiver_before(source, ts[at - 2].to).unwrap_or_default()
    }
    let mut depth = 0;
    let mut start = at + 1;
    for i in at + 1..ts.len() {
        let t = &ts[i];
        if ["(", "[", "{"].contains(&t.text.as_str()) {
            depth += 1
        } else if [")", "]", "}"].contains(&t.text.as_str()) {
            depth -= 1
        } else if depth == 0 {
            if t.text == "," {
                if c.parameter.is_empty() && i > start {
                    c.positional += 1
                }
                c.parameter.clear();
                start = i + 1;
            }
            if i == start && t.kind == "name" && ts.get(i + 1).is_some_and(|t| t.text == "=") {
                c.parameter = t.text.clone();
                c.used.push(t.text.clone());
            }
        }
    }
    if ts.len() == start + 1 && ts[start].kind == "name" {
        c.prefix = ts[start].text.clone()
    }
    Some(c)
}
impl LanguageService {
    pub fn new(locale: &str) -> Self {
        Self {
            documents: BTreeMap::new(),
            locale: locale.into(),
            ..Self::default()
        }
    }
    pub fn update(&mut self, uri: &str, text: &str) {
        self.documents.insert(uri.into(), text.into());
    }
    pub fn remove(&mut self, uri: &str) {
        self.documents.remove(uri);
        self.indexes.borrow_mut().remove(uri);
        self.parsed_cache.borrow_mut().remove(uri);
        self.stylesheet_indexes.borrow_mut().remove(uri);
    }
    pub(crate) fn parsed(
        &self,
        uri: &str,
    ) -> (
        std::sync::Arc<Vec<Token>>,
        std::sync::Arc<Result<Vec<Stmt>, laymesh_core::Diagnostic>>,
    ) {
        let source = self.source(uri);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        source.hash(&mut hasher);
        let hash = hasher.finish();
        let mut cache = self.parsed_cache.borrow_mut();
        if let Some((h, ts, ast)) = cache.get(uri)
            && *h == hash
        {
            return (ts.clone(), ast.clone());
        }
        let ts = std::sync::Arc::new(tokens(source));
        let ast = std::sync::Arc::new(parser::parse(source, uri));
        cache.insert(uri.into(), (hash, ts.clone(), ast.clone()));
        (ts, ast)
    }
    fn en(&self) -> bool {
        !self.locale.to_lowercase().starts_with("zh")
    }
    fn source(&self, uri: &str) -> &str {
        self.documents
            .get(uri)
            .map(String::as_str)
            .or_else(|| stylesheets::content(uri))
            .unwrap_or("")
    }
    fn module_export(&self, mod_uri: &str, name: &str) -> Option<Symbol> {
        let s = self
            .document_index(mod_uri)
            .symbols
            .into_iter()
            .find(|s| s.exported && s.scope_from == 0 && s.name == name)?;
        if !s.alias.is_empty() {
            self.resolve(mod_uri, &s.alias, s.from.saturating_sub(1), &mut BTreeSet::new())
                .filter(|target| target.kind == "function")
                .or(Some(s))
        } else {
            Some(s)
        }
    }
    fn document_index(&self, uri: &str) -> index::Index {
        let source = self.source(uri);
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        source.hash(&mut hasher);
        let hash = hasher.finish();
        let en = self.en();
        let mut cached = self.indexes.borrow_mut();
        if !cached
            .get(uri)
            .is_some_and(|(h, e, _)| *h == hash && *e == en)
        {
            cached.insert(uri.into(), (hash, en, index(uri, source, en)));
        }
        cached[uri].2.clone()
    }
    fn binding_graph(&self) -> bindings::Graph {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.documents.hash(&mut hasher);
        self.locale.hash(&mut hasher);
        let hash = hasher.finish();
        if self
            .bindings
            .borrow()
            .as_ref()
            .is_none_or(|(old, _)| *old != hash)
        {
            let graph = bindings::Graph::build(self);
            *self.bindings.borrow_mut() = Some((hash, graph));
        }
        self.bindings.borrow().as_ref().unwrap().1.clone()
    }
    fn visible(&self, uri: &str, offset: usize) -> Vec<Symbol> {
        let mut symbols = self.document_index(uri).symbols;
        symbols.retain(|s| {
            s.scope_from <= offset
                && s.scope_to >= offset
                && (s.from <= offset || matches!(s.kind.as_str(), "function" | "comp_variable"))
        });
        symbols.sort_by_key(|s| (usize::MAX - (s.scope_to - s.scope_from), s.from));
        let mut out = BTreeMap::new();
        for s in symbols {
            out.insert(s.name.clone(), s);
        }
        out.into_values().collect()
    }
    fn resolve(
        &self,
        uri: &str,
        name: &str,
        offset: usize,
        seen: &mut BTreeSet<String>,
    ) -> Option<Symbol> {
        if !seen.insert(format!("{uri}:{name}:{offset}")) {
            return None;
        }
        if let Some(s) = self
            .visible(uri, offset)
            .into_iter()
            .find(|s| s.name == name)
        {
            if !s.alias.is_empty() && s.doc.body.is_empty() && s.doc.variants.is_empty() {
                if let Some(target) = self.resolve(uri, &s.alias, s.from.saturating_sub(1), seen) {
                    if target.kind == "function" {
                        return Some(target);
                    }
                }
            }
            return Some(s);
        }
        for imp in self.document_index(uri).imports {
            if imp.alias == name
                && imp.scope_from <= offset
                && imp.scope_to >= offset
                && imp.alias_from <= offset
            {
                let target = resolve_module(uri, &imp.source);
                let s = self
                    .document_index(&target)
                    .symbols
                    .into_iter()
                    .find(|s| s.exported && s.scope_from == 0 && s.name == imp.name)?;
                return if !s.alias.is_empty() {
                    self.resolve(&target, &s.alias, s.from.saturating_sub(1), seen)
                        .filter(|target| target.kind == "function")
                        .or(Some(s))
                } else {
                    Some(s)
                };
            }
        }
        None
    }
    fn named(&self, uri: &str, offset: usize) -> Vec<(String, Symbol)> {
        let mut out: BTreeMap<String, Symbol> = self
            .visible(uri, offset)
            .into_iter()
            .map(|s| (s.name.clone(), s))
            .collect();
        for imp in self.document_index(uri).imports {
            if !out.contains_key(&imp.alias) {
                if let Some(s) = self.resolve(uri, &imp.alias, offset, &mut BTreeSet::new()) {
                    out.insert(imp.alias, s);
                }
            }
        }
        out.into_iter().collect()
    }
    fn type_of(&self, uri: &str, name: &str, offset: usize) -> Option<String> {
        self.type_of_inner(uri, name, offset, &mut BTreeSet::new())
    }
    fn type_of_inner(
        &self,
        uri: &str,
        name: &str,
        offset: usize,
        active: &mut BTreeSet<String>,
    ) -> Option<String> {
        if !active.insert(format!("{uri}:{name}:{offset}")) {
            return None;
        }
        let symbol = self.resolve(uri, name, offset, &mut BTreeSet::new())?;
        let declared = symbol.doc.select(self.en()).typ;
        if !declared.is_empty() {
            return Some(declared);
        }
        if let Some(factory) =
            self.resolve(&symbol.uri, &symbol.typ, symbol.from, &mut BTreeSet::new())
        {
            if let Some(returns) = factory.doc.select(self.en()).returns {
                if let Some(typ) = returns["type"].as_str() {
                    return Some(typ.into());
                }
            }
        }
        if let Some(value) = &symbol.value {
            if let Some(inferred) = expression_type(value, &|other| {
                self.type_of_inner(
                    &symbol.uri,
                    other,
                    symbol.from.saturating_sub(1),
                    &mut active.clone(),
                )
            }) {
                if let Some((mod_prefix, export_name)) = inferred.split_once("::")
                    && let Some(mod_uri) = mod_prefix.strip_prefix("module:")
                {
                    if let Some(exp) = self.module_export(mod_uri, export_name) {
                        if let Some(returns) = exp.doc.select(self.en()).returns
                            && let Some(t) = returns["type"].as_str()
                        {
                            return Some(t.into());
                        }
                        return self.type_of_inner(
                            mod_uri,
                            export_name,
                            self.source(mod_uri).len(),
                            &mut active.clone(),
                        );
                    }
                }
                if let Some(factory) =
                    self.resolve(&symbol.uri, &inferred, symbol.from, &mut BTreeSet::new())
                    && let Some(returns) = factory.doc.select(self.en()).returns
                    && let Some(t) = returns["type"].as_str()
                {
                    return Some(t.into());
                }
                return Some(inferred);
            }
        }
        if symbol.typ.is_empty() {
            let source = self.source(&symbol.uri);
            let tail = &source[symbol.to..];
            if let Some(rhs) = tail.trim_start().strip_prefix('=') {
                if let Some(expr) = expression(rhs.split('\n').next().unwrap_or("")) {
                    let inferred = expression_type(&expr, &|other| {
                        if other == name {
                            None
                        } else {
                            self.type_of_inner(&symbol.uri, other, symbol.from, &mut active.clone())
                        }
                    });
                    if inferred.is_some() {
                        return inferred;
                    }
                }
            }
        }
        Some(symbol.typ)
    }
    fn slots_of_function(&self, sym: &Symbol, seen: &mut BTreeSet<String>) -> BTreeMap<String, String> {
        let key = format!("{}:{}", sym.uri, sym.name);
        if !seen.insert(key) {
            return BTreeMap::new();
        }
        let src = self.source(&sym.uri);
        let Ok(stmts) = parser::parse(src, &sym.uri) else {
            return BTreeMap::new();
        };
        fn find_fn<'a>(stmts: &'a [Stmt], name: &str) -> Option<&'a [Stmt]> {
            for s in stmts {
                if let StmtKind::Function(n, _, body, _) = &s.kind
                    && n == name
                {
                    return Some(body);
                }
            }
            None
        }
        let Some(body) = find_fn(&stmts, &sym.name) else {
            return BTreeMap::new();
        };
        let mut locals = BTreeMap::<String, Expr>::new();
        let mut out = BTreeMap::new();
        fn collect(
            svc: &LanguageService,
            uri: &str,
            stmts: &[Stmt],
            locals: &mut BTreeMap<String, Expr>,
            out: &mut BTreeMap<String, String>,
            seen: &mut BTreeSet<String>,
        ) {
            for s in stmts {
                match &s.kind {
                    StmtKind::Bind(n, e, _) => {
                        locals.insert(n.clone(), e.clone());
                    }
                    StmtKind::BindPattern(pat, _) => {
                        for n in pat.names() {
                            if n != "_" {
                                locals.insert(
                                    n,
                                    Expr {
                                        identity: 0,
                                        site: 0,
                                        kind: ExprKind::Call(vec!["add".into()], vec![]),
                                        loc: s.loc,
                                    },
                                );
                            }
                        }
                    }
                    StmtKind::Return(e) => {
                        out.extend(svc.slots_of_expr(uri, e, locals, e.loc.offset, seen));
                    }
                    StmtKind::If(bs, other) => {
                        for (_, b) in bs {
                            collect(svc, uri, b, &mut locals.clone(), out, seen);
                        }
                        collect(svc, uri, other, &mut locals.clone(), out, seen);
                    }
                    StmtKind::For(_, _, b) | StmtKind::While(_, b) => {
                        collect(svc, uri, b, &mut locals.clone(), out, seen);
                    }
                    _ => {}
                }
            }
        }
        collect(self, &sym.uri, body, &mut locals, &mut out, seen);
        out
    }
    fn slots_of_expr(
        &self,
        uri: &str,
        expr: &Expr,
        locals: &BTreeMap<String, Expr>,
        offset: usize,
        seen: &mut BTreeSet<String>,
    ) -> BTreeMap<String, String> {
        match &expr.kind {
            ExprKind::Ref(ps) if ps.len() == 1 => {
                if let Some(bound) = locals.get(&ps[0]) {
                    return self.slots_of_expr(uri, bound, locals, offset, seen);
                }
                if let Some(sym) = self.resolve(uri, &ps[0], offset, &mut BTreeSet::new())
                    && let Some(val) = &sym.value
                {
                    return self.slots_of_expr(&sym.uri, val, &BTreeMap::new(), sym.from, seen);
                }
                BTreeMap::new()
            }
            ExprKind::Call(ps, args) => {
                if ps.len() >= 2 && ps.last().map(String::as_str) == Some("slots") {
                    let recv = Expr {
                        identity: 0,
                        site: 0,
                        kind: ExprKind::Ref(ps[..ps.len() - 1].to_vec()),
                        loc: expr.loc,
                    };
                    let mut out = self.slots_of_expr(uri, &recv, locals, offset, seen);
                    for (name, val) in args {
                        if let Some(slot) = name {
                            let st = self.slot_value_type(uri, val, locals, offset);
                            out.insert(slot.clone(), st);
                        }
                    }
                    return out;
                }
                if ps.len() == 1 {
                    if let Some(sym) = self.resolve(uri, &ps[0], offset, &mut BTreeSet::new())
                        && sym.kind == "function"
                    {
                        return self.slots_of_function(&sym, seen);
                    }
                } else if ps.len() == 2
                    && let Some(mod_typ) = self.type_of(uri, &ps[0], offset)
                    && let Some(mod_uri) = mod_typ.strip_prefix("module:")
                    && let Some(sym) = self.module_export(mod_uri, &ps[1])
                    && sym.kind == "function"
                {
                    return self.slots_of_function(&sym, seen);
                }
                BTreeMap::new()
            }
            ExprKind::Method(recv, method, args) if method == "slots" => {
                let mut out = self.slots_of_expr(uri, recv, locals, offset, seen);
                for (name, val) in args {
                    if let Some(slot) = name {
                        let st = self.slot_value_type(uri, val, locals, offset);
                        out.insert(slot.clone(), st);
                    }
                }
                out
            }
            _ => BTreeMap::new(),
        }
    }
    fn slot_value_type(
        &self,
        uri: &str,
        expr: &Expr,
        locals: &BTreeMap<String, Expr>,
        offset: usize,
    ) -> String {
        if let ExprKind::Ref(ps) = &expr.kind
            && ps.len() == 1
            && let Some(bound) = locals.get(&ps[0])
        {
            return self.slot_value_type(uri, bound, locals, offset);
        }
        expression_type(expr, &|name| self.type_of(uri, name, offset))
            .unwrap_or_else(|| "instance".into())
    }
    fn receiver_slots(&self, uri: &str, receiver: &str, offset: usize) -> BTreeMap<String, String> {
        let Some(expr) = expression(receiver) else {
            return BTreeMap::new();
        };
        self.slots_of_expr(uri, &expr, &BTreeMap::new(), offset, &mut BTreeSet::new())
    }
    fn receiver_type(&self, uri: &str, receiver: &str, offset: usize) -> Option<String> {
        let parsed = expression(receiver)?;
        if let Some(inferred) = expression_type(&parsed, &|name| self.type_of(uri, name, offset)) {
            if let Some((mod_prefix, export_name)) = inferred.split_once("::")
                && let Some(mod_uri) = mod_prefix.strip_prefix("module:")
                && let Some(exp) = self.module_export(mod_uri, export_name)
            {
                if let Some(returns) = exp.doc.select(self.en()).returns
                    && let Some(t) = returns["type"].as_str()
                {
                    return Some(t.into());
                }
                return self.type_of(mod_uri, export_name, self.source(mod_uri).len());
            }
            return Some(inferred);
        }
        if let ExprKind::Ref(ps) = &parsed.kind
            && ps.len() >= 2
        {
            let slots = self.receiver_slots(uri, &ps[0], offset);
            if let Some(mut typ) = slots.get(&ps[1]).cloned() {
                for member in &ps[2..] {
                    typ = geometry_member_type(&typ, member)?;
                }
                return Some(typ);
            }
        }
        None
    }
    fn callable(&self, uri: &str, offset: usize, c: &Context) -> Option<J> {
        if c.receiver == "arrow"
            && self
                .resolve(uri, "arrow", offset, &mut BTreeSet::new())
                .is_none()
        {
            return builtin(&format!("arrow.{}", c.name), self.en());
        }
        if c.receiver.is_empty() {
            if let Some(s) = self.resolve(uri, &c.name, offset, &mut BTreeSet::new()) {
                return if s.kind == "function" {
                    Some(authored(&s, &c.name, self.en()))
                } else {
                    None
                };
            }
        } else if let Some(typ) = self.receiver_type(uri, &c.receiver, offset)
            && let Some(mod_uri) = typ.strip_prefix("module:")
            && let Some(s) = self.module_export(mod_uri, &c.name)
            && s.kind == "function"
        {
            return Some(authored(&s, &format!("{}.{}", c.receiver, c.name), self.en()));
        }
        let mut name = c.name.clone();
        if !c.receiver.is_empty() {
            if let Some(typ) = self.receiver_type(uri, &c.receiver, offset) {
                if typ == "canvas" && name == "slots" {
                    return builtin("canvas.slots", self.en());
                }
                if let Some(prefix) = type_info(&typ)["methodPrefix"].as_str() {
                    if type_info(&typ)["methods"][&name].is_string() {
                        return builtin(&format!("{prefix}.{name}"), self.en());
                    }
                }
                if ["plot", "polar_plot", "radar_plot"].contains(&typ.as_str()) {
                    name = format!("plot.{name}")
                } else if typ == "instance" && ["data", "axis"].contains(&name.as_str()) {
                    name = format!("instance.{name}")
                } else if ["canvas", "step", "document"].contains(&typ.as_str()) && name == "play" {
                    name = format!("{typ}.play")
                }
            }
        }
        builtin(&name, self.en())
    }
    pub fn signature(&self, uri: &str, offset: usize) -> J {
        let Some(c) = context(self.source(uri), offset) else {
            return J::Null;
        };
        let Some(mut entry) = self.callable(uri, offset, &c) else {
            return J::Null;
        };
        let mut label = format!("{}(", entry["name"].as_str().unwrap());
        let ps = entry["parameters"].as_array_mut().unwrap();
        for (i, p) in ps.iter_mut().enumerate() {
            if i > 0 {
                label.push_str(", ")
            }
            let from = label.encode_utf16().count();
            label.push_str(p["name"].as_str().unwrap());
            if let Some(d) = p["default"].as_str() {
                label.push('=');
                label.push_str(d)
            }
            p["label"] = json!([from, label.encode_utf16().count()]);
        }
        label.push(')');
        let active = if !c.parameter.is_empty() {
            ps.iter().position(|p| p["name"] == c.parameter)
        } else {
            let positional: Vec<usize> = ps
                .iter()
                .enumerate()
                .filter(|(_, p)| p["kind"] != "named")
                .map(|(i, _)| i)
                .collect();
            let candidate = positional.get(c.positional).copied().filter(|&i| {
                !c.used
                    .contains(&ps[i]["name"].as_str().unwrap().to_string())
            });
            if candidate.is_some() && c.prefix.is_empty() {
                candidate
            } else {
                let consumed: BTreeSet<usize> =
                    positional.iter().take(c.positional).copied().collect();
                let eligible: Vec<usize> = ps
                    .iter()
                    .enumerate()
                    .filter(|(i, p)| {
                        p["kind"] != "positional"
                            && !consumed.contains(i)
                            && !c.used.contains(&p["name"].as_str().unwrap().to_string())
                            && (c.prefix.is_empty()
                                || p["name"].as_str().unwrap().starts_with(&c.prefix))
                    })
                    .map(|(i, _)| i)
                    .collect();
                if c.prefix.is_empty() || eligible.len() == 1 {
                    eligible.first().copied()
                } else {
                    None
                }
            }
        };
        entry["label"] = json!(label);
        if let Some(i) = active {
            entry["activeParameter"] = json!(i);
        }
        entry
    }
    pub fn hover(&self, uri: &str, offset: usize) -> J {
        let source = self.source(uri);
        if let Some((from, to, name, kind)) = self.stylesheet_at(uri, offset) {
            let matches: Vec<_> = self
                .stylesheet_symbols(uri)
                .into_iter()
                .filter(|s| s.name == name && s.kind == kind)
                .collect();
            if !matches.is_empty() {
                return json!({"from":from,"to":to,"contents":matches.iter().map(|s|s.documentation(self.en())).collect::<Vec<_>>().join("\n\n")});
            }
        }
        let css =
            uri.ends_with(".lcss") || uri.ends_with(".css") || css_region(source, offset).is_some();
        if let Some((from, to, _)) = stylesheet_range(source, offset, css) {
            if let Some(library) = laymesh_core::style::bundled_stylesheets()
                .iter()
                .find(|l| l.path() == source[from..to])
            {
                return json!({"from":from,"to":to,"contents":stylesheet_doc(library,self.en())});
            }
        }
        if !css
            && let Some((from, to, _)) = import_path_range(source, offset)
        {
            let target = resolve_module(uri, &source[from..to]);
            if let Some(m) = laymesh_core::stdlib::bundled_modules().find(|m| m.path == target) {
                let summary = if self.en() { m.summary_en } else { m.summary_zh };
                return json!({"from":from,"to":to,"contents":format!("**{}**\n\n{}", m.path, summary)});
            }
        }
        let (from, to, w) = word(source, offset);
        if w.is_empty() {
            return J::Null;
        }
        let en = self.en();
        let canonical = w.replace('-', "_");
        if source[to..].trim_start().starts_with('=') {
            if let Some(c) = context(source, from) {
                if let Some(e) = self.callable(uri, offset, &c) {
                    if let Some(p) = e["parameters"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["name"] == canonical)
                    {
                        return json!({"from":from,"to":to,"contents":p["documentation"]});
                    }
                }
            }
        }
        if (uri.ends_with(".lcss") || uri.ends_with(".css")) || css_region(source, offset).is_some()
        {
            if let Some((_, zh, en_text)) = MOTION_PROPERTIES.iter().find(|(name, _, _)| *name == w)
            {
                return json!({"from":from,"to":to,"contents":if en{en_text}else{zh}});
            }
            if let Some(p) = api()["cssProperties"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["name"] == w.replace('_', "-"))
            {
                return json!({"from":from,"to":to,"contents":parameter_doc(p,en,"")});
            }
        }
        let graph = self.binding_graph();
        let binding = graph.at(uri, offset);
        if let Some(s) = binding.and_then(|o| {
            self.resolve(uri, &w, offset, &mut BTreeSet::new())
                .or_else(|| {
                    graph
                        .indexes
                        .get(&o.key.uri)?
                        .symbols
                        .iter()
                        .find(|s| s.from == o.key.from)
                        .cloned()
                })
        }) {
            let contents = if s.kind == "function" {
                let e = authored(&s, &w, en);
                format!(
                    "```lay\n{}({})\n```\n\n{}",
                    w,
                    s.parameters
                        .iter()
                        .map(|p| p["name"].as_str().unwrap())
                        .collect::<Vec<_>>()
                        .join(", "),
                    e["documentation"].as_str().unwrap()
                )
            } else {
                let typ = self
                    .type_of(uri, &w, offset)
                    .filter(|t| !t.is_empty())
                    .or_else(|| (!s.doc.select(en).typ.is_empty()).then(|| s.doc.select(en).typ))
                    .unwrap_or_else(|| "value".into());
                let mut md = s.doc.markdown(en);
                if md.is_empty()
                    && let Some(mod_path) = typ.strip_prefix("module:")
                    && let Some(m) =
                        laymesh_core::stdlib::bundled_modules().find(|m| m.path == mod_path)
                {
                    md = (if en { m.summary_en } else { m.summary_zh }).into();
                }
                format!("```lay\n{w}: {typ}\n```\n\n{md}")
            };
            return json!({"from":from,"to":to,"contents":contents});
        }
        if !source[to..].trim_start().starts_with('(')
            && receiver_before(source, from).is_none()
            && !tokens(source)
                .iter()
                .any(|t| matches!(t.kind, "string" | "comment") && t.from <= from && t.to >= to)
        {
            if w == "ctx" {
                return json!({"from":from,"to":to,"contents":format!("```lay\nctx: context\n```\n\n{}", desc(type_info("context"), en))});
            }
            if let Some(c) = context(source, from)
                && let Some(e) = self.callable(uri, offset, &c)
                && let Some(api) = entry(e["name"].as_str().unwrap_or(""))
            {
                let positional = e["parameters"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|p| p["kind"] != "named")
                    .nth(c.positional)
                    .and_then(|p| p["name"].as_str())
                    .unwrap_or("");
                let selected = if c.parameter.is_empty() {
                    positional
                } else {
                    &c.parameter
                };
                if let Some(param) = api["parameters"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|p| p["name"] == selected)
                    && laymesh_core::engine::Engine::param_accepts_bare_word(param, &w)
                    && let Some(value) = predefined_value(&w)
                {
                    return json!({"from":from,"to":to,"contents":variable_doc(&w,value)});
                }
            }
        }
        let receiver = receiver_before(source, from).unwrap_or_default();
        let c = Context {
            name: w,
            receiver,
            ..Context::default()
        };
        if let Some(e) = self.callable(uri, offset, &c) {
            return json!({"from":from,"to":to,"contents":format!("```lay\n{}(...)\n```\n\n{}",e["name"].as_str().unwrap(),e["documentation"].as_str().unwrap())});
        }
        if let Some(parent_typ) = self.receiver_type(uri, &c.receiver, offset) {
            if let Some(typ) = geometry_member_type(&parent_typ, &c.name) {
                return json!({"from":from,"to":to,"contents":format!("**{}** → `{typ}`\n\n{}",c.name,member_doc(&parent_typ,&c.name,&typ,en))});
            }
        }
        J::Null
    }
    pub fn definition(&self, uri: &str, offset: usize) -> J {
        let css = self.stylesheet_definition(uri, offset);
        if !css.is_null() {
            return css;
        }
        let source = self.source(uri);
        let (_, _, w) = word(source, offset);
        let graph = self.binding_graph();
        if let Some(o) = graph.at(uri, offset) {
            if let Some(s) = self
                .resolve(uri, &w, offset, &mut BTreeSet::new())
                .filter(|s| s.kind == "function")
            {
                let out_uri = stylesheets::library_uri(&s.uri);
                return json!({"uri":out_uri,"from":s.from,"to":s.to});
            }
            if let Some(mut definition) = graph.definition(&o.key) {
                if let Some(u) = definition["uri"].as_str() {
                    definition["uri"] = json!(stylesheets::library_uri(u));
                }
                return definition;
            }
        }
        if let Some(t) = tokens(source)
            .iter()
            .find(|t| t.from <= offset && t.to >= offset && t.kind == "string")
        {
            let p = t.text.trim_matches(['\'', '"']);
            let target = if p.starts_with("@laymesh/") {
                resolve_module(uri, p)
            } else {
                resolve(uri, p)
            };
            if self.documents.contains_key(&target) || stylesheets::content(&target).is_some() {
                let out_uri = if target.starts_with("@laymesh/") {
                    stylesheets::library_uri(&target)
                } else {
                    target
                };
                return json!({"uri":out_uri,"from":0,"to":0});
            }
        }
        let recv = receiver_before(source, offset.saturating_sub(w.len()));
        if let Some(recv) = recv
            && let Some(typ) = self.receiver_type(uri, &recv, offset)
            && let Some(mod_uri) = typ.strip_prefix("module:")
            && let Some(exp) = self.module_export(mod_uri, &w)
        {
            let out_uri = if exp.uri.starts_with("@laymesh/") {
                stylesheets::library_uri(&exp.uri)
            } else {
                exp.uri
            };
            return json!({"uri":out_uri,"from":exp.from,"to":exp.to});
        }
        if !w.is_empty() {
            let pattern = format!(
                r"(?:\.|--){}(?:\s|\{{|:)",
                regex::escape(w.trim_start_matches('-'))
            );
            let re = Regex::new(&pattern).unwrap();
            for (file, text) in &self.documents {
                if let Some(m) = re.find(text) {
                    return json!({"uri":file,"from":m.start(),"to":m.end()-1});
                }
            }
        }
        J::Null
    }
    pub fn completions(&self, uri: &str, offset: usize) -> J {
        let source = self.source(uri);
        let offset = offset.min(source.len());
        let before = &source[..offset];
        let line = before.rsplit('\n').next().unwrap();
        let (from, to, _) = word(source, offset);
        let en = self.en();
        let option = |label: &str, kind: &str, info: String, apply: String, detail: &str| json!({"label":label,"type":kind,"info":info,"apply":apply,"detail":detail,"from":from,"to":to});
        if line.trim_start().starts_with("##") {
            let mut out = vec![];
            let decl = index(uri, source, en)
                .symbols
                .into_iter()
                .find(|s| s.kind == "function" && s.from > offset);
            if line.contains("@lang ") {
                for tag in ["zh-CN", "en"] {
                    out.push(option(
                        tag,
                        "text",
                        String::new(),
                        tag.into(),
                        "Documentation",
                    ))
                }
            } else if line.contains("@param ") {
                if let Some(s) = decl {
                    let section = before.rsplit("## @lang").next().unwrap_or(before);
                    for p in s.parameters {
                        let n = p["name"].as_str().unwrap();
                        if !Regex::new(&format!(
                            r"@param\s+(?:\{{[^}}]*\}}\s*)?{}\b",
                            regex::escape(n)
                        ))
                        .unwrap()
                        .is_match(section)
                        {
                            out.push(option(
                                n,
                                "text",
                                String::new(),
                                format!("{n} - "),
                                "Documentation",
                            ))
                        }
                    }
                }
            } else if line.trim() == "##" {
                let params = decl.map(|s| s.parameters).unwrap_or_default();
                let build = |english| {
                    let mut a = vec![if english {
                        "Describe this declaration.".into()
                    } else {
                        "说明此声明的用途。".into()
                    }];
                    for p in &params {
                        a.push(format!(
                            "@param {} - {}",
                            p["name"].as_str().unwrap(),
                            if english {
                                "Description."
                            } else {
                                "参数说明。"
                            }
                        ))
                    }
                    a.push(format!(
                        "@returns {}",
                        if english {
                            "Result."
                        } else {
                            "返回结果。"
                        }
                    ));
                    a
                };
                let template = build(en).join("\n## ");
                let mut bilingual = vec!["@lang zh-CN".into()];
                bilingual.extend(build(false));
                bilingual.push("@lang en".into());
                bilingual.extend(build(true));
                for (label, apply) in [
                    (
                        if en {
                            "Documentation template"
                        } else {
                            "文档模板"
                        },
                        template,
                    ),
                    (
                        if en {
                            "Bilingual documentation template"
                        } else {
                            "双语文档模板"
                        },
                        bilingual.join("\n## "),
                    ),
                ] {
                    let mut o = option(label, "text", String::new(), apply, "Documentation");
                    o["from"] = json!(offset);
                    out.push(o)
                }
            } else {
                for tag in ["lang", "param", "returns", "type", "example", "see"] {
                    let mut o = option(
                        &format!("@{tag}"),
                        "text",
                        String::new(),
                        format!("@{tag} "),
                        "Documentation",
                    );
                    if from > 0 && source.as_bytes()[from - 1] == b'@' {
                        o["from"] = json!(from - 1)
                    }
                    out.push(o)
                }
            }
            return json!(out);
        }
        if tokens(source)
            .iter()
            .any(|t| t.kind == "comment" && t.from <= offset && t.to >= offset)
        {
            return json!([]);
        }
        let css_path =
            uri.ends_with(".lcss") || uri.ends_with(".css") || css_region(source, offset).is_some();
        if let Some((path_from, path_to, quoted)) = stylesheet_range(source, offset, css_path) {
            return self.stylesheet_paths(uri, path_from, path_to, quoted);
        }
        if !css_path
            && let Some((path_from, path_to, quoted)) = import_path_range(source, offset)
        {
            let mut items = vec![];
            for m in laymesh_core::stdlib::bundled_modules() {
                let short = m.path.strip_suffix(".lay").unwrap_or(m.path);
                let info = if en { m.summary_en } else { m.summary_zh };
                items.push(json!({
                    "label": short,
                    "type": "text",
                    "detail": m.path,
                    "info": info,
                    "apply": if quoted { short.to_string() } else { json!(short).to_string() },
                    "from": path_from,
                    "to": path_to,
                }));
            }
            if !source[path_from..].starts_with("@laymesh/") {
                let base: Vec<_> = uri
                    .rsplit_once('/')
                    .map(|(p, _)| p.split('/').collect())
                    .unwrap_or_default();
                for file in self
                    .documents
                    .keys()
                    .filter(|f| *f != uri && f.ends_with(".lay"))
                {
                    let parts: Vec<_> = file.split('/').collect();
                    let common = base.iter().zip(&parts).take_while(|(a, b)| a == b).count();
                    if common == 0 {
                        continue;
                    }
                    let relative = std::iter::repeat_n("..", base.len() - common)
                        .chain(parts[common..].iter().copied())
                        .collect::<Vec<_>>()
                        .join("/");
                    let relative = if relative.starts_with("../") {
                        relative
                    } else {
                        format!("./{relative}")
                    };
                    items.push(json!({
                        "label": relative,
                        "type": "text",
                        "detail": file,
                        "info": file,
                        "apply": if quoted { relative.clone() } else { json!(relative).to_string() },
                        "from": path_from,
                        "to": path_to,
                    }));
                }
            }
            return json!(items);
        }
        if let Some(c) = context(source, offset) {
            if c.name == "animate" && c.parameter == "name" {
                let mut out = self
                    .stylesheet_completions(uri, "keyframe", from, to)
                    .as_array()
                    .unwrap()
                    .clone();
                for name in ["laymesh-draw", "laymesh-reveal", "none"] {
                    out.push(option(name, "value", String::new(), name.into(), "LayMesh"));
                }
                return json!(out);
            }
        }
        if let Some(c) = context(source, offset) {
            let preset_name = c.receiver.is_empty()
                && ["cmap", "palette"].contains(&c.name.as_str())
                && (c.parameter == "name" || c.parameter.is_empty() && c.positional == 0)
                && self
                    .resolve(uri, &c.name, offset, &mut BTreeSet::new())
                    .is_none();
            if preset_name || c.parameter == "cmap" && self.callable(uri, offset, &c).is_some() {
                let quoted = source[..from].trim_end().ends_with(['\'', '"']);
                return json!(
                    laymesh_core::colormap::names(None, true)
                        .unwrap()
                        .into_iter()
                        .map(|name| {
                            option(
                                &name,
                                "value",
                                format!("Matplotlib {}", laymesh_core::colormap::VERSION),
                                if quoted {
                                    name.clone()
                                } else {
                                    json!(name).to_string()
                                },
                                "cmap",
                            )
                        })
                        .collect::<Vec<_>>()
                );
            }
        }
        let css = if uri.ends_with(".lcss") || uri.ends_with(".css") {
            Some(0)
        } else {
            css_region(source, offset)
        };
        if let Some(start) = css {
            let local = &source[start..offset];
            if Regex::new(r"::[\w-]*$").unwrap().is_match(local) {
                return json!(
                    [
                        "area",
                        "axis",
                        "axis-label",
                        "tick-label",
                        "legend",
                        "colorbar",
                        "marker",
                        "grid"
                    ]
                    .iter()
                    .map(|name| option(
                        name,
                        "keyword",
                        String::new(),
                        name.to_string(),
                        "LCSS part"
                    ))
                    .collect::<Vec<_>>()
                );
            }
            if Regex::new(r"var\(\s*--[\w-]*$").unwrap().is_match(local) {
                return self.stylesheet_completions(uri, "variable", from, to);
            }
            if Regex::new(r#"\[\s*class\s*(?:~=|=)\s*[\"'][^\"']*$"#)
                .unwrap()
                .is_match(local)
                || Regex::new(r"\.[\w-]*$").unwrap().is_match(local)
            {
                return self.stylesheet_completions(uri, "class", from, to);
            }
            if local.rfind('{') > local.rfind('}') {
                if let Some(cap) = Regex::new(r"([\w-]+)\s*:\s*([^;{}]*)$")
                    .unwrap()
                    .captures(local)
                {
                    if &cap[1] == "animation-name"
                        || (&cap[1] == "animation" && !cap[2].contains(' '))
                    {
                        let mut names = self
                            .stylesheet_completions(uri, "keyframe", from, to)
                            .as_array()
                            .unwrap()
                            .clone();
                        names.push(option(
                            "none",
                            "keyword",
                            String::new(),
                            "none".into(),
                            "CSS animation",
                        ));
                        return json!(names);
                    }
                    let key = cap[1].replace('-', "_");
                    // Effect literals use the same constructor metadata as .lay.
                    if let Some(call) =
                        Regex::new(r"(shadow|glow|reflection|soft_edge|three_d)\([^)]*$")
                            .unwrap()
                            .captures(&cap[2])
                    {
                        let mut options = vec![];
                        if let Some(entry) = entries().iter().find(|a| a["name"] == &call[1]) {
                            for p in entry["parameters"].as_array().unwrap() {
                                let name = p["name"].as_str().unwrap();
                                options.push(option(
                                    name,
                                    "property",
                                    parameter_doc(p, en, ""),
                                    format!("{name}="),
                                    "LCSS effect",
                                ));
                            }
                        }
                        return json!(options);
                    }
                    let metadata = api();
                    let p = metadata["cssProperties"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["name"] == key.replace('_', "-"));
                    let mut values = p.map(|p| strs(&p["values"])).unwrap_or_default();
                    values.push("var()".into());
                    if key == "effects" {
                        values.extend(
                            ["[shadow()]", "[glow()]", "[reflection()]", "[soft_edge()]"]
                                .map(str::to_string),
                        );
                    }
                    if key == "three_d" {
                        values.push("three_d()".into());
                    }
                    if key.starts_with("box_shadow") || key == "text_shadow" || key == "filter" {
                        values.extend(
                            ["currentColor", "calc()", "2mm", "drop-shadow()"].map(str::to_string),
                        );
                    }
                    if key.contains("fill") || key == "background" {
                        values.extend(
                            [
                                "none",
                                "linear-gradient()",
                                "radial-gradient()",
                                "hatch()",
                                "url()",
                            ]
                            .map(str::to_string),
                        )
                    }
                    return json!(
                        values
                            .iter()
                            .map(|v| option(v, "keyword", String::new(), v.clone(), ""))
                            .collect::<Vec<_>>()
                    );
                }
                let mut options = vec![];
                for p in api()["cssProperties"].as_array().unwrap() {
                    let name = p["name"].as_str().unwrap();
                    options.push(option(
                        name,
                        "property",
                        parameter_doc(p, en, ""),
                        format!("{name}: "),
                        "LCSS",
                    ));
                }
                for (name, zh, en_text) in MOTION_PROPERTIES.iter().filter(|(name, _, _)| {
                    !api()["cssProperties"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|p| p["name"] == *name)
                }) {
                    options.push(option(
                        name,
                        "property",
                        if en { en_text } else { zh }.to_string(),
                        format!("{name}: "),
                        "CSS animation",
                    ));
                }
                return json!(options);
            }
            return json!(
                entries()
                    .iter()
                    .filter(|a| !a["name"].as_str().unwrap().contains('.'))
                    .map(|a| option(
                        a["name"].as_str().unwrap(),
                        "keyword",
                        desc(a, en).into(),
                        a["name"].as_str().unwrap().into(),
                        ""
                    ))
                    .collect::<Vec<_>>()
            );
        }
        if Regex::new(r#"\b(?:class|classes)\s*=\s*["'][^"']*$"#)
            .unwrap()
            .is_match(before)
        {
            return self.stylesheet_completions(uri, "class", from, to);
        }
        if let Some(receiver) = receiver_before(source, from) {
            let typ = self
                .receiver_type(uri, &receiver, offset)
                .unwrap_or_default();
            if let Some(mod_uri) = typ.strip_prefix("module:") {
                let exports: Vec<_> = self
                    .document_index(mod_uri)
                    .symbols
                    .into_iter()
                    .filter(|s| s.exported && s.scope_from == 0)
                    .map(|s| {
                        let is_fn = s.kind == "function";
                        let detail = if is_fn {
                            s.doc
                                .select(en)
                                .returns
                                .and_then(|r| r["type"].as_str().map(str::to_string))
                                .unwrap_or_else(|| "function".into())
                        } else {
                            self.type_of(mod_uri, &s.name, self.source(mod_uri).len())
                                .unwrap_or_else(|| s.typ.clone())
                        };
                        option(
                            &s.name,
                            if is_fn { "function" } else { "variable" },
                            s.doc.markdown(en),
                            if is_fn {
                                format!("{}(", s.name)
                            } else {
                                s.name.clone()
                            },
                            &detail,
                        )
                    })
                    .collect();
                return json!(exports);
            }
            let extra_slots = if typ == "canvas" {
                self.receiver_slots(uri, &receiver, offset)
            } else {
                BTreeMap::new()
            };
            let names: Vec<String> = if receiver == "arrow"
                && self
                    .resolve(uri, "arrow", offset, &mut BTreeSet::new())
                    .is_none()
            {
                entries()
                    .iter()
                    .filter(|e| e["namespaceConstructor"] == true)
                    .filter_map(|e| {
                        e["name"]
                            .as_str()?
                            .strip_prefix("arrow.")
                            .map(str::to_string)
                    })
                    .collect()
            } else if ["plot", "polar_plot", "radar_plot"].contains(&typ.as_str()) {
                entries()
                    .iter()
                    .filter_map(|e| {
                        e["name"]
                            .as_str()
                            .unwrap()
                            .strip_prefix("plot.")
                            .map(str::to_string)
                    })
                    .collect()
            } else if matches!(typ.as_str(), "video" | "audio") {
                vec!["play".into()]
            } else if let Some(members) = type_info(&typ)["members"].as_object() {
                members
                    .keys()
                    .chain(type_info(&typ)["methods"].as_object().unwrap().keys())
                    .chain(extra_slots.keys())
                    .cloned()
                    .collect()
            } else {
                vec![]
            };
            return json!(
                names
                    .iter()
                    .map(|n| {
                        if let Some(slot_typ) = extra_slots.get(n) {
                            return option(
                                n,
                                "property",
                                if en {
                                    format!("Template layout slot `{n}` ({slot_typ})")
                                } else {
                                    format!("模板版心插槽 `{n}` ({slot_typ})")
                                },
                                n.clone(),
                                slot_typ,
                            );
                        }
                        let c = Context {
                            name: n.clone(),
                            receiver: receiver.clone(),
                            ..Context::default()
                        };
                        let e = self.callable(uri, offset, &c);
                        let selected = geometry_member_type(&typ, n);
                        let detail = selected
                            .as_deref()
                            .or_else(|| e.as_ref().and_then(|e| e["returns"].as_str()))
                            .unwrap_or("");
                        let info = e
                            .as_ref()
                            .and_then(|e| e["documentation"].as_str())
                            .map(str::to_string)
                            .or_else(|| {
                                selected
                                    .as_deref()
                                    .map(|member_typ| member_doc(&typ, n, member_typ, en))
                            })
                            .unwrap_or_default();
                        option(
                            n,
                            if e.is_some() { "function" } else { "property" },
                            info,
                            if e.is_some() {
                                format!("{n}(")
                            } else {
                                n.clone()
                            },
                            detail,
                        )
                    })
                    .collect::<Vec<_>>()
            );
        }
        let named = self.named(uri, offset);
        let mut out: Vec<J> = named
            .iter()
            .map(|(name, s)| {
                option(
                    name,
                    if s.kind == "function" {
                        "function"
                    } else {
                        "variable"
                    },
                    s.doc.markdown(en),
                    if s.kind == "function" {
                        format!("{name}(")
                    } else {
                        name.clone()
                    },
                    &self
                        .type_of(uri, name, offset)
                        .unwrap_or_else(|| s.typ.clone()),
                )
            })
            .collect();
        if let Some(c) = context(source, offset) {
            if let Some(e) = self.callable(uri, offset, &c) {
                let positional = e["parameters"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|p| p["kind"] != "named")
                    .nth(c.positional)
                    .and_then(|p| p["name"].as_str())
                    .unwrap_or("");
                let selected = if c.parameter.is_empty() {
                    positional
                } else {
                    &c.parameter
                };
                if let Some(api) = entry(e["name"].as_str().unwrap()) {
                    if let Some(p) = api["parameters"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["name"] == selected)
                    {
                        if p["values"].is_array() {
                            let quoted = tokens(source)
                                .into_iter()
                                .find(|t| t.kind == "string" && t.from < offset && offset <= t.to);
                            let mut choices = vec![];
                            for value in strs(&p["values"]) {
                                if let Some(var) =
                                    predefined_variables().iter().find(|v| v["value"] == value)
                                {
                                    let name = var["name"].as_str().unwrap();
                                    let mut o = option(
                                        if quoted.is_some() { &value } else { name },
                                        "variable",
                                        variable_doc(name, &value),
                                        if quoted.is_some() {
                                            value.clone()
                                        } else {
                                            name.into()
                                        },
                                        "string",
                                    );
                                    if let Some(t) = &quoted {
                                        let quote = t.text.chars().next().unwrap();
                                        o["from"] = json!(t.from + 1);
                                        o["to"] =
                                            json!(if t.text.len() > 1 && t.text.ends_with(quote) {
                                                t.to - 1
                                            } else {
                                                t.to
                                            });
                                    }
                                    if quoted.is_some() || !named.iter().any(|(n, _)| n == name) {
                                        choices.push(o);
                                    }
                                } else {
                                    // Some API enums are literal strings rather than
                                    // predefined LAY variables (e.g. animation starts).
                                    let mut o = option(
                                        &value,
                                        "value",
                                        parameter_doc(p, en, e["name"].as_str().unwrap()),
                                        if quoted.is_some() {
                                            value.clone()
                                        } else {
                                            serde_json::to_string(&value).unwrap()
                                        },
                                        "string",
                                    );
                                    if let Some(t) = &quoted {
                                        let quote = t.text.chars().next().unwrap();
                                        o["from"] = json!(t.from + 1);
                                        o["to"] =
                                            json!(if t.text.len() > 1 && t.text.ends_with(quote) {
                                                t.to - 1
                                            } else {
                                                t.to
                                            });
                                    }
                                    choices.push(o);
                                }
                            }
                            if quoted.is_some() {
                                return json!(choices);
                            }
                            if selected == "anchor"
                                && p["values"]
                                    .as_array()
                                    .unwrap()
                                    .iter()
                                    .any(|v| v == "top_left")
                            {
                                choices.push(option(
                                    "self",
                                    "variable",
                                    parameter_doc(p, en, "add"),
                                    "self.".into(),
                                    "instance selector",
                                ));
                            }
                            choices.append(&mut out);
                            out = choices;
                            if !c.parameter.is_empty() {
                                return json!(out);
                            }
                        } else {
                            let quoted = tokens(source)
                                .into_iter()
                                .find(|t| t.kind == "string" && t.from < offset && offset <= t.to);
                            if quoted.is_none() {
                                let mut choices = vec![];
                                for var in predefined_variables() {
                                    let name = var["name"].as_str().unwrap();
                                    let value = var["value"].as_str().unwrap();
                                    if laymesh_core::engine::Engine::param_accepts_bare_word(p, name)
                                        && !named.iter().any(|(n, _)| n == name)
                                    {
                                        choices.push(option(
                                            name,
                                            "variable",
                                            variable_doc(name, value),
                                            name.into(),
                                            "string",
                                        ));
                                    }
                                }
                                choices.append(&mut out);
                                out = choices;
                            }
                        }
                    }
                }
                if c.parameter.is_empty() {
                    let consumed: Vec<_> = e["parameters"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter(|p| p["kind"] != "named")
                        .take(c.positional)
                        .map(|p| p["name"].as_str().unwrap().to_string())
                        .collect();
                    for p in e["parameters"].as_array().unwrap() {
                        let n = p["name"].as_str().unwrap();
                        if p["kind"] != "positional"
                            && !c.used.contains(&n.to_string())
                            && !consumed.contains(&n.to_string())
                        {
                            out.push(option(
                                n,
                                "property",
                                p["documentation"].as_str().unwrap_or("").into(),
                                format!("{n}="),
                                p["type"].as_str().unwrap_or(""),
                            ))
                        }
                    }
                    return json!(out);
                }
                if let Some(api) = entry(e["name"].as_str().unwrap()) {
                    if let Some(p) = api["parameters"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["name"] == c.parameter)
                    {
                        if p["unit"].as_str().is_some_and(|unit| unit != "none") {
                            out.extend(["mm", "cm", "in", "inch", "pt", "px", "auto"].iter().map(
                                |v| option(v, "keyword", parameter_doc(p, en, ""), (*v).into(), ""),
                            ));
                            return json!(out);
                        }
                    }
                }
            }
        }
        let shadowed: BTreeSet<&str> = named.iter().map(|(n, _)| n.as_str()).collect();
        if !tokens(source)
            .iter()
            .any(|t| t.kind == "string" && t.from < offset && offset <= t.to)
        {
            if !shadowed.contains("ctx") {
                out.push(option(
                    "ctx",
                    "variable",
                    desc(type_info("context"), en).into(),
                    "ctx".into(),
                    "context",
                ));
            }
        } else {
            return json!([]);
        }
        for a in entries() {
            let n = a["name"].as_str().unwrap();
            if !n.contains('.') && !shadowed.contains(n) {
                out.push(option(
                    n,
                    "function",
                    builtin(n, en).unwrap()["documentation"]
                        .as_str()
                        .unwrap()
                        .into(),
                    format!("{n}("),
                    "",
                ))
            }
        }
        json!(out)
    }
    pub fn diagnostics(&self, uri: &str) -> J {
        diagnostics(self, uri)
    }
    pub fn references(&self, uri: &str, offset: usize, include_declaration: bool) -> J {
        let graph = self.binding_graph();
        json!(
            graph
                .at(uri, offset)
                .map(|o| graph
                    .related_references(&o.key, include_declaration)
                    .into_iter()
                    .map(|o| o.json())
                    .collect::<Vec<_>>())
                .unwrap_or_default()
        )
    }
    pub fn highlights(&self, uri: &str, offset: usize) -> J {
        json!(
            self.references(uri, offset, true)
                .as_array()
                .unwrap()
                .iter()
                .filter(|o| o["uri"] == uri)
                .cloned()
                .collect::<Vec<_>>()
        )
    }
    pub fn prepare_rename(&self, uri: &str, offset: usize) -> J {
        let graph = self.binding_graph();
        let Some(o) = graph.at(uri, offset).filter(|o| graph.can_rename(&o.key)) else {
            return J::Null;
        };
        json!({"from":o.from,"to":o.to,"placeholder":&self.source(uri)[o.from..o.to]})
    }
    pub fn rename(&self, uri: &str, offset: usize, new_name: &str) -> Result<J, String> {
        self.binding_graph()
            .rename(uri, offset, new_name)
            .map(|edits| json!(edits))
    }
    pub fn query(&self, method: &str, uri: &str, offset: usize) -> J {
        match method {
            "completions" => self.completions(uri, offset),
            "hover" => self.hover(uri, offset),
            "signature" => self.signature(uri, offset),
            "fileReferences" => file_references::references(self, uri),
            "definition" => self.definition(uri, offset),
            "references" => self.references(uri, offset, true),
            "highlights" => self.highlights(uri, offset),
            "prepareRename" => self.prepare_rename(uri, offset),
            "diagnostics" => self.diagnostics(uri),
            "colors" => self.document_colors(uri),
            "stylesheetContent" => self.stylesheet_content(uri),
            _ => J::Null,
        }
    }
}
pub fn css_region(source: &str, offset: usize) -> Option<usize> {
    stylesheets::inline_ranges(source)
        .into_iter()
        .find(|(from, end)| offset >= *from && offset <= *end)
        .map(|(from, _)| from)
}
pub fn byte_offset(source: &str, utf16: usize) -> usize {
    let mut n = 0;
    for (i, c) in source.char_indices() {
        if n >= utf16 {
            return i;
        }
        n += c.len_utf16()
    }
    source.len()
}
fn boundary(source: &str, byte: usize) -> usize {
    let mut byte = byte.min(source.len());
    while !source.is_char_boundary(byte) {
        byte -= 1;
    }
    byte
}
pub fn utf16_offset(source: &str, byte: usize) -> usize {
    source[..boundary(source, byte)].encode_utf16().count()
}
pub fn position(source: &str, byte: usize) -> J {
    let before = &source[..boundary(source, byte)];
    json!({"line":before.bytes().filter(|&b|b==b'\n').count(),"character":before.rsplit('\n').next().unwrap().encode_utf16().count()})
}
pub fn offset(source: &str, pos: &J) -> usize {
    let line = pos["line"].as_u64().unwrap_or(0) as usize;
    let col = pos["character"].as_u64().unwrap_or(0) as usize;
    let start = source
        .split_inclusive('\n')
        .take(line)
        .map(str::len)
        .sum::<usize>()
        .min(source.len());
    start + byte_offset(source[start..].split('\n').next().unwrap(), col)
}
fn diagnostics(service: &LanguageService, uri: &str) -> J {
    let source = service.source(uri);
    let en = service.en();
    let mut out = if uri.ends_with(".lcss") || uri.ends_with(".css") {
        vec![]
    } else {
        index(uri, source, en).issues
    };
    out.extend(service.stylesheet_issues(uri));
    let emit = |out: &mut Vec<J>,
                from: usize,
                to: usize,
                code: &str,
                message: String,
                replacement: Option<&str>| {
        let from = boundary(source, from);
        let mut to = to.min(source.len());
        while !source.is_char_boundary(to) {
            to += 1;
        }
        let mut d = json!({"from":from,"to":to,"severity":"error","code":code,"message":message});
        if let Some(r) = replacement {
            d["replacement"] = json!(r)
        }
        out.push(d)
    };
    if uri.ends_with(".lcss") || uri.ends_with(".css") {
        for d in laymesh_core::style::stylesheet_diagnostics(
            source,
            uri,
            laymesh_core::Loc {
                line: 1,
                column: 1,
                offset: 0,
            },
        ) {
            out.push(json!({"from":d.loc.offset,"to":(d.loc.offset+1).min(source.len()),"severity":"warning","code":d.code,"message":d.message}));
        }
        return json!(out);
    }
    let (_, parsed_ast) = service.parsed(uri);
    let stmts = match parsed_ast.as_ref() {
        Ok(v) => v.clone(),
        Err(e) => {
            emit(
                &mut out,
                e.loc.offset,
                e.loc.offset + 1,
                &e.code,
                e.message.clone(),
                None,
            );
            return json!(out);
        }
    };
    let builtins: BTreeSet<String> = entries()
        .iter()
        .map(|a| a["name"].as_str().unwrap().into())
        .chain(["null", "self", "ctx"].map(str::to_string))
        .collect();
    fn collect_block_decls(stmts: &[Stmt], names: &mut BTreeSet<String>, functions_only: bool) {
        for stmt in stmts {
            match &stmt.kind {
                StmtKind::Function(n, _, _, _) => {
                    names.insert(n.clone());
                }
                _ if functions_only => {}
                StmtKind::Bind(n, _, _) => {
                    names.insert(n.clone());
                }
                StmtKind::BindPattern(pat, _) => {
                    for n in pat.names() {
                        if n != "_" {
                            names.insert(n);
                        }
                    }
                }
                StmtKind::Import(ns, _) => {
                    for (_, a) in ns {
                        names.insert(a.clone());
                    }
                }
                StmtKind::ImportModule(_, alias) => {
                    names.insert(alias.clone());
                }
                _ => {}
            }
        }
    }
    let mut module_closure_names = builtins.clone();
    collect_block_decls(&stmts, &mut module_closure_names, false);

    fn surface_for_receiver(
        typ: &str,
        method: &str,
        args: &[(Option<String>, Expr)],
    ) -> Option<String> {
        if typ.starts_with("module:") {
            return None;
        }
        if ["plot", "polar_plot", "radar_plot"].contains(&typ) {
            return Some(format!("plot.{method}"));
        }
        if typ == "instance" && ["data", "axis"].contains(&method) {
            return Some(format!("instance.{method}"));
        }
        if ["dict", "table", "cmap", "document", "list"].contains(&typ) {
            return Some(format!(
                "{}.{method}",
                if typ == "table" { "dict" } else { typ }
            ));
        }
        if typ == "canvas" && method == "slots" {
            return Some("canvas.slots".into());
        }
        if ["canvas", "step", "document"].contains(&typ) && method == "play" {
            return Some(format!("{typ}.play"));
        }
        if let Some(geom) = geometry_surface(method) {
            return Some(geom);
        }
        if matches!(typ, "" | "value") {
            if method == "slots" {
                return Some("canvas.slots".into());
            }
            if ["data", "axis"].contains(&method) {
                return Some(format!("instance.{method}"));
            }
            if method == "step" {
                let is_plot_step = args.iter().any(|(k, _)| {
                    matches!(k.as_deref(), Some("x" | "y" | "where" | "label" | "line_color"))
                });
                return Some(if is_plot_step { "plot.step" } else { "step" }.into());
            }
            if method == "set" || method == "play" {
                return None;
            }
            for prefix in ["plot", "dict", "list", "cmap"] {
                let candidate = format!("{prefix}.{method}");
                if entry(&candidate).is_some() {
                    return Some(candidate);
                }
            }
            if matches!(
                method,
                "add"
                    | "fuse"
                    | "move_to"
                    | "line_to"
                    | "quad_to"
                    | "cubic_to"
                    | "arc_to"
                    | "close"
            ) {
                return Some(method.to_string());
            }
            return None;
        }
        if type_info(typ)["methods"].get(method).is_some() {
            if let Some(prefix) = type_info(typ)["methodPrefix"].as_str() {
                return Some(format!("{prefix}.{method}"));
            }
            return Some(method.to_string());
        }
        None
    }

    #[allow(clippy::too_many_arguments)]
    fn check_call_surface(
        service: &LanguageService,
        uri: &str,
        e: &Expr,
        surface: Option<&str>,
        is_shadowed_arrow: bool,
        args: &[(Option<String>, Expr)],
        out: &mut Vec<J>,
        names: &BTreeSet<String>,
        local_only: &BTreeSet<String>,
        source: &str,
        en: bool,
    ) {
        let mut report =
            |from: usize, to: usize, code: &str, message: String, replacement: Option<&str>| {
                let from = boundary(source, from);
                let mut to = to.min(source.len());
                while !source.is_char_boundary(to) {
                    to += 1;
                }
                let mut d =
                    json!({"from":from,"to":to,"severity":"error","code":code,"message":message});
                if let Some(r) = replacement {
                    d["replacement"] = json!(r)
                }
                out.push(d)
            };
        let api_entry = surface
            .filter(|_| !is_shadowed_arrow)
            .and_then(entry);
        if let (Some(surface), Some(api)) = (surface, &api_entry) {
            for (n, v) in args {
                if let Some(n) = n {
                    let before = &source[e.loc.offset..v.loc.offset.min(source.len())];
                    let re = Regex::new(&format!(r"\b{}\s*=", regex::escape(n))).unwrap();
                    let from = re
                        .find_iter(before)
                        .last()
                        .map(|m| e.loc.offset + m.start())
                        .unwrap_or(v.loc.offset);
                    let rename = match n.as_str() {
                        "font" => Some("font_family"),
                        "weight" => Some("font_weight"),
                        "italic" => Some("font_style"),
                        "stroke" => Some("border_color"),
                        "stroke_width" => Some("border_width"),
                        "classes" => Some("class"),
                        "width" | "height" => Some("size"),
                        _ => None,
                    };
                    if let Some(rename) = rename {
                        report(
                            from,
                            from + n.len(),
                            "E_API_MIGRATION",
                            format!("{n} → {rename}"),
                            Some(rename),
                        );
                        continue;
                    }
                    let parameter = api["parameters"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|p| p["name"] == *n);
                    if parameter.is_none() && surface != "canvas.slots" {
                        report(
                            from,
                            from + n.len(),
                            "E_ARG",
                            format!(
                                "{surface}: {} {n}",
                                if en {
                                    "unknown parameter"
                                } else {
                                    "不支持参数"
                                }
                            ),
                            None,
                        );
                        continue;
                    }
                    let Some(p) = parameter else {
                        continue;
                    };
                    fn angle_in_length(v: &Expr) -> bool {
                        match &v.kind {
                            ExprKind::Number(_, unit) => unit == "deg" || unit == "rad",
                            ExprKind::List(values) => values.iter().any(angle_in_length),
                            _ => false,
                        }
                    }
                    if (p["unit"] == "geometry" || p["unit"] == "pt") && angle_in_length(v) {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_UNIT",
                            if en {
                                "Expected a length, received an angle"
                            } else {
                                "需要长度，不能使用角度"
                            }
                            .into(),
                            None,
                        )
                    }
                    fn literal_number(v: &Expr) -> Option<f64> {
                        match &v.kind {
                            ExprKind::Number(value, _) => Some(*value),
                            ExprKind::Unary(op, value) if op == "-" => {
                                literal_number(value).map(|v| -v)
                            }
                            ExprKind::Unary(op, value) if op == "+" => literal_number(value),
                            _ => None,
                        }
                    }
                    if (["blur", "spread", "depth", "text_stroke_width"].contains(&n.as_str())
                        && literal_number(v).is_some_and(|v| v < 0.))
                        || (n == "wavelength" && literal_number(v).is_some_and(|v| v <= 0.))
                    {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_EFFECT",
                            if n == "wavelength" {
                                "wavelength must be positive"
                            } else {
                                "Effect length must be nonnegative"
                            }
                            .into(),
                            None,
                        );
                    }
                    if n == "effects"
                        && matches!(
                            v.kind,
                            ExprKind::Call(..)
                                | ExprKind::Number(..)
                                | ExprKind::String(..)
                                | ExprKind::Bool(_)
                        )
                    {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_EFFECT",
                            "effects requires a list of shadow(...), glow(...), reflection(...) or soft_edge(...)".into(),
                            None,
                        );
                    }
                    if n == "font_family"
                        && (matches!(v.kind, ExprKind::Number(..) | ExprKind::Bool(_))
                            || matches!(&v.kind, ExprKind::List(values) if values.iter().any(|v| matches!(v.kind, ExprKind::Number(..) | ExprKind::Bool(_)))))
                    {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_TYPE",
                            if en {
                                "Expected a font name or ordered string list"
                            } else {
                                "font_family 需要字体名称或有序字符串列表"
                            }
                            .into(),
                            None,
                        )
                    }
                    if matches!(v.kind, ExprKind::Bool(_))
                        && (p["unit"] == "geometry" || p["unit"] == "pt")
                    {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_TYPE",
                            if en {
                                "Expected a physical length"
                            } else {
                                "需要物理长度"
                            }
                            .into(),
                            None,
                        );
                    }
                    if n == "size" && matches!(&v.kind, ExprKind::List(xs) if xs.len() != 2) {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_TYPE",
                            "size requires two dimensions".into(),
                            None,
                        )
                    }
                    if n == "opacity"
                        && matches!(&v.kind, ExprKind::Number(n, u) if !u.is_empty() || *n < 0. || *n > 1.)
                    {
                        report(
                            v.loc.offset,
                            v.loc.offset + 1,
                            "E_VALUE",
                            "opacity: 0–1".into(),
                            None,
                        )
                    }
                    if let ExprKind::Ref(parts) = &v.kind {
                        let user_bound = local_only.contains(&parts[0])
                            || service
                                .resolve(uri, &parts[0], v.loc.offset, &mut BTreeSet::new())
                                .is_some();
                        if parts.len() == 1 && !user_bound {
                            if let Some(value) = predefined_value(&parts[0]) {
                                if p["values"].is_array()
                                    && !strs(&p["values"]).contains(&value.to_string())
                                {
                                    report(
                                        v.loc.offset,
                                        v.loc.offset + parts[0].len(),
                                        "E_VALUE",
                                        format!("{n}: {}", strs(&p["values"]).join(" / ")),
                                        None,
                                    );
                                }
                            }
                        }
                    }
                    if let ExprKind::String(s, _, _) = &v.kind {
                        if matches!(p["type"].as_str(), Some("color" | "paint"))
                            && laymesh_core::color::Color::parse(s).is_err()
                        {
                            report(v.loc.offset,v.loc.offset+1,"E_COLOR",if en {"Invalid color; use HEX, RGB, HSV or OKLCH with valid channels"} else {"无效颜色；使用通道合法的 HEX、RGB、HSV 或 OKLCH"}.into(),None);
                        }
                        if p["values"].is_array()
                            && !strs(&p["values"]).contains(s)
                            && n != "scale"
                            && n != "style"
                        {
                            report(
                                v.loc.offset,
                                v.loc.offset + 1,
                                "E_VALUE",
                                format!("{n}: {}", strs(&p["values"]).join(" / ")),
                                None,
                            )
                        }
                    }
                }
            }
        }
        if surface == Some("line") {
            let keys = args
                .iter()
                .filter_map(|(k, _)| k.as_deref())
                .collect::<Vec<_>>();
            if (keys.contains(&"dx") && !keys.contains(&"dy"))
                || (keys.contains(&"dy") && !keys.contains(&"dx"))
                || (keys.contains(&"angle") && !keys.contains(&"length"))
            {
                report(
                    e.loc.offset,
                    e.loc.offset + 4,
                    "E_ARG",
                    if en {
                        "Geometry must specify both dx/dy, or length with optional angle"
                    } else {
                        "几何定义需要完整的 dx/dy，或 length 及可选 angle"
                    }
                    .into(),
                    None,
                );
            }
            if (keys.contains(&"length") || keys.contains(&"angle"))
                && (keys.contains(&"dx") || keys.contains(&"dy"))
            {
                report(
                    e.loc.offset,
                    e.loc.offset + 4,
                    "E_ARG",
                    if en {
                        "length/angle and dx/dy are mutually exclusive"
                    } else {
                        "length/angle 与 dx/dy 互斥"
                    }
                    .into(),
                    None,
                );
            }
            if !keys.contains(&"angle")
                && args.iter().any(|(k, v)| {
                    k.as_deref() == Some("length")
                        && matches!(&v.kind, ExprKind::Number(n, _) if *n == 0.)
                })
            {
                report(
                    e.loc.offset,
                    e.loc.offset + 4,
                    "E_ANCHOR_DIRECTION",
                    if en {
                        "Zero-length line requires an explicit angle"
                    } else {
                        "零长度线需要显式 angle"
                    }
                    .into(),
                    None,
                );
            }
        }
        let mut pos_idx = 0usize;
        for (arg_name, v) in args {
            let param_schema = api_entry.as_ref().and_then(|api| {
                let target_name = if let Some(name) = arg_name.as_deref() {
                    Some(name)
                } else {
                    let i = pos_idx;
                    pos_idx += 1;
                    api["positional"]
                        .as_array()
                        .and_then(|p| p.get(i))
                        .and_then(J::as_str)
                }?;
                api["parameters"]
                    .as_array()?
                    .iter()
                    .find(|p| p["name"].as_str() == Some(target_name))
            });
            if let Some(p) = param_schema {
                if let ExprKind::Ref(parts) = &v.kind
                    && parts.len() == 1
                    && !names.contains(&parts[0])
                    && laymesh_core::engine::Engine::param_accepts_bare_word(p, &parts[0])
                {
                    continue;
                }
                if (p["name"] == "size"
                    || p["type"].as_str().is_some_and(|t| t.contains("auto")))
                    && let ExprKind::List(items) = &v.kind
                {
                    for item in items {
                        if let ExprKind::Ref(parts) = &item.kind
                            && parts.len() == 1
                            && parts[0] == "auto"
                            && !names.contains("auto")
                        {
                            continue;
                        }
                        walk(service, uri, item, out, names, local_only, source, en);
                    }
                    continue;
                }
            }
            walk(service, uri, v, out, names, local_only, source, en);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn walk(
        service: &LanguageService,
        uri: &str,
        e: &Expr,
        out: &mut Vec<J>,
        names: &BTreeSet<String>,
        local_only: &BTreeSet<String>,
        source: &str,
        en: bool,
    ) {
        let mut report =
            |from: usize, to: usize, code: &str, message: String, replacement: Option<&str>| {
                let from = boundary(source, from);
                let mut to = to.min(source.len());
                while !source.is_char_boundary(to) {
                    to += 1;
                }
                let mut d =
                    json!({"from":from,"to":to,"severity":"error","code":code,"message":message});
                if let Some(r) = replacement {
                    d["replacement"] = json!(r)
                }
                out.push(d)
            };
        let is_user_bound = |name: &str, at: usize| {
            local_only.contains(name)
                || service
                    .resolve(uri, name, at, &mut BTreeSet::new())
                    .is_some()
        };
        match &e.kind {
            ExprKind::Ref(ps) => {
                if !names.contains(&ps[0]) {
                    report(
                        e.loc.offset,
                        e.loc.offset + ps[0].len(),
                        "E_NAME",
                        format!(
                            "{} {}",
                            if en { "Unknown name" } else { "未定义名称" },
                            ps[0]
                        ),
                        None,
                    )
                } else if ps[0] == "ctx" && !is_user_bound("ctx", e.loc.offset) && ps.len() > 1 {
                    let mut typ = "context".to_string();
                    let mut pos = e.loc.offset + ps[0].len();
                    for member in &ps[1..] {
                        if let Some(rel) = source[pos.min(source.len())..].find(member.as_str()) {
                            pos += rel;
                        }
                        if let Some(next) = geometry_member_type(&typ, member) {
                            typ = next;
                            pos += member.len();
                        } else {
                            report(
                                pos,
                                pos + member.len(),
                                "E_NAME",
                                format!(
                                    "{} {}",
                                    if en {
                                        "Unknown context property"
                                    } else {
                                        "未知 ctx 属性"
                                    },
                                    member
                                ),
                                None,
                            );
                            break;
                        }
                    }
                }
            }
            ExprKind::Call(ps, args) => {
                let shadowed_arrow = is_user_bound("arrow", e.loc.offset);
                if ps == &["arrow"]
                    && !shadowed_arrow
                    && args.iter().any(|(k, _)| {
                        k.as_deref()
                            .is_some_and(laymesh_core::migration::legacy_arrow_parameter)
                    })
                {
                    let edit = laymesh_core::migration::arrow_edits(source)
                        .into_iter()
                        .find(|v| v.0 == e.loc.offset);
                    let to = edit.as_ref().map(|v| v.1).unwrap_or(e.loc.offset + 5);
                    report(
                        e.loc.offset,
                        to,
                        "E_API_MIGRATION",
                        if en {
                            "Legacy line-arrow parameters require line(..., end_head=head(...)); arrow now creates a filled shape"
                        } else {
                            "旧线条箭头参数使用 line(..., end_head=head(...))；arrow 现在创建闭合形状"
                        }
                        .into(),
                        edit.as_ref().map(|v| v.2.as_str()),
                    );
                } else if !names.contains(&ps[0]) {
                    report(
                        e.loc.offset,
                        e.loc.offset + ps[0].len(),
                        "E_NAME",
                        format!(
                            "{} {}",
                            if en {
                                "Unknown callable"
                            } else {
                                "未定义调用"
                            },
                            ps[0]
                        ),
                        None,
                    )
                }
                let last = ps.last().unwrap();
                let surface = if ps.len() == 1 {
                    if is_user_bound(&ps[0], e.loc.offset) {
                        None
                    } else {
                        Some(last.clone())
                    }
                } else if ps.len() == 2 && ps[0] == "arrow" && !shadowed_arrow {
                    Some(ps.join("."))
                } else {
                    let mut current = service.type_of(uri, &ps[0], e.loc.offset).or_else(|| {
                        (ps[0] == "ctx" && !is_user_bound("ctx", e.loc.offset))
                            .then(|| "context".to_string())
                    });
                    for member in &ps[1..ps.len() - 1] {
                        current = current.and_then(|t| geometry_member_type(&t, member));
                    }
                    let typ = current.unwrap_or_default();
                    if let Some(mod_uri) = typ.strip_prefix("module:") {
                        if ps.len() == 2
                            && (service.documents.contains_key(mod_uri)
                                || stylesheets::content(mod_uri).is_some())
                            && service.module_export(mod_uri, &ps[1]).is_none()
                        {
                            report(
                                e.loc.offset,
                                e.loc.offset + ps.join(".").len(),
                                "E_NAME",
                                format!(
                                    "{} {}.{}",
                                    if en {
                                        "Unknown module export"
                                    } else {
                                        "模块不存在导出符号"
                                    },
                                    ps[0],
                                    ps[1]
                                ),
                                None,
                            );
                        }
                        None
                    } else {
                        surface_for_receiver(&typ, last, args)
                    }
                };
                fn number(e: &Expr) -> bool {
                    match &e.kind {
                        ExprKind::Number(..) => true,
                        ExprKind::Unary(op, v) if op == "-" || op == "+" => number(v),
                        _ => false,
                    }
                }
                if ps.len() == 1
                    && ["rgb", "hsv", "oklch"].contains(&last.as_str())
                    && !is_user_bound(last, e.loc.offset)
                    && args.len() >= 3
                    && args.iter().all(|(_, v)| number(v))
                    && laymesh_core::color::constant_expression(e).is_none()
                {
                    report(e.loc.offset,e.loc.offset+last.len(),"E_COLOR",if en {"Invalid color channels: RGB 0–255, HSV S/V and OKLCH L 0–1, C ≥ 0, alpha 0–1; angle units only on hue"} else {"颜色通道无效：RGB 0–255，HSV S/V 和 OKLCH L 0–1，C ≥ 0，alpha 0–1；仅色相接受角度单位"}.into(),None);
                }
                check_call_surface(
                    service,
                    uri,
                    e,
                    surface.as_deref(),
                    ps[0] == "arrow" && shadowed_arrow,
                    args,
                    out,
                    names,
                    local_only,
                    source,
                    en,
                );
            }
            ExprKind::Method(receiver, name, args) => {
                walk(service, uri, receiver, out, names, local_only, source, en);
                let recv_typ = expression_type(receiver, &|n| {
                    service.type_of(uri, n, e.loc.offset)
                })
                .unwrap_or_default();
                let surface = surface_for_receiver(&recv_typ, name, args);
                check_call_surface(
                    service,
                    uri,
                    e,
                    surface.as_deref(),
                    false,
                    args,
                    out,
                    names,
                    local_only,
                    source,
                    en,
                );
            }
            ExprKind::Invoke(callee, args) => {
                walk(service, uri, callee, out, names, local_only, source, en);
                for (_, v) in args {
                    walk(service, uri, v, out, names, local_only, source, en);
                }
            }
            ExprKind::Spread(inner) => {
                walk(service, uri, inner, out, names, local_only, source, en)
            }
            ExprKind::Dict(es) => {
                for (key, value) in es {
                    if let Some(key) = key {
                        walk(service, uri, key, out, names, local_only, source, en);
                    }
                    walk(service, uri, value, out, names, local_only, source, en);
                }
            }
            ExprKind::List(vs) => {
                for v in vs {
                    walk(service, uri, v, out, names, local_only, source, en)
                }
            }
            ExprKind::Slice(r, s1, s2, s3) => {
                walk(service, uri, r, out, names, local_only, source, en);
                for s in [s1.as_deref(), s2.as_deref(), s3.as_deref()]
                    .into_iter()
                    .flatten()
                {
                    walk(service, uri, s, out, names, local_only, source, en);
                }
            }
            ExprKind::ListComp(body, clauses) => {
                let mut comp_names = names.clone();
                let mut comp_locals = local_only.clone();
                for cl in clauses {
                    walk(
                        service,
                        uri,
                        &cl.iter,
                        out,
                        &comp_names,
                        &comp_locals,
                        source,
                        en,
                    );
                    for n in cl.pattern.names() {
                        if n != "_" {
                            comp_names.insert(n.clone());
                            comp_locals.insert(n);
                        }
                    }
                    for c in &cl.conds {
                        walk(service, uri, c, out, &comp_names, &comp_locals, source, en);
                    }
                }
                walk(
                    service,
                    uri,
                    body,
                    out,
                    &comp_names,
                    &comp_locals,
                    source,
                    en,
                );
            }
            ExprKind::DictComp(k, v, clauses) => {
                let mut comp_names = names.clone();
                let mut comp_locals = local_only.clone();
                for cl in clauses {
                    walk(
                        service,
                        uri,
                        &cl.iter,
                        out,
                        &comp_names,
                        &comp_locals,
                        source,
                        en,
                    );
                    for n in cl.pattern.names() {
                        if n != "_" {
                            comp_names.insert(n.clone());
                            comp_locals.insert(n);
                        }
                    }
                    for c in &cl.conds {
                        walk(service, uri, c, out, &comp_names, &comp_locals, source, en);
                    }
                }
                walk(service, uri, k, out, &comp_names, &comp_locals, source, en);
                walk(service, uri, v, out, &comp_names, &comp_locals, source, en);
            }
            ExprKind::Member(receiver, _) => {
                walk(service, uri, receiver, out, names, local_only, source, en)
            }
            ExprKind::Index(a, b) | ExprKind::Binary(_, a, b) => {
                walk(service, uri, a, out, names, local_only, source, en);
                walk(service, uri, b, out, names, local_only, source, en)
            }
            ExprKind::Unary(_, v) => walk(service, uri, v, out, names, local_only, source, en),
            _ => {}
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn statements(
        service: &LanguageService,
        uri: &str,
        stmts: &[Stmt],
        out: &mut Vec<J>,
        names: &mut BTreeSet<String>,
        module_closure_names: &BTreeSet<String>,
        local_only: &BTreeSet<String>,
        source: &str,
        en: bool,
    ) {
        collect_block_decls(stmts, names, true);
        for s in stmts {
            match &s.kind {
                StmtKind::Bind(n, e, _) => {
                    walk(service, uri, e, out, names, local_only, source, en);
                    names.insert(n.clone());
                }
                StmtKind::BindPattern(pat, e) => {
                    walk(service, uri, e, out, names, local_only, source, en);
                    for n in pat.names() {
                        if n != "_" {
                            names.insert(n);
                        }
                    }
                }
                StmtKind::Import(ns, _) => {
                    for (_, a) in ns {
                        names.insert(a.clone());
                    }
                }
                StmtKind::ImportModule(_, alias) => {
                    names.insert(alias.clone());
                }
                StmtKind::Expr(e) | StmtKind::Return(e) => {
                    walk(service, uri, e, out, names, local_only, source, en)
                }
                StmtKind::AssignPath {
                    root,
                    indices,
                    value,
                    ..
                } => {
                    if !names.contains(root) && !matches!(root.as_str(), "self" | "ctx" | "null") {
                        out.push(json!({
                            "from": s.loc.offset,
                            "to": s.loc.offset + root.len(),
                            "severity": "error",
                            "code": "E_NAME",
                            "message": format!("{} {root}", if en { "Unknown name" } else { "未知名称" }),
                        }));
                    }
                    for idx in indices {
                        walk(service, uri, idx, out, names, local_only, source, en);
                    }
                    walk(service, uri, value, out, names, local_only, source, en);
                }
                StmtKind::Function(_, ps, b, _) => {
                    for (_, e) in ps {
                        if let Some(e) = e {
                            walk(service, uri, e, out, names, local_only, source, en)
                        }
                    }
                    let mut fn_names = names.clone();
                    fn_names.extend(module_closure_names.iter().cloned());
                    let mut fn_locals = local_only.clone();
                    for (p, _) in ps {
                        fn_names.insert(p.clone());
                        fn_locals.insert(p.clone());
                    }
                    statements(
                        service,
                        uri,
                        b,
                        out,
                        &mut fn_names,
                        module_closure_names,
                        &fn_locals,
                        source,
                        en,
                    );
                }
                StmtKind::If(bs, other) => {
                    for (e, b) in bs {
                        walk(service, uri, e, out, names, local_only, source, en);
                        let mut branch_names = names.clone();
                        statements(
                            service,
                            uri,
                            b,
                            out,
                            &mut branch_names,
                            module_closure_names,
                            local_only,
                            source,
                            en,
                        );
                    }
                    let mut else_names = names.clone();
                    statements(
                        service,
                        uri,
                        other,
                        out,
                        &mut else_names,
                        module_closure_names,
                        local_only,
                        source,
                        en,
                    );
                }
                StmtKind::For(pat, e, b) => {
                    walk(service, uri, e, out, names, local_only, source, en);
                    let mut loop_names = names.clone();
                    let mut loop_locals = local_only.clone();
                    for n in pat.names() {
                        if n != "_" {
                            loop_names.insert(n.clone());
                            loop_locals.insert(n);
                        }
                    }
                    statements(
                        service,
                        uri,
                        b,
                        out,
                        &mut loop_names,
                        module_closure_names,
                        &loop_locals,
                        source,
                        en,
                    );
                }
                StmtKind::While(e, b) => {
                    walk(service, uri, e, out, names, local_only, source, en);
                    let mut loop_names = names.clone();
                    statements(
                        service,
                        uri,
                        b,
                        out,
                        &mut loop_names,
                        module_closure_names,
                        local_only,
                        source,
                        en,
                    );
                }
                StmtKind::Style(css) => {
                    for d in laymesh_core::style::stylesheet_diagnostics(css, "", s.loc) {
                        out.push(json!({"from":d.loc.offset.min(source.len()),"to":(d.loc.offset+1).min(source.len()),"severity":"warning","code":d.code,"message":d.message}));
                    }
                }
                _ => {}
            }
        }
    }
    let mut top_names = builtins;
    statements(
        service,
        uri,
        &stmts,
        &mut out,
        &mut top_names,
        &module_closure_names,
        &BTreeSet::new(),
        source,
        en,
    );
    out.extend(connections::diagnostics(service, uri, &stmts));
    json!(out)
}

const MOTION_PROPERTIES: &[(&str, &str, &str)] = &[
    (
        "animation",
        "CSS 动画简写：名称 时长 缓动 延迟 次数 方向 填充 状态",
        "CSS animation shorthand: name duration easing delay count direction fill state",
    ),
    (
        "animation-name",
        "@keyframes 名称；默认 none",
        "Keyframe names; initial none",
    ),
    (
        "animation-duration",
        "单次动画时长；默认 0s",
        "Iteration duration; initial 0s",
    ),
    (
        "animation-delay",
        "动画延迟，支持负值；默认 0s",
        "Delay, including negatives; initial 0s",
    ),
    (
        "animation-timing-function",
        "ease/linear/cubic-bezier()/steps()；steps() 是阶梯缓动",
        "ease/linear/cubic-bezier()/steps(); steps() is stepped easing",
    ),
    (
        "animation-iteration-count",
        "次数或 infinite；默认 1",
        "Iteration count or infinite; initial 1",
    ),
    (
        "animation-direction",
        "normal/reverse/alternate/alternate-reverse",
        "normal/reverse/alternate/alternate-reverse",
    ),
    (
        "animation-fill-mode",
        "none/forwards/backwards/both；默认 none",
        "none/forwards/backwards/both; initial none",
    ),
    ("animation-play-state", "running/paused", "running/paused"),
    (
        "transform",
        "标准 CSS 2D/3D 变换；px 使用画布 layout_dpi（默认 96），与静态样式一致",
        "CSS 2D/3D transforms; px uses canvas layout_dpi (default 96), shared with static styles",
    ),
    (
        "transform-origin",
        "变换原点；百分比基于布局框",
        "Transform origin; percentages use the layout box",
    ),
    (
        "visibility",
        "visible/hidden/collapse",
        "visible/hidden/collapse",
    ),
    ("backface-visibility", "visible/hidden", "visible/hidden"),
    (
        "-laymesh-draw",
        "非标准扩展：开放描线进度 0–1",
        "Nonstandard extension: open stroke progress 0–1",
    ),
    (
        "-laymesh-reveal",
        "非标准扩展：区域揭示进度 0–1",
        "Nonstandard extension: area reveal progress 0–1",
    ),
];
