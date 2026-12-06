#!/usr/bin/env python3
"""One-time inventory of the published v0.8.2 routes. Run with docs dependencies."""

import json
import re
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TAG = "v0.8.2"
PUBLIC = re.compile(r"""https?://muxkin\.github\.io/LayMesh/([^\s)\]<>"']*)""")


def main():
    with tempfile.TemporaryDirectory(prefix="laymesh-published-") as directory:
        tree = Path(directory)
        archive = tree / "release.tar"
        subprocess.run(["git", "archive", TAG, "-o", archive], cwd=ROOT, check=True)
        with tarfile.open(archive) as bundle:
            bundle.extractall(tree, filter="data")
        # Run discovery from the release itself, including generated example and source pages.
        discover = (
            "import json,runpy,sys;sys.path.insert(0,'scripts');"
            "m=runpy.run_path('scripts/build-docs.py');m['discover']();"
            "print(json.dumps([p['output'] for p in m['PAGES']]))"
        )
        urls = set(
            json.loads(
                subprocess.check_output([sys.executable, "-c", discover], cwd=tree)
            )
        )
        urls.update(
            ["gradient-gallery.html", "skia-benchmark.html", "presentation-test.html"]
        )
        urls.update(
            p.relative_to(tree).as_posix() for p in (tree / "tests").rglob("*.html")
        )
        # The builder copied HTML recursively for these two report directories.
        for folder in (
            "object-effects-2026-10-19",
            "animation-resources-2026-10-19",
            "gradients-2026-10-19",
        ):
            urls.update(
                p.relative_to(tree).as_posix()
                for p in (tree / "docs/benchmarks" / folder).rglob("*.html")
                if not p.name.endswith(".zip.html")
            )
        sources = [
            *tree.glob("README*.md"),
            *tree.glob("docs/**/*.md"),
            tree / "python/README.md",
            tree / "extensions/vscode/README.md",
            tree / "scripts/gradient_gallery.py",
        ]
        for source in sources:
            for url in PUBLIC.findall(source.read_text(encoding="utf-8")):
                urls.add(url + "index.html" if not url or url.endswith("/") else url)
        registry = json.loads((tree / "crates/laymesh-core/api.json").read_text())
        for entry in registry["api"]:
            fragment = entry["name"].replace(".", "-")
            for page in (
                "docs/topics/interface-reference.zh-CN.html",
                "en/docs/topics/interface-reference.html",
            ):
                urls.add(f"{page}#{fragment}")
    out = ROOT / "site/published-urls.json"
    out.write_text(
        json.dumps({"release": TAG, "urls": sorted(urls)}, ensure_ascii=False, indent=2)
        + "\n"
    )
    print(f"Froze {len(urls)} URLs from {TAG}")


if __name__ == "__main__":
    main()
