//! Join logical runs, not visual lines. An explicit newline begins a new
//! paragraph. Distributed lines carry per-line tracking and explicit breaks
//! because some readers ignore DrawingML distributed alignment.
use super::*;

impl Writer<'_> {
    pub(super) fn paragraph(
        &mut self,
        n: &DrawNode,
        children: &[DrawNode],
        t: Affine,
        opacity: f64,
        name: &str,
    ) -> Result<Option<String>> {
        let Some((scale, angle)) = similarity(t) else {
            return Ok(None);
        };
        let layout = &n.hint["textLayout"];
        let (Some(source), Some(offsets)) =
            (layout["source"].as_str(), layout["offsets"].as_array())
        else {
            return Ok(None);
        };
        if children.is_empty() || offsets.len() != children.len() {
            return Ok(None);
        }
        let lines = layout["distributedLines"].as_array();
        let mut tracking = Vec::new();
        if let Some(lines) = lines {
            for (index, line) in lines.iter().enumerate() {
                let count = line["count"].as_u64().unwrap_or_default() as usize;
                let spacing = (jnum(line, "spacing", 0.) * scale * 7200. / 25.4).round() as i64;
                if count > children.len() - tracking.len() || !(0..=400000).contains(&spacing) {
                    return Ok(None);
                }
                tracking.extend(std::iter::repeat_n((index, spacing), count));
            }
            if tracking.len() != children.len() {
                return Ok(None);
            }
        }
        let mut ordered = vec![];
        for (idx, child) in children.iter().enumerate() {
            if child.hint["fontWidth"].is_number() {
                return Ok(None);
            }
            let Some(start) = offsets[idx].as_u64() else {
                return Ok(None);
            };
            let DrawKind::Glyphs {
                resource,
                text,
                size,
                color,
                family,
                weight,
                italic,
                ..
            } = &child.kind
            else {
                return Ok(None);
            };
            let start = start as usize;
            if !child.effects.is_empty()
                || !source.get(start..).is_some_and(|s| s.starts_with(text))
            {
                return Ok(None);
            }
            let sz = (size * scale * 7200. / 25.4).round() as i64;
            if !(100..=400000).contains(&sz) {
                return Ok(None);
            }
            let fill = solid(*color, opacity * child.opacity)?;
            let face = escape(family);
            let spacing = match tracking.get(idx) {
                Some((_, spc)) if *spc > 0 => format!(r#" spc="{spc}""#),
                _ => String::new(),
            };
            let style = format!(
                r#"<a:rPr sz="{sz}" b="{}" i="{}" dirty="0"{spacing}>{fill}<a:latin typeface="{face}"/><a:ea typeface="{face}"/><a:cs typeface="{face}"/></a:rPr>"#,
                u8::from(*weight >= 600),
                u8::from(*italic)
            );
            ordered.push((start, text.len(), style, sz, family, resource));
        }
        ordered.sort_by_key(|r| r.0);
        // Only whitespace may have been suppressed at visual line ends.
        let mut cursor = 0;
        for (start, len, ..) in &ordered {
            if !source
                .get(cursor..*start)
                .is_some_and(|s| s.chars().all(char::is_whitespace))
            {
                return Ok(None);
            }
            cursor = start + len;
        }
        if !source[cursor..].chars().all(char::is_whitespace) {
            return Ok(None);
        }
        let mut paragraphs = vec![Vec::<(&str, String, i64)>::new(); lines.map_or(1, Vec::len)];
        for (i, (start, len, style, sz, family, resource)) in ordered.iter().enumerate() {
            self.fonts.insert(((*family).clone(), (*resource).clone()));
            if let Some(&(line, _)) = tracking.get(i) {
                let runs = &mut paragraphs[line];
                let piece = &source[*start..start + len];
                if let Some(last) = runs.last_mut().filter(|r| r.0 == style) {
                    last.1.push_str(piece);
                } else {
                    runs.push((style, piece.into(), *sz));
                }
                continue;
            }
            let end = ordered.get(i + 1).map_or(source.len(), |next| next.0);
            let text = &source[if i == 0 { 0 } else { *start }..end];
            for (j, piece) in text.split('\n').enumerate() {
                if j != 0 {
                    paragraphs.push(Vec::new())
                }
                if piece.is_empty() {
                    continue;
                }
                let runs = paragraphs.last_mut().unwrap();
                if let Some(last) = runs.last_mut().filter(|r| r.0 == style) {
                    last.1.push_str(piece)
                } else {
                    runs.push((style, piece.into(), *sz))
                }
            }
        }
        let align = match layout["align"].as_str() {
            Some("center") => "ctr",
            Some("right") => "r",
            Some("justify") => "just",
            _ => "l",
        };
        let wrap = if layout["wrap"] == true && lines.is_none() {
            "square"
        } else {
            "none"
        };
        let pt = scale * 7200. / 25.4;
        let line = (jnum(layout, "lineHeight", 0.) * pt).round() as i64;
        let base = (jnum(layout, "fontSize", 0.) * pt).round() as i64;
        let mut body = String::new();
        for (index, runs) in paragraphs.into_iter().enumerate() {
            let align = if lines.is_some_and(|l| l[index]["count"] == 1) {
                "ctr"
            } else {
                align
            };
            let sz = runs
                .iter()
                .map(|r| r.2)
                .max()
                .unwrap_or(base)
                .clamp(100, 400000);
            let leading = line.max(sz).clamp(1, 158400);
            body += &format!(
                r#"<a:p><a:pPr marL="0" indent="0" algn="{align}"><a:lnSpc><a:spcPts val="{leading}"/></a:lnSpc><a:spcBef><a:spcPts val="0"/></a:spcBef><a:spcAft><a:spcPts val="0"/></a:spcAft><a:buNone/></a:pPr>"#
            );
            for (style, text, _) in runs {
                body += &format!(
                    r#"<a:r>{style}<a:t xml:space="preserve">{}</a:t></a:r>"#,
                    escape(&text)
                );
            }
            body += &format!(r#"<a:endParaRPr sz="{sz}"/></a:p>"#);
        }
        let width = layout["frame"][0].as_f64().unwrap_or(0.);
        let height = layout["frame"][1].as_f64().unwrap_or(0.);
        let rect = placed_rect(t, Rect::new(0., 0., width, height), scale);
        self.bounds
            .push(t.transform_rect_bbox(Rect::new(0., 0., width, height)));
        let id = self.id();
        Ok(Some(format!(
            r#"<p:sp><p:nvSpPr><p:cNvPr id="{id}" name="{}"/><p:cNvSpPr txBox="1"/><p:nvPr/></p:nvSpPr><p:spPr>{}<a:prstGeom prst="rect"><a:avLst/></a:prstGeom><a:noFill/><a:ln><a:noFill/></a:ln></p:spPr><p:txBody><a:bodyPr wrap="{wrap}" lIns="0" tIns="0" rIns="0" bIns="0" anchor="t" vertOverflow="overflow" horzOverflow="overflow"><a:noAutofit/></a:bodyPr><a:lstStyle/>{body}</p:txBody></p:sp>"#,
            escape(name),
            xfrm(rect, angle)
        )))
    }
}
