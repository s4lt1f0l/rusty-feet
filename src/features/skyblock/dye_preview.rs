//! #28 Dye Preview — standalone armor dye preview screen (`DyePreview.kt`).
//! Dye colors source: meowdding-repo skyocean/dyes.json (MIT License).

use crate::core::hud::point_in_rect;
use crate::core::json::{JsonValue, parse_json, to_json_string};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::HashMap;

pub const DYES_URL: &str =
    "https://raw.githubusercontent.com/meowdding/meowdding-repo/master/repo/skyocean/dyes.json";
const DYES_CACHE_PATH: &str = "feet/repo/skyocean_dyes.json";
const SAVED_DYES_PATH: &str = "feet/armor-dyes.json";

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

    #[allow(dead_code)]
    pub fn is_animated(&self) -> bool {
        self.frames.len() > 1
    }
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
    pub preview_picks: [Option<String>; 4],
    pub search: String,
    pub search_focused: bool,
    pub scroll: usize,
    pub dyes_requested: bool,
    pub loaded: bool,
    pub dirty: bool,
}

impl DyePreviewState {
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

    #[allow(dead_code)]
    pub fn dye_by_id(&self, id: &str) -> Option<&DyeEntry> {
        self.dyes.iter().find(|d| d.id == id)
    }

    pub fn panel_layout(screen: [f32; 2]) -> DyeLayout {
        let w = (screen[0] - 48.0).clamp(280.0, 540.0).min(screen[0].max(1.0));
        let h = (screen[1] - 48.0).clamp(200.0, 340.0).min(screen[1].max(1.0));
        let x = ((screen[0] - w) * 0.5).max(0.0);
        let y = ((screen[1] - h) * 0.5).max(0.0);
        let close_btn = [x + w - 26.0, y + 6.0, 20.0, 18.0];
        let clear_btn = [close_btn[0] - 54.0, y + 6.0, 48.0, 18.0];
        let search_box = [x + 116.0, y + 6.0, (clear_btn[0] - (x + 124.0)).max(60.0), 18.0];
        let grid = [x + 12.0, y + 60.0, (w - 24.0).max(1.0), (h - 70.0).max(1.0)];
        DyeLayout {
            panel: [x, y, w, h],
            close_btn,
            clear_btn,
            search_box,
            grid,
        }
    }

    pub fn slot_tab_rect(layout: &DyeLayout, slot: usize) -> [f32; 4] {
        let w = ((layout.panel[2] - 24.0) - 12.0) / 4.0;
        [
            layout.panel[0] + 12.0 + slot as f32 * (w + 4.0),
            layout.panel[1] + 32.0,
            w.max(24.0),
            22.0,
        ]
    }

    pub fn on_mouse_down(&mut self, screen: [f32; 2], mouse: [f32; 2], button: i32) -> DyeUiAction {
        if button != 0 {
            return DyeUiAction::None;
        }
        let layout = Self::panel_layout(screen);
        if point_in_rect(mouse, layout.close_btn) {
            return DyeUiAction::Close;
        }
        if point_in_rect(mouse, layout.clear_btn) {
            self.preview_picks[self.selected_slot] = None;
            return DyeUiAction::Picked;
        }
        self.search_focused = point_in_rect(mouse, layout.search_box);
        if self.search_focused {
            return DyeUiAction::None;
        }
        for slot in 0..4 {
            if point_in_rect(mouse, Self::slot_tab_rect(&layout, slot)) {
                self.selected_slot = slot;
                return DyeUiAction::None;
            }
        }
        if point_in_rect(mouse, layout.grid) {
            let cols = ((layout.grid[2] / 88.0).floor() as usize).max(1);
            let col_w = layout.grid[2] / cols as f32;
            let row_h = 24.0;
            let col = ((mouse[0] - layout.grid[0]) / col_w) as usize;
            let row = ((mouse[1] - layout.grid[1]) / row_h) as usize;
            let idx = (self.scroll + row) * cols + col;
            let filtered = self.filtered_dyes();
            if let Some(dye) = filtered.get(idx) {
                self.preview_picks[self.selected_slot] = Some(dye.id.clone());
                return DyeUiAction::Picked;
            }
        }
        DyeUiAction::None
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DyeLayout {
    pub panel: [f32; 4],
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
    }
}
