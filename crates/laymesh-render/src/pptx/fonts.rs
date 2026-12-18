//! Full editable fonts in uncompressed EOT 2.1 containers.
//! https://www.w3.org/submissions/EOT/#Version2
use super::*;
use std::collections::BTreeMap;
use ttf_parser::{Face, Tag};

pub(super) type Fonts = BTreeMap<(String, usize), String>;
const STYLES: [&str; 4] = ["regular", "bold", "italic", "boldItalic"];

pub(super) fn xml(fonts: &Fonts) -> String {
    if fonts.is_empty() {
        return String::new();
    }
    let mut out = String::from("<p:embeddedFontLst>");
    let mut last = None;
    for ((family, style), id) in fonts {
        if last != Some(family) {
            if last.is_some() {
                out.push_str("</p:embeddedFont>")
            }
            out += &format!(r#"<p:embeddedFont><p:font typeface="{}"/>"#, escape(family));
            last = Some(family);
        }
        out += &format!(r#"<p:{} r:id="{id}"/>"#, STYLES[*style]);
    }
    out + "</p:embeddedFont></p:embeddedFontLst>"
}
pub(super) fn relationships(fonts: &Fonts) -> Vec<(String, String, String)> {
    fonts
        .values()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|id| (id.clone(), "font".into(), format!("fonts/{id}.fntdata")))
        .collect()
}
pub(super) fn merge(files: &BTreeMap<String, Vec<u8>>, fonts: &mut Fonts) -> Result<()> {
    let Some(bytes) = files.get("ppt/presentation.xml") else {
        return Err(error("Missing presentation"));
    };
    let xml =
        roxmltree::Document::parse(std::str::from_utf8(bytes).map_err(|e| error(e.to_string()))?)
            .map_err(|e| error(e.to_string()))?;
    let mut pending = Fonts::new();
    for entry in xml.descendants().filter(|n| n.has_tag_name("embeddedFont")) {
        let family = entry
            .children()
            .find(|n| n.has_tag_name("font"))
            .and_then(|n| n.attribute("typeface"))
            .ok_or_else(|| error("Missing font family"))?;
        for n in entry.children().filter(|n| n.is_element()) {
            let Some(style) = STYLES.iter().position(|s| *s == n.tag_name().name()) else {
                continue;
            };
            let id = n
                .attribute((R, "id"))
                .ok_or_else(|| error("Missing font ID"))?;
            if !files.contains_key(&format!("ppt/fonts/{id}.fntdata")) {
                return Err(error("Missing embedded font"));
            }
            pending.insert((family.into(), style), id.into());
            if fonts
                .get(&(family.into(), style))
                .is_some_and(|old| old != id)
            {
                return Err(error(format!("Conflicting embedded fonts for {family}")));
            }
        }
    }
    fonts.extend(pending);
    Ok(())
}

// A collection uses absolute table offsets. Rebuild only the selected face,
// with its own sfnt directory and checkSumAdjustment.
fn standalone(face: &Face) -> Option<Vec<u8>> {
    let raw = face.raw_face();
    if !raw.data.starts_with(b"ttcf") {
        return Some(raw.data.to_vec());
    }
    let records = raw
        .table_records
        .into_iter()
        .filter(|r| r.tag.to_bytes() != *b"DSIG")
        .collect::<Vec<_>>();
    let count = u16::try_from(records.len()).ok()?;
    if !(1..4096).contains(&count) {
        return None;
    }
    let log = count.ilog2() as u16;
    let range = 16u16 << log;
    let mut out = if face.tables().cff.is_some() {
        b"OTTO".to_vec()
    } else {
        vec![0, 1, 0, 0]
    };
    for v in [count, range, log, count * 16 - range] {
        out.extend(v.to_be_bytes())
    }
    out.resize(12 + 16 * records.len(), 0);
    let mut head = None;
    for (i, r) in records.iter().enumerate() {
        let table = raw.table(r.tag)?;
        let offset = out.len();
        if offset.checked_add(table.len())? > raw.data.len().checked_add(4096)? {
            return None;
        }
        let pos = 12 + i * 16;
        for (j, v) in [
            r.tag.to_bytes(),
            r.check_sum.to_be_bytes(),
            u32::try_from(offset).ok()?.to_be_bytes(),
            r.length.to_be_bytes(),
        ]
        .iter()
        .enumerate()
        {
            out[pos + j * 4..pos + j * 4 + 4].copy_from_slice(v);
        }
        out.extend_from_slice(table);
        if r.tag.to_bytes() == *b"head" {
            head = Some(offset + 8);
            out.get_mut(offset + 8..offset + 12)?.fill(0)
        }
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let sum = out.chunks_exact(4).fold(0u32, |s, b| {
        s.wrapping_add(u32::from_be_bytes(b.try_into().unwrap()))
    });
    let pos = head?;
    out[pos..pos + 4].copy_from_slice(&0xb1b0_afba_u32.wrapping_sub(sum).to_be_bytes());
    Some(out)
}
fn editable(fs: u16) -> bool {
    matches!(fs & !0x0100, 0 | 8)
}
fn eot(face: &Face, os: &[u8]) -> Option<Vec<u8>> {
    let font = standalone(face)?;
    let sf = Face::parse(&font, 0).ok()?;
    let mut b = vec![0; 16];
    b[4..8].copy_from_slice(&u32::try_from(font.len()).ok()?.to_le_bytes());
    b[8..12].copy_from_slice(&0x20001u32.to_le_bytes());
    b.extend_from_slice(os.get(32..42)?);
    b.extend([1, os.get(63)? & 1]);
    b.extend(u32::from(face.weight().to_number()).to_le_bytes());
    b.extend([os[9], os[8], 0x4c, 0x50]);
    for range in [
        os.get(42..58)?,
        os.get(78..86).unwrap_or(&[0; 8]),
        sf.raw_face().table(Tag::from_bytes(b"head"))?.get(8..12)?,
    ] {
        for word in range.chunks_exact(4) {
            b.extend(word.iter().rev())
        }
    }

    b.resize(80, 0);
    for id in [1, 2, 5, 4] {
        let name = face
            .names()
            .into_iter()
            .filter(|n| n.name_id == id && n.is_unicode())
            .min_by_key(|n| n.language_id != 0x409)
            .and_then(|n| n.to_string())
            .unwrap_or_default();
        let bytes = name
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>();
        b.extend([0, 0]);
        b.extend(u16::try_from(bytes.len()).ok()?.to_le_bytes());
        b.extend(bytes);
    }
    b.extend([0; 4]);
    b.extend(font);
    let size = u32::try_from(b.len()).ok()?;
    b[..4].copy_from_slice(&size.to_le_bytes());
    Some(b)
}
pub(super) fn collect(
    list: &DisplayList,
    used: BTreeSet<(String, String)>,
    enabled: bool,
    warnings: &mut Vec<Diagnostic>,
) -> (Fonts, BTreeMap<String, Vec<u8>>) {
    let mut fonts = Fonts::new();
    let mut files = BTreeMap::new();
    let mut skipped = BTreeSet::new();
    for (family, key) in used {
        if !enabled {
            skipped.insert(family);
            continue;
        }
        let result = (|| {
            let res = list.resources.get(&key).ok_or("缺少字体资源")?;
            let face =
                Face::parse(&res.data, res.font_index.unwrap_or(0)).map_err(|_| "无法读取字体")?;
            let os = face
                .raw_face()
                .table(Tag::from_bytes(b"OS/2"))
                .filter(|t| t.len() >= 64)
                .ok_or("缺少嵌入权限信息")?;
            if !editable(u16::from_be_bytes([os[8], os[9]])) {
                return Err("字体未允许可编辑嵌入");
            }
            if face.is_variable() {
                return Err("可变字体需使用静态版本");
            }
            let bytes = eot(&face, os).ok_or("字体封装失败")?;
            let id = format!("font{}", laymesh_core::asset_cache::digest(&bytes));
            let style = usize::from(face.is_bold() || face.weight().to_number() >= 600)
                + 2 * usize::from(face.is_italic());
            let slot = (family.clone(), style);
            if fonts.get(&slot).is_some_and(|old| *old != id) {
                return Err("同一字形样式存在多个字体文件");
            }
            fonts.insert(slot, id.clone());
            files.insert(id, bytes);
            Ok(())
        })();
        if let Err(why) = result {
            skipped.insert(format!("{family}（{why}）"));
        }
    }
    if !skipped.is_empty() {
        warnings.push(Diagnostic::new(
            "W_PPTX_FONT",
            format!(
                "以下可编辑文字字体未嵌入，目标机器需安装：{}。字体替换可能改变排版",
                skipped.into_iter().collect::<Vec<_>>().join("、")
            ),
            "",
            Loc::default(),
        ));
    }
    (fonts, files)
}

#[test]
fn only_editable_or_installable_fonts_allow_full_embedding() {
    for fs in [0, 8, 0x100, 0x108] {
        assert!(editable(fs))
    }
    for fs in [2, 4, 6, 0x200, 0x208, 0xffff] {
        assert!(!editable(fs))
    }
}
