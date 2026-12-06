**English** | [日本語](reproduction.ja.md)

# Paper Reproduction (Fig. 7–32)

`schelling-tools reproduce` runs the main experiments reported in the paper in one shot and produces a report comparing the results against each figure's reported values.

```bash
# Reproduce all experiments with 5 seeds (recommended)
uv run schelling-tools reproduce

# Specify seeds
uv run schelling-tools reproduce --seeds 42,123,456,789,2024

# Run only specific experiments (comma-separated)
uv run schelling-tools reproduce --only fig11_tau_one_third,fig16_congregationist_min_same_3

# Skip the τ sensitivity analysis to run faster
uv run schelling-tools reproduce --skip-sweep

# Skip the analytic models (Fig. 18–32)
uv run schelling-tools reproduce --skip-analytic

# Run only the analytic models (skip the spatial model + τ sensitivity analysis)
uv run schelling-tools reproduce --analytic-only

# Skip cargo build (use the already-built binary)
uv run schelling-tools reproduce --skip-build
```

## Reproduction targets

| Key | Figure | Settings | Paper value |
|-----|--------|----------|-------------|
| `fig11_tau_one_third` | Fig. 11 | τ=1/3, equal numbers | avg_same 65–75% |
| `fig09_tau_one_half_lenient` | Fig. 9 | τ=1/2, equal numbers (lenient) | avg_same 80–83% |
| `fig08_tau_one_half_strict` | Fig. 8 | τ=1/2, equal numbers, `--move-mode strict` (differs from the paper's procedure; see Notes) | same-color share counting oneself 89–91% |
| `fig12_unequal_two_to_one` | Fig. 12 | τ=1/3, unequal numbers 97:49, `best-local` strategy | minority >80% |
| `fig16_congregationist_min_same_3` | Fig. 16 | `min-same:3` | avg_same ≈75%, no opposite-color neighbors ≈38% |
| `fig17_integrationist_bounded_3_6` | Fig. 17 | `bounded:3:6` | qualitative report: dead-space formation, hard to converge |
| `fig14_tau_sweep` | Fig. 14 | τ=0.10–0.60 (step 0.05) | sharp rise around 0.35–0.50 |

## Analytic models (BNM + Tipping)

| Key | Figure | Settings | Expected result |
|-----|--------|----------|-----------------|
| `fig18_linear_two_to_one` | Fig. 18 | Linear, 1:2 ratio | Two stable endpoints + unstable mix |
| `fig19_linear_rmax5_equal` | Fig. 19 | Linear R_max = 5, equal numbers (100:100) | Stable mix at (80, 80), converges to it |
| `fig20_linear_rmax5_two_to_one` | Fig. 20 | Fig. 19 schedules with numbers 2:1 (100:50) | No stable mix (one unstable crossing near (10.70, 47.76)) |
| `fig21_linear_rmax2_equal` | Fig. 21 | Linear R_max = 2, equal numbers (100:100) | Mixed point (50, 50) is unstable |
| `fig22_limit_a_to_40_most_tolerant` | Fig. 22 | Fig. 20 with W limited to its 40 most tolerant (the other 60 at tolerance 0) | Stable mix near (40, 40), converges to it |
| `quota_b30` | — (original) | Entry cap B pop_max = 30 | Not a figure of the paper |
| `asymmetric_tolerance` | — (original) | Asymmetric tolerance (W R_max = 2, B R_max = 1) | Not a figure of the paper |
| `zero_tolerance_intercept` | — (original) | Affine with zero-tolerance intercept (intercept = 10, slope = 30) | Not a figure of the paper |
| `capacity_120` | — (original) | Capacity constraint C = 120 | Not a figure of the paper |
| `s_shaped_cdf` | — (original) | Piecewise-linear (S-shaped CDF) | Not a figure of the paper |
| `tolerant_minority` | — (original) | Unequal numbers + tolerant minority (B R_max = 4) | Not a figure of the paper |
| `quota_b20` | — (original) | Strong quota (B pop_max = 20) | Not a figure of the paper |
| `fig30_upper` | Fig. 30 (upper) | C = 100; W linear R_max = 2; B with a tolerant tail (R up to 200); turnover 0.02 | Blacks' curve encloses the full all-white point (in-tipping from the first black); ends all black and full |
| `fig30_lower` | Fig. 30 (lower) | C = 100; W linear R_max = 2; B linear R_max = 8; turnover 0.02 | In-tipping point b = 12.5; from (100, 0) stays all white and full |
| `fig31_middle` | Fig. 31 (middle) | C = 100; W linear R_max = 1; 50 B linear R_max = 8 | Whites content nowhere on the line; ends all black with 50 vacant |
| `fig31_lower` | Fig. 31 (lower) | C = 100; W linear R_max = 1; 20 B, none below 5:1 | Ends mixed near (72.4, 20.0) with 7.6 vacant |
| `fig32` | Fig. 32 | C = 100; W with 20 zero-tolerance whites (multi-peaked curve); B as in `fig30_upper` | White evacuation stops on b ∈ [20, 34.35]; ends mixed and full at (80, 20) |

Rows marked "— (original)" are settings of this replication, not figures of the paper. Earlier versions named them `fig23`–`fig29`, but they do not match the paper's figures of those numbers; those names no longer resolve.

### Tipping (Figs. 30–32)

The paper's tipping section (pp. 181–186) applies the bounded-neighborhood model to an area with a fixed number of dwellings $C$, and discusses Figs. 30–32 entirely through where the two reaction curves lie relative to the capacity line $W + B = C$. **The paper gives no numbers for these figures**, so the five tipping presets are schedules constructed to match the description of each panel (all with $C = 100$); they are not read off the paper.

The tipping experiments are checked on the capacity line, against `tipping_analysis.json`:

- whether an in-tipping point exists (the start of the first range of $b$ where blacks are content on the line — where the blacks' curve cuts the capacity line),
- whether it is at $b \le 1$ (`encloses_all_white`: blacks come in from the first one),
- the end state of the trajectory: `all_white` / `all_black` / `mixed` / `empty`, whether the area is full, and the number of vacant dwellings (±0.5).

The former four-way classification (`in_tipping_only` / `out_tipping_only` / `both` / `neither`) and the presets `fig30a` / `fig30b` / `fig31` have been removed: that classification is not in the paper, and the former presets had no capacity.

## Notes

- **Fig. 8** in the paper uses the same rule and the same initial distribution as Fig. 9; **only the order of moves differs** (Fig. 8 works from the upper left, Fig. 9 from the center outwards; paper p.156). The paper has no operation in which satisfied agents also move. The preset `fig08_tau_one_half_strict` runs this repository's own `--move-mode strict`, so it is a reference experiment on how far separation can go (near-complete at τ=1/2), not a reproduction of the paper's Fig. 8. The paper's 89–91% also counts each person as part of their own neighborhood (p.158), a different definition from `avg_same`, so the two are not directly comparable.
- **Fig. 22 (limiting numbers)**: admitting only the 40 most tolerant W is the same as treating the remaining 60 as having tolerance 0 (paper p. 174). The W schedule is therefore `piecewise:pop_max=100:points=0/60,3/60,5/100`: 60 people at R = 0 and the 40 admitted W uniform on R ∈ [3, 5]. W's reaction curve drops vertically at W = 40, and the stable mix sits on that vertical stretch.
- **Fig. 12 (unequal numbers)** is run with `--move-strategy best-local`, which lets the minority coalesce into the most homogeneous available block. This raises the minority-cluster ratio close to the paper's > 80% (versus roughly 55–67% under the `nearest` strategy).
- **Fig. 17 does not provide quantitative values in the paper**, so instead of a numerical comparison we confirm the paper's behavior via the convergence-step behavior (integrationist preferences are hard to converge).

## Output files

```
results/paper_reproduction/{timestamp}/
├── reproduction_summary.json       # structured data (per-seed metrics and aggregates)
├── reproduction_summary.csv        # tabular per-seed results
├── reproduction_report.txt         # the same comparison report as the console output
├── fig11_tau_one_third/
│   └── seed_{N}/schelling/run_{timestamp}_{cfg8}_{exec4}/metrics.csv
├── fig16_congregationist_min_same_3/
│   └── ...
├── fig14_tau_sweep/
│   └── schelling/
│       ├── sweep_{timestamp}_{cfg8}_{exec4}/   # parent (grid definition)
│       └── run_{timestamp}_{cfg8}_{exec4}/     # one child per condition
└── fig18_bnm_linear/
    └── schelling-analytic/bnm_{timestamp}_{cfg8}_{exec4}/artifacts/
```

Every experiment writes a runvault run directory, and `reproduce` locates them with `runvault path --latest --subcommand ...`. The τ-sensitivity summary table (Fig. 14) does not exist as a file; it is rebuilt from the child runs attached to the parent.

For how to read the resulting metrics and figures, see [Visualization — output interpretation](visualization.md#output-interpretation).
