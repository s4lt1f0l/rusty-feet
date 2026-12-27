use crate::core::json::{JsonValue, parse_json, to_json_string};
use std::collections::HashMap;

pub const KEY_SHORTCUTS_FILE: &str = "feet/key-shortcuts.json";
const TRIGGER_COOLDOWN_MS: u64 = 300;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyShortcut {
    pub key: String,
    pub command: String,
    pub enabled: bool,
}

#[derive(Debug)]
pub struct KeyShortcutsState {
    pub entries: Vec<KeyShortcut>,
    pub loaded: bool,
    pub dirty: bool,
    last_trigger_ms: HashMap<String, u64>,
}

impl Default for KeyShortcutsState {
    fn default() -> Self {
        Self {
            entries: default_shortcuts(),
            loaded: false,
            dirty: false,
            last_trigger_ms: HashMap::new(),
        }
    }
}

pub fn default_shortcuts() -> Vec<KeyShortcut> {
    vec![
        KeyShortcut {
            key: "key.mouse.5".to_owned(),
            command: "/loadouts".to_owned(),
            enabled: true,
        },
        KeyShortcut {
            key: "key.keyboard.f".to_owned(),
            command: "/gfs ender pearl 32".to_owned(),
            enabled: true,
        },
        KeyShortcut {
            key: "key.keyboard.b".to_owned(),
            command: "/gfs twilight arrow poison 7".to_owned(),
            enabled: true,
        },
        KeyShortcut {
            key: "key.keyboard.comma".to_owned(),
            command: "/gfs superboom tnt 64".to_owned(),
            enabled: true,
        },
        KeyShortcut {
            key: "key.keyboard.4".to_owned(),
            command: "/gfs toxic arrow poison 28".to_owned(),
            enabled: true,
        },
        KeyShortcut {
            key: "key.keyboard.home".to_owned(),
            command: "/pc r when r and command when all r".to_owned(),
            enabled: true,
        },
    ]
}

pub fn mouse_button_to_key_name(button: i32) -> Option<String> {
    match button {
        0 => Some("key.mouse.left".to_owned()),
        1 => Some("key.mouse.right".to_owned()),
        2 => Some("key.mouse.middle".to_owned()),
        b if b >= 3 => Some(format!("key.mouse.{}", b + 1)),
        _ => None,
    }
}

pub fn normalize_key_name(raw: &str) -> Option<String> {
    let s = raw.trim().to_ascii_lowercase();
    if s.is_empty() {
        return None;
    }
    if s.starts_with("key.keyboard.") || s.starts_with("key.mouse.") {
        return Some(s);
    }
    if s.len() == 1 {
        let ch = s.chars().next()?;
        if ch.is_ascii_alphanumeric() {
            return Some(format!("key.keyboard.{ch}"));
        }
        return match ch {
            ',' => Some("key.keyboard.comma".to_owned()),
            '.' => Some("key.keyboard.period".to_owned()),
            '-' => Some("key.keyboard.minus".to_owned()),
            '=' => Some("key.keyboard.equal".to_owned()),
            '/' => Some("key.keyboard.slash".to_owned()),
            '\\' => Some("key.keyboard.backslash".to_owned()),
            ';' => Some("key.keyboard.semicolon".to_owned()),
            '\'' => Some("key.keyboard.apostrophe".to_owned()),
            '[' => Some("key.keyboard.left.bracket".to_owned()),
            ']' => Some("key.keyboard.right.bracket".to_owned()),
            '`' => Some("key.keyboard.grave.accent".to_owned()),
            _ => None,
        };
    }
    let mapped = match s.as_str() {
        "mouse1" | "m1" | "lmb" | "mouseleft" => "key.mouse.left",
        "mouse2" | "m2" | "rmb" | "mouseright" => "key.mouse.right",
        "mouse3" | "m3" | "mmb" | "mousemiddle" => "key.mouse.middle",
        "mouse4" | "m4" => "key.mouse.4",
        "mouse5" | "m5" => "key.mouse.5",
        "comma" => "key.keyboard.comma",
        "period" | "dot" => "key.keyboard.period",
        "minus" => "key.keyboard.minus",
        "equal" | "equals" => "key.keyboard.equal",
        "slash" => "key.keyboard.slash",
        "backslash" => "key.keyboard.backslash",
        "semicolon" => "key.keyboard.semicolon",
        "apostrophe" => "key.keyboard.apostrophe",
        "lbracket" | "leftbracket" => "key.keyboard.left.bracket",
        "rbracket" | "rightbracket" => "key.keyboard.right.bracket",
        "grave" | "tilde" => "key.keyboard.grave.accent",
        "home" => "key.keyboard.home",
        "end" => "key.keyboard.end",
        "insert" | "ins" => "key.keyboard.insert",
        "delete" | "del" => "key.keyboard.delete",
        "pageup" | "pgup" => "key.keyboard.page.up",
        "pagedown" | "pgdn" => "key.keyboard.page.down",
        "left" => "key.keyboard.left",
        "right" => "key.keyboard.right",
        "up" => "key.keyboard.up",
        "down" => "key.keyboard.down",
        "space" => "key.keyboard.space",
        "tab" => "key.keyboard.tab",
        "enter" | "return" => "key.keyboard.enter",
        "escape" | "esc" => "key.keyboard.escape",
        "backspace" => "key.keyboard.backspace",
        "rshift" | "rightshift" => "key.keyboard.right.shift",
        "lshift" | "leftshift" | "shift" => "key.keyboard.left.shift",
        "rctrl" | "rightctrl" | "rcontrol" => "key.keyboard.right.control",
        "lctrl" | "leftctrl" | "lcontrol" | "ctrl" => "key.keyboard.left.control",
        "ralt" | "rightalt" => "key.keyboard.right.alt",
        "lalt" | "leftalt" | "alt" => "key.keyboard.left.alt",
        "numpad-" | "kp_subtract" | "kpsubtract" => "key.keyboard.keypad.subtract",
        "numpad+" | "kp_add" | "kpadd" => "key.keyboard.keypad.add",
        _ => "",
    };
    if !mapped.is_empty() {
        return Some(mapped.to_owned());
    }
    if let Some(rest) = s.strip_prefix("mouse")
        && let Ok(n) = rest.parse::<u32>()
        && n >= 1
    {
        return Some(format!("key.mouse.{n}"));
    }
    if let Some(rest) = s.strip_prefix('m')
        && !rest.is_empty()
        && rest.chars().all(|c| c.is_ascii_digit())
        && let Ok(n) = rest.parse::<u32>()
        && n >= 1
    {
        return Some(format!("key.mouse.{n}"));
    }
    if let Some(rest) = s.strip_prefix('f')
        && let Ok(n) = rest.parse::<u32>()
        && (1..=24).contains(&n)
    {
        return Some(format!("key.keyboard.f{n}"));
    }
    if let Some(rest) = s.strip_prefix("kp")
        && rest.len() == 1
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return Some(format!("key.keyboard.keypad.{rest}"));
    }
    Some(format!("key.keyboard.{s}"))
}

pub fn is_unbound_key(key: &str) -> bool {
    let trimmed = key.trim();
    trimmed.is_empty() || trimmed.eq_ignore_ascii_case("key.keyboard.unknown")
}

pub fn display_key_label(key: &str) -> String {
    let lower = key.trim().to_ascii_lowercase();
    if lower.is_empty() || lower == "key.keyboard.unknown" {
        return "NONE".to_owned();
    }
    if let Some(m) = lower.strip_prefix("key.mouse.") {
        return match m {
            "left" => "LMB".to_owned(),
            "right" => "RMB".to_owned(),
            "middle" => "MMB".to_owned(),
            other => format!("M{}", other.to_ascii_uppercase()),
        };
    }
    if let Some(k) = lower.strip_prefix("key.keyboard.") {
        return match k {
            "comma" => ",".to_owned(),
            "period" => ".".to_owned(),
            "minus" => "-".to_owned(),
            "equal" => "=".to_owned(),
            "slash" => "/".to_owned(),
            "backslash" => "\\".to_owned(),
            "semicolon" => ";".to_owned(),
            "apostrophe" => "'".to_owned(),
            "left.bracket" => "[".to_owned(),
            "right.bracket" => "]".to_owned(),
            "grave.accent" => "`".to_owned(),
            "page.up" => "PGUP".to_owned(),
            "page.down" => "PGDN".to_owned(),
            "left.shift" => "LSHIFT".to_owned(),
            "right.shift" => "RSHIFT".to_owned(),
            "left.control" => "LCTRL".to_owned(),
            "right.control" => "RCTRL".to_owned(),
            "left.alt" => "LALT".to_owned(),
            "right.alt" => "RALT".to_owned(),
            other => other.replace("keypad.", "KP").to_ascii_uppercase(),
        };
    }
    lower.to_ascii_uppercase()
}

fn format_command(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with('/') {
        trimmed.to_owned()
    } else {
        format!("/{trimmed}")
    }
}

impl KeyShortcutsState {
    pub fn load_from_json(&mut self, raw: &str) {
        if raw.trim().is_empty() {
            self.entries = default_shortcuts();
            self.loaded = true;
            self.dirty = false;
            return;
        }
        if let Ok(value) = parse_json(raw)
            && let Some(arr) = value.get("shortcuts").and_then(JsonValue::as_array)
        {
            let mut parsed = Vec::with_capacity(arr.len());
            for item in arr {
                let Some(key_raw) = item.get("key").and_then(JsonValue::as_str) else {
                    continue;
                };
                let Some(cmd_raw) = item.get("command").and_then(JsonValue::as_str) else {
                    continue;
                };
                let key = if is_unbound_key(key_raw) {
                    String::new()
                } else {
                    let Some(norm) = normalize_key_name(key_raw) else {
                        continue;
                    };
                    norm
                };
                let command = format_command(cmd_raw);
                if command.is_empty() {
                    continue;
                }
                let enabled = item.get("enabled").and_then(JsonValue::as_bool).unwrap_or(true);
                parsed.push(KeyShortcut {
                    key,
                    command,
                    enabled,
                });
            }
            self.entries = parsed;
            self.loaded = true;
            self.dirty = false;
            return;
        }
        self.entries = default_shortcuts();
        self.loaded = true;
        self.dirty = false;
    }

    pub fn to_json(&self) -> String {
        let items: Vec<JsonValue> = self
            .entries
            .iter()
            .map(|e| {
                JsonValue::Object(vec![
                    ("key".to_owned(), JsonValue::String(e.key.clone())),
                    ("command".to_owned(), JsonValue::String(e.command.clone())),
                    ("enabled".to_owned(), JsonValue::Bool(e.enabled)),
                ])
            })
            .collect();
        let root = JsonValue::Object(vec![("shortcuts".to_owned(), JsonValue::Array(items))]);
        to_json_string(&root)
    }

    pub fn trigger_for_key(&mut self, key: &str, now_ms: u64) -> Option<String> {
        let norm = key.trim().to_ascii_lowercase();
        if is_unbound_key(&norm) {
            return None;
        }
        let cmd = self
            .entries
            .iter()
            .find(|e| {
                e.enabled
                    && !is_unbound_key(&e.key)
                    && !e.command.trim().is_empty()
                    && e.key.eq_ignore_ascii_case(&norm)
            })?
            .command
            .clone();
        if let Some(&last) = self.last_trigger_ms.get(&norm)
            && now_ms.saturating_sub(last) < TRIGGER_COOLDOWN_MS
        {
            return None;
        }
        self.last_trigger_ms.insert(norm, now_ms);
        Some(cmd)
    }

    pub fn add_or_replace(&mut self, raw_key: &str, raw_command: &str) -> Result<KeyShortcut, String> {
        let key = normalize_key_name(raw_key)
            .ok_or_else(|| format!("Invalid key name: {raw_key}"))?;
        let command = format_command(raw_command);
        if command.is_empty() {
            return Err("Command cannot be empty.".to_owned());
        }
        let entry = KeyShortcut {
            key: key.clone(),
            command,
            enabled: true,
        };
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|e| e.key.eq_ignore_ascii_case(&key))
        {
            *existing = entry.clone();
        } else {
            self.entries.push(entry.clone());
        }
        self.dirty = true;
        Ok(entry)
    }

    fn find_index(&self, target: &str) -> Option<usize> {
        if let Ok(idx) = target.parse::<usize>()
            && idx >= 1
            && idx <= self.entries.len()
        {
            return Some(idx - 1);
        }
        let norm = normalize_key_name(target)?;
        self.entries
            .iter()
            .position(|e| e.key.eq_ignore_ascii_case(&norm))
    }

    pub fn remove_by_key_or_index(&mut self, target: &str) -> Option<KeyShortcut> {
        let idx = self.find_index(target)?;
        self.dirty = true;
        Some(self.entries.remove(idx))
    }

    pub fn toggle_by_key_or_index(&mut self, target: &str) -> Option<KeyShortcut> {
        let idx = self.find_index(target)?;
        let entry = self.entries.get_mut(idx)?;
        entry.enabled = !entry.enabled;
        self.dirty = true;
        Some(entry.clone())
    }

    pub fn clear(&mut self) -> usize {
        let count = self.entries.len();
        self.entries.clear();
        self.last_trigger_ms.clear();
        self.dirty = true;
        count
    }

    pub fn set_entry_key(&mut self, idx: usize, raw_key: &str) -> bool {
        let Some(entry) = self.entries.get_mut(idx) else {
            return false;
        };
        let key = if is_unbound_key(raw_key) {
            String::new()
        } else {
            let Some(norm) = normalize_key_name(raw_key) else {
                return false;
            };
            norm
        };
        entry.key = key;
        self.dirty = true;
        true
    }

    pub fn normalize_entry_command(&mut self, idx: usize) -> bool {
        let Some(entry) = self.entries.get_mut(idx) else {
            return false;
        };
        let formatted = format_command(&entry.command);
        if formatted != entry.command {
            entry.command = formatted;
            self.dirty = true;
            return true;
        }
        false
    }

    pub fn toggle_entry(&mut self, idx: usize) -> bool {
        let Some(entry) = self.entries.get_mut(idx) else {
            return false;
        };
        entry.enabled = !entry.enabled;
        self.dirty = true;
        true
    }

    pub fn remove_entry(&mut self, idx: usize) -> bool {
        if idx >= self.entries.len() {
            return false;
        }
        self.entries.remove(idx);
        self.dirty = true;
        true
    }

    pub fn add_empty_entry(&mut self) -> usize {
        self.entries.push(KeyShortcut {
            key: String::new(),
            command: "/".to_owned(),
            enabled: true,
        });
        self.dirty = true;
        self.entries.len() - 1
    }

    pub fn reset_defaults(&mut self) {
        self.entries = default_shortcuts();
        self.last_trigger_ms.clear();
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_dungeon_profile() {
        let st = KeyShortcutsState::default();
        assert_eq!(st.entries.len(), 6);
        assert_eq!(st.entries[0].key, "key.mouse.5");
        assert_eq!(st.entries[0].command, "/loadouts");
        assert_eq!(st.entries[3].key, "key.keyboard.comma");
        assert_eq!(st.entries[3].command, "/gfs superboom tnt 64");
    }

    #[test]
    fn key_normalization_and_display_labels() {
        assert_eq!(normalize_key_name("f"), Some("key.keyboard.f".to_owned()));
        assert_eq!(normalize_key_name(","), Some("key.keyboard.comma".to_owned()));
        assert_eq!(normalize_key_name("m5"), Some("key.mouse.5".to_owned()));
        assert_eq!(normalize_key_name("mouse4"), Some("key.mouse.4".to_owned()));
        assert_eq!(normalize_key_name("home"), Some("key.keyboard.home".to_owned()));
        assert_eq!(mouse_button_to_key_name(4), Some("key.mouse.5".to_owned()));
        assert_eq!(display_key_label("key.mouse.5"), "M5");
        assert_eq!(display_key_label("key.keyboard.comma"), ",");
    }

    #[test]
    fn trigger_respects_cooldown_and_enabled_flag() {
        let mut st = KeyShortcutsState::default();
        assert_eq!(
            st.trigger_for_key("key.keyboard.f", 1_000),
            Some("/gfs ender pearl 32".to_owned())
        );
        assert_eq!(st.trigger_for_key("key.keyboard.f", 1_200), None);
        assert_eq!(
            st.trigger_for_key("key.keyboard.f", 1_300),
            Some("/gfs ender pearl 32".to_owned())
        );
        let toggled = st.toggle_by_key_or_index("f").unwrap();
        assert!(!toggled.enabled);
        assert_eq!(st.trigger_for_key("key.keyboard.f", 2_000), None);
    }

    #[test]
    fn json_round_trip_and_crud() {
        let mut st = KeyShortcutsState::default();
        let added = st.add_or_replace("g", "dh").unwrap();
        assert_eq!(added.key, "key.keyboard.g");
        assert_eq!(added.command, "/dh");
        let raw = st.to_json();
        let mut loaded = KeyShortcutsState::default();
        loaded.load_from_json(&raw);
        assert_eq!(loaded.entries, st.entries);
        assert!(loaded.remove_by_key_or_index("g").is_some());
        assert_eq!(loaded.entries.len(), 6);
        assert_eq!(loaded.clear(), 6);
        loaded.reset_defaults();
        assert_eq!(loaded.entries.len(), 6);
    }

    #[test]
    fn index_editing_and_unbound_key_persistence() {
        assert!(is_unbound_key(""));
        assert!(is_unbound_key("key.keyboard.unknown"));
        assert_eq!(display_key_label("key.keyboard.unknown"), "NONE");

        let mut st = KeyShortcutsState::default();
        let idx = st.add_empty_entry();
        st.entries[idx].command = "warp dh".to_owned();
        assert!(st.normalize_entry_command(idx));
        assert_eq!(st.entries[idx].command, "/warp dh");
        assert!(st.set_entry_key(idx, "key.mouse.4"));
        assert_eq!(
            st.trigger_for_key("key.mouse.4", 500),
            Some("/warp dh".to_owned())
        );

        assert!(st.set_entry_key(idx, ""));
        assert_eq!(st.trigger_for_key("", 1_000), None);

        let raw = st.to_json();
        let mut reloaded = KeyShortcutsState::default();
        reloaded.load_from_json(&raw);
        assert_eq!(reloaded.entries.len(), st.entries.len());
        assert_eq!(reloaded.entries[idx].key, "");
        assert_eq!(reloaded.entries[idx].command, "/warp dh");

        assert!(reloaded.toggle_entry(idx));
        assert!(!reloaded.entries[idx].enabled);
        assert!(reloaded.remove_entry(idx));
        assert_eq!(reloaded.entries.len(), 6);
    }
}
