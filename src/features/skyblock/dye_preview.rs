use crate::core::hud::point_in_rect;
use crate::core::json::{JsonValue, parse_json, to_json_string};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::HashMap;

pub const DYES_URL: &str =
    "https://raw.githubusercontent.com/meowdding/meowdding-repo/master/repo/skyocean/dyes.json";
const DYES_CACHE_PATH: &str = "feet/repo/skyocean_dyes.json";
const SAVED_DYES_PATH: &str = "feet/armor-dyes.json";

pub fn is_dyeable_item(item_id: &str) -> bool {
    let bare = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    matches!(
        bare,
        "leather_helmet"
            | "leather_chestplate"
            | "leather_leggings"
            | "leather_boots"
            | "leather_horse_armor"
            | "wolf_armor"
    )
}

pub fn armor_slot_for_item(item_id: &str) -> Option<usize> {
    let bare = item_id.strip_prefix("minecraft:").unwrap_or(item_id);
    match bare {
        "leather_helmet" => Some(0),
        "leather_chestplate" => Some(1),
        "leather_leggings" => Some(2),
        "leather_boots" => Some(3),
        _ => None,
    }
}

pub fn rgb_to_abgr(rgb: u32) -> u32 {
    let (r, g, b) = ((rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255);
    0xFF00_0000 | (b << 16) | (g << 8) | r
}

pub fn item_save_key(uuid: Option<&str>, sb_id: Option<&str>, mc_item: Option<&str>) -> Option<String> {
    if let Some(u) = uuid.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(u.to_owned());
    }
    if let Some(id) = sb_id.map(str::trim).filter(|s| !s.is_empty()) {
        return Some(format!("id:{id}"));
    }
    mc_item
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|m| format!("mc:{m}"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DyeEntry {
    pub id: String,
    pub name: String,
    pub frames: Vec<u32>,
}

impl DyeEntry {
    pub fn color_at(&self, now_ms: u64) -> u32 {
        if self.frames.is_empty() {
            return 0xFFFF_FFFF;
        }
        let idx = ((now_ms / 100) as usize) % self.frames.len();
        0xFF00_0000 | (self.frames[idx] & 0x00FF_FFFF)
    }

    pub fn is_animated(&self) -> bool {
        self.frames.len() > 1
    }
}

pub fn color_from_frames(frames: &[u32], now_ms: u64) -> Option<i32> {
    if frames.is_empty() {
        return None;
    }
    let idx = ((now_ms / 100) as usize) % frames.len();
    Some((frames[idx] & 0x00FF_FFFF) as i32)
}

fn parse_hex_color(raw: &str) -> Option<u32> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    u32::from_str_radix(hex, 16).ok().map(|c| c & 0x00FF_FFFF)
}

fn format_dye_name(id: &str) -> String {
    let base = id
        .strip_prefix("DYE_")
        .unwrap_or(id)
        .strip_suffix("_DYE")
        .unwrap_or(id);
    let nice: Vec<String> = base
        .split('_')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(f) => format!("{}{}", f.to_ascii_uppercase(), chars.as_str().to_ascii_lowercase()),
                None => String::new(),
            }
        })
        .collect();
    format!("{} Dye", nice.join(" "))
}

pub fn parse_dyes_json(json: &JsonValue) -> Vec<DyeEntry> {
    let mut out = Vec::new();
    if let Some(static_obj) = json.get("static").and_then(JsonValue::as_object) {
        for (id, v) in static_obj {
            if let Some(s) = v.as_str()
                && let Some(rgb) = parse_hex_color(s)
            {
                out.push(DyeEntry {
                    name: format_dye_name(id),
                    id: id.clone(),
                    frames: vec![rgb],
                });
            }
        }
    }
    if let Some(anim_obj) = json.get("animated").and_then(JsonValue::as_object) {
        for (id, v) in anim_obj {
            if id.starts_with("FAIRY_") {
                continue;
            }
            if let Some(arr) = v.as_array() {
                let frames: Vec<u32> = arr
                    .iter()
                    .filter_map(|elem| elem.as_str().and_then(parse_hex_color))
                    .collect();
                if !frames.is_empty() {
                    out.push(DyeEntry {
                        name: format_dye_name(id),
                        id: id.clone(),
                        frames,
                    });
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

#[derive(Debug, Default)]
pub struct DyePreviewState {
    pub dyes: Vec<DyeEntry>,
    pub saved: HashMap<String, String>,
    pub selected_slot: usize,
    pub apply_all: bool,
    pub preview_picks: [Option<String>; 4],
    pub worn_keys: [Option<String>; 4],
    pub search: String,
    pub search_focused: bool,
    pub scroll: usize,
    pub dyes_requested: bool,
    pub loaded: bool,
    pub dirty: bool,
}

impl DyePreviewState {
    pub fn open_with_worn(&mut self, worn_keys: [Option<String>; 4]) {
        self.worn_keys = worn_keys;
        for slot in 0..4 {
            self.preview_picks[slot] = self.worn_keys[slot]
                .as_deref()
                .and_then(|k| self.saved.get(k).cloned());
        }
        self.search_focused = false;
        self.scroll = 0;
    }

    pub fn commit_picks_to_saved(&mut self) -> bool {
        let mut changed = false;
        for slot in 0..4 {
            let Some(key) = self.worn_keys[slot].clone() else {
                continue;
            };
            match self.preview_picks[slot].clone() {
                Some(dye_id) => {
                    if self.saved.get(&key).map(String::as_str) != Some(dye_id.as_str()) {
                        self.saved.insert(key, dye_id);
                        changed = true;
                    }
                }
                None => {
                    if self.saved.remove(&key).is_some() {
                        changed = true;
                    }
                }
            }
        }
        if changed {
            self.dirty = true;
        }
        changed
    }

    pub fn load(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = ConfigPath::new(SAVED_DYES_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(JsonValue::Object(obj)) = parse_json(text)
        {
            for (k, v) in obj {
                if let Some(dye_id) = v.get("dye").and_then(JsonValue::as_str) {
                    self.saved.insert(k, dye_id.to_owned());
                }
            }
        }
        if self.dyes.is_empty()
            && let Ok(path) = ConfigPath::new(DYES_CACHE_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(json) = parse_json(text)
        {
            self.dyes = parse_dyes_json(&json);
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded || !self.dirty {
            return;
        }
        if let Ok(path) = ConfigPath::new(SAVED_DYES_PATH) {
            let entries: Vec<(String, JsonValue)> = self
                .saved
                .iter()
                .map(|(k, d)| {
                    (
                        k.clone(),
                        JsonValue::Object(vec![("dye".into(), JsonValue::String(d.clone()))]),
                    )
                })
                .collect();
            let _ = files.write(
                &path,
                to_json_string(&JsonValue::Object(entries)).as_bytes(),
            );
        }
        self.dirty = false;
    }

    pub fn on_dyes_http(&mut self, body: &[u8], files: &dyn ConfigFiles) -> bool {
        let Ok(text) = std::str::from_utf8(body) else {
            return false;
        };
        let Ok(json) = parse_json(text) else {
            return false;
        };
        let parsed = parse_dyes_json(&json);
        if parsed.is_empty() {
            return false;
        }
        if let Ok(path) = ConfigPath::new(DYES_CACHE_PATH) {
            let _ = files.write(&path, body);
        }
        self.dyes = parsed;
        true
    }

    pub fn filtered_dyes(&self) -> Vec<&DyeEntry> {
        let q = self.search.trim().to_ascii_lowercase();
        if q.is_empty() {
            return self.dyes.iter().collect();
        }
        self.dyes
            .iter()
            .filter(|d| {
                d.name.to_ascii_lowercase().contains(&q) || d.id.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn dye_by_id(&self, id: &str) -> Option<&DyeEntry> {
        self.dyes.iter().find(|d| d.id == id)
    }

    pub fn panel_layout(screen: [f32; 2]) -> DyeLayout {
        let w = (screen[0] - 32.0).clamp(320.0, 560.0).min(screen[0].max(1.0));
        let h = (screen[1] - 32.0).clamp(220.0, 340.0).min(screen[1].max(1.0));
        let x = ((screen[0] - w) * 0.5).max(0.0);
        let y = ((screen[1] - h) * 0.5).max(0.0);
        let left_w = 136.0_f32.min((w * 0.36).max(110.0));
        let left_panel = [x + 8.0, y + 26.0, left_w, (h - 34.0).max(60.0)];
        let player_box = [
            left_panel[0] + 30.0,
            left_panel[1] + 6.0,
            left_panel[0] + left_panel[2] - 6.0,
            left_panel[1] + 102.0,
        ];
        let clear_btn = [
            left_panel[0] + 6.0,
            left_panel[1] + left_panel[3] - 20.0,
            (left_panel[2] - 12.0).max(40.0),
            16.0,
        ];
        let apply_all_btn = [
            left_panel[0] + 6.0,
            clear_btn[1] - 20.0,
            (left_panel[2] - 12.0).max(40.0),
            16.0,
        ];
        let right_x = left_panel[0] + left_panel[2] + 8.0;
        let right_w = (x + w - 8.0 - right_x).max(80.0);
        let close_btn = [x + w - 26.0, y + 5.0, 18.0, 16.0];
        let search_box = [right_x, y + 26.0, right_w, 18.0];
        let grid = [
            right_x,
            y + 50.0,
            right_w,
            (y + h - 10.0 - (y + 50.0)).max(40.0),
        ];
        DyeLayout {
            panel: [x, y, w, h],
            left_panel,
            player_box,
            apply_all_btn,
            close_btn,
            clear_btn,
            search_box,
            grid,
        }
    }

    pub fn slot_tab_rect(layout: &DyeLayout, slot: usize) -> [f32; 4] {
        [
            layout.left_panel[0] + 6.0,
            layout.left_panel[1] + 6.0 + slot as f32 * 24.0,
            20.0,
            20.0,
        ]
    }

    pub fn on_mouse_down(&mut self, screen: [f32; 2], mouse: [f32; 2], button: i32) -> DyeUiAction {
        if button != 0 && button != 1 {
            return DyeUiAction::None;
        }
        let layout = Self::panel_layout(screen);
        if button == 0 && point_in_rect(mouse, layout.close_btn) {
            return DyeUiAction::Close;
        }
        if button == 0 && point_in_rect(mouse, layout.apply_all_btn) {
            self.apply_all = !self.apply_all;
            self.search_focused = false;
            return DyeUiAction::None;
        }
        if button == 0 && point_in_rect(mouse, layout.clear_btn) {
            if self.apply_all {
                self.preview_picks = [None, None, None, None];
            } else {
                self.preview_picks[self.selected_slot] = None;
            }
            self.search_focused = false;
            return DyeUiAction::Picked;
        }
        if point_in_rect(mouse, layout.search_box) {
            if button == 1 {
                self.search.clear();
                self.scroll = 0;
                self.search_focused = false;
            } else {
                self.search_focused = true;
            }
            return DyeUiAction::None;
        }
        self.search_focused = false;
        for slot in 0..4 {
            if point_in_rect(mouse, Self::slot_tab_rect(&layout, slot)) {
                if button == 1 {
                    self.preview_picks[slot] = None;
                    return DyeUiAction::Picked;
                }
                self.selected_slot = slot;
                self.apply_all = false;
                return DyeUiAction::None;
            }
        }
        if button == 0 && point_in_rect(mouse, layout.grid) {
            let cols = ((layout.grid[2] / 92.0).floor() as usize).max(1);
            let col_w = layout.grid[2] / cols as f32;
            let row_h = 22.0;
            let col = ((mouse[0] - layout.grid[0]) / col_w) as usize;
            let row = ((mouse[1] - layout.grid[1]) / row_h) as usize;
            let idx = (self.scroll + row) * cols + col;
            let picked = self.filtered_dyes().get(idx).map(|d| d.id.clone());
            if let Some(dye_id) = picked {
                if self.apply_all {
                    for pick in &mut self.preview_picks {
                        *pick = Some(dye_id.clone());
                    }
                } else {
                    self.preview_picks[self.selected_slot] = Some(dye_id);
                }
                return DyeUiAction::Picked;
            }
        }
        DyeUiAction::None
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DyeLayout {
    pub panel: [f32; 4],
    pub left_panel: [f32; 4],
    pub player_box: [f32; 4],
    pub apply_all_btn: [f32; 4],
    pub close_btn: [f32; 4],
    pub clear_btn: [f32; 4],
    pub search_box: [f32; 4],
    pub grid: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DyeUiAction {
    None,
    Picked,
    Close,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_static_and_animated_dyes_excluding_fairy() {
        let raw = r##"{
            "static": {"DYE_CARMINE": "#A3222E"},
            "animated": {
                "DYE_WARDEN": ["#112233", "#445566"],
                "FAIRY_1": ["#FFFFFF"]
            }
        }"##;
        let json = parse_json(raw).expect("valid json");
        let list = parse_dyes_json(&json);
        assert_eq!(list.len(), 2);
        let warden = list.iter().find(|d| d.id == "DYE_WARDEN").unwrap();
        assert!(warden.is_animated());
        assert_eq!(warden.color_at(0), 0xFF11_2233);
        assert_eq!(warden.color_at(100), 0xFF44_5566);
    }

    #[test]
    fn handles_slot_tabs_clear_and_swatch_selection() {
        let mut st = DyePreviewState::default();
        st.dyes.push(DyeEntry {
            id: "DYE_AQUA".into(),
            name: "Aqua Dye".into(),
            frames: vec![0x00FFFF],
        });
        let layout = DyePreviewState::panel_layout([640.0, 360.0]);
        let tab2 = DyePreviewState::slot_tab_rect(&layout, 2);
        st.on_mouse_down([640.0, 360.0], [tab2[0] + 4.0, tab2[1] + 4.0], 0);
        assert_eq!(st.selected_slot, 2);

        let act = st.on_mouse_down(
            [640.0, 360.0],
            [layout.grid[0] + 10.0, layout.grid[1] + 10.0],
            0,
        );
        assert_eq!(act, DyeUiAction::Picked);
        assert_eq!(st.preview_picks[2].as_deref(), Some("DYE_AQUA"));

        let clr = st.on_mouse_down(
            [640.0, 360.0],
            [layout.clear_btn[0] + 5.0, layout.clear_btn[1] + 5.0],
            0,
        );
        assert_eq!(clr, DyeUiAction::Picked);
        assert_eq!(st.preview_picks[2], None);

        st.on_mouse_down(
            [640.0, 360.0],
            [layout.apply_all_btn[0] + 5.0, layout.apply_all_btn[1] + 5.0],
            0,
        );
        assert!(st.apply_all);
        let all_act = st.on_mouse_down(
            [640.0, 360.0],
            [layout.grid[0] + 10.0, layout.grid[1] + 10.0],
            0,
        );
        assert_eq!(all_act, DyeUiAction::Picked);
        assert_eq!(
            st.preview_picks,
            [
                Some("DYE_AQUA".into()),
                Some("DYE_AQUA".into()),
                Some("DYE_AQUA".into()),
                Some("DYE_AQUA".into()),
            ]
        );
        let rclr = st.on_mouse_down([640.0, 360.0], [tab2[0] + 4.0, tab2[1] + 4.0], 1);
        assert_eq!(rclr, DyeUiAction::Picked);
        assert_eq!(st.preview_picks[2], None);
    }

    #[test]
    fn resolves_dyeable_items_save_keys_and_commit() {
        assert!(is_dyeable_item("minecraft:leather_chestplate"));
        assert!(is_dyeable_item("leather_boots"));
        assert!(!is_dyeable_item("minecraft:diamond_chestplate"));
        assert_eq!(armor_slot_for_item("minecraft:leather_helmet"), Some(0));
        assert_eq!(armor_slot_for_item("minecraft:leather_boots"), Some(3));
        assert_eq!(armor_slot_for_item("minecraft:diamond_boots"), None);
        assert_eq!(rgb_to_abgr(0x112233), 0xFF33_2211);

        assert_eq!(
            item_save_key(Some("abc-123"), Some("NECRON_CHESTPLATE"), Some("minecraft:leather_chestplate")),
            Some("abc-123".into())
        );
        assert_eq!(
            item_save_key(None, Some("NECRON_CHESTPLATE"), Some("minecraft:leather_chestplate")),
            Some("id:NECRON_CHESTPLATE".into())
        );
        assert_eq!(
            item_save_key(None, None, Some("minecraft:leather_chestplate")),
            Some("mc:minecraft:leather_chestplate".into())
        );

        let mut st = DyePreviewState::default();
        st.open_with_worn([
            None,
            Some("uuid-chest".into()),
            Some("id:NECRON_LEGGINGS".into()),
            None,
        ]);
        st.preview_picks[1] = Some("DYE_AQUA".into());
        assert!(st.commit_picks_to_saved());
        assert_eq!(st.saved.get("uuid-chest").map(String::as_str), Some("DYE_AQUA"));
        assert!(st.dirty);
    }
}
