use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::text::strip_control_codes;
use crate::features::skyblock::key_shortcuts::{display_key_label, normalize_key_name};

pub const LOADOUT_KEYBINDS_FILE: &str = "feet/loadout-keybinds.json";
const CLICK_DEBOUNCE_MS: u64 = 150;
pub const LOADOUT_GRID_SLOTS: [usize; 12] = [14, 15, 16, 23, 24, 25, 32, 33, 34, 41, 42, 43];
pub const PREVIOUS_PAGE_SLOT: usize = 17;
pub const NEXT_PAGE_SLOT: usize = 44;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadoutAction {
    PreviousPage,
    NextPage,
    Slot(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadoutKeybindsConfig {
    pub previous_page: String,
    pub next_page: String,
    pub slots: [String; 12],
}

impl Default for LoadoutKeybindsConfig {
    fn default() -> Self {
        Self {
            previous_page: "key.keyboard.left".to_owned(),
            next_page: "key.keyboard.right".to_owned(),
            slots: [
                "key.keyboard.1".to_owned(),
                "key.keyboard.2".to_owned(),
                "key.keyboard.3".to_owned(),
                "key.keyboard.q".to_owned(),
                "key.keyboard.r".to_owned(),
                "key.keyboard.f".to_owned(),
                "key.keyboard.z".to_owned(),
                "key.keyboard.x".to_owned(),
                "key.keyboard.c".to_owned(),
                "key.keyboard.0".to_owned(),
                "key.keyboard.minus".to_owned(),
                "key.keyboard.equal".to_owned(),
            ],
        }
    }
}

#[derive(Debug, Default)]
pub struct LoadoutKeybindsState {
    pub config: LoadoutKeybindsConfig,
    pub loaded: bool,
    pub dirty: bool,
    last_click_ms: u64,
}

#[derive(Debug, Clone)]
pub struct ContainerSlotInfo {
    pub slot: usize,
    pub name: String,
}

fn is_page_tag(token: &str) -> bool {
    let Some(inner) = token.strip_prefix('(').and_then(|s| s.strip_suffix(')')) else {
        return false;
    };
    let Some((cur, total)) = inner.split_once('/') else {
        return false;
    };
    !cur.is_empty()
        && !total.is_empty()
        && cur.bytes().all(|b| b.is_ascii_digit())
        && total.bytes().all(|b| b.is_ascii_digit())
}

pub fn is_loadout_screen_title(title: &str) -> bool {
    let stripped = strip_control_codes(title);
    let trimmed = stripped.trim();
    if trimmed.eq_ignore_ascii_case("Loadout") || trimmed.eq_ignore_ascii_case("Loadouts") {
        return true;
    }
    if let Some((prefix, rest)) = trimmed.split_once(' ') {
        let rest = rest.trim_start();
        if is_page_tag(prefix)
            && (rest.eq_ignore_ascii_case("Loadout") || rest.eq_ignore_ascii_case("Loadouts"))
        {
            return true;
        }
        if (prefix.eq_ignore_ascii_case("Loadout") || prefix.eq_ignore_ascii_case("Loadouts"))
            && is_page_tag(rest)
        {
            return true;
        }
    }
    false
}

pub fn resolve_action_slot(action: LoadoutAction, slots: &[ContainerSlotInfo]) -> Option<usize> {
    match action {
        LoadoutAction::PreviousPage => slots
            .iter()
            .find(|s| strip_control_codes(&s.name).to_ascii_lowercase().contains("previous page"))
            .map(|s| s.slot)
            .or(Some(PREVIOUS_PAGE_SLOT)),
        LoadoutAction::NextPage => slots
            .iter()
            .find(|s| strip_control_codes(&s.name).to_ascii_lowercase().contains("next page"))
            .map(|s| s.slot)
            .or(Some(NEXT_PAGE_SLOT)),
        LoadoutAction::Slot(idx) => LOADOUT_GRID_SLOTS.get(idx).copied(),
    }
}

pub fn short_key_badge(key: &str) -> String {
    let lower = key.trim().to_ascii_lowercase();
    match lower.as_str() {
        "" => String::new(),
        "key.keyboard.left" => "<".to_owned(),
        "key.keyboard.right" => ">".to_owned(),
        _ => display_key_label(&lower),
    }
}

impl LoadoutKeybindsState {
    pub fn load_from_json(&mut self, raw: &str) {
        if raw.trim().is_empty() {
            self.config = LoadoutKeybindsConfig::default();
            self.loaded = true;
            self.dirty = false;
            return;
        }
        let mut cfg = LoadoutKeybindsConfig::default();
        if let Ok(val) = parse_json(raw) {
            if let Some(prev) = val.get("previous_page").and_then(JsonValue::as_str) {
                cfg.previous_page = if prev.trim().is_empty() {
                    String::new()
                } else {
                    normalize_key_name(prev).unwrap_or(cfg.previous_page)
                };
            }
            if let Some(next) = val.get("next_page").and_then(JsonValue::as_str) {
                cfg.next_page = if next.trim().is_empty() {
                    String::new()
                } else {
                    normalize_key_name(next).unwrap_or(cfg.next_page)
                };
            }
            if let Some(arr) = val.get("slots").and_then(JsonValue::as_array) {
                for (i, item) in arr.iter().take(12).enumerate() {
                    if let Some(k) = item.as_str() {
                        cfg.slots[i] = if k.trim().is_empty() {
                            String::new()
                        } else {
                            normalize_key_name(k).unwrap_or_else(|| cfg.slots[i].clone())
                        };
                    }
                }
            }
        }
        self.config = cfg;
        self.loaded = true;
        self.dirty = false;
    }

    pub fn to_json(&self) -> String {
        let slots: Vec<JsonValue> = self
            .config
            .slots
            .iter()
            .map(|k| JsonValue::String(k.clone()))
            .collect();
        let root = JsonValue::Object(vec![
            (
                "previous_page".to_owned(),
                JsonValue::String(self.config.previous_page.clone()),
            ),
            (
                "next_page".to_owned(),
                JsonValue::String(self.config.next_page.clone()),
            ),
            ("slots".to_owned(), JsonValue::Array(slots)),
        ]);
        to_json_string(&root)
    }

    pub fn action_for_key(&self, key: &str) -> Option<LoadoutAction> {
        let norm = key.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return None;
        }
        if !self.config.previous_page.is_empty()
            && self.config.previous_page.eq_ignore_ascii_case(&norm)
        {
            return Some(LoadoutAction::PreviousPage);
        }
        if !self.config.next_page.is_empty() && self.config.next_page.eq_ignore_ascii_case(&norm) {
            return Some(LoadoutAction::NextPage);
        }
        self.config
            .slots
            .iter()
            .position(|k| !k.is_empty() && k.eq_ignore_ascii_case(&norm))
            .map(LoadoutAction::Slot)
    }

    pub fn can_click(&mut self, now_ms: u64) -> bool {
        if now_ms.saturating_sub(self.last_click_ms) < CLICK_DEBOUNCE_MS {
            return false;
        }
        self.last_click_ms = now_ms;
        true
    }

    pub fn set_binding(&mut self, target: &str, raw_key: &str) -> Result<(), String> {
        let key = if raw_key.eq_ignore_ascii_case("none") || raw_key.eq_ignore_ascii_case("clear") {
            String::new()
        } else {
            normalize_key_name(raw_key).ok_or_else(|| format!("Invalid key name: {raw_key}"))?
        };
        match target.to_ascii_lowercase().as_str() {
            "prev" | "previous" => self.config.previous_page = key,
            "next" => self.config.next_page = key,
            num => {
                let idx = num
                    .parse::<usize>()
                    .ok()
                    .filter(|&n| (1..=12).contains(&n))
                    .ok_or_else(|| format!("Target must be 1..12, prev, or next (got {target})"))?;
                self.config.slots[idx - 1] = key;
            }
        }
        self.dirty = true;
        Ok(())
    }

    pub fn set_prev_key(&mut self, raw_key: &str) -> bool {
        self.config.previous_page = if raw_key.trim().is_empty()
            || raw_key.trim().eq_ignore_ascii_case("key.keyboard.unknown")
        {
            String::new()
        } else {
            let Some(k) = normalize_key_name(raw_key) else {
                return false;
            };
            k
        };
        self.dirty = true;
        true
    }

    pub fn set_next_key(&mut self, raw_key: &str) -> bool {
        self.config.next_page = if raw_key.trim().is_empty()
            || raw_key.trim().eq_ignore_ascii_case("key.keyboard.unknown")
        {
            String::new()
        } else {
            let Some(k) = normalize_key_name(raw_key) else {
                return false;
            };
            k
        };
        self.dirty = true;
        true
    }

    pub fn set_slot_key(&mut self, slot_idx: usize, raw_key: &str) -> bool {
        if slot_idx >= self.config.slots.len() {
            return false;
        }
        self.config.slots[slot_idx] = if raw_key.trim().is_empty()
            || raw_key.trim().eq_ignore_ascii_case("key.keyboard.unknown")
        {
            String::new()
        } else {
            let Some(k) = normalize_key_name(raw_key) else {
                return false;
            };
            k
        };
        self.dirty = true;
        true
    }

    pub fn reset_defaults(&mut self) {
        self.config = LoadoutKeybindsConfig::default();
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_matching_and_odin_defaults() {
        assert!(is_loadout_screen_title("(1/2) Loadout"));
        assert!(is_loadout_screen_title("§8(1/2) Loadout"));
        assert!(is_loadout_screen_title("(2/2) Loadout"));
        assert!(is_loadout_screen_title("(1/10) Loadout"));
        assert!(is_loadout_screen_title("(1/2) Loadouts"));
        assert!(is_loadout_screen_title("Loadout"));
        assert!(is_loadout_screen_title("Loadouts"));
        assert!(is_loadout_screen_title("§8Loadouts (1/2)"));
        assert!(!is_loadout_screen_title("Wardrobe"));
        assert!(!is_loadout_screen_title("(1/2) Wardrobe"));
        assert!(!is_loadout_screen_title("SkyBlock Menu"));
        assert!(!is_loadout_screen_title("Loadout Settings"));
        assert!(!is_loadout_screen_title("Edit Loadout"));
        assert!(!is_loadout_screen_title("(a/b) Loadout"));
        assert!(!is_loadout_screen_title("(/2) Loadout"));

        let st = LoadoutKeybindsState::default();
        assert_eq!(st.action_for_key("key.keyboard.left"), Some(LoadoutAction::PreviousPage));
        assert_eq!(st.action_for_key("key.keyboard.right"), Some(LoadoutAction::NextPage));
        assert_eq!(st.action_for_key("key.keyboard.1"), Some(LoadoutAction::Slot(0)));
        assert_eq!(st.action_for_key("key.keyboard.q"), Some(LoadoutAction::Slot(3)));
        assert_eq!(st.action_for_key("key.keyboard.equal"), Some(LoadoutAction::Slot(11)));
    }

    #[test]
    fn resolves_odin_loadout_grid_and_page_slots() {
        let expected_grid = [14, 15, 16, 23, 24, 25, 32, 33, 34, 41, 42, 43];
        let slots = vec![
            ContainerSlotInfo {
                slot: 10,
                name: "§6Loadout Preview".to_owned(),
            },
            ContainerSlotInfo {
                slot: 14,
                name: "§aKuudra Stun".to_owned(),
            },
            ContainerSlotInfo {
                slot: 17,
                name: "§aScroll Up".to_owned(),
            },
            ContainerSlotInfo {
                slot: 24,
                name: "§bM7 Mage".to_owned(),
            },
            ContainerSlotInfo {
                slot: 44,
                name: "§aScroll Down".to_owned(),
            },
        ];

        for (idx, expected_slot) in expected_grid.into_iter().enumerate() {
            assert_eq!(
                resolve_action_slot(LoadoutAction::Slot(idx), &slots),
                Some(expected_slot)
            );
            assert_eq!(
                resolve_action_slot(LoadoutAction::Slot(idx), &[]),
                Some(expected_slot)
            );
        }
        assert_eq!(resolve_action_slot(LoadoutAction::Slot(12), &slots), None);
        assert_eq!(
            resolve_action_slot(LoadoutAction::PreviousPage, &slots),
            Some(17)
        );
        assert_eq!(resolve_action_slot(LoadoutAction::NextPage, &slots), Some(44));
        assert_eq!(
            resolve_action_slot(LoadoutAction::PreviousPage, &[]),
            Some(17)
        );
        assert_eq!(resolve_action_slot(LoadoutAction::NextPage, &[]), Some(44));

        let named_page_slots = vec![
            ContainerSlotInfo {
                slot: 17,
                name: "§aPrevious Page".to_owned(),
            },
            ContainerSlotInfo {
                slot: 44,
                name: "§aNext Page".to_owned(),
            },
        ];
        assert_eq!(
            resolve_action_slot(LoadoutAction::PreviousPage, &named_page_slots),
            Some(17)
        );
        assert_eq!(
            resolve_action_slot(LoadoutAction::NextPage, &named_page_slots),
            Some(44)
        );
    }

    #[test]
    fn debounce_and_json_round_trip() {
        let mut st = LoadoutKeybindsState::default();
        assert!(st.can_click(1_000));
        assert!(!st.can_click(1_100));
        assert!(st.can_click(1_150));

        st.set_binding("4", "v").unwrap();
        st.set_binding("prev", "none").unwrap();
        let raw = st.to_json();
        let mut loaded = LoadoutKeybindsState::default();
        loaded.load_from_json(&raw);
        assert_eq!(loaded.config.slots[3], "key.keyboard.v");
        assert_eq!(loaded.config.previous_page, "");
        assert_eq!(short_key_badge("key.keyboard.right"), ">");

        assert!(loaded.set_prev_key("key.mouse.4"));
        assert!(loaded.set_next_key("key.keyboard.unknown"));
        assert!(loaded.set_slot_key(0, "key.keyboard.g"));
        assert_eq!(loaded.action_for_key("key.mouse.4"), Some(LoadoutAction::PreviousPage));
        assert_eq!(loaded.config.next_page, "");
        assert_eq!(loaded.action_for_key("key.keyboard.g"), Some(LoadoutAction::Slot(0)));
    }
}
