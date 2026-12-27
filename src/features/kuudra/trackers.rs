//! `KuudraTrackers` — Phase Splits & per-tier PBs, Kuudra Profit Tracker (session/hourly/lifetime),
//! 60-Chest Cap Counter with idempotent tab sync & milestone reminders, and Phase/Misc Notifications.

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::text::{clean_hypixel_text, format_duration_ms, short_format_coins};
use crate::features::kuudra::state::{KuudraPhase, KuudraRunState, KuudraTier, PartyChatOutbox};
use crate::features::skyblock::croesus_profit::ChestPreview;
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::HashSet;

pub const SPLITS_PB_PATH: &str = "feet/kuudra-splits-pb.json";
pub const PROFIT_PATH: &str = "feet/kuudra-profit.json";
pub const CHESTS_PATH: &str = "feet/kuudra-chests.json";
const NOTIF_HOLD_MS: u64 = 2_800;

#[derive(Debug, Clone, Default)]
pub struct TierPb {
    pub total_ms: Option<u64>,
    pub phases_ms: [Option<u64>; 6],
}

#[derive(Debug, Clone, Default)]
pub struct SplitPbStore {
    pub tiers: [TierPb; 5],
}

impl SplitPbStore {
    pub fn record_run(&mut self, tier: KuudraTier, total_ms: u64, phases: [Option<u64>; 6]) -> bool {
        let entry = &mut self.tiers[tier.tier_index()];
        let is_new_pb = entry.total_ms.is_none_or(|old| total_ms < old);
        if is_new_pb {
            entry.total_ms = Some(total_ms);
        }
        for i in 0..6 {
            if let Some(p) = phases[i]
                && entry.phases_ms[i].is_none_or(|old| p < old)
            {
                entry.phases_ms[i] = Some(p);
            }
        }
        is_new_pb
    }

    pub fn to_json(&self) -> JsonValue {
        let entries = KuudraTier::ALL
            .iter()
            .map(|&tier| {
                let pb = &self.tiers[tier.tier_index()];
                let phases = pb
                    .phases_ms
                    .iter()
                    .map(|p| match p {
                        Some(v) => JsonValue::Number(*v as f64),
                        None => JsonValue::Null,
                    })
                    .collect();
                let total = match pb.total_ms {
                    Some(v) => JsonValue::Number(v as f64),
                    None => JsonValue::Null,
                };
                (
                    tier.as_str().to_owned(),
                    JsonValue::Object(vec![
                        ("total_ms".into(), total),
                        ("phases_ms".into(), JsonValue::Array(phases)),
                    ]),
                )
            })
            .collect();
        JsonValue::Object(entries)
    }

    pub fn from_json(val: &JsonValue) -> Self {
        let mut store = Self::default();
        for &tier in KuudraTier::ALL {
            if let Some(obj) = val.get(tier.as_str()) {
                let pb = &mut store.tiers[tier.tier_index()];
                pb.total_ms = obj
                    .get("total_ms")
                    .and_then(JsonValue::as_f64)
                    .filter(|v| v.is_finite() && *v > 0.0)
                    .map(|v| v as u64);
                if let Some(arr) = obj.get("phases_ms").and_then(JsonValue::as_array) {
                    for (i, item) in arr.iter().take(6).enumerate() {
                        pb.phases_ms[i] = item
                            .as_f64()
                            .filter(|v| v.is_finite() && *v > 0.0)
                            .map(|v| v as u64);
                    }
                }
            }
        }
        store
    }

    pub fn summary_line(&self, tier: KuudraTier) -> String {
        let pb = &self.tiers[tier.tier_index()];
        match pb.total_ms {
            Some(ms) => format!("{} PB: {}", tier.as_str(), format_duration_ms(ms, 2)),
            None => format!("{} PB: --", tier.as_str()),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProfitStats {
    pub runs: u32,
    pub total_profit: f64,
    pub total_play_ms: u64,
}

impl ProfitStats {
    pub fn hourly_rate(&self) -> f64 {
        if self.total_play_ms == 0 {
            return 0.0;
        }
        let hours = self.total_play_ms as f64 / 3_600_000.0;
        if hours <= 1e-6 {
            0.0
        } else {
            self.total_profit / hours
        }
    }

    pub fn reset(&mut self) {
        self.runs = 0;
        self.total_profit = 0.0;
        self.total_play_ms = 0;
    }

    pub fn to_json(&self) -> JsonValue {
        JsonValue::Object(vec![
            ("runs".into(), JsonValue::Number(f64::from(self.runs))),
            ("total_profit".into(), JsonValue::Number(self.total_profit)),
            ("total_play_ms".into(), JsonValue::Number(self.total_play_ms as f64)),
        ])
    }

    pub fn from_json(val: &JsonValue) -> Self {
        Self {
            runs: val
                .get("runs")
                .and_then(JsonValue::as_f64)
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map(|v| v as u32)
                .unwrap_or(0),
            total_profit: val
                .get("total_profit")
                .and_then(JsonValue::as_f64)
                .filter(|v| v.is_finite())
                .unwrap_or(0.0),
            total_play_ms: val
                .get("total_play_ms")
                .and_then(JsonValue::as_f64)
                .filter(|v| v.is_finite() && *v >= 0.0)
                .map(|v| v as u64)
                .unwrap_or(0),
        }
    }
}

#[derive(Debug, Default)]
pub struct ChestCounterState {
    pub count: u32,
    pub last_recorded_run_id: u64,
    pub cap_reminded_run_id: u64,
}

impl ChestCounterState {
    pub const CAP: u32 = 60;

    pub fn sync_from_tab(&mut self, tab_lines: &[String]) -> bool {
        for raw in tab_lines {
            let clean = clean_hypixel_text(raw);
            let lower = clean.to_ascii_lowercase();
            if lower.contains("kuudra") && lower.contains("chest")
                && let Some(slash) = clean.find('/')
            {
                let before = clean[..slash].trim_end();
                let start = before
                    .rfind(|c: char| !c.is_ascii_digit())
                    .map(|i| i + 1)
                    .unwrap_or(0);
                if let Ok(n) = before[start..].parse::<u32>() {
                    let clamped = n.min(Self::CAP);
                    if self.count != clamped {
                        self.count = clamped;
                        return true;
                    }
                    return false;
                }
            }
        }
        false
    }

    pub fn record_completion_once(
        &mut self,
        run_id: u64,
        outbox: &mut PartyChatOutbox,
        remind: bool,
        now_ms: u64,
    ) -> bool {
        if run_id == 0 || run_id == self.last_recorded_run_id {
            return false;
        }
        self.last_recorded_run_id = run_id;
        self.count = (self.count + 1).min(Self::CAP);
        if remind
            && self.count >= Self::CAP
            && self.cap_reminded_run_id != run_id
        {
            self.cap_reminded_run_id = run_id;
            outbox.enqueue_party(
                format!("chestcap:{run_id}"),
                format!("Kuudra chests full ({}/{})!", self.count, Self::CAP),
                now_ms,
            );
        }
        true
    }

    pub fn to_json(&self) -> JsonValue {
        JsonValue::Object(vec![("count".into(), JsonValue::Number(f64::from(self.count)))])
    }

    pub fn from_json(val: &JsonValue) -> Self {
        let count = val
            .get("count")
            .and_then(JsonValue::as_f64)
            .filter(|v| v.is_finite() && *v >= 0.0)
            .map(|v| (v as u32).min(Self::CAP))
            .unwrap_or(0);
        Self {
            count,
            last_recorded_run_id: 0,
            cap_reminded_run_id: 0,
        }
    }
}

#[derive(Debug, Default)]
pub struct KuudraTrackersState {
    pub pbs: SplitPbStore,
    pub session_profit: ProfitStats,
    pub lifetime_profit: ProfitStats,
    pub chests: ChestCounterState,
    pub recorded_profit_runs: HashSet<u64>,
    pub notif: Option<(String, u32, u64)>,
    pub loaded: bool,
    pub dirty_pb: bool,
    pub dirty_profit: bool,
    pub dirty_chests: bool,
}

impl KuudraTrackersState {
    pub fn load(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Some(v) = read_json(files, SPLITS_PB_PATH) {
            self.pbs = SplitPbStore::from_json(&v);
        }
        if let Some(v) = read_json(files, PROFIT_PATH) {
            self.lifetime_profit = ProfitStats::from_json(&v);
        }
        if let Some(v) = read_json(files, CHESTS_PATH) {
            self.chests = ChestCounterState::from_json(&v);
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded {
            return;
        }
        if self.dirty_pb {
            write_json(files, SPLITS_PB_PATH, &self.pbs.to_json());
            self.dirty_pb = false;
        }
        if self.dirty_profit {
            write_json(files, PROFIT_PATH, &self.lifetime_profit.to_json());
            self.dirty_profit = false;
        }
        if self.dirty_chests {
            write_json(files, CHESTS_PATH, &self.chests.to_json());
            self.dirty_chests = false;
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn on_phase_transition(
        &mut self,
        _from: KuudraPhase,
        to: KuudraPhase,
        tier: Option<KuudraTier>,
        now_ms: u64,
        run: &KuudraRunState,
        notify: bool,
        remind_chests: bool,
        outbox: &mut PartyChatOutbox,
    ) {
        if notify {
            let msg = match to {
                KuudraPhase::Supplies => "Supplies started!",
                KuudraPhase::Build => "Build phase started!",
                KuudraPhase::Stun => "Ballista ready — STUN!",
                KuudraPhase::Dps => "Kuudra stunned — DPS!",
                KuudraPhase::BossP4 => "Kuudra emerged (P4)!",
                KuudraPhase::BossP5 => "Final Lair (P5)!",
                KuudraPhase::Finished => "Kuudra defeated!",
                KuudraPhase::Idle => "",
            };
            if !msg.is_empty() {
                self.notif = Some((msg.to_owned(), 0xFFFF_EE55, now_ms + NOTIF_HOLD_MS));
            }
        }
        if to == KuudraPhase::Finished {
            if let Some(t) = tier
                && let Some(total) = run.total_elapsed_ms(now_ms)
                && self.pbs.record_run(t, total, run.phase_times_ms)
            {
                self.dirty_pb = true;
            }
            if let Some(total) = run.total_elapsed_ms(now_ms) {
                self.session_profit.total_play_ms =
                    self.session_profit.total_play_ms.saturating_add(total);
                self.lifetime_profit.total_play_ms =
                    self.lifetime_profit.total_play_ms.saturating_add(total);
                self.dirty_profit = true;
            }
            if self
                .chests
                .record_completion_once(run.run_id, outbox, remind_chests, now_ms)
            {
                self.dirty_chests = true;
            }
        }
    }

    pub fn record_chest_profit(&mut self, preview: &ChestPreview, run_id: u64) -> bool {
        if run_id == 0 || !self.recorded_profit_runs.insert(run_id) {
            return false;
        }
        self.session_profit.runs = self.session_profit.runs.saturating_add(1);
        self.session_profit.total_profit += preview.profit;
        self.lifetime_profit.runs = self.lifetime_profit.runs.saturating_add(1);
        self.lifetime_profit.total_profit += preview.profit;
        self.dirty_profit = true;
        true
    }

    pub fn reset_profit(&mut self, lifetime: bool) {
        self.session_profit.reset();
        self.recorded_profit_runs.clear();
        if lifetime {
            self.lifetime_profit.reset();
            self.dirty_profit = true;
        }
    }

    pub fn on_level_unload(&mut self) {
        self.notif = None;
    }

    pub fn active_notif(&self, now_ms: u64) -> Option<(&str, u32)> {
        let (msg, col, exp) = self.notif.as_ref()?;
        (now_ms < *exp).then_some((msg.as_str(), *col))
    }

    pub fn splits_hud_lines(&self, run: &KuudraRunState, now_ms: u64) -> Vec<String> {
        let names = ["Sup", "Bld", "Stun", "DPS", "P4", "P5"];
        let mut lines = Vec::new();
        let total = run
            .total_elapsed_ms(now_ms)
            .map(|ms| format_duration_ms(ms, 1))
            .unwrap_or_else(|| "0:00".to_owned());
        let tier_s = run.tier.map(|t| t.as_str()).unwrap_or("K?");
        lines.push(format!("{tier_s} · {total}"));
        for (i, &label) in names.iter().enumerate() {
            if let Some(ms) = run.phase_times_ms[i] {
                lines.push(format!("{label}: {:.1}s", ms as f64 / 1000.0));
            }
        }
        lines
    }

    pub fn profit_hud_lines(&self) -> Vec<String> {
        vec![
            format!(
                "Profit: {} ({} runs)",
                short_format_coins(self.session_profit.total_profit),
                self.session_profit.runs
            ),
            format!("Rate: {}/hr", short_format_coins(self.session_profit.hourly_rate())),
        ]
    }

    pub fn chest_hud_lines(&self) -> Vec<String> {
        vec![format!(
            "Chests: {}/{}",
            self.chests.count,
            ChestCounterState::CAP
        )]
    }
}

fn read_json(files: &dyn ConfigFiles, rel: &str) -> Option<JsonValue> {
    let path = ConfigPath::new(rel).ok()?;
    let bytes = files.read(&path).ok()?;
    let text = std::str::from_utf8(&bytes).ok()?;
    parse_json(text).ok()
}

fn write_json(files: &dyn ConfigFiles, rel: &str, val: &JsonValue) {
    if let Ok(path) = ConfigPath::new(rel) {
        let _ = files.write(&path, to_json_string(val).as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_five_phase_run_replay_updates_splits_and_pbs() {
        let mut run = KuudraRunState::default();
        let mut tr = KuudraTrackersState::default();
        let mut out = PartyChatOutbox::default();
        run.tier = Some(KuudraTier::Infernal);

        for line in [
            "[NPC] Elle: Okay adventurers, I will go and fish up Kuudra!",
            "[NPC] Elle: Great work collecting my supplies!",
            "[NPC] Elle: The Ballista is finally ready!",
            "Alice destroyed one of Kuudra's pods!",
            "Kuudra is now vulnerable!",
            "[NPC] Elle: What's happening? Why isn't he dying?",
            "KUUDRA DOWN!",
        ] {
            let now = match run.phase {
                KuudraPhase::Idle => 1_000,
                KuudraPhase::Supplies => 21_000,
                KuudraPhase::Build => 41_000,
                KuudraPhase::Stun => 51_000,
                KuudraPhase::Dps => 61_000,
                KuudraPhase::BossP4 => 76_000,
                _ => 86_000,
            };
            if let Some((from, to)) = run.on_chat(line, now) {
                tr.on_phase_transition(from, to, run.tier, now, &run, true, false, &mut out);
            }
        }
        assert_eq!(tr.pbs.tiers[KuudraTier::Infernal.tier_index()].total_ms, Some(85_000));
        let round = SplitPbStore::from_json(&tr.pbs.to_json());
        assert_eq!(round.tiers[KuudraTier::Infernal.tier_index()].total_ms, Some(85_000));
        // Slower run does not overwrite PB.
        assert!(!tr.pbs.record_run(KuudraTier::Infernal, 120_000, [None; 6]));
        assert_eq!(tr.pbs.tiers[KuudraTier::Infernal.tier_index()].total_ms, Some(85_000));
    }

    #[test]
    fn profit_tracker_counts_once_computes_hourly_rate_and_persists() {
        let mut tr = KuudraTrackersState::default();
        tr.session_profit.total_play_ms = 1_800_000; // 0.5 hr
        let preview = ChestPreview {
            name: "Paid".into(),
            slot_idx: Some(12),
            items: Vec::new(),
            unknown: Vec::new(),
            coin_cost: 0,
            key_id: None,
            opened: false,
            kuudra: true,
            value: 10_000_000.0,
            cost: 2_000_000.0,
            profit: 8_000_000.0,
        };
        assert!(tr.record_chest_profit(&preview, 1));
        assert!(!tr.record_chest_profit(&preview, 1));
        assert_eq!(tr.session_profit.runs, 1);
        assert!((tr.session_profit.hourly_rate() - 16_000_000.0).abs() < 1.0);

        let round = ProfitStats::from_json(&tr.lifetime_profit.to_json());
        assert_eq!(round.runs, 1);
        assert!((round.total_profit - 8_000_000.0).abs() < 1.0);

        tr.reset_profit(false);
        assert_eq!(tr.session_profit.runs, 0);
        assert_eq!(tr.lifetime_profit.runs, 1);
    }

    #[test]
    fn chest_counter_syncs_tab_and_emits_cap_reminder_once() {
        let mut c = ChestCounterState::default();
        let mut out = PartyChatOutbox::default();
        assert!(c.sync_from_tab(&["§eKuudra Chests: §f59/60".into()]));
        assert_eq!(c.count, 59);
        assert!(c.record_completion_once(7, &mut out, true, 1_000));
        assert_eq!(c.count, 60);
        assert!(!c.record_completion_once(7, &mut out, true, 1_200));
        assert_eq!(out.poll(1_000), Some("/pc Kuudra chests full (60/60)!".into()));
    }

    #[test]
    fn level_unload_preserves_persisted_stats() {
        let mut tr = KuudraTrackersState::default();
        tr.pbs.record_run(KuudraTier::Basic, 60_000, [None; 6]);
        tr.chests.count = 12;
        tr.lifetime_profit.runs = 3;
        tr.notif = Some(("Test".into(), 0xFFFFFF, 9_999));

        tr.on_level_unload();
        assert!(tr.notif.is_none());
        assert_eq!(tr.pbs.tiers[0].total_ms, Some(60_000));
        assert_eq!(tr.chests.count, 12);
        assert_eq!(tr.lifetime_profit.runs, 3);
    }
}
