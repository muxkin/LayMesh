#!/usr/bin/env python3
"""Synchronize GitHub-readable example blocks with their runnable sources and previews."""

import argparse
import json
from pathlib import Path

from doc_examples import BLOCK, github_block
from site_support import ROOT


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("files", nargs="*", type=Path)
    args = parser.parse_args()
    media = json.loads((ROOT / "site/media/manifest.json").read_text())["items"]
    files = args.files or sorted((ROOT / "docs").rglob("*.md")) + list(
        ROOT.glob("README*.md")
    )
    stale = []
    count = 0
    for document in files:
        document = document.resolve()
        old = document.read_text(encoding="utf-8")
        if old.count("<!-- /example -->") + old.count("<!-- /source -->") != len(
            list(BLOCK.finditer(old))
        ):
            raise SystemExit(f"Unmatched example/source marker in {document}")
        new, n = BLOCK.subn(lambda m: github_block(m, document, media), old)
        count += n
        if new != old:
            stale.append(str(document.relative_to(ROOT)))
            if not args.check:
                document.write_text(new, encoding="utf-8")
    if stale and args.check:
        raise SystemExit("Stale example blocks in " + ", ".join(stale))
    print(f"{'Checked' if args.check else 'Synchronized'} {count} Markdown blocks")


if __name__ == "__main__":
    main()
