//! Parse markup once and reuse native text and formula layout. No HTML execution,
//! resource resolution or second pass over literal dollar signs.
use super::*;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

#[derive(Default)]
struct Blocks {
    spans: Vec<Json>,
    pending: usize,
    heading: usize,
    bold: usize,
    italic: usize,
    quote: usize,
    lists: Vec<Option<u64>>,
    prefix: String,
    code: bool,
}
impl Blocks {
    fn push(&mut self, text: &str, size: f64, code: bool, math: Option<bool>) {
        if text.is_empty() {
            return;
        }
        if !self.spans.is_empty() && self.pending > 0 {
            self.spans
                .push(json!({"content":{"value":"\n".repeat(self.pending),"raw":true}}));
        }
        self.pending = 0;
        if !self.prefix.is_empty() {
            self.spans
                .push(json!({"content":{"value":std::mem::take(&mut self.prefix),"raw":true}}));
        }
        let mut span = json!({"content":{"value":text,"raw":true}});
        if let Some(display) = math {
            span = json!({"kind":"formula","content":text,"display":display});
        }
        if self.heading != 0 {
            span["font_size"] = json!(size * [1., 1.65, 1.45, 1.3, 1.2, 1.1, 1.][self.heading]);
        }
        if self.bold > 0 || self.heading > 0 {
            span["font_weight"] = json!(700)
        }
        if self.italic > 0 {
            span["font_style"] = json!("italic")
        }
        if code || self.code {
            span["font_family"] = json!("monospace")
        }
        self.spans.push(span);
    }
}
// A leading blank line is the block form of md. Remove common source
// indentation only. Markdown hard breaks depend on trailing spaces.
fn block_source(text: String) -> String {
    if !text.starts_with(['\r', '\n']) {
        return text;
    }
    let indent = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.bytes().take_while(|b| matches!(b, b' ' | b'\t')).count())
        .min()
        .unwrap_or(0);
    if indent == 0 {
        return text;
    }
    text.split_inclusive('\n')
        .map(|line| {
            let skip = line
                .bytes()
                .take(indent)
                .take_while(|b| matches!(b, b' ' | b'\t'))
                .count();
            &line[skip..]
        })
        .collect()
}

pub(crate) fn expand(spec: &mut Json, file: &str, loc: Loc) -> Result<()> {
    let source = block_source(value_text(&spec["content"]));
    let size = jnum(spec, "font_size", 10. * PT);
    let mut b = Blocks::default();
    for (e, range) in Parser::new_ext(&source, Options::ENABLE_MATH).into_offset_iter() {
        match e {
            Event::Start(tag) => match tag {
                Tag::Heading { level, .. } => b.heading = level as usize,
                Tag::Strong => b.bold += 1,
                Tag::Emphasis => b.italic += 1,
                Tag::BlockQuote(_) => b.quote += 1,
                Tag::Paragraph if b.quote > 0 => b.prefix.push_str("│ "),
                Tag::List(start) => b.lists.push(start),
                Tag::Item => {
                    b.prefix
                        .push_str(&"  ".repeat(b.lists.len().saturating_sub(1)));
                    if let Some(Some(n)) = b.lists.last_mut() {
                        b.prefix += &format!("{n}. ");
                        *n += 1;
                    } else {
                        b.prefix.push_str("• ")
                    }
                }
                Tag::CodeBlock(_) => b.code = true,
                Tag::Paragraph | Tag::Link { .. } | Tag::HtmlBlock => {}
                _ => {
                    return Err(Diagnostic::new(
                        "E_MARKDOWN",
                        "md 不支持此结构，请用独立素材放置图片",
                        file,
                        shifted(loc, &source, range.start),
                    ));
                }
            },
            Event::End(tag) => match tag {
                TagEnd::Heading(_) => {
                    b.heading = 0;
                    b.pending = 1
                }
                TagEnd::Strong => b.bold -= 1,
                TagEnd::Emphasis => b.italic -= 1,
                TagEnd::BlockQuote(_) => {
                    b.quote -= 1;
                    b.pending = 1
                }
                TagEnd::List(_) => {
                    b.lists.pop();
                    b.pending = 1
                }
                TagEnd::Paragraph | TagEnd::Item | TagEnd::HtmlBlock => b.pending = 1,
                TagEnd::CodeBlock => {
                    b.code = false;
                    b.pending = 1
                }
                _ => {}
            },
            Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) => b.push(&t, size, false, None),
            Event::Code(t) => b.push(&t, size, true, None),
            Event::SoftBreak => b.push(" ", size, false, None),
            Event::HardBreak => b.push("\n", size, false, None),
            Event::InlineMath(t) => b.push(&t, size, false, Some(false)),
            Event::DisplayMath(t) => {
                b.pending = 1;
                b.push(&t, size, false, Some(true));
                b.pending = 1
            }
            Event::Rule => {
                b.pending = 1;
                b.push("———", size, false, None);
                b.pending = 1
            }
            _ => {
                return Err(Diagnostic::new(
                    "E_MARKDOWN",
                    "md 不支持此结构",
                    file,
                    shifted(loc, &source, range.start),
                ));
            }
        }
    }
    spec.as_object_mut().unwrap().remove("content");
    spec["spans"] = Json::Array(b.spans);
    Ok(())
}
