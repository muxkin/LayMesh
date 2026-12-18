//! Break at Unicode opportunities. The emergency path always consumes a
//! grapheme or a whole formula, even when it is wider than the frame.
use super::*;

fn space(u: &Unit) -> bool {
    matches!(u.content.as_str(), " " | "\u{3000}")
}

fn greedy(units: &[Unit], width: f64, breaks: &BTreeSet<usize>) -> Vec<usize> {
    let mut ends = vec![];
    let mut start = 0;
    while start < units.len() {
        let mut x = 0.;
        let mut end = start;
        let mut last = None;
        while end < units.len() {
            let u = &units[end];
            if x + u.width > width + 1e-6 && end > start {
                if !space(u) {
                    end = last.unwrap_or(end);
                }
                break;
            }
            x += u.width;
            end += 1;
            if breaks.contains(&u.end) {
                last = Some(end)
            }
        }
        while end < units.len() && space(&units[end]) {
            end += 1
        }
        ends.push(end);
        start = end;
    }
    ends
}

// Minimize raggedness over a whole paragraph. Only consider legal breaks;
// long unbreakable tokens use the same grapheme fallback as greedy layout.
fn optimized(units: &[Unit], width: f64, breaks: &BTreeSet<usize>) -> Option<Vec<usize>> {
    let mut sum = vec![0.];
    let mut options = vec![0];
    for (i, u) in units.iter().enumerate() {
        sum.push(sum[i] + u.width);
        if i + 1 == units.len() || breaks.contains(&u.end) {
            options.push(i + 1);
        }
    }
    if sum[units.len()] <= width {
        return Some(vec![units.len()]);
    }
    let mut costs = vec![f64::INFINITY; options.len()];
    let mut prev = vec![0; options.len()];
    costs[0] = 0.;
    for (i, &end) in options.iter().enumerate().skip(1) {
        let mut stop = end;
        while stop > 0 && space(&units[stop - 1]) {
            stop -= 1
        }
        for j in (0..i).rev() {
            let used = sum[stop] - sum[options[j]];
            if used > width + 1e-6 {
                break;
            }
            let cost = costs[j] + (width - used).powi(2);
            if cost < costs[i] {
                costs[i] = cost;
                prev[i] = j;
            }
        }
        if !costs[i].is_finite() {
            return None;
        }
    }
    let mut i = options.len() - 1;
    let mut ends = vec![];
    while i != 0 {
        ends.push(options[i]);
        i = prev[i];
    }
    ends.reverse();
    Some(ends)
}

pub(super) fn lines(
    units: &[Unit],
    frame: Option<f64>,
    breaks: &BTreeSet<usize>,
    optimize: bool,
) -> Vec<(Vec<Unit>, bool)> {
    let mut lines = vec![];
    let mut paragraphs = units.split(|u| u.content == "\n").peekable();
    while let Some(p) = paragraphs.next() {
        let ends = match frame {
            Some(w) if !p.is_empty() => optimize
                .then(|| optimized(p, w, breaks))
                .flatten()
                .unwrap_or_else(|| greedy(p, w, breaks)),
            _ => vec![p.len()],
        };
        let mut start = 0;
        for end in ends {
            let mut stop = end;
            while stop > start && space(&p[stop - 1]) {
                stop -= 1;
            }
            lines.push((
                p[start..stop].to_vec(),
                end == p.len() && paragraphs.peek().is_some(),
            ));
            start = end;
        }
    }
    lines
}
pub(super) fn cjk(s: &str) -> bool {
    use unicode_script::{Script, UnicodeScript};
    s.chars().next().is_some_and(|c| {
        matches!(
            c.script(),
            Script::Han | Script::Hiragana | Script::Katakana | Script::Hangul
        )
    })
}
