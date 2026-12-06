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
import numpy as np
import pandas as pd
from PIL import Image
from schelling_tools import visualize, visualize_sweep


def _metrics() -> pd.DataFrame:
    return pd.DataFrame(
        {
            "step": [0, 1],
            "avg_same_ratio": [0.4, 0.7],
            "avg_same_ratio_a": [0.3, 0.8],
            "avg_same_ratio_b": [0.5, 0.6],
            "pct_no_opposite": [10.0, 40.0],
        }
    )


def _gif_frame_durations_ms(path: Path) -> list[int]:
    durations = []
    with Image.open(path) as image:
        for frame in range(image.n_frames):
            image.seek(frame)
            durations.append(int(image.info["duration"]))
    return durations


def _assert_final_png_matches_gif(
    testcase: unittest.TestCase, gif_path: Path, png_path: Path
) -> None:
    with Image.open(gif_path) as gif:
        gif.seek(gif.n_frames - 1)
        gif_final = np.asarray(gif.convert("RGB"), dtype=np.int16)
    with Image.open(png_path) as png:
        png_final = np.asarray(png.convert("RGB"), dtype=np.int16)
    testcase.assertEqual(gif_final.shape, png_final.shape)
    testcase.assertLess(float(np.abs(gif_final - png_final).mean()), 5.0)


def _content_row_bounds(path: Path) -> tuple[int, int, int]:
    """Return the first/last rows that differ visibly from the figure background."""
    with Image.open(path) as image:
        pixels = np.asarray(image.convert("RGB"), dtype=np.int16)
    background = np.array([252, 251, 248], dtype=np.int16)
    visible = np.max(np.abs(pixels - background), axis=2) > 2
    rows = np.flatnonzero(visible.any(axis=1))
    return int(rows[0]), int(rows[-1]), int(pixels.shape[0])


class VisualizeAnimationTest(unittest.TestCase):
    def test_zenn_palette_and_japanese_font_are_configured(self) -> None:
        self.assertEqual(visualize.COLOR_BG, "#fcfbf8")
        self.assertEqual(visualize.COLOR_TEXT, "#2b2926")
        self.assertEqual(visualize.COLOR_MUTED, "#8a8579")
        self.assertEqual(visualize.COLOR_GRID, "#d8d3c8")
        self.assertEqual(visualize.COLOR_A, "#d94f30")
        self.assertEqual(visualize.COLOR_B, "#2b2926")
        self.assertEqual(visualize.COLOR_EMPTY, "#fcfbf8")
        self.assertEqual(plt.rcParams["font.family"][0], "Hiragino Sans")
        self.assertIn("Noto Sans CJK JP", plt.rcParams["font.family"])

    def test_animation_options_keep_old_timing_by_default(self) -> None:
        args = visualize.parse_args([])
        self.assertEqual(args.fps, 5)
        self.assertIsNone(args.frame_ms)
        self.assertEqual(args.hold_last_ms, 0)

        args = visualize.parse_args(["--frame-ms", "800", "--hold-last-ms", "3000"])
        self.assertEqual(args.frame_ms, 800)
        self.assertEqual(args.hold_last_ms, 3000)

    def test_hold_time_is_total_time_spent_on_the_final_frame(self) -> None:
        default_frames, default_duration_ms = visualize.animation_timing(
            2, fps=5, frame_ms=None, hold_last_ms=0
        )
        self.assertEqual(default_duration_ms, 200)
        self.assertEqual(default_frames, [0, 1])

        frames, duration_ms = visualize.animation_timing(
            2, fps=5, frame_ms=800, hold_last_ms=3000
        )
        self.assertEqual(duration_ms, 800)
        self.assertEqual(frames, [0, 1])

    def test_direct_labels_are_separated_when_series_end_together(self) -> None:
        mean_y, no_opposite_y = visualize._direct_label_y_positions(100.0, 100.0)
        self.assertEqual(mean_y, 100.0)
        self.assertEqual(no_opposite_y, 95.0)

        mean_y, no_opposite_y = visualize._direct_label_y_positions(79.2, 39.7)
        self.assertEqual(mean_y, 79.2)
        self.assertEqual(no_opposite_y, 39.7)

    def test_direct_labels_at_hundred_percent_stay_inside_the_figure(self) -> None:
        matrices = [
            np.array([[0, 1], [2, 0]], dtype=np.int8),
            np.array([[1, 1], [2, 0]], dtype=np.int8),
        ]
        metrics = _metrics()
        metrics.loc[1, ["avg_same_ratio", "pct_no_opposite"]] = [1.0, 100.0]

        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(
            visualize.plt, "close"
        ):
            visualize.save_animation(
                matrices,
                [0, 1],
                metrics,
                str(Path(tmp) / "animation.gif"),
                frame_ms=800,
                hold_last_ms=3000,
            )

            fig = plt.gcf()
            fig.canvas.draw()
            renderer = fig.canvas.get_renderer()
            for text in fig.axes[1].texts:
                bounds = text.get_window_extent(renderer)
                self.assertGreaterEqual(bounds.y0, fig.bbox.y0)
                self.assertLessEqual(bounds.y1, fig.bbox.y1)
            plt.close(fig)

    def test_animation_has_japanese_two_series_layout_and_final_png(self) -> None:
        matrices = [
            np.array([[0, 1], [2, 0]], dtype=np.int8),
            np.array([[1, 1], [2, 0]], dtype=np.int8),
        ]
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(
            visualize.plt, "close"
        ):
            gif_path = Path(tmp) / "animation.gif"
            visualize.save_animation(
                matrices,
                [0, 1],
                _metrics(),
                str(gif_path),
                frame_ms=800,
                hold_last_ms=3000,
            )

            self.assertTrue(gif_path.exists())
            final_path = Path(tmp) / "final.png"
            self.assertTrue(final_path.exists())
            self.assertEqual(_gif_frame_durations_ms(gif_path), [800, 3000])
            _assert_final_png_matches_gif(self, gif_path, final_path)

            fig = plt.gcf()
            ax_grid, ax_metrics = fig.axes[:2]
            self.assertEqual(ax_grid.get_title(), "ステップ 1")
            legend = ax_grid.get_legend()
            self.assertIsNotNone(legend)
            self.assertEqual(
                [text.get_text() for text in legend.get_texts()],
                ["集団 A", "集団 B", "空セル"],
            )
            legend_anchor = legend.get_bbox_to_anchor().transformed(
                ax_grid.transAxes.inverted()
            )
            self.assertLess(legend_anchor.y0, 0)

            self.assertEqual(ax_metrics.get_xlabel(), "ステップ")
            self.assertEqual(ax_metrics.get_ylabel(), "割合 (%)")
            self.assertEqual(ax_metrics.get_xlim(), (0.0, 1.5))
            self.assertEqual(ax_metrics.get_ylim(), (0.0, 100.0))
            self.assertIsNone(ax_metrics.get_legend())
            series = [line for line in ax_metrics.lines if len(line.get_ydata()) > 1]
            self.assertEqual(len(series), 2)
            self.assertEqual(series[0].get_color(), "#2b2926")
            self.assertEqual(series[0].get_linestyle(), "-")
            self.assertEqual(series[1].get_color(), "#8a8579")
            self.assertEqual(series[1].get_linestyle(), ":")
            self.assertEqual(
                {text.get_text() for text in ax_metrics.texts},
                {"平均同色比率", "異色近傍なしの割合"},
            )

            fig.canvas.draw()
            renderer = fig.canvas.get_renderer()
            line_end_x = ax_metrics.transData.transform((1.0, 0.0))[0]
            self.assertLessEqual(
                ax_grid.title.get_window_extent(renderer).y1,
                fig.bbox.y1,
            )
            for text in ax_metrics.texts:
                bounds = text.get_window_extent(renderer)
                self.assertGreater(bounds.x0, line_end_x)
                self.assertLessEqual(bounds.x1, fig.bbox.x1)

            first_row, last_row, height = _content_row_bounds(final_path)
            self.assertGreater(first_row, 0, "the grid title touches the top image edge")
            self.assertLessEqual(
                height - 1 - last_row,
                24,
                "too much blank space remains below the legend",
            )
            plt.close(fig)


class VisualizeSweepAnimationTest(unittest.TestCase):
    def test_sweep_animation_options_keep_old_timing_by_default(self) -> None:
        args = visualize_sweep.parse_args([])
        self.assertEqual(args.fps, 5)
        self.assertIsNone(args.frame_ms)
        self.assertEqual(args.hold_last_ms, 0)
        self.assertIsNone(args.grid_thresholds)

        args = visualize_sweep.parse_args(
            [
                "--frame-ms",
                "800",
                "--hold-last-ms",
                "3000",
                "--grid-thresholds",
                "0.25,0.30,0.70,0.80,0.90",
            ]
        )
        self.assertEqual(args.frame_ms, 800)
        self.assertEqual(args.hold_last_ms, 3000)
        self.assertEqual(args.grid_thresholds, [0.25, 0.30, 0.70, 0.80, 0.90])

    def test_grid_threshold_selection_excludes_unrequested_sweep_values(self) -> None:
        df = pd.DataFrame(
            {
                "threshold": np.arange(0.25, 0.95, 0.05),
                "vacant_rate": [0.3] * 14,
                "seed": [42] * 14,
            }
        )
        selected = visualize_sweep._select_grid_thresholds(
            df, [*np.arange(0.25, 0.65, 0.05), 0.70, 0.80, 0.90]
        )
        self.assertEqual(len(selected), 11)
        self.assertFalse(np.isclose(selected["threshold"], 0.65).any())
        self.assertEqual(
            [round(value, 2) for value in sorted(selected["threshold"].unique())],
            [0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.55, 0.60, 0.70, 0.80, 0.90],
        )

    def test_eleven_thresholds_use_three_by_four_layout_and_fixed_labels(self) -> None:
        thresholds = [*np.arange(0.25, 0.65, 0.05), 0.70, 0.80, 0.90]
        df = pd.DataFrame(
            {
                "threshold": thresholds,
                "vacant_rate": [0.3] * len(thresholds),
                "seed": [42] * len(thresholds),
            }
        )
        rows, cols, combos, labels = visualize_sweep._enumerate_combos(
            df, "1d", ["threshold"], 42
        )
        self.assertEqual((rows, cols), (3, 4))
        self.assertEqual(len(combos), 11)
        self.assertEqual(labels[:2], ["τ = 0.25", "τ = 0.30"])
        self.assertEqual(labels[-3:], ["τ = 0.70", "τ = 0.80", "τ = 0.90"])

    def test_sweep_animation_pads_final_states_and_writes_final_png(self) -> None:
        thresholds = [*np.arange(0.25, 0.65, 0.05), 0.70, 0.80, 0.90]
        with tempfile.TemporaryDirectory() as tmp, mock.patch.object(
            visualize_sweep.plt, "close"
        ):
            root = Path(tmp)
            snapshot_dirs = []
            for index, threshold in enumerate(thresholds):
                snapshot_dir = root / f"tau-{threshold:.2f}"
                snapshot_dir.mkdir()
                snapshot_dirs.append(str(snapshot_dir))
                n_frames = 2 if index == 0 else 3
                for step in range(n_frames):
                    pd.DataFrame(
                        {
                            "row": [0, 0, 1, 1],
                            "col": [0, 1, 0, 1],
                            "cell": [0, 1, 2, (step + index) % 3],
                        }
                    ).to_csv(snapshot_dir / f"step_{step:04d}.csv", index=False)

            df = pd.DataFrame(
                {
                    "threshold": thresholds,
                    "vacant_rate": [0.3] * len(thresholds),
                    "seed": [42] * len(thresholds),
                    "snapshots_dir": snapshot_dirs,
                }
            )
            gif_path = root / "animation.gif"
            saved = visualize_sweep.save_grid_animation(
                str(root),
                df,
                "1d",
                ["threshold"],
                str(gif_path),
                seed=42,
                frame_ms=800,
                hold_last_ms=3000,
            )

            self.assertTrue(saved)
            self.assertTrue(gif_path.exists())
            final_path = root / "final.png"
            self.assertTrue(final_path.exists())
            self.assertEqual(_gif_frame_durations_ms(gif_path)[-1], 3000)
            _assert_final_png_matches_gif(self, gif_path, final_path)

            fig = plt.gcf()
            self.assertEqual(len(fig.axes), 12)
            self.assertEqual(fig.axes[0].get_title(), "τ = 0.25")
            self.assertEqual(fig.axes[0].title.get_fontsize(), 14)
            self.assertEqual(fig.axes[10].get_title(), "τ = 0.90")
            self.assertFalse(fig.axes[11].axison)
            self.assertLess(fig.subplotpars.hspace, 0.3)
            self.assertEqual(
                [text.get_text() for text in fig.legends[0].get_texts()],
                ["集団 A", "集団 B", "空セル"],
            )
            plt.close(fig)


if __name__ == "__main__":
    unittest.main()
