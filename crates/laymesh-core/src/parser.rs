//! Restricted LayMesh syntax. No host language execution or dynamic imports.
use crate::{Diagnostic, Loc, Result};
use serde::{Deserialize, Serialize};

/// Dedent note blocks without flattening paragraphs or intentional indentation.
pub fn normalize_note(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<_> = text.lines().collect();
    let first = lines
        .iter()
        .position(|l| !l.trim().is_empty())
        .unwrap_or(lines.len());
    let last = lines
        .iter()
        .rposition(|l| !l.trim().is_empty())
        .map_or(first, |i| i + 1);
    let lines = &lines[first..last];
    let indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.chars().take_while(|c| matches!(c, ' ' | '\t')).count())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| {
            l.chars()
                .skip(indent)
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Expr {
    #[serde(skip)]
    pub identity: u64,
    #[serde(skip)]
    pub site: u64,
    pub kind: ExprKind,
    pub loc: Loc,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CompClause {
    pub pattern: Pattern,
    pub iter: Expr,
    pub conds: Vec<Expr>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ExprKind {
    Number(f64, String),
    String(String, bool, bool),
    Bool(bool),
    Ref(Vec<String>),
    List(Vec<Expr>),
    Spread(Box<Expr>),
    Dict(Vec<(Option<Expr>, Expr)>),
    ListComp(Box<Expr>, Vec<CompClause>),
    DictComp(Box<Expr>, Box<Expr>, Vec<CompClause>),
    Call(Vec<String>, Vec<(Option<String>, Expr)>),
    Index(Box<Expr>, Box<Expr>),
    Slice(
        Box<Expr>,
        Option<Box<Expr>>,
        Option<Box<Expr>>,
        Option<Box<Expr>>,
    ),
    Member(Box<Expr>, String),
    Method(Box<Expr>, String, Vec<(Option<String>, Expr)>),
    Invoke(Box<Expr>, Vec<(Option<String>, Expr)>),
    Unary(String, Box<Expr>),
    Binary(String, Box<Expr>, Box<Expr>),
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stmt {
    #[serde(skip)]
    pub identity: u64,
    #[serde(skip)]
    pub revision: u64,
    pub kind: StmtKind,
    pub loc: Loc,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum StmtKind {
    Bind(String, Expr, bool),
    BindPattern(Pattern, Expr),
    AssignPath {
        root: String,
        indices: Vec<Expr>,
        op: Option<String>,
        value: Expr,
    },
    Expr(Expr),
    /// A standalone, non-interpolated triple-quoted speaker note.
    Note(String),
    Style(String),
    Import(Vec<(String, String)>, String),
    ImportModule(String, String),
    Function(String, Vec<(String, Option<Expr>)>, Vec<Stmt>, bool),
    If(Vec<(Expr, Vec<Stmt>)>, Vec<Stmt>),
    For(Pattern, Expr, Vec<Stmt>),
    While(Expr, Vec<Stmt>),
    Return(Expr),
    Break,
    Continue,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Pattern {
    Name(String),
    Tuple(Vec<Pattern>),
}
impl Pattern {
    pub fn names(&self) -> Vec<String> {
        match self {
            Self::Name(n) => vec![n.clone()],
            Self::Tuple(ps) => ps.iter().flat_map(Self::names).collect(),
        }
    }
}
#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub loc: Loc,
    pub end: usize,
    pub string: bool,
}
// Token locations are requested in source order. Advancing a cursor avoids
// rescanning the entire prefix for every token (quadratic on large data arrays).
// Columns remain UTF-16 code units, matching editor diagnostics.
struct Locations(Loc);
impl Locations {
    fn new() -> Self {
        Self(Loc {
            line: 1,
            column: 1,
            offset: 0,
        })
    }
    fn at(&mut self, s: &str, p: usize) -> Loc {
        debug_assert!(p >= self.0.offset);
        for ch in s[self.0.offset..p].chars() {
            if ch == '\n' {
                self.0.line += 1;
                self.0.column = 1;
            } else {
                self.0.column += ch.len_utf16();
            }
        }
        self.0.offset = p;
        self.0
    }
}
pub fn string_end(s: &str, start: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut q = start;
    while q < b.len() && q - start < 2 && matches!(b[q], b'r' | b'f' | b'R' | b'F') {
        q += 1;
    }
    if q >= b.len() || !matches!(b[q], b'\'' | b'"') {
        return None;
    }
    let delim = if s[q..].starts_with(&String::from_utf8(vec![b[q]; 3]).ok()?) {
        3
    } else {
        1
    };
    let quote = &s[q..q + delim];
    let formatted = s[start..q].to_lowercase().contains('f');
    let mut i = q + delim;
    let mut depth = 0;
    while i < b.len() {
        if b[i] == b'\\' {
            i = (i + 2).min(b.len());
            continue;
        }
        if formatted && depth > 0 {
            if let Some(end) = string_end(s, i) {
                i = end;
                continue;
            }
            if b[i] == b'{' {
                depth += 1;
            }
            if b[i] == b'}' {
                depth -= 1;
            }
            i += 1;
            continue;
        }
        if formatted && b[i] == b'{' {
            if b.get(i + 1) == Some(&b'{') {
                i += 2;
                continue;
            }
            depth = 1;
            i += 1;
            continue;
        }
        if s.is_char_boundary(i) && s[i..].starts_with(quote) {
            return Some(i + delim);
        }
        if delim == 1 && b[i] == b'\n' {
            return None;
        }
        i += 1;
    }
    None
}
pub fn tokenize(s: &str, file: &str) -> Result<Vec<Token>> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut ts = vec![];
    let mut locations = Locations::new();
    while i < b.len() {
        let start = i;
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b[i] == b'#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if let Some(end) = string_end(s, i) {
            i = end;
            ts.push(Token {
                text: s[start..i].into(),
                loc: locations.at(s, start),
                end: i,
                string: true,
            });
            continue;
        }
        if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            if &s[start..i] == "style" {
                let mut k = i;
                while k < b.len() && b[k].is_ascii_whitespace() {
                    k += 1;
                }
                if b.get(k) == Some(&b'{') {
                    let from = k + 1;
                    let mut depth = 1;
                    k += 1;
                    while k < b.len() && depth > 0 {
                        if let Some(end) = string_end(s, k) {
                            k = end;
                            continue;
                        }
                        if b.get(k..k + 2) == Some(b"/*") {
                            k = s[k + 2..].find("*/").map(|n| k + n + 4).unwrap_or(b.len());
                            continue;
                        }
                        if b[k] == b'{' {
                            depth += 1;
                        }
                        if b[k] == b'}' {
                            depth -= 1;
                        }
                        k += 1;
                    }
                    if depth != 0 {
                        return Err(Diagnostic::new(
                            "E_SYNTAX",
                            "Unclosed style block",
                            file,
                            locations.at(s, start),
                        ));
                    }
                    ts.push(Token {
                        text: format!("@style{}", &s[from..k - 1]),
                        loc: locations.at(s, from),
                        end: k,
                        string: false,
                    });
                    i = k;
                    continue;
                }
            }
        } else if b[i].is_ascii_digit()
            || (b[i] == b'.' && b.get(i + 1).is_some_and(u8::is_ascii_digit))
        {
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'.') {
                i += 1;
            }
            if i < b.len() && matches!(b[i], b'e' | b'E') {
                i += 1;
                if i < b.len() && matches!(b[i], b'+' | b'-') {
                    i += 1;
                }
                while i < b.len() && b[i].is_ascii_digit() {
                    i += 1;
                }
            }
            if b.get(i) == Some(&b'%') {
                i += 1;
            }
        } else if s[i..].starts_with("...") {
            i += 3;
        } else if b"=<>!+-*/".contains(&b[i]) && b.get(i + 1) == Some(&b'=') {
            i += 2;
        } else if b"=<>+-*/.,:(){}[]".contains(&b[i]) {
            i += 1;
        } else {
            return Err(Diagnostic::new(
                "E_SYNTAX",
                format!("Unexpected character {}", s[i..].chars().next().unwrap()),
                file,
                locations.at(s, i),
            ));
        }
        ts.push(Token {
            text: s[start..i].into(),
            loc: locations.at(s, start),
            end: i,
            string: false,
        });
    }
    ts.push(Token {
        text: String::new(),
        loc: locations.at(s, s.len()),
        end: s.len(),
        string: false,
    });
    Ok(ts)
}
pub fn decode(s: &str, file: &str, at: Loc) -> Result<(String, bool, bool)> {
    let prefix = s.find(['\'', '"']).unwrap();
    let raw = s[..prefix].to_lowercase().contains('r');
    let formatted = s[..prefix].to_lowercase().contains('f');
    let quote = s.as_bytes()[prefix];
    let width = if s[prefix..].starts_with(&String::from_utf8(vec![quote; 3]).unwrap()) {
        3
    } else {
        1
    };
    let body = &s[prefix + width..s.len() - width];
    if raw {
        return Ok((body.into(), true, formatted));
    }
    let mut result = String::new();
    let mut chars = body.chars().peekable();
    let mut math = false;
    while let Some(c) = chars.next() {
        if c == '$' {
            if chars.peek() == Some(&'$') {
                result.push('$');
                chars.next();
            }
            math = !math;
            result.push('$');
        } else if c == '\\' {
            let n = chars.next().unwrap_or('\0');
            if math {
                result.push(c);
                result.push(n);
                continue;
            }
            match n {
                'n' => result.push('\n'),
                'r' => result.push('\r'),
                't' => result.push('\t'),
                '\\' | '\'' | '"' => result.push(n),
                '$' => result.push_str("\\$"),
                '\n' => {}
                'u' => {
                    let h: String = chars.by_ref().take(4).collect();
                    result.push(
                        u32::from_str_radix(&h, 16)
                            .ok()
                            .and_then(char::from_u32)
                            .ok_or_else(|| {
                                Diagnostic::new("E_SYNTAX", "Invalid Unicode escape", file, at)
                            })?,
                    );
                }
                _ => {
                    return Err(Diagnostic::new(
                        "E_SYNTAX",
                        format!("Invalid escape \\{n}; use a raw string"),
                        file,
                        at,
                    ));
                }
            }
        } else {
            result.push(c);
        }
    }
    Ok((result, false, formatted))
}
struct Parser<'a> {
    ts: Vec<Token>,
    i: usize,
    file: &'a str,
    depth: usize,
}
impl<'a> Parser<'a> {
    fn peek(&self) -> &str {
        &self.ts[self.i].text
    }
    fn take(&mut self) -> Token {
        let t = self.ts[self.i].clone();
        if !t.text.is_empty() {
            self.i += 1;
        }
        t
    }
    fn eat(&mut self, s: &str) -> bool {
        if self.peek() == s {
            self.take();
            true
        } else {
            false
        }
    }
    fn err(&self, m: impl Into<String>) -> Diagnostic {
        Diagnostic::new("E_SYNTAX", m, self.file, self.ts[self.i].loc)
    }
    fn need(&mut self, s: &str) -> Result<()> {
        if self.eat(s) {
            Ok(())
        } else {
            Err(self.err(format!("Expected {s}, found {}", self.peek())))
        }
    }
    fn ident(&mut self) -> Result<String> {
        if self
            .peek()
            .as_bytes()
            .first()
            .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
        {
            Ok(self.take().text)
        } else {
            Err(self.err("Expected identifier"))
        }
    }
    fn block(&mut self) -> Result<Vec<Stmt>> {
        self.need("{")?;
        let r = self.stmts(true)?;
        self.need("}")?;
        Ok(r)
    }
    fn pattern(&mut self, depth: usize) -> Result<Pattern> {
        if depth > 256 {
            return Err(self.err("Pattern nesting exceeds 256"));
        }
        if self.eat("(") {
            let mut ps = vec![self.pattern(depth + 1)?];
            while self.eat(",") && self.peek() != ")" {
                ps.push(self.pattern(depth + 1)?);
            }
            self.need(")")?;
            Ok(Pattern::Tuple(ps))
        } else {
            Ok(Pattern::Name(self.ident()?))
        }
    }
    fn stmts(&mut self, block: bool) -> Result<Vec<Stmt>> {
        let mut r = vec![];
        while !self.peek().is_empty() && !(block && self.peek() == "}") {
            r.push(self.stmt()?);
        }
        Ok(r)
    }
    fn call_args(&mut self) -> Result<Vec<(Option<String>, Expr)>> {
        let mut args = vec![];
        while self.peek() != ")" {
            let name = if self.ts.get(self.i + 1).is_some_and(|t| t.text == "=") {
                let n = self.ident()?;
                self.take();
                Some(n)
            } else {
                None
            };
            args.push((name, self.expr(0)?));
            if !self.eat(",") {
                break;
            }
        }
        self.need(")")?;
        Ok(args)
    }
    fn comp_clauses(&mut self) -> Result<Vec<CompClause>> {
        let mut clauses = vec![];
        while self.eat("for") {
            let mut pat = self.pattern(0)?;
            if self.eat(",") {
                let mut ps = vec![pat, self.pattern(0)?];
                while self.eat(",") {
                    ps.push(self.pattern(0)?);
                }
                pat = Pattern::Tuple(ps);
            }
            let mut names = std::collections::BTreeSet::new();
            if pat
                .names()
                .iter()
                .filter(|n| n.as_str() != "_")
                .any(|n| !names.insert(n.clone()))
            {
                return Err(self.err("Duplicate loop binding"));
            }
            self.need("in")?;
            let iter = self.expr(0)?;
            let mut conds = vec![];
            while self.eat("if") {
                conds.push(self.expr(0)?);
            }
            clauses.push(CompClause {
                pattern: pat,
                iter,
                conds,
            });
        }
        Ok(clauses)
    }
    fn try_tuple_pattern(&mut self) -> Result<Option<Pattern>> {
        let saved = self.i;
        let first = match self.pattern(0) {
            Ok(p) => p,
            Err(_) => {
                self.i = saved;
                return Ok(None);
            }
        };
        let mut pat = first;
        if self.eat(",") {
            let mut ps = vec![pat];
            if self.peek() != "=" {
                loop {
                    match self.pattern(0) {
                        Ok(next) => ps.push(next),
                        Err(_) => {
                            self.i = saved;
                            return Ok(None);
                        }
                    }
                    if !self.eat(",") || self.peek() == "=" {
                        break;
                    }
                }
            }
            pat = Pattern::Tuple(ps);
        }
        if !self.eat("=") {
            self.i = saved;
            return Ok(None);
        }
        let mut names = std::collections::BTreeSet::new();
        if pat
            .names()
            .iter()
            .filter(|n| n.as_str() != "_")
            .any(|n| !names.insert(n.clone()))
        {
            return Err(self.err("解构赋值存在重复变量名"));
        }
        Ok(Some(pat))
    }
    fn stmt(&mut self) -> Result<Stmt> {
        let at = self.ts[self.i].loc;
        let exported = self.eat("export");
        let kind = match self.peek() {
            "import" => {
                if exported {
                    return Err(self.err("export 不能用于 import"));
                }
                self.take();
                if self.peek() == "{" {
                    return Err(self.err(
                        "import { ... } from 已废弃，请改用 from \"...\" import ... 或 import \"...\" as ...",
                    ));
                }
                let t = self.take();
                if !t.string {
                    return Err(self.err("import 需要模块路径字符串，如 import \"@laymesh/ppt/academic\" as academic"));
                }
                let path = decode(&t.text, self.file, t.loc)?.0;
                let alias = if self.eat("as") {
                    self.ident()?
                } else {
                    default_module_alias(&path).ok_or_else(|| {
                        self.err("该模块路径需要显式指定 as 别名，如 import \"...\" as theme")
                    })?
                };
                StmtKind::ImportModule(path, alias)
            }
            "from" if self.ts.get(self.i + 1).is_some_and(|t| t.string) => {
                if exported {
                    return Err(self.err("export 不能用于 from ... import"));
                }
                self.take();
                let t = self.take();
                let path = decode(&t.text, self.file, t.loc)?.0;
                self.need("import")?;
                let paren = self.eat("(");
                let mut names = vec![];
                loop {
                    if paren && self.peek() == ")" && !names.is_empty() {
                        break;
                    }
                    let n = self.ident()?;
                    let a = if self.eat("as") {
                        self.ident()?
                    } else {
                        n.clone()
                    };
                    names.push((n, a));
                    if !self.eat(",") {
                        break;
                    }
                }
                if paren {
                    self.need(")")?;
                }
                StmtKind::Import(names, path)
            }
            "function" => {
                self.take();
                let n = self.ident()?;
                self.need("(")?;
                let mut ps = vec![];
                while self.peek() != ")" {
                    let p = self.ident()?;
                    let d = if self.eat("=") {
                        Some(self.expr(0)?)
                    } else {
                        None
                    };
                    ps.push((p, d));
                    if !self.eat(",") {
                        break;
                    }
                }
                self.need(")")?;
                StmtKind::Function(n, ps, self.block()?, exported)
            }
            "if" => {
                self.take();
                let c = self.expr(0)?;
                let mut bs = vec![(c, self.block()?)];
                let mut other = vec![];
                while self.eat("else") {
                    if self.eat("if") {
                        let c = self.expr(0)?;
                        bs.push((c, self.block()?));
                    } else {
                        other = self.block()?;
                        break;
                    }
                }
                StmtKind::If(bs, other)
            }
            "for" => {
                self.take();
                let mut n = self.pattern(0)?;
                if self.eat(",") {
                    let mut ps = vec![n, self.pattern(0)?];
                    while self.eat(",") {
                        ps.push(self.pattern(0)?);
                    }
                    n = Pattern::Tuple(ps);
                }
                let mut names = std::collections::BTreeSet::new();
                if n.names()
                    .iter()
                    .filter(|n| n.as_str() != "_")
                    .any(|n| !names.insert(n.clone()))
                {
                    return Err(self.err("Duplicate loop binding"));
                }
                self.need("in")?;
                let e = self.expr(0)?;
                StmtKind::For(n, e, self.block()?)
            }
            "while" => {
                self.take();
                let e = self.expr(0)?;
                StmtKind::While(e, self.block()?)
            }
            "return" => {
                self.take();
                StmtKind::Return(self.expr(0)?)
            }
            "break" => {
                self.take();
                StmtKind::Break
            }
            "continue" => {
                self.take();
                StmtKind::Continue
            }
            _ if self.peek().starts_with("@style") => StmtKind::Style(self.take().text[6..].into()),
            _ if self.ts.get(self.i + 1).is_some_and(|t| t.text == "=") => {
                let n = self.ident()?;
                self.take();
                StmtKind::Bind(n, self.expr(0)?, exported)
            }
            _ if self
                .ts
                .get(self.i + 1)
                .is_some_and(|t| matches!(t.text.as_str(), "+=" | "-=" | "*=" | "/="))
                && self
                    .peek()
                    .as_bytes()
                    .first()
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_') =>
            {
                if exported {
                    return Err(self.err("export 只支持单个具名变量或函数"));
                }
                let root = self.ident()?;
                let op_tok = self.take().text;
                StmtKind::AssignPath {
                    root,
                    indices: vec![],
                    op: Some(op_tok[..1].to_string()),
                    value: self.expr(0)?,
                }
            }
            _ => {
                if matches!(self.peek(), "(")
                    || self
                        .peek()
                        .as_bytes()
                        .first()
                        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                {
                    if let Some(pat) = self.try_tuple_pattern()? {
                        if exported {
                            return Err(self.err("export 只支持单个具名变量或函数"));
                        }
                        let rhs = self.expr(0)?;
                        return Ok(Stmt {
                            identity: 0,
                            revision: 0,
                            kind: match pat {
                                Pattern::Name(n) => StmtKind::Bind(n, rhs, false),
                                tuple => StmtKind::BindPattern(tuple, rhs),
                            },
                            loc: at,
                        });
                    }
                }
                let token = self.ts[self.i].clone();
                let e = self.expr(0)?;
                if matches!(self.peek(), "=" | "+=" | "-=" | "*=" | "/=") {
                    if exported {
                        return Err(self.err("export 只支持单个具名变量或函数"));
                    }
                    let assign_tok = self.take().text;
                    let op = (assign_tok != "=").then(|| assign_tok[..1].to_string());
                    let Some((root, indices)) = extract_index_target(&e) else {
                        return Err(self.err(
                            "无效赋值目标；下标重绑定仅支持局部变量，如 d[\"k\"] = v 或 xs[0] = v",
                        ));
                    };
                    StmtKind::AssignPath {
                        root,
                        indices,
                        op,
                        value: self.expr(0)?,
                    }
                } else if (token.text.starts_with("\"\"\"") || token.text.starts_with("'''"))
                    && matches!(&e.kind, ExprKind::String(_, _, false))
                {
                    let ExprKind::String(text, _, _) = e.kind else {
                        unreachable!()
                    };
                    StmtKind::Note(text)
                } else {
                    StmtKind::Expr(e)
                }
            }
        };
        Ok(Stmt {
            identity: 0,
            revision: 0,
            kind,
            loc: at,
        })
    }
    fn expr(&mut self, min: u8) -> Result<Expr> {
        self.depth += 1;
        if self.depth > 256 {
            return Err(self.err("Expression nesting exceeds 256"));
        }
        let t = self.take();
        let mut at = t.loc;
        let kind = if t.string {
            let (s, r, f) = decode(&t.text, self.file, at)?;
            ExprKind::String(s, r, f)
        } else {
            match t.text.as_str() {
                "-" | "not" => ExprKind::Unary(t.text, Box::new(self.expr(6)?)),
                "true" => ExprKind::Bool(true),
                "false" => ExprKind::Bool(false),
                "{" => {
                    if self.eat("}") {
                        ExprKind::Dict(vec![])
                    } else if self.eat("...") {
                        let mut es = vec![(None, self.expr(0)?)];
                        if self.eat(",") {
                            while self.peek() != "}" {
                                if self.eat("...") {
                                    es.push((None, self.expr(0)?));
                                } else {
                                    let key = self.expr(0)?;
                                    self.need(":")?;
                                    es.push((Some(key), self.expr(0)?));
                                }
                                if !self.eat(",") {
                                    break;
                                }
                            }
                        }
                        self.need("}")?;
                        ExprKind::Dict(es)
                    } else {
                        let first_key = self.expr(0)?;
                        self.need(":")?;
                        let first_val = self.expr(0)?;
                        if self.peek() == "for" {
                            let clauses = self.comp_clauses()?;
                            self.need("}")?;
                            ExprKind::DictComp(Box::new(first_key), Box::new(first_val), clauses)
                        } else {
                            let mut es = vec![(Some(first_key), first_val)];
                            if self.eat(",") {
                                while self.peek() != "}" {
                                    if self.eat("...") {
                                        es.push((None, self.expr(0)?));
                                    } else {
                                        let key = self.expr(0)?;
                                        self.need(":")?;
                                        es.push((Some(key), self.expr(0)?));
                                    }
                                    if !self.eat(",") {
                                        break;
                                    }
                                }
                            }
                            self.need("}")?;
                            ExprKind::Dict(es)
                        }
                    }
                }
                "[" => {
                    if self.eat("]") {
                        ExprKind::List(vec![])
                    } else if self.peek() == "..." {
                        let sp_loc = self.take().loc;
                        let mut es = vec![Expr {
                            identity: 0,
                            site: 0,
                            kind: ExprKind::Spread(Box::new(self.expr(0)?)),
                            loc: sp_loc,
                        }];
                        if self.eat(",") {
                            while self.peek() != "]" {
                                if self.peek() == "..." {
                                    let loc = self.take().loc;
                                    es.push(Expr {
                                        identity: 0,
                                        site: 0,
                                        kind: ExprKind::Spread(Box::new(self.expr(0)?)),
                                        loc,
                                    });
                                } else {
                                    es.push(self.expr(0)?);
                                }
                                if !self.eat(",") {
                                    break;
                                }
                            }
                        }
                        self.need("]")?;
                        ExprKind::List(es)
                    } else {
                        let first = self.expr(0)?;
                        if self.peek() == "for" {
                            let clauses = self.comp_clauses()?;
                            self.need("]")?;
                            ExprKind::ListComp(Box::new(first), clauses)
                        } else {
                            let mut es = vec![first];
                            if self.eat(",") {
                                while self.peek() != "]" {
                                    if self.peek() == "..." {
                                        let loc = self.take().loc;
                                        es.push(Expr {
                                            identity: 0,
                                            site: 0,
                                            kind: ExprKind::Spread(Box::new(self.expr(0)?)),
                                            loc,
                                        });
                                    } else {
                                        es.push(self.expr(0)?);
                                    }
                                    if !self.eat(",") {
                                        break;
                                    }
                                }
                            }
                            self.need("]")?;
                            ExprKind::List(es)
                        }
                    }
                }
                "(" => {
                    let mut es = vec![];
                    let mut tuple = false;
                    while self.peek() != ")" {
                        es.push(self.expr(0)?);
                        if !self.eat(",") {
                            break;
                        }
                        tuple = true;
                    }
                    self.need(")")?;
                    if !tuple && es.len() == 1 {
                        let e = es.remove(0);
                        at = e.loc;
                        e.kind
                    } else {
                        ExprKind::List(es)
                    }
                }
                _ if t.text.ends_with('%') => {
                    let value =
                        t.text.trim_end_matches('%').parse::<f64>().map_err(|_| {
                            Diagnostic::new("E_SYNTAX", "无效百分比", self.file, at)
                        })?;
                    ExprKind::Number(value / 100., String::new())
                }
                _ if t.text.parse::<f64>().is_ok() => {
                    let mut unit = String::new();
                    if self.ts[self.i].loc.line == at.line
                        && self.peek().chars().all(|c| c.is_ascii_alphabetic())
                        && !self.peek().is_empty()
                        && !matches!(
                            self.peek(),
                            "and"
                                | "or"
                                | "not"
                                | "for"
                                | "if"
                                | "else"
                                | "return"
                                | "break"
                                | "continue"
                                | "as"
                                | "from"
                                | "import"
                                | "export"
                                | "function"
                        )
                        && (self.peek() != "in"
                            || self.ts[self.i].loc.offset == t.end
                            || self.ts.get(self.i + 1).is_none_or(|next| {
                                next.text.is_empty()
                                    || next.loc.line > at.line
                                    || [
                                        ",", ")", "]", "}", "+", "-", "*", "/", "==", "!=", "<",
                                        ">", "<=", ">=", "for", "if",
                                    ]
                                    .contains(&next.text.as_str())
                            }))
                        && !self.ts.get(self.i + 1).is_some_and(|t| t.text == "=")
                    {
                        unit = self.take().text;
                    }
                    ExprKind::Number(t.text.parse().unwrap(), unit)
                }
                _ if t
                    .text
                    .as_bytes()
                    .first()
                    .is_some_and(|b| b.is_ascii_alphabetic() || *b == b'_') =>
                {
                    let mut parts = vec![t.text];
                    while self.eat(".") {
                        parts.push(self.ident()?);
                    }
                    if self.eat("(") {
                        ExprKind::Call(parts, self.call_args()?)
                    } else {
                        ExprKind::Ref(parts)
                    }
                }
                _ => {
                    return Err(Diagnostic::new(
                        "E_SYNTAX",
                        format!("Expected expression, found {}", t.text),
                        self.file,
                        at,
                    ));
                }
            }
        };
        let mut left = Expr {
            identity: 0,
            site: 0,
            kind,
            loc: at,
        };
        loop {
            if self.eat("[") {
                if self.eat(":") {
                    let stop = if !matches!(self.peek(), ":" | "]") {
                        Some(Box::new(self.expr(0)?))
                    } else {
                        None
                    };
                    let step = if self.eat(":") {
                        if self.peek() != "]" {
                            Some(Box::new(self.expr(0)?))
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    self.need("]")?;
                    left = Expr {
                        identity: 0,
                        site: 0,
                        kind: ExprKind::Slice(Box::new(left), None, stop, step),
                        loc: at,
                    };
                } else {
                    let first = self.expr(0)?;
                    if self.eat(":") {
                        let stop = if !matches!(self.peek(), ":" | "]") {
                            Some(Box::new(self.expr(0)?))
                        } else {
                            None
                        };
                        let step = if self.eat(":") {
                            if self.peek() != "]" {
                                Some(Box::new(self.expr(0)?))
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        self.need("]")?;
                        left = Expr {
                            identity: 0,
                            site: 0,
                            kind: ExprKind::Slice(
                                Box::new(left),
                                Some(Box::new(first)),
                                stop,
                                step,
                            ),
                            loc: at,
                        };
                    } else {
                        self.need("]")?;
                        left = Expr {
                            identity: 0,
                            site: 0,
                            kind: ExprKind::Index(Box::new(left), Box::new(first)),
                            loc: at,
                        };
                    }
                }
            } else if self.eat(".") {
                let name = self.ident()?;
                if self.eat("(") {
                    left = Expr {
                        identity: 0,
                        site: 0,
                        kind: ExprKind::Method(Box::new(left), name, self.call_args()?),
                        loc: at,
                    };
                } else {
                    left = Expr {
                        identity: 0,
                        site: 0,
                        kind: ExprKind::Member(Box::new(left), name),
                        loc: at,
                    };
                }
            } else if self.eat("(") {
                left = Expr {
                    identity: 0,
                    site: 0,
                    kind: ExprKind::Invoke(Box::new(left), self.call_args()?),
                    loc: at,
                };
            } else {
                break;
            }
        }
        loop {
            let p = match self.peek() {
                "or" => 1,
                "and" => 2,
                "==" | "!=" | "<" | ">" | "<=" | ">=" | "in" => 3,
                "not" if self.ts.get(self.i + 1).is_some_and(|t| t.text == "in") => 3,
                "+" | "-" => 4,
                "*" | "/" => 5,
                _ => 0,
            };
            if p == 0 || p < min {
                break;
            }
            let mut op = self.take();
            if op.text == "not" {
                self.need("in")?;
                op.text = "not in".into();
            }
            let right = self.expr(p + 1)?;
            left = Expr {
                identity: 0,
                site: 0,
                kind: ExprKind::Binary(op.text, Box::new(left), Box::new(right)),
                loc: op.loc,
            };
        }
        self.depth -= 1;
        Ok(left)
    }
}
fn extract_index_target(mut cur: &Expr) -> Option<(String, Vec<Expr>)> {
    let mut indices = Vec::new();
    while let ExprKind::Index(base, idx) = &cur.kind {
        indices.push((**idx).clone());
        cur = base;
    }
    if indices.is_empty() {
        return None;
    }
    if let ExprKind::Ref(parts) = &cur.kind
        && parts.len() == 1
    {
        indices.reverse();
        Some((parts[0].clone(), indices))
    } else {
        None
    }
}

pub fn default_module_alias(path: &str) -> Option<String> {
    let stem = std::path::Path::new(path).file_stem()?.to_str()?;
    let mut chars = stem.chars();
    let first = chars.next()?;
    if !(first.is_ascii_alphabetic() || first == '_') {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    if matches!(
        stem,
        "import"
            | "from"
            | "as"
            | "export"
            | "function"
            | "if"
            | "else"
            | "for"
            | "in"
            | "while"
            | "return"
            | "break"
            | "continue"
            | "true"
            | "false"
            | "and"
            | "or"
            | "not"
            | "null"
            | "style"
    ) {
        return None;
    }
    Some(stem.to_owned())
}

pub fn parse(s: &str, file: &str) -> Result<Vec<Stmt>> {
    Parser {
        ts: tokenize(s, file)?,
        i: 0,
        file,
        depth: 0,
    }
    .stmts(false)
}
/// Parse a source region while retaining locations in its complete file.
pub(crate) fn parse_region(s: &str, file: &str, origin: Loc) -> Result<Vec<Stmt>> {
    fn shift(loc: &mut Loc, origin: Loc) {
        if loc.line == 1 {
            loc.column += origin.column - 1;
        }
        loc.line += origin.line - 1;
        loc.offset += origin.offset;
    }
    let mut tokens = tokenize(s, file).map_err(|mut e| {
        shift(&mut e.loc, origin);
        e
    })?;
    for token in &mut tokens {
        shift(&mut token.loc, origin);
        token.end += origin.offset;
    }
    Parser {
        ts: tokens,
        i: 0,
        file,
        depth: 0,
    }
    .stmts(false)
}

pub fn expression(s: &str, file: &str) -> Result<Expr> {
    let mut p = Parser {
        ts: tokenize(s, file)?,
        i: 0,
        file,
        depth: 0,
    };
    let e = p.expr(0)?;
    if !p.peek().is_empty() {
        return Err(p.err("Unexpected trailing expression"));
    }
    Ok(e)
}
