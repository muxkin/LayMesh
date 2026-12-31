//! A local Typst package lives in the user package directory, never in a paper.
use super::{Result, typst};
use std::{
    fs,
    path::{Path, PathBuf},
};

const FILES: &[(&str, &[u8])] = &[
    ("check.wasm", include_bytes!("../../../../typst/check.wasm")),
    ("lib.typ", include_bytes!("../../../../typst/lib.typ")),
    ("LICENSE", include_bytes!("../../../../LICENSE")),
    ("typst.toml", include_bytes!("../../../../typst/typst.toml")),
];

pub fn install() -> Result<PathBuf> {
    let output = typst()
        .args(["info", "--format", "json"])
        .output()
        .map_err(|e| {
            format!("Cannot run typst info. Install the Typst CLI and check PATH ({e})")
        })?;
    if !output.status.success() {
        return Err("Typst CLI with 'info --format json' is required (tested with 0.14.2)".into());
    }
    let info: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    let base = info["packages"]["package-path"]
        .as_str()
        .ok_or("Cannot locate Typst package directory")?;
    let dest = Path::new(base)
        .join("local/laymesh")
        .join(env!("CARGO_PKG_VERSION"));
    fs::create_dir_all(&dest)?;
    for (name, bytes) in FILES {
        let target = dest.join(name);
        if fs::read(&target).as_deref().ok() != Some(*bytes) {
            crate::export::write_atomic(&target, bytes)?;
        }
    }
    Ok(dest)
}

pub fn init(file: &Path) -> Result<()> {
    use std::io::Write;
    let source = include_str!("../../../../examples/typst/inline.typ");
    let mut new = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(file)
        .map_err(|e| format!("Cannot create {}: {e}", file.display()))?;
    new.write_all(source.as_bytes())?;
    Ok(())
}
