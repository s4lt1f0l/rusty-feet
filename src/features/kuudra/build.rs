use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::state::PartyChatOutbox;
use std::collections::HashMap;

const FRESH_DURATION_MS: u64 = 10_000;
const FRESH_DEDUP_MS: u64 = 2_000;

#[derive(Debug, Clone, PartialEq)]
pub struct LiveBuildPile {
    pub pos: [f64; 3],
    pub label: String,
    pub pct: f32,
}

pub fn build_pile_color(pct: f32) -> u32 {
    if pct < 25.0 {
        0xFFFF_5555
    } else if pct < 50.0 {
        0xFFFF_AA00
    } else if pct < 75.0 {
        0xFFFF_EE55
    } else {
        0xFF55_FF55
    }
}

pub fn is_elle_spam_dialogue(plain: &str) -> bool {
    let clean = clean_hypixel_text(plain);
    if !clean.starts_with("[NPC] Elle:") {
        return false;
    }
    if clean.contains("Okay adventurers")
        || clean.contains("Head over to the main platform")
        || clean.contains("Great work collecting my supplies")
        || clean.contains("The Ballista is finally ready")
        || clean.contains("What's happening? Why isn't he dying?")
    {
        return false;
    }
    true
}

pub fn is_ballista_build_sound(sound_id: &str) -> bool {
    sound_id.ends_with("entity.zombie.attack_iron_door")
        || sound_id.ends_with("block.anvil.use")
        || sound_id.ends_with("block.anvil.place")
}

pub fn parse_build_pct(text: &str) -> Option<f32> {
    let clean = clean_hypixel_text(text);
    let pct_idx = clean.find('%')?;
    let before = clean[..pct_idx].trim_end();
    let num_start = before
        .rfind(|c: char| !c.is_ascii_digit() && c != '.')
        .map(|i| i + 1)
        .unwrap_or(0);
    let val = before[num_start..].parse::<f32>().ok()?;
    (val.is_finite() && (0.0..=100.0).contains(&val)).then_some(val)
}

#[derive(Debug, Default)]
pub struct BuildState {
    pub overall_pct: f32,
    pub active_piles: Vec<LiveBuildPile>,
    pub last_sample_pct: f32,
    pub last_sample_ms: u64,
    pub estimated_rate_per_sec: f32,
    pub fresh_until_ms: HashMap<String, u64>,
    pub self_fresh_until_ms: u64,
    pub last_self_fresh_ms: u64,
    pub fresh_count: u32,
    pub lucky_build_procs: u32,
}

impl BuildState {
    pub fn reset(&mut self) {
        self.overall_pct = 0.0;
        self.active_piles.clear();
        self.last_sample_pct = 0.0;
        self.last_sample_ms = 0;
        self.estimated_rate_per_sec = 0.0;
        self.fresh_until_ms.clear();
        self.self_fresh_until_ms = 0;
        self.last_self_fresh_ms = 0;
        self.fresh_count = 0;
        self.lucky_build_procs = 0;
    }

    pub fn mark_complete(&mut self) {
        self.overall_pct = 100.0;
        self.active_piles.clear();
        self.estimated_rate_per_sec = 0.0;
        self.last_sample_pct = 100.0;
        self.last_sample_ms = 0;
    }

    pub fn update_live_piles(&mut self, piles: Vec<LiveBuildPile>, now_ms: u64) {
        let overall = if piles.is_empty() {
            self.overall_pct
        } else {
            piles.iter().map(|p| p.pct).sum::<f32>() / piles.len() as f32
        };
        let clamped = if overall.is_finite() {
            overall.clamp(0.0, 100.0)
        } else {
            self.overall_pct
        };
        if self.last_sample_ms > 0 && now_ms > self.last_sample_ms {
            let dt = (now_ms - self.last_sample_ms) as f32 / 1000.0;
            let dp = clamped - self.last_sample_pct;
            if dp > 0.0 && dt >= 0.25 {
                let inst_rate = dp / dt;
                self.estimated_rate_per_sec = if self.estimated_rate_per_sec <= 0.0 {
                    inst_rate
                } else {
                    self.estimated_rate_per_sec * 0.6 + inst_rate * 0.4
                };
                self.last_sample_pct = clamped;
                self.last_sample_ms = now_ms;
            }
        } else {
            self.last_sample_pct = clamped;
            self.last_sample_ms = now_ms;
        }
        self.overall_pct = clamped;
        self.active_piles = piles;
    }

    pub fn eta_seconds(&self) -> Option<f32> {
        if self.overall_pct >= 100.0 || self.estimated_rate_per_sec <= 0.05 {
            return None;
        }
        let rem = (100.0 - self.overall_pct) / self.estimated_rate_per_sec;
        (rem.is_finite() && rem >= 0.0).then_some(rem)
    }

    pub fn on_chat(
        &mut self,
        plain: &str,
        self_name: Option<&str>,
        now_ms: u64,
        send_fresh_msg: bool,
        hide_elle_dialogue: bool,
        outbox: &mut PartyChatOutbox,
    ) -> bool {
        let clean = clean_hypixel_text(plain);
        if clean.is_empty() {
            return false;
        }
        if clean.contains("Your Fresh Tools Perk bonus doubles your building speed")
            || (clean.contains("Your Fresh Tools Perk") && clean.contains("building speed"))
        {
            if self.last_self_fresh_ms == 0
                || now_ms.saturating_sub(self.last_self_fresh_ms) >= FRESH_DEDUP_MS
            {
                self.last_self_fresh_ms = now_ms;
                self.self_fresh_until_ms = now_ms + FRESH_DURATION_MS;
                self.fresh_count = self.fresh_count.saturating_add(1);
                if let Some(me) = self_name {
                    self.fresh_until_ms
                        .insert(me.to_ascii_lowercase(), now_ms + FRESH_DURATION_MS);
                }
                if send_fresh_msg {
                    outbox.enqueue_party(
                        format!("fresh:{}", now_ms / FRESH_DEDUP_MS),
                        format!("FRESH ({:.0}%)", self.overall_pct),
                        now_ms,
                    );
                }
            }
            return false;
        }
        if clean.contains("Lucky Build") {
            self.lucky_build_procs = self.lucky_build_procs.saturating_add(1);
            return false;
        }
        if let Some((prefix, msg)) = clean.split_once(": ")
            && prefix.contains("Party >")
            && msg.to_ascii_uppercase().contains("FRESH")
            && let Some(player) = prefix.split_whitespace().last()
        {
            let key = player.to_ascii_lowercase();
            let already = self
                .fresh_until_ms
                .get(&key)
                .is_some_and(|&exp| exp > now_ms + (FRESH_DURATION_MS - FRESH_DEDUP_MS));
            if !already {
                self.fresh_until_ms
                    .insert(key, now_ms + FRESH_DURATION_MS);
                self.fresh_count = self.fresh_count.saturating_add(1);
            }
            return false;
        }
        hide_elle_dialogue && is_elle_spam_dialogue(&clean)
    }

    pub fn is_player_fresh(&self, name: &str, now_ms: u64) -> Option<f32> {
        let exp = *self.fresh_until_ms.get(&name.to_ascii_lowercase())?;
        (now_ms < exp).then(|| (exp - now_ms) as f32 / 1000.0)
    }

    pub fn self_fresh_remaining(&self, now_ms: u64) -> Option<f32> {
        (now_ms < self.self_fresh_until_ms).then(|| (self.self_fresh_until_ms - now_ms) as f32 / 1000.0)
    }

    pub fn hud_lines(&self) -> Vec<String> {
        let mut lines = vec![format!(
            "Build: {:.0}% | Fresh: {}",
            self.overall_pct, self.fresh_count
        )];
        if let Some(eta) = self.eta_seconds() {
            lines.push(format!("ETA: {eta:.1}s"));
        }
        if self.lucky_build_procs > 0 {
            lines.push(format!("Lucky Build: {}", self.lucky_build_procs));
        }
        lines
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pile_color_thresholds_progress_red_to_green() {
        assert_eq!(build_pile_color(0.0), 0xFFFF_5555);
        assert_eq!(build_pile_color(30.0), 0xFFFF_AA00);
        assert_eq!(build_pile_color(60.0), 0xFFFF_EE55);
        assert_eq!(build_pile_color(95.0), 0xFF55_FF55);
    }

    #[test]
    fn eta_computed_from_live_piles_and_clamps_when_stalled() {
        let mut st = BuildState::default();
        st.update_live_piles(
            vec![LiveBuildPile {
                pos: [-98.5, 78.4, -113.5],
                label: "PROGRESS: 20%".into(),
                pct: 20.0,
            }],
            1_000,
        );
        assert_eq!(st.eta_seconds(), None);
        st.update_live_piles(
            vec![LiveBuildPile {
                pos: [-98.5, 78.4, -113.5],
                label: "PROGRESS: 60%".into(),
                pct: 60.0,
            }],
            11_000,
        );
        let eta = st.eta_seconds().expect("eta available");
        assert!((eta - 10.0).abs() < 0.5);

        st.estimated_rate_per_sec = 0.0;
        assert_eq!(st.eta_seconds(), None);
    }

    #[test]
    fn fresh_message_matches_real_hypixel_text_and_dedups() {
        let mut st = BuildState::default();
        let mut out = PartyChatOutbox::default();
        st.overall_pct = 42.0;

        let hypixel_fresh = "Your Fresh Tools Perk bonus doubles your building speed for the next 10 seconds!";
        st.on_chat(hypixel_fresh, Some("Alice"), 10_000, true, false, &mut out);
        st.on_chat(hypixel_fresh, Some("Alice"), 11_000, true, false, &mut out);
        assert_eq!(st.fresh_count, 1);
        assert_eq!(out.poll(10_000), Some("/pc FRESH (42%)".into()));
        assert!(st.self_fresh_remaining(15_000).is_some_and(|r| (r - 5.0).abs() < 0.05));
        assert!(st.is_player_fresh("alice", 15_000).is_some());
        assert!(st.self_fresh_remaining(20_001).is_none());
    }

    #[test]
    fn elle_dialogue_filter_and_ballista_sound_match() {
        assert!(is_elle_spam_dialogue("[NPC] Elle: Keep bringing those supplies!"));
        assert!(!is_elle_spam_dialogue("[NPC] Elle: Okay adventurers, I will go and fish up Kuudra!"));
        assert!(!is_elle_spam_dialogue("[NPC] Elle: The Ballista is finally ready!"));
        assert!(is_ballista_build_sound("minecraft:block.anvil.use"));
        assert!(!is_ballista_build_sound("minecraft:entity.arrow.hit"));
        assert_eq!(parse_build_pct("PROGRESS: 42%"), Some(42.0));
        assert_eq!(parse_build_pct("§a§l100%"), Some(100.0));
        assert_eq!(parse_build_pct("No percent"), None);
    }

    #[test]
    fn mark_complete_resolves_stuck_97_pct_state() {
        let mut st = BuildState::default();
        st.update_live_piles(
            vec![LiveBuildPile {
                pos: [-98.5, 78.4, -113.5],
                label: "PROGRESS: 97%".into(),
                pct: 97.0,
            }],
            1_000,
        );
        st.estimated_rate_per_sec = 5.0;
        st.update_live_piles(Vec::new(), 2_000);
        assert_eq!(st.overall_pct, 97.0);
        st.mark_complete();
        assert_eq!(st.overall_pct, 100.0);
        assert!(st.active_piles.is_empty());
        assert_eq!(st.eta_seconds(), None);
    }
}
