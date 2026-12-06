"""Regenerate figure.lay and its data assets; write a PDF to the requested path."""
import argparse
from pathlib import Path

import numpy as np
import pandas as pd
from laymesh import render_source

HERE = Path(__file__).resolve().parent
TEMPLATE = """page = canvas(name="Replicate summary", size=(90 mm, 72 mm), background="#ffffff")
chart = plot(size=(86 mm, 67 mm), plot_area=box(offset=(16 mm, 7 mm), size=(62 mm, 43 mm)),
             style=plot_style(font_family="DejaVu Sans", font_size=8 pt),
             x=axis(label="Time (min)", range=(0, 20), ticks=[0, 5, 10, 15, 20]),
             y=axis(label="Fraction", range=(0, 1), ticks=[0, 0.5, 1]))
chart.line(x={{time}}, y={{mean}}, marker=circle, color="#0072B2")
chart.errorbar(x={{time}}, y={{mean}}, yerr={{sd}}, color="#0072B2")
panel = page.add(chart, offset=(2 mm, 2 mm))
page.add(text("Mean ± SD, n = 3", font_size=7 pt), target=panel.plot_top_left,
         offset=(2 mm, 1 mm))
"""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="Destination PDF, PNG or SVG")
    args = parser.parse_args()
    records = pd.read_csv(HERE / "replicates.csv")
    repeats = records[["r1", "r2", "r3"]].to_numpy()
    values = {
        "time": records["minute"].to_numpy(),
        "mean": np.mean(repeats, axis=1),
        "sd": np.std(repeats, axis=1, ddof=1),
    }
    render_source(TEMPLATE, namespace=values, base_dir=HERE,
                  save_source="figure.lay", output=args.output.resolve())


if __name__ == "__main__":
    main()
