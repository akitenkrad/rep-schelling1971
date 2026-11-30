//! Tipping model (Schelling 1971 §4, pp.181--186).
//!
//! Applies the bounded-neighborhood model (BNM) to an area with a fixed number of dwellings $C$.
//! The paper discusses Figs. 30--32 entirely through the position of the two reaction curves relative
//! to the capacity line $W + B = C$; [`analyze_capacity_line`] computes exactly that.
//! On top of the BNM dynamics (with the shared capacity and turnover step
//! [`super::dynamics::apply_flows`]) it adds:
//! - **Speculative exit (Speculation)**: Expectation-based early exit, allowing agents to exit based on forecasts even when the current ratio is tolerable.
//! - **Flow-rate asymmetry (FlowAsymmetry)**: Entry and exit rates differ by group and direction.
//! - **Channeling (channeling)**: Represents the concentration of tipping in small neighborhoods with clear boundaries
//!   as a reduction in effective capacity.
//! - **Capacity-line analysis ([`CapacityLineAnalysis`])** and the **end state ([`EndState`])** of a trajectory.

use serde::{Deserialize, Serialize};

use super::dynamics::{
    apply_flows, flow_params, integrate_observed_with, DynamicsConfig, FlowLimits, FlowState,
    SatisfactionGrid, Trajectory, TrajectoryPoint,
};
use super::phase::PhaseConfig;

// ---------------------------------------------------------------------------
// Speculative exit
// ---------------------------------------------------------------------------

/// Expectation-formation model.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Speculation {
    /// No speculation. Tolerance is judged using only the current ratio.
    #[default]
    None,
    /// Linear extrapolation: expected $B_t^e = B_t + \alpha \cdot \dot B_{t-1}$.
    /// Uses $B_t^e$ instead of $B_t$ for the tolerance judgment, allowing early exit when future deterioration is forecast.
    Linear { alpha: f64 },
    /// Extrapolates by linear regression over the previous window steps. weight is in 0..=1,
    /// $B_t^e = B_t + \text{weight} \cdot \text{trend}$.
    Trend { window: usize, weight: f64 },
}

// ---------------------------------------------------------------------------
// Flow-rate asymmetry
// ---------------------------------------------------------------------------

/// Specifies entry and exit rates by group and direction.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct FlowAsymmetry {
    pub w_inflow: f64,
    pub w_outflow: f64,
    pub b_inflow: f64,
    pub b_outflow: f64,
}

impl Default for FlowAsymmetry {
    fn default() -> Self {
        FlowAsymmetry {
            w_inflow: 1.0,
            w_outflow: 1.0,
            b_inflow: 1.0,
            b_outflow: 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Tipping configuration
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TippingConfig {
    pub phase: PhaseConfig,
    pub dynamics: DynamicsConfig,
    pub speculation: Speculation,
    pub asymmetry: Option<FlowAsymmetry>,
    /// Reduces effective capacity to `phase.capacity * channeling`.
    /// Disabled by None or 1.0. Smaller values represent clearer neighborhood boundaries and make tipping more likely.
    pub channeling: Option<f64>,
}

impl TippingConfig {
    /// Integrates the trajectory. The speculation term and asymmetry are handled by a dedicated routine rather than dynamics::integrate.
    ///
    /// Unobserved entry point used by tests (because this is a binary crate, it appears unused to
    /// `cargo build`).
    #[allow(dead_code)]
    pub fn integrate(&self, init: (f64, f64)) -> Trajectory {
        self.integrate_observed(init, |_| {})
    }

    /// Phase configuration actually seen by the dynamics: the capacity after channeling
    /// (`capacity * channeling` when `channeling` is in `0..=1`).
    pub fn effective_phase(&self) -> PhaseConfig {
        let mut phase = self.phase.clone();
        if let Some(c) = self.channeling {
            if (0.0..=1.0).contains(&c) {
                phase.capacity = phase.capacity.map(|cap| cap * c);
            }
        }
        phase
    }

    /// Performs the same computation as [`TippingConfig::integrate`] and calls `on_step`
    /// once per step. The argument is the zero-based step number.
    ///
    /// The path without extensions (no speculation or asymmetry) is also delegated to BNM's
    /// [`integrate_observed_with`], so both paths count at the same granularity.
    ///
    /// With a capacity, a group of fewer than one member is judged at $n = 1$ (whether the first
    /// black enters a full all-white area; see [`SatisfactionGrid`]). Without a capacity the
    /// targets are the BNM's.
    pub fn integrate_observed(&self, init: (f64, f64), on_step: impl FnMut(usize)) -> Trajectory {
        // Use the capacity constraint after applying channeling.
        let phase = self.effective_phase();
        let first_member_at_one = phase.capacity.is_some();
        match (self.speculation, self.asymmetry) {
            (Speculation::None, None) => {
                integrate_observed_with(&phase, &self.dynamics, init, first_member_at_one, on_step)
            }
            _ => self.integrate_with_extensions(&phase, init, on_step),
        }
    }

    fn integrate_with_extensions(
        &self,
        phase: &PhaseConfig,
        init: (f64, f64),
        mut on_step: impl FnMut(usize),
    ) -> Trajectory {
        let (mut w, mut b) = init;
        let w_max = phase.w_schedule.pop_max();
        let b_max = phase.b_schedule.pop_max();
        w = w.clamp(0.0, w_max);
        b = b.clamp(0.0, b_max);
        // An initial state above the capacity is first brought onto the capacity line in proportion
        // (the steps themselves never scale residents away; see [`super::dynamics::apply_flows`]).
        if let Some(c) = phase.capacity {
            if w + b > c && w + b > 0.0 {
                let scale = c.max(0.0) / (w + b);
                w *= scale;
                b *= scale;
            }
        }

        let (k_w, k_b, dt) = flow_params(self.dynamics.flow);
        let first_member_at_one = phase.capacity.is_some();
        let w_grid = SatisfactionGrid::new(&phase.w_schedule, first_member_at_one);
        let b_grid = SatisfactionGrid::new(&phase.b_schedule, first_member_at_one);
        let limits = FlowLimits {
            turnover: self.dynamics.turnover,
            dt,
            w_max,
            b_max,
            capacity: phase.capacity,
        };

        let mut history = Vec::with_capacity(self.dynamics.max_steps + 1);
        let mut t = 0.0;
        history.push(TrajectoryPoint { t, w, b });

        let mut converged = false;
        let mut converged_step: Option<usize> = None;

        // Past history for expectation formation (for the window).
        let mut prev_w = w;
        let mut prev_b = b;

        for step in 0..self.dynamics.max_steps {
            // Expected values (after applying the speculation model).
            let (b_eff, w_eff) = self.apply_speculation(&history, prev_w, prev_b, w, b);

            // Targets from the satisfied sets, judged against the expected value of the other group.
            let w_target = w_grid.target(b_eff, w);
            let b_target = b_grid.target(w_eff, b);

            // Flow rates (asymmetry).
            let asym = self.asymmetry.unwrap_or_default();
            let w_rate = if w_target >= w {
                k_w * asym.w_inflow * (w_target - w)
            } else {
                k_w * asym.w_outflow * (w_target - w) // Negative value.
            };
            let b_rate = if b_target >= b {
                k_b * asym.b_inflow * (b_target - b)
            } else {
                k_b * asym.b_outflow * (b_target - b)
            };

            // Exit, turnover and capacity: the same step as BNM.
            let (w_next, b_next) = apply_flows(FlowState { w, b }, w_rate, b_rate, limits);

            let delta = (w_next - w).abs().max((b_next - b).abs());
            // Use speed rather than displacement for the criterion (to make it independent of $dt$;
            // see [`super::dynamics::DynamicsConfig::convergence_tol`]).
            let speed = delta / dt;
            prev_w = w;
            prev_b = b;
            w = w_next;
            b = b_next;
            t += dt;
            history.push(TrajectoryPoint { t, w, b });
            on_step(step);

            if speed < self.dynamics.convergence_tol {
                converged = true;
                converged_step = Some(step + 1);
                break;
            }
        }

        // Equilibrium nearest to the endpoint (simple reimplementation because the dynamics helper is private).
        let final_eq = phase
            .equilibria()
            .into_iter()
            .map(|e| {
                let d2 = (e.w - w).powi(2) + (e.b - b).powi(2);
                (d2, e)
            })
            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
            .filter(|(d2, _)| {
                let scale = (phase.w_schedule.pop_max() + phase.b_schedule.pop_max()).max(1.0);
                d2.sqrt() < 0.05 * scale
            })
            .map(|(_, e)| e);

        Trajectory {
            history,
            converged,
            converged_step,
            final_equilibrium: final_eq,
        }
    }

    /// Computes the "effective value of the other group used for the tolerance judgment" through the speculation term.
    /// Returns (effective B value, effective W value). In the ordinary BNM, these equal (B, W).
    fn apply_speculation(
        &self,
        history: &[TrajectoryPoint],
        prev_w: f64,
        prev_b: f64,
        w: f64,
        b: f64,
    ) -> (f64, f64) {
        match self.speculation {
            Speculation::None => (b, w),
            Speculation::Linear { alpha } => {
                let dw = w - prev_w;
                let db = b - prev_b;
                let b_eff = b + alpha * db;
                let w_eff = w + alpha * dw;
                (b_eff, w_eff)
            }
            Speculation::Trend { window, weight } => {
                if history.len() < window.max(2) {
                    return (b, w);
                }
                let recent = &history[history.len() - window..];
                let n = recent.len() as f64;
                let mean_t: f64 = recent.iter().map(|p| p.t).sum::<f64>() / n;
                let mean_w: f64 = recent.iter().map(|p| p.w).sum::<f64>() / n;
                let mean_b: f64 = recent.iter().map(|p| p.b).sum::<f64>() / n;
                let denom: f64 = recent.iter().map(|p| (p.t - mean_t).powi(2)).sum();
                if denom < 1e-12 {
                    return (b, w);
                }
                let slope_w: f64 = recent
                    .iter()
                    .map(|p| (p.t - mean_t) * (p.w - mean_w))
                    .sum::<f64>()
                    / denom;
                let slope_b: f64 = recent
                    .iter()
                    .map(|p| (p.t - mean_t) * (p.b - mean_b))
                    .sum::<f64>()
                    / denom;
                let b_eff = b + weight * slope_b;
                let w_eff = w + weight * slope_w;
                (b_eff, w_eff)
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Capacity-line analysis (paper pp.181--186, Figs. 30--32)
// ---------------------------------------------------------------------------

/// Number of grid intervals on the capacity line used by [`analyze_capacity_line`].
const CAPACITY_LINE_GRID: usize = 20_000;

/// Position of the two reaction curves relative to the capacity line $W + B = C$.
///
/// Points on the line are $(W, B) = (C - b, b)$ for $b \in (0, C]$, restricted to $W \le N_W$ and
/// $b \le N_B$. Whites are content when $b \le B_W(C - b)$, blacks when
/// $C - b \le W_B(\max(b, 1))$ (the first black is judged at $b = 1$).
/// Segments are closed intervals of $b$; a segment that starts at the lower end of the valid range
/// is reported from that end (e.g. 0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapacityLineAnalysis {
    /// Number of dwellings $C$ used for the analysis.
    pub capacity: f64,
    /// Ranges of $b$ on the capacity line where whites are content.
    pub white_content_segments: Vec<(f64, f64)>,
    /// Ranges of $b$ on the capacity line where blacks are content.
    pub black_content_segments: Vec<(f64, f64)>,
    /// Start of the first black-content range: where the blacks' reaction curve cuts the
    /// capacity line (paper p.183).
    pub in_tipping_point: Option<f64>,
    /// `in_tipping_point <= 1`: blacks come in from the very first one, i.e. the blacks' curve
    /// "encloses the lower righthand point" (the all-white full area).
    pub encloses_all_white: bool,
    /// Start of the first range where whites are not content: where the whites' reaction curve
    /// falls below the capacity line.
    pub out_tipping_point: Option<f64>,
    /// White-content ranges beyond `out_tipping_point`: levels at which the white evacuation stops
    /// (paper Fig. 32).
    pub evacuation_stops: Vec<(f64, f64)>,
    /// $N_B \ge C$: the blacks alone can fill the area (the difference between Figs. 30 and 31).
    pub minority_fills_capacity: bool,
}

/// One sample of the capacity line (rows of `capacity_line.csv`).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CapacityLineRow {
    pub b: f64,
    pub w: f64,
    pub white_content: bool,
    pub black_content: bool,
}

/// Capacity used by the capacity-line analysis: the phase's capacity, or $W_{\max}$ without one.
pub fn analysis_capacity(phase: &PhaseConfig) -> f64 {
    phase.capacity.unwrap_or_else(|| phase.w_schedule.pop_max())
}

fn white_content(phase: &PhaseConfig, capacity: f64, b: f64) -> bool {
    b <= phase.w_reaction().max_other(capacity - b)
}

fn black_content(phase: &PhaseConfig, capacity: f64, b: f64) -> bool {
    capacity - b <= phase.b_reaction().max_other(b.max(1.0))
}

/// Valid range $(b_{lo}, b_{hi}]$ of $b$ on the capacity line.
fn capacity_line_range(phase: &PhaseConfig, capacity: f64) -> (f64, f64) {
    let lo = (capacity - phase.w_schedule.pop_max()).max(0.0);
    let hi = capacity.min(phase.b_schedule.pop_max());
    (lo, hi)
}

/// Closed ranges of $b \in (lo, hi]$ where `pred` holds. Each inner boundary is refined by bisection
/// and reported on the side where `pred` holds.
fn segments(lo: f64, hi: f64, pred: impl Fn(f64) -> bool) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    if hi <= lo {
        return out;
    }
    let at = |k: usize| lo + (hi - lo) * (k as f64) / (CAPACITY_LINE_GRID as f64);
    let refine = |mut yes: f64, mut no: f64| -> f64 {
        for _ in 0..60 {
            let mid = 0.5 * (yes + no);
            if pred(mid) {
                yes = mid;
            } else {
                no = mid;
            }
        }
        yes
    };
    let mut start: Option<f64> = None;
    let mut prev_b = lo;
    let mut prev_ok = false;
    for k in 1..=CAPACITY_LINE_GRID {
        let b = if k == CAPACITY_LINE_GRID { hi } else { at(k) };
        let ok = pred(b);
        match (start, ok) {
            (None, true) => {
                start = Some(if k == 1 { lo } else { refine(b, prev_b) });
            }
            (Some(s), false) if prev_ok => {
                out.push((s, refine(prev_b, b)));
                start = None;
            }
            _ => {}
        }
        prev_b = b;
        prev_ok = ok;
    }
    if let Some(s) = start {
        out.push((s, hi));
    }
    out
}

/// Analyses the capacity line $W + B = C$ (see [`CapacityLineAnalysis`]).
pub fn analyze_capacity_line(phase: &PhaseConfig, capacity: f64) -> CapacityLineAnalysis {
    let (lo, hi) = capacity_line_range(phase, capacity);
    let white = segments(lo, hi, |b| white_content(phase, capacity, b));
    let black = segments(lo, hi, |b| black_content(phase, capacity, b));
    let white_not = segments(lo, hi, |b| !white_content(phase, capacity, b));

    let in_tipping_point = black.first().map(|s| s.0);
    let out_tipping_point = white_not.first().map(|s| s.0);
    let evacuation_stops = match out_tipping_point {
        Some(p) => white.iter().copied().filter(|s| s.0 > p).collect(),
        None => Vec::new(),
    };
    CapacityLineAnalysis {
        capacity,
        white_content_segments: white,
        black_content_segments: black,
        in_tipping_point,
        encloses_all_white: in_tipping_point.is_some_and(|p| p <= 1.0),
        out_tipping_point,
        evacuation_stops,
        minority_fills_capacity: phase.b_schedule.pop_max() >= capacity,
    }
}

/// Samples the capacity line at `n_intervals + 1` equally spaced values of $b$ over its valid range.
pub fn sample_capacity_line(
    phase: &PhaseConfig,
    capacity: f64,
    n_intervals: usize,
) -> Vec<CapacityLineRow> {
    let (lo, hi) = capacity_line_range(phase, capacity);
    if hi < lo || n_intervals == 0 {
        return Vec::new();
    }
    (0..=n_intervals)
        .map(|i| {
            let b = lo + (hi - lo) * (i as f64) / (n_intervals as f64);
            CapacityLineRow {
                b,
                w: capacity - b,
                white_content: white_content(phase, capacity, b),
                black_content: black_content(phase, capacity, b),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// End state of a trajectory
// ---------------------------------------------------------------------------

/// Kind of end state. A group with fewer than 0.5 members counts as absent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndKind {
    AllWhite,
    AllBlack,
    Mixed,
    Empty,
}

/// Where a trajectory ends, relative to the capacity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct EndState {
    pub kind: EndKind,
    pub w: f64,
    pub b: f64,
    /// $C - W - B$.
    pub vacant: f64,
    /// `vacant < 0.5`.
    pub full: bool,
}

/// Classifies the end point $(W, B)$ against the capacity $C$.
pub fn end_state(w: f64, b: f64, capacity: f64) -> EndState {
    let kind = match (w >= 0.5, b >= 0.5) {
        (true, true) => EndKind::Mixed,
        (true, false) => EndKind::AllWhite,
        (false, true) => EndKind::AllBlack,
        (false, false) => EndKind::Empty,
    };
    let vacant = capacity - w - b;
    EndState {
        kind,
        w,
        b,
        vacant,
        full: vacant < 0.5,
    }
}

/// Contents of `tipping_analysis.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TippingAnalysis {
    pub capacity_line: CapacityLineAnalysis,
    pub end_state: EndState,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analytic::phase::EquilibriumKind;
    use crate::analytic::preset;
    use crate::analytic::tolerance::ToleranceSchedule;

    fn fig18_phase() -> PhaseConfig {
        PhaseConfig {
            w_schedule: ToleranceSchedule::Linear {
                r_max: 2.0,
                pop_max: 100.0,
            },
            b_schedule: ToleranceSchedule::Linear {
                r_max: 2.0,
                pop_max: 50.0,
            },
            capacity: None,
        }
    }

    /// No speculation or asymmetry → the same trajectory as BNM.
    #[test]
    fn no_extensions_matches_bnm() {
        let cfg = TippingConfig {
            phase: fig18_phase(),
            dynamics: DynamicsConfig::default(),
            speculation: Speculation::None,
            asymmetry: None,
            channeling: None,
        };
        let traj = cfg.integrate((90.0, 5.0));
        assert!(traj.converged);
        assert_eq!(
            traj.final_equilibrium.map(|e| e.kind),
            Some(EquilibriumKind::AllWhite)
        );
    }

    /// With speculation: for alpha around 0.5, the trajectory still reaches the correct convergence destination (without diverging).
    #[test]
    fn linear_speculation_does_not_diverge() {
        let cfg = TippingConfig {
            phase: fig18_phase(),
            dynamics: DynamicsConfig::default(),
            speculation: Speculation::Linear { alpha: 0.5 },
            asymmetry: None,
            channeling: None,
        };
        let traj = cfg.integrate((90.0, 5.0));
        let last = traj.history.last().unwrap();
        // The endpoint should be near an extreme point.
        assert!(last.w > 80.0 || last.b > 40.0);
    }

    /// Flow-rate asymmetry: slowing B inflow delays B entry so much that it is overwhelmed by W,
    /// strengthening the tendency toward all_white (an extreme case).
    #[test]
    fn asymmetric_flow_changes_outcome_for_borderline_init() {
        // No speculation; inflow W=2.0, B=0.1 → W has an overwhelming advantage.
        let cfg = TippingConfig {
            phase: fig18_phase(),
            dynamics: DynamicsConfig::default(),
            speculation: Speculation::None,
            asymmetry: Some(FlowAsymmetry {
                w_inflow: 2.0,
                w_outflow: 1.0,
                b_inflow: 0.1,
                b_outflow: 1.0,
            }),
            channeling: None,
        };
        let traj = cfg.integrate((20.0, 20.0));
        // Even from initial conditions near the center, W-dominant inflow leads toward all_white.
        let last = traj.history.last().unwrap();
        assert!(last.w > last.b);
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 0.5
    }

    fn seg_close(got: &[(f64, f64)], want: &[(f64, f64)]) -> bool {
        got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| close(g.0, w.0) && close(g.1, w.1))
    }

    /// Runs a preset as `tipping` does (preset default init and turnover unless overridden).
    fn run_preset(
        name: &str,
        init: Option<(f64, f64)>,
        turnover: Option<f64>,
    ) -> (CapacityLineAnalysis, EndState) {
        let p = preset::lookup(name).unwrap();
        let cfg = TippingConfig {
            phase: p.phase.clone(),
            dynamics: DynamicsConfig {
                turnover: turnover.unwrap_or(p.default_turnover),
                max_steps: 20_000,
                ..Default::default()
            },
            speculation: Speculation::None,
            asymmetry: None,
            channeling: None,
        };
        let phase = cfg.effective_phase();
        let c = analysis_capacity(&phase);
        let analysis = analyze_capacity_line(&phase, c);
        let traj = cfg.integrate(init.unwrap_or(p.default_init));
        assert!(traj.converged, "{name}: trajectory should converge");
        let last = traj.history.last().unwrap();
        (analysis, end_state(last.w, last.b, c))
    }

    /// Fig.30 upper panel: blacks come in from the first one; whites content up to b = 50;
    /// with turnover the area tips to all black and full.
    #[test]
    fn fig30_upper_capacity_line_and_end_state() {
        let (a, e) = run_preset("fig30_upper", None, None);
        assert_eq!(a.capacity, 100.0);
        assert!(
            seg_close(&a.white_content_segments, &[(0.0, 50.0)]),
            "{a:?}"
        );
        // The first black is judged at b = 1 (W_B(1) ≈ 181 ≥ 99), so blacks are content on the
        // whole line.
        assert!(
            seg_close(&a.black_content_segments, &[(0.0, 100.0)]),
            "{a:?}"
        );
        assert!(a.encloses_all_white);
        assert!(close(a.out_tipping_point.unwrap(), 50.0));
        assert!(a.evacuation_stops.is_empty());
        assert!(a.minority_fills_capacity);
        assert_eq!(e.kind, EndKind::AllBlack, "{e:?}");
        assert!(e.full && close(e.b, 100.0), "{e:?}");
    }

    /// Fig.30 lower panel: in-tipping point b = 12.5; all white stays all white, (85, 15) tips.
    #[test]
    fn fig30_lower_capacity_line_and_end_state() {
        let (a, e) = run_preset("fig30_lower", None, None);
        assert!(close(a.in_tipping_point.unwrap(), 12.5), "{a:?}");
        assert!(!a.encloses_all_white);
        assert!(
            seg_close(&a.black_content_segments, &[(12.5, 100.0)]),
            "{a:?}"
        );
        assert!(close(a.out_tipping_point.unwrap(), 50.0));
        assert_eq!(e.kind, EndKind::AllWhite, "{e:?}");
        assert!(e.full);
        let (_, e) = run_preset("fig30_lower", Some((85.0, 15.0)), None);
        assert_eq!(e.kind, EndKind::AllBlack, "{e:?}");
        assert!(e.full && close(e.b, 100.0), "{e:?}");
    }

    /// Fig.31 middle panel: whites content nowhere, blacks on [15.25, 41.0]; ends all black, half empty.
    #[test]
    fn fig31_middle_capacity_line_and_end_state() {
        let (a, e) = run_preset("fig31_middle", None, None);
        assert!(a.white_content_segments.is_empty(), "{a:?}");
        assert!(close(a.out_tipping_point.unwrap(), 0.0));
        assert!(
            seg_close(&a.black_content_segments, &[(15.25, 41.0)]),
            "{a:?}"
        );
        assert!(close(a.in_tipping_point.unwrap(), 15.25));
        assert!(!a.minority_fills_capacity);
        assert_eq!(e.kind, EndKind::AllBlack, "{e:?}");
        assert!(
            close(e.b, 50.0) && close(e.vacant, 50.0) && !e.full,
            "{e:?}"
        );
    }

    /// Fig.31 lower panel: ends mixed at (72.4, 20.0) with 7.6 dwellings vacant.
    #[test]
    fn fig31_lower_capacity_line_and_end_state() {
        let (a, e) = run_preset("fig31_lower", None, None);
        assert!(a.white_content_segments.is_empty(), "{a:?}");
        assert!(!a.minority_fills_capacity);
        assert_eq!(e.kind, EndKind::Mixed, "{e:?}");
        assert!(
            close(e.w, 72.4) && close(e.b, 20.0) && close(e.vacant, 7.6),
            "{e:?}"
        );
        assert!(!e.full);
    }

    /// Fig.32: the white evacuation stops on b ∈ [20, 34.35]; without turnover the area stays mixed
    /// and full at (80, 20), with turnover 0.02 it tips to all black.
    #[test]
    fn fig32_capacity_line_and_end_state() {
        let (a, e) = run_preset("fig32", None, None);
        assert!(
            seg_close(&a.white_content_segments, &[(20.0, 34.35)]),
            "{a:?}"
        );
        assert!(close(a.out_tipping_point.unwrap(), 0.0));
        assert!(seg_close(&a.evacuation_stops, &[(20.0, 34.35)]), "{a:?}");
        assert!(a.encloses_all_white);
        assert_eq!(e.kind, EndKind::Mixed, "{e:?}");
        assert!(close(e.w, 80.0) && close(e.b, 20.0) && e.full, "{e:?}");
        let (_, e) = run_preset("fig32", None, Some(0.02));
        assert_eq!(e.kind, EndKind::AllBlack, "{e:?}");
        assert!(close(e.b, 100.0) && e.full, "{e:?}");
    }

    /// The fig32 W reaction curve is multi-peaked. Without the capacity the phase-plane search
    /// finds the crossing (80, 40), where the whites' curve drops to 0, and does not call it stable;
    /// with C = 100 it lies beyond the capacity line and is dropped.
    #[test]
    fn fig32_equilibria_on_a_multi_peaked_curve() {
        use crate::analytic::phase::Stability;
        let p = preset::lookup("fig32").unwrap();
        let mut open = p.phase.clone();
        open.capacity = None;
        let eqs = open.equilibria();
        let cross = eqs
            .iter()
            .find(|e| e.kind == EquilibriumKind::Mixed && close(e.w, 80.0) && close(e.b, 40.0))
            .unwrap_or_else(|| panic!("{eqs:?}"));
        assert_ne!(cross.stability, Stability::Stable);
        assert!(p
            .phase
            .equilibria()
            .iter()
            .all(|e| e.w + e.b <= 100.0 + 1e-9));
    }

    /// End-state classification uses 0.5 as "nobody" and the vacancy C - W - B.
    #[test]
    fn end_state_kinds() {
        assert_eq!(end_state(0.2, 0.3, 100.0).kind, EndKind::Empty);
        assert_eq!(end_state(99.8, 0.2, 100.0).kind, EndKind::AllWhite);
        assert!(end_state(99.8, 0.2, 100.0).full);
        let e = end_state(0.0, 50.0, 100.0);
        assert_eq!(e.kind, EndKind::AllBlack);
        assert!(!e.full && (e.vacant - 50.0).abs() < 1e-12);
        assert_eq!(end_state(40.0, 40.0, 100.0).kind, EndKind::Mixed);
    }

    /// With speculation or asymmetry the capacity is respected in the same way as BNM.
    #[test]
    fn extensions_respect_the_capacity() {
        let p = preset::lookup("fig30_upper").unwrap();
        let cfg = TippingConfig {
            phase: p.phase,
            dynamics: DynamicsConfig {
                turnover: 0.02,
                ..Default::default()
            },
            speculation: Speculation::Linear { alpha: 0.3 },
            asymmetry: None,
            channeling: None,
        };
        let traj = cfg.integrate((100.0, 0.0));
        for pt in &traj.history {
            assert!(pt.w + pt.b <= 100.0 + 1e-9, "({}, {})", pt.w, pt.b);
        }
        let last = traj.history.last().unwrap();
        assert!(last.b > 99.0, "({}, {})", last.w, last.b);
    }
}
