use crate::core::text::clean_hypixel_text;
use std::collections::{HashSet, VecDeque};

pub const OUTBOX_GAP_MS: u64 = 1_000;
const OUTBOX_MAX_QUEUED: usize = 16;

const RUN_START_MSG: &str = "[NPC] Elle: Okay adventurers, I will go and fish up Kuudra!";
const SUPPLY_START_MSG: &str = "Head over to the main platform";
const BUILD_START_MSG: &str = "Great work collecting my supplies";
const BALLISTA_READY_MSG: &str = "The Ballista is finally ready";
const FINAL_STAGE_MSG: &str = "[NPC] Elle: What's happening? Why isn't he dying?";
const KUUDRA_DOWN_MSG: &str = "KUUDRA DOWN!";
const KUUDRA_DEFEATED_MSG: &str = "DEFEAT";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KuudraTier {
    Basic,
    Hot,
    Burning,
    Fiery,
    Infernal,
}

#[allow(dead_code)]
impl KuudraTier {
    pub const ALL: &'static [Self] = &[
        Self::Basic,
        Self::Hot,
        Self::Burning,
        Self::Fiery,
        Self::Infernal,
    ];

    pub fn from_sidebar_line(line: &str) -> Option<Self> {
        let clean = clean_hypixel_text(line);
        let upper = clean.to_ascii_uppercase();
        if !upper.contains("KUUDRA") {
            return None;
        }
        if upper.contains("T5") || upper.contains("INFERNAL") {
            Some(Self::Infernal)
        } else if upper.contains("T4") || upper.contains("FIERY") {
            Some(Self::Fiery)
        } else if upper.contains("T3") || upper.contains("BURNING") {
            Some(Self::Burning)
        } else if upper.contains("T2") || upper.contains("HOT") {
            Some(Self::Hot)
        } else if upper.contains("T1") || upper.contains("BASIC") {
            Some(Self::Basic)
        } else {
            None
        }
    }

    pub const fn tier_index(self) -> usize {
        match self {
            Self::Basic => 0,
            Self::Hot => 1,
            Self::Burning => 2,
            Self::Fiery => 3,
            Self::Infernal => 4,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Basic => "T1",
            Self::Hot => "T2",
            Self::Burning => "T3",
            Self::Fiery => "T4",
            Self::Infernal => "T5",
        }
    }

    pub const fn join_command(self) -> &'static str {
        match self {
            Self::Basic => "/joininstance kuudra_normal",
            Self::Hot => "/joininstance kuudra_hot",
            Self::Burning => "/joininstance kuudra_burning",
            Self::Fiery => "/joininstance kuudra_fiery",
            Self::Infernal => "/joininstance kuudra_infernal",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "T1" | "BASIC" | "NORMAL" | "1" => Some(Self::Basic),
            "T2" | "HOT" | "2" => Some(Self::Hot),
            "T3" | "BURNING" | "3" => Some(Self::Burning),
            "T4" | "FIERY" | "4" => Some(Self::Fiery),
            "T5" | "INFERNAL" | "5" => Some(Self::Infernal),
            _ => None,
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum KuudraPhase {
    #[default]
    Idle,
    Supplies,
    Build,
    Stun,
    Dps,
    BossP4,
    BossP5,
    Finished,
}

#[allow(dead_code)]
impl KuudraPhase {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Supplies => "Supplies",
            Self::Build => "Build",
            Self::Stun => "Stun",
            Self::Dps => "DPS",
            Self::BossP4 => "Boss (P4)",
            Self::BossP5 => "Lair (P5)",
            Self::Finished => "Finished",
        }
    }

    const fn split_slot(self) -> Option<usize> {
        match self {
            Self::Supplies => Some(0),
            Self::Build => Some(1),
            Self::Stun => Some(2),
            Self::Dps => Some(3),
            Self::BossP4 => Some(4),
            Self::BossP5 => Some(5),
            Self::Idle | Self::Finished => None,
        }
    }
}

#[derive(Debug, Default)]
pub struct PartyChatOutbox {
    queue: VecDeque<String>,
    seen_keys: HashSet<String>,
    last_sent_ms: u64,
}

impl PartyChatOutbox {
    pub fn enqueue(&mut self, key: impl Into<String>, msg: String, _now_ms: u64) -> bool {
        let trimmed = msg.trim();
        if trimmed.is_empty() || self.queue.len() >= OUTBOX_MAX_QUEUED {
            return false;
        }
        let key = key.into();
        if !self.seen_keys.insert(key) {
            return false;
        }
        self.queue.push_back(trimmed.to_owned());
        true
    }

    pub fn enqueue_party(&mut self, key: impl Into<String>, body: String, now_ms: u64) -> bool {
        let trimmed = body.trim();
        if trimmed.is_empty() {
            return false;
        }
        let formatted = if trimmed.starts_with('/') {
            trimmed.to_owned()
        } else {
            format!("/pc {trimmed}")
        };
        self.enqueue(key, formatted, now_ms)
    }

    pub fn poll(&mut self, now_ms: u64) -> Option<String> {
        if self.queue.is_empty() {
            return None;
        }
        if self.last_sent_ms != 0 && now_ms.saturating_sub(self.last_sent_ms) < OUTBOX_GAP_MS {
            return None;
        }
        let msg = self.queue.pop_front()?;
        self.last_sent_ms = now_ms.max(1);
        Some(msg)
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.seen_keys.clear();
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

#[derive(Debug, Default)]
pub struct KuudraRunState {
    pub phase: KuudraPhase,
    pub tier: Option<KuudraTier>,
    pub run_id: u64,
    pub run_start_ms: Option<u64>,
    pub phase_start_ms: u64,
    pub phase_times_ms: [Option<u64>; 6],
    pub outbox: PartyChatOutbox,
}

#[allow(dead_code)]
impl KuudraRunState {
    pub fn is_active(&self) -> bool {
        !matches!(self.phase, KuudraPhase::Idle | KuudraPhase::Finished)
    }

    pub fn on_level_unload(&mut self) {
        self.phase = KuudraPhase::Idle;
        self.tier = None;
        self.run_start_ms = None;
        self.phase_start_ms = 0;
        self.phase_times_ms = [None; 6];
        self.outbox.clear();
    }

    pub fn update_tier_from_sidebar(&mut self, lines: &[String]) {
        for line in lines {
            if let Some(t) = KuudraTier::from_sidebar_line(line) {
                self.tier = Some(t);
                return;
            }
        }
    }

    fn transition(&mut self, next: KuudraPhase, now_ms: u64) -> Option<(KuudraPhase, KuudraPhase)> {
        let prev = self.phase;
        if prev == next {
            return None;
        }
        if let Some(slot) = prev.split_slot()
            && self.phase_start_ms > 0
            && self.phase_times_ms[slot].is_none()
        {
            self.phase_times_ms[slot] = Some(now_ms.saturating_sub(self.phase_start_ms));
        }
        self.phase = next;
        self.phase_start_ms = now_ms;
        Some((prev, next))
    }

    pub fn on_chat(&mut self, plain: &str, now_ms: u64) -> Option<(KuudraPhase, KuudraPhase)> {
        let clean = clean_hypixel_text(plain);
        if clean.is_empty() {
            return None;
        }
        let trimmed = clean.trim();
        if trimmed.contains(": ") && !trimmed.starts_with("[NPC] ") {
            return None;
        }
        if clean.contains(RUN_START_MSG) || clean.contains(SUPPLY_START_MSG) {
            if self.phase == KuudraPhase::Idle || self.phase == KuudraPhase::Finished {
                self.run_id = self.run_id.wrapping_add(1).max(1);
                self.run_start_ms = Some(now_ms);
                self.phase_times_ms = [None; 6];
                self.outbox.clear();
            }
            return self.transition(KuudraPhase::Supplies, now_ms);
        }
        if clean.contains(BUILD_START_MSG) {
            return self.transition(KuudraPhase::Build, now_ms);
        }
        if clean.contains(BALLISTA_READY_MSG) {
            return self.transition(KuudraPhase::Stun, now_ms);
        }
        if clean.contains("destroyed one of Kuudra's pods!") {
            return self.transition(KuudraPhase::Dps, now_ms);
        }
        if clean.contains("has been stunned!") || clean.contains("stunned Kuudra") {
            if self.phase == KuudraPhase::Stun {
                return self.transition(KuudraPhase::Dps, now_ms);
            }
            return None;
        }
        if clean.contains("Kuudra is now vulnerable!") || clean.contains("Kuudra has emerged") {
            return self.transition(KuudraPhase::BossP4, now_ms);
        }
        if clean.contains(FINAL_STAGE_MSG) {
            return self.transition(KuudraPhase::BossP5, now_ms);
        }
        if clean.contains(KUUDRA_DOWN_MSG) || clean == KUUDRA_DEFEATED_MSG {
            return self.transition(KuudraPhase::Finished, now_ms);
        }
        None
    }

    pub fn on_kuudra_y(&mut self, y: f64, now_ms: u64) -> Option<(KuudraPhase, KuudraPhase)> {
        if matches!(self.phase, KuudraPhase::Dps | KuudraPhase::Stun) && y >= 100.0 {
            return self.transition(KuudraPhase::BossP4, now_ms);
        }
        None
    }

    pub fn enter_lair(&mut self, now_ms: u64) -> Option<(KuudraPhase, KuudraPhase)> {
        if self.phase == KuudraPhase::BossP4 || self.phase == KuudraPhase::Dps {
            return self.transition(KuudraPhase::BossP5, now_ms);
        }
        None
    }

    pub fn total_elapsed_ms(&self, now_ms: u64) -> Option<u64> {
        let start = self.run_start_ms?;
        Some(now_ms.saturating_sub(start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_run_transitions_and_level_unload_resets() {
        let mut run = KuudraRunState::default();
        assert_eq!(run.phase, KuudraPhase::Idle);
        assert!(!run.is_active());

        assert_eq!(
            run.on_chat(RUN_START_MSG, 1_000),
            Some((KuudraPhase::Idle, KuudraPhase::Supplies))
        );
        assert!(run.is_active());
        assert_eq!(run.run_id, 1);

        assert_eq!(run.on_chat(SUPPLY_START_MSG, 2_000), None);
        assert_eq!(run.run_id, 1);

        assert_eq!(
            run.on_chat("[NPC] Elle: Great work collecting my supplies!", 21_000),
            Some((KuudraPhase::Supplies, KuudraPhase::Build))
        );
        assert_eq!(run.phase_times_ms[0], Some(20_000));

        assert_eq!(
            run.on_chat("[NPC] Elle: The Ballista is finally ready!", 41_000),
            Some((KuudraPhase::Build, KuudraPhase::Stun))
        );
        assert_eq!(run.phase_times_ms[1], Some(20_000));

        assert_eq!(
            run.on_chat("Player destroyed one of Kuudra's pods!", 51_000),
            Some((KuudraPhase::Stun, KuudraPhase::Dps))
        );
        assert_eq!(run.phase_times_ms[2], Some(10_000));

        assert_eq!(
            run.on_kuudra_y(104.0, 61_000),
            Some((KuudraPhase::Dps, KuudraPhase::BossP4))
        );
        assert_eq!(run.phase_times_ms[3], Some(10_000));

        assert_eq!(
            run.on_chat(FINAL_STAGE_MSG, 76_000),
            Some((KuudraPhase::BossP4, KuudraPhase::BossP5))
        );
        assert_eq!(run.phase_times_ms[4], Some(15_000));

        assert_eq!(
            run.on_chat("KUUDRA DOWN!", 86_000),
            Some((KuudraPhase::BossP5, KuudraPhase::Finished))
        );
        assert_eq!(
            run.on_chat(
                "Party > Bob: [NPC] Elle: Okay adventurers, I will go and fish up Kuudra!",
                87_000
            ),
            None
        );
        assert_eq!(
            run.on_chat("Guild > Alice: The Ballista is finally ready!", 88_000),
            None
        );
        assert_eq!(run.phase_times_ms[5], Some(10_000));
        assert!(!run.is_active());
        assert_eq!(run.total_elapsed_ms(86_000), Some(85_000));

        run.on_level_unload();
        assert_eq!(run.phase, KuudraPhase::Idle);
        assert_eq!(run.run_start_ms, None);
        assert_eq!(run.phase_times_ms, [None; 6]);
    }

    #[test]
    fn outbox_enforces_one_second_gap_and_dedups_keys() {
        let mut out = PartyChatOutbox::default();
        assert!(out.enqueue("nopre", "/pc No Triangle!".into(), 100));
        assert!(!out.enqueue("nopre", "/pc Duplicate!".into(), 100));
        assert!(out.enqueue("fresh", "/pc FRESH (42%)".into(), 100));
        assert!(out.enqueue("solo", "/pc SOLO!".into(), 100));

        assert_eq!(out.poll(100), Some("/pc No Triangle!".into()));
        assert_eq!(out.poll(1_099), None);
        assert_eq!(out.poll(1_100), Some("/pc FRESH (42%)".into()));
        assert_eq!(out.poll(2_099), None);
        assert_eq!(out.poll(2_100), Some("/pc SOLO!".into()));
        assert_eq!(out.poll(5_000), None);
    }

    #[test]
    fn parses_kuudra_tier_from_sidebar() {
        assert_eq!(
            KuudraTier::from_sidebar_line("§cKuudra's Hollow (T5)"),
            Some(KuudraTier::Infernal)
        );
        assert_eq!(
            KuudraTier::from_sidebar_line("Kuudra Infernal"),
            Some(KuudraTier::Infernal)
        );
        assert_eq!(
            KuudraTier::from_sidebar_line("Kuudra's Hollow (T3)"),
            Some(KuudraTier::Burning)
        );
        assert_eq!(KuudraTier::from_sidebar_line("The Hub"), None);
    }
}
