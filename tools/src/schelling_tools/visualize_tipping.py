#!/usr/bin/env python3
"""
visualize_tipping.py — Visualization of the Schelling (1971) tipping model.

Draws one phase-plane figure for a `tipping` run, in the terms the paper uses for
Figs. 30-32 (pp.181-186): the capacity line W + B = C, the two reaction curves,
the ranges of the capacity line where whites / blacks are content, the
in-tipping and out-tipping points, the trajectory and its end point.

Reads `tipping_analysis.json`, `capacity_line.csv`, `reaction_curve_{a,b}.csv`
and `trajectory.csv` from the run's artifacts.

    uv run schelling-tools visualize-tipping <run dir>

If the run directory is omitted, the target is the run returned by:
`runvault path --experiment schelling-analytic --latest --subcommand tipping`
"""
from __future__ import annotations

import argparse
import json
import os

import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
from runvault.read import artifacts_dir, figures_dir

from schelling_tools.visualize_bnm import (
    COLOR_B_CURVE,
    COLOR_CAPACITY,
    COLOR_INITIAL,
    COLOR_TRAJECTORY,
    COLOR_W_CURVE,
    load_artifacts,
    resolve_results_dir,
)

OUTPUT_NAME = "tipping_phase_plane.png"


def load_analysis(results_dir: str) -> dict | None:
    """Load tipping_analysis.json ({"capacity_line": ..., "end_state": ...})."""
    path = os.path.join(artifacts_dir(results_dir), "tipping_analysis.json")
    if not os.path.exists(path):
        return None
    with open(path) as f:
        return json.load(f)


def load_capacity_line(results_dir: str) -> pd.DataFrame | None:
    """Load capacity_line.csv (columns b, w, white_content, black_content)."""
    path = os.path.join(artifacts_dir(results_dir), "capacity_line.csv")
    return pd.read_csv(path) if os.path.exists(path) else None


def _line_point(capacity: float, b: float) -> tuple[float, float]:
    """Point (W, B) on the capacity line for a number b of blacks."""
    return capacity - b, b


def _draw_band(ax, capacity: float, segments: list, offset: float, color: str, label: str) -> None:
    """Draw content ranges as thick translucent bands along the capacity line.

    `offset` shifts the band perpendicular to the line (in data units) so that the
    white and black bands stay visible where both groups are content.
    """
    first = True
    for lo, hi in segments:
        bs = np.linspace(lo, hi, 50)
        ws = capacity - bs
        # Perpendicular to W + B = C is the direction (1, 1)/sqrt(2).
        d = offset / np.sqrt(2.0)
        ax.plot(ws + d, bs + d, color=color, linewidth=9, alpha=0.35,
                solid_capstyle="butt", label=label if first else None, zorder=2)
        first = False


def plot_tipping_phase_plane(
    art: dict,
    analysis: dict,
    capacity_line: pd.DataFrame | None,
    output_path: str,
    title: str,
) -> None:
    line = analysis["capacity_line"]
    end = analysis["end_state"]
    capacity = float(line["capacity"])

    w_max = b_max = 100.0
    phase = art.get("phase")
    if phase:
        w_max = phase.get("w_schedule", {}).get("pop_max", w_max)
        b_max = phase.get("b_schedule", {}).get("pop_max", b_max)
    lim_w = max(w_max, capacity) * 1.05
    lim_b = max(b_max, capacity) * 1.05

    fig, ax = plt.subplots(figsize=(8, 7.5))

    # Reaction curves: whites B_W(W) as (W, B); blacks W_B(B) as (W, B).
    if art["reaction_curve_a"] is not None:
        df = art["reaction_curve_a"]
        ax.plot(df["own"], df["max_other"], color=COLOR_W_CURVE, linewidth=1.8,
                label="whites' reaction curve $B_W(W)$", zorder=3)
    if art["reaction_curve_b"] is not None:
        df = art["reaction_curve_b"]
        ax.plot(df["max_other"], df["own"], color=COLOR_B_CURVE, linewidth=1.8,
                label="blacks' reaction curve $W_B(B)$", zorder=3)

    # Capacity line W + B = C: thin over the whole line, dashed over its valid range
    # (W <= W_max and B <= B_max, as sampled in capacity_line.csv).
    ax.plot([capacity, 0.0], [0.0, capacity], color=COLOR_CAPACITY, linestyle=":",
            linewidth=0.8, zorder=1)
    if capacity_line is not None and len(capacity_line) > 0:
        ax.plot(capacity_line["w"], capacity_line["b"], color=COLOR_CAPACITY, linestyle="--",
                linewidth=1.5, label=f"capacity line W + B = {capacity:g}", zorder=2)
    else:
        ax.plot([capacity, 0.0], [0.0, capacity], color=COLOR_CAPACITY, linestyle="--",
                linewidth=1.5, label=f"capacity line W + B = {capacity:g}", zorder=2)

    # Content ranges on the capacity line.
    band = 0.012 * max(lim_w, lim_b)
    _draw_band(ax, capacity, line["white_content_segments"], +band, COLOR_W_CURVE,
               "whites content on the line")
    _draw_band(ax, capacity, line["black_content_segments"], -band, COLOR_B_CURVE,
               "blacks content on the line")

    # In-tipping / out-tipping points.
    if line.get("in_tipping_point") is not None:
        w, b = _line_point(capacity, line["in_tipping_point"])
        label = "in-tipping point"
        if line.get("encloses_all_white"):
            label += " (encloses the all-white point)"
        ax.scatter([w], [b], marker="^", s=150, c=COLOR_B_CURVE, edgecolors="black",
                   linewidths=1.0, zorder=6, label=f"{label}: b = {line['in_tipping_point']:.2f}")
    if line.get("out_tipping_point") is not None:
        w, b = _line_point(capacity, line["out_tipping_point"])
        ax.scatter([w], [b], marker="v", s=150, c=COLOR_W_CURVE, edgecolors="black",
                   linewidths=1.0, zorder=6,
                   label=f"out-tipping point: b = {line['out_tipping_point']:.2f}")
    for lo, hi in line.get("evacuation_stops", []):
        w, b = _line_point(capacity, lo)
        ax.annotate(f"white evacuation stops\nb in [{lo:.1f}, {hi:.1f}]", xy=(w, b),
                    xytext=(w - 0.25 * lim_w, b + 0.12 * lim_b), fontsize=9,
                    arrowprops={"arrowstyle": "->", "color": "#444444"}, zorder=7)

    # Trajectory and end point.
    traj = art["trajectory"]
    if traj is not None and len(traj) > 0:
        ax.plot(traj["a"], traj["b"], color=COLOR_TRAJECTORY, linewidth=2.0,
                label="trajectory", zorder=4)
        ax.scatter([traj["a"].iloc[0]], [traj["b"].iloc[0]], marker="o", s=70,
                   c=COLOR_INITIAL, edgecolors="black", zorder=6, label="start")
    ax.scatter([end["w"]], [end["b"]], marker="*", s=320, c=COLOR_TRAJECTORY,
               edgecolors="black", linewidths=1.0, zorder=7,
               label=f"end: {end['kind'].replace('_', ' ')}"
                     f" ({end['w']:.1f}, {end['b']:.1f})")
    if end["vacant"] >= 0.5:
        ax.annotate(f"vacant {end['vacant']:.1f}", xy=(end["w"], end["b"]),
                    xytext=(8, 10), textcoords="offset points", fontsize=10,
                    fontweight="bold", zorder=8)

    ax.set_xlim(0, lim_w)
    ax.set_ylim(0, lim_b)
    ax.set_xlabel("W (whites in the area)")
    ax.set_ylabel("B (blacks in the area)")
    ax.set_title(title)
    ax.grid(True, alpha=0.3)
    ax.legend(loc="upper right", fontsize=8, framealpha=0.9)
    fig.tight_layout()
    fig.savefig(output_path, dpi=150)
    plt.close(fig)


def _title(art: dict) -> str:
    cfg = art.get("config") or {}
    preset = cfg.get("preset")
    turnover = (cfg.get("config") or {}).get("dynamics", {}).get("turnover", 0.0)
    name = preset if preset else "custom schedules"
    return f"Tipping on the capacity line — {name} (turnover {turnover:g})"


def main(argv: list[str] | None = None) -> None:
    parser = argparse.ArgumentParser(
        prog="schelling-tools visualize-tipping",
        description="Draw the tipping phase plane (capacity line, content ranges, tipping points, trajectory)",
    )
    parser.add_argument("run_dir", nargs="?", default=None,
                        help="Tipping run directory (default: runvault path --latest --subcommand tipping)")
    parser.add_argument("--results_dir", default=None,
                        help="Same as the positional run directory (kept for compatibility)")
    parser.add_argument("--results_root", "--results-root", default="results",
                        help="runvault results root (default: results)")
    parser.add_argument("--output_dir", default=None,
                        help="Figure output directory (default: <experiment>/figures/<run_slug>/)")
    args = parser.parse_args(argv)

    results_dir = resolve_results_dir(
        args.run_dir or args.results_dir, results_root=args.results_root, subcommand="tipping",
    )
    output_dir = args.output_dir or figures_dir(results_dir)
    os.makedirs(output_dir, exist_ok=True)

    print(f"[visualize-tipping] Input: {results_dir}")
    print(f"[visualize-tipping] Output: {output_dir}")

    analysis = load_analysis(results_dir)
    if analysis is None:
        raise SystemExit(
            "[visualize-tipping] tipping_analysis.json not found: "
            "re-run `schelling tipping` (runs made before the capacity-line analysis lack it)"
        )
    art = load_artifacts(results_dir)

    output_path = os.path.join(output_dir, OUTPUT_NAME)
    plot_tipping_phase_plane(art, analysis, load_capacity_line(results_dir), output_path, _title(art))
    print("[visualize-tipping] Generated 1 figure")
    print(f"  - {output_path}")


if __name__ == "__main__":
    main()
