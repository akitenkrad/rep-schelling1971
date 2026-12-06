from __future__ import annotations

import logging
import os
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

os.environ.setdefault("MPLBACKEND", "Agg")
os.environ.setdefault("MPLCONFIGDIR", tempfile.mkdtemp(prefix="schelling-mpl-"))
logging.getLogger("matplotlib.font_manager").setLevel(logging.ERROR)
sys.path.insert(0, str(Path(__file__).parents[1] / "src"))

import matplotlib.pyplot as plt
import pandas as pd
from PIL import Image
from schelling_tools import visualize_tipping


def _run(
    preset: str,
    turnover: float,
    initial: tuple[float, float],
    end: tuple[str, float, float, float],
    *,
    white_segments: list[list[float]] | None = None,
    black_segments: list[list[float]] | None = None,
    evacuation_stops: list[list[float]] | None = None,
    in_point: float | None = 0.0,
    out_point: float | None = 50.0,
) -> dict:
    end_kind, end_a, end_b, vacant = end
    trajectory = pd.DataFrame(
        {
            "t": [0.0, 1.0, 2.0],
            "a": [initial[0], (initial[0] + end_a) / 2.0, end_a],
            "b": [initial[1], (initial[1] + end_b) / 2.0, end_b],
        }
    )
    curve = pd.DataFrame({"own": [0.0, 50.0, 100.0], "max_other": [0.0, 50.0, 0.0]})
    art = {
        "config": {
            "preset": preset,
            "config": {
                "dynamics": {"turnover": turnover},
                "phase": {
                    "capacity": 100.0,
                    "w_schedule": {"pop_max": 100.0},
                    "b_schedule": {"pop_max": 100.0},
                },
            },
        },
        "phase": {
            "capacity": 100.0,
            "w_schedule": {"pop_max": 100.0},
            "b_schedule": {"pop_max": 100.0},
        },
        "reaction_curve_a": curve,
        "reaction_curve_b": curve,
        "trajectory": trajectory,
    }
    analysis = {
        "capacity_line": {
            "capacity": 100.0,
            "white_content_segments": white_segments or [[0.0, 50.0]],
            "black_content_segments": black_segments or [[0.0, 100.0]],
            "in_tipping_point": in_point,
            "encloses_all_white": in_point == 0.0,
            "out_tipping_point": out_point,
            "evacuation_stops": evacuation_stops or [],
            "minority_fills_capacity": True,
        },
        "end_state": {
            "kind": end_kind,
            "w": end_a,
            "b": end_b,
            "vacant": vacant,
            "full": vacant < 0.5,
        },
    }
    capacity_line = pd.DataFrame(
        {"b": [0.0, 50.0, 100.0], "w": [100.0, 50.0, 0.0]}
    )
    return {"art": art, "analysis": analysis, "capacity_line": capacity_line}


def _article_runs() -> dict[str, dict]:
    return {
        "fig30_upper": _run(
            "fig30_upper", 0.02, (100.0, 0.0), ("all_black", 0.0, 100.0, 0.0)
        ),
        "fig30_lower": _run(
            "fig30_lower", 0.02, (85.0, 15.0), ("all_black", 0.0, 100.0, 0.0),
            in_point=12.5,
        ),
        "fig31_middle": _run(
            "fig31_middle", 0.0, (80.0, 20.0), ("all_black", 0.0, 50.0, 50.0)
        ),
        "fig31_lower": _run(
            "fig31_lower", 0.0, (85.0, 15.0), ("mixed", 72.4, 20.0, 7.6)
        ),
        "fig32_no_turnover": _run(
            "fig32", 0.0, (97.0, 3.0), ("mixed", 80.0, 20.0, 0.0),
            white_segments=[[20.0, 34.4]],
            evacuation_stops=[[20.0, 34.4]],
        ),
        "fig32_turnover": _run(
            "fig32", 0.02, (97.0, 3.0), ("all_black", 0.0, 100.0, 0.0),
            white_segments=[[20.0, 34.4]],
            evacuation_stops=[[20.0, 34.4]],
        ),
    }


class VisualizeTippingStyleTest(unittest.TestCase):
    def tearDown(self) -> None:
        plt.close("all")

    def test_style_option_is_opt_in(self) -> None:
        default_args = visualize_tipping.parse_args([])
        self.assertEqual(default_args.style, "default")

        zenn_args = visualize_tipping.parse_args(
            [
                "--style",
                "zenn-ja",
                "--fig30-upper-run",
                "upper",
                "--fig30-lower-run",
                "lower",
                "--fig31-middle-run",
                "middle",
                "--fig31-lower-run",
                "lower31",
                "--fig32-no-turnover-run",
                "static32",
                "--fig32-turnover-run",
                "turnover32",
            ]
        )
        self.assertEqual(zenn_args.style, "zenn-ja")
        self.assertEqual(zenn_args.fig32_turnover_run, "turnover32")

    def test_japanese_font_selects_the_first_available_fallback(self) -> None:
        with mock.patch.object(
            visualize_tipping.font_manager,
            "findfont",
            side_effect=[ValueError("missing"), "/fonts/noto-sans-cjk-jp.otf"],
        ) as findfont:
            selected = visualize_tipping._select_zenn_font()

        self.assertEqual(selected, "Noto Sans CJK JP")
        self.assertEqual(
            [call.args for call in findfont.call_args_list],
            [("Hiragino Sans",), ("Noto Sans CJK JP",)],
        )

    def test_default_phase_plot_stays_english_and_blue_red(self) -> None:
        run = _article_runs()["fig30_upper"]
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(
            visualize_tipping.plt, "close"
        ):
            visualize_tipping.plot_tipping_phase_plane(
                run["art"],
                run["analysis"],
                run["capacity_line"],
                str(Path(tmp) / "default.png"),
                "Default title",
            )
            ax = plt.gcf().axes[0]
            self.assertEqual(ax.get_xlabel(), "W (whites in the area)")
            self.assertEqual(ax.get_ylabel(), "B (blacks in the area)")
            self.assertEqual(ax.lines[0].get_color(), "#1f77b4")
            self.assertEqual(ax.lines[1].get_color(), "#d62728")

    def test_zenn_style_writes_four_japanese_article_figures(self) -> None:
        self.assertEqual(visualize_tipping.ZENN_COLOR_BG, "#fcfbf8")
        self.assertEqual(visualize_tipping.ZENN_COLOR_A, "#d94f30")
        self.assertEqual(visualize_tipping.ZENN_COLOR_B, "#2b2926")
        self.assertEqual(visualize_tipping.ZENN_COLOR_A_BAND, "#f6e3dd")
        self.assertEqual(visualize_tipping.ZENN_COLOR_B_BAND, "#e4dfd4")

        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(
            visualize_tipping.plt, "close"
        ):
            visualize_tipping.plot_zenn_article_figures(_article_runs(), tmp)

            expected_sizes = {
                "fig30_phase.png": (2400, 960),
                "fig31_phase.png": (2400, 960),
                "fig32_phase.png": (2400, 960),
                "fig32_timeseries.png": (1650, 600),
            }
            for filename, expected_size in expected_sizes.items():
                path = Path(tmp) / filename
                self.assertTrue(path.exists(), filename)
                with Image.open(path) as image:
                    self.assertEqual(image.size, expected_size)

            figures = [plt.figure(number) for number in plt.get_fignums()]
            self.assertEqual(len(figures), 4)

            for figure in figures:
                self.assertEqual(figure.get_facecolor()[:3], (252 / 255, 251 / 255, 248 / 255))
                for ax in figure.axes:
                    self.assertEqual(ax.get_facecolor()[:3], (252 / 255, 251 / 255, 248 / 255))
                    self.assertEqual(ax.xaxis.label.get_fontfamily()[0], "Hiragino Sans")

            phase_axes = figures[0].axes
            self.assertEqual(
                [ax.get_title() for ax in phase_axes],
                ["Fig. 30 上 (住み替え率 0.02)", "Fig. 30 下 (住み替え率 0.02)"],
            )
            self.assertEqual(phase_axes[0].get_xlabel(), "集団 A の人数")
            self.assertEqual(phase_axes[0].get_ylabel(), "集団 B の人数")
            labels = [text.get_text() for text in phase_axes[0].get_legend().get_texts()]
            self.assertIn("集団 A の反応曲線 $B_A(A)$", labels)
            self.assertIn("集団 B の反応曲線 $A_B(B)$", labels)
            self.assertIn("容量線 A + B = 100", labels)
            self.assertIn("容量線上で集団 A が満足", labels)
            self.assertIn("容量線上で集団 B が満足", labels)
            a_band = next(
                line
                for line in phase_axes[0].lines
                if line.get_label() == "容量線上で集団 A が満足"
            )
            self.assertGreaterEqual(a_band.get_alpha(), 0.95)
            self.assertTrue(
                any(
                    line.get_color() == visualize_tipping.ZENN_COLOR_A
                    and line.get_alpha() == 0.4
                    for line in phase_axes[0].lines
                ),
                "the Group A content band needs a thin vermilion edge",
            )
            legend_anchor = phase_axes[0].get_legend().get_bbox_to_anchor().transformed(
                phase_axes[0].transAxes.inverted()
            )
            self.assertLess(legend_anchor.y0, 0.0)

            for ax in figures[2].axes:
                note = next(
                    text
                    for text in ax.texts
                    if text.get_text().startswith("集団 A の退出が止まる")
                )
                self.assertEqual(note.get_position(), (8.0, 45.0))
                self.assertAlmostEqual(note.xy[0], 72.8)
                self.assertAlmostEqual(note.xy[1], 27.2)
                self.assertTrue(note.get_path_effects())

            time_axes = figures[3].axes
            self.assertEqual(time_axes[0].get_xlabel(), "時刻 t")
            self.assertEqual(time_axes[0].get_ylabel(), "人数")
            left_note = next(
                text
                for text in time_axes[0].texts
                if text.get_text() == "out-tipping 点 b = 50"
            )
            self.assertEqual(left_note.get_position(), (2.0, 53.0))
            out_tipping_line = next(
                line
                for line in time_axes[0].lines
                if line.get_label() == "_out_tipping_reference"
            )
            self.assertEqual(out_tipping_line.get_color(), visualize_tipping.ZENN_COLOR_MUTED)
            self.assertEqual(out_tipping_line.get_linestyle(), ":")
            self.assertEqual(list(out_tipping_line.get_ydata()), [50.0, 50.0])

            right_note = next(
                text
                for text in time_axes[1].texts
                if text.get_text().startswith("集団 A が満足:")
            )
            self.assertEqual(right_note.get_position(), (29.0, 27.0))
            self.assertEqual(right_note.get_text(), "集団 A が満足:\nb ∈ [20, 34.4]")
            self.assertEqual(right_note.get_horizontalalignment(), "right")
            figures[3].canvas.draw()
            note_box = right_note.get_window_extent().transformed(
                time_axes[1].transData.inverted()
            )
            self.assertGreaterEqual(note_box.x0, 20.5)
            self.assertLessEqual(note_box.x1, 30.0)
            self.assertEqual(time_axes[1].patches[0].get_facecolor()[:3], (246 / 255, 227 / 255, 221 / 255))

    def test_article_run_validation_rejects_the_wrong_initial_state(self) -> None:
        runs = _article_runs()
        visualize_tipping.validate_zenn_article_runs(runs)

        runs["fig30_lower"]["art"]["trajectory"].loc[0, ["a", "b"]] = [100.0, 0.0]
        with self.assertRaisesRegex(ValueError, "fig30_lower.*85.*15"):
            visualize_tipping.validate_zenn_article_runs(runs)


if __name__ == "__main__":
    unittest.main()
