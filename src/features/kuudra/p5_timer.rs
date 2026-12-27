//! #10 Kuudra P5 Timer — lair countdown, terracotta danger zone, and Solo DPS tracker.

use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::state::PartyChatOutbox;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KuudraDirection {
    Front,
    Back,
    Left,
    Right,
}

impl KuudraDirection {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Front => "FRONT",
            Self::Back => "BACK",
            Self::Left => "LEFT",
            Self::Right => "RIGHT",
        }
    }

    pub const fn color(self) -> u32 {
        match self {
            Self::Front => 0x55FF55,
            Self::Back => 0xFF5555,
            Self::Left => 0x55FFFF,
            Self::Right => 0xFFAA00,
        }
    }
}

pub fn kuudra_direction(pos: [f64; 3]) -> KuudraDirection {
    let dx = pos[0] - (-102.0);
    let dz = pos[2] - (-106.0);
    if dx.abs() >= dz.abs() {
        if dx >= 0.0 {
            KuudraDirection::Right
        } else {
            KuudraDirection::Left
        }
    } else if dz >= 0.0 {
        KuudraDirection::Back
    } else {
        KuudraDirection::Front
    }
}

pub fn kuudra_hp_summary(hp: f32, max_hp: f32) -> (f32, u32) {
    let safe_max = if max_hp.is_finite() && max_hp > 0.0 {
        max_hp
    } else {
        100_000.0
    };
    let pct = if hp.is_finite() {
        (hp / safe_max * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };
    let color = if pct > 50.0 {
        0xFF55_FF55
    } else if pct > 25.0 {
        0xFFFF_AA00
    } else {
        0xFFFF_5555
    };
    (pct, color)
}

pub fn kuudra_distance(player_pos: [f64; 3], kuudra_pos: [f64; 3]) -> f64 {
    let dx = player_pos[0] - kuudra_pos[0];
    let dy = player_pos[1] - kuudra_pos[1];
    let dz = player_pos[2] - kuudra_pos[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

pub fn predicted_kuudra_bbox(
    bbox: [[f64; 3]; 2],
    vel: [f64; 3],
    lookahead_ticks: f64,
) -> [[f64; 3]; 2] {
    let t = if lookahead_ticks.is_finite() {
        lookahead_ticks.clamp(0.0, 20.0)
    } else {
        0.0
    };
    [
        [
            bbox[0][0] + vel[0] * t,
            bbox[0][1] + vel[1] * t,
            bbox[0][2] + vel[2] * t,
        ],
        [
            bbox[1][0] + vel[0] * t,
            bbox[1][1] + vel[1] * t,
            bbox[1][2] + vel[2] * t,
        ],
    ]
}

const DROP_TICKS: i64 = 100;
const RISE_TICKS: i64 = 97;
const BAR_TICKS: i64 = 110;
const THRESHOLD: f32 = 0.2501;
const CANCEL_BELOW: f32 = 0.249;
const CANCEL_WINDOW: i64 = 40;
const DROP_MIN_DIST: f64 = 10.0;
const DROP_MEMORY_TICKS: i64 = 60;
const KUUDRA_RISE_Y: f64 = 100.0;
const PHASE_TICKS: f64 = 16.0;
const DANGER_TICKS: f64 = 79.0;
const LAIR_MAX_Y: i32 = 30;
const P5_HP_SCALE: f64 = 9_600.0;
const SOLO_HOLD_MS: u64 = 5_000;

const RUN_START: &str = "[NPC] Elle: Okay adventurers, I will go and fish up Kuudra!";
const FINAL_STAGE: &str = "[NPC] Elle: What's happening? Why isn't he dying?";

const DANGER_BLOCKS: &[&str] = &[
    "minecraft:green_terracotta",
    "minecraft:lime_terracotta",
    "minecraft:yellow_terracotta",
    "minecraft:orange_terracotta",
    "minecraft:red_terracotta",
];

pub fn terracotta_danger_phase(block_id: &str) -> Option<usize> {
    DANGER_BLOCKS.iter().position(|&id| id == block_id)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Source {
    Drop = 0,
    Kuudra = 1,
    Bar = 2,
}

#[derive(Debug, Clone)]
struct CountdownRun {
    anchor_tick: i64,
    anchor_ms: u64,
    source: Source,
    target_tick: i64,
    lair_ms: Option<u64>,
    zero_ms: Option<u64>,
    end_tick: Option<i64>,
    kuudra_rise_seen: bool,
}

#[derive(Debug, Clone)]
struct SoloState {
    name: String,
    start_tick: Option<i64>,
    start_hp: f32,
    hp: f32,
    end_tick: Option<i64>,
    end_ms: Option<u64>,
}

#[derive(Debug, Default)]
pub struct P5TimerState {
    tick: i64,
    last_tick_ms: u64,
    last_bar_progress: Option<f32>,
    last_drop_tick: Option<i64>,
    prev_player_pos: Option<[f64; 3]>,
    run: Option<CountdownRun>,
    in_lair: bool,
    danger_blocks: HashMap<[i32; 3], (usize, i64)>,
    was_in_danger: bool,
    // Solo DPS state
    team: HashSet<String>,
    dead: HashSet<String>,
    disconnected: HashSet<String>,
    final_stage: bool,
    p5_hit: bool,
    last_kuudra_id: Option<u32>,
    last_kuudra_hp: f32,
    solo: Option<SoloState>,
}

impl P5TimerState {
    pub fn reset_level(&mut self) {
        self.last_bar_progress = None;
        self.last_drop_tick = None;
        self.prev_player_pos = None;
        self.run = None;
        self.in_lair = false;
        self.danger_blocks.clear();
        self.was_in_danger = false;
        self.reset_solo();
    }

    fn reset_solo(&mut self) {
        self.team.clear();
        self.dead.clear();
        self.disconnected.clear();
        self.final_stage = false;
        self.p5_hit = false;
        self.last_kuudra_id = None;
        self.last_kuudra_hp = 0.0;
        self.solo = None;
    }

    pub fn in_lair(&self) -> bool {
        self.in_lair
    }

    pub fn on_boss_bar_progress(&mut self, progress: f32, now_ms: u64, in_kuudra: bool) {
        let prev = self.last_bar_progress.replace(progress);
        let Some(prev) = prev else {
            return;
        };
        if let Some(r) = &self.run {
            if progress < CANCEL_BELOW && self.tick - r.anchor_tick < CANCEL_WINDOW {
                self.run = None;
            }
            return;
        }
        if prev > THRESHOLD && progress <= THRESHOLD && in_kuudra {
            let mut nr = CountdownRun {
                anchor_tick: self.tick,
                anchor_ms: now_ms,
                source: Source::Bar,
                target_tick: self.tick + BAR_TICKS,
                lair_ms: None,
                zero_ms: None,
                end_tick: None,
                kuudra_rise_seen: false,
            };
            if let Some(drop) = self.last_drop_tick
                && (0..=DROP_MEMORY_TICKS).contains(&(nr.anchor_tick - drop))
            {
                nr.source = Source::Drop;
                nr.target_tick = drop + DROP_TICKS;
            }
            self.run = Some(nr);
        }
    }

    pub fn on_player_pos(&mut self, pos: [f64; 3], now_ms: u64, in_kuudra: bool) {
        if let Some(prev) = self.prev_player_pos {
            let dx = pos[0] - prev[0];
            let dy = pos[1] - prev[1];
            let dz = pos[2] - prev[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            if dist >= DROP_MIN_DIST && in_kuudra {
                let is_drop = prev[1] > 50.0 && (20.0..=26.0).contains(&pos[1]);
                let is_lair = pos[1] < 8.0;
                if is_drop {
                    self.last_drop_tick = Some(self.tick);
                    self.retarget(Source::Drop, self.tick + DROP_TICKS);
                }
                if is_lair {
                    self.in_lair = true;
                    if let Some(r) = &mut self.run
                        && r.lair_ms.is_none()
                    {
                        r.lair_ms = Some(now_ms.saturating_sub(r.anchor_ms));
                    }
                }
            }
        }
        self.prev_player_pos = Some(pos);
    }

    pub fn on_kuudra_pos(&mut self, y: f64) {
        if y > KUUDRA_RISE_Y
            && let Some(r) = &mut self.run
            && !r.kuudra_rise_seen
        {
            r.kuudra_rise_seen = true;
            self.retarget(Source::Kuudra, self.tick + RISE_TICKS);
        }
    }

    fn retarget(&mut self, source: Source, target_tick: i64) {
        let Some(r) = &mut self.run else {
            return;
        };
        if source > r.source || (source == r.source && source != Source::Bar) {
            return;
        }
        r.source = source;
        r.target_tick = target_tick;
        r.zero_ms = None;
    }

    pub fn on_tick(&mut self, now_ms: u64) {
        self.tick = self.tick.saturating_add(1);
        self.last_tick_ms = now_ms;
        let rem = self.run.as_ref().map(|r| (r.target_tick - self.tick) * 50);
        if let Some(r) = &mut self.run {
            if r.zero_ms.is_none() && rem.is_some_and(|v| v <= 0) {
                r.zero_ms = Some(now_ms.saturating_sub(r.anchor_ms));
            }
            if r.end_tick.is_none() && r.zero_ms.is_some() && r.lair_ms.is_some() {
                r.end_tick = Some(self.tick + 60);
            }
            if r.end_tick.is_some_and(|e| self.tick >= e)
                || now_ms.saturating_sub(r.anchor_ms) > 20_000
            {
                self.run = None;
            }
        }
    }

    pub fn countdown_text(&self, now_ms: u64) -> Option<String> {
        let r = self.run.as_ref()?;
        let since_tick = now_ms.saturating_sub(self.last_tick_ms).min(50) as i64;
        let mut rem = (r.target_tick - self.tick) * 50 - since_tick;
        if r.lair_ms.is_some() {
            rem = rem.min(0);
        }
        let since_anchor = now_ms.saturating_sub(r.anchor_ms);
        if rem <= 0 {
            let first = r.zero_ms.unwrap_or(u64::MAX).min(r.lair_ms.unwrap_or(u64::MAX));
            if since_anchor.saturating_sub(first) > 1_000 {
                return None;
            }
            return Some("P5!".to_owned());
        }
        let suffix = if r.source == Source::Bar { " (est.)" } else { "" };
        Some(format!("P5 in {:.2}s{suffix}", rem as f64 / 1000.0))
    }

    pub fn on_block_changed(&mut self, pos: [i32; 3], block_id: &str) {
        if !self.in_lair || pos[1] >= LAIR_MAX_Y {
            return;
        }
        match terracotta_danger_phase(block_id) {
            Some(phase) => {
                if self.danger_blocks.get(&pos).map(|&(p, _)| p) != Some(phase) {
                    self.danger_blocks.insert(pos, (phase, self.tick));
                }
            }
            None => {
                self.danger_blocks.remove(&pos);
            }
        }
    }

    pub fn update_danger(
        &mut self,
        underfoot: Option<([i32; 3], usize)>,
        now_ms: u64,
        sound_enabled: bool,
    ) -> (Option<String>, bool) {
        if !self.in_lair {
            self.was_in_danger = false;
            return (None, false);
        }
        let Some((pos, phase)) = underfoot else {
            self.was_in_danger = false;
            return (None, false);
        };
        let play_sound = !self.was_in_danger && sound_enabled;
        self.was_in_danger = true;
        let since = self
            .danger_blocks
            .get(&pos)
            .filter(|&&(p, _)| p == phase)
            .map(|&(_, t)| t)
            .unwrap_or(self.tick);
        let frac = now_ms.saturating_sub(self.last_tick_ms).min(50) as f64 / 50.0;
        let elapsed = (self.tick - since) as f64 + frac;
        let left_ticks = (DANGER_TICKS - phase as f64 * PHASE_TICKS - elapsed).max(0.0);
        (Some(format!("DANGER {:.1}s", left_ticks / 20.0)), play_sound)
    }

    pub fn on_chat(&mut self, raw_msg: &str, self_name: Option<&str>, in_kuudra: bool) {
        if !in_kuudra {
            return;
        }
        let msg = clean_hypixel_text(raw_msg);
        if msg == RUN_START {
            self.reset_solo();
            return;
        }
        if msg == FINAL_STAGE {
            self.final_stage = true;
            return;
        }
        if msg == "KUUDRA DOWN!" {
            self.end_solo(self.last_tick_ms);
            return;
        }
        if let Some((who, _)) = msg.split_once(" was FINAL KILLED by ")
            && is_name(who)
        {
            self.team.insert(who.to_owned());
            self.dead.insert(who.to_owned());
            return;
        }
        if let Some(rest) = msg.strip_prefix("☠ ") {
            if let Some(who) = rest.strip_suffix(" reconnected.")
                && is_name(who)
            {
                let name = self_or(who, self_name);
                self.disconnected.remove(&name);
                return;
            }
            if let Some((who, tail)) = rest.split_once(' ')
                && tail.contains("and became a ghost")
                && is_name(who)
            {
                let name = self_or(who, self_name);
                self.team.insert(name.clone());
                if tail.starts_with("disconnected") {
                    self.disconnected.insert(name);
                } else if self.final_stage {
                    self.dead.insert(name);
                }
            }
        }
    }

    fn end_solo(&mut self, now_ms: u64) {
        if let Some(s) = &mut self.solo
            && s.end_tick.is_none()
        {
            s.end_tick = Some(self.tick);
            s.end_ms = Some(now_ms);
        }
    }

    pub fn track_solo(
        &mut self,
        visible_players: &[String],
        self_name: Option<&str>,
        kuudra: Option<(u32, f32)>,
        now_ms: u64,
    ) {
        if let Some(me) = self_name {
            self.team.insert(me.to_owned());
        }
        for name in visible_players {
            self.team.insert(name.clone());
        }
        if !self.final_stage {
            return;
        }
        let Some((kid, hp)) = kuudra else {
            return;
        };
        if self.last_kuudra_id != Some(kid) {
            self.last_kuudra_id = Some(kid);
            self.last_kuudra_hp = hp;
            return;
        }
        let prev = self.last_kuudra_hp;
        self.last_kuudra_hp = hp;
        let dropped = hp < prev;
        let first_drop = dropped && !self.p5_hit;
        if dropped {
            self.p5_hit = true;
        }

        let mut alive_iter = self
            .team
            .iter()
            .filter(|n| !self.dead.contains(*n) && !self.disconnected.contains(*n));
        let alone = match (alive_iter.next(), alive_iter.next()) {
            (Some(only), None) => Some(only.clone()),
            _ => None,
        };

        if self.solo.is_none()
            && let Some(name) = &alone
        {
            self.solo = Some(SoloState {
                name: name.clone(),
                start_tick: None,
                start_hp: 0.0,
                hp: 0.0,
                end_tick: None,
                end_ms: None,
            });
        }
        let end_needed = self
            .solo
            .as_ref()
            .is_some_and(|s| s.end_tick.is_none() && alone.as_deref() != Some(s.name.as_str()));
        if end_needed {
            self.end_solo(now_ms);
            return;
        }
        if let Some(s) = &mut self.solo {
            if s.end_tick.is_some() {
                return;
            }
            if s.start_tick.is_none() {
                if !self.in_lair && !self.p5_hit {
                    return;
                }
                if first_drop {
                    s.start_tick = Some(self.tick - 1);
                    s.start_hp = prev;
                } else {
                    s.start_tick = Some(self.tick);
                    s.start_hp = hp;
                }
            }
            s.hp = hp;
            if hp <= 0.0 {
                self.end_solo(now_ms);
            }
        }
    }

    pub fn solo_text(&self, now_ms: u64) -> Option<String> {
        let s = self.solo.as_ref()?;
        let start = s.start_tick?;
        if let Some(end_ms) = s.end_ms
            && now_ms.saturating_sub(end_ms) > SOLO_HOLD_MS
        {
            return None;
        }
        let ticks = (s.end_tick.unwrap_or(self.tick) - start).max(1) as f64;
        let dps = f64::from((s.start_hp - s.hp).max(0.0)) * P5_HP_SCALE / (ticks / 20.0);
        Some(format!("Solo DPS {} {:.2}M/s", s.name, dps / 1e6))
    }

    pub fn solo_announced(&mut self, outbox: &mut PartyChatOutbox, now_ms: u64) {
        if let Some(s) = &self.solo {
            outbox.enqueue_party("solo_alert", format!("SOLO! ({})", s.name), now_ms);
        }
    }
}

fn is_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn self_or(name: &str, self_name: Option<&str>) -> String {
    if name == "You" {
        self_name.unwrap_or(name).to_owned()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_retargets_by_priority_and_cancels() {
        let mut st = P5TimerState::default();
        st.on_tick(1_000);
        st.on_boss_bar_progress(0.30, 1_000, true);
        st.on_boss_bar_progress(0.25, 1_050, true);
        assert!(st.countdown_text(1_050).expect("bar").contains("(est.)"));

        // Drop teleport beats bar estimate.
        st.on_player_pos([0.0, 75.0, 0.0], 1_100, true);
        st.on_tick(1_150);
        st.on_player_pos([0.0, 23.0, 0.0], 1_150, true);
        let text = st.countdown_text(1_150).expect("drop");
        assert!(text.contains("P5 in 5.00s"));
        assert!(!text.contains("(est.)"));

        // Cancel within 40 ticks.
        st.on_boss_bar_progress(0.20, 1_200, true);
        assert!(st.countdown_text(1_200).is_none());
    }

    #[test]
    fn danger_zone_phase_and_sound_edge() {
        let mut st = P5TimerState::default();
        st.on_player_pos([0.0, 70.0, 0.0], 1_000, true);
        st.on_player_pos([0.0, 6.0, 0.0], 1_050, true);
        assert!(st.in_lair());
        st.on_block_changed([0, 4, 0], "minecraft:yellow_terracotta");
        let (text, play) = st.update_danger(Some(([0, 4, 0], 2)), 1_050, true);
        assert!(play);
        assert!(text.expect("danger").starts_with("DANGER "));
        let (_, play2) = st.update_danger(Some(([0, 4, 0], 2)), 1_100, true);
        assert!(!play2);
    }

    #[test]
    fn solo_dps_tracks_chat_and_computes_rate() {
        let mut st = P5TimerState::default();
        st.on_chat(RUN_START, Some("Me"), true);
        st.on_chat(FINAL_STAGE, Some("Me"), true);
        st.on_chat("Bob was FINAL KILLED by Kuudra!", Some("Me"), true);
        // Enter lair so solo clock anchors on steady HP.
        st.on_player_pos([0.0, 70.0, 0.0], 900, true);
        st.on_player_pos([0.0, 6.0, 0.0], 950, true);
        st.track_solo(&["Me".into()], Some("Me"), Some((1, 25_000.0)), 1_000);
        st.track_solo(&["Me".into()], Some("Me"), Some((1, 25_000.0)), 1_000);
        for _ in 0..20 {
            st.on_tick(2_000);
        }
        st.track_solo(&["Me".into()], Some("Me"), Some((1, 24_000.0)), 2_000);
        let text = st.solo_text(2_000).expect("solo");
        assert!(text.contains("Solo DPS Me 9.60M/s"));
    }

    #[test]
    fn direction_quadrants_hp_distance_predicted_bbox_and_solo_announce() {
        assert_eq!(kuudra_direction([-102.0, 80.0, -140.0]), KuudraDirection::Front);
        assert_eq!(kuudra_direction([-102.0, 80.0, -70.0]), KuudraDirection::Back);
        assert_eq!(kuudra_direction([-140.0, 80.0, -106.0]), KuudraDirection::Left);
        assert_eq!(kuudra_direction([-60.0, 80.0, -106.0]), KuudraDirection::Right);

        let (pct, col) = kuudra_hp_summary(20_000.0, 100_000.0);
        assert!((pct - 20.0).abs() < 0.01);
        assert_eq!(col, 0xFFFF_5555);
        assert!((kuudra_distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);

        let pred = predicted_kuudra_bbox([[0.0, 0.0, 0.0], [2.0, 2.0, 2.0]], [0.5, 0.0, -0.5], 4.0);
        assert_eq!(pred, [[2.0, 0.0, -2.0], [4.0, 2.0, 0.0]]);

        let mut st = P5TimerState::default();
        let mut outbox = PartyChatOutbox::default();
        st.on_chat(RUN_START, Some("Me"), true);
        st.on_chat(FINAL_STAGE, Some("Me"), true);
        st.on_chat("Bob was FINAL KILLED by Kuudra!", Some("Me"), true);
        st.on_player_pos([0.0, 70.0, 0.0], 900, true);
        st.on_player_pos([0.0, 6.0, 0.0], 950, true);
        st.track_solo(&["Me".into()], Some("Me"), Some((1, 25_000.0)), 1_000);
        st.track_solo(&["Me".into()], Some("Me"), Some((1, 25_000.0)), 1_050);
        st.solo_announced(&mut outbox, 1_100);
        assert_eq!(outbox.poll(1_100), Some("/pc SOLO! (Me)".into()));
    }
}
