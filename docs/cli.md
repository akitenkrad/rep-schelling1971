**English** | [日本語](cli.ja.md)

# Rust CLI

The `schelling-simulation` crate exposes a CLI with the subcommands `run`, `sweep`, `bnm`, `bnm-basin`, and `tipping`. Build it once with `cargo build --release`; run from the workspace root with `cargo run --release -- <subcommand> ...`.

## `run` (Spatial Proximity Model)

Agent dynamics on a 2D grid.

```bash
# Build
cargo build --release

# Run with default settings (13×16 grid, τ=1/3, seed=42)
cargo run --release

# Run with explicit parameters
cargo run --release -- run \
    --rows 20 --cols 20 \
    --threshold 0.5 \
    --seed 42 \
    --output-dir results
```

**Main options:**

| Option | Default | Description |
|--------|---------|-------------|
| `--rows` | 13 | Grid rows |
| `--cols` | 16 | Grid columns |
| `--n-a`, `--n-b` | 0 (auto) | Number of agents per group (if 0, computed as equal counts from `--vacant-rate`) |
| `--threshold` | 0.333 | Tolerance threshold τ (used only when `--rule` is not given) |
| `--rule` | — | Satisfaction rule string (see below) |
| `--move-mode` | `standard` | Move operation mode (see below): `standard` or `strict` |
| `--move-strategy` | `nearest` | Move-target selection: `nearest` or `best-local` |
| `--metric` | `chebyshev` | Distance used to order move targets: `chebyshev` or `manhattan` |
| `--vacant-rate` | 0.30 | Vacancy rate |
| `--seed` | — | Random seed |
| `--snapshot-interval` | 1 | Snapshot save interval (0 = do not save) |
| `--output-dir` | `results` | Output directory |

### Satisfaction rules (`--rule`)

The three preference forms from the paper are selectable via the `--rule` flag. When omitted, a `ratio` rule is built from `--threshold`.

| Rule | Form | Meaning | Paper figure |
|------|------|---------|--------------|
| Separationist | `ratio:X` | Same-color neighbor ratio ≥ X | Fig. 7–14 (default) |
| Congregationist | `min-same:N` | Absolute count of same-color neighbors ≥ N | Fig. 16 |
| Integrationist | `bounded:L:H` | Absolute count of same-color neighbors within range L–H | Fig. 17 |

```bash
# Separationist (equivalent to the default behavior)
cargo run --release -- run --rule ratio:0.333

# Congregationist (satisfied with at least 3 same-color neighbors)
cargo run --release -- run --rule min-same:3

# Integrationist (satisfied with 3–6 same-color neighbors; moves if too many)
cargo run --release -- run --rule bounded:3:6
```

### Move operation mode (`--move-mode`)

Selects which agents move. The paper's rule is `standard`; `strict` is an extension added in this repository.

| Mode | Meaning | Paper figure |
|------|---------|--------------|
| `standard` | Lenient operation: only dissatisfied agents move (default) | Fig. 9–14 |
| `strict` | Extension of this repository: in addition to dissatisfied agents, satisfied agents also make speculative moves to any vacant cell that strictly increases their same-color ratio | None (the paper's Fig. 8 differs only in the order of moves, not in this operation) |

```bash
# Strict operation: much sharper separation than lenient operation
cargo run --release -- run --threshold 0.5 --move-mode strict
```

Under strict operation, satisfied agents keep seeking more homogeneous neighborhoods, so the equilibrium is markedly more segregated than under lenient operation. The run stops once neither dissatisfied moves nor speculative improvements remain.

### Move-target strategy (`--move-strategy`)

Controls which satisfying vacant cell a moving agent chooses.

| Strategy | Meaning | Paper figure |
|----------|---------|--------------|
| `nearest` | The first satisfying vacant cell in ascending Chebyshev distance (default) | Fig. 7–14 |
| `best-local` | Among all satisfying vacant cells, the one that maximizes the post-move same-color ratio (ties broken by nearest distance, then row-major order) | Fig. 12 |

`best-local` makes minority members coalesce into the most homogeneous available block, which raises the minority-cluster ratio for the unequal-numbers case (Fig. 12) toward the paper's reported level (> 80%).

```bash
# Unequal numbers (Fig. 12), best-local strategy to tighten the minority cluster
cargo run --release -- run --n-a 97 --n-b 49 --threshold 0.333 --move-strategy best-local
```

`--move-mode` and `--move-strategy` are independent and may be combined. The `sweep` subcommand always uses `standard` / `nearest`.

### Movement distance (`--metric`)

`--metric` selects the distance used to order candidate destinations. `chebyshev` is the default
and preserves the existing results. `manhattan` is available for sensitivity checks. Candidate
cells at the same distance retain row-major order under either metric.

```bash
# Order candidate destinations by Manhattan distance
cargo run --release -- run --threshold 0.5 --metric manhattan
```

**Output files:**

Each execution is saved as a runvault run directory. The run directory *is* the output location, so no `latest` symlink to a timestamped directory is created. Ask `runvault` for the most recent completed run:

```bash
runvault path --experiment schelling --latest --subcommand run
```

```
results/
└── schelling/                                     # experiment
    ├── latest_finished -> run_20260405_153000_...  # the last run that finished
    ├── run_20260405_153000_9f2c41ab_3b1d/          # <subcommand>_<time>_<cfg8>_<exec4>
    │   ├── run.json                                # metadata (git commit / env / paper)
    │   ├── config.json                             # envelope; the condition is under ["parameters"]
    │   ├── metrics.csv                             # long format (step / scope / name / value)
    │   ├── status.json                             # terminal state and duration
    │   ├── manifest.csv                            # hashes of artifacts/ and logs/
    │   └── artifacts/
    │       └── snapshots/
    │           ├── step_00000.csv                  # initial state
    │           └── ...
    ├── run_20260405_160000_.../
    │   └── ...
    └── figures/                                    # visualization output (outside the run)
        └── run_20260405_153000_9f2c41ab_3b1d/
            ├── metrics_timeseries.png
            └── ...
```

Figures are produced after a run has finished, so they go *outside* the run directory, in `<experiment>/figures/<run_slug>/`. `manifest.csv` is fixed by `finish()`, so anything added to `artifacts/` afterwards would carry no hash.

`metrics.csv` is long format, one value per row. The seven per-step metrics carry a `step`; `converged` (0.0 / 1.0) and `final_iteration`, which describe the run as a whole, are written with `scope=run` and no `step`. To print the condition, see [`show-experiment-settings`](visualization.md#show-experiment-settings).

## `sweep` (Parameter Sweep)

Specify parameter ranges in `start:stop:step` form and run a grid search (sweep supports the `ratio` rule only).

```bash
# Sweep τ from 0.1 to 0.9 in steps of 0.1
cargo run --release -- sweep --threshold 0.1:0.9:0.1

# 2D sweep over τ and vacancy rate
cargo run --release -- sweep --threshold 0.1:0.5:0.1 --vacant-rate 0.2:0.4:0.1

# Multiple seeds to check statistical stability
cargo run --release -- sweep --threshold 0.1:0.9:0.1 --seeds 42,123,456

# Sweep with a different grid size
cargo run --release -- sweep --threshold 0.1:0.9:0.1 --rows 20 --cols 20

# Use Manhattan distance for every condition in the sweep
cargo run --release -- sweep --threshold 0.1:0.9:0.1 --metric manhattan
```

**Sweep options:**

| Option | Default | Description |
|--------|---------|-------------|
| `--threshold` | 0.333 | Range of τ (`start:stop:step`) or a single value |
| `--vacant-rate` | 0.30 | Range of vacancy rate (`start:stop:step`) or a single value |
| `--rows` | 13 | Grid rows |
| `--cols` | 16 | Grid columns |
| `--seeds` | 42 | Comma-separated random seeds |
| `--metric` | `chebyshev` | Distance used to order move targets: `chebyshev` or `manhattan` |
| `--max-iterations` | 500 | Maximum number of iterations |
| `--snapshot-interval` | 0 | Snapshot save interval (0 = do not save) |
| `--output-dir` | `results` | Base output directory |

**Output files:**

A sweep is recorded as one parent run plus one child run per condition. The children are siblings of the parent in the experiment directory, not nested under it, and point at the parent through `lineage.parent_run_uid`. No one-row-per-condition summary CSV is written; the same values live in each child's `metrics.csv`.

```
results/
└── schelling/
    ├── sweep_20260405_160827_48d033b7_ee20/   # parent; parameters hold the grid definition
    │   ├── run.json                            # has lineage.sweep_id; rng.master_seed is null
    │   └── config.json
    ├── run_20260405_160828_174916dd_955d/     # child; lineage.parent_run_uid = parent's run_uid
    │   ├── metrics.csv
    │   └── artifacts/snapshots/
    └── ...
```

Get the parent with `runvault path --experiment schelling --latest --subcommand sweep`. `schelling-tools visualize-sweep` takes that parent and rebuilds the former summary table from its children.

## Analytic Models — Bounded-Neighborhood Model (BNM) and Tipping Model

The analytic models from §3–§4 of the paper. The state is reduced to aggregate populations $(W, B)$, reaction curves are derived from the tolerance schedules, and the dynamics are analyzed on the phase plane. Spatial layout is not modeled.

### `bnm` / `bnm-basin` (Bounded-Neighborhood Model)

```bash
# Single run of the bounded-neighborhood model (phase portrait + trajectory)
cargo run --release -- bnm --preset fig18 --init 50,25
cargo run --release -- bnm --preset fig19 --init 50,50   # converges to the stable mix (80, 80)

# Basin analysis: sweep a grid of initial conditions to generate a basin map
cargo run --release -- bnm-basin --preset fig19 --init-grid 30x30
```

### `tipping` (Tipping Model)

```bash
# Tipping in an area of C dwellings (capacity line W + B = C)
cargo run --release -- tipping --preset fig30_upper                 # turnover 0.02 (preset default)
cargo run --release -- tipping --preset fig30_lower --init 85,15    # past the in-tipping point
cargo run --release -- tipping --preset fig32 --turnover 0.02       # turnover overrides the preset
cargo run --release -- tipping --preset fig31_middle --capacity 120 # capacity overrides the preset

# Extensions (speculation, asymmetry, channeling) use the same capacity and turnover step
cargo run --release -- tipping --preset fig30_upper --speculation linear:alpha=0.3
cargo run --release -- tipping --preset fig31_middle --asymmetry "w_in=0.5:w_out=2.0:b_in=1.0:b_out=1.0"
```

The tipping model is the bounded-neighborhood model applied to an area with a fixed number of dwellings $C$ (paper pp. 181–186).

- `--capacity <C>`: number of dwellings (overrides the preset). With no capacity at all the dynamics are unconstrained and the capacity-line analysis uses $C = W_{\max}$. `--channeling c` (0..=1) shrinks the effective capacity to $C \times c$; the analysis and the end state use that effective capacity.
- `--turnover <τ>`: share of residents who move away per unit time for reasons unrelated to the mix. Defaults to the preset's value (0.02 for `fig30_upper` / `fig30_lower`, 0 otherwise). `bnm` also takes `--turnover` (default 0).

One step of the dynamics (continuous model, time step $dt$): each group has a target $a$ (the upper end of the part of its satisfied set that contains its current size, or, if it is not content, the largest content size below it); with $dW = k_W(a_W - W)$,

- **exit** (always carried out): $e_W = (\max(0, -dW) + \tau W)\,dt$;
- **desired entry**: $D_W = (\max(0, dW) + \tau W\,[dW \ge 0])\,dt$ — a group still willing to come in replaces its leavers;
- **capacity**: if $D_W + D_B$ exceeds the vacancy $\max(0, C - W_1 - B_1)$, both entries are scaled down in proportion. Residents are never scaled away.

Without a capacity and with $\tau = 0$ this is the BNM step unchanged.

The capacity-line analysis scans the points $(C - b, b)$, $b \in (0, C]$ (within $W \le W_{\max}$, $b \le B_{\max}$): whites are content when $b \le B_W(C - b)$, blacks when $C - b \le W_B(\max(b, 1))$ (the first black is judged at $b = 1$). It reports:

| Field | Meaning |
|-------|---------|
| `white_content_segments` / `black_content_segments` | Ranges of $b$ on the line where whites / blacks are content |
| `in_tipping_point` | Start of the first black-content range (where the blacks' curve cuts the capacity line, p. 183) |
| `encloses_all_white` | `in_tipping_point <= 1`: blacks come in from the first one (the blacks' curve "encloses the lower righthand point") |
| `out_tipping_point` | Start of the first range where whites are not content (where the whites' curve falls below the capacity line) |
| `evacuation_stops` | White-content ranges beyond the out-tipping point: levels where the white evacuation stops (Fig. 32) |
| `minority_fills_capacity` | $B_{\max} \ge C$: blacks alone can fill the area (Fig. 30 vs. Fig. 31) |

The end state of the trajectory is `all_white` / `all_black` / `mixed` / `empty` (a group below 0.5 counts as absent), with `vacant` $= C - W - B$ and `full` (`vacant < 0.5`).

### Presets

| Key | Figure | Structure | Expected equilibria |
|-----|--------|-----------|---------------------|
| `fig18` | Fig. 18 | Linear R_max = 2, 1:2 ratio (100:50) | Two stable endpoints + unstable mix |
| `fig19` | Fig. 19 | Linear R_max = 5, equal numbers (100:100) | Two endpoints + stable mix at (80, 80) |
| `fig20` | Fig. 20 | Fig. 19 schedules with numbers 2:1 (100:50) | No stable mix (one unstable crossing near (10.70, 47.76)) |
| `fig21` | Fig. 21 | Linear R_max = 2, equal numbers (100:100) | Mixed point (50, 50) is unstable |
| `fig22` | Fig. 22 | Fig. 20 with W limited to its 40 most tolerant (W: `piecewise:pop_max=100:points=0/60,3/60,5/100`) | Stable mix near (40, 40) |
| `quota_b30` | — (original) | Entry cap B pop_max = 30 | Not a figure of the paper |
| `asymmetric_tolerance` | — (original) | Asymmetric tolerance (W R_max = 2, B R_max = 1) | Not a figure of the paper |
| `zero_tolerance_intercept` | — (original) | Affine with zero-tolerance intercept (intercept = 10, slope = 30) | Not a figure of the paper |
| `capacity_120` | — (original) | Capacity constraint C = 120 | Not a figure of the paper |
| `s_shaped_cdf` | — (original) | Piecewise-linear (S-shaped CDF) | Not a figure of the paper |
| `tolerant_minority` | — (original) | Unequal numbers + tolerant minority (B R_max = 4) | Not a figure of the paper |
| `quota_b20` | — (original) | Strong quota (B pop_max = 20) | Not a figure of the paper |
| `fig30_upper` | Fig. 30 (upper) | C = 100; W linear R_max = 2; B `piecewise:pop_max=100:points=0/0,2/60,10/90,200/100`; turnover 0.02; init (100, 0) | Blacks content from the first one; ends all black, full |
| `fig30_lower` | Fig. 30 (lower) | C = 100; W linear R_max = 2; B linear R_max = 8; turnover 0.02; init (100, 0) | In-tipping point b = 12.5; stays all white (from (85, 15): all black) |
| `fig31_middle` | Fig. 31 (middle) | C = 100; W linear R_max = 1; B linear R_max = 8, 50; init (80, 20) | Blacks content on b ∈ [15.25, 41.0]; ends all black, 50 vacant |
| `fig31_lower` | Fig. 31 (lower) | C = 100; W linear R_max = 1; B `piecewise:pop_max=20:points=5/0,10/20`; init (85, 15) | Ends mixed near (72.4, 20.0), 7.6 vacant |
| `fig32` | Fig. 32 | C = 100; W `piecewise:pop_max=100:points=0/20,0.5/20,0.6/80,2/100`; B as `fig30_upper`; init (97, 3) | White evacuation stops on b ∈ [20, 34.35]; mixed and full at (80, 20) (with `--turnover 0.02`: all black) |

Presets marked "— (original)" are settings of this replication, not figures of the paper. Earlier versions named them `fig23`–`fig29`; those names no longer resolve.

The paper gives no numbers for Figs. 30–32. The five tipping presets are constructed to match the paper's description of each panel; they are not read off the paper. The former `fig30a` / `fig30b` / `fig31` presets (no capacity) and their four-way classification (`in_tipping_only` / `out_tipping_only` / `both` / `neither`, not in the paper) have been removed.

### Manual schedule specification

```bash
# Linear: F(R) = (R/r_max)*pop_max
cargo run --release -- bnm \
  --w-tolerance "linear:r_max=2.0:pop_max=100" \
  --b-tolerance "linear:r_max=2.0:pop_max=50" \
  --init 50,25

# Affine: F(R) = clamp(intercept_pop + slope*R, 0, pop_max)
cargo run --release -- bnm \
  --w-tolerance "affine:intercept_pop=20:slope=20:pop_max=100" \
  --b-tolerance "affine:intercept_pop=20:slope=20:pop_max=100" \
  --init 60,60

# Piecewise linear: points=R/F,R/F,... (R strictly increasing; F interpolated linearly,
# F = F(R_0) below the first point and F = F(R_n) above the last).
# Fig. 22: 60 W at tolerance 0, the other 40 uniform on [3, 5].
cargo run --release -- bnm \
  --w-tolerance "piecewise:pop_max=100:points=0/60,3/60,5/100" \
  --b-tolerance "linear:r_max=5:pop_max=50" \
  --init 30,30
```

### Output files (BNM)

```
results/{timestamp}_bnm/
├── config.json                  # phase / dynamics / init / preset
├── tolerance_w.csv              # CDF F_W(R)
├── tolerance_b.csv
├── reaction_curve_w.csv         # (W, B_W(W))
├── reaction_curve_b.csv         # (B, W_B(B))
├── equilibria.csv               # (w, b, kind, stability)
├── vector_field.csv             # (w, b, dw_sign, db_sign, region)
└── trajectory.csv               # (t, w, b)
```

For basin analysis, a `basin.csv` is added. For tipping, `capacity_line.csv` (columns `b, w, white_content, black_content`) and `tipping_analysis.json` (`capacity_line`: the capacity-line analysis; `end_state`: `kind`, `w`, `b`, `vacant`, `full`) are added. The former `tipping_classification.json` is no longer written.

### Visualization

```bash
# BNM (reaction curves, phase portrait, trajectory, basin)
uv run schelling-tools visualize-bnm

# Tipping: one phase-plane figure (capacity line, content ranges, tipping points, trajectory)
uv run schelling-tools visualize-tipping <run dir>
```

See [Visualization](visualization.md) for details and output interpretation.
