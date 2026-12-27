//! #5 Ragnarock — cast/cancel detection and gained Strength alerts.

use crate::core::text::clean_hypixel_text;

pub const RAG_ID: &str = "RAGNAROCK_AXE";
const RAG_PITCH: f32 = 1.492_063_5;
const CHANNEL_WINDOW_MS: u64 = 4_500;
const CAST_DEDUP_MS: u64 = 10_000;
const CANCEL_DEDUP_MS: u64 = 2_000;
const PARTY_GAP_MS: u64 = 1_000;
const CAST_COLOR: u32 = 0x55FF55;
const CANCEL_COLOR: u32 = 0xFF5555;
const CAST_CALLOUT_MS: u64 = 1_500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageStyle {
    Odin,
    Compact,
    Detailed,
}

impl MessageStyle {
    pub fn from_choice(choice: usize) -> Self {
        match choice {
            1 => Self::Compact,
            2 => Self::Detailed,
            _ => Self::Odin,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlertStyle {
    Title,
    Callout,
}

impl AlertStyle {
    pub fn from_choice(choice: usize) -> Self {
        if choice == 1 {
            Self::Callout
        } else {
            Self::Title
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct RagnarockConfig {
    pub strength_gained: bool,
    pub announce_party: bool,
    pub message_style: MessageStyle,
    pub cast_alert: bool,
    pub cancel_alert: bool,
    pub alert_sound: bool,
    pub alert_style: AlertStyle,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RagnarockAction {
    LocalChat(String),
    PartyChat(String),
    TitleAlert(String),
    PlayPling,
}

#[derive(Debug, Clone)]
struct ActiveCallout {
    title: String,
    subtitle: String,
    color: u32,
    expires_at_ms: u64,
}

pub fn is_ragnarock_sound(sound_id: &str, pitch: f32) -> bool {
    if (pitch - RAG_PITCH).abs() > 1e-4 {
        return false;
    }
    sound_id.starts_with("hypixel_skyblock:mob.wolf_howl")
        || (sound_id.contains("entity.wolf") && sound_id.ends_with(".death"))
}

#[derive(Debug, Default)]
pub struct RagnarockState {
    cached_strength: f64,
    last_held_ms: u64,
    channel_until_ms: u64,
    last_cast_ms: u64,
    last_cancel_ms: u64,
    last_party_ms: u64,
    callout: Option<ActiveCallout>,
}

impl RagnarockState {
    pub fn reset_level(&mut self) {
        self.channel_until_ms = 0;
        self.last_cast_ms = 0;
        self.last_cancel_ms = 0;
        self.callout = None;
    }

    pub fn on_held_item(&mut self, item_id: Option<&str>, strength: f64, now_ms: u64) {
        if item_id == Some(RAG_ID) && strength > 0.0 {
            self.cached_strength = strength;
            self.last_held_ms = now_ms;
        }
    }

    pub fn on_sound(
        &mut self,
        holding_rag: bool,
        held_strength: f64,
        now_ms: u64,
        cfg: &RagnarockConfig,
    ) -> Vec<RagnarockAction> {
        if !holding_rag && now_ms > self.channel_until_ms {
            return Vec::new();
        }
        self.on_cast_complete(holding_rag, held_strength, now_ms, cfg)
    }

    pub fn on_action_bar(
        &mut self,
        raw_bar: &str,
        holding_rag: bool,
        held_strength: f64,
        now_ms: u64,
        cfg: &RagnarockConfig,
    ) -> Vec<RagnarockAction> {
        let bar = clean_hypixel_text(raw_bar);
        if !bar.contains("CASTING") && !bar.contains("CANCELLED") {
            return Vec::new();
        }
        if bar.contains("CASTING IN ") {
            if holding_rag {
                if held_strength > 0.0 {
                    self.cached_strength = held_strength;
                    self.last_held_ms = now_ms;
                }
                self.channel_until_ms = now_ms.saturating_add(CHANNEL_WINDOW_MS);
            }
            return Vec::new();
        }
        if bar.contains("CANCELLED") {
            if now_ms <= self.channel_until_ms {
                self.channel_until_ms = 0;
                return self.on_cancelled(now_ms, cfg);
            }
            return Vec::new();
        }
        if has_whole_word(&bar, "CASTING") && now_ms <= self.channel_until_ms {
            self.channel_until_ms = 0;
            return self.on_cast_complete(holding_rag, held_strength, now_ms, cfg);
        }
        Vec::new()
    }

    pub fn on_chat(
        &mut self,
        raw_msg: &str,
        now_ms: u64,
        cfg: &RagnarockConfig,
    ) -> Vec<RagnarockAction> {
        let cleaned = clean_hypixel_text(raw_msg);
        if cleaned.starts_with("Ragnarock was cancelled") {
            self.channel_until_ms = 0;
            return self.on_cancelled(now_ms, cfg);
        }
        Vec::new()
    }

    pub fn active_callout(&self, now_ms: u64) -> Option<(&str, &str, u32)> {
        let c = self.callout.as_ref()?;
        (now_ms < c.expires_at_ms).then_some((c.title.as_str(), c.subtitle.as_str(), c.color))
    }

    fn on_cast_complete(
        &mut self,
        holding_rag: bool,
        held_strength: f64,
        now_ms: u64,
        cfg: &RagnarockConfig,
    ) -> Vec<RagnarockAction> {
        if self.last_cast_ms != 0 && now_ms.saturating_sub(self.last_cast_ms) < CAST_DEDUP_MS {
            return Vec::new();
        }
        self.last_cast_ms = now_ms;
        self.channel_until_ms = 0;

        let base = if holding_rag && held_strength > 0.0 {
            held_strength
        } else if holding_rag || now_ms.saturating_sub(self.last_held_ms) <= CHANNEL_WINDOW_MS {
            self.cached_strength
        } else {
            0.0
        };
        if base > 0.0 {
            self.cached_strength = base;
        }
        let gained = (base * 1.5) as i32;
        let base_str = if base.fract().abs() < 1e-6 {
            format!("{}", base as i32)
        } else {
            format!("{base:.1}")
        };

        let mut actions = Vec::new();
        if cfg.cast_alert {
            let subtitle = if base > 0.0 {
                format!("+{gained} Strength")
            } else {
                String::new()
            };
            self.push_alert(
                "Casted Rag",
                &subtitle,
                CAST_COLOR,
                now_ms,
                cfg,
                &mut actions,
            );
        }
        if base <= 0.0 {
            return actions;
        }

        let (local_msg, party_msg) = match cfg.message_style {
            MessageStyle::Odin => (
                format!("Gained strength: {gained}"),
                format!("Gained strength from Ragnarock: {gained}"),
            ),
            MessageStyle::Compact => (
                format!("Rag: +{gained} Strength"),
                format!("Rag: +{gained} Strength"),
            ),
            MessageStyle::Detailed => (
                format!("Ragnarock: +{gained} Strength ({base_str} x 1.5)"),
                format!("Ragnarock: +{gained} Strength (from {base_str})"),
            ),
        };
        if cfg.strength_gained {
            actions.push(RagnarockAction::LocalChat(local_msg));
        }
        if cfg.announce_party
            && (self.last_party_ms == 0 || now_ms.saturating_sub(self.last_party_ms) >= PARTY_GAP_MS)
        {
            self.last_party_ms = now_ms;
            actions.push(RagnarockAction::PartyChat(format!("/pc {party_msg}")));
        }
        actions
    }

    fn on_cancelled(&mut self, now_ms: u64, cfg: &RagnarockConfig) -> Vec<RagnarockAction> {
        if self.last_cancel_ms != 0 && now_ms.saturating_sub(self.last_cancel_ms) < CANCEL_DEDUP_MS {
            return Vec::new();
        }
        self.last_cancel_ms = now_ms;
        let mut actions = Vec::new();
        if cfg.cancel_alert {
            self.push_alert(
                "Ragnarock Cancelled!",
                "",
                CANCEL_COLOR,
                now_ms,
                cfg,
                &mut actions,
            );
        }
        actions
    }

    fn push_alert(
        &mut self,
        title: &str,
        subtitle: &str,
        color: u32,
        now_ms: u64,
        cfg: &RagnarockConfig,
        actions: &mut Vec<RagnarockAction>,
    ) {
        match cfg.alert_style {
            AlertStyle::Title => {
                actions.push(RagnarockAction::TitleAlert(title.to_owned()));
            }
            AlertStyle::Callout => {
                self.callout = Some(ActiveCallout {
                    title: title.to_owned(),
                    subtitle: subtitle.to_owned(),
                    color,
                    expires_at_ms: now_ms.saturating_add(CAST_CALLOUT_MS),
                });
            }
        }
        if cfg.alert_sound {
            actions.push(RagnarockAction::PlayPling);
        }
    }
}

fn has_whole_word(text: &str, word: &str) -> bool {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|token| token == word)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cfg() -> RagnarockConfig {
        RagnarockConfig {
            strength_gained: true,
            announce_party: true,
            message_style: MessageStyle::Detailed,
            cast_alert: true,
            cancel_alert: true,
            alert_sound: true,
            alert_style: AlertStyle::Callout,
        }
    }

    #[test]
    fn matches_new_and_legacy_ragnarock_sounds() {
        assert!(is_ragnarock_sound("hypixel_skyblock:mob.wolf_howl1", 1.492_063_5));
        assert!(is_ragnarock_sound("hypixel_skyblock:mob.wolf_howl2", 1.492_063_5));
        assert!(is_ragnarock_sound("minecraft:entity.wolf.death", 1.492_063_5));
        assert!(!is_ragnarock_sound("hypixel_skyblock:mob.wolf_howl1", 1.0));
        assert!(!is_ragnarock_sound("minecraft:entity.pig.death", 1.492_063_5));
    }

    #[test]
    fn detects_cast_with_cached_swap_strength_and_dedups() {
        let mut st = RagnarockState::default();
        let cfg = test_cfg();

        st.on_held_item(Some(RAG_ID), 610.0, 1_000);
        assert!(st.on_action_bar("§6CASTING IN 3s", true, 610.0, 1_100, &cfg).is_empty());

        // Weapon swapped away before sound fires — cached strength should be used.
        let actions = st.on_sound(false, 0.0, 2_000, &cfg);
        assert!(actions.contains(&RagnarockAction::LocalChat(
            "Ragnarock: +915 Strength (610 x 1.5)".into()
        )));
        assert!(actions.contains(&RagnarockAction::PartyChat(
            "/pc Ragnarock: +915 Strength (from 610)".into()
        )));
        assert!(actions.contains(&RagnarockAction::PlayPling));
        assert_eq!(st.active_callout(2_500), Some(("Casted Rag", "+915 Strength", CAST_COLOR)));

        // Within 10s dedup window.
        assert!(st.on_sound(true, 610.0, 5_000, &cfg).is_empty());
    }

    #[test]
    fn detects_action_bar_and_chat_cancellation() {
        let mut st = RagnarockState::default();
        let cfg = test_cfg();

        st.on_action_bar("CASTING IN 3s", true, 500.0, 1_000, &cfg);
        let a = st.on_action_bar("§cCANCELLED", true, 500.0, 1_500, &cfg);
        assert_eq!(a, vec![RagnarockAction::PlayPling]);
        assert_eq!(
            st.active_callout(1_600),
            Some(("Ragnarock Cancelled!", "", CANCEL_COLOR))
        );
        // Dedup within 2s.
        assert!(st.on_chat("Ragnarock was cancelled because you got hit!", 2_000, &cfg).is_empty());
        // Allowed after 2s.
        assert_eq!(
            st.on_chat("Ragnarock was cancelled!", 4_000, &cfg),
            vec![RagnarockAction::PlayPling]
        );
    }
}
