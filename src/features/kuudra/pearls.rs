use crate::features::kuudra::state::{KuudraPhase, KuudraTier};
use crate::features::kuudra::waypoints_data::{KuudraWaypoints, PearlArcKind};
use std::collections::HashSet;

const PEARL_SPEED: f64 = 1.5;
const PEARL_DRAG: f64 = 0.99;
const PEARL_GRAVITY: f64 = 0.03;
const ONE_MINUS_DRAG: f64 = 1.0 - PEARL_DRAG;
const INV_ONE_MINUS_DRAG: f64 = 1.0 / ONE_MINUS_DRAG;
const LAUNCH_Y_OFFSET: f64 = 1.5;
const MARKER_PROJECTION_DIST: f64 = 13.0;
const MIN_TPS: f32 = 5.0;
const MAX_TPS: f32 = 20.0;
const DOUBLE_PEARL_WINDOW_MS: u64 = 400;
const PICKUP_PROGRESS_TIMEOUT_MS: u64 = 750;
const SUPPLY_PROGRESS_STEPS: [u32; 17] = [
    5, 11, 17, 23, 29, 35, 41, 47, 53, 59, 65, 71, 77, 83, 89, 95, 100,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PearlSolution {
    pub aim_dir: [f64; 3],
    pub flight_ticks: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PearlMarker {
    pub key: String,
    pub label: String,
    pub render_pos: [f64; 3],
    pub target: [f64; 3],
    pub arc: PearlArcKind,
    pub timer_text: Option<String>,
    pub ready: bool,
    pub flight_ticks: f32,
}

#[derive(Debug)]
pub struct PearlsState {
    tps: f32,
    last_throw_ms: Option<u64>,
    pub double_pearl_alert_until_ms: u64,
    pickup_start_ms: Option<u64>,
    last_progress_ms: u64,
    last_progress_pct: u32,
    ready_keys: HashSet<String>,
    pub active_area_name: Option<String>,
}

impl Default for PearlsState {
    fn default() -> Self {
        Self {
            tps: 20.0,
            last_throw_ms: None,
            double_pearl_alert_until_ms: 0,
            pickup_start_ms: None,
            last_progress_ms: 0,
            last_progress_pct: 0,
            ready_keys: HashSet::new(),
            active_area_name: None,
        }
    }
}

fn clamp_tps(tps: f32) -> f32 {
    if !tps.is_finite() || tps <= 0.0 {
        return MAX_TPS;
    }
    tps.clamp(MIN_TPS, MAX_TPS)
}

fn horiz_ticks_continuous(r: f64, vh: f64) -> Option<f64> {
    if vh <= 1e-9 {
        return None;
    }
    let x = r * ONE_MINUS_DRAG / vh;
    if x <= 0.0 || x >= 1.0 {
        return None;
    }
    Some((1.0 - x).ln() / PEARL_DRAG.ln())
}

fn vert_disp_continuous(theta: f64, n: f64) -> f64 {
    let dn = PEARL_DRAG.powf(n);
    let sum_d = (1.0 - dn) * INV_ONE_MINUS_DRAG;
    PEARL_SPEED * theta.sin() * sum_d - PEARL_GRAVITY * (n - sum_d) * INV_ONE_MINUS_DRAG
}

fn vert_err(theta: f64, r: f64, dy: f64) -> Option<f64> {
    let n = horiz_ticks_continuous(r, PEARL_SPEED * theta.cos())?;
    if !n.is_finite() || n <= 0.0 {
        return None;
    }
    Some(vert_disp_continuous(theta, n) - dy)
}

fn refine_bracket(mut lo: f64, mut hi: f64, r: f64, dy: f64) -> f64 {
    let mut f_lo = vert_err(lo, r, dy).unwrap_or(0.0);
    for _ in 0..20 {
        let mid = (lo + hi) * 0.5;
        let Some(fm) = vert_err(mid, r, dy) else {
            break;
        };
        if (hi - lo).abs() < 1e-6 {
            return mid;
        }
        if f_lo * fm <= 0.0 {
            hi = mid;
        } else {
            lo = mid;
            f_lo = fm;
        }
    }
    (lo + hi) * 0.5
}

fn refine_local(mut theta: f64, r: f64, dy: f64, lo: f64, hi: f64) -> f64 {
    let mut step = 0.6_f64.to_radians();
    for _ in 0..6 {
        let tl = (theta - step).clamp(lo, hi);
        let tr = (theta + step).clamp(lo, hi);
        let ec = vert_err(theta, r, dy).map(f64::abs).unwrap_or(f64::INFINITY);
        let el = vert_err(tl, r, dy).map(f64::abs).unwrap_or(f64::INFINITY);
        let er = vert_err(tr, r, dy).map(f64::abs).unwrap_or(f64::INFINITY);
        if el < ec {
            theta = tl;
        } else if er < ec {
            theta = tr;
        }
        step *= 0.5;
    }
    theta
}

pub fn solve_pearl_trajectory(
    origin: [f64; 3],
    target: [f64; 3],
    high_arc: bool,
) -> Option<PearlSolution> {
    let dx = target[0] - origin[0];
    let dy = target[1] - origin[1];
    let dz = target[2] - origin[2];
    let r = (dx * dx + dz * dz).sqrt();
    if !r.is_finite() || r < 0.5 {
        return None;
    }
    let ux = dx / r;
    let uz = dz / r;

    let min_theta = 0.5_f64.to_radians();
    let max_cap = 89.5_f64.to_radians();
    let eps = 0.05_f64.to_radians();

    let c = r * ONE_MINUS_DRAG / PEARL_SPEED;
    let theta = if c >= 1.0 {
        min_theta
    } else {
        let theta_cap = c.max(0.0).acos();
        let hi = max_cap.min(theta_cap - eps);
        if hi <= min_theta {
            min_theta
        } else {
            let steps = 120usize;
            let step = (hi - min_theta) / steps as f64;
            let mut found = None;
            let mut best_theta = min_theta;
            let mut best_abs = f64::INFINITY;
            let mut prev_t = if high_arc { hi } else { min_theta };
            let mut prev_f = vert_err(prev_t, r, dy);
            if let Some(pf) = prev_f {
                best_abs = pf.abs();
                best_theta = prev_t;
            }
            for i in 1..=steps {
                let t = if high_arc {
                    hi - i as f64 * step
                } else {
                    min_theta + i as f64 * step
                };
                let cur_f = vert_err(t, r, dy);
                if let (Some(pf), Some(cf)) = (prev_f, cur_f)
                    && pf * cf <= 0.0
                {
                    let (b_lo, b_hi) = if high_arc { (t, prev_t) } else { (prev_t, t) };
                    found = Some(refine_bracket(b_lo, b_hi, r, dy));
                    break;
                }
                if let Some(cf) = cur_f
                    && cf.abs() < best_abs
                {
                    best_abs = cf.abs();
                    best_theta = t;
                }
                prev_t = t;
                prev_f = cur_f;
            }
            refine_local(found.unwrap_or(best_theta), r, dy, min_theta, hi)
        }
    };

    let cos_t = theta.cos();
    let sin_t = theta.sin();
    let aim_dir = [cos_t * ux, sin_t, cos_t * uz];
    let flight_ticks = horiz_ticks_continuous(r, PEARL_SPEED * cos_t)
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(1.0) as f32;
    Some(PearlSolution {
        aim_dir,
        flight_ticks,
    })
}

pub fn supply_window_ticks(tier: Option<KuudraTier>) -> f32 {
    match tier {
        Some(KuudraTier::Basic) => 60.0,
        Some(KuudraTier::Hot) => 80.0,
        Some(KuudraTier::Burning) => 100.0,
        Some(KuudraTier::Fiery) | Some(KuudraTier::Infernal) | None => 120.0,
    }
}

fn progress_step_index(pct: u32) -> Option<usize> {
    if pct == 0 {
        return None;
    }
    Some(
        SUPPLY_PROGRESS_STEPS
            .iter()
            .position(|&s| s >= pct)
            .unwrap_or(SUPPLY_PROGRESS_STEPS.len() - 1),
    )
}

impl PearlsState {
    pub fn reset(&mut self) {
        self.last_throw_ms = None;
        self.double_pearl_alert_until_ms = 0;
        self.clear_pickup();
        self.active_area_name = None;
    }

    pub fn clear_pickup(&mut self) {
        self.pickup_start_ms = None;
        self.last_progress_ms = 0;
        self.last_progress_pct = 0;
        self.ready_keys.clear();
    }

    pub fn update_tps(&mut self, tps: f32) {
        self.tps = clamp_tps(tps);
    }

    pub fn is_picking(&self, now_ms: u64) -> bool {
        self.last_progress_ms > 0
            && now_ms.saturating_sub(self.last_progress_ms) <= PICKUP_PROGRESS_TIMEOUT_MS
    }

    pub fn on_pickup_progress(&mut self, pct: u32, tier: Option<KuudraTier>, now_ms: u64) {
        if !self.is_picking(now_ms) || pct < self.last_progress_pct {
            self.ready_keys.clear();
            self.pickup_start_ms = None;
        }
        self.last_progress_ms = now_ms;
        self.last_progress_pct = pct;
        if let Some(idx) = progress_step_index(pct) {
            let total_ms = supply_window_ticks(tier) * 50.0;
            let step_ms = ((idx + 1) as f32 / SUPPLY_PROGRESS_STEPS.len() as f32 * total_ms) as u64;
            let inferred_start = now_ms.saturating_sub(step_ms);
            self.pickup_start_ms = Some(inferred_start);
        } else if self.pickup_start_ms.is_none() {
            self.pickup_start_ms = Some(now_ms);
        }
    }

    pub fn on_pearl_thrown(&mut self, now_ms: u64) -> bool {
        let is_double = self
            .last_throw_ms
            .is_some_and(|prev| now_ms.saturating_sub(prev) <= DOUBLE_PEARL_WINDOW_MS);
        self.last_throw_ms = Some(now_ms);
        if is_double {
            self.double_pearl_alert_until_ms = now_ms + 2_000;
        }
        is_double
    }

    #[allow(clippy::too_many_arguments)]
    pub fn active_pearl_markers(
        &mut self,
        player_feet: [f64; 3],
        eye_pos: [f64; 3],
        ping_ms: u64,
        tier: Option<KuudraTier>,
        missing_pre_id: Option<u8>,
        waypoints: &KuudraWaypoints,
        now_ms: u64,
    ) -> (Vec<PearlMarker>, Vec<[i32; 3]>) {
        let picking = self.is_picking(now_ms);
        if !picking && self.pickup_start_ms.is_some() {
            self.clear_pickup();
        }
        let Some(area) = waypoints
            .pearl_areas
            .iter()
            .find(|a| a.contains_xz(player_feet[0], player_feet[2]))
        else {
            self.active_area_name = None;
            return (Vec::new(), Vec::new());
        };
        self.active_area_name = Some(area.name.clone());

        let launch_origin = [
            player_feet[0],
            player_feet[1] + LAUNCH_Y_OFFSET,
            player_feet[2],
        ];
        let ping_ticks = (ping_ms.min(2_000) as f32) / 50.0;
        let window_ticks = supply_window_ticks(tier);
        let elapsed_ticks = self
            .pickup_start_ms
            .map(|start| now_ms.saturating_sub(start) as f32 / 50.0)
            .unwrap_or(0.0);

        let mut markers = Vec::new();
        for wp in &area.waypoints {
            if !wp.should_show(missing_pre_id) {
                continue;
            }
            let high_arc = !matches!(wp.arc, PearlArcKind::Flat);
            let Some(sol) = solve_pearl_trajectory(launch_origin, wp.target, high_arc) else {
                continue;
            };
            let render_pos = [
                eye_pos[0] + sol.aim_dir[0] * MARKER_PROJECTION_DIST,
                eye_pos[1] + sol.aim_dir[1] * MARKER_PROJECTION_DIST,
                eye_pos[2] + sol.aim_dir[2] * MARKER_PROJECTION_DIST,
            ];
            let key = format!("{}:{}", area.name, wp.label);
            let (ready, timer_text) = if picking {
                let landing_tick = if wp.arc == PearlArcKind::DoubleHigh {
                    window_ticks + wp.landing_offset_ticks
                } else {
                    window_ticks - wp.landing_offset_ticks
                };
                let throw_tick = landing_tick - sol.flight_ticks - ping_ticks;
                let rem_ticks = throw_tick - elapsed_ticks;
                if rem_ticks <= 0.0 || self.ready_keys.contains(&key) {
                    self.ready_keys.insert(key.clone());
                    (true, Some("READY".to_owned()))
                } else {
                    let secs = (rem_ticks * 50.0 / 1000.0).max(0.01);
                    (false, Some(format!("{secs:.2}s")))
                }
            } else {
                (false, None)
            };
            markers.push(PearlMarker {
                key,
                label: wp.label.clone(),
                render_pos,
                target: wp.target,
                arc: wp.arc,
                timer_text,
                ready,
                flight_ticks: sol.flight_ticks,
            });
        }
        (markers, area.stand_blocks.clone())
    }

    pub fn etherwarp_targets<'a>(
        &self,
        waypoints: &'a KuudraWaypoints,
        phase: KuudraPhase,
    ) -> &'a [[f64; 3]] {
        if matches!(phase, KuudraPhase::Supplies | KuudraPhase::Stun) {
            &waypoints.etherwarp_spots
        } else {
            &[]
        }
    }

    pub fn hud_lines(&self, markers: &[PearlMarker], now_ms: u64) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(area) = &self.active_area_name {
            let title = if let Some(first) = markers.first() {
                if let Some(t) = &first.timer_text {
                    format!("Pearl [{area}]: {t}")
                } else {
                    format!("Pearl [{area}]: {} wp", markers.len())
                }
            } else {
                format!("Pearl [{area}]")
            };
            lines.push(title);
        }
        if now_ms < self.double_pearl_alert_until_ms {
            lines.push("DOUBLE PEARL WARNING!".to_owned());
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulate_pearl(origin: [f64; 3], aim_dir: [f64; 3], ticks: usize) -> [f64; 3] {
        let (mut x, mut y, mut z) = (origin[0], origin[1], origin[2]);
        let (mut vx, mut vy, mut vz) = (
            PEARL_SPEED * aim_dir[0],
            PEARL_SPEED * aim_dir[1],
            PEARL_SPEED * aim_dir[2],
        );
        for _ in 0..ticks {
            x += vx;
            y += vy;
            z += vz;
            vx *= PEARL_DRAG;
            vy *= PEARL_DRAG;
            vz *= PEARL_DRAG;
            vy -= PEARL_GRAVITY;
        }
        [x, y, z]
    }

    fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    #[test]
    fn ballistic_solver_lands_within_point_seven_five_blocks_for_all_seven_areas() {
        let wp = KuudraWaypoints::default();
        for area in &wp.pearl_areas {
            let [bx, by, bz] = area.stand_blocks[0];
            let origin = [f64::from(bx) + 0.5, f64::from(by) + 1.5, f64::from(bz) + 0.5];
            for def in &area.waypoints {
                let high = !matches!(def.arc, PearlArcKind::Flat);
                let sol = solve_pearl_trajectory(origin, def.target, high).expect("solution");
                let ticks_floor = sol.flight_ticks.floor().max(1.0) as usize;
                let mut best_err = f64::INFINITY;
                for t in ticks_floor.saturating_sub(2)..=(ticks_floor + 3) {
                    let landed = simulate_pearl(origin, sol.aim_dir, t);
                    best_err = best_err.min(dist(landed, def.target));
                }
                assert!(
                    best_err < 0.75,
                    "area={} wp={} best_err={best_err:.3} flight_ticks={}",
                    area.name,
                    def.label,
                    sol.flight_ticks
                );
            }
        }
    }

    #[test]
    fn dynamic_markers_track_pickup_title_countdown_to_ready() {
        let wp = KuudraWaypoints::default();
        let mut st = PearlsState::default();
        let feet = [-68.0, 77.0, -123.0];
        let eye = [-68.0, 78.62, -123.0];

        let (idle_markers, stands) =
            st.active_pearl_markers(feet, eye, 80, Some(KuudraTier::Infernal), None, &wp, 1_000);
        assert_eq!(st.active_area_name.as_deref(), Some("triangle"));
        assert!(!idle_markers.is_empty());
        assert!(idle_markers.iter().all(|m| m.timer_text.is_none()));
        assert!(!stands.is_empty());
        let proj_d = dist(idle_markers[0].render_pos, eye);
        assert!((proj_d - MARKER_PROJECTION_DIST).abs() < 0.1);

        st.on_pickup_progress(47, Some(KuudraTier::Infernal), 2_000);
        let (mid_markers, _) =
            st.active_pearl_markers(feet, eye, 80, Some(KuudraTier::Infernal), None, &wp, 2_050);
        assert!(mid_markers.iter().any(|m| m.timer_text.is_some()));

        st.on_pickup_progress(95, Some(KuudraTier::Infernal), 2_300);
        let (ready_markers, _) =
            st.active_pearl_markers(feet, eye, 80, Some(KuudraTier::Infernal), None, &wp, 2_350);
        assert!(ready_markers.iter().any(|m| m.ready && m.timer_text.as_deref() == Some("READY")));

        assert!(!st.is_picking(3_200));
    }

    #[test]
    fn detects_double_pearl_and_gates_etherwarp_phases() {
        let wp = KuudraWaypoints::default();
        let mut st = PearlsState::default();
        assert!(!st.on_pearl_thrown(1_000));
        assert!(st.on_pearl_thrown(1_350));
        assert!(!st.on_pearl_thrown(3_000));

        assert!(!st.etherwarp_targets(&wp, KuudraPhase::Supplies).is_empty());
        assert!(!st.etherwarp_targets(&wp, KuudraPhase::Stun).is_empty());
        assert!(st.etherwarp_targets(&wp, KuudraPhase::Idle).is_empty());
        assert!(st.etherwarp_targets(&wp, KuudraPhase::BossP5).is_empty());
    }
}
