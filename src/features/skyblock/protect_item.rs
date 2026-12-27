use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::text::clean_hypixel_text;
use std::collections::BTreeSet;

pub const PROTECTED_ITEMS_PATH: &str = "feet/protected-items.json";
const FEEDBACK_COOLDOWN_MS: u64 = 250;

const SAFE_MENU_KEYWORDS: &[&str] = &[
    "skyblock menu",
    "storage",
    "ender chest",
    "backpack",
    "wardrobe",
    "anvil",
    "reforge",
    "enchant",
    "hex",
    "kuudra",
    "perk",
    "attribute",
    "accessory",
    "sack",
    "pets",
    "equipment",
    "crafting",
];

const DANGEROUS_MENU_KEYWORDS: &[&str] = &[
    "salvage",
    "trade",
    "you ",
    "auction",
    "sell",
    "merchant",
    "shop",
    "buyer",
    "trash",
    "personal deletor",
    "museum",
];

#[derive(Debug, Default)]
pub struct ProtectedItemsState {
    pub uuids: BTreeSet<String>,
    pub ids: BTreeSet<String>,
    pub loaded: bool,
    pub dirty: bool,
    last_feedback_ms: u64,
}

impl ProtectedItemsState {
    pub fn load_from_json(&mut self, raw: &str) {
        self.uuids.clear();
        self.ids.clear();
        if let Ok(value) = parse_json(raw) {
            if let Some(arr) = value.get("uuids").and_then(JsonValue::as_array) {
                for entry in arr {
                    if let Some(s) = entry.as_str() {
                        let norm = s.trim().to_ascii_lowercase();
                        if !norm.is_empty() {
                            self.uuids.insert(norm);
                        }
                    }
                }
            }
            if let Some(arr) = value.get("ids").and_then(JsonValue::as_array) {
                for entry in arr {
                    if let Some(s) = entry.as_str() {
                        let norm = s.trim().to_ascii_uppercase();
                        if !norm.is_empty() {
                            self.ids.insert(norm);
                        }
                    }
                }
            }
        }
        self.loaded = true;
        self.dirty = false;
    }

    pub fn to_json(&self) -> String {
        let uuids = self
            .uuids
            .iter()
            .map(|u| JsonValue::String(u.clone()))
            .collect();
        let ids = self
            .ids
            .iter()
            .map(|id| JsonValue::String(id.clone()))
            .collect();
        let obj = JsonValue::Object(vec![
            ("uuids".to_owned(), JsonValue::Array(uuids)),
            ("ids".to_owned(), JsonValue::Array(ids)),
        ]);
        to_json_string(&obj)
    }

    pub fn toggle_uuid(&mut self, uuid: &str) -> bool {
        let norm = uuid.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return false;
        }
        self.dirty = true;
        if self.uuids.contains(&norm) {
            self.uuids.remove(&norm);
            false
        } else {
            self.uuids.insert(norm);
            true
        }
    }

    pub fn toggle_id(&mut self, id: &str) -> bool {
        let norm = id.trim().to_ascii_uppercase();
        if norm.is_empty() {
            return false;
        }
        self.dirty = true;
        if self.ids.contains(&norm) {
            self.ids.remove(&norm);
            false
        } else {
            self.ids.insert(norm);
            true
        }
    }

    pub fn clear(&mut self) -> usize {
        let removed = self.uuids.len() + self.ids.len();
        if removed > 0 {
            self.uuids.clear();
            self.ids.clear();
            self.dirty = true;
        }
        removed
    }

    pub fn is_protected(&self, uuid: Option<&str>, sb_id: Option<&str>) -> bool {
        if let Some(u) = uuid {
            let norm = u.trim().to_ascii_lowercase();
            if !norm.is_empty() && self.uuids.contains(&norm) {
                return true;
            }
        }
        if let Some(id) = sb_id {
            let norm = id.trim().to_ascii_uppercase();
            if !norm.is_empty() && self.ids.contains(&norm) {
                return true;
            }
        }
        false
    }

    pub fn should_play_feedback(&mut self, now_ms: u64) -> bool {
        if now_ms.saturating_sub(self.last_feedback_ms) >= FEEDBACK_COOLDOWN_MS {
            self.last_feedback_ms = now_ms;
            true
        } else {
            false
        }
    }
}

pub fn is_dangerous_menu_title(title: &str) -> bool {
    let lower = clean_hypixel_text(title).to_ascii_lowercase();
    if SAFE_MENU_KEYWORDS.iter().any(|k| lower.contains(k)) {
        return false;
    }
    DANGEROUS_MENU_KEYWORDS.iter().any(|k| lower.contains(k))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noamm_json_roundtrip_normalizes_case() {
        let raw = r#"{"uuids":["AABBCCDD-1111-2222-3333-444455556666",""],"ids":["hyperion"," "]}"#;
        let mut st = ProtectedItemsState::default();
        st.load_from_json(raw);
        assert!(st.loaded);
        assert!(!st.dirty);
        assert_eq!(st.uuids.len(), 1);
        assert_eq!(st.ids.len(), 1);
        assert!(st.is_protected(Some("aabbccdd-1111-2222-3333-444455556666"), None));
        assert!(st.is_protected(Some("AABBCCDD-1111-2222-3333-444455556666"), None));
        assert!(st.is_protected(None, Some("HYPERION")));
        assert!(st.is_protected(None, Some("hyperion")));

        let out = st.to_json();
        let mut reparsed = ProtectedItemsState::default();
        reparsed.load_from_json(&out);
        assert_eq!(reparsed.uuids, st.uuids);
        assert_eq!(reparsed.ids, st.ids);
    }

    #[test]
    fn toggles_and_clears_entries() {
        let mut st = ProtectedItemsState::default();
        assert!(st.toggle_uuid("1234-ABCD"));
        assert!(st.dirty);
        assert!(st.is_protected(Some("1234-abcd"), None));
        assert!(!st.toggle_uuid("1234-abcd"));
        assert!(!st.is_protected(Some("1234-abcd"), None));

        assert!(st.toggle_id("terminator"));
        assert!(st.is_protected(None, Some("TERMINATOR")));
        assert_eq!(st.clear(), 1);
        assert!(st.uuids.is_empty());
        assert!(st.ids.is_empty());
        assert_eq!(st.clear(), 0);
    }

    #[test]
    fn feedback_respects_cooldown() {
        let mut st = ProtectedItemsState::default();
        assert!(st.should_play_feedback(1000));
        assert!(!st.should_play_feedback(1100));
        assert!(st.should_play_feedback(1250));
    }

    #[test]
    fn classifies_dangerous_and_safe_menu_titles() {
        for safe in [
            "SkyBlock Menu",
            "§8Ender Chest (1/9)",
            "Storage",
            "Jumbo Backpack",
            "Wardrobe (1/2)",
            "Anvil",
            "Reforge Item",
            "Enchant Item",
            "The Hex",
            "Kuudra Perk Shop",
            "Attribute Menu",
            "Accessory Bag",
            "Enchanted Mining Sack",
            "Pets",
            "Your Equipment and Stats",
            "Craft Item",
        ] {
            assert!(!is_dangerous_menu_title(safe), "expected safe: {safe}");
        }
        for dangerous in [
            "Salvage Items",
            "Trade",
            "You              SomePlayer",
            "Auction House",
            "Sell Item",
            "NPC Merchant",
            "Pet Shop",
            "Museum",
            "Personal Deletor 7000",
            "Trash Can",
            "Buyer Menu",
        ] {
            assert!(is_dangerous_menu_title(dangerous), "expected dangerous: {dangerous}");
        }
    }
}
