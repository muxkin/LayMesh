"""Regenerate figure.lay and its data assets; write a PDF to the requested path."""
import argparse
from pathlib import Path

import numpy as np
import pandas as pd
from laymesh import render_source

HERE = Path(__file__).resolve().parent
TEMPLATE = """page = canvas(name="Replicate summary", size=(90 mm, 72 mm), background="#ffffff", font_family="DejaVu Sans")
chart = plot(size=(86 mm, 67 mm), plot_area=box(offset=(16 mm, 7 mm), size=(62 mm, 43 mm)),
             frame=box,
             style=plot_style(font_family="DejaVu Sans", font_size=8 pt,
                              tick_font_size=7 pt, label_font_size=8 pt,
                              grid_color="#e2e8f0", grid_line_width=0.35 pt),
             x=axis(label="Time $t$ (min)", range=(-0.8, 20.8), ticks=[0, 5, 10, 15, 20], grid=major),
             y=axis(label="Fraction $f(t)$", range=(-0.05, 1.08), ticks=[0, 0.2, 0.4, 0.6, 0.8, 1.0], grid=major))
chart.hline(y=0.5, line_color="#94a3b8", line_width=0.5 pt, line_style=dashed)
chart.line(x={{time}}, y={{mean}}, color="#0072B2", line_width=1.1 pt, label="Mean (n = 3)")
chart.errorbar(x={{time}}, y={{mean}}, yerr={{sd}}, color="#162d42", line_width=0.6 pt)
chart.scatter(x={{time}}, y={{mean}}, color="#ffffff", marker=circle, marker_size=3 pt,
              marker_border_color="#162d42", marker_border_width=0.8 pt, label="± 1 SD")
chart.legend(position=bottom_right, font_size=7 pt, background="#ffffff",
             border_color="#dbe4ee", border_width=0.45 pt, padding=1.2 mm)
panel = page.add(chart, offset=(2 mm, 2 mm))
page.add(text("Replicate summary ($n = 3$)", font_size=7 pt, color="#475569"),
         anchor=top_left, target=panel.plot_top_left, offset=(2 mm, 1.6 mm))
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
