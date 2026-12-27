//! Native Rust ClickGUI (`#1 ClickGUIModule`) with pure layout/interaction and thin `DrawContext` rendering.

use crate::core::config::{FeetConfig, MOD_VERSION, SettingValue};
use crate::core::hud::point_in_rect;
use mod_api::DrawContext;

const LINE_HEIGHT: f32 = 9.0;
const CARD_HEADER_H: f32 = 28.0;
const SETTING_ROW_H: f32 = 22.0;
const CARD_GAP: f32 = 6.0;
const SIDEBAR_CAT_H: f32 = 22.0;
const MAX_SEARCH_CHARS: usize = 48;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveScreen {
    None,
    ClickGui,
    HudEditor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    All,
    Ui,
    SkyBlock,
    Dungeon,
    Kuudra,
    Rift,
    Render,
}

impl Category {
    pub const ALL_TABS: &[Category] = &[
        Self::All,
        Self::Ui,
        Self::SkyBlock,
        Self::Dungeon,
        Self::Kuudra,
        Self::Rift,
        Self::Render,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Ui => "UI",
            Self::SkyBlock => "SkyBlock",
            Self::Dungeon => "Dungeon",
            Self::Kuudra => "Kuudra",
            Self::Rift => "Rift",
            Self::Render => "Render",
        }
    }
}

pub enum SettingKind {
    Toggle {
        default: bool,
    },
    Slider {
        min: f64,
        max: f64,
        step: f64,
        default: f64,
    },
    Choice {
        options: &'static [&'static str],
        default: usize,
    },
}

pub struct FeetSettingSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: SettingKind,
}

pub struct ModuleSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub description: &'static str,
    pub default_enabled: bool,
    pub settings: &'static [FeetSettingSpec],
}

pub const CLICK_GUI_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "banner_hud",
        label: "Show Feet Banner HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "hud_scale",
        label: "Global HUD Scale",
        kind: SettingKind::Slider {
            min: 0.5,
            max: 2.0,
            step: 0.1,
            default: 1.0,
        },
    },
    FeetSettingSpec {
        key: "theme_accent",
        label: "GUI Accent",
        kind: SettingKind::Choice {
            options: &["Violet", "Cyan", "Emerald", "Amber"],
            default: 0,
        },
    },
];

pub const MODULES: &[ModuleSpec] = &[ModuleSpec {
    id: "click_gui",
    name: "ClickGUI",
    category: Category::Ui,
    description: "Settings menu, accent theme, and global HUD options.",
    default_enabled: true,
    settings: CLICK_GUI_SETTINGS,
}];

pub fn find_module(id: &str) -> Option<&'static ModuleSpec> {
    MODULES.iter().find(|m| m.id.eq_ignore_ascii_case(id))
}

pub fn accent_color(cfg: &FeetConfig) -> u32 {
    match cfg.setting_choice("click_gui", "theme_accent", 4, 0) {
        1 => 0xFF06_B6D4,
        2 => 0xFF10_B981,
        3 => 0xFFF5_9E0B,
        _ => 0xFF8B_5CF6,
    }
}

pub struct ClickGuiState {
    pub selected_category: Category,
    pub search: String,
    pub search_focused: bool,
    pub scroll: f32,
    pub expanded_module: Option<&'static str>,
    pub dragging_slider: Option<(&'static str, &'static str)>,
}

impl Default for ClickGuiState {
    fn default() -> Self {
        Self {
            selected_category: Category::All,
            search: String::new(),
            search_focused: false,
            scroll: 0.0,
            expanded_module: None,
            dragging_slider: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiAction {
    None,
    DirtyConfig,
    SwitchToHudEditor,
    CloseScreen,
}

#[derive(Debug, Clone, Copy)]
pub struct GuiLayout {
    pub panel: [f32; 4],
    pub header: [f32; 4],
    pub search_box: [f32; 4],
    pub edit_hud_btn: [f32; 4],
    pub close_btn: [f32; 4],
    pub sidebar: [f32; 4],
    pub content: [f32; 4],
}

impl GuiLayout {
    pub fn compute(screen: [f32; 2]) -> Self {
        let w = (screen[0] - 48.0).clamp(260.0, 560.0).min(screen[0].max(1.0));
        let h = (screen[1] - 48.0).clamp(180.0, 360.0).min(screen[1].max(1.0));
        let x = ((screen[0] - w) * 0.5).max(0.0);
        let y = ((screen[1] - h) * 0.5).max(0.0);
        let header_h = 30.0;
        let sidebar_w = (w * 0.23).clamp(78.0, 112.0);
        let close_w = 20.0;
        let edit_w = 62.0;
        let close_btn = [x + w - close_w - 6.0, y + 6.0, close_w, 18.0];
        let edit_hud_btn = [close_btn[0] - edit_w - 6.0, y + 6.0, edit_w, 18.0];
        let search_x = x + sidebar_w + 8.0;
        let search_w = (edit_hud_btn[0] - search_x - 8.0).max(40.0);
        Self {
            panel: [x, y, w, h],
            header: [x, y, w, header_h],
            search_box: [search_x, y + 6.0, search_w, 18.0],
            edit_hud_btn,
            close_btn,
            sidebar: [x, y + header_h, sidebar_w, (h - header_h).max(0.0)],
            content: [
                x + sidebar_w + 8.0,
                y + header_h + 8.0,
                (w - sidebar_w - 16.0).max(1.0),
                (h - header_h - 16.0).max(1.0),
            ],
        }
    }

    pub fn category_rect(&self, index: usize) -> [f32; 4] {
        [
            self.sidebar[0] + 6.0,
            self.sidebar[1] + 6.0 + index as f32 * (SIDEBAR_CAT_H + 3.0),
            (self.sidebar[2] - 12.0).max(1.0),
            SIDEBAR_CAT_H,
        ]
    }
}

pub fn filter_modules(category: Category, search: &str) -> Vec<&'static ModuleSpec> {
    let q = search.trim().to_ascii_lowercase();
    MODULES
        .iter()
        .filter(|m| {
            let cat_ok = category == Category::All || m.category == category;
            if !cat_ok {
                return false;
            }
            if q.is_empty() {
                return true;
            }
            m.name.to_ascii_lowercase().contains(&q)
                || m.description.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn card_height(module: &ModuleSpec, expanded: bool) -> f32 {
    if expanded && !module.settings.is_empty() {
        CARD_HEADER_H + module.settings.len() as f32 * SETTING_ROW_H + 6.0
    } else {
        CARD_HEADER_H
    }
}

fn toggle_rect(card: [f32; 4]) -> [f32; 4] {
    [card[0] + card[2] - 34.0, card[1] + 7.0, 26.0, 14.0]
}

fn expand_rect(card: [f32; 4]) -> [f32; 4] {
    [card[0], card[1], (card[2] - 40.0).max(1.0), CARD_HEADER_H]
}

fn setting_row_rect(card: [f32; 4], row_idx: usize) -> [f32; 4] {
    [
        card[0] + 10.0,
        card[1] + CARD_HEADER_H + 2.0 + row_idx as f32 * SETTING_ROW_H,
        (card[2] - 20.0).max(1.0),
        SETTING_ROW_H - 2.0,
    ]
}

fn slider_track_rect(row: [f32; 4]) -> [f32; 4] {
    let w = (row[2] * 0.42).clamp(60.0, 140.0);
    [row[0] + row[2] - w - 32.0, row[1] + 7.0, w, 6.0]
}

fn snap_slider(mouse_x: f32, track: [f32; 4], min: f64, max: f64, step: f64) -> f64 {
    let t = if track[2] > 0.0 {
        f64::from(((mouse_x - track[0]) / track[2]).clamp(0.0, 1.0))
    } else {
        0.0
    };
    let raw = min + t * (max - min);
    let snapped = if step > 0.0 {
        ((raw - min) / step).round() * step + min
    } else {
        raw
    };
    // Avoid ugly float tails like 1.2000000000000002 in display/JSON.
    (snapped.clamp(min, max) * 1000.0).round() / 1000.0
}

fn max_scroll(layout: &GuiLayout, ui: &ClickGuiState) -> f32 {
    let items = filter_modules(ui.selected_category, &ui.search);
    let total_h: f32 = items
        .iter()
        .map(|m| card_height(m, ui.expanded_module == Some(m.id)) + CARD_GAP)
        .sum();
    (total_h - layout.content[3]).max(0.0)
}

pub fn on_mouse_down(
    screen: [f32; 2],
    mouse: [f32; 2],
    button: i32,
    cfg: &mut FeetConfig,
    ui: &mut ClickGuiState,
) -> UiAction {
    if button != 0 {
        return UiAction::None;
    }
    let layout = GuiLayout::compute(screen);

    if point_in_rect(mouse, layout.close_btn) {
        ui.dragging_slider = None;
        return UiAction::CloseScreen;
    }
    if point_in_rect(mouse, layout.edit_hud_btn) {
        ui.dragging_slider = None;
        return UiAction::SwitchToHudEditor;
    }

    if point_in_rect(mouse, layout.search_box) {
        ui.search_focused = true;
        return UiAction::None;
    }
    ui.search_focused = false;

    for (idx, cat) in Category::ALL_TABS.iter().enumerate() {
        if point_in_rect(mouse, layout.category_rect(idx)) {
            ui.selected_category = *cat;
            ui.scroll = 0.0;
            return UiAction::None;
        }
    }

    if !point_in_rect(mouse, layout.content) {
        return UiAction::None;
    }

    let items = filter_modules(ui.selected_category, &ui.search);
    let mut y = layout.content[1] - ui.scroll;
    for module in items {
        let expanded = ui.expanded_module == Some(module.id);
        let h = card_height(module, expanded);
        let card = [layout.content[0], y, layout.content[2], h];
        y += h + CARD_GAP;

        if point_in_rect(mouse, toggle_rect(card)) {
            let cur = cfg.module_enabled(module.id, module.default_enabled);
            cfg.set_module_enabled(module.id, !cur);
            return UiAction::DirtyConfig;
        }
        if point_in_rect(mouse, expand_rect(card)) {
            ui.expanded_module = if expanded { None } else { Some(module.id) };
            return UiAction::None;
        }
        if expanded {
            for (r_idx, setting) in module.settings.iter().enumerate() {
                let row = setting_row_rect(card, r_idx);
                if !point_in_rect(mouse, row) {
                    continue;
                }
                match setting.kind {
                    SettingKind::Toggle { default } => {
                        let cur = cfg.setting_bool(module.id, setting.key, default);
                        cfg.set_setting(module.id, setting.key, SettingValue::Bool(!cur));
                        return UiAction::DirtyConfig;
                    }
                    SettingKind::Choice { options, default } => {
                        if !options.is_empty() {
                            let cur = cfg.setting_choice(module.id, setting.key, options.len(), default);
                            let next = (cur + 1) % options.len();
                            cfg.set_setting(module.id, setting.key, SettingValue::Choice(next));
                            return UiAction::DirtyConfig;
                        }
                    }
                    SettingKind::Slider {
                        min,
                        max,
                        step,
                        default: _,
                    } => {
                        let track = slider_track_rect(row);
                        let hit_track = [track[0] - 4.0, row[1], track[2] + 8.0, row[3]];
                        if point_in_rect(mouse, hit_track) {
                            let val = snap_slider(mouse[0], track, min, max, step);
                            cfg.set_setting(module.id, setting.key, SettingValue::Number(val));
                            ui.dragging_slider = Some((module.id, setting.key));
                            return UiAction::DirtyConfig;
                        }
                    }
                }
            }
        }
    }
    UiAction::None
}

pub fn on_mouse_drag(
    screen: [f32; 2],
    mouse: [f32; 2],
    button: i32,
    cfg: &mut FeetConfig,
    ui: &ClickGuiState,
) -> bool {
    if button != 0 {
        return false;
    }
    let Some((mod_id, key)) = ui.dragging_slider else {
        return false;
    };
    let layout = GuiLayout::compute(screen);
    let items = filter_modules(ui.selected_category, &ui.search);
    let mut y = layout.content[1] - ui.scroll;
    for module in items {
        let expanded = ui.expanded_module == Some(module.id);
        let h = card_height(module, expanded);
        let card = [layout.content[0], y, layout.content[2], h];
        y += h + CARD_GAP;
        if module.id != mod_id || !expanded {
            continue;
        }
        for (r_idx, setting) in module.settings.iter().enumerate() {
            if setting.key != key {
                continue;
            }
            if let SettingKind::Slider { min, max, step, .. } = setting.kind {
                let row = setting_row_rect(card, r_idx);
                let track = slider_track_rect(row);
                let val = snap_slider(mouse[0], track, min, max, step);
                cfg.set_setting(module.id, setting.key, SettingValue::Number(val));
                return true;
            }
        }
    }
    false
}

pub fn on_mouse_up(ui: &mut ClickGuiState) {
    ui.dragging_slider = None;
}

pub fn on_scroll(screen: [f32; 2], delta_y: f64, ui: &mut ClickGuiState) {
    let layout = GuiLayout::compute(screen);
    let max = max_scroll(&layout, ui);
    let next = ui.scroll - (delta_y as f32) * 18.0;
    ui.scroll = next.clamp(0.0, max);
}

pub fn on_char(c: char, ui: &mut ClickGuiState) -> bool {
    if !ui.search_focused || c.is_control() {
        return false;
    }
    if ui.search.chars().count() < MAX_SEARCH_CHARS {
        ui.search.push(c);
        ui.scroll = 0.0;
    }
    true
}

/// Returns `true` if the key event was consumed by the ClickGUI (so Escape closes when unfocused).
pub fn on_key(key: &str, ui: &mut ClickGuiState) -> bool {
    if !ui.search_focused {
        return false;
    }
    match key {
        "key.keyboard.backspace" => {
            ui.search.pop();
            ui.scroll = 0.0;
            true
        }
        "key.keyboard.escape" | "key.keyboard.enter" => {
            ui.search_focused = false;
            true
        }
        _ => true,
    }
}

pub fn render_click_gui(
    draw: &mut dyn DrawContext,
    cfg: &FeetConfig,
    ui: &ClickGuiState,
    mouse: [f32; 2],
) {
    let screen = draw.size();
    let layout = GuiLayout::compute(screen);
    let accent = accent_color(cfg);

    draw.fill([0.0, 0.0, screen[0], screen[1]], 0x7700_0000);
    draw.fill(layout.panel, 0xEE14_161F);
    draw_border(draw, layout.panel, 0xFF2D_3142);

    draw.fill(layout.header, 0xFF1B_1E2B);
    draw.fill(
        [layout.header[0], layout.header[1] + layout.header[3] - 1.0, layout.header[2], 1.0],
        0xFF2D_3142,
    );
    let title = format!("Feet {MOD_VERSION}");
    draw.text(&title, [layout.header[0] + 10.0, layout.header[1] + 10.0], accent, true);

    let search_border = if ui.search_focused { accent } else { 0xFF3A_3F54 };
    draw.fill(layout.search_box, 0xFF10_121A);
    draw_border(draw, layout.search_box, search_border);
    let (search_text, search_color) = if ui.search.is_empty() {
        ("Search modules...", 0xFF7B_8199)
    } else {
        (ui.search.as_str(), 0xFFE6_E9F2)
    };
    draw.text(
        search_text,
        [layout.search_box[0] + 5.0, layout.search_box[1] + 5.0],
        search_color,
        false,
    );

    let edit_hover = point_in_rect(mouse, layout.edit_hud_btn);
    draw.fill(
        layout.edit_hud_btn,
        if edit_hover { accent } else { 0xFF26_2A3B },
    );
    draw_border(draw, layout.edit_hud_btn, if edit_hover { 0xFFFF_FFFF } else { 0xFF3A_3F54 });
    let edit_label = "Edit HUD";
    let ew = draw.text_width(edit_label);
    draw.text(
        edit_label,
        [
            layout.edit_hud_btn[0] + (layout.edit_hud_btn[2] - ew) * 0.5,
            layout.edit_hud_btn[1] + (layout.edit_hud_btn[3] - LINE_HEIGHT) * 0.5,
        ],
        0xFFFF_FFFF,
        true,
    );

    let close_hover = point_in_rect(mouse, layout.close_btn);
    draw.fill(
        layout.close_btn,
        if close_hover { 0xFFDC_2626 } else { 0xFF26_2A3B },
    );
    let xw = draw.text_width("X");
    draw.text(
        "X",
        [
            layout.close_btn[0] + (layout.close_btn[2] - xw) * 0.5,
            layout.close_btn[1] + (layout.close_btn[3] - LINE_HEIGHT) * 0.5,
        ],
        0xFFFF_FFFF,
        true,
    );

    draw.fill(layout.sidebar, 0xFF17_1924);
    draw.fill(
        [layout.sidebar[0] + layout.sidebar[2], layout.sidebar[1], 1.0, layout.sidebar[3]],
        0xFF2D_3142,
    );
    for (idx, cat) in Category::ALL_TABS.iter().enumerate() {
        let r = layout.category_rect(idx);
        let selected = ui.selected_category == *cat;
        let hover = point_in_rect(mouse, r);
        if selected {
            draw.fill(r, 0xFF25_2A3D);
            draw.fill([r[0], r[1], 2.5, r[3]], accent);
        } else if hover {
            draw.fill(r, 0xFF1E_2230);
        }
        draw.text(
            cat.label(),
            [r[0] + 8.0, r[1] + (r[3] - LINE_HEIGHT) * 0.5],
            if selected { 0xFFFF_FFFF } else { 0xFFA6_ACCD },
            true,
        );
    }

    let clipped = draw.push_clip(layout.content).is_ok();
    let items = filter_modules(ui.selected_category, &ui.search);
    if items.is_empty() {
        draw.text(
            "No modules match this filter.",
            [layout.content[0] + 8.0, layout.content[1] + 10.0],
            0xFF7B_8199,
            false,
        );
    }
    let mut y = layout.content[1] - ui.scroll;
    for module in items {
        let expanded = ui.expanded_module == Some(module.id);
        let h = card_height(module, expanded);
        let card = [layout.content[0], y, layout.content[2], h];
        y += h + CARD_GAP;

        let enabled = cfg.module_enabled(module.id, module.default_enabled);
        draw.fill(card, 0xFF1D_2030);
        draw_border(draw, card, if expanded { accent } else { 0xFF2F_3447 });

        let arrow = if expanded { "v " } else { "> " };
        draw.text(
            &format!("{arrow}{}", module.name),
            [card[0] + 8.0, card[1] + 5.0],
            if enabled { 0xFFFF_FFFF } else { 0xFFA6_ACCD },
            true,
        );
        draw.text(
            module.description,
            [card[0] + 8.0, card[1] + 16.0],
            0xFF7B_8199,
            false,
        );

        draw_switch(draw, toggle_rect(card), enabled, accent);

        if expanded {
            for (r_idx, setting) in module.settings.iter().enumerate() {
                let row = setting_row_rect(card, r_idx);
                draw.fill(row, 0xFF16_1824);
                draw.text(
                    setting.label,
                    [row[0] + 6.0, row[1] + (row[3] - LINE_HEIGHT) * 0.5],
                    0xFFD8_DEE9,
                    false,
                );
                match setting.kind {
                    SettingKind::Toggle { default } => {
                        let on = cfg.setting_bool(module.id, setting.key, default);
                        draw_switch(draw, [row[0] + row[2] - 32.0, row[1] + 3.0, 26.0, 14.0], on, accent);
                    }
                    SettingKind::Slider {
                        min,
                        max,
                        step: _,
                        default,
                    } => {
                        let val = cfg.setting_number(module.id, setting.key, min, max, default);
                        let track = slider_track_rect(row);
                        let frac = if max > min {
                            ((val - min) / (max - min)).clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        };
                        draw.fill(track, 0xFF33_384F);
                        draw.fill([track[0], track[1], track[2] * frac, track[3]], accent);
                        let knob_x = track[0] + track[2] * frac - 2.0;
                        draw.fill([knob_x, track[1] - 2.0, 4.0, track[3] + 4.0], 0xFFFF_FFFF);
                        let val_text = format!("{val:.1}");
                        draw.text(
                            &val_text,
                            [track[0] + track[2] + 6.0, row[1] + (row[3] - LINE_HEIGHT) * 0.5],
                            0xFFFF_FFFF,
                            false,
                        );
                    }
                    SettingKind::Choice { options, default } => {
                        let idx = cfg.setting_choice(module.id, setting.key, options.len(), default);
                        let opt = options.get(idx).copied().unwrap_or("-");
                        let pill_w = (draw.text_width(opt) + 14.0).max(52.0);
                        let pill = [row[0] + row[2] - pill_w - 6.0, row[1] + 2.0, pill_w, row[3] - 4.0];
                        draw.fill(pill, 0xFF28_2C3F);
                        draw_border(draw, pill, accent);
                        let ow = draw.text_width(opt);
                        draw.text(
                            opt,
                            [pill[0] + (pill[2] - ow) * 0.5, pill[1] + (pill[3] - LINE_HEIGHT) * 0.5],
                            0xFFFF_FFFF,
                            false,
                        );
                    }
                }
            }
        }
    }
    if clipped {
        let _ = draw.pop_clip();
    }
}

fn draw_switch(draw: &mut dyn DrawContext, rect: [f32; 4], on: bool, accent: u32) {
    draw.fill(rect, if on { accent } else { 0xFF33_384F });
    let knob = if on {
        [rect[0] + rect[2] - 12.0, rect[1] + 2.0, 10.0, rect[3] - 4.0]
    } else {
        [rect[0] + 2.0, rect[1] + 2.0, 10.0, rect[3] - 4.0]
    };
    draw.fill(knob, 0xFFFF_FFFF);
}

fn draw_border(draw: &mut dyn DrawContext, rect: [f32; 4], color: u32) {
    let [x, y, w, h] = rect;
    draw.fill([x, y, w, 1.0], color);
    draw.fill([x, y + h - 1.0, w, 1.0], color);
    draw.fill([x, y, 1.0, h], color);
    draw.fill([x + w - 1.0, y, 1.0, h], color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_modules_by_category_and_search() {
        assert_eq!(filter_modules(Category::All, "").len(), 1);
        assert_eq!(filter_modules(Category::Ui, "").len(), 1);
        assert_eq!(filter_modules(Category::Kuudra, "").len(), 0);
        assert_eq!(filter_modules(Category::All, "click").len(), 1);
        assert_eq!(filter_modules(Category::All, "accent").len(), 1);
        assert_eq!(filter_modules(Category::All, "nonexistent").len(), 0);
    }

    #[test]
    fn click_gui_buttons_toggles_accordion_and_slider() {
        let screen = [640.0, 360.0];
        let layout = GuiLayout::compute(screen);
        let mut cfg = FeetConfig::default();
        let mut ui = ClickGuiState::default();

        // Click Edit HUD button.
        let edit = layout.edit_hud_btn;
        assert_eq!(
            on_mouse_down(screen, [edit[0] + 5.0, edit[1] + 5.0], 0, &mut cfg, &mut ui),
            UiAction::SwitchToHudEditor
        );

        // Click Close button.
        let close = layout.close_btn;
        assert_eq!(
            on_mouse_down(screen, [close[0] + 5.0, close[1] + 5.0], 0, &mut cfg, &mut ui),
            UiAction::CloseScreen
        );

        // Expand ClickGUI card (collapsed by default).
        let card = [layout.content[0], layout.content[1], layout.content[2], CARD_HEADER_H];
        assert_eq!(ui.expanded_module, None);
        assert_eq!(
            on_mouse_down(screen, [card[0] + 15.0, card[1] + 10.0], 0, &mut cfg, &mut ui),
            UiAction::None
        );
        assert_eq!(ui.expanded_module, Some("click_gui"));

        // Toggle module off via switch.
        let sw = toggle_rect(card);
        assert_eq!(
            on_mouse_down(screen, [sw[0] + 4.0, sw[1] + 4.0], 0, &mut cfg, &mut ui),
            UiAction::DirtyConfig
        );
        assert!(!cfg.module_enabled("click_gui", true));

        // Toggle banner_hud setting off (row 0).
        let row0 = setting_row_rect(card, 0);
        assert_eq!(
            on_mouse_down(screen, [row0[0] + 10.0, row0[1] + 8.0], 0, &mut cfg, &mut ui),
            UiAction::DirtyConfig
        );
        assert!(!cfg.setting_bool("click_gui", "banner_hud", true));

        // Drag hud_scale slider (row 1) to max edge.
        let row1 = setting_row_rect(card, 1);
        let track = slider_track_rect(row1);
        assert_eq!(
            on_mouse_down(
                screen,
                [track[0] + track[2], track[1] + 3.0],
                0,
                &mut cfg,
                &mut ui
            ),
            UiAction::DirtyConfig
        );
        assert!((cfg.setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0) - 2.0).abs() < 1e-6);
        assert!(on_mouse_drag(screen, [track[0], track[1] + 3.0], 0, &mut cfg, &ui));
        assert!((cfg.setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0) - 0.5).abs() < 1e-6);
        on_mouse_up(&mut ui);
        assert_eq!(ui.dragging_slider, None);

        // Cycle theme_accent choice (row 2).
        let row2 = setting_row_rect(card, 2);
        assert_eq!(
            on_mouse_down(screen, [row2[0] + 10.0, row2[1] + 8.0], 0, &mut cfg, &mut ui),
            UiAction::DirtyConfig
        );
        assert_eq!(cfg.setting_choice("click_gui", "theme_accent", 4, 0), 1);
    }

    #[test]
    fn search_focus_typing_backspace_and_escape() {
        let screen = [640.0, 360.0];
        let layout = GuiLayout::compute(screen);
        let mut cfg = FeetConfig::default();
        let mut ui = ClickGuiState::default();

        assert!(!on_char('a', &mut ui));
        let sb = layout.search_box;
        assert_eq!(
            on_mouse_down(screen, [sb[0] + 4.0, sb[1] + 4.0], 0, &mut cfg, &mut ui),
            UiAction::None
        );
        assert!(ui.search_focused);
        assert!(on_char('c', &mut ui));
        assert!(on_char('l', &mut ui));
        assert_eq!(ui.search, "cl");
        assert!(on_key("key.keyboard.backspace", &mut ui));
        assert_eq!(ui.search, "c");
        assert!(on_key("key.keyboard.escape", &mut ui));
        assert!(!ui.search_focused);
        // Escape now passes through so Horizon closes the screen.
        assert!(!on_key("key.keyboard.escape", &mut ui));
    }
}
