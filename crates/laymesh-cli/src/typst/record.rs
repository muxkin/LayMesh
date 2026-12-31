//! Self-contained cache provenance. Only the XMP stream is extended. No raw
//! source, dataset, machine-specific paths, private attachments or sidecars.
use super::Result;
use lopdf::Document;
use sha2::{Digest, Sha256};

const PREFIX: &str =
    r#"<rdf:Description rdf:about="" xmlns:lm="urn:laymesh:figure:1.0/"><lm:Build>"#;
const END: &str = "</lm:Build></rdf:Description>";
const ZERO: &[u8] = &[b'0'; 72];

fn locate(data: &[u8]) -> Result<usize> {
    data.windows(PREFIX.len())
        .rposition(|s| s == PREFIX.as_bytes())
        .map(|n| n + PREFIX.len())
        .ok_or_else(|| {
            "Unrecognized file at the cache path. Move it aside to protect its contents.".into()
        })
}

fn seal(data: &[u8]) -> String {
    format!("{:08x}{:x}", crc32fast::hash(data), Sha256::digest(data))
}

pub fn embed(pdf: &[u8], fields: &str) -> Result<Vec<u8>> {
    let mut doc = Document::load_mem(pdf)?;
    let id = doc.catalog()?.get(b"Metadata")?.as_reference()?;
    let stream = doc.get_object_mut(id)?.as_stream_mut()?;
    let mut xmp = String::from_utf8(stream.get_plain_content()?)?;
    let at = xmp.rfind("</rdf:RDF>").ok_or("PDF has no XMP packet")?;
    xmp.insert_str(at, &format!("{PREFIX}{}|{fields}{END}", "0".repeat(72)));
    stream.set_plain_content(xmp.into_bytes());
    stream.allows_compression = false;
    let mut out = Vec::new();
    doc.save_to(&mut out)?;
    let start = locate(&out)?;
    let value = seal(&out);
    out[start..start + 72].copy_from_slice(value.as_bytes());
    Ok(out)
}

/// A damaged LayMesh file is regenerated. Unrelated user files are never replaced.
pub fn read(mut data: Vec<u8>) -> Result<Option<String>> {
    let start = locate(&data)?;
    let Some(slot) = data.get_mut(start..start + 72) else {
        return Ok(None);
    };
    let stored = slot.to_owned();
    slot.copy_from_slice(ZERO);
    if seal(&data).as_bytes() != stored {
        return Ok(None);
    }
    let rest = &data[start + 72..];
    let end = rest
        .windows(END.len())
        .position(|s| s == END.as_bytes())
        .ok_or("Malformed LayMesh metadata")?;
    Ok(std::str::from_utf8(&rest[..end])?
        .strip_prefix('|')
        .map(str::to_owned))
}

pub fn encode(s: &str) -> Result<String> {
    if s.chars().any(char::is_control) {
        return Err("Unsupported control character in path".into());
    }
    Ok(s.replace('%', "%25")
        .replace('&', "%26")
        .replace('<', "%3C")
        .replace('>', "%3E")
        .replace('|', "%7C")
        .replace(':', "%3A"))
}

pub fn decode(s: &str) -> String {
    s.replace("%26", "&")
        .replace("%3C", "<")
        .replace("%3E", ">")
        .replace("%7C", "|")
        .replace("%3A", ":")
        .replace("%25", "%")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_non_ascii_paths() {
        let s = "子目录/a%3C:b<&>|.csv";
        assert_eq!(decode(&encode(s).unwrap()), s);
        assert!(read(b"%PDF-1.7 unrelated".to_vec()).is_err());
    }
}
