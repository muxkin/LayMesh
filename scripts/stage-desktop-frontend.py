#!/usr/bin/env python3
"""Stage pre-vendored CodeMirror 6 ESM and shared site/live modules for LayMesh Desktop.

Zero Node / zero npm: rewrites bare package imports using site/vendor/manifest.json,
matching scripts/build-docs-live.py.
"""
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VENDOR_DIR = ROOT / "site" / "vendor"
LIVE_DIR = ROOT / "site" / "live"
OUT_DIR = ROOT / "desktop" / "ui" / "public" / "staged"

IMPORT_RE = re.compile(r"""((?:\bfrom\s*|\bimport\s*)['"])([^'"]+)(['"])""")

SHARED_LIVE_FILES = [
    "webgl-compositor.mjs",
    "setup.mjs",
    "help.mjs",
    "language.mjs",
    "color-math.mjs",
    "color-decorations.mjs",
    "color-panel.mjs",
    "color-popover.mjs",
    "font-names.mjs",
    "font-aliases.mjs",
    "font-picker.mjs",
    "page-thumbnails.mjs",
    "presentation-icons.mjs",
    "presentation-transitions-data.mjs",
    "presentation-transitions.mjs",
    "presenter-console.mjs",
    "presentation.css",
]


def rewrite_imports(text: str, vendor: dict, rel_prefix: str) -> str:
    def repl(match: re.Match) -> str:
        spec = match.group(2)
        if spec in vendor:
            return match.group(1) + rel_prefix + vendor[spec]["entry"] + match.group(3)
        return match.group(0)

    return IMPORT_RE.sub(repl, text)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def stage(out_dir: Path = OUT_DIR, verify_hashes: bool = True) -> None:
    manifest_path = VENDOR_DIR / "manifest.json"
    if not manifest_path.is_file():
        raise FileNotFoundError(f"Missing vendor manifest: {manifest_path}")
    vendor = json.loads(manifest_path.read_text(encoding="utf-8"))

    vendor_out = out_dir / "vendor"
    live_out = out_dir / "live"
    vendor_out.mkdir(parents=True, exist_ok=True)
    live_out.mkdir(parents=True, exist_ok=True)

    # 1. Stage pre-vendored CodeMirror 6 ESM packages with import rewriting
    for pkg, info in vendor.items():
        entry_rel = Path(info["entry"])
        src_entry = VENDOR_DIR / entry_rel
        if not src_entry.is_file():
            raise FileNotFoundError(f"Missing vendored entry for {pkg}: {src_entry}")
        raw = src_entry.read_bytes()
        if verify_hashes and info.get("sha256"):
            actual = sha256_bytes(raw)
            if actual != info["sha256"]:
                raise ValueError(f"SHA-256 mismatch for {pkg}: expected {info['sha256']}, got {actual}")
        dst_entry = vendor_out / entry_rel
        dst_entry.parent.mkdir(parents=True, exist_ok=True)
        # Depth from vendor/<pkg>/index.js back to vendor/
        depth = len(entry_rel.parts) - 1
        rel_prefix = "../" * depth if depth > 0 else "./"
        rewritten = rewrite_imports(raw.decode("utf-8"), vendor, rel_prefix)
        if not dst_entry.is_file() or dst_entry.read_text(encoding="utf-8") != rewritten:
            dst_entry.write_text(rewritten, encoding="utf-8")

    # 2. Stage shared site/live modules with bare imports rewritten to ../vendor/...
    for name in SHARED_LIVE_FILES:
        src = LIVE_DIR / name
        if not src.is_file():
            raise FileNotFoundError(f"Missing shared live module: {src}")
        dst = live_out / name
        if src.suffix == ".mjs":
            rewritten = rewrite_imports(src.read_text(encoding="utf-8"), vendor, "../vendor/")
            if not dst.is_file() or dst.read_text(encoding="utf-8") != rewritten:
                dst.write_text(rewritten, encoding="utf-8")
        else:
            raw = src.read_bytes()
            if not dst.is_file() or dst.read_bytes() != raw:
                dst.write_bytes(raw)

    # 3. Write a tiny convenience re-export bundle for desktop-editor.mjs
    cm_barrel = """export { EditorState, Compartment, StateEffect, StateField, Prec, Transaction } from './vendor/@codemirror/state/index.js';
export { EditorView, keymap, Decoration, ViewPlugin, WidgetType, hoverTooltip, showTooltip } from './vendor/@codemirror/view/index.js';
export { HighlightStyle, syntaxHighlighting, StreamLanguage } from './vendor/@codemirror/language/index.js';
export { tags } from './vendor/@lezer/highlight/index.js';
export { json } from './vendor/@codemirror/lang-json/index.js';
export { css } from './vendor/@codemirror/lang-css/index.js';
export { indentMore, indentLess, isolateHistory } from './vendor/@codemirror/commands/index.js';
export { autocompletion, completionKeymap, acceptCompletion, closeCompletion, insertCompletionText, pickedCompletion } from './vendor/@codemirror/autocomplete/index.js';
export { setDiagnostics, linter } from './vendor/@codemirror/lint/index.js';
export { editingSetup } from './live/setup.mjs';
export { helpDOM, signatureDOM, positionInfo, helpTheme } from './live/help.mjs';
export { colorDecorations } from './live/color-decorations.mjs';
export { fontPicker } from './live/font-picker.mjs';
export { layLanguage, createLanguageExtensions } from './live/language.mjs';
"""
    barrel_path = out_dir / "cm6.mjs"
    if not barrel_path.is_file() or barrel_path.read_text(encoding="utf-8") != cm_barrel:
        barrel_path.write_text(cm_barrel, encoding="utf-8")

    print(f"[stage-desktop-frontend] staged {len(vendor)} vendor packages + {len(SHARED_LIVE_FILES)} live modules -> {out_dir}")


if __name__ == "__main__":
    stage()
