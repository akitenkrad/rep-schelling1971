//! Dynamics engine. Evolves the system on the $(W, B)$ phase plane and returns the trajectory and convergence destination.
//!
//! Each group moves toward a target population given by its satisfied set
//! ([`SatisfactionGrid::target`], valid for reaction curves of any shape). One step of exit, entry,
//! turnover and capacity is [`apply_flows`], shared by the BNM and the tipping model.
//!
//! Provides two implementations:
//! - [`FlowModel::Continuous`]: Continuous-time Euler method. The desired rate is proportional to the
//!   flow coefficients $k_W, k_B$ and the distance from the current population to the target.
//! - [`FlowModel::DiscreteBatch`]: At each step, all excess agents exit and entry fills up to the target
//!   (and up to the vacancy) in one batch, a formulation close to the narrative description in the paper.

use serde::{Deserialize, Serialize};

use super::phase::{Equilibrium, EquilibriumKind, PhaseConfig};
use super::reaction::ReactionCurve;
use super::tolerance::ToleranceSchedule;

/// Flow model.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FlowModel {
    /// Continuous-time Euler method. The desired rate is proportional to the distance from the current
    /// population to its target: $dW = k_W (a_W - W)$, with $a_W$ from [`SatisfactionGrid::target`].
    Continuous { k_w: f64, k_b: f64, dt: f64 },

    /// Discrete batch. At each step, every dissatisfied W agent above the target exits at once,
    /// and W agents enter up to the target as far as the vacancy allows (see [`apply_flows`]).
    /// Symmetrically for B. Equivalent to the continuous update with $k_W = k_B = dt = 1$.
    DiscreteBatch,
}

impl Default for FlowModel {
    fn default() -> Self {
        FlowModel::Continuous {
            k_w: 1.0,
            k_b: 1.0,
            dt: 0.1,
        }
    }
}

/// Dynamics configuration.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct DynamicsConfig {
    pub flow: FlowModel,
    pub max_steps: usize,
    /// Convergence criterion: **speed** $\|(\dot W, \dot B)\|_\infty = \|(\Delta W, \Delta B)\|_\infty / dt
    /// < \text{convergence\_tol}$.
    ///
    /// Do not compare against the one-step displacement $\|(\Delta W, \Delta B)\|_\infty$ itself.
    /// Because displacement is proportional to $dt$, reducing $dt$ makes it more likely to fall below the threshold,
    /// so **refining the time step would incorrectly make the system appear "converged"**
    /// (for example, when running the degenerate symmetric linear $R_{\max} = 3$ case from $(68.67, 64.67)$, $dt = 0.1$
    /// correctly tips to the all-W endpoint, whereas $dt = 0.01$ was treated as converged after
    /// barely moving from the initial value). Using speed makes the criterion independent of $dt$.
    pub convergence_tol: f64,
    /// Turnover rate $\tau$: the share of residents who move away per unit time for reasons that have
    /// nothing to do with the mix (paper p.185, "turnover"). Vacated dwellings are offered to both
    /// groups (see [`apply_flows`]). 0 disables it, which keeps the BNM results unchanged.
    #[serde(default)]
    pub turnover: f64,
}

impl Default for DynamicsConfig {
    fn default() -> Self {
        Self {
            flow: FlowModel::default(),
            max_steps: 5000,
            convergence_tol: 1e-4,
            turnover: 0.0,
        }
    }
}

/// Trajectory: history of $(W, B)$ at each time point.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trajectory {
    pub history: Vec<TrajectoryPoint>,
    pub converged: bool,
    pub converged_step: Option<usize>,
    pub final_equilibrium: Option<Equilibrium>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct TrajectoryPoint {
    pub t: f64,
    pub w: f64,
    pub b: f64,
}

/// Integrates the dynamics from the initial value $(W_0, B_0)$.
pub fn integrate(phase: &PhaseConfig, cfg: &DynamicsConfig, init: (f64, f64)) -> Trajectory {
    integrate_observed(phase, cfg, init, |_| {})
}

/// Performs the same computation as [`integrate`] and calls `on_step` once per step.
///
/// The argument is the zero-based step number. `--max-steps` is an upper bound, not a destination
/// (the loop `break`s on convergence), so a bounded stage using it as the denominator gives a
/// confidently wrong remaining time. The caller should count using an unbounded stage.
pub fn integrate_observed(
    phase: &PhaseConfig,
    cfg: &DynamicsConfig,
    init: (f64, f64),
    on_step: impl FnMut(usize),
) -> Trajectory {
    integrate_observed_with(phase, cfg, init, false, on_step)
}

/// [`integrate_observed`] with the choice of the "first member" rule of [`SatisfactionGrid`].
///
/// The BNM (`bnm`, `bnm-basin`) runs with `first_member_at_one = false`, which keeps its results
/// exactly as before: judging a group of fewer than one member at $n = 1$ lets a group that has
/// almost died out come back (e.g. symmetric linear $R_{\max} = 5$ from (10, 45) would end mixed
/// instead of all B). The tipping model with a capacity uses `true`, so that whether the first black
/// enters a full all-white area is decided at $n = 1$ (paper p.183).
pub fn integrate_observed_with(
    phase: &PhaseConfig,
    cfg: &DynamicsConfig,
    init: (f64, f64),
    first_member_at_one: bool,
    mut on_step: impl FnMut(usize),
) -> Trajectory {
    let (mut w, mut b) = init;
    let w_max = phase.w_schedule.pop_max();
    let b_max = phase.b_schedule.pop_max();
    w = w.clamp(0.0, w_max);
    b = b.clamp(0.0, b_max);
    // An initial state above the capacity is first brought onto the capacity line in proportion
    // (the steps themselves never scale residents away; see [`apply_flows`]).
    if let Some(c) = phase.capacity {
        if w + b > c && w + b > 0.0 {
            let scale = c.max(0.0) / (w + b);
            w *= scale;
            b *= scale;
        }
    }

    let (k_w, k_b, dt) = flow_params(cfg.flow);
    let w_grid = SatisfactionGrid::new(&phase.w_schedule, first_member_at_one);
    let b_grid = SatisfactionGrid::new(&phase.b_schedule, first_member_at_one);

    let mut history = Vec::with_capacity(cfg.max_steps + 1);
    let mut t = 0.0;
    history.push(TrajectoryPoint { t, w, b });

    let mut converged = false;
    let mut converged_step: Option<usize> = None;

    for step in 0..cfg.max_steps {
        let w_target = w_grid.target(b, w);
        let b_target = b_grid.target(w, b);
        let (w_next, b_next) = apply_flows(
            FlowState { w, b },
            k_w * (w_target - w),
            k_b * (b_target - b),
            FlowLimits {
                turnover: cfg.turnover,
                dt,
                w_max,
                b_max,
                capacity: phase.capacity,
            },
        );

        let delta = (w_next - w).abs().max((b_next - b).abs());
        // Use speed rather than displacement for the criterion (to make it independent of $dt$; see [`DynamicsConfig`]).
        let speed = delta / dt;
        w = w_next;
        b = b_next;
        t += dt;
        history.push(TrajectoryPoint { t, w, b });
        on_step(step);

        if speed < cfg.convergence_tol {
            converged = true;
            converged_step = Some(step + 1);
            break;
        }
    }

    let final_equilibrium = nearest_equilibrium(phase, w, b);

    Trajectory {
        history,
        converged,
        converged_step,
        final_equilibrium,
    }
}

/// Returns $(k_W, k_B, dt)$ for a flow model. [`FlowModel::DiscreteBatch`] is the continuous
/// update with $k_W = k_B = dt = 1$: every step moves the whole gap to the target at once.
pub fn flow_params(flow: FlowModel) -> (f64, f64, f64) {
    match flow {
        FlowModel::Continuous { k_w, k_b, dt } => (k_w, k_b, dt),
        FlowModel::DiscreteBatch => (1.0, 1.0, 1.0),
    }
}

/// Current populations passed to [`apply_flows`].
#[derive(Debug, Clone, Copy)]
pub struct FlowState {
    pub w: f64,
    pub b: f64,
}

/// Limits and rates passed to [`apply_flows`].
#[derive(Debug, Clone, Copy)]
pub struct FlowLimits {
    /// Turnover rate $\tau$ (share of residents who move away per unit time for reasons unrelated to the mix).
    pub turnover: f64,
    pub dt: f64,
    pub w_max: f64,
    pub b_max: f64,
    /// Number of dwellings $C$. `None` means no capacity constraint.
    pub capacity: Option<f64>,
}

/// One step of exit, entry and capacity, shared by BNM ([`integrate`]) and the tipping model.
///
/// `rate_w` and `rate_b` are the signed desired rates $dW = k_W (a_W - W)$, $dB = k_B (a_B - B)$.
/// With turnover $\tau$:
/// - **exit** (always carried out, whatever the capacity):
///   $e_W = (\max(0, -dW) + \tau W)\,dt$, giving $W_1 = W - e_W$ (likewise for B);
/// - **desired entry**: $D_W = (\max(0, dW) + [dW \ge 0]\,\tau W)\,dt$ — a group that is
///   still willing to come in replaces the residents who moved away, a group that is leaving does not;
/// - **capacity**: with $C$, the vacancy is $V = \max(0, C - W_1 - B_1)$; if $D_W + D_B > V$,
///   both entries are scaled by $V / (D_W + D_B)$. Residents are never scaled away by the capacity;
/// - $W_2 = \min(N_W, W_1 + D_W)$, $B_2 = \min(N_B, B_1 + D_B)$.
///
/// With no capacity and $\tau = 0$ this is exactly the former update
/// $W_2 = \text{clamp}(W + dW\,dt, 0, N_W)$ (bit for bit).
pub fn apply_flows(state: FlowState, rate_w: f64, rate_b: f64, lim: FlowLimits) -> (f64, f64) {
    let FlowState { w, b } = state;
    let tau = lim.turnover;
    let dt = lim.dt;
    let exit_w = ((-rate_w).max(0.0) + tau * w) * dt;
    let exit_b = ((-rate_b).max(0.0) + tau * b) * dt;
    let w1 = (w - exit_w).max(0.0);
    let b1 = (b - exit_b).max(0.0);

    let mut want_w = (rate_w.max(0.0) + if rate_w >= 0.0 { tau * w } else { 0.0 }) * dt;
    let mut want_b = (rate_b.max(0.0) + if rate_b >= 0.0 { tau * b } else { 0.0 }) * dt;
    if let Some(c) = lim.capacity {
        let vacant = (c - w1 - b1).max(0.0);
        let want = want_w + want_b;
        if want > vacant {
            let scale = if want > 0.0 { vacant / want } else { 0.0 };
            want_w *= scale;
            want_b *= scale;
        }
    }
    let w2 = (w1 + want_w).min(lim.w_max);
    let b2 = (b1 + want_b).min(lim.b_max);
    (w2, b2)
}

/// Whether sampled values rise (weakly) to one maximum and then fall (weakly).
fn is_single_peaked(g: &[f64]) -> bool {
    let Some((i_max, &g_max)) = g
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
    else {
        return false;
    };
    let eps = 1e-12 * g_max.abs().max(1.0);
    g[..=i_max].windows(2).all(|p| p[1] >= p[0] - eps)
        && g[i_max..].windows(2).all(|p| p[1] <= p[0] + eps)
}

/// Number of grid intervals used by [`SatisfactionGrid`] to locate the satisfied set.
const TARGET_GRID: usize = 2000;

/// Target of the dynamics for one group, valid for reaction curves of any shape
/// (single-peaked or not).
///
/// For a group with `own` members (upper limit $N$) facing `other` members of the other group:
/// - `other` $\le 0$: the target is $N$;
/// - the **satisfied set** is $S = \{ n \in [1, N] : \text{other} \le n R(n) \}$ (an $n < 1$ is
///   judged at $n = 1$: whether the first member of an empty group comes in is decided at $n = 1$);
/// - with $o = \max(\text{own}, 1)$: if $o \in S$ the target is the upper end of the connected part of
///   $S$ that contains $o$ (entry); otherwise it is the largest $n < o$ in $S$ (exit down to that level),
///   or 0 if there is none.
///
/// The "first member" rule ($n < 1$ judged at $n = 1$) is switched by `first_member_at_one`.
/// Without it (BNM mode), $S$ is taken over $(0, N]$ with the strict comparison
/// other $< nR(n)$ (a group exactly on the lower branch of its curve leaves) and $o = \text{own}$;
/// on a single-peaked curve the two roots are then computed exactly as before, so the BNM target is
/// unchanged bit for bit (see [`integrate_observed_with`]).
///
/// $S$ is located on a grid of [`TARGET_GRID`] intervals (the reaction curve is evaluated once, when
/// the grid is built) and each boundary is refined by bisection. For a single-peaked curve (linear
/// schedules) this gives the former result (upper root of the peak, or 0 below the lower root).
pub struct SatisfactionGrid<'a> {
    rc: ReactionCurve<'a>,
    pop_max: f64,
    /// Strict comparison `other < n R(n)` (BNM mode, see [`SatisfactionGrid::new`]).
    strict: bool,
    /// BNM mode on a single-peaked curve: the peak $(n^*, B^*)$ used by the closed-form roots.
    single_peak: Option<(f64, f64)>,
    n: Vec<f64>,
    g: Vec<f64>,
}

impl<'a> SatisfactionGrid<'a> {
    pub fn new(schedule: &'a ToleranceSchedule, first_member_at_one: bool) -> Self {
        let rc = ReactionCurve::new(schedule);
        let pop_max = schedule.pop_max();
        let lo = if first_member_at_one {
            1.0_f64.min(pop_max)
        } else {
            0.0
        };
        let mut n: Vec<f64> = (0..=TARGET_GRID)
            .map(|i| lo + (pop_max - lo) * (i as f64) / (TARGET_GRID as f64))
            .collect();
        if let Some(last) = n.last_mut() {
            *last = pop_max;
        }
        let g: Vec<f64> = n.iter().map(|&x| rc.max_other(x)).collect();
        let single_peak = if !first_member_at_one && is_single_peaked(&g) {
            Some(rc.peak())
        } else {
            None
        };
        Self {
            rc,
            pop_max,
            strict: !first_member_at_one,
            single_peak,
            n,
            g,
        }
    }

    fn holds(&self, other: f64, capacity_for_other: f64) -> bool {
        if self.strict {
            other < capacity_for_other
        } else {
            other <= capacity_for_other
        }
    }

    fn satisfied(&self, other: f64, x: f64) -> bool {
        self.holds(other, self.rc.max_other(x))
    }

    /// Target population for `own` members facing `other` members (see the type-level doc).
    pub fn target(&self, other: f64, own: f64) -> f64 {
        if other <= 0.0 {
            return self.pop_max;
        }
        if let Some(peak) = self.single_peak {
            return self.single_peak_target(peak, other, own);
        }
        let o = own.max(self.n[0]).min(self.pop_max);
        if self.satisfied(other, o) {
            // Walk up to the first grid point that leaves S.
            let mut last_in = o;
            let start = self.n.partition_point(|&x| x <= o);
            for i in start..self.n.len() {
                if self.holds(other, self.g[i]) {
                    last_in = self.n[i];
                } else {
                    return self.bisect(other, last_in, self.n[i]);
                }
            }
            self.pop_max
        } else {
            // Walk down to the first grid point that is in S.
            let mut first_out = o;
            let end = self.n.partition_point(|&x| x < o);
            for i in (0..end).rev() {
                if self.holds(other, self.g[i]) {
                    return self.bisect(other, self.n[i], first_out);
                }
                first_out = self.n[i];
            }
            0.0
        }
    }

    /// The same set as [`Self::target`] for a single-peaked curve, located through the two roots of
    /// $n R(n) = \text{other}$ on either side of the peak. Used in BNM mode so that the BNM results
    /// stay bit-for-bit what they were: the general grid search finds the same roots, but to within
    /// $10^{-7}$ only, which is enough to move the convergence step of a few basin samples by one.
    fn single_peak_target(&self, (n_peak, b_peak): (f64, f64), other: f64, own: f64) -> f64 {
        if other > b_peak {
            return 0.0;
        }
        let upper = self.upper_root(other, n_peak);
        let lower = self.lower_root(other, n_peak);
        if own < lower {
            0.0
        } else {
            upper
        }
    }

    /// Root of $n R(n) = \text{target}$ to the right of the peak.
    fn upper_root(&self, target: f64, n_peak: f64) -> f64 {
        let mut lo = n_peak;
        let mut hi = self.pop_max;
        if self.rc.max_other(hi) >= target {
            return hi;
        }
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if self.rc.max_other(mid) >= target {
                lo = mid;
            } else {
                hi = mid;
            }
            if (hi - lo) < 1e-9 * self.pop_max.max(1.0) {
                break;
            }
        }
        lo
    }

    /// Root of $n R(n) = \text{target}$ to the left of the peak.
    fn lower_root(&self, target: f64, n_peak: f64) -> f64 {
        let mut lo = 0.0;
        let mut hi = n_peak;
        if self.rc.max_other(lo) >= target {
            return lo;
        }
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if self.rc.max_other(mid) >= target {
                hi = mid;
            } else {
                lo = mid;
            }
            if (hi - lo) < 1e-9 * n_peak.max(1.0) {
                break;
            }
        }
        hi
    }

    /// Boundary between `in_x` (in S) and `out_x` (not in S); returns the point on the S side.
    fn bisect(&self, other: f64, mut in_x: f64, mut out_x: f64) -> f64 {
        for _ in 0..60 {
            let mid = 0.5 * (in_x + out_x);
            if self.satisfied(other, mid) {
                in_x = mid;
            } else {
                out_x = mid;
            }
            if (in_x - out_x).abs() < 1e-9 * self.pop_max.max(1.0) {
                break;
            }
        }
        in_x
    }
}

/// Returns the equilibrium nearest to the endpoint.
fn nearest_equilibrium(phase: &PhaseConfig, w: f64, b: f64) -> Option<Equilibrium> {
    let eqs = phase.equilibria();
    let scale = (phase.w_schedule.pop_max() + phase.b_schedule.pop_max()).max(1.0);
    eqs.into_iter()
        .map(|e| {
            let d2 = (e.w - w).powi(2) + (e.b - b).powi(2);
            (d2, e)
        })
        .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
        .filter(|(d2, _)| d2.sqrt() < 0.05 * scale) // Within 5%.
        .map(|(_, e)| e)
}

/// Sweeps a grid of initial conditions to construct a basin-of-attraction map.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BasinSample {
    pub w0: f64,
    pub b0: f64,
    pub final_w: f64,
    pub final_b: f64,
    pub converged: bool,
    pub converged_kind: Option<EquilibriumKind>,
    pub steps: usize,
}

// Unobserved entry point used by tests (because this is a binary crate, it appears unused to `cargo build`).
#[allow(dead_code)]
pub fn basin_of_attraction(
    phase: &PhaseConfig,
    cfg: &DynamicsConfig,
    n_w: usize,
    n_b: usize,
) -> Vec<BasinSample> {
    basin_of_attraction_observed(phase, cfg, n_w, n_b, || {})
}

/// Performs the same computation as [`basin_of_attraction`] and calls `on_sample` once
/// for each initial condition.
///
/// It is called even for points outside the capacity constraint that were not integrated—the count
/// represents attempted conditions. This is why a bounded stage using the total number of grid points
/// `(n_w + 1) * (n_b + 1)` as its denominator closes at exactly 100%.
pub fn basin_of_attraction_observed(
    phase: &PhaseConfig,
    cfg: &DynamicsConfig,
    n_w: usize,
    n_b: usize,
    mut on_sample: impl FnMut(),
) -> Vec<BasinSample> {
    let w_max = phase.w_schedule.pop_max();
    let b_max = phase.b_schedule.pop_max();
    let mut out = Vec::with_capacity((n_w + 1) * (n_b + 1));
    for i in 0..=n_w {
        for j in 0..=n_b {
            let w0 = w_max * (i as f64) / (n_w as f64);
            let b0 = b_max * (j as f64) / (n_b as f64);
            // Keep rejection inside the if block so `continue` does not skip observation.
            if phase.within_capacity(w0, b0) {
                let traj = integrate(phase, cfg, (w0, b0));
                let last = traj.history.last().copied().unwrap_or(TrajectoryPoint {
                    t: 0.0,
                    w: w0,
                    b: b0,
                });
                out.push(BasinSample {
                    w0,
                    b0,
                    final_w: last.w,
                    final_b: last.b,
                    converged: traj.converged,
                    converged_kind: traj.final_equilibrium.map(|e| e.kind),
                    steps: traj.converged_step.unwrap_or(cfg.max_steps),
                });
            }
            on_sample();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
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

    /// Fig.18: Initial state (90, 5) should converge to the all-W endpoint (B is an overwhelming minority).
    #[test]
    fn fig18_high_white_converges_to_all_white() {
        let phase = fig18_phase();
        let cfg = DynamicsConfig::default();
        let traj = integrate(&phase, &cfg, (90.0, 5.0));
        assert!(traj.converged, "trajectory should converge");
        let last = traj.history.last().unwrap();
        assert!(last.w > 80.0, "reaches the all-W endpoint: w={}", last.w);
        assert!(last.b < 5.0, "B is nearly zero: b={}", last.b);
        assert_eq!(
            traj.final_equilibrium.map(|e| e.kind),
            Some(EquilibriumKind::AllWhite)
        );
    }

    /// Fig.18: Initial state (5, 40) should converge to the all-B endpoint (W is an overwhelming minority).
    #[test]
    fn fig18_high_black_converges_to_all_black() {
        let phase = fig18_phase();
        let cfg = DynamicsConfig::default();
        let traj = integrate(&phase, &cfg, (5.0, 40.0));
        assert!(traj.converged);
        let last = traj.history.last().unwrap();
        assert!(last.b > 40.0, "reaches the all-B endpoint: b={}", last.b);
        assert!(last.w < 5.0, "W is nearly zero: w={}", last.w);
        assert_eq!(
            traj.final_equilibrium.map(|e| e.kind),
            Some(EquilibriumKind::AllBlack)
        );
    }

    /// Symmetric linear case: changing the initial conditions leads to one endpoint or the other,
    /// while the linear form exhibits Schelling's "mixing is statically possible but dynamically unstable" result.
    #[test]
    fn discrete_batch_converges_in_few_steps() {
        let phase = fig18_phase();
        let cfg = DynamicsConfig {
            flow: FlowModel::DiscreteBatch,
            max_steps: 50,
            convergence_tol: 1e-3,
            turnover: 0.0,
        };
        let traj = integrate(&phase, &cfg, (50.0, 25.0));
        // The batch model should reach an endpoint in one to several steps.
        assert!(traj.history.len() <= 10);
    }

    /// Case with a capacity constraint: capacity is never exceeded.
    #[test]
    fn capacity_constraint_respected() {
        let phase = PhaseConfig {
            w_schedule: ToleranceSchedule::Linear {
                r_max: 2.0,
                pop_max: 100.0,
            },
            b_schedule: ToleranceSchedule::Linear {
                r_max: 2.0,
                pop_max: 100.0,
            },
            capacity: Some(120.0),
        };
        let cfg = DynamicsConfig::default();
        let traj = integrate(&phase, &cfg, (60.0, 50.0));
        for p in &traj.history {
            assert!(
                p.w + p.b <= 120.0 + 1e-6,
                "capacity exceeded: w+b={}",
                p.w + p.b
            );
        }
    }

    /// The convergence criterion must not depend on the time step $dt$.
    ///
    /// If convergence is judged by one-step displacement, the displacement's proportionality to $dt$
    /// causes smaller $dt$ values to be incorrectly classified as converged (refining the time step
    /// makes the result worse). The degenerate case (symmetric linear, $R_{\max} = 3$) diverges slowly
    /// due to the cubic term and exposes this bug most clearly, so it is used as a regression test.
    #[test]
    fn convergence_verdict_is_independent_of_dt() {
        let phase = PhaseConfig {
            w_schedule: ToleranceSchedule::Linear {
                r_max: 3.0,
                pop_max: 100.0,
            },
            b_schedule: ToleranceSchedule::Linear {
                r_max: 3.0,
                pop_max: 100.0,
            },
            capacity: None,
        };
        let w_star = 200.0 / 3.0;
        let init = (w_star + 2.0, w_star - 2.0); // Asymmetric perturbation with v = 4.

        for dt in [0.1, 0.01, 0.001] {
            let cfg = DynamicsConfig {
                flow: FlowModel::Continuous {
                    k_w: 1.0,
                    k_b: 1.0,
                    dt,
                },
                max_steps: 20_000_000,
                convergence_tol: 1e-4,
                turnover: 0.0,
            };
            let traj = integrate(&phase, &cfg, init);
            let last = traj.history.last().unwrap();
            assert!(
                last.w > 95.0 && last.b < 5.0,
                "tips to the all-W endpoint even with dt={dt}: ({}, {})",
                last.w,
                last.b
            );
        }
    }

    /// Basin of attraction: the four corner samples are classified correctly.
    #[test]
    fn basin_sample_identifies_endpoints() {
        let phase = fig18_phase();
        let cfg = DynamicsConfig::default();
        let basin = basin_of_attraction(&phase, &cfg, 4, 4);
        assert!(!basin.is_empty());
        // At least one point converges to AllWhite and one to AllBlack.
        let has_white = basin
            .iter()
            .any(|s| s.converged_kind == Some(EquilibriumKind::AllWhite));
        let has_black = basin
            .iter()
            .any(|s| s.converged_kind == Some(EquilibriumKind::AllBlack));
        assert!(
            has_white && has_black,
            "basins of attraction for both endpoints should be observed"
        );
    }

    /// The capacity limits entry only: residents are never scaled away when the area is full.
    #[test]
    fn capacity_never_shrinks_residents() {
        let lim = FlowLimits {
            turnover: 0.0,
            dt: 0.1,
            w_max: 100.0,
            b_max: 100.0,
            capacity: Some(100.0),
        };
        // Full area, both groups want to grow: nobody moves.
        let (w, b) = apply_flows(FlowState { w: 60.0, b: 40.0 }, 10.0, 10.0, lim);
        assert_eq!((w, b), (60.0, 40.0));
        // W leaves (rate -10 → 1 person per step); B may take the vacated dwelling only.
        let (w, b) = apply_flows(FlowState { w: 60.0, b: 40.0 }, -10.0, 50.0, lim);
        assert!((w - 59.0).abs() < 1e-12, "w={w}");
        assert!((b - 41.0).abs() < 1e-12, "b={b}");
    }

    /// Turnover: vacated dwellings are shared in proportion to the desired entries.
    #[test]
    fn turnover_shares_vacancies_in_proportion() {
        let lim = FlowLimits {
            turnover: 0.02,
            dt: 0.1,
            w_max: 100.0,
            b_max: 100.0,
            capacity: Some(100.0),
        };
        // All white and full; whites only replace leavers (0.2), blacks want 0.2 as well.
        let (w, b) = apply_flows(FlowState { w: 100.0, b: 0.0 }, 0.0, 2.0, lim);
        assert!((w - 99.9).abs() < 1e-9, "w={w}");
        assert!((b - 0.1).abs() < 1e-9, "b={b}");
        assert!(w + b <= 100.0 + 1e-9);
    }

    /// Without capacity and turnover, the update equals the former clamp(W + dW dt, 0, N).
    #[test]
    fn no_capacity_no_turnover_is_the_plain_euler_step() {
        let lim = FlowLimits {
            turnover: 0.0,
            dt: 0.1,
            w_max: 100.0,
            b_max: 50.0,
            capacity: None,
        };
        let (w, b) = apply_flows(FlowState { w: 30.0, b: 49.0 }, -7.3, 25.0, lim);
        assert_eq!(w, (30.0_f64 + -7.3 * 0.1).clamp(0.0, 100.0));
        assert_eq!(b, 50.0);
    }

    /// Single-peaked curve: the target is the upper root of the parabola, or 0 below the lower root.
    #[test]
    fn target_on_a_parabola_matches_the_roots() {
        let s = ToleranceSchedule::Linear {
            r_max: 2.0,
            pop_max: 100.0,
        };
        let g = SatisfactionGrid::new(&s, true);
        // 2n(1 - n/100) = 32 → n = 20, 80.
        assert!((g.target(32.0, 50.0) - 80.0).abs() < 1e-6);
        assert!((g.target(32.0, 95.0) - 80.0).abs() < 1e-6);
        assert_eq!(g.target(32.0, 10.0), 0.0);
        assert_eq!(g.target(60.0, 50.0), 0.0);
        assert_eq!(g.target(0.0, 10.0), 100.0);
    }

    /// Multi-peaked curve (the fig32 W schedule): the connected part of S that contains own decides.
    #[test]
    fn target_on_a_multi_peaked_curve() {
        let s = ToleranceSchedule::PiecewiseLinear {
            points: vec![(0.0, 20.0), (0.5, 20.0), (0.6, 80.0), (2.0, 100.0)],
            pop_max: 100.0,
        };
        let g = SatisfactionGrid::new(&s, true);
        // B_W(w) = 0 for w > 80 and 40 at w = 80: whites above 80 leave down to 80.
        assert!((g.target(20.0, 97.0) - 80.0).abs() < 1e-3);
        // Inside [~30, 80] at b = 20: entry up to 80.
        assert!((g.target(20.0, 50.0) - 80.0).abs() < 1e-3);
        // b = 13: B_W(w) = w(2 - 0.07w) for w < 20 (hump of 14.29 at w = 14.3, 12 at w = 20),
        // then w(0.5 + (80 - w)/600) up to 40 at w = 80. S = [10, 18.571] ∪ [21.8.., 80].
        let upper_hump = (2.0 + 0.36_f64.sqrt()) / 0.14;
        assert!((g.target(13.0, 15.0) - upper_hump).abs() < 1e-3);
        // In the gap between the two parts: exit down to the top of the lower part.
        assert!((g.target(13.0, 20.0) - upper_hump).abs() < 1e-3);
        assert!((g.target(13.0, 50.0) - 80.0).abs() < 1e-3);
        // Below the lower part: everyone leaves.
        assert_eq!(g.target(13.0, 5.0), 0.0);
        // b = 45 exceeds the whole curve: everyone leaves.
        assert_eq!(g.target(45.0, 50.0), 0.0);
    }
}
