//! #6 Ultra Rare Book Alert — Superpairs ULTRA-RARE book/item detection.

use crate::core::text::clean_hypixel_text;
use std::collections::HashSet;

const CALLOUT_COLOR: u32 = 0xAA00AA;
const CALLOUT_DURATION_MS: u64 = 2_000;

const DEFAULT_ULTRA_RARE_ITEMS: &[&str] = &[
    "DYE_WILD_STRAWBERRY",
    "DYE_HOLLY",
    "DYE_EMERALD",
    "GUARDIAN_CORE",
    "EXPERIMENT_THE_FISH",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UltraRareTrigger {
    pub label: &'static str,
    pub name: String,
    pub is_book: bool,
}

#[derive(Debug, Clone)]
struct ActiveCallout {
    title: &'static str,
    subtitle: String,
    expires_at_ms: u64,
}

pub fn is_superpairs_title(title: &str) -> bool {
    let cleaned = clean_hypixel_text(title);
    cleaned
        .strip_prefix("Superpairs (")
        .and_then(|s| s.strip_suffix(')'))
        .is_some_and(|inner| !inner.is_empty())
}

pub fn detect_ultra_rare_slot(
    lore: &[String],
    item_id: Option<&str>,
    hover_name: &str,
    extra_items: &HashSet<String>,
) -> Option<(String, bool)> {
    if let Some(first) = lore.first()
        && clean_hypixel_text(first).contains("ULTRA-RARE BOOK!")
        && let Some(line2) = lore.get(2)
    {
        let name = clean_hypixel_text(line2);
        if !name.is_empty() {
            return Some((name, true));
        }
    }
    if let Some(id) = item_id
        && (DEFAULT_ULTRA_RARE_ITEMS.contains(&id) || extra_items.contains(id))
    {
        let name = clean_hypixel_text(hover_name);
        return Some((if name.is_empty() { id.to_owned() } else { name }, false));
    }
    None
}

#[derive(Debug, Default)]
pub struct UltraRareState {
    pub screen_open: bool,
    pub found: bool,
    last_title: String,
    pub extra_items: HashSet<String>,
    callout: Option<ActiveCallout>,
}

impl UltraRareState {
    pub fn on_screen_closed(&mut self) {
        self.screen_open = false;
        self.found = false;
        self.last_title.clear();
    }

    pub fn on_superpairs_open(&mut self, title: &str) -> bool {
        let cleaned = clean_hypixel_text(title);
        if !self.screen_open || self.last_title != cleaned {
            self.screen_open = true;
            self.found = false;
            self.last_title = cleaned;
        }
        !self.found
    }

    pub fn trigger(&mut self, name: String, is_book: bool, now_ms: u64) -> UltraRareTrigger {
        self.found = true;
        let label = if is_book {
            "ULTRA-RARE BOOK!"
        } else {
            "ULTRA-RARE ITEM!"
        };
        self.callout = Some(ActiveCallout {
            title: label,
            subtitle: name.clone(),
            expires_at_ms: now_ms.saturating_add(CALLOUT_DURATION_MS),
        });
        UltraRareTrigger {
            label,
            name,
            is_book,
        }
    }

    pub fn active_callout(&self, now_ms: u64) -> Option<(&str, &str, u32)> {
        let c = self.callout.as_ref()?;
        (now_ms < c.expires_at_ms).then_some((c.title, c.subtitle.as_str(), CALLOUT_COLOR))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_superpairs_titles() {
        assert!(is_superpairs_title("§8Superpairs (High)"));
        assert!(is_superpairs_title("Superpairs (Metaphysical)"));
        assert!(!is_superpairs_title("Superpairs ()"));
        assert!(!is_superpairs_title("Experimentation Table"));
    }

    #[test]
    fn detects_ultra_rare_book_and_item_with_once_per_screen_dedup() {
        let extra = HashSet::new();
        let book_lore = vec![
            "§dULTRA-RARE BOOK!".into(),
            String::new(),
            "§9Smite VII".into(),
        ];
        assert_eq!(
            detect_ultra_rare_slot(&book_lore, None, "Enchanted Book", &extra),
            Some(("Smite VII".into(), true))
        );
        assert_eq!(
            detect_ultra_rare_slot(&[], Some("EXPERIMENT_THE_FISH"), "§dExperiment the Fish", &extra),
            Some(("Experiment the Fish".into(), false))
        );

        let mut st = UltraRareState::default();
        assert!(st.on_superpairs_open("Superpairs (High)"));
        let trig = st.trigger("Smite VII".into(), true, 1_000);
        assert_eq!(trig.label, "ULTRA-RARE BOOK!");
        assert!(!st.on_superpairs_open("Superpairs (High)"));
        assert_eq!(
            st.active_callout(2_000),
            Some(("ULTRA-RARE BOOK!", "Smite VII", CALLOUT_COLOR))
        );
        assert_eq!(st.active_callout(3_500), None);
        st.on_screen_closed();
        assert!(st.on_superpairs_open("Superpairs (High)"));
    }
}
