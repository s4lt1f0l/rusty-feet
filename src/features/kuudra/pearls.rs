//! `KuudraPearls` — Dynamic Pearl Waypoints, TPS/ping-compensated throw timers, Double Pearl
//! warning, Pearl Cancel helper, Etherwarp waypoints, and Waypoint lines/tracers.

use crate::features::kuudra::state::KuudraPhase;
use crate::features::kuudra::waypoints_data::KuudraWaypoints;

const MIN_TPS: f32 = 5.0;
const MAX_TPS: f32 = 20.0;
const STAND_RADIUS_SQ: f64 = 16.0 * 16.0;
const DOUBLE_PEARL_WINDOW_MS: u64 = 400;

#[derive(Debug, Clone, PartialEq)]
pub struct PearlCue {
    pub target: [f64; 3],
    pub ticks_remaining: f32,
    pub seconds_remaining: f32,
    pub throw_now: bool,
    pub is_double: bool,
}

#[derive(Debug)]
pub struct PearlsState {
    tps: f32,
    last_throw_ms: Option<u64>,
    last_throw_pos: Option<[f64; 3]>,
    pub double_pearl_alert_until_ms: u64,
    pub active_pearl_pos: Option<[f64; 3]>,
}

impl Default for PearlsState {
    fn default() -> Self {
        Self {
            tps: 20.0,
            last_throw_ms: None,
            last_throw_pos: None,
            double_pearl_alert_until_ms: 0,
            active_pearl_pos: None,
        }
    }
}

fn clamp_tps(tps: f32) -> f32 {
    if !tps.is_finite() || tps <= 0.0 {
        return MAX_TPS;
    }
    tps.clamp(MIN_TPS, MAX_TPS)
}

fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

impl PearlsState {
    pub fn reset(&mut self) {
        self.last_throw_ms = None;
        self.last_throw_pos = None;
        self.double_pearl_alert_until_ms = 0;
        self.active_pearl_pos = None;
    }

    pub fn update_tps(&mut self, tps: f32) {
        self.tps = clamp_tps(tps);
    }

    pub fn active_pearl_cue(
        &self,
        player_pos: [f64; 3],
        ping_ms: u64,
        waypoints: &KuudraWaypoints,
    ) -> Option<PearlCue> {
        let spot = waypoints
            .pearl_spots
            .iter()
            .filter(|s| dist_sq(player_pos, s.stand) <= STAND_RADIUS_SQ)
            .min_by(|a, b| dist_sq(player_pos, a.stand).total_cmp(&dist_sq(player_pos, b.stand)))?;
        let tps = clamp_tps(self.tps);
        let ping_secs = (ping_ms.min(2_000) as f32) / 1000.0;
        let base_secs = (spot.base_ticks / tps).max(0.0);
        let seconds_remaining = (base_secs - ping_secs * 0.5).max(0.0);
        let ticks_remaining = (seconds_remaining * tps).max(0.0);
        let throw_now = ticks_remaining <= 4.0;
        Some(PearlCue {
            target: spot.target,
            ticks_remaining,
            seconds_remaining,
            throw_now,
            is_double: spot.double_pearl,
        })
    }

    /// Returns `true` when this throw occurs within the double-pearl warning window.
    pub fn on_pearl_thrown(&mut self, now_ms: u64, pos: [f64; 3]) -> bool {
        let is_double = self
            .last_throw_ms
            .is_some_and(|prev| now_ms.saturating_sub(prev) <= DOUBLE_PEARL_WINDOW_MS);
        self.last_throw_ms = Some(now_ms);
        self.last_throw_pos = Some(pos);
        self.active_pearl_pos = Some(pos);
        if is_double {
            self.double_pearl_alert_until_ms = now_ms + 2_000;
        }
        is_double
    }

    #[allow(dead_code)]
    pub fn cancel_helper_offset(&self, pearl_pos: [f64; 3], target: [f64; 3]) -> [f64; 3] {
        [
            target[0] - pearl_pos[0],
            target[1] - pearl_pos[1],
            target[2] - pearl_pos[2],
        ]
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

    pub fn waypoint_lines(
        &self,
        from: [f64; 3],
        cue: Option<&PearlCue>,
        ew: &[[f64; 3]],
    ) -> Vec<([f64; 3], [f64; 3])> {
        let mut lines = Vec::new();
        if let Some(c) = cue {
            lines.push((from, c.target));
        }
        if let Some(&first_ew) = ew.first() {
            lines.push((from, first_ew));
        }
        lines
    }

    pub fn hud_lines(&self, cue: Option<&PearlCue>, now_ms: u64) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(c) = cue {
            let tag = if c.is_double { " [2x]" } else { "" };
            let state = if c.throw_now { "THROW NOW" } else { "Wait" };
            lines.push(format!(
                "Pearl{tag}: {state} ({:.1}t / {:.2}s)",
                c.ticks_remaining, c.seconds_remaining
            ));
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

    #[test]
    fn selects_stand_spot_and_compensates_tps_and_ping() {
        let wp = KuudraWaypoints::default();
        let mut st = PearlsState::default();
        let stand = wp.pearl_spots[0].stand;

        st.update_tps(20.0);
        let c20 = st.active_pearl_cue(stand, 0, &wp).expect("cue at stand");
        st.update_tps(12.0);
        let c12 = st.active_pearl_cue(stand, 0, &wp).expect("cue at 12 tps");
        assert!(c12.seconds_remaining > c20.seconds_remaining);

        // Low/NaN/0 TPS clamp safely without NaN or negative values.
        st.update_tps(f32::NAN);
        let c_nan = st.active_pearl_cue(stand, 500, &wp).expect("cue nan safe");
        assert!(c_nan.ticks_remaining.is_finite() && c_nan.ticks_remaining >= 0.0);
        st.update_tps(1.0);
        let c_low = st.active_pearl_cue(stand, 2_000, &wp).expect("cue low tps");
        assert!(c_low.seconds_remaining.is_finite() && c_low.seconds_remaining >= 0.0);
    }

    #[test]
    fn detects_double_pearl_throw_within_window() {
        let mut st = PearlsState::default();
        assert!(!st.on_pearl_thrown(1_000, [0.0, 77.0, 0.0]));
        assert!(st.on_pearl_thrown(1_350, [0.0, 77.0, 0.0]));
        assert!(!st.on_pearl_thrown(3_000, [0.0, 77.0, 0.0]));
    }

    #[test]
    fn cancel_helper_and_etherwarp_phase_gating() {
        let wp = KuudraWaypoints::default();
        let st = PearlsState::default();
        let off = st.cancel_helper_offset([10.0, 80.0, 20.0], [15.0, 79.0, 18.0]);
        assert_eq!(off, [5.0, -1.0, -2.0]);

        assert!(!st.etherwarp_targets(&wp, KuudraPhase::Supplies).is_empty());
        assert!(!st.etherwarp_targets(&wp, KuudraPhase::Stun).is_empty());
        assert!(st.etherwarp_targets(&wp, KuudraPhase::Idle).is_empty());
        assert!(st.etherwarp_targets(&wp, KuudraPhase::BossP5).is_empty());

        let cue = PearlCue {
            target: [-94.0, 79.0, -106.0],
            ticks_remaining: 2.0,
            seconds_remaining: 0.1,
            throw_now: true,
            is_double: false,
        };
        assert_eq!(st.waypoint_lines([0.0, 0.0, 0.0], None, &[]).len(), 0);
        assert_eq!(
            st.waypoint_lines([0.0, 0.0, 0.0], Some(&cue), &wp.etherwarp_spots)
                .len(),
            2
        );
    }
}
