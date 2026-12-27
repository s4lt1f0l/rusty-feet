use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::reminders::{Pile, Pre, parse_missing_pile};
use crate::features::kuudra::state::PartyChatOutbox;
use crate::features::kuudra::waypoints_data::DropOffPile;
use std::collections::{HashMap, HashSet};

const TOTAL_SUPPLIES: u32 = 6;
const GIANT_PULL_RADIUS: f64 = 12.0;
const TENTACLE_REACH_RADIUS: f64 = 8.5;
const TENTACLE_MEMORY_MS: u64 = 2_000;
const PICKUP_TITLE_TIMEOUT_MS: u64 = 750;
const PICKUP_DURATION_MS: u64 = 2_400;
const ALERT_HOLD_MS: u64 = 3_000;
const PRE_CHECK_RADIUS: f64 = 18.0;
const DESYNC_GRACE_MS: u64 = 250;
const PARTIAL_SPAWN_MAX: usize = 2;
const FALLBACK_CHECK_DELAY_MS: u64 = 10_000;
const ZOMBIE_MATCH_XZ: f64 = 3.5;
const ZOMBIE_MATCH_Y: f64 = 4.0;
const COMPLETED_STAND_XZ: f64 = 2.5;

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
#[allow(dead_code)]
pub struct CrateZombie {
    pub id: u32,
    pub pos: [f64; 3],
    pub bbox: [[f64; 3]; 2],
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
    pub reel_range: bool,
    pub reel_range_radius: f64,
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
            reel_range: true,
            reel_range_radius: GIANT_PULL_RADIUS,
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
    pub detected_pre: Option<Pre>,
    pub missing_pre_id: Option<u8>,
    pub no_pre_checked: bool,
    pub first_supply_seen_ms: Option<u64>,
    pub crates: Vec<SupplyCrate>,
    pub crate_hitboxes: Vec<[[f64; 3]; 2]>,
    pub giants: Vec<GiantEntity>,
    pub tentacles: Vec<TentacleSample>,
    pub pickup_start_ms: Option<u64>,
    pub pickup_pct: Option<u32>,
    pub last_pickup_title_ms: u64,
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

pub fn crate_in_reel_range(player_pos: [f64; 3], crate_pos: [f64; 3], radius: f64) -> bool {
    radius.is_finite() && radius > 0.0 && dist_xz(player_pos, crate_pos) <= radius
}

fn dist_3d(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn is_player_chat(clean: &str) -> bool {
    let trimmed = clean.trim();
    trimmed.contains(": ") && !trimmed.starts_with("[NPC] ")
}

#[allow(dead_code)]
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

pub fn pile_no_pre_id(pile: Pile) -> u8 {
    match pile {
        Pile::X => 1,
        Pile::XCannon => 2,
        Pile::Square => 3,
        Pile::Slash => 4,
        Pile::Equals => 5,
        Pile::Triangle => 6,
        Pile::Shop => 7,
    }
}

pub fn pre_name(pre: Pre) -> &'static str {
    match pre {
        Pre::Triangle => "Triangle",
        Pre::X => "X",
        Pre::Equals => "Equals",
        Pre::Slash => "Slash",
    }
}

fn pre_no_pre_id(pre: Pre) -> u8 {
    match pre {
        Pre::X => 1,
        Pre::Slash => 4,
        Pre::Equals => 5,
        Pre::Triangle => 6,
    }
}

fn pre_secondary(pre: Pre) -> Option<(&'static str, [f64; 3], f64, u8)> {
    match pre {
        Pre::Triangle => Some(("Shop", [-81.0, 76.0, -143.0], 18.0, 7)),
        Pre::X => Some(("X Cannon", [-143.0, 76.0, -125.0], 16.0, 2)),
        Pre::Slash => Some(("Square", [-143.0, 76.0, -80.0], 20.0, 3)),
        Pre::Equals => None,
    }
}

pub fn parse_supply_progress_title(raw: &str) -> Option<u32> {
    let clean = clean_hypixel_text(raw);
    let trimmed = clean.trim();
    if !trimmed.starts_with('[') {
        return None;
    }
    let close = trimmed.find(']')?;
    let inside = &trimmed[1..close];
    if inside.is_empty() || !inside.chars().all(|c| c == '|' || c == ' ') {
        return None;
    }
    let after = trimmed[close + 1..].trim();
    let num_str = after.strip_suffix('%')?.trim();
    let val = num_str.parse::<u32>().ok()?;
    (val <= 100).then_some(val)
}

impl SuppliesState {
    pub fn on_run_reset(&mut self) {
        self.phase_start_ms = None;
        self.recovered_count = 0;
        self.pickup_timers.clear();
        self.seen_recoveries.clear();
        self.missing_pre_reported = false;
        self.second_supply_reported = false;
        self.detected_pre = None;
        self.missing_pre_id = None;
        self.no_pre_checked = false;
        self.first_supply_seen_ms = None;
        self.crates.clear();
        self.crate_hitboxes.clear();
        self.giants.clear();
        self.tentacles.clear();
        self.clear_pickup();
        self.completed_piles.clear();
        self.alert = None;
        self.placement_total_ms = 0;
        self.player_pickup_start.clear();
    }

    pub fn on_phase_start(&mut self, now_ms: u64) {
        self.on_run_reset();
        self.phase_start_ms = Some(now_ms);
    }

    pub fn clear_pickup(&mut self) {
        self.pickup_start_ms = None;
        self.pickup_pct = None;
        self.last_pickup_title_ms = 0;
    }

    pub fn lock_pre_spot(&mut self, player_pos: [f64; 3]) -> Option<Pre> {
        if self.detected_pre.is_none() {
            self.detected_pre = Pre::ALL.iter().copied().find(|p| {
                let (c, r) = p.center_radius();
                dist_3d(player_pos, c) < r
            });
        }
        self.detected_pre
    }

    pub fn on_title(&mut self, raw_title: &str, now_ms: u64) -> Option<u32> {
        let pct = parse_supply_progress_title(raw_title)?;
        self.pickup_pct = Some(pct);
        self.last_pickup_title_ms = now_ms;
        self.pickup_start_ms.get_or_insert(now_ms);
        Some(pct)
    }

    pub fn on_chat(
        &mut self,
        plain: &str,
        self_name: Option<&str>,
        now_ms: u64,
        cfg: &SuppliesConfig,
        outbox: &mut PartyChatOutbox,
    ) -> bool {
        let clean = clean_hypixel_text(plain);
        if clean.is_empty() {
            return false;
        }
        if let Some(rest) = clean.strip_prefix("Party > ")
            && let Some((_, body)) = rest.split_once(": ")
        {
            if let Some(pile) = parse_missing_pile(body) {
                let id = pile_no_pre_id(pile);
                if self.missing_pre_id.is_none() {
                    self.missing_pre_id = Some(id);
                }
            }
            return false;
        }
        if is_player_chat(&clean) {
            return false;
        }
        if clean.contains("Head over to the main platform") && self.phase_start_ms.is_none() {
            self.phase_start_ms = Some(now_ms);
            return false;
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
            return false;
        }
        if clean.contains("You retrieved some of Elle's supplies from the Lava!") {
            self.clear_pickup();
            return true;
        }
        if clean.contains("dropped Elle's supplies back into the lava")
            || clean.contains("You moved and the Chest slipped out of your hands!")
        {
            self.clear_pickup();
            self.alert = Some((
                "SUPPLY DROPPED!".to_owned(),
                clean,
                0xFF5555,
                now_ms + ALERT_HOLD_MS,
            ));
            return true;
        }
        if let Some((who_raw, rest)) = clean.split_once(" recovered")
            && let Some(count) = parse_supply_count(rest)
        {
            let player = who_raw
                .split_whitespace()
                .last()
                .unwrap_or(who_raw)
                .to_owned();
            let count = count.min(TOTAL_SUPPLIES);
            let dedup_key = format!("{player}:{count}");
            if !self.seen_recoveries.insert(dedup_key) {
                return false;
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
                self.clear_pickup();
                if cfg.custom_recovery_enabled {
                    let msg = cfg
                        .custom_recovery_template
                        .replace("{count}", &self.recovered_count.to_string())
                        .replace("{time}", &format!("{secs:.1}"));
                    outbox.enqueue_party(format!("rec:{count}"), msg, now_ms);
                }
                return true;
            }
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    pub fn on_entities(
        &mut self,
        crates: Vec<SupplyCrate>,
        zombies: &[CrateZombie],
        supply_stands: &[[f64; 3]],
        giants: Vec<GiantEntity>,
        completed_stands: &[[f64; 3]],
        drop_off_piles: &[DropOffPile; 6],
        tentacles: Vec<[f64; 3]>,
        _player_pos: [f64; 3],
        now_ms: u64,
    ) {
        if !crates.is_empty() && self.first_supply_seen_ms.is_none() {
            self.first_supply_seen_ms = Some(now_ms);
        }
        self.crate_hitboxes.clear();
        for z in zombies {
            let near_crate = crates.iter().any(|c| {
                (z.pos[1] - c.pos[1]).abs() <= ZOMBIE_MATCH_Y
                    && dist_xz(z.pos, c.pos) <= ZOMBIE_MATCH_XZ
            });
            let near_stand = supply_stands.iter().any(|sp| {
                (z.pos[1] - sp[1]).abs() <= ZOMBIE_MATCH_Y
                    && dist_xz(z.pos, *sp) <= ZOMBIE_MATCH_XZ
            });
            if near_crate || near_stand {
                self.crate_hitboxes.push(z.bbox);
            }
        }
        for stand in completed_stands {
            for (idx, pile) in drop_off_piles.iter().enumerate() {
                if dist_xz(*stand, pile.pos) <= COMPLETED_STAND_XZ {
                    self.completed_piles.insert(idx);
                }
            }
        }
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

    pub fn detect_and_check_no_pre(
        &mut self,
        player_pos: [f64; 3],
        now_ms: u64,
        cfg: &SuppliesConfig,
        outbox: &mut PartyChatOutbox,
        force_check: bool,
    ) {
        if self.no_pre_checked {
            return;
        }
        let Some(pre) = self.lock_pre_spot(player_pos) else {
            return;
        };
        let elapsed_ok = self
            .phase_start_ms
            .is_some_and(|s| now_ms.saturating_sub(s) >= FALLBACK_CHECK_DELAY_MS);
        let spawns_ready = !self.crates.is_empty()
            && (self.crates.len() > PARTIAL_SPAWN_MAX
                || self
                    .first_supply_seen_ms
                    .is_some_and(|f| now_ms.saturating_sub(f) >= DESYNC_GRACE_MS));
        if !force_check && !elapsed_ok && !spawns_ready {
            return;
        }
        self.no_pre_checked = true;

        let (pre_center, _) = pre.center_radius();
        let has_pre = self
            .crates
            .iter()
            .any(|c| dist_3d(c.pos, pre_center) < PRE_CHECK_RADIUS);
        if !has_pre && !self.missing_pre_reported {
            self.missing_pre_reported = true;
            self.missing_pre_id = Some(pre_no_pre_id(pre));
            self.alert = Some((
                format!("NO {}!", pre_name(pre).to_ascii_uppercase()),
                "Pre supply missing".to_owned(),
                0xFF5555,
                now_ms + ALERT_HOLD_MS,
            ));
            if cfg.no_pre_chat {
                outbox.enqueue_party("nopre", format!("No {}!", pre_name(pre)), now_ms);
            }
        }

        if let Some((sec_name, sec_pos, sec_rad, sec_id)) = pre_secondary(pre) {
            let mut pre_candidates = 0usize;
            let mut shared_candidate = false;
            let mut exclusive_sec = false;
            for c in &self.crates {
                let near_pre = dist_3d(c.pos, pre_center) < PRE_CHECK_RADIUS;
                let near_sec = dist_3d(c.pos, sec_pos) < sec_rad;
                if near_pre {
                    pre_candidates += 1;
                }
                if !near_sec {
                    continue;
                }
                if !near_pre {
                    exclusive_sec = true;
                    break;
                }
                shared_candidate = true;
            }
            let has_secondary = exclusive_sec || (shared_candidate && pre_candidates >= 2);
            if !has_secondary && !self.second_supply_reported {
                self.second_supply_reported = true;
                if self.missing_pre_id.is_none() {
                    self.missing_pre_id = Some(sec_id);
                }
                if cfg.second_supply_chat {
                    outbox.enqueue_party("second_supply", format!("No {sec_name}!"), now_ms);
                }
            }
        }
    }

    pub fn crate_priority_order(&self, player_pos: [f64; 3]) -> Vec<(usize, f64)> {
        let mut ranked: Vec<(usize, f64)> = self
            .crates
            .iter()
            .enumerate()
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
        if let Some(pct) = self.pickup_pct
            && now_ms.saturating_sub(self.last_pickup_title_ms) <= PICKUP_TITLE_TIMEOUT_MS
        {
            return Some((pct as f32 / 100.0).clamp(0.0, 1.0));
        }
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
    use crate::features::kuudra::waypoints_data::default_drop_off_piles;

    #[test]
    fn parses_supply_progress_title_and_hypixel_chat_triggers() {
        assert_eq!(parse_supply_progress_title("§a[||||   ] §f47%"), Some(47));
        assert_eq!(parse_supply_progress_title("[||||||||||] 100%"), Some(100));
        assert_eq!(parse_supply_progress_title("§cKUUDRA DOWN!"), None);

        let mut st = SuppliesState::default();
        let mut outbox = PartyChatOutbox::default();
        let cfg = SuppliesConfig {
            no_pre_chat: true,
            second_supply_chat: true,
            custom_recovery_enabled: true,
            ..SuppliesConfig::default()
        };
        st.on_phase_start(1_000);
        assert_eq!(st.on_title("[||||   ] 47%", 1_200), Some(47));
        assert!(st.smooth_pickup_ratio(1_400).is_some_and(|r| (r - 0.47).abs() < 0.01));

        assert!(!st.on_chat(
            "Bob: You retrieved some of Elle's supplies from the Lava!",
            Some("Alice"),
            1_500,
            &cfg,
            &mut outbox
        ));
        assert!(st.pickup_pct.is_some());

        assert!(st.on_chat(
            "You retrieved some of Elle's supplies from the Lava!",
            Some("Alice"),
            1_600,
            &cfg,
            &mut outbox
        ));
        assert!(st.pickup_pct.is_none());

        assert!(st.on_chat(
            "Alice dropped Elle's supplies back into the lava! Oops!",
            Some("Alice"),
            1_700,
            &cfg,
            &mut outbox
        ));
        assert_eq!(st.active_alert(1_800).map(|(t, _, _)| t), Some("SUPPLY DROPPED!"));

        for i in 1..=6_u32 {
            let line = format!("Alice recovered one of Elle's supplies! ({i}/6)");
            st.on_chat(&line, Some("Alice"), 2_000 + u64::from(i) * 3_000, &cfg, &mut outbox);
            st.on_chat(&line, Some("Alice"), 2_000 + u64::from(i) * 3_000 + 50, &cfg, &mut outbox);
        }
        assert_eq!(st.recovered_count, 6);
        assert_eq!(st.pickup_timers.len(), 6);
        assert!(outbox.poll(25_000).is_some_and(|m| m.starts_with("/pc Recovered supply")));
    }

    #[test]
    fn matches_zombie_hitboxes_marks_completed_piles_and_detects_no_pre_with_overlap() {
        let piles = default_drop_off_piles();
        let mut st = SuppliesState::default();
        let mut outbox = PartyChatOutbox::default();
        let cfg = SuppliesConfig {
            no_pre_chat: true,
            second_supply_chat: true,
            ..SuppliesConfig::default()
        };
        st.on_phase_start(1_000);

        let crates = vec![
            SupplyCrate { id: 1, pos: [-142.0, 75.0, -135.0], carried: true },
            SupplyCrate { id: 2, pos: [-67.0, 75.0, -122.0], carried: true },
            SupplyCrate { id: 3, pos: [-65.0, 75.0, -87.0], carried: true },
        ];
        let zombies = vec![
            CrateZombie {
                id: 10,
                pos: [-141.0, 75.0, -134.5],
                bbox: [[-141.3, 75.0, -134.8], [-140.7, 77.0, -134.2]],
            },
            CrateZombie {
                id: 11,
                pos: [-100.0, 75.0, -100.0],
                bbox: [[-100.3, 75.0, -100.3], [-99.7, 77.0, -99.7]],
            },
        ];
        let completed_stands = vec![piles[0].pos];
        let supply_stands = vec![[-100.0, 75.5, -100.0]];
        st.on_entities(
            crates,
            &zombies,
            &supply_stands,
            vec![],
            &completed_stands,
            &piles,
            vec![[-140.0, 75.0, -135.0]],
            [-142.5, 77.0, -151.0],
            1_500,
        );
        assert_eq!(st.crate_hitboxes.len(), 2);
        assert!(st.completed_piles.contains(&0));
        assert!(!st.completed_piles.contains(&1));

        st.detect_and_check_no_pre([-142.5, 77.0, -151.0], 1_600, &cfg, &mut outbox, false);
        assert_eq!(st.detected_pre, Some(Pre::X));
        assert!(st.second_supply_reported);
        assert_eq!(st.missing_pre_id, Some(2));
        assert_eq!(outbox.poll(1_600), Some("/pc No X Cannon!".into()));

        st.on_entities(
            vec![],
            &[],
            &[],
            vec![],
            &[],
            &piles,
            vec![],
            [-142.5, 77.0, -151.0],
            4_000,
        );
        assert!(st.tentacles.is_empty());
    }

    #[test]
    fn crate_reel_range_checks_xz_radius_and_bounds() {
        assert!(crate_in_reel_range([0.0, 80.0, 0.0], [10.0, 75.0, 0.0], 12.0));
        assert!(crate_in_reel_range([0.0, 80.0, 0.0], [12.0, 75.0, 0.0], 12.0));
        assert!(!crate_in_reel_range([0.0, 80.0, 0.0], [12.1, 75.0, 0.0], 12.0));
        assert!(!crate_in_reel_range([0.0, 80.0, 0.0], [1.0, 75.0, 0.0], 0.0));
        assert!(!crate_in_reel_range([0.0, 80.0, 0.0], [1.0, 75.0, 0.0], -5.0));
        assert!(!crate_in_reel_range([0.0, 80.0, 0.0], [1.0, 75.0, 0.0], f64::NAN));
    }
}
