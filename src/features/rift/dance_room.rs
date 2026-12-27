//! #18 Dance Room Helper — Mirrorverse Dance Room move queue & countdown (`DanceRoomHelper.kt`).

use crate::core::json::JsonValue;

pub fn in_dance_room(pos: [f64; 3]) -> bool {
    pos[0] >= -267.0
        && pos[0] <= -260.0
        && pos[1] >= 32.0
        && pos[1] <= 40.0
        && pos[2] >= -110.0
        && pos[2] <= -102.0
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DanceSoundEvent {
    Success,
    Failure,
}

pub fn classify_dance_sound(id: &str, pitch: f32, volume: f32) -> Option<DanceSoundEvent> {
    let path = id.strip_prefix("minecraft:").unwrap_or(id);
    if path == "block.note_block.bass"
        && ((pitch - 0.698_412_7).abs() < 1e-3 || (pitch - 0.523_809_55).abs() < 1e-3)
        && (volume - 1.0).abs() < 1e-3
    {
        return Some(DanceSoundEvent::Success);
    }
    if (path == "entity.player.burp" && (volume - 0.8).abs() < 1e-3)
        || (path == "entity.player.levelup"
            && (pitch - 1.841_269_9).abs() < 1e-3
            && (volume - 1.0).abs() < 1e-3)
    {
        return Some(DanceSoundEvent::Failure);
    }
    None
}

#[derive(Debug, Default)]
pub struct DanceRoomState {
    pub instructions: Vec<String>,
    pub in_room: bool,
    pub index: usize,
    pub countdown_ticks: u32,
}

impl DanceRoomState {
    pub fn reset_level(&mut self) {
        self.in_room = false;
        self.index = 0;
        self.countdown_ticks = 0;
    }

    pub fn load_from_repo(&mut self, json: &JsonValue) {
        if let Some(arr) = json.get("instructions").and_then(JsonValue::as_array) {
            self.instructions = arr
                .iter()
                .filter_map(|v| v.as_str().map(str::to_owned))
                .collect();
        }
    }

    pub fn on_sound(&mut self, ev: DanceSoundEvent) {
        if !self.in_room {
            return;
        }
        match ev {
            DanceSoundEvent::Success => {
                self.index = self.index.saturating_add(1);
                self.countdown_ticks = 20;
            }
            DanceSoundEvent::Failure => {
                self.index = 0;
                self.countdown_ticks = 0;
            }
        }
    }

    pub fn on_tick(&mut self, in_rift: bool, player_pos: Option<[f64; 3]>) {
        self.in_room = in_rift && player_pos.is_some_and(in_dance_room);
        if !self.in_room {
            self.index = 0;
            self.countdown_ticks = 0;
        } else if self.countdown_ticks > 0 {
            self.countdown_ticks -= 1;
        }
    }

    pub fn hud_lines(&self, lines_to_show: usize) -> Vec<String> {
        if !self.in_room {
            return Vec::new();
        }
        if self.instructions.is_empty() {
            return vec!["Dance Room moves loading (SkyHanni-REPO)...".to_owned()];
        }
        let cd = if self.countdown_ticks == 0 {
            String::new()
        } else {
            let ms = self.countdown_ticks * 50;
            format!(" {}:{:03}", ms / 1000, ms % 1000)
        };
        let mut out = Vec::new();
        let i = self.index;
        for (idx, line) in self.instructions.iter().enumerate() {
            if idx == i {
                out.push(format!("Now: {line}{cd}"));
            } else if idx == i + 1 {
                out.push(format!("Next: {line}"));
            } else if idx >= i + 2 && idx <= i + lines_to_show {
                out.push(format!("Later: {line}"));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::json::parse_json;

    #[test]
    fn checks_room_bounds_and_sounds() {
        assert!(in_dance_room([-263.5, 35.0, -106.0]));
        assert!(!in_dance_room([0.0, 64.0, 0.0]));

        assert_eq!(
            classify_dance_sound("minecraft:block.note_block.bass", 0.698_412_7, 1.0),
            Some(DanceSoundEvent::Success)
        );
        assert_eq!(
            classify_dance_sound("entity.player.burp", 1.0, 0.8),
            Some(DanceSoundEvent::Failure)
        );
        assert_eq!(
            classify_dance_sound("minecraft:block.note_block.pling", 1.0, 1.0),
            None
        );
    }

    #[test]
    fn advances_countdown_and_formats_hud() {
        let mut st = DanceRoomState::default();
        let json = parse_json(r#"{"instructions":["Move","Sneak","Jump","Punch"]}"#)
            .expect("valid json");
        st.load_from_repo(&json);
        st.on_tick(true, Some([-263.5, 35.0, -106.0]));
        st.on_sound(DanceSoundEvent::Success);
        assert_eq!(st.index, 1);
        assert_eq!(st.countdown_ticks, 20);
        let lines = st.hud_lines(2);
        assert_eq!(lines[0], "Now: Sneak 1:000");
        assert_eq!(lines[1], "Next: Jump");
        assert_eq!(lines[2], "Later: Punch");

        st.on_sound(DanceSoundEvent::Failure);
        assert_eq!(st.index, 0);
        assert_eq!(st.countdown_ticks, 0);
    }
}
