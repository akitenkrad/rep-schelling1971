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

import matplotlib as mpl
import matplotlib.patheffects as path_effects
import matplotlib.pyplot as plt
import numpy as np
import pandas as pd
from matplotlib import font_manager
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

# Zenn article style. These values are intentionally local to this module so that
# the default Tipping figure and the BNM figures retain their existing colors.
ZENN_COLOR_BG = "#fcfbf8"
ZENN_COLOR_TEXT = "#2b2926"
ZENN_COLOR_MUTED = "#8a8579"
ZENN_COLOR_GRID = "#d8d3c8"
ZENN_COLOR_A = "#d94f30"
ZENN_COLOR_B = "#2b2926"
ZENN_COLOR_A_BAND = "#f6e3dd"
ZENN_COLOR_B_BAND = "#e4dfd4"
ZENN_FONT_FAMILY = [
    "Hiragino Sans",
    "Noto Sans CJK JP",
    "Noto Sans JP",
    "Yu Gothic",
    "IPAGothic",
    "DejaVu Sans",
]

ZENN_OUTPUT_NAMES = (
    "fig30_phase.png",
    "fig31_phase.png",
    "fig32_phase.png",
    "fig32_timeseries.png",
)

_ZENN_RUN_OPTIONS = {
    "fig30_upper": "fig30_upper_run",
    "fig30_lower": "fig30_lower_run",
    "fig31_middle": "fig31_middle_run",
    "fig31_lower": "fig31_lower_run",
    "fig32_no_turnover": "fig32_no_turnover_run",
    "fig32_turnover": "fig32_turnover_run",
}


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


def _select_zenn_font() -> str:
    """Return the first installed Japanese-capable font in preference order."""
    for family in ZENN_FONT_FAMILY:
        try:
            font_manager.findfont(family, fallback_to_default=False)
        except ValueError:
            continue
        return family
    return "DejaVu Sans"


def _zenn_rc() -> dict:
    return {
        "font.family": [_select_zenn_font()],
        "axes.facecolor": ZENN_COLOR_BG,
        "axes.edgecolor": ZENN_COLOR_TEXT,
        "axes.labelcolor": ZENN_COLOR_TEXT,
        "axes.titlecolor": ZENN_COLOR_TEXT,
        "figure.facecolor": ZENN_COLOR_BG,
        "grid.color": ZENN_COLOR_GRID,
        "text.color": ZENN_COLOR_TEXT,
        "xtick.color": ZENN_COLOR_TEXT,
        "ytick.color": ZENN_COLOR_TEXT,
        "savefig.facecolor": ZENN_COLOR_BG,
    }


def _zenn_number(value: float) -> str:
    """Format a capacity or population without an unnecessary decimal part."""
    return f"{value:g}"


def _end_kind_ja(kind: str) -> str:
    return {
        "all_white": "全員が集団 A",
        "all_black": "全員が集団 B",
        "all_a": "全員が集団 A",
        "all_b": "全員が集団 B",
        "mixed": "混合",
        "empty": "空",
        "vacant": "空き家",
    }.get(kind, kind.replace("_", " "))


def _zenn_band(
    ax,
    capacity: float,
    segments: list,
    offset: float,
    color: str,
    label: str,
    edge_color: str | None = None,
) -> None:
    first = True
    for lo, hi in segments:
        bs = np.linspace(lo, hi, 80)
        ws = capacity - bs
        d = offset / np.sqrt(2.0)
        ax.plot(
            ws + d,
            bs + d,
            color=color,
            linewidth=10,
            alpha=0.96,
            solid_capstyle="butt",
            label=label if first else None,
            zorder=2,
        )
        if edge_color is not None:
            ax.plot(
                ws + d,
                bs + d,
                color=edge_color,
                linewidth=1.2,
                alpha=0.4,
                solid_capstyle="butt",
                label="_nolegend_",
                zorder=2.1,
            )
        first = False


def _plot_zenn_phase_panel(ax, run: dict, title: str) -> None:
    art = run["art"]
    analysis = run["analysis"]
    capacity_line = run.get("capacity_line")
    line = analysis["capacity_line"]
    end = analysis["end_state"]
    capacity = float(line["capacity"])

    phase = art.get("phase") or {}
    a_max = float(phase.get("w_schedule", {}).get("pop_max", 100.0))
    b_max = float(phase.get("b_schedule", {}).get("pop_max", 100.0))
    limit = 1.05 * max(a_max, b_max, capacity)

    if art["reaction_curve_a"] is not None:
        df = art["reaction_curve_a"]
        ax.plot(
            df["own"],
            df["max_other"],
            color=ZENN_COLOR_A,
            linewidth=2.2,
            label="集団 A の反応曲線 $B_A(A)$",
            zorder=3,
        )
    if art["reaction_curve_b"] is not None:
        df = art["reaction_curve_b"]
        ax.plot(
            df["max_other"],
            df["own"],
            color=ZENN_COLOR_B,
            linewidth=2.2,
            label="集団 B の反応曲線 $A_B(B)$",
            zorder=3,
        )

    if capacity_line is not None and len(capacity_line) > 0:
        capacity_a = capacity_line["w"]
        capacity_b = capacity_line["b"]
    else:
        capacity_a = [capacity, 0.0]
        capacity_b = [0.0, capacity]
    ax.plot(
        capacity_a,
        capacity_b,
        color=ZENN_COLOR_MUTED,
        linestyle="--",
        linewidth=1.6,
        label=f"容量線 A + B = {_zenn_number(capacity)}",
        zorder=1,
    )

    band_offset = 0.012 * limit
    _zenn_band(
        ax,
        capacity,
        line["white_content_segments"],
        +band_offset,
        ZENN_COLOR_A_BAND,
        "容量線上で集団 A が満足",
        edge_color=ZENN_COLOR_A,
    )
    _zenn_band(
        ax,
        capacity,
        line["black_content_segments"],
        -band_offset,
        ZENN_COLOR_B_BAND,
        "容量線上で集団 B が満足",
    )

    in_point = line.get("in_tipping_point")
    if in_point is not None:
        a, b = _line_point(capacity, in_point)
        ax.scatter(
            [a],
            [b],
            marker="^",
            s=135,
            c=ZENN_COLOR_B,
            edgecolors=ZENN_COLOR_BG,
            linewidths=1.2,
            zorder=6,
            label=f"in-tipping 点: b = {in_point:.2f}",
        )
    out_point = line.get("out_tipping_point")
    if out_point is not None:
        a, b = _line_point(capacity, out_point)
        ax.scatter(
            [a],
            [b],
            marker="v",
            s=135,
            c=ZENN_COLOR_A,
            edgecolors=ZENN_COLOR_BG,
            linewidths=1.2,
            zorder=6,
            label=f"out-tipping 点: b = {out_point:.2f}",
        )

    trajectory = art["trajectory"]
    if trajectory is not None and len(trajectory) > 0:
        ax.plot(
            trajectory["a"],
            trajectory["b"],
            color=ZENN_COLOR_MUTED,
            linewidth=2.8,
            label="軌道",
            zorder=4,
        )
        initial_a = float(trajectory["a"].iloc[0])
        initial_b = float(trajectory["b"].iloc[0])
        ax.scatter(
            [initial_a],
            [initial_b],
            marker="o",
            s=78,
            facecolors=ZENN_COLOR_BG,
            edgecolors=ZENN_COLOR_TEXT,
            linewidths=1.6,
            zorder=7,
            label=f"開始 ({initial_a:.1f}, {initial_b:.1f})",
        )

    end_color = ZENN_COLOR_A if end["kind"] in {"all_white", "all_a"} else ZENN_COLOR_B
    end_label = (
        f"終了: {_end_kind_ja(end['kind'])} "
        f"({end['w']:.1f}, {end['b']:.1f})"
    )
    if float(end.get("vacant", 0.0)) >= 0.5:
        end_label += f"，空き家 {end['vacant']:.1f} 戸"
    ax.scatter(
        [end["w"]],
        [end["b"]],
        marker="X",
        s=185,
        c=end_color,
        edgecolors=ZENN_COLOR_BG,
        linewidths=1.2,
        zorder=8,
        label=end_label,
    )

    for lo, hi in line.get("evacuation_stops", []):
        midpoint = (lo + hi) / 2.0
        a, b = _line_point(capacity, midpoint)
        ax.annotate(
            f"集団 A の退出が止まる\nb ∈ [{lo:.1f}, {hi:.1f}]",
            xy=(a, b),
            xytext=(8.0, 45.0),
            textcoords="data",
            ha="left",
            va="center",
            fontsize=9,
            path_effects=[
                path_effects.Stroke(linewidth=4.0, foreground=ZENN_COLOR_BG),
                path_effects.Normal(),
            ],
            arrowprops={
                "arrowstyle": "->",
                "color": ZENN_COLOR_MUTED,
                "connectionstyle": "arc3,rad=-0.08",
            },
            zorder=9,
        )

    ax.set_xlim(0.0, limit)
    ax.set_ylim(0.0, limit)
    ax.set_xlabel("集団 A の人数")
    ax.set_ylabel("集団 B の人数")
    ax.set_title(title, fontsize=14, pad=10)
    ax.grid(True, linewidth=0.8, alpha=0.75)
    ax.legend(
        loc="upper center",
        bbox_to_anchor=(0.5, -0.16),
        fontsize=8.5,
        frameon=False,
        ncol=2,
        handlelength=2.8,
        columnspacing=1.2,
    )


def _plot_zenn_phase_pair(
    left: dict,
    right: dict,
    titles: tuple[str, str],
    output_path: str,
) -> None:
    with mpl.rc_context(_zenn_rc()):
        fig, axes = plt.subplots(1, 2, figsize=(16, 6.4), dpi=150)
        _plot_zenn_phase_panel(axes[0], left, titles[0])
        _plot_zenn_phase_panel(axes[1], right, titles[1])
        fig.subplots_adjust(left=0.07, right=0.98, top=0.90, bottom=0.27, wspace=0.24)
        fig.savefig(output_path, dpi=150)
        plt.close(fig)


def _plot_zenn_timeseries_panel(
    ax,
    run: dict,
    title: str,
    *,
    note: str,
    note_xy: tuple[float, float],
    note_ha: str = "left",
    satisfied_segment: tuple[float, float] | None = None,
    reference_y: float | None = None,
) -> None:
    trajectory = run["art"]["trajectory"]
    if satisfied_segment is not None:
        lo, hi = satisfied_segment
        ax.axhspan(lo, hi, color=ZENN_COLOR_A_BAND, alpha=0.9, zorder=0)
    if reference_y is not None:
        ax.axhline(
            reference_y,
            color=ZENN_COLOR_MUTED,
            linestyle=":",
            linewidth=1.5,
            label="_out_tipping_reference",
            zorder=1,
        )
    ax.plot(
        trajectory["t"],
        trajectory["a"],
        color=ZENN_COLOR_A,
        linewidth=2.4,
        label="集団 A",
        zorder=2,
    )
    ax.plot(
        trajectory["t"],
        trajectory["b"],
        color=ZENN_COLOR_B,
        linewidth=2.4,
        label="集団 B",
        zorder=2,
    )
    ax.text(
        note_xy[0],
        note_xy[1],
        note,
        transform=ax.transData,
        ha=note_ha,
        va="bottom",
        fontsize=10,
        color=ZENN_COLOR_TEXT,
    )
    ax.set_xlabel("時刻 t")
    ax.set_ylabel("人数")
    ax.set_ylim(0.0, 105.0)
    ax.set_title(title, fontsize=13, pad=8)
    ax.grid(True, linewidth=0.8, alpha=0.75)
    ax.legend(
        loc="upper center",
        bbox_to_anchor=(0.5, -0.2),
        ncol=2,
        frameon=False,
    )


def _plot_zenn_timeseries(left: dict, right: dict, output_path: str) -> None:
    white_segments = right["analysis"]["capacity_line"]["white_content_segments"]
    satisfied_segment = tuple(white_segments[0]) if white_segments else None
    if satisfied_segment is None:
        raise ValueError("fig32_turnover has no content range for Group A")
    lo, hi = satisfied_segment

    with mpl.rc_context(_zenn_rc()):
        fig, axes = plt.subplots(1, 2, figsize=(11, 4), dpi=150)
        _plot_zenn_timeseries_panel(
            axes[0],
            left,
            "Fig. 30 上 (住み替え率 0.02)",
            note="out-tipping 点 b = 50",
            note_xy=(2.0, 53.0),
            reference_y=50.0,
        )
        _plot_zenn_timeseries_panel(
            axes[1],
            right,
            "Fig. 32 (住み替え率 0.02)",
            note=f"集団 A が満足:\nb ∈ [{lo:.0f}, {hi:.1f}]",
            note_xy=(29.0, 27.0),
            note_ha="right",
            satisfied_segment=satisfied_segment,
        )
        fig.subplots_adjust(left=0.08, right=0.98, top=0.87, bottom=0.28, wspace=0.25)
        fig.savefig(output_path, dpi=150)
        plt.close(fig)


def validate_zenn_article_runs(runs: dict[str, dict]) -> None:
    """Reject accidentally mixed runs before producing the article figures."""
    expected = {
        "fig30_upper": ("fig30_upper", 0.02),
        "fig30_lower": ("fig30_lower", 0.02),
        "fig31_middle": ("fig31_middle", 0.0),
        "fig31_lower": ("fig31_lower", 0.0),
        "fig32_no_turnover": ("fig32", 0.0),
        "fig32_turnover": ("fig32", 0.02),
    }
    missing = [key for key in expected if key not in runs]
    if missing:
        raise ValueError(f"missing Zenn article runs: {', '.join(missing)}")

    for key, (expected_preset, expected_turnover) in expected.items():
        art = runs[key]["art"]
        config = art.get("config") or {}
        preset = config.get("preset")
        turnover = float(
            (config.get("config") or {}).get("dynamics", {}).get("turnover", 0.0)
        )
        if preset != expected_preset or not np.isclose(turnover, expected_turnover):
            raise ValueError(
                f"{key}: expected preset {expected_preset} with turnover "
                f"{expected_turnover:g}, got preset {preset} with turnover {turnover:g}"
            )

    lower_trajectory = runs["fig30_lower"]["art"]["trajectory"]
    lower_initial = (
        float(lower_trajectory["a"].iloc[0]),
        float(lower_trajectory["b"].iloc[0]),
    )
    if not np.allclose(lower_initial, (85.0, 15.0), atol=0.05):
        raise ValueError(
            "fig30_lower must start at (85, 15); "
            f"the selected run starts at ({lower_initial[0]:g}, {lower_initial[1]:g})"
        )


def plot_zenn_article_figures(runs: dict[str, dict], output_dir: str) -> list[str]:
    """Render the four two-panel figures used in the Japanese Zenn article."""
    validate_zenn_article_runs(runs)
    os.makedirs(output_dir, exist_ok=True)
    outputs = [os.path.join(output_dir, name) for name in ZENN_OUTPUT_NAMES]

    _plot_zenn_phase_pair(
        runs["fig30_upper"],
        runs["fig30_lower"],
        ("Fig. 30 上 (住み替え率 0.02)", "Fig. 30 下 (住み替え率 0.02)"),
        outputs[0],
    )
    _plot_zenn_phase_pair(
        runs["fig31_middle"],
        runs["fig31_lower"],
        ("Fig. 31 中 (住み替え無し)", "Fig. 31 下 (住み替え無し)"),
        outputs[1],
    )
    _plot_zenn_phase_pair(
        runs["fig32_no_turnover"],
        runs["fig32_turnover"],
        ("Fig. 32 (住み替え無し)", "Fig. 32 (住み替え率 0.02)"),
        outputs[2],
    )
    _plot_zenn_timeseries(
        runs["fig30_upper"], runs["fig32_turnover"], outputs[3]
    )
    return outputs


def _load_zenn_run(results_dir: str) -> dict:
    analysis = load_analysis(results_dir)
    if analysis is None:
        raise ValueError(f"tipping_analysis.json not found in {results_dir}")
    return {
        "art": load_artifacts(results_dir),
        "analysis": analysis,
        "capacity_line": load_capacity_line(results_dir),
    }


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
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
    parser.add_argument("--output_dir", "--output-dir", default=None,
                        help="Figure output directory (default: <experiment>/figures/<run_slug>/)")
    parser.add_argument(
        "--style",
        choices=("default", "zenn-ja"),
        default="default",
        help="Figure style: default keeps the English single-run figure; zenn-ja builds the four Japanese article figures",
    )
    parser.add_argument("--fig30-upper-run", dest="fig30_upper_run")
    parser.add_argument("--fig30-lower-run", dest="fig30_lower_run")
    parser.add_argument("--fig31-middle-run", dest="fig31_middle_run")
    parser.add_argument("--fig31-lower-run", dest="fig31_lower_run")
    parser.add_argument("--fig32-no-turnover-run", dest="fig32_no_turnover_run")
    parser.add_argument("--fig32-turnover-run", dest="fig32_turnover_run")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> None:
    args = parse_args(argv)

    if args.style == "zenn-ja":
        paths = {key: getattr(args, attr) for key, attr in _ZENN_RUN_OPTIONS.items()}
        missing = [key for key, path in paths.items() if path is None]
        if missing:
            raise SystemExit(
                "[visualize-tipping] --style zenn-ja requires explicit run directories: "
                + ", ".join(missing)
            )
        output_dir = args.output_dir or "results/figures/zenn_hd62lzdbixrjkx"
        print("[visualize-tipping] Style: zenn-ja")
        for key, path in paths.items():
            print(f"[visualize-tipping] Input ({key}): {path}")
        print(f"[visualize-tipping] Output: {output_dir}")
        outputs = plot_zenn_article_figures(
            {key: _load_zenn_run(path) for key, path in paths.items()}, output_dir
        )
        print(f"[visualize-tipping] Generated {len(outputs)} figures")
        for output_path in outputs:
            print(f"  - {output_path}")
        return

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
