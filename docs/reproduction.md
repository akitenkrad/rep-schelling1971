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
| `fig08_tau_one_half_strict` | Fig. 8 | τ=1/2, equal numbers, strict operation (`--move-mode strict`) | avg_same 89–91% |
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
| `fig30a_in_tipping_only` | Fig. 30a | B extremely tolerant | In-tipping only |
| `fig30b_out_tipping_only` | Fig. 30b | Same structure as Fig. 18 | Out-tipping only |
| `fig31_both_tipping` | Fig. 31 | W intolerant + B tolerant | Both tipping, toward all_black |
| `fig32_neither_tipping` | Fig. 32 | Affine intercept = 20, slope = 20 | No tipping, toward a mix |

Rows marked "— (original)" are settings of this replication, not figures of the paper. Earlier versions named them `fig23`–`fig29`, but they do not match the paper's figures of those numbers; those names no longer resolve.

## Notes

- **Fig. 8 (strict operation)** is run with `--move-mode strict`, where satisfied agents also make speculative moves toward more homogeneous neighborhoods. This sharpens separation far beyond the lenient Fig. 9 case; under τ=1/2 it tends toward near-complete separation, which sits above the paper's reported 89–91%.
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
