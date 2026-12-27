//! #19 Enigma Souls — Rift Enigma Soul markers with persistence (`EnigmaSouls.kt`).

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::repo::parse_sh_vec;
use crate::core::text::clean_hypixel_text;
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::BTreeSet;

const ENIGMA_FOUND_PATH: &str = "feet/enigma-souls.json";

#[derive(Debug, Clone, PartialEq)]
pub struct EnigmaSoul {
    pub name: String,
    pub pos: [f64; 3],
    pub obtain: String,
}

pub fn parse_enigma_souls(json: &JsonValue) -> Vec<EnigmaSoul> {
    let mut out = Vec::new();
    let Some(areas) = json.get("areas").and_then(JsonValue::as_object) else {
        return out;
    };
    for (_, list) in areas {
        let Some(arr) = list.as_array() else {
            continue;
        };
        for item in arr {
            let Some(name) = item.get("name").and_then(JsonValue::as_str) else {
                continue;
            };
            let Some(pos) = item
                .get("position")
                .and_then(JsonValue::as_str)
                .and_then(parse_sh_vec)
            else {
                continue;
            };
            let obtain = item
                .get("obtain")
                .and_then(JsonValue::as_str)
                .unwrap_or("")
                .to_owned();
            out.push(EnigmaSoul {
                name: name.to_owned(),
                pos,
                obtain,
            });
        }
    }
    out
}

pub fn is_enigma_unlock_chat(raw: &str) -> bool {
    let clean = clean_hypixel_text(raw);
    clean.contains("SOUL! You unlocked an Enigma Soul!")
        || clean.contains("You have found an Enigma Soul!")
}

#[derive(Debug, Default)]
pub struct EnigmaSoulsState {
    pub souls: Vec<EnigmaSoul>,
    pub found: BTreeSet<String>,
    pub loaded: bool,
    pub dirty: bool,
}

impl EnigmaSoulsState {
    pub fn load_found(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = ConfigPath::new(ENIGMA_FOUND_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(JsonValue::Array(arr)) = parse_json(text)
        {
            for item in arr {
                if let Some(s) = item.as_str() {
                    self.found.insert(s.to_owned());
                }
            }
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded || !self.dirty {
            return;
        }
        if let Ok(path) = ConfigPath::new(ENIGMA_FOUND_PATH) {
            let arr = JsonValue::Array(
                self.found
                    .iter()
                    .map(|s| JsonValue::String(s.clone()))
                    .collect(),
            );
            let _ = files.write(&path, to_json_string(&arr).as_bytes());
        }
        self.dirty = false;
    }

    pub fn load_repo(&mut self, json: &JsonValue) {
        if self.souls.is_empty() {
            self.souls = parse_enigma_souls(json);
        }
    }

    pub fn mark_nearest(&mut self, player_pos: [f64; 3]) -> Option<String> {
        let nearest = self
            .souls
            .iter()
            .filter(|s| !self.found.contains(&s.name))
            .min_by(|a, b| dist_sq(a.pos, player_pos).total_cmp(&dist_sq(b.pos, player_pos)))?;
        let name = nearest.name.clone();
        self.found.insert(name.clone());
        self.dirty = true;
        Some(name)
    }

    pub fn reset_found(&mut self) {
        self.found.clear();
        self.dirty = true;
    }

    pub fn visible_souls(&self, player_pos: [f64; 3], max_dist: f64) -> Vec<(&EnigmaSoul, f64)> {
        let max_sq = max_dist * max_dist;
        self.souls
            .iter()
            .filter(|s| !self.found.contains(&s.name))
            .filter_map(|s| {
                let d_sq = dist_sq(s.pos, player_pos);
                (d_sq <= max_sq).then(|| (s, d_sq.sqrt()))
            })
            .collect()
    }
}

fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_enigma_souls_and_marks_nearest() {
        let sample = r#"{
            "areas": {
                "Wyld Woods": [
                    {"name": "Alpha", "position": "10:70:10", "obtain": "Click"},
                    {"name": "Beta", "position": "30:70:10", "obtain": "Break"}
                ]
            }
        }"#;
        let json = parse_json(sample).expect("valid json");
        let mut st = EnigmaSoulsState::default();
        st.load_repo(&json);
        assert_eq!(st.souls.len(), 2);
        assert_eq!(st.mark_nearest([11.0, 70.0, 10.0]), Some("Alpha".into()));
        assert_eq!(st.visible_souls([10.0, 70.0, 10.0], 50.0).len(), 1);
        assert!(is_enigma_unlock_chat("§5SOUL! You unlocked an Enigma Soul!"));
        st.reset_found();
        assert_eq!(st.visible_souls([10.0, 70.0, 10.0], 50.0).len(), 2);
    }
}
