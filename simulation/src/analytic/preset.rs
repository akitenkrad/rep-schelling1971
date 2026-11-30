//! Preset configurations from the paper (Schelling 1971).
//!
//! Each preset returns a [`PhaseConfig`], default initial values, and a label.

use super::phase::PhaseConfig;
use super::tolerance::ToleranceSchedule;

/// Result of a preset.
pub struct Preset {
    #[allow(dead_code)]
    pub name: &'static str,
    #[allow(dead_code)]
    pub description: &'static str,
    pub phase: PhaseConfig,
    pub default_init: (f64, f64),
    /// Turnover rate used by `tipping` when `--turnover` is not given (0.0 for the BNM presets).
    pub default_turnover: f64,
}

/// Constructs a PhaseConfig from a preset name. Returns None for an unknown name.
///
/// `fig18`–`fig22` follow the figures of the same number in the paper. `fig30_upper`,
/// `fig30_lower`, `fig31_middle`, `fig31_lower` and `fig32` are constructed to match the paper's
/// description of the panels of Figs. 30–32, for which the paper gives no numbers.
/// The other presets (`quota_b30`, `asymmetric_tolerance`, ...) are original settings of this
/// replication and are deliberately not named after a figure.
pub fn lookup(name: &str) -> Option<Preset> {
    match name {
        "fig18" => Some(fig18()),
        "fig19" => Some(fig19()),
        "fig20" => Some(fig20()),
        "fig21" => Some(fig21()),
        "fig22" => Some(fig22()),
        "quota_b30" => Some(quota_b30()),
        "asymmetric_tolerance" => Some(asymmetric_tolerance()),
        "zero_tolerance_intercept" => Some(zero_tolerance_intercept()),
        "capacity_120" => Some(capacity_120()),
        "s_shaped_cdf" => Some(s_shaped_cdf()),
        "tolerant_minority" => Some(tolerant_minority()),
        "quota_b20" => Some(quota_b20()),
        "fig30_upper" => Some(fig30_upper()),
        "fig30_lower" => Some(fig30_lower()),
        "fig31_middle" => Some(fig31_middle()),
        "fig31_lower" => Some(fig31_lower()),
        "fig32" => Some(fig32()),
        _ => None,
    }
}

/// List of known preset names.
pub fn all_names() -> Vec<&'static str> {
    vec![
        "fig18",
        "fig19",
        "fig20",
        "fig21",
        "fig22",
        "quota_b30",
        "asymmetric_tolerance",
        "zero_tolerance_intercept",
        "capacity_120",
        "s_shaped_cdf",
        "tolerant_minority",
        "quota_b20",
        "fig30_upper",
        "fig30_lower",
        "fig31_middle",
        "fig31_lower",
        "fig32",
    ]
}

/// Fig.18: Linear form, 1:2 ratio—only two endpoint equilibria.
fn fig18() -> Preset {
    Preset {
        name: "fig18",
        description: "Fig.18: Linear schedules (R_max=2.0, W_max=100, B_max=50). Only two endpoint equilibria.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 50.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (50.0, 25.0),
    }
}

/// Fig.19: Tolerant linear schedules, equal numbers (R_max=5, W_max=B_max=100).
///
/// Median tolerance 2.5. The reaction curve $B_W(W) = 5W(1 - W/100)$ peaks at (50, 125)
/// and the curves cross on the diagonal at (80, 80), a stable mixed equilibrium
/// ($h'(80) = 1 - (-3)(-3) < 0$).
fn fig19() -> Preset {
    Preset {
        name: "fig19",
        description: "Fig.19: Tolerant linear schedules (R_max=5, W_max=B_max=100). A stable mixed equilibrium at (80, 80).",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 5.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 5.0, pop_max: 100.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (50.0, 50.0),
    }
}

/// Fig.20: The Fig.19 distribution (R_max=5) with numbers 2:1 (W_max=100, B_max=50).
///
/// No stable mixed equilibrium remains. One unstable crossing near (10.70, 47.76) is a correct
/// result of the computation.
fn fig20() -> Preset {
    Preset {
        name: "fig20",
        description: "Fig.20: The Fig.19 schedules (R_max=5) with numbers 2:1 (W_max=100, B_max=50). No stable mixed equilibrium.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 5.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 5.0, pop_max: 50.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (50.0, 25.0),
    }
}

/// Fig.21: Less tolerant linear schedules, equal numbers (R_max=2, W_max=B_max=100).
///
/// The curves cross at (50, 50), which is unstable; only the two endpoints are stable.
fn fig21() -> Preset {
    Preset {
        name: "fig21",
        description: "Fig.21: Linear schedules (R_max=2, W_max=B_max=100). The mixed point (50, 50) is unstable.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            capacity: None,
        },
        // Start just off the unstable mixed point (50, 50) so the trajectory shows the departure.
        default_turnover: 0.0,
        default_init: (55.0, 45.0),
    }
}

/// Fig.22: Fig.20 with W limited to its 40 most tolerant members.
///
/// Admitting only the 40 most tolerant W is the same as treating the other 60 as having
/// tolerance 0 (paper p.174): F_W jumps to 60 at R=0, stays flat up to R=3, and the 40
/// admitted W are uniform on [3, 5]. Then $R_W(w) = 5 - w/20$ for $w \in [0, 40]$ and 0 beyond,
/// so W's reaction curve drops vertically at W=40, where it meets B's curve at (40, 40):
/// a stable mixed equilibrium.
fn fig22() -> Preset {
    Preset {
        name: "fig22",
        description: "Fig.22: Fig.20 with W limited to its 40 most tolerant members (60 W at R=0, 40 W uniform on [3, 5]; B: R_max=5, B_max=50). A stable mixed equilibrium near (40, 40).",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::PiecewiseLinear {
                points: vec![(0.0, 60.0), (3.0, 60.0), (5.0, 100.0)],
                pop_max: 100.0,
            },
            b_schedule: ToleranceSchedule::Linear {
                r_max: 5.0,
                pop_max: 50.0,
            },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (30.0, 30.0),
    }
}

/// Not a figure of the paper. B-side entry limit truncated at pop_max=30.
fn quota_b30() -> Preset {
    Preset {
        name: "quota_b30",
        description: "Not a figure of the paper: B-side entry limit of 30 (limiting numbers). The quota creates a mixed equilibrium.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 30.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (50.0, 15.0),
    }
}

/// Not a figure of the paper. Asymmetric tolerance—W is tolerant (R_max=2), while B is intolerant (R_max=1).
/// The reaction curves become asymmetric, producing a mixed equilibrium biased toward the B side.
fn asymmetric_tolerance() -> Preset {
    Preset {
        name: "asymmetric_tolerance",
        description: "Not a figure of the paper: asymmetric tolerance (W:R_max=2, B:R_max=1). The mixed equilibrium is skewed.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 1.0, pop_max: 100.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (50.0, 50.0),
    }
}

/// Not a figure of the paper. Affine form with an intercept (including zero-tolerance agents).
/// With intercept_pop=10, both groups contain "10 people who always want only their own group."
/// Symmetric.
fn zero_tolerance_intercept() -> Preset {
    Preset {
        name: "zero_tolerance_intercept",
        description: "Not a figure of the paper: some agents have zero tolerance (intercept=10, slope=30). Outflow from the endpoints increases.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Affine {
                intercept_pop: 10.0,
                slope: 30.0,
                pop_max: 100.0,
            },
            b_schedule: ToleranceSchedule::Affine {
                intercept_pop: 10.0,
                slope: 30.0,
                pop_max: 100.0,
            },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (60.0, 60.0),
    }
}

/// Not a figure of the paper. Capacity constraint (total neighborhood capacity C=120 < W_max+B_max=200).
/// Both groups compete for a full neighborhood; the mixed equilibrium lies on the capacity line.
fn capacity_120() -> Preset {
    Preset {
        name: "capacity_120",
        description: "Not a figure of the paper: capacity constraint C=120. Competition for entry places the mixed equilibrium on the capacity line.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            capacity: Some(120.0),
        },
        default_turnover: 0.0,
        default_init: (60.0, 50.0),
    }
}

/// Not a figure of the paper. Piecewise-linear schedule with an "S-shaped" CDF: most agents
/// are concentrated near the moderate value (R≈1) and both tails are thin. Symmetric.
fn s_shaped_cdf() -> Preset {
    Preset {
        name: "s_shaped_cdf",
        description:
            "Not a figure of the paper: piecewise-linear schedules (S-shaped CDF, concentrated near the middle). Nonuniform tolerance distributions.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::PiecewiseLinear {
                points: vec![(0.0, 0.0), (0.5, 10.0), (1.0, 50.0), (1.5, 90.0), (2.0, 100.0)],
                pop_max: 100.0,
            },
            b_schedule: ToleranceSchedule::PiecewiseLinear {
                points: vec![(0.0, 0.0), (0.5, 10.0), (1.0, 50.0), (1.5, 90.0), (2.0, 100.0)],
                pop_max: 100.0,
            },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (55.0, 55.0),
    }
}

/// Not a figure of the paper. Unequal numbers + tolerant minority (W=100 with R_max=2, B=50 with R_max=4).
fn tolerant_minority() -> Preset {
    Preset {
        name: "tolerant_minority",
        description: "Not a figure of the paper: unequal numbers (W=100, B=50) with tolerant B agents (R_max=4). Mixing persists.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 4.0, pop_max: 50.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (60.0, 25.0),
    }
}

/// Not a figure of the paper. A stricter entry-limit quota than `quota_b30` (B-side pop_max=20).
fn quota_b20() -> Preset {
    Preset {
        name: "quota_b20",
        description: "Not a figure of the paper: strong quota (B pop_max=20). The mixed equilibrium is confined to the low-B region.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 20.0 },
            capacity: None,
        },
        default_turnover: 0.0,
        default_init: (60.0, 10.0),
    }
}

/// B schedule shared by `fig30_upper` and `fig32`: the most tolerant few blacks accept even a
/// 100:1 ratio (R reaches 200), so $W_B(1) \approx 181$ and the very first black is content in a full
/// all-white area.
fn tolerant_tail_black() -> ToleranceSchedule {
    ToleranceSchedule::PiecewiseLinear {
        points: vec![(0.0, 0.0), (2.0, 60.0), (10.0, 90.0), (200.0, 100.0)],
        pop_max: 100.0,
    }
}

/// Fig.30 (upper panel). Constructed to match the paper's description of Fig. 30 (the paper gives
/// no numbers): the blacks' reaction curve encloses the lower right-hand point (the full all-white
/// area), so blacks come in from the first one, and the whites' curve falls below the capacity line
/// at b = 50. With turnover the blacks replace leaving whites until b passes 50, then the whites
/// leave and the area ends all black and full.
fn fig30_upper() -> Preset {
    Preset {
        name: "fig30_upper",
        description: "Constructed to match the paper's description of Fig. 30 (the paper gives no numbers): upper panel. C=100; W linear (R_max=2, 100); B piecewise (0,0),(2,60),(10,90),(200,100), 100. The blacks' curve encloses the full all-white point; with turnover 0.02 the area tips to all black.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: tolerant_tail_black(),
            capacity: Some(100.0),
        },
        default_turnover: 0.02,
        default_init: (100.0, 0.0),
    }
}

/// Fig.30 (lower panel). Constructed to match the paper's description of Fig. 30 (the paper gives
/// no numbers): the blacks' reaction curve cuts the capacity line at b = 12.5 (the in-tipping
/// point), so a full all-white area stays white until something brings in about 12.5 blacks;
/// from (85, 15) the area tips to all black and full.
fn fig30_lower() -> Preset {
    Preset {
        name: "fig30_lower",
        description: "Constructed to match the paper's description of Fig. 30 (the paper gives no numbers): lower panel. C=100; W linear (R_max=2, 100); B linear (R_max=8, 100). In-tipping point b=12.5: all white stays all white; from (85, 15) it tips to all black.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 2.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 8.0, pop_max: 100.0 },
            capacity: Some(100.0),
        },
        default_turnover: 0.02,
        default_init: (100.0, 0.0),
    }
}

/// Fig.31 (middle panel). Constructed to match the paper's description of Fig. 31 (the paper gives
/// no numbers): the blacks (50) are too few to fill the area (C = 100), whites are content nowhere
/// on the capacity line, and blacks are content on b in [15.25, 41.0]. The whites leave and the
/// area ends all black with 50 dwellings vacant.
fn fig31_middle() -> Preset {
    Preset {
        name: "fig31_middle",
        description: "Constructed to match the paper's description of Fig. 31 (the paper gives no numbers): middle panel. C=100; W linear (R_max=1, 100); B linear (R_max=8, 50). The blacks cannot fill the area: it ends all black, half empty.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 1.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::Linear { r_max: 8.0, pop_max: 50.0 },
            capacity: Some(100.0),
        },
        default_turnover: 0.0,
        default_init: (80.0, 20.0),
    }
}

/// Fig.31 (lower panel). Constructed to match the paper's description of Fig. 31 (the paper gives
/// no numbers): only 20 blacks, none of whom accepts a ratio below 5:1; the whites stop leaving at
/// about 72 and the area stays mixed with some dwellings vacant.
fn fig31_lower() -> Preset {
    Preset {
        name: "fig31_lower",
        description: "Constructed to match the paper's description of Fig. 31 (the paper gives no numbers): lower panel. C=100; W linear (R_max=1, 100); B piecewise (5,0),(10,20), 20. Ends mixed near (72.4, 20) with vacancies.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::Linear { r_max: 1.0, pop_max: 100.0 },
            b_schedule: ToleranceSchedule::PiecewiseLinear {
                points: vec![(5.0, 0.0), (10.0, 20.0)],
                pop_max: 20.0,
            },
            capacity: Some(100.0),
        },
        default_turnover: 0.0,
        default_init: (85.0, 15.0),
    }
}

/// Fig.32. Constructed to match the paper's description of Fig. 32 (the paper gives no numbers):
/// 20 whites accept no blacks at all, so the whites' reaction curve is multi-peaked — a small hump
/// near w = 10, rising on w in [20, 80], and 0 above w = 80. On the capacity line the whites are
/// content again on b in [20, 34.35]: the white evacuation stops there. Without turnover the area
/// stays mixed and full at (80, 20); with turnover 0.02 b passes 34.35 and it tips to all black.
fn fig32() -> Preset {
    Preset {
        name: "fig32",
        description: "Constructed to match the paper's description of Fig. 32 (the paper gives no numbers): C=100; W piecewise (0,20),(0.5,20),(0.6,80),(2,100), 100; B as in fig30_upper. The white evacuation stops on b in [20, 34.35]: mixed and full at (80, 20) without turnover.",
        phase: PhaseConfig {
            w_schedule: ToleranceSchedule::PiecewiseLinear {
                points: vec![(0.0, 20.0), (0.5, 20.0), (0.6, 80.0), (2.0, 100.0)],
                pop_max: 100.0,
            },
            b_schedule: tolerant_tail_black(),
            capacity: Some(100.0),
        },
        default_turnover: 0.0,
        default_init: (97.0, 3.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytic::phase::{Equilibrium, EquilibriumKind, Stability};

    /// Every preset in `all_names` can be resolved by `lookup`, and its name matches.
    #[test]
    fn all_names_resolve() {
        for name in all_names() {
            let p = lookup(name).unwrap_or_else(|| panic!("cannot resolve preset {}", name));
            assert_eq!(p.name, name);
            assert!(!p.description.is_empty());
        }
    }

    /// An unknown name returns None.
    #[test]
    fn unknown_name_is_none() {
        assert!(lookup("fig99").is_none());
    }

    /// The presets that are not figures of the paper keep their former parameters under
    /// their new names, and the former `fig23`–`fig29` names no longer resolve.
    #[test]
    fn schedule_variant_presets_have_expected_shape() {
        for old in [
            "fig23", "fig24", "fig25", "fig26", "fig27", "fig28", "fig29",
        ] {
            assert!(lookup(old).is_none(), "{old} must not resolve any more");
            assert!(!all_names().contains(&old));
        }
        for name in [
            "quota_b30",
            "asymmetric_tolerance",
            "zero_tolerance_intercept",
            "capacity_120",
            "s_shaped_cdf",
            "tolerant_minority",
            "quota_b20",
        ] {
            let p = lookup(name).unwrap();
            assert!(
                p.description.starts_with("Not a figure of the paper:"),
                "{name}: {}",
                p.description
            );
            assert!(!p.description.contains("Fig."), "{name}: {}", p.description);
        }
        // quota_b30: B pop_max=30.
        let q30 = lookup("quota_b30").unwrap();
        assert!(matches!(
            q30.phase.w_schedule,
            ToleranceSchedule::Linear {
                r_max: 2.0,
                pop_max: 100.0
            }
        ));
        assert!(matches!(
            q30.phase.b_schedule,
            ToleranceSchedule::Linear {
                r_max: 2.0,
                pop_max: 30.0
            }
        ));
        // asymmetric_tolerance: W R_max=2, B R_max=1.
        let asym = lookup("asymmetric_tolerance").unwrap();
        assert!(matches!(
            (asym.phase.w_schedule, asym.phase.b_schedule),
            (
                ToleranceSchedule::Linear { r_max: 2.0, .. },
                ToleranceSchedule::Linear { r_max: 1.0, .. }
            )
        ));
        // zero_tolerance_intercept: affine intercept=10, slope=30.
        assert!(matches!(
            lookup("zero_tolerance_intercept").unwrap().phase.w_schedule,
            ToleranceSchedule::Affine {
                intercept_pop: 10.0,
                slope: 30.0,
                pop_max: 100.0
            }
        ));
        // capacity_120: capacity constraint.
        assert_eq!(lookup("capacity_120").unwrap().phase.capacity, Some(120.0));
        // s_shaped_cdf: piecewise linear with five points.
        match lookup("s_shaped_cdf").unwrap().phase.w_schedule {
            ToleranceSchedule::PiecewiseLinear { points, .. } => assert_eq!(points.len(), 5),
            _ => panic!("s_shaped_cdf should use PiecewiseLinear schedules"),
        }
        // tolerant_minority: B R_max=4, pop_max=50.
        assert!(matches!(
            lookup("tolerant_minority").unwrap().phase.b_schedule,
            ToleranceSchedule::Linear {
                r_max: 4.0,
                pop_max: 50.0
            }
        ));
        // quota_b20: strict quota (B pop_max=20).
        assert_eq!(
            lookup("quota_b20").unwrap().phase.b_schedule.pop_max(),
            20.0
        );
    }

    /// fig18–fig22 carry the schedules of the figures of the same number in the paper.
    #[test]
    fn paper_figure_presets_match_the_paper() {
        let lin = |r_max: f64, pop_max: f64| ToleranceSchedule::Linear { r_max, pop_max };
        let cases = [
            ("fig18", lin(2.0, 100.0), lin(2.0, 50.0)),
            ("fig19", lin(5.0, 100.0), lin(5.0, 100.0)),
            ("fig20", lin(5.0, 100.0), lin(5.0, 50.0)),
            ("fig21", lin(2.0, 100.0), lin(2.0, 100.0)),
            (
                "fig22",
                ToleranceSchedule::PiecewiseLinear {
                    points: vec![(0.0, 60.0), (3.0, 60.0), (5.0, 100.0)],
                    pop_max: 100.0,
                },
                lin(5.0, 50.0),
            ),
        ];
        for (name, w, b) in cases {
            let p = lookup(name).unwrap();
            assert_eq!(p.phase.w_schedule, w, "{name} W");
            assert_eq!(p.phase.b_schedule, b, "{name} B");
            assert_eq!(p.phase.capacity, None, "{name} capacity");
        }
        assert_eq!(lookup("fig19").unwrap().default_init, (50.0, 50.0));
    }

    /// Fig.22 W schedule: R_W(w) = 5 - w/20 on [0, 40] and 0 beyond.
    #[test]
    fn fig22_white_marginal_tolerance() {
        let w = lookup("fig22").unwrap().phase.w_schedule;
        let close = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(close(w.marginal_tolerance(0.0), 5.0));
        assert!(close(w.marginal_tolerance(20.0), 4.0));
        assert!(close(w.marginal_tolerance(40.0), 3.0));
        assert!(close(w.marginal_tolerance(41.0), 0.0));
    }

    fn mixed(name: &str) -> Vec<Equilibrium> {
        lookup(name)
            .unwrap()
            .phase
            .equilibria()
            .into_iter()
            .filter(|e| e.kind == EquilibriumKind::Mixed)
            .collect()
    }

    /// Fig.19: the symmetric crossing (80, 80) is a stable mixed equilibrium.
    #[test]
    fn fig19_mixed_80_80_is_stable() {
        let m = mixed("fig19");
        assert!(
            m.iter().any(|e| (e.w - 80.0).abs() < 1e-3
                && (e.b - 80.0).abs() < 1e-3
                && e.stability == Stability::Stable),
            "{m:?}"
        );
    }

    /// Fig.20: no stable mixed equilibrium; one unstable crossing near (10.70, 47.76).
    #[test]
    fn fig20_has_no_stable_mixed() {
        let m = mixed("fig20");
        assert!(m.iter().all(|e| e.stability != Stability::Stable), "{m:?}");
        assert!(
            m.iter().any(|e| (e.w - 10.70).abs() < 0.01
                && (e.b - 47.76).abs() < 0.01
                && e.stability == Stability::Unstable),
            "{m:?}"
        );
    }

    /// Fig.21: the mixed point (50, 50) is unstable and nothing mixed is stable.
    #[test]
    fn fig21_mixed_50_50_is_unstable() {
        let m = mixed("fig21");
        assert!(
            m.iter().any(|e| (e.w - 50.0).abs() < 1e-3
                && (e.b - 50.0).abs() < 1e-3
                && e.stability == Stability::Unstable),
            "{m:?}"
        );
        assert!(m.iter().all(|e| e.stability != Stability::Stable), "{m:?}");
    }

    /// Fig.22: limiting W to its 40 most tolerant members yields a stable mixed
    /// equilibrium at W = 40 (paper: near (40, 40)).
    #[test]
    fn fig22_has_stable_mixed_near_40_40() {
        let m = mixed("fig22");
        assert!(
            m.iter().any(|e| (e.w - 40.0).abs() < 0.1
                && (e.b - 40.0).abs() < 0.1
                && e.stability == Stability::Stable),
            "{m:?}"
        );
    }

    /// From their default initial values, fig19 and fig22 settle at their stable mixed equilibria.
    #[test]
    fn fig19_and_fig22_converge_to_stable_mix() {
        use crate::analytic::dynamics::{integrate, DynamicsConfig};
        for (name, target) in [("fig19", (80.0, 80.0)), ("fig22", (40.0, 40.0))] {
            let p = lookup(name).unwrap();
            let r = integrate(&p.phase, &DynamicsConfig::default(), p.default_init);
            let last = r.history.last().unwrap();
            assert!(
                (last.w - target.0).abs() < 0.1 && (last.b - target.1).abs() < 0.1,
                "{name}: ({}, {})",
                last.w,
                last.b
            );
        }
    }

    /// The tipping presets of Figs. 30–32: C = 100, constructed shapes (the paper gives no numbers),
    /// and the former names no longer resolve.
    #[test]
    fn tipping_presets_are_constructed_with_capacity_100() {
        for old in ["fig30a", "fig30b", "fig31"] {
            assert!(lookup(old).is_none(), "{old} must not resolve any more");
        }
        let cases = [
            ("fig30_upper", (100.0, 0.0), 0.02),
            ("fig30_lower", (100.0, 0.0), 0.02),
            ("fig31_middle", (80.0, 20.0), 0.0),
            ("fig31_lower", (85.0, 15.0), 0.0),
            ("fig32", (97.0, 3.0), 0.0),
        ];
        for (name, init, turnover) in cases {
            let p = lookup(name).unwrap();
            assert_eq!(p.phase.capacity, Some(100.0), "{name}");
            assert_eq!(p.default_init, init, "{name}");
            assert_eq!(p.default_turnover, turnover, "{name}");
            assert!(
                p.description
                    .starts_with("Constructed to match the paper's description of Fig. 3"),
                "{name}: {}",
                p.description
            );
            assert!(
                p.description.contains("the paper gives no numbers"),
                "{name}"
            );
        }
        // fig30_upper and fig32 share the blacks' schedule with the tolerant tail (R up to 200).
        assert_eq!(
            lookup("fig30_upper").unwrap().phase.b_schedule,
            lookup("fig32").unwrap().phase.b_schedule
        );
        let b = lookup("fig30_upper").unwrap().phase.b_schedule;
        assert!((b.marginal_tolerance(1.0) - 181.0).abs() < 1e-9);
        // The BNM presets keep turnover 0.
        for name in ["fig18", "fig19", "fig20", "fig21", "fig22", "capacity_120"] {
            assert_eq!(lookup(name).unwrap().default_turnover, 0.0, "{name}");
        }
    }
}
