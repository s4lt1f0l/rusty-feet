//! #21 Vampire Slayer — STEAK!/TWINCLAWS alerts, boss/ichor/spring highlights, sound dedup.

use crate::core::render3d::Aabb;
use crate::core::text::clean_hypixel_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VampireEffect {
    Ichor,
    Spring,
}

pub fn is_bloodfiend_name(raw: &str) -> bool {
    clean_hypixel_text(raw).starts_with("Bloodfiend ")
}

pub fn is_steakable_tag(raw: &str) -> bool {
    let clean = clean_hypixel_text(raw);
    clean.starts_with("Bloodfiend ") && clean.contains('❤') && clean.contains('҉')
}

pub fn is_twinclaws_tag(raw: &str) -> bool {
    clean_hypixel_text(raw).contains("TWINCLAWS")
}

pub fn classify_effect_tag(raw: &str) -> Option<VampireEffect> {
    let clean = clean_hypixel_text(raw).to_ascii_lowercase();
    if clean.contains("blood ichor") || clean == "ichor" {
        Some(VampireEffect::Ichor)
    } else if clean.contains("killer spring") || clean == "spring" {
        Some(VampireEffect::Spring)
    } else {
        None
    }
}

#[derive(Debug, Clone)]
pub struct VampireMarker {
    pub aabb: Aabb,
    pub label: &'static str,
    pub color: u32,
    pub beam: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct VampireScanConfig {
    pub steak_alert: bool,
    pub twinclaws_alert: bool,
    pub twinclaws_delay_ms: u64,
}

#[derive(Debug, Default)]
pub struct VampireSlayerState {
    pub boss_id: Option<u32>,
    pub boss_steakable: bool,
    pub boss_bbox: Option<Aabb>,
    pub markers: Vec<VampireMarker>,
    pub last_twinclaws_ms: u64,
    pub pending_twinclaws_at_ms: Option<u64>,
    active_callout: Option<(&'static str, &'static str, u32, u64)>,
}

impl VampireSlayerState {
    pub fn reset_level(&mut self) {
        self.boss_id = None;
        self.boss_steakable = false;
        self.boss_bbox = None;
        self.markers.clear();
        self.pending_twinclaws_at_ms = None;
        self.active_callout = None;
    }

    pub fn update_scan(
        &mut self,
        boss: Option<(u32, Aabb, bool)>,
        twinclaws_visible: bool,
        markers: Vec<VampireMarker>,
        now_ms: u64,
        cfg: VampireScanConfig,
    ) -> bool {
        let mut play_alert = false;
        self.markers = markers;
        if let Some((id, bbox, can_steak)) = boss {
            self.boss_id = Some(id);
            self.boss_bbox = Some(bbox);
            if can_steak && !self.boss_steakable && cfg.steak_alert {
                self.active_callout = Some(("STEAK!", "Bloodfiend", 0xFF0058, now_ms + 1_500));
                play_alert = true;
            }
            self.boss_steakable = can_steak;
        } else {
            self.boss_id = None;
            self.boss_bbox = None;
            self.boss_steakable = false;
        }

        if cfg.twinclaws_alert
            && twinclaws_visible
            && (self.last_twinclaws_ms == 0
                || now_ms.saturating_sub(self.last_twinclaws_ms) >= 5_000)
        {
            self.last_twinclaws_ms = now_ms;
            self.pending_twinclaws_at_ms = Some(now_ms.saturating_add(cfg.twinclaws_delay_ms));
        }

        if let Some(fire_at) = self.pending_twinclaws_at_ms
            && now_ms >= fire_at
        {
            self.pending_twinclaws_at_ms = None;
            self.active_callout = Some(("TWINCLAWS!", "Imminent", 0xFF5555, now_ms + 1_500));
            play_alert = true;
        }
        play_alert
    }

    pub fn active_callout(&self, now_ms: u64) -> Option<(&'static str, &'static str, u32)> {
        let (title, sub, color, expires) = self.active_callout?;
        (now_ms < expires).then_some((title, sub, color))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_bloodfiend_steak_twinclaws_and_effects() {
        assert!(is_bloodfiend_name("§cBloodfiend §a500❤"));
        assert!(is_steakable_tag("§cBloodfiend 120/1,500❤ ҉"));
        assert!(!is_steakable_tag("§cBloodfiend 1,500/1,500❤"));
        assert!(is_twinclaws_tag("§4§lTWINCLAWS 1.2s"));
        assert_eq!(classify_effect_tag("§4Blood Ichor"), Some(VampireEffect::Ichor));
        assert_eq!(classify_effect_tag("§cKiller Spring"), Some(VampireEffect::Spring));
    }

    #[test]
    fn triggers_steak_and_delayed_twinclaws_with_cooldown() {
        let mut st = VampireSlayerState::default();
        let bb = Aabb::from_block([0, 64, 0]);
        let c0 = VampireScanConfig {
            steak_alert: true,
            twinclaws_alert: true,
            twinclaws_delay_ms: 0,
        };
        let c200 = VampireScanConfig {
            twinclaws_delay_ms: 200,
            ..c0
        };
        assert!(st.update_scan(Some((1, bb, true)), false, vec![], 1_000, c0));
        assert_eq!(st.active_callout(1_200).map(|c| c.0), Some("STEAK!"));
        // Repeating steak state does not re-trigger.
        assert!(!st.update_scan(Some((1, bb, true)), false, vec![], 1_100, c0));

        // Twinclaws with 200ms delay.
        assert!(!st.update_scan(Some((1, bb, false)), true, vec![], 2_000, c200));
        assert!(st.update_scan(Some((1, bb, false)), false, vec![], 2_200, c200));
        assert_eq!(st.active_callout(2_300).map(|c| c.0), Some("TWINCLAWS!"));
        // Within 5s cooldown -> ignored.
        assert!(!st.update_scan(Some((1, bb, false)), true, vec![], 4_000, c0));
    }
}
