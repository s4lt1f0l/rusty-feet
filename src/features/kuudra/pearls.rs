use crate::features::kuudra::state::{KuudraPhase, KuudraTier};
use crate::features::kuudra::waypoints_data::{KuudraWaypoints, PearlArcKind, pile_target_for_id};
use std::collections::HashSet;

const PEARL_SPEED: f64 = 1.5;
const PEARL_DRAG: f64 = 0.990_000_009_536_743_2;
const PEARL_GRAVITY: f64 = 0.029_999_999_329_447_746;
const MAX_SIM_TICKS: usize = 240;
const STAND_LAUNCH_Y_OFFSET: f64 = 1.52;
const SNEAK_LAUNCH_Y_OFFSET: f64 = 1.17;
const CENTER_PLATFORM_X: f64 = -102.0;
const CENTER_PLATFORM_Z: f64 = -106.0;
const CENTER_PLATFORM_RADIUS: f64 = 14.0;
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
    pub pile_id: Option<u8>,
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
    alerted_ready_keys: HashSet<String>,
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
            alerted_ready_keys: HashSet::new(),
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

fn dist_xz_sq(ax: f64, az: f64, bx: f64, bz: f64) -> f64 {
    let dx = ax - bx;
    let dz = az - bz;
    dx * dx + dz * dz
}

fn solve_nearest_display_arc(origin: [f64; 3], target: [f64; 3], high_arc: bool) -> Option<PearlSolution> {
    let dx = target[0] - origin[0];
    let dy = target[1] - origin[1];
    let dz = target[2] - origin[2];
    let r = (dx * dx + dz * dz).sqrt();
    if !r.is_finite() || r <= 1e-6 || !dy.is_finite() {
        return None;
    }
    let ux = dx / r;
    let uz = dz / r;

    let mut sum_drag = 0.0_f64;
    let mut drag_power = 1.0_f64;
    let mut gravity_sum = 0.0_f64;
    let mut gravity_speed = 0.0_f64;
    let mut closest: Option<PearlSolution> = None;
    let mut closest_err = f64::INFINITY;

    for tick in 1..=MAX_SIM_TICKS {
        sum_drag += drag_power;
        gravity_sum += gravity_speed;
        drag_power *= PEARL_DRAG;
        gravity_speed = gravity_speed * PEARL_DRAG + PEARL_GRAVITY;

        let vh = r / sum_drag;
        let vy = (dy + gravity_sum) / sum_drag;
        if if high_arc { vy <= vh } else { vy > vh } {
            continue;
        }
        let req_speed = (vh * vh + vy * vy).sqrt();
        let err = (req_speed - PEARL_SPEED).abs();
        if err < closest_err && req_speed > 1e-9 {
            closest_err = err;
            closest = Some(PearlSolution {
                aim_dir: [ux * vh / req_speed, vy / req_speed, uz * vh / req_speed],
                flight_ticks: tick as f32,
            });
        }
    }
    closest
}

pub fn solve_pearl_trajectory(
    origin: [f64; 3],
    target: [f64; 3],
    high_arc: bool,
) -> Option<PearlSolution> {
    let dx = target[0] - origin[0];
    let dy = target[1] - origin[1];
    let dz = target[2] - origin[2];
    let r_sq = dx * dx + dz * dz;
    if !r_sq.is_finite() || r_sq <= 1e-12 || !dy.is_finite() {
        return None;
    }
    let r = r_sq.sqrt();
    let ux = dx / r;
    let uz = dz / r;

    let mut sum_drag = 0.0_f64;
    let mut drag_power = 1.0_f64;
    let mut gravity_sum = 0.0_f64;
    let mut gravity_speed = 0.0_f64;
    let speed_sq = PEARL_SPEED * PEARL_SPEED;

    for n in 0..MAX_SIM_TICKS {
        let vertical = dy + gravity_sum;
        let a = gravity_speed * gravity_speed - speed_sq * drag_power * drag_power;
        let b = 2.0 * (vertical * gravity_speed - speed_sq * sum_drag * drag_power);
        let c = r_sq + vertical * vertical - speed_sq * sum_drag * sum_drag;
        let disc = b * b - 4.0 * a * c;
        if disc >= 0.0 {
            let q = -0.5 * (b + disc.sqrt().copysign(b));
            let mut first = if a.abs() < 1e-12 { -c / b } else { q / a };
            let mut second = if a.abs() < 1e-12 || q == 0.0 {
                f64::NAN
            } else {
                c / q
            };
            if second < first {
                std::mem::swap(&mut first, &mut second);
            }
            for root in [first, second] {
                if !root.is_finite() || !(-1e-9..=1.0 + 1e-9).contains(&root) {
                    continue;
                }
                let frac = root.clamp(0.0, 1.0);
                let factor = sum_drag + frac * drag_power;
                if factor <= 0.0 {
                    continue;
                }
                let vxz = r / factor;
                let vy = (vertical + frac * gravity_speed) / factor;
                if (vy > vxz) != high_arc {
                    continue;
                }
                return Some(PearlSolution {
                    aim_dir: [ux * vxz / PEARL_SPEED, vy / PEARL_SPEED, uz * vxz / PEARL_SPEED],
                    flight_ticks: (n as f64 + frac) as f32,
                });
            }
        }
        sum_drag += drag_power;
        gravity_sum += gravity_speed;
        drag_power *= PEARL_DRAG;
        gravity_speed = gravity_speed * PEARL_DRAG + PEARL_GRAVITY;
    }

    solve_nearest_display_arc(origin, target, high_arc)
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
        self.alerted_ready_keys.clear();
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
        sneaking: bool,
        ping_ms: u64,
        tier: Option<KuudraTier>,
        missing_pre_id: Option<u8>,
        completed_pile_ids: &HashSet<u8>,
        waypoints: &KuudraWaypoints,
        now_ms: u64,
    ) -> (Vec<PearlMarker>, Vec<[i32; 3]>, bool) {
        let picking = self.is_picking(now_ms);
        if !picking && self.pickup_start_ms.is_some() {
            self.clear_pickup();
        }
        let exact_area = waypoints
            .pearl_areas
            .iter()
            .find(|a| a.contains_xz(player_feet[0], player_feet[2]));
        let dist_center_sq = dist_xz_sq(
            player_feet[0],
            player_feet[2],
            CENTER_PLATFORM_X,
            CENTER_PLATFORM_Z,
        );
        let area = exact_area.or_else(|| {
            if picking || dist_center_sq > CENTER_PLATFORM_RADIUS * CENTER_PLATFORM_RADIUS {
                waypoints.pearl_areas.iter().min_by(|a, b| {
                    let da = a
                        .stand_blocks
                        .iter()
                        .map(|s| {
                            dist_xz_sq(
                                player_feet[0],
                                player_feet[2],
                                f64::from(s[0]) + 0.5,
                                f64::from(s[2]) + 0.5,
                            )
                        })
                        .fold(f64::INFINITY, f64::min);
                    let db = b
                        .stand_blocks
                        .iter()
                        .map(|s| {
                            dist_xz_sq(
                                player_feet[0],
                                player_feet[2],
                                f64::from(s[0]) + 0.5,
                                f64::from(s[2]) + 0.5,
                            )
                        })
                        .fold(f64::INFINITY, f64::min);
                    da.total_cmp(&db)
                })
            } else {
                None
            }
        });
        let Some(area) = area else {
            self.active_area_name = None;
            return (Vec::new(), Vec::new(), false);
        };
        self.active_area_name = Some(area.name.clone());

        let launch_y = if sneaking {
            SNEAK_LAUNCH_Y_OFFSET
        } else {
            STAND_LAUNCH_Y_OFFSET
        };
        let launch_origin = [player_feet[0], player_feet[1] + launch_y, player_feet[2]];
        let ping_ticks = (ping_ms.min(2_000) as f32) / 50.0;
        let window_ticks = supply_window_ticks(tier);
        let elapsed_ticks = self
            .pickup_start_ms
            .map(|start| now_ms.saturating_sub(start) as f32 / 50.0)
            .unwrap_or(0.0);

        struct PearlCandidate {
            label: String,
            target: [f64; 3],
            arc: PearlArcKind,
            landing_offset_ticks: f32,
            pile_id: Option<u8>,
        }

        let mut candidates: Vec<PearlCandidate> = Vec::new();
        let mut has_placing_spot = false;
        for wp in &area.waypoints {
            if !wp.should_show(missing_pre_id, completed_pile_ids) {
                continue;
            }
            if wp.pile_id.is_some() {
                has_placing_spot = true;
            }
            candidates.push(PearlCandidate {
                label: wp.label.clone(),
                target: wp.target,
                arc: wp.arc,
                landing_offset_ticks: wp.landing_offset_ticks,
                pile_id: wp.pile_id,
            });
        }

        if !has_placing_spot {
            if let Some(mid) = missing_pre_id
                && !completed_pile_ids.contains(&mid)
                && let Some((name, target)) = pile_target_for_id(&waypoints.drop_off_piles, mid)
            {
                candidates.push(PearlCandidate {
                    label: format!("→ {name}"),
                    target,
                    arc: PearlArcKind::Flat,
                    landing_offset_ticks: 0.0,
                    pile_id: Some(mid),
                });
            } else {
                for pile in &waypoints.drop_off_piles {
                    if !completed_pile_ids.contains(&pile.no_pre_id) {
                        candidates.push(PearlCandidate {
                            label: format!("→ {}", pile.name),
                            target: [pile.pos[0].trunc(), 79.0, pile.pos[2].trunc()],
                            arc: PearlArcKind::Flat,
                            landing_offset_ticks: 0.0,
                            pile_id: Some(pile.no_pre_id),
                        });
                    }
                }
            }
        }

        let mut markers = Vec::new();
        let mut play_ready_sound = false;
        for PearlCandidate {
            label,
            target,
            arc,
            landing_offset_ticks,
            pile_id,
        } in candidates
        {
            let high_arc = !matches!(arc, PearlArcKind::Flat);
            let Some(sol) = solve_pearl_trajectory(launch_origin, target, high_arc) else {
                continue;
            };
            let render_pos = [
                eye_pos[0] + sol.aim_dir[0] * MARKER_PROJECTION_DIST,
                eye_pos[1] + sol.aim_dir[1] * MARKER_PROJECTION_DIST,
                eye_pos[2] + sol.aim_dir[2] * MARKER_PROJECTION_DIST,
            ];
            let key = format!("{}:{label}", area.name);
            let (ready, timer_text) = if picking {
                let landing_tick = if arc == PearlArcKind::DoubleHigh {
                    window_ticks + landing_offset_ticks
                } else {
                    window_ticks - landing_offset_ticks
                };
                let throw_tick = landing_tick - sol.flight_ticks - ping_ticks;
                let rem_ticks = throw_tick - elapsed_ticks;
                if rem_ticks <= 0.0 || self.ready_keys.contains(&key) {
                    self.ready_keys.insert(key.clone());
                    if self.alerted_ready_keys.insert(key.clone()) {
                        play_ready_sound = true;
                    }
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
                label,
                render_pos,
                target,
                arc,
                pile_id,
                timer_text,
                ready,
                flight_ticks: sol.flight_ticks,
            });
        }
        (markers, area.stand_blocks.clone(), play_ready_sound)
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
            let primary = markers
                .iter()
                .find(|m| m.pile_id.is_some())
                .or_else(|| markers.first());
            let title = if let Some(first) = primary {
                if let Some(t) = &first.timer_text {
                    format!("Pearl [{area}] {}: {t}", first.label)
                } else {
                    format!("Pearl [{area}] {}: {} wp", first.label, markers.len())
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
        let empty = HashSet::new();

        let (idle_markers, stands, snd0) = st.active_pearl_markers(
            feet,
            eye,
            false,
            80,
            Some(KuudraTier::Infernal),
            None,
            &empty,
            &wp,
            1_000,
        );
        assert_eq!(st.active_area_name.as_deref(), Some("triangle"));
        assert!(!idle_markers.is_empty());
        assert!(idle_markers.iter().all(|m| m.timer_text.is_none()));
        assert!(!stands.is_empty());
        assert!(!snd0);
        let proj_d = dist(idle_markers[0].render_pos, eye);
        assert!((proj_d - MARKER_PROJECTION_DIST).abs() < 0.1);

        st.on_pickup_progress(47, Some(KuudraTier::Infernal), 12_000);
        let (mid_markers, _, _) = st.active_pearl_markers(
            feet,
            eye,
            false,
            80,
            Some(KuudraTier::Infernal),
            None,
            &empty,
            &wp,
            12_050,
        );
        assert!(mid_markers.iter().any(|m| m.timer_text.is_some()));

        st.on_pickup_progress(95, Some(KuudraTier::Infernal), 12_300);
        let (ready_markers, _, snd_ready) = st.active_pearl_markers(
            feet,
            eye,
            false,
            80,
            Some(KuudraTier::Infernal),
            None,
            &empty,
            &wp,
            12_350,
        );
        assert!(ready_markers.iter().any(|m| m.ready && m.timer_text.as_deref() == Some("READY")));
        assert!(snd_ready);
        let (_, _, snd_again) = st.active_pearl_markers(
            feet,
            eye,
            false,
            80,
            Some(KuudraTier::Infernal),
            None,
            &empty,
            &wp,
            12_400,
        );
        assert!(!snd_again);

        let lines = st.hud_lines(&ready_markers, 12_400);
        assert!(lines.iter().any(|l| l.contains("Tri - Tri") && l.contains("READY")));

        assert!(!st.is_picking(13_200));
    }

    #[test]
    fn redirects_to_remaining_unplaced_piles_when_pre_pile_completed() {
        let wp = KuudraWaypoints::default();
        let mut st = PearlsState::default();
        let feet = [-68.0, 77.0, -123.0];
        let eye = [-68.0, 78.62, -123.0];
        let mut completed = HashSet::new();
        completed.insert(6_u8);
        completed.insert(7_u8);

        let (markers, _, _) = st.active_pearl_markers(
            feet,
            eye,
            false,
            80,
            Some(KuudraTier::Infernal),
            Some(2),
            &completed,
            &wp,
            1_000,
        );
        assert!(markers.iter().any(|m| m.pile_id == Some(2) && m.label.contains("X Cannon")));
        assert!(!markers.iter().any(|m| m.pile_id == Some(6)));

        let (all_unplaced, _, _) = st.active_pearl_markers(
            feet,
            eye,
            false,
            80,
            Some(KuudraTier::Infernal),
            None,
            &completed,
            &wp,
            1_000,
        );
        assert!(all_unplaced.iter().any(|m| m.pile_id == Some(1)));
        assert!(all_unplaced.iter().any(|m| m.pile_id == Some(4)));
        assert!(!all_unplaced.iter().any(|m| m.pile_id == Some(6)));
        assert!(!all_unplaced.iter().any(|m| m.pile_id == Some(7)));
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
