use crate::core::json::{JsonValue, parse_json, to_json_string};

pub const SOUND_MANAGER_FILE: &str = "feet/sound-manager.json";

pub const ARROW_REPLACE_OPTIONS: &[&str] = &[
    "Default",
    "Orb Pickup",
    "Note Pling",
    "Note Hat",
    "Level Up",
    "Anvil Land",
];

pub const HYPE_REPLACE_OPTIONS: &[&str] = &[
    "Default",
    "Mute",
    "Note Hat",
    "Orb Pickup",
    "Wood Click",
];

#[derive(Debug, Clone, PartialEq)]
pub struct SoundRule {
    pub id: String,
    pub volume: f32,
    pub pitch: Option<f32>,
    pub replace_with: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SoundManagerPresetFlags {
    pub mute_explosions: bool,
    pub mute_enderman: bool,
    pub mute_wither: bool,
    pub mute_ghast_blaze: bool,
    pub mute_thunder: bool,
    pub mute_hurt: bool,
    pub arrow_replace: usize,
    pub hype_replace: usize,
    pub log_sounds: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SoundDecision {
    Keep,
    Mute,
    Modify {
        identifier: Option<String>,
        volume_mul: f32,
        pitch_override: Option<f32>,
    },
}

pub fn normalize_sound_id(raw: &str) -> String {
    let lower = raw.trim().to_ascii_lowercase();
    if lower.is_empty() || lower.contains(':') {
        lower
    } else {
        format!("minecraft:{lower}")
    }
}

fn clamp_volume(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 2.0)
    } else {
        1.0
    }
}

fn clamp_pitch(p: f32) -> Option<f32> {
    p.is_finite().then(|| p.clamp(0.5, 2.0))
}

pub fn arrow_replacement_id(choice: usize) -> Option<&'static str> {
    match choice {
        1 => Some("minecraft:entity.experience_orb.pickup"),
        2 => Some("minecraft:block.note_block.pling"),
        3 => Some("minecraft:block.note_block.hat"),
        4 => Some("minecraft:entity.player.levelup"),
        5 => Some("minecraft:block.anvil.land"),
        _ => None,
    }
}

pub fn hype_replacement_id(choice: usize) -> Option<&'static str> {
    match choice {
        2 => Some("minecraft:block.note_block.hat"),
        3 => Some("minecraft:entity.experience_orb.pickup"),
        4 => Some("minecraft:block.wooden_button.click_on"),
        _ => None,
    }
}

pub fn evaluate_sound(
    presets: &SoundManagerPresetFlags,
    rules: &[SoundRule],
    id: &str,
) -> SoundDecision {
    let norm = normalize_sound_id(id);
    if norm.is_empty() {
        return SoundDecision::Keep;
    }
    if let Some(rule) = rules.iter().find(|r| r.id == norm) {
        let vol = clamp_volume(rule.volume);
        if vol <= 0.001 {
            return SoundDecision::Mute;
        }
        let pitch = rule.pitch.and_then(clamp_pitch);
        if (vol - 1.0).abs() > 0.001 || pitch.is_some() || rule.replace_with.is_some() {
            return SoundDecision::Modify {
                identifier: rule.replace_with.clone(),
                volume_mul: vol,
                pitch_override: pitch,
            };
        }
        return SoundDecision::Keep;
    }

    if norm == "minecraft:entity.arrow.hit_player"
        && let Some(rep) = arrow_replacement_id(presets.arrow_replace)
    {
        return SoundDecision::Modify {
            identifier: Some(rep.to_owned()),
            volume_mul: 1.0,
            pitch_override: None,
        };
    }

    if norm == "minecraft:entity.generic.explode" {
        if presets.hype_replace == 1 {
            return SoundDecision::Mute;
        }
        if let Some(rep) = hype_replacement_id(presets.hype_replace) {
            return SoundDecision::Modify {
                identifier: Some(rep.to_owned()),
                volume_mul: 1.0,
                pitch_override: None,
            };
        }
        if presets.mute_explosions {
            return SoundDecision::Mute;
        }
    }

    if presets.mute_enderman
        && matches!(
            norm.as_str(),
            "minecraft:entity.enderman.teleport"
                | "minecraft:entity.enderman.scream"
                | "minecraft:entity.enderman.stare"
                | "minecraft:entity.enderman.hurt"
        )
    {
        return SoundDecision::Mute;
    }

    if presets.mute_wither
        && matches!(
            norm.as_str(),
            "minecraft:entity.wither.shoot"
                | "minecraft:entity.wither.ambient"
                | "minecraft:entity.wither.hurt"
                | "minecraft:entity.wither.death"
                | "minecraft:entity.wither.spawn"
        )
    {
        return SoundDecision::Mute;
    }

    if presets.mute_ghast_blaze
        && (norm.starts_with("minecraft:entity.ghast.")
            || norm.starts_with("minecraft:entity.blaze."))
    {
        return SoundDecision::Mute;
    }

    if presets.mute_thunder
        && matches!(
            norm.as_str(),
            "minecraft:entity.lightning_bolt.thunder" | "minecraft:entity.lightning_bolt.impact"
        )
    {
        return SoundDecision::Mute;
    }

    if presets.mute_hurt && norm == "minecraft:entity.player.hurt" {
        return SoundDecision::Mute;
    }

    SoundDecision::Keep
}

#[derive(Debug, Clone, Default)]
pub struct SoundManagerState {
    pub rules: Vec<SoundRule>,
    pub log_sounds: bool,
    pub loaded: bool,
    pub dirty: bool,
}

impl SoundManagerState {
    pub fn load_from_json(&mut self, raw: &str) {
        self.rules.clear();
        self.log_sounds = false;
        self.loaded = true;
        self.dirty = false;
        let Ok(root) = parse_json(raw) else {
            return;
        };
        if let Some(flag) = root.get("log_sounds").and_then(JsonValue::as_bool) {
            self.log_sounds = flag;
        }
        if let Some(arr) = root.get("rules").and_then(JsonValue::as_array) {
            for item in arr {
                let Some(raw_id) = item.get("id").and_then(JsonValue::as_str) else {
                    continue;
                };
                let id = normalize_sound_id(raw_id);
                if id.is_empty() {
                    continue;
                }
                let volume = item
                    .get("volume")
                    .and_then(JsonValue::as_f64)
                    .map_or(1.0, |v| clamp_volume(v as f32));
                let pitch = item
                    .get("pitch")
                    .and_then(JsonValue::as_f64)
                    .and_then(|p| clamp_pitch(p as f32));
                let replace_with = item
                    .get("replace_with")
                    .and_then(JsonValue::as_str)
                    .map(normalize_sound_id)
                    .filter(|s| !s.is_empty());
                self.rules.push(SoundRule {
                    id,
                    volume,
                    pitch,
                    replace_with,
                });
            }
        }
    }

    pub fn to_json(&self) -> String {
        let rules: Vec<JsonValue> = self
            .rules
            .iter()
            .map(|r| {
                let mut pairs = vec![
                    ("id".to_owned(), JsonValue::String(r.id.clone())),
                    ("volume".to_owned(), JsonValue::Number(f64::from(r.volume))),
                ];
                if let Some(p) = r.pitch {
                    pairs.push(("pitch".to_owned(), JsonValue::Number(f64::from(p))));
                }
                if let Some(rep) = &r.replace_with {
                    pairs.push(("replace_with".to_owned(), JsonValue::String(rep.clone())));
                }
                JsonValue::Object(pairs)
            })
            .collect();
        let root = vec![
            ("log_sounds".to_owned(), JsonValue::Bool(self.log_sounds)),
            ("rules".to_owned(), JsonValue::Array(rules)),
        ];
        to_json_string(&JsonValue::Object(root))
    }

    fn upsert(&mut self, rule: SoundRule) {
        if let Some(existing) = self.rules.iter_mut().find(|r| r.id == rule.id) {
            *existing = rule;
        } else {
            self.rules.push(rule);
        }
        self.dirty = true;
    }

    pub fn set_mute(&mut self, id: &str) -> Option<String> {
        let norm = normalize_sound_id(id);
        if norm.is_empty() {
            return None;
        }
        self.upsert(SoundRule {
            id: norm.clone(),
            volume: 0.0,
            pitch: None,
            replace_with: None,
        });
        Some(norm)
    }

    pub fn set_volume(&mut self, id: &str, percent: i32) -> Option<(String, i32)> {
        let norm = normalize_sound_id(id);
        if norm.is_empty() {
            return None;
        }
        let pct = percent.clamp(0, 200);
        let vol = pct as f32 / 100.0;
        let (pitch, replace_with) = self
            .rules
            .iter()
            .find(|r| r.id == norm)
            .map(|r| (r.pitch, r.replace_with.clone()))
            .unwrap_or((None, None));
        self.upsert(SoundRule {
            id: norm.clone(),
            volume: vol,
            pitch,
            replace_with,
        });
        Some((norm, pct))
    }

    pub fn set_replace(
        &mut self,
        id: &str,
        replacement: &str,
        pitch: Option<f32>,
    ) -> Option<(String, String)> {
        let norm = normalize_sound_id(id);
        let rep = normalize_sound_id(replacement);
        if norm.is_empty() || rep.is_empty() {
            return None;
        }
        self.upsert(SoundRule {
            id: norm.clone(),
            volume: 1.0,
            pitch: pitch.and_then(clamp_pitch),
            replace_with: Some(rep.clone()),
        });
        Some((norm, rep))
    }

    pub fn remove(&mut self, id: &str) -> bool {
        let norm = normalize_sound_id(id);
        let before = self.rules.len();
        self.rules.retain(|r| r.id != norm);
        let removed = self.rules.len() != before;
        if removed {
            self.dirty = true;
        }
        removed
    }

    pub fn clear(&mut self) -> usize {
        let count = self.rules.len();
        self.rules.clear();
        if count > 0 {
            self.dirty = true;
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_ids_and_custom_rules_override_presets() {
        assert_eq!(
            normalize_sound_id("Entity.Generic.Explode"),
            "minecraft:entity.generic.explode"
        );
        assert_eq!(
            normalize_sound_id("custom:ping"),
            "custom:ping"
        );

        let presets = SoundManagerPresetFlags {
            mute_explosions: true,
            arrow_replace: 1,
            hype_replace: 0,
            ..SoundManagerPresetFlags::default()
        };
        assert_eq!(
            evaluate_sound(&presets, &[], "entity.generic.explode"),
            SoundDecision::Mute
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.arrow.hit_player"),
            SoundDecision::Modify {
                identifier: Some("minecraft:entity.experience_orb.pickup".to_owned()),
                volume_mul: 1.0,
                pitch_override: None,
            }
        );

        let rules = vec![SoundRule {
            id: "minecraft:entity.generic.explode".to_owned(),
            volume: 0.5,
            pitch: Some(1.5),
            replace_with: Some("minecraft:block.note_block.hat".to_owned()),
        }];
        assert_eq!(
            evaluate_sound(&presets, &rules, "entity.generic.explode"),
            SoundDecision::Modify {
                identifier: Some("minecraft:block.note_block.hat".to_owned()),
                volume_mul: 0.5,
                pitch_override: Some(1.5),
            }
        );
    }

    #[test]
    fn hype_replace_and_preset_mutes_work() {
        let presets = SoundManagerPresetFlags {
            mute_explosions: true,
            hype_replace: 2,
            mute_enderman: true,
            mute_wither: true,
            mute_ghast_blaze: true,
            mute_thunder: true,
            mute_hurt: true,
            ..SoundManagerPresetFlags::default()
        };
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.generic.explode"),
            SoundDecision::Modify {
                identifier: Some("minecraft:block.note_block.hat".to_owned()),
                volume_mul: 1.0,
                pitch_override: None,
            }
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.enderman.teleport"),
            SoundDecision::Mute
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.wither.shoot"),
            SoundDecision::Mute
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.blaze.ambient"),
            SoundDecision::Mute
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.lightning_bolt.thunder"),
            SoundDecision::Mute
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:entity.player.hurt"),
            SoundDecision::Mute
        );
        assert_eq!(
            evaluate_sound(&presets, &[], "minecraft:block.stone.break"),
            SoundDecision::Keep
        );
    }

    #[test]
    fn state_crud_and_json_round_trip() {
        let mut st = SoundManagerState::default();
        assert_eq!(
            st.set_mute("entity.enderman.teleport"),
            Some("minecraft:entity.enderman.teleport".to_owned())
        );
        assert_eq!(
            st.set_volume("entity.generic.explode", 350),
            Some(("minecraft:entity.generic.explode".to_owned(), 200))
        );
        assert_eq!(
            st.set_replace("entity.arrow.hit_player", "block.note_block.pling", Some(9.0)),
            Some((
                "minecraft:entity.arrow.hit_player".to_owned(),
                "minecraft:block.note_block.pling".to_owned()
            ))
        );
        st.log_sounds = true;
        let json = st.to_json();

        let mut loaded = SoundManagerState::default();
        loaded.load_from_json(&json);
        assert!(loaded.loaded);
        assert!(!loaded.dirty);
        assert!(loaded.log_sounds);
        assert_eq!(loaded.rules.len(), 3);
        assert_eq!(loaded.rules[0].volume, 0.0);
        assert_eq!(loaded.rules[1].volume, 2.0);
        assert_eq!(loaded.rules[2].pitch, Some(2.0));

        assert!(loaded.remove("entity.enderman.teleport"));
        assert!(!loaded.remove("entity.enderman.teleport"));
        assert_eq!(loaded.clear(), 2);
    }
}
