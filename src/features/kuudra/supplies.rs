//! `KuudraSupplies` — Supply/Pile/Drop-Off beacons, Crate Priority, 0/6 progress & pickup timers,
//! Smooth Crate Pickup bar, No Pre & 2nd Supply alerts, Already Picking / Custom Recovery message,
//! Giant Hitbox & Pull Predictor, and Tentacle Reach memory & Grab Warning.

use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::reminders::{Pile, Pre, parse_missing_pile};
use crate::features::kuudra::state::PartyChatOutbox;
use std::collections::{HashMap, HashSet};

const TOTAL_SUPPLIES: u32 = 6;
const GIANT_PULL_RADIUS: f64 = 12.0;
const TENTACLE_REACH_RADIUS: f64 = 8.5;
const TENTACLE_MEMORY_MS: u64 = 20_000;
const PICKUP_DURATION_MS: u64 = 2_400;
const ALERT_HOLD_MS: u64 = 3_000;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct GiantEntity {
    pub id: u32,
    pub pos: [f64; 3],
    pub bbox: [[f64; 3]; 2],
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SupplyCrate {
    pub id: u32,
    pub pos: [f64; 3],
    pub carried: bool,
}

#[derive(Debug, Clone)]
pub struct TentacleSample {
    pub pos: [f64; 3],
    pub seen_ms: u64,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SuppliesConfig {
    pub beacons: bool,
    pub priority_hud: bool,
    pub progress_hud: bool,
    pub smooth_pickup: bool,
    pub no_pre_chat: bool,
    pub second_supply_chat: bool,
    pub already_picking_alert: bool,
    pub custom_recovery_enabled: bool,
    pub custom_recovery_template: String,
    pub giant_hitbox: bool,
    pub tentacle_warn: bool,
    pub through_walls: bool,
}

impl Default for SuppliesConfig {
    fn default() -> Self {
        Self {
            beacons: true,
            priority_hud: true,
            progress_hud: true,
            smooth_pickup: true,
            no_pre_chat: false,
            second_supply_chat: false,
            already_picking_alert: true,
            custom_recovery_enabled: false,
            custom_recovery_template: "Recovered supply {count}/6 ({time}s)".to_owned(),
            giant_hitbox: true,
            tentacle_warn: true,
            through_walls: true,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SupplyTimerEntry {
    pub player: String,
    pub secs: f32,
}

#[derive(Debug, Default)]
pub struct SuppliesState {
    pub phase_start_ms: Option<u64>,
    pub recovered_count: u32,
    pub pickup_timers: Vec<SupplyTimerEntry>,
    pub seen_recoveries: HashSet<String>,
    pub missing_pre_reported: bool,
    pub second_supply_reported: bool,
    pub crates: Vec<SupplyCrate>,
    pub giants: Vec<GiantEntity>,
    pub tentacles: Vec<TentacleSample>,
    pub pickup_start_ms: Option<u64>,
    pub completed_piles: HashSet<usize>,
    pub alert: Option<(String, String, u32, u64)>,
    pub placement_total_ms: u64,
    player_pickup_start: HashMap<String, u64>,
}

fn dist_xz(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dz = a[2] - b[2];
    (dx * dx + dz * dz).sqrt()
}

pub fn pile_name(pile: Pile) -> &'static str {
    match pile {
        Pile::X => "X",
        Pile::XCannon => "X Cannon",
        Pile::Square => "Square",
        Pile::Slash => "Slash",
        Pile::Equals => "Equals",
        Pile::Triangle => "Triangle",
        Pile::Shop => "Shop",
    }
}

#[allow(dead_code)]
pub fn pre_name(pre: Pre) -> &'static str {
    match pre {
        Pre::Triangle => "Triangle",
        Pre::X => "X",
        Pre::Equals => "Equals",
        Pre::Slash => "Slash",
    }
}

#[allow(dead_code)]
impl SuppliesState {
    pub fn on_run_reset(&mut self) {
        self.phase_start_ms = None;
        self.recovered_count = 0;
        self.pickup_timers.clear();
        self.seen_recoveries.clear();
        self.missing_pre_reported = false;
        self.second_supply_reported = false;
        self.crates.clear();
        self.giants.clear();
        self.tentacles.clear();
        self.pickup_start_ms = None;
        self.completed_piles.clear();
        self.alert = None;
        self.placement_total_ms = 0;
        self.player_pickup_start.clear();
    }

    pub fn on_phase_start(&mut self, now_ms: u64) {
        self.on_run_reset();
        self.phase_start_ms = Some(now_ms);
    }

    pub fn on_chat(
        &mut self,
        plain: &str,
        self_name: Option<&str>,
        now_ms: u64,
        cfg: &SuppliesConfig,
        outbox: &mut PartyChatOutbox,
    ) {
        let clean = clean_hypixel_text(plain);
        if clean.is_empty() {
            return;
        }
        if clean.contains("Head over to the main platform") && self.phase_start_ms.is_none() {
            self.phase_start_ms = Some(now_ms);
            return;
        }
        if clean.contains("Someone else is already picking up") {
            if cfg.already_picking_alert {
                self.alert = Some((
                    "ALREADY PICKING!".to_owned(),
                    "Switch to another supply".to_owned(),
                    0xFFAA00,
                    now_ms + ALERT_HOLD_MS,
                ));
            }
            return;
        }
        if clean.contains("dropped a supply") {
            self.alert = Some((
                "SUPPLY DROPPED!".to_owned(),
                clean.clone(),
                0xFF5555,
                now_ms + ALERT_HOLD_MS,
            ));
            return;
        }
        // Track recovery lines: "<Player> recovered one of Elle's supplies! (N/6)"
        if let Some((who_raw, rest)) = clean.split_once(" recovered one of Elle's supplies!") {
            let player = who_raw.split_whitespace().last().unwrap_or(who_raw).to_owned();
            let count = parse_supply_count(rest)
                .unwrap_or_else(|| self.recovered_count.saturating_add(1))
                .min(TOTAL_SUPPLIES);
            let dedup_key = format!("{player}:{count}");
            if !self.seen_recoveries.insert(dedup_key) {
                return;
            }
            self.recovered_count = self.recovered_count.max(count);
            let start = self
                .player_pickup_start
                .remove(&player)
                .or(self.phase_start_ms)
                .unwrap_or(now_ms);
            let secs = (now_ms.saturating_sub(start) as f32 / 1000.0).max(0.0);
            self.placement_total_ms = self
                .placement_total_ms
                .saturating_add(now_ms.saturating_sub(start));
            self.pickup_timers.push(SupplyTimerEntry {
                player: player.clone(),
                secs,
            });
            if self_name.is_some_and(|me| player.eq_ignore_ascii_case(me)) {
                self.pickup_start_ms = None;
                if cfg.custom_recovery_enabled {
                    let msg = cfg
                        .custom_recovery_template
                        .replace("{count}", &self.recovered_count.to_string())
                        .replace("{time}", &format!("{secs:.1}"));
                    outbox.enqueue_party(format!("rec:{count}"), msg, now_ms);
                }
            }
            return;
        }
        // Party No-Pre / 2nd Supply detection.
        if let Some(pile) = parse_missing_pile(&clean) {
            if !self.missing_pre_reported {
                self.missing_pre_reported = true;
                if cfg.no_pre_chat {
                    outbox.enqueue_party(
                        "nopre",
                        format!("No {}!", pile_name(pile)),
                        now_ms,
                    );
                }
            } else if !self.second_supply_reported {
                self.second_supply_reported = true;
                if cfg.second_supply_chat {
                    outbox.enqueue_party(
                        "second_supply",
                        format!("2nd supply: {}", pile_name(pile)),
                        now_ms,
                    );
                }
            }
        }
    }

    pub fn report_no_pre(
        &mut self,
        pre: Pre,
        now_ms: u64,
        cfg: &SuppliesConfig,
        outbox: &mut PartyChatOutbox,
    ) {
        if self.missing_pre_reported {
            return;
        }
        self.missing_pre_reported = true;
        if cfg.no_pre_chat {
            outbox.enqueue_party("nopre", format!("No {}!", pre_name(pre)), now_ms);
        }
    }

    pub fn report_second_supply(
        &mut self,
        pile: Pile,
        now_ms: u64,
        cfg: &SuppliesConfig,
        outbox: &mut PartyChatOutbox,
    ) {
        if self.second_supply_reported {
            return;
        }
        self.second_supply_reported = true;
        if cfg.second_supply_chat {
            outbox.enqueue_party(
                "second_supply",
                format!("2nd supply: {}", pile_name(pile)),
                now_ms,
            );
        }
    }

    pub fn on_action_bar(&mut self, action_bar: &str, now_ms: u64) {
        let lower = clean_hypixel_text(action_bar).to_ascii_lowercase();
        if lower.contains("picking up supply") || lower.contains("recovering") {
            self.pickup_start_ms.get_or_insert(now_ms);
        } else if lower.contains("recovered") {
            self.pickup_start_ms = None;
        }
    }

    pub fn on_entities(
        &mut self,
        crates: Vec<SupplyCrate>,
        giants: Vec<GiantEntity>,
        tentacles: Vec<[f64; 3]>,
        _player_pos: [f64; 3],
        now_ms: u64,
    ) {
        self.crates = crates;
        self.giants = giants;
        self.tentacles
            .retain(|t| now_ms.saturating_sub(t.seen_ms) <= TENTACLE_MEMORY_MS);
        for pos in tentacles {
            if let Some(existing) = self.tentacles.iter_mut().find(|t| dist_xz(t.pos, pos) < 3.0) {
                existing.pos = pos;
                existing.seen_ms = now_ms;
            } else {
                self.tentacles.push(TentacleSample { pos, seen_ms: now_ms });
            }
        }
    }

    pub fn crate_priority_order(&self, player_pos: [f64; 3]) -> Vec<(usize, f64)> {
        let mut ranked: Vec<(usize, f64)> = self
            .crates
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.carried)
            .map(|(idx, c)| (idx, dist_xz(player_pos, c.pos)))
            .collect();
        ranked.sort_by(|a, b| a.1.total_cmp(&b.1));
        ranked
    }

    pub fn giant_pull_warning(&self, player_pos: [f64; 3]) -> bool {
        self.giants
            .iter()
            .any(|g| dist_xz(player_pos, g.pos) <= GIANT_PULL_RADIUS)
    }

    pub fn tentacle_danger(&self, player_pos: [f64; 3], now_ms: u64) -> Option<f64> {
        self.tentacles
            .iter()
            .filter(|t| now_ms.saturating_sub(t.seen_ms) <= TENTACLE_MEMORY_MS)
            .map(|t| dist_xz(player_pos, t.pos))
            .filter(|&d| d <= TENTACLE_REACH_RADIUS)
            .min_by(|a, b| a.total_cmp(b))
    }

    pub fn smooth_pickup_ratio(&self, now_ms: u64) -> Option<f32> {
        let start = self.pickup_start_ms?;
        let elapsed = now_ms.saturating_sub(start) as f32;
        if elapsed > PICKUP_DURATION_MS as f32 + 500.0 {
            return None;
        }
        Some((elapsed / PICKUP_DURATION_MS as f32).clamp(0.0, 1.0))
    }

    pub fn progress_lines(&self) -> Vec<String> {
        let mut lines = vec![format!("Supplies: {}/{TOTAL_SUPPLIES}", self.recovered_count)];
        if !self.pickup_timers.is_empty() {
            let avg = (self.placement_total_ms as f32 / self.pickup_timers.len() as f32) / 1000.0;
            lines.push(format!("Avg Pickup: {avg:.1}s"));
            for entry in self.pickup_timers.iter().rev().take(3) {
                lines.push(format!("  {} {:.1}s", entry.player, entry.secs));
            }
        }
        lines
    }

    pub fn active_alert(&self, now_ms: u64) -> Option<(&str, &str, u32)> {
        let (t, s, c, exp) = self.alert.as_ref()?;
        (now_ms < *exp).then_some((t.as_str(), s.as_str(), *c))
    }
}

fn parse_supply_count(rest: &str) -> Option<u32> {
    let open = rest.find('(')?;
    let slash = rest[open..].find('/')?;
    rest[open + 1..open + slash].trim().parse::<u32>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase1_replay_tracks_six_supplies_timers_and_no_pre() {
        let mut st = SuppliesState::default();
        let mut outbox = PartyChatOutbox::default();
        let cfg = SuppliesConfig {
            no_pre_chat: true,
            second_supply_chat: true,
            custom_recovery_enabled: true,
            ..SuppliesConfig::default()
        };
        st.on_phase_start(1_000);
        st.report_no_pre(Pre::Triangle, 1_500, &cfg, &mut outbox);
        // Duplicate call ignored.
        st.report_no_pre(Pre::X, 1_600, &cfg, &mut outbox);
        st.report_second_supply(Pile::Square, 2_000, &cfg, &mut outbox);

        assert_eq!(outbox.poll(1_500), Some("/pc No Triangle!".into()));
        assert_eq!(outbox.poll(2_600), Some("/pc 2nd supply: Square".into()));

        for i in 1..=6_u32 {
            let line = format!("Alice recovered one of Elle's supplies! ({i}/6)");
            st.on_chat(&line, Some("Alice"), 1_000 + u64::from(i) * 3_000, &cfg, &mut outbox);
            // Duplicate chat line is idempotent.
            st.on_chat(&line, Some("Alice"), 1_000 + u64::from(i) * 3_000 + 50, &cfg, &mut outbox);
        }
        assert_eq!(st.recovered_count, 6);
        assert_eq!(st.pickup_timers.len(), 6);
        assert!(st.progress_lines()[0].contains("6/6"));
        assert!(outbox.poll(25_000).is_some_and(|m| m.starts_with("/pc Recovered supply")));
    }

    #[test]
    fn crate_priority_giant_pull_and_tentacle_reach_geometry() {
        let mut st = SuppliesState::default();
        let crates = vec![
            SupplyCrate { id: 1, pos: [10.0, 77.0, 0.0], carried: false },
            SupplyCrate { id: 2, pos: [2.0, 77.0, 0.0], carried: true },
            SupplyCrate { id: 3, pos: [5.0, 77.0, 0.0], carried: false },
        ];
        let giants = vec![GiantEntity {
            id: 99,
            pos: [3.0, 77.0, 0.0],
            bbox: [[2.0, 76.0, -1.0], [4.0, 86.0, 1.0]],
        }];
        st.on_entities(crates, giants, vec![[4.0, 77.0, 0.0]], [0.0, 77.0, 0.0], 1_000);

        let prio = st.crate_priority_order([0.0, 77.0, 0.0]);
        assert_eq!(prio.len(), 2);
        assert_eq!(prio[0].0, 2); // crate id 3 at distance 5
        assert_eq!(prio[1].0, 0); // crate id 1 at distance 10

        assert!(st.giant_pull_warning([0.0, 77.0, 0.0]));
        assert!(!st.giant_pull_warning([50.0, 77.0, 50.0]));

        assert!(st.tentacle_danger([0.0, 77.0, 0.0], 2_000).is_some());
        assert!(st.tentacle_danger([0.0, 77.0, 0.0], 25_000).is_none());
    }
}
