"""Offline search regression suite. Pass --binary to compile the examples too."""
import argparse
import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("lookup_api", root / "scripts/lookup_api.py")
api = importlib.util.module_from_spec(spec)
spec.loader.exec_module(api)


def validate(binary, path):
    subprocess.run([binary, "validate", str(path), "--warnings", "show"], check=True,
                   stdout=subprocess.DEVNULL)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary")
    args = parser.parse_args()
    data = api.load_index()
    topics = json.loads((root / "references/topics.json").read_text(encoding="utf-8"))
    available = {name for _, name, _ in api.entries(data)}
    queries = 0
    for topic in topics:
        for target in topic["targets"]:
            assert target in available, target
        for stem in topic.get("examples", []):
            assert (root / "examples" / (stem + ".lay")).is_file(), stem
        for alias in topic["aliases"]:
            hits, found = api.lookup(data, topics, alias, search=True)
            assert found == topic and set(topic["targets"]) <= {n for _, n, _ in hits[:12]}, alias
            queries += 1
    assert queries >= 50
    for query, expected in [
        ("grid", "axis.grid"), ("网格", "axis.grid"), ("grid_line_width", "plot_style.grid_line_width"),
        ("grid-line-width", "grid-line-width"), ("axis.grid", "axis.grid"),
        ("plot.errorbar.yerr", "plot.errorbar.yerr"), ("axis", "axis"), ("plot.bar", "plot.bar"),
        ("xlim", "axis.range"), ("误差棒", "plot.errorbar"), ("图例位置", "plot.legend"),
        ("显示主刻度网格", "axis.grid"), ("grid line width", "plot_style.grid_line_width"),
    ]:
        hits, _ = api.lookup(data, topics, query)
        assert hits and hits[0][1] == expected, (query, hits[:1])
    tool = [sys.executable, "-I", "-S", "-X", "utf8", str(root / "scripts/lookup_api.py")]
    brief = json.loads(subprocess.check_output(tool + ["--json", "--brief", "--limit", "1", "网格"]))
    assert len(brief["results"]) == 1
    first = brief["results"][0]
    assert first["owner"] == "axis" and first["values"] == ["none", "major", "both"]
    assert first["default"] == "none" and "usage" not in brief
    full = json.loads(subprocess.check_output(tool + ["--json", "--examples", "plot.errorbar.yerr"]))
    assert "chart.errorbar(" in full["sources"]["examples/bars.lay"]
    assert api.lookup(data, topics, "group")[1] is None
    if args.binary:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "example.lay"
            for topic in topics:
                usage = topic.get("usage")
                if not usage:
                    continue
                plot = "plot(size=(85mm,62mm))"
                if usage.startswith("axis("):
                    plot = f"plot(size=(85mm,62mm), x={usage})"
                elif usage.startswith("plot("):
                    plot = usage
                extra = "" if usage.startswith(("axis(", "plot(")) else usage
                path.write_text(f"page=canvas(size=(85mm,62mm))\nchart={plot}\n"
                                'chart.line(x=[1,2], y=[1,2], label="Series")\n'
                                f"{extra}\npage.add(chart)\n", encoding="utf-8")
                validate(args.binary, path)
            for path in sorted((root / "examples").glob("*.lay")):
                validate(args.binary, path)
    print(f"Checked {queries} topic aliases and direct lookups")


if __name__ == "__main__":
    main()
