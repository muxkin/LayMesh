use std::{path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=frontend/studio.html");
    println!("cargo:rerun-if-changed=frontend/audience.html");
    println!("cargo:rerun-if-changed=frontend/identify.html");
    println!("cargo:rerun-if-changed=frontend/assets");
    println!("cargo:rerun-if-changed=tauri.conf.json");

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir.parent().expect("desktop/ must live inside repo");
    let staged_marker = manifest_dir.join("ui/public/staged/cm6.mjs");
    if !staged_marker.is_file() {
        let py = if cfg!(windows) { "python" } else { "python3" };
        let status = Command::new(py)
            .arg(repo_root.join("scripts/stage-desktop-frontend.py"))
            .status()
            .expect("failed to execute scripts/stage-desktop-frontend.py");
        assert!(status.success(), "scripts/stage-desktop-frontend.py failed");
    }

    tauri_build::build()
}
