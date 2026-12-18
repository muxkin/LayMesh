"""Report the offline index, PATH engine and installed editor engines."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", action="append", default=[], help="Additional trusted binary to probe")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--check-example", choices=sorted(p.stem for p in (ROOT / "examples").glob("*.lay")),
                        help="Validate a bundled figure with each detected engine")
    args = parser.parse_args()
    index = (ROOT / "references/api-index.json").read_bytes()
    version = json.loads(index)["laymeshVersion"]
    report = {"indexVersion": version, "indexSHA256": hashlib.sha256(index).hexdigest(),
              "skill": str(ROOT), "engines": []}
    binary = "laymesh.exe" if os.name == "nt" else "laymesh"
    engines = [("PATH", shutil.which(binary))]
    for folder in (".vscode", ".vscode-server", ".vscode-insiders", ".vscode-server-insiders"):
        directory = Path.home() / folder / "extensions"
        for path in sorted(directory.glob("hyacine.laymesh-language-*/bin/" + binary)):
            engines.append((folder, path))
    engines.extend(("explicit", p) for p in args.engine)
    for source, path in engines:
        item = {"source": source, "path": str(path) if path else None, "status": "missing"}
        report["engines"].append(item)
        if not path:
            continue
        try:
            run = subprocess.run([str(path), "--version"], capture_output=True, timeout=5,
                                 encoding="utf-8", errors="replace")
            match = re.search(r"laymesh\s+(\S+)", run.stdout, re.I)
            if run.returncode or not match:
                item["status"] = "unknown"
            else:
                item["version"] = match[1]
                item["status"] = "same version" if version == match[1] else "version mismatch"
            if args.check_example and match and not run.returncode:
                example = ROOT / "examples" / (args.check_example + ".lay")
                item["example"] = args.check_example
                try:
                    check = subprocess.run([str(path), "validate", str(example)], capture_output=True,
                                           timeout=30, encoding="utf-8", errors="replace")
                    item["validation"] = "passed" if check.returncode == 0 else "failed"
                    if check.returncode:
                        item["diagnostic"] = (check.stderr or check.stdout).strip()[:300]
                except (OSError, subprocess.TimeoutExpired):
                    item["validation"] = "unavailable"
        except (OSError, subprocess.TimeoutExpired):
            item["status"] = "unavailable"
    if args.json:
        print(json.dumps(report, ensure_ascii=False))
        return
    print(f"Skill {ROOT}\nIndex {version} sha256={report['indexSHA256']}")
    for item in report["engines"]:
        print(item["source"], item.get("version", "?"), item["status"], item["path"] or "")
        if "validation" in item:
            print(" ", item["example"], item["validation"], item.get("diagnostic", ""))
    print("Installed extensions may be inactive. Validate with the intended engine even for matching versions.")


if __name__ == "__main__":
    main()
