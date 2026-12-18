//! Convert a conservative subset of the same RaTeX AST used for layout.
//! Failure anywhere discards the complete equation, never just one symbol.
use super::*;
use ratex_parser::{ParseNode as N, parse_node::StyleStr};

pub(super) fn is_formula(n: &DrawNode) -> bool {
    n.semantic.is_some() && n.hint.get("mathSize").is_some()
}
pub(super) fn count(nodes: &[DrawNode]) -> usize {
    nodes
        .iter()
        .map(|n| {
            if is_formula(n) {
                1
            } else if let DrawKind::Group { children, .. } = &n.kind {
                count(children)
            } else {
                0
            }
        })
        .sum()
}

impl Writer<'_> {
    pub(super) fn equation(
        &mut self,
        n: &DrawNode,
        t: Affine,
        opacity: f64,
        name: &str,
    ) -> Option<String> {
        let (scale, angle) = similarity(t)?;
        if !n.effects.is_empty() {
            return None;
        }
        let DrawKind::Group {
            children,
            clip: None,
            mask: None,
        } = &n.kind
        else {
            return None;
        };
        let rgba = children.iter().find_map(|child| match &child.kind {
            DrawKind::Path {
                fill: Paint::Solid { rgba },
                ..
            } => Some(*rgba),
            DrawKind::Glyphs { color, .. } => Some(*color),
            _ => None,
        })?;
        let color = solid(rgba, opacity * children.first()?.opacity).ok()?;
        let size = (n.hint["mathSize"].as_f64()? * scale * 7200. / 25.4).round() as i64;
        if !(100..=400000).contains(&size) {
            return None;
        }
        let source = n.semantic.as_deref()?;
        if source.len() > 16000 || source.chars().any(|c| c.is_control() && !c.is_whitespace()) {
            return None;
        }
        let ast = ratex_parser::parse(source).ok()?;
        let rpr = format!(r#"<a:rPr sz="{size}">{color}</a:rPr>"#);
        let math = Math {
            rpr: &rpr,
            style: None,
        }
        .seq(&ast)?;
        if math.is_empty() {
            return None;
        }
        let rect = placed_rect(t, n.local_bounds(), scale);
        // WPS displays both branches when the fallback is a group or picture.
        // Pack all glyphs and rules as separate paths in one vector shape.
        let bounds = t.transform_rect_bbox(n.local_bounds());
        let mut paths = String::new();
        for child in children {
            let tr = t * child.transform;
            match &child.kind {
                DrawKind::Path {
                    path,
                    fill: Paint::Solid { rgba: ink },
                    stroke: None,
                    ..
                } if *ink == rgba => {
                    if !path.is_empty() {
                        paths += &Self::path_commands(&(tr * path.clone()), bounds);
                    }
                }
                DrawKind::Glyphs {
                    outlines,
                    color: ink,
                    ..
                } if *ink == rgba && !outlines.is_empty() => {
                    for path in outlines {
                        paths += &Self::path_commands(&(tr * path.clone()), bounds);
                    }
                }
                _ => return None,
            }
        }
        if paths.is_empty() {
            return None;
        }
        self.bounds.push(bounds);
        let fallback = self.outline_shape(bounds, &paths, &color, name);
        let id = self.id();
        let tr = xfrm(rect, angle);
        let name = escape(name);
        Some(format!(
            r#"<mc:AlternateContent xmlns:mc="http://schemas.openxmlformats.org/markup-compatibility/2006"><mc:Choice xmlns:a14="http://schemas.microsoft.com/office/drawing/2010/main" Requires="a14"><p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{name}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr>{tr}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/><a:ln><a:noFill/></a:ln></p:spPr><p:txBody><a:bodyPr wrap="none" lIns="0" rIns="0" tIns="0" bIns="0" anchor="ctr" vertOverflow="overflow" horzOverflow="overflow"><a:noAutofit/></a:bodyPr><a:lstStyle/><a:p><a:pPr algn="ctr"><a:defRPr sz="{size}">{color}</a:defRPr></a:pPr><a14:m xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math"><m:oMathPara><m:oMathParaPr><m:jc m:val="center"/></m:oMathParaPr><m:oMath>{math}</m:oMath></m:oMathPara></a14:m><a:endParaRPr sz="{size}"/></a:p></p:txBody></p:sp></mc:Choice><mc:Fallback>{fallback}</mc:Fallback></mc:AlternateContent>"#
        ))
    }
}

fn symbol(s: &str) -> Option<String> {
    if !s.starts_with('\\') {
        return Some(if s == "-" { "−".into() } else { s.into() });
    }
    let ch = ratex_font::symbols::get_math_symbol(s)?.codepoint?;
    if matches!(ch, '\u{e000}'..='\u{f8ff}') {
        return None;
    }
    Some(ch.to_string())
}
fn delim(s: &str) -> Option<String> {
    if s == "." {
        Some(String::new())
    } else {
        symbol(s).map(|t| escape(&t))
    }
}
#[derive(Clone, Copy)]
struct Math<'a> {
    rpr: &'a str,
    style: Option<&'static str>,
}
impl Math<'_> {
    fn seq(self, nodes: &[N]) -> Option<String> {
        let mut xml = String::new();
        for n in nodes {
            xml.push_str(&self.node(n)?);
        }
        Some(xml)
    }
    fn run(self, text: &str) -> String {
        let style = self
            .style
            .map(|v| format!(r#"<m:rPr><m:sty m:val="{v}"/></m:rPr>"#))
            .unwrap_or_default();
        format!(
            r#"<m:r>{style}{}<m:t xml:space="preserve">{}</m:t></m:r>"#,
            self.rpr,
            escape(text)
        )
    }
    fn node(self, n: &N) -> Option<String> {
        let ctrl = format!("<m:ctrlPr>{}</m:ctrlPr>", self.rpr);
        Some(match n {
            N::MathOrd { text, .. }
            | N::Atom { text, .. }
            | N::TextOrd { text, .. }
            | N::OpToken { text, .. } => self.run(&symbol(text)?),
            N::OrdGroup { body, .. }
            | N::MClass { body, .. }
            | N::Styling {
                body,
                style: StyleStr::Display | StyleStr::Text,
                ..
            } => self.seq(body)?,
            N::Text {
                body, font: None, ..
            }
            | N::OperatorName { body, .. } => Self {
                style: Some("p"),
                ..self
            }
            .seq(body)?,
            N::Font { font, body, .. } => {
                let style = match font.as_str() {
                    "mathrm" => "p",
                    "mathbf" => "b",
                    "boldsymbol" => "bi",
                    "mathit" => "i",
                    _ => return None,
                };
                Self {
                    style: Some(style),
                    ..self
                }
                .node(body)?
            }
            N::GenFrac {
                numer,
                denom,
                has_bar_line: true,
                left_delim: None,
                right_delim: None,
                bar_size: None,
                continued: false,
                ..
            } => format!(
                "<m:f><m:fPr>{ctrl}</m:fPr><m:num>{}</m:num><m:den>{}</m:den></m:f>",
                self.node(numer)?,
                self.node(denom)?
            ),
            N::Sqrt { body, index, .. } => {
                let degree = if let Some(i) = index {
                    self.node(i)?
                } else {
                    String::new()
                };
                format!(
                    r#"<m:rad><m:radPr><m:degHide m:val="{}"/>{ctrl}</m:radPr><m:deg>{degree}</m:deg><m:e>{}</m:e></m:rad>"#,
                    u8::from(index.is_none()),
                    self.node(body)?
                )
            }
            N::SupSub {
                base: Some(base),
                sub,
                sup,
                ..
            } => {
                let lo = if let Some(x) = sub {
                    self.node(x)?
                } else {
                    String::new()
                };
                let hi = if let Some(x) = sup {
                    self.node(x)?
                } else {
                    String::new()
                };
                if let N::Op {
                    symbol: true,
                    name: Some(name),
                    limits,
                    ..
                } = base.as_ref()
                {
                    let ch = match name.as_str() {
                        r"\sum" => "∑",
                        r"\prod" => "∏",
                        r"\int" => "∫",
                        r"\iint" => "∬",
                        r"\iiint" => "∭",
                        r"\oint" => "∮",
                        _ => return None,
                    };
                    let loc = if *limits { "undOvr" } else { "subSup" };
                    format!(
                        r#"<m:nary><m:naryPr><m:chr m:val="{ch}"/><m:limLoc m:val="{loc}"/><m:subHide m:val="{}"/><m:supHide m:val="{}"/>{ctrl}</m:naryPr><m:sub>{lo}</m:sub><m:sup>{hi}</m:sup><m:e>{}</m:e></m:nary>"#,
                        u8::from(sub.is_none()),
                        u8::from(sup.is_none()),
                        self.run("\u{200b}")
                    )
                } else {
                    let tag = match (sub.is_some(), sup.is_some()) {
                        (true, true) => "sSubSup",
                        (true, false) => "sSub",
                        (false, true) => "sSup",
                        _ => return None,
                    };
                    let low = if sub.is_some() {
                        format!("<m:sub>{lo}</m:sub>")
                    } else {
                        String::new()
                    };
                    let high = if sup.is_some() {
                        format!("<m:sup>{hi}</m:sup>")
                    } else {
                        String::new()
                    };
                    format!(
                        "<m:{tag}><m:{tag}Pr>{ctrl}</m:{tag}Pr><m:e>{}</m:e>{low}{high}</m:{tag}>",
                        self.node(base)?
                    )
                }
            }
            N::Op {
                symbol: false,
                name: Some(name),
                body: None,
                ..
            } => Self {
                style: Some("p"),
                ..self
            }
            .run(name.trim_start_matches('\\')),
            N::LeftRight {
                body,
                left,
                right,
                right_color: None,
                ..
            } => format!(
                r#"<m:d><m:dPr><m:begChr m:val="{}"/><m:endChr m:val="{}"/>{ctrl}</m:dPr><m:e>{}</m:e></m:d>"#,
                delim(left)?,
                delim(right)?,
                self.seq(body)?
            ),
            N::Array {
                body,
                hlines_before_row,
                row_gaps,
                tags: None,
                cols,
                col_separation_type: None,
                ..
            } if hlines_before_row.iter().all(Vec::is_empty)
                && row_gaps.iter().all(Option::is_none) =>
            {
                let width = body.first()?.len();
                if width == 0 || width > 64 || body.iter().any(|r| r.len() != width) {
                    return None;
                }
                let mut specs = String::new();
                if let Some(cols) = cols {
                    if cols.len() != width {
                        return None;
                    }
                    for col in cols {
                        let jc = match col.align.as_deref()? {
                            "c" => "center",
                            "l" => "left",
                            "r" => "right",
                            _ => return None,
                        };
                        specs += &format!(
                            r#"<m:mc><m:mcPr><m:count m:val="1"/><m:mcJc m:val="{jc}"/></m:mcPr></m:mc>"#
                        );
                    }
                }
                if !specs.is_empty() {
                    specs = format!("<m:mcs>{specs}</m:mcs>")
                }
                let mut rows = String::new();
                for row in body {
                    rows += "<m:mr>";
                    for cell in row {
                        rows += &format!("<m:e>{}</m:e>", self.node(cell)?)
                    }
                    rows += "</m:mr>";
                }
                format!("<m:m><m:mPr>{specs}{ctrl}</m:mPr>{rows}</m:m>")
            }
            N::Kern { dimension, .. } => {
                self.run(match (dimension.unit.as_str(), dimension.number) {
                    ("mu", 3.) => "\u{2009}",
                    ("mu", 4.) => "\u{205f}",
                    ("mu", 5.) => "\u{2005}",
                    ("em", 1.) => "\u{2003}",
                    ("em", 2.) => "\u{2003}\u{2003}",
                    _ => return None,
                })
            }
            _ => return None,
        })
    }
}
