use crate::core::hud::point_in_rect;
use crate::core::json::{JsonValue, parse_json, to_json_string};

pub const PACK_DISABLER_FILE: &str = "feet/pack-disabler.json";
const MAX_FIELD_CHARS: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackBlockMode {
    HypixelOnly,
    AllServers,
}

impl PackBlockMode {
    pub fn from_choice(idx: usize) -> Self {
        match idx {
            1 => Self::AllServers,
            _ => Self::HypixelOnly,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelStripMode {
    KeepWhitelisted,
    StripAll,
    KeepAll,
}

impl ModelStripMode {
    pub fn from_choice(idx: usize) -> Self {
        match idx {
            1 => Self::StripAll,
            2 => Self::KeepAll,
            _ => Self::KeepWhitelisted,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReplaceMatchKind {
    SkyBlockId,
    Uuid,
}

impl ReplaceMatchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SkyBlockId => "id",
            Self::Uuid => "uuid",
        }
    }

    pub fn from_str(s: &str) -> Self {
        if s.trim().eq_ignore_ascii_case("uuid") {
            Self::Uuid
        } else {
            Self::SkyBlockId
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::SkyBlockId => "ID",
            Self::Uuid => "UUID",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemReplacement {
    pub match_kind: ReplaceMatchKind,
    pub match_value: String,
    pub target_item: String,
    pub skull_texture: String,
    pub item_model: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkullProfileSpec {
    PlayerName(String),
    TextureBase64(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemRewrite {
    StripModel,
    Replace {
        target_item: String,
        item_model: Option<String>,
        skull_profile: Option<SkullProfileSpec>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackDisablerTab {
    Whitelist,
    Replacements,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackDisablerField {
    WhitelistInput,
    ReplaceMatch,
    ReplaceTarget,
    ReplaceSkull,
    ReplaceModel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackDisablerUiAction {
    None,
    Dirty,
    AddHeldWhitelist,
    AddHeldReplace(ReplaceMatchKind),
    BackToClickGui,
    Close,
}

#[derive(Debug, Clone, Copy)]
pub struct PackDisablerLayout {
    pub panel: [f32; 4],
    pub header: [f32; 4],
    pub back_btn: [f32; 4],
    pub close_btn: [f32; 4],
    pub tab_whitelist: [f32; 4],
    pub tab_replacements: [f32; 4],
    pub toolbar: [f32; 4],
    pub list: [f32; 4],
    pub editor: [f32; 4],
    pub footer: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct PackDisablerState {
    pub whitelist: Vec<String>,
    pub replacements: Vec<ItemReplacement>,
    pub last_pack_url: Option<String>,
    pub loaded: bool,
    pub dirty: bool,
    pub tab: PackDisablerTab,
    pub scroll: usize,
    pub selected_replacement: Option<usize>,
    pub whitelist_input: String,
    pub focused_field: Option<PackDisablerField>,
}

impl Default for PackDisablerState {
    fn default() -> Self {
        Self {
            whitelist: Vec::new(),
            replacements: Vec::new(),
            last_pack_url: None,
            loaded: false,
            dirty: false,
            tab: PackDisablerTab::Whitelist,
            scroll: 0,
            selected_replacement: None,
            whitelist_input: String::new(),
            focused_field: None,
        }
    }
}

pub fn normalize_skyblock_id(raw: &str) -> Option<String> {
    let norm = raw.trim().to_ascii_uppercase();
    if norm.is_empty() {
        None
    } else {
        Some(norm)
    }
}

pub fn normalize_namespaced_id(raw: &str) -> Option<String> {
    let norm = raw.trim().to_ascii_lowercase();
    if norm.is_empty() {
        return None;
    }
    if norm.contains(':') {
        Some(norm)
    } else {
        Some(format!("minecraft:{norm}"))
    }
}

pub fn format_rune_whitelist_key(rune_name: &str, level: i32) -> Option<String> {
    let name = rune_name.trim().to_ascii_uppercase();
    if name.is_empty() {
        return None;
    }
    if name.ends_with("_RUNE") {
        Some(format!("{name};{level}"))
    } else {
        Some(format!("{name}_RUNE;{level}"))
    }
}

pub fn is_ingame_rune(sb_id: Option<&str>, item_model: Option<&str>) -> bool {
    if let Some(id) = sb_id {
        let upper = id.trim().to_ascii_uppercase();
        let base = upper.split(';').next().unwrap_or("");
        if base == "RUNE" || base == "UNIQUE_RUNE" || base.ends_with("_RUNE") {
            return true;
        }
    }
    if let Some(model) = item_model {
        let lower = model.trim().to_ascii_lowercase();
        let path = lower.split_once(':').map_or(lower.as_str(), |(_, p)| p);
        if path.split('/').any(|seg| {
            seg == "rune"
                || seg == "runes"
                || seg == "cosmetic"
                || seg == "cosmetics"
                || seg.ends_with("_rune")
                || seg.ends_with("_runes")
        }) {
            return true;
        }
    }
    false
}

pub fn should_block_pack_url(mode: PackBlockMode, url: &str) -> bool {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let valid_scheme = lower.starts_with("http://") || lower.starts_with("https://");
    if !valid_scheme {
        return false;
    }
    match mode {
        PackBlockMode::AllServers => true,
        PackBlockMode::HypixelOnly => lower.contains("hypixel.net"),
    }
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i < input.len() {
        let b0 = input[i];
        let b1 = if i + 1 < input.len() { input[i + 1] } else { 0 };
        let b2 = if i + 2 < input.len() { input[i + 2] } else { 0 };
        let n = (u32::from(b0) << 16) | (u32::from(b1) << 8) | u32::from(b2);
        out.push(TABLE[((n >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3F) as usize] as char);
        if i + 1 < input.len() {
            out.push(TABLE[((n >> 6) & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < input.len() {
            out.push(TABLE[(n & 0x3F) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

pub fn parse_skull_profile(raw: &str) -> Option<SkullProfileSpec> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        let json = format!(r#"{{"textures":{{"SKIN":{{"url":"{trimmed}"}}}}}}"#);
        return Some(SkullProfileSpec::TextureBase64(encode_base64(
            json.as_bytes(),
        )));
    }
    if trimmed.len() >= 32 && trimmed.bytes().all(|b| b.is_ascii_hexdigit()) {
        let url = format!("http://textures.minecraft.net/texture/{lower}");
        let json = format!(r#"{{"textures":{{"SKIN":{{"url":"{url}"}}}}}}"#);
        return Some(SkullProfileSpec::TextureBase64(encode_base64(
            json.as_bytes(),
        )));
    }
    if trimmed.len() >= 24
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=' || b == b'-' || b == b'_')
    {
        return Some(SkullProfileSpec::TextureBase64(trimmed.to_owned()));
    }
    if trimmed.len() <= 16
        && trimmed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        return Some(SkullProfileSpec::PlayerName(trimmed.to_owned()));
    }
    None
}

impl PackDisablerState {
    pub fn load_from_json(&mut self, raw: &str) {
        self.whitelist.clear();
        self.replacements.clear();
        if let Ok(val) = parse_json(raw) {
            if let Some(arr) = val.get("whitelist").and_then(JsonValue::as_array) {
                for entry in arr {
                    if let Some(s) = entry.as_str()
                        && let Some(norm) = normalize_skyblock_id(s)
                        && !self.whitelist.iter().any(|w| w == &norm)
                    {
                        self.whitelist.push(norm);
                    }
                }
            }
            if let Some(arr) = val.get("replacements").and_then(JsonValue::as_array) {
                for item in arr {
                    let match_kind = item
                        .get("match_kind")
                        .and_then(JsonValue::as_str)
                        .map(ReplaceMatchKind::from_str)
                        .unwrap_or(ReplaceMatchKind::SkyBlockId);
                    let Some(match_raw) = item.get("match_value").and_then(JsonValue::as_str)
                    else {
                        continue;
                    };
                    let match_value = match match_kind {
                        ReplaceMatchKind::SkyBlockId => match_raw.trim().to_ascii_uppercase(),
                        ReplaceMatchKind::Uuid => match_raw.trim().to_ascii_lowercase(),
                    };
                    if match_value.is_empty() {
                        continue;
                    }
                    let target_item = item
                        .get("target_item")
                        .and_then(JsonValue::as_str)
                        .and_then(normalize_namespaced_id)
                        .unwrap_or_else(|| "minecraft:player_head".to_owned());
                    let skull_texture = item
                        .get("skull_texture")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .trim()
                        .to_owned();
                    let item_model = item
                        .get("item_model")
                        .and_then(JsonValue::as_str)
                        .unwrap_or("")
                        .trim()
                        .to_owned();
                    let enabled = item
                        .get("enabled")
                        .and_then(JsonValue::as_bool)
                        .unwrap_or(true);
                    self.replacements.push(ItemReplacement {
                        match_kind,
                        match_value,
                        target_item,
                        skull_texture,
                        item_model,
                        enabled,
                    });
                }
            }
        }
        self.loaded = true;
        self.dirty = false;
    }

    pub fn to_json(&self) -> String {
        let wl = self
            .whitelist
            .iter()
            .map(|id| JsonValue::String(id.clone()))
            .collect();
        let reps = self
            .replacements
            .iter()
            .map(|r| {
                JsonValue::Object(vec![
                    (
                        "match_kind".to_owned(),
                        JsonValue::String(r.match_kind.as_str().to_owned()),
                    ),
                    (
                        "match_value".to_owned(),
                        JsonValue::String(r.match_value.clone()),
                    ),
                    (
                        "target_item".to_owned(),
                        JsonValue::String(r.target_item.clone()),
                    ),
                    (
                        "skull_texture".to_owned(),
                        JsonValue::String(r.skull_texture.clone()),
                    ),
                    (
                        "item_model".to_owned(),
                        JsonValue::String(r.item_model.clone()),
                    ),
                    ("enabled".to_owned(), JsonValue::Bool(r.enabled)),
                ])
            })
            .collect();
        let root = JsonValue::Object(vec![
            ("whitelist".to_owned(), JsonValue::Array(wl)),
            ("replacements".to_owned(), JsonValue::Array(reps)),
        ]);
        to_json_string(&root)
    }

    pub fn is_whitelisted(&self, sb_id: &str) -> bool {
        let trimmed = sb_id.trim();
        !trimmed.is_empty()
            && self
                .whitelist
                .iter()
                .any(|w| w.eq_ignore_ascii_case(trimmed))
    }

    pub fn add_whitelist(&mut self, raw: &str) -> bool {
        let Some(norm) = normalize_skyblock_id(raw) else {
            return false;
        };
        if self.whitelist.iter().any(|w| w == &norm) {
            return false;
        }
        self.whitelist.push(norm);
        self.dirty = true;
        true
    }

    pub fn remove_whitelist(&mut self, raw: &str) -> bool {
        let trimmed = raw.trim();
        if let Some(pos) = self
            .whitelist
            .iter()
            .position(|w| w.eq_ignore_ascii_case(trimmed))
        {
            self.whitelist.remove(pos);
            self.dirty = true;
            return true;
        }
        false
    }

    pub fn toggle_whitelist(&mut self, raw: &str) -> Option<(String, bool)> {
        let norm = normalize_skyblock_id(raw)?;
        if let Some(pos) = self.whitelist.iter().position(|w| w == &norm) {
            self.whitelist.remove(pos);
            self.dirty = true;
            Some((norm, false))
        } else {
            self.whitelist.push(norm.clone());
            self.dirty = true;
            Some((norm, true))
        }
    }

    pub fn upsert_replacement(
        &mut self,
        match_kind: ReplaceMatchKind,
        raw_match: &str,
        raw_target: &str,
        raw_skull: &str,
        raw_model: &str,
    ) -> Option<usize> {
        let match_value = match match_kind {
            ReplaceMatchKind::SkyBlockId => raw_match.trim().to_ascii_uppercase(),
            ReplaceMatchKind::Uuid => raw_match.trim().to_ascii_lowercase(),
        };
        if match_value.is_empty() {
            return None;
        }
        let target_item = normalize_namespaced_id(raw_target)?;
        let rule = ItemReplacement {
            match_kind,
            match_value: match_value.clone(),
            target_item,
            skull_texture: raw_skull.trim().to_owned(),
            item_model: raw_model.trim().to_owned(),
            enabled: true,
        };
        if let Some(idx) = self
            .replacements
            .iter()
            .position(|r| r.match_kind == match_kind && r.match_value.eq_ignore_ascii_case(&match_value))
        {
            self.replacements[idx] = rule;
            self.dirty = true;
            Some(idx)
        } else {
            self.replacements.push(rule);
            self.dirty = true;
            Some(self.replacements.len() - 1)
        }
    }

    pub fn clear_all(&mut self) -> (usize, usize) {
        let w = self.whitelist.len();
        let r = self.replacements.len();
        if w > 0 || r > 0 {
            self.whitelist.clear();
            self.replacements.clear();
            self.selected_replacement = None;
            self.focused_field = None;
            self.scroll = 0;
            self.dirty = true;
        }
        (w, r)
    }

    pub fn resolve_item_rewrite(
        &self,
        strip_mode: ModelStripMode,
        sb_id: Option<&str>,
        uuid: Option<&str>,
        item_model: Option<&str>,
        rune_key: Option<&str>,
        model_loaded: bool,
    ) -> Option<ItemRewrite> {
        let matched_rule = uuid
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .and_then(|u| {
                self.replacements.iter().find(|r| {
                    r.enabled
                        && r.match_kind == ReplaceMatchKind::Uuid
                        && r.match_value.eq_ignore_ascii_case(u)
                })
            })
            .or_else(|| {
                sb_id
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .and_then(|id| {
                        self.replacements.iter().find(|r| {
                            r.enabled
                                && r.match_kind == ReplaceMatchKind::SkyBlockId
                                && r.match_value.eq_ignore_ascii_case(id)
                        })
                    })
            });

        if let Some(rule) = matched_rule
            && let Some(target_item) = normalize_namespaced_id(&rule.target_item)
        {
            let skull_profile = parse_skull_profile(&rule.skull_texture);
            let item_model = normalize_namespaced_id(&rule.item_model);
            return Some(ItemRewrite::Replace {
                target_item,
                item_model,
                skull_profile,
            });
        }

        if item_model.is_some() {
            if !model_loaded {
                return Some(ItemRewrite::StripModel);
            }
            if is_ingame_rune(sb_id, item_model) {
                return None;
            }
            match strip_mode {
                ModelStripMode::StripAll => return Some(ItemRewrite::StripModel),
                ModelStripMode::KeepWhitelisted => {
                    let allowed = sb_id.is_some_and(|id| self.is_whitelisted(id))
                        || rune_key.is_some_and(|rk| self.is_whitelisted(rk));
                    if !allowed {
                        return Some(ItemRewrite::StripModel);
                    }
                }
                ModelStripMode::KeepAll => {}
            }
        }
        None
    }

    pub fn panel_layout(screen: [f32; 2]) -> PackDisablerLayout {
        let w = (screen[0] - 48.0).clamp(320.0, 560.0).min(screen[0].max(1.0));
        let h = (screen[1] - 40.0).clamp(210.0, 360.0).min(screen[1].max(1.0));
        let x = ((screen[0] - w) * 0.5).max(0.0);
        let y = ((screen[1] - h) * 0.5).max(0.0);
        let header_h = 28.0;
        let close_btn = [x + w - 24.0, y + 5.0, 18.0, 18.0];
        let back_btn = [close_btn[0] - 72.0, y + 5.0, 66.0, 18.0];
        let tab_w = 96.0;
        let tab_whitelist = [x + 10.0, y + header_h + 6.0, tab_w, 18.0];
        let tab_replacements = [x + 10.0 + tab_w + 6.0, y + header_h + 6.0, tab_w + 12.0, 18.0];
        let toolbar_y = tab_whitelist[1] + tab_whitelist[3] + 6.0;
        let toolbar = [x + 10.0, toolbar_y, (w - 20.0).max(1.0), 20.0];
        let footer_h = 18.0;
        let footer = [x + 10.0, y + h - footer_h - 4.0, (w - 20.0).max(1.0), footer_h];
        let editor_h = 84.0;
        let editor = [x + 10.0, footer[1] - editor_h - 4.0, (w - 20.0).max(1.0), editor_h];
        let list_y = toolbar[1] + toolbar[3] + 6.0;
        let list_bottom = editor[1] - 4.0;
        let list = [x + 10.0, list_y, (w - 20.0).max(1.0), (list_bottom - list_y).max(40.0)];
        PackDisablerLayout {
            panel: [x, y, w, h],
            header: [x, y, w, header_h],
            back_btn,
            close_btn,
            tab_whitelist,
            tab_replacements,
            toolbar,
            list,
            editor,
            footer,
        }
    }

    pub fn whitelist_toolbar_rects(layout: &PackDisablerLayout) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
        let tb = layout.toolbar;
        let clear_btn = [tb[0] + tb[2] - 44.0, tb[1], 44.0, tb[3]];
        let held_btn = [clear_btn[0] - 74.0, tb[1], 70.0, tb[3]];
        let add_btn = [held_btn[0] - 54.0, tb[1], 50.0, tb[3]];
        let input = [tb[0], tb[1], (add_btn[0] - tb[0] - 4.0).max(40.0), tb[3]];
        (input, add_btn, held_btn, clear_btn)
    }

    pub fn replace_toolbar_rects(layout: &PackDisablerLayout) -> ([f32; 4], [f32; 4], [f32; 4]) {
        let tb = layout.toolbar;
        let btn_w = ((tb[2] - 12.0) / 3.0).max(40.0);
        let b0 = [tb[0], tb[1], btn_w, tb[3]];
        let b1 = [tb[0] + btn_w + 6.0, tb[1], btn_w, tb[3]];
        let b2 = [tb[0] + (btn_w + 6.0) * 2.0, tb[1], (tb[2] - (btn_w + 6.0) * 2.0).max(40.0), tb[3]];
        (b0, b1, b2)
    }

    pub fn editor_field_rects(layout: &PackDisablerLayout) -> [([f32; 4], PackDisablerField, &'static str); 4] {
        let e = layout.editor;
        let row_h = 18.0;
        let gap = 3.0;
        let label_w = 50.0;
        let fw = (e[2] - label_w - 10.0).max(40.0);
        [
            ([e[0] + label_w, e[1] + 2.0, fw, row_h], PackDisablerField::ReplaceMatch, "Match:"),
            ([e[0] + label_w, e[1] + 2.0 + (row_h + gap), fw, row_h], PackDisablerField::ReplaceTarget, "Item:"),
            ([e[0] + label_w, e[1] + 2.0 + (row_h + gap) * 2.0, fw, row_h], PackDisablerField::ReplaceSkull, "Skull:"),
            ([e[0] + label_w, e[1] + 2.0 + (row_h + gap) * 3.0, fw, row_h], PackDisablerField::ReplaceModel, "Model:"),
        ]
    }

    pub fn list_row_height() -> f32 {
        19.0
    }

    pub fn visible_rows(&self, layout: &PackDisablerLayout) -> usize {
        let area_h = match self.tab {
            PackDisablerTab::Whitelist => (layout.footer[1] - 4.0 - layout.list[1]).max(20.0),
            PackDisablerTab::Replacements => layout.list[3],
        };
        (area_h / Self::list_row_height()).floor().max(1.0) as usize
    }

    pub fn on_mouse_down(&mut self, screen: [f32; 2], mouse: [f32; 2], button: i32) -> PackDisablerUiAction {
        if button != 0 {
            return PackDisablerUiAction::None;
        }
        let layout = Self::panel_layout(screen);
        if point_in_rect(mouse, layout.close_btn) {
            self.focused_field = None;
            return PackDisablerUiAction::Close;
        }
        if point_in_rect(mouse, layout.back_btn) {
            self.focused_field = None;
            return PackDisablerUiAction::BackToClickGui;
        }
        if point_in_rect(mouse, layout.tab_whitelist) {
            self.tab = PackDisablerTab::Whitelist;
            self.scroll = 0;
            self.focused_field = None;
            return PackDisablerUiAction::None;
        }
        if point_in_rect(mouse, layout.tab_replacements) {
            self.tab = PackDisablerTab::Replacements;
            self.scroll = 0;
            self.focused_field = None;
            return PackDisablerUiAction::None;
        }

        match self.tab {
            PackDisablerTab::Whitelist => {
                let (input, add_btn, held_btn, clear_btn) = Self::whitelist_toolbar_rects(&layout);
                if point_in_rect(mouse, input) {
                    self.focused_field = Some(PackDisablerField::WhitelistInput);
                    return PackDisablerUiAction::None;
                }
                self.focused_field = None;
                if point_in_rect(mouse, add_btn) {
                    let raw = self.whitelist_input.clone();
                    if self.add_whitelist(&raw) {
                        self.whitelist_input.clear();
                        return PackDisablerUiAction::Dirty;
                    }
                    return PackDisablerUiAction::None;
                }
                if point_in_rect(mouse, held_btn) {
                    return PackDisablerUiAction::AddHeldWhitelist;
                }
                if point_in_rect(mouse, clear_btn) {
                    if !self.whitelist.is_empty() {
                        self.whitelist.clear();
                        self.scroll = 0;
                        self.dirty = true;
                        return PackDisablerUiAction::Dirty;
                    }
                    return PackDisablerUiAction::None;
                }
                let max_rows = self.visible_rows(&layout);
                let row_h = Self::list_row_height();
                for vis in 0..max_rows {
                    let idx = self.scroll + vis;
                    if idx >= self.whitelist.len() {
                        break;
                    }
                    let row = [
                        layout.list[0],
                        layout.list[1] + vis as f32 * row_h,
                        layout.list[2],
                        row_h - 2.0,
                    ];
                    let del = [row[0] + row[2] - 20.0, row[1] + 1.0, 18.0, row[3] - 2.0];
                    if point_in_rect(mouse, del) {
                        self.whitelist.remove(idx);
                        self.dirty = true;
                        if self.scroll > 0 && self.scroll >= self.whitelist.len() {
                            self.scroll = self.whitelist.len().saturating_sub(1);
                        }
                        return PackDisablerUiAction::Dirty;
                    }
                }
            }
            PackDisablerTab::Replacements => {
                let (held_id_btn, held_uuid_btn, new_btn) = Self::replace_toolbar_rects(&layout);
                if point_in_rect(mouse, held_id_btn) {
                    self.focused_field = None;
                    return PackDisablerUiAction::AddHeldReplace(ReplaceMatchKind::SkyBlockId);
                }
                if point_in_rect(mouse, held_uuid_btn) {
                    self.focused_field = None;
                    return PackDisablerUiAction::AddHeldReplace(ReplaceMatchKind::Uuid);
                }
                if point_in_rect(mouse, new_btn) {
                    self.replacements.push(ItemReplacement {
                        match_kind: ReplaceMatchKind::SkyBlockId,
                        match_value: String::new(),
                        target_item: "minecraft:player_head".to_owned(),
                        skull_texture: String::new(),
                        item_model: String::new(),
                        enabled: true,
                    });
                    let idx = self.replacements.len() - 1;
                    self.selected_replacement = Some(idx);
                    self.focused_field = Some(PackDisablerField::ReplaceMatch);
                    self.dirty = true;
                    return PackDisablerUiAction::Dirty;
                }

                if self.selected_replacement.is_some() {
                    for (rect, field, _) in Self::editor_field_rects(&layout) {
                        if point_in_rect(mouse, rect) {
                            self.focused_field = Some(field);
                            return PackDisablerUiAction::None;
                        }
                    }
                }
                self.focused_field = None;

                let max_rows = self.visible_rows(&layout);
                let row_h = Self::list_row_height();
                for vis in 0..max_rows {
                    let idx = self.scroll + vis;
                    if idx >= self.replacements.len() {
                        break;
                    }
                    let row = [
                        layout.list[0],
                        layout.list[1] + vis as f32 * row_h,
                        layout.list[2],
                        row_h - 2.0,
                    ];
                    if !point_in_rect(mouse, row) {
                        continue;
                    }
                    let toggle_btn = [row[0] + 2.0, row[1] + 1.0, 26.0, row[3] - 2.0];
                    let kind_btn = [toggle_btn[0] + toggle_btn[2] + 3.0, row[1] + 1.0, 32.0, row[3] - 2.0];
                    let del_btn = [row[0] + row[2] - 20.0, row[1] + 1.0, 18.0, row[3] - 2.0];
                    if point_in_rect(mouse, toggle_btn) {
                        self.replacements[idx].enabled = !self.replacements[idx].enabled;
                        self.dirty = true;
                        return PackDisablerUiAction::Dirty;
                    }
                    if point_in_rect(mouse, kind_btn) {
                        self.replacements[idx].match_kind = match self.replacements[idx].match_kind {
                            ReplaceMatchKind::SkyBlockId => ReplaceMatchKind::Uuid,
                            ReplaceMatchKind::Uuid => ReplaceMatchKind::SkyBlockId,
                        };
                        self.dirty = true;
                        return PackDisablerUiAction::Dirty;
                    }
                    if point_in_rect(mouse, del_btn) {
                        self.replacements.remove(idx);
                        self.dirty = true;
                        if self.selected_replacement == Some(idx) {
                            self.selected_replacement = None;
                        } else if let Some(sel) = self.selected_replacement
                            && sel > idx
                        {
                            self.selected_replacement = Some(sel - 1);
                        }
                        if self.scroll > 0 && self.scroll >= self.replacements.len() {
                            self.scroll = self.replacements.len().saturating_sub(1);
                        }
                        return PackDisablerUiAction::Dirty;
                    }
                    self.selected_replacement = Some(idx);
                    return PackDisablerUiAction::None;
                }
            }
        }
        PackDisablerUiAction::None
    }

    fn focused_text_mut(&mut self) -> Option<&mut String> {
        match self.focused_field? {
            PackDisablerField::WhitelistInput => Some(&mut self.whitelist_input),
            PackDisablerField::ReplaceMatch => {
                let idx = self.selected_replacement?;
                self.replacements.get_mut(idx).map(|r| &mut r.match_value)
            }
            PackDisablerField::ReplaceTarget => {
                let idx = self.selected_replacement?;
                self.replacements.get_mut(idx).map(|r| &mut r.target_item)
            }
            PackDisablerField::ReplaceSkull => {
                let idx = self.selected_replacement?;
                self.replacements.get_mut(idx).map(|r| &mut r.skull_texture)
            }
            PackDisablerField::ReplaceModel => {
                let idx = self.selected_replacement?;
                self.replacements.get_mut(idx).map(|r| &mut r.item_model)
            }
        }
    }

    pub fn on_char(&mut self, c: char) -> PackDisablerUiAction {
        if self.focused_field.is_none() || c.is_control() {
            return PackDisablerUiAction::None;
        }
        let field = self.focused_field;
        if let Some(buf) = self.focused_text_mut() {
            if buf.chars().count() < MAX_FIELD_CHARS {
                buf.push(c);
                if field != Some(PackDisablerField::WhitelistInput) {
                    self.dirty = true;
                    return PackDisablerUiAction::Dirty;
                }
            }
        } else {
            self.focused_field = None;
        }
        PackDisablerUiAction::None
    }

    pub fn on_key(&mut self, key: &str) -> Option<PackDisablerUiAction> {
        let field = self.focused_field?;
        match key {
            "key.keyboard.backspace" => {
                if let Some(buf) = self.focused_text_mut() {
                    buf.pop();
                    if field != PackDisablerField::WhitelistInput {
                        self.dirty = true;
                        return Some(PackDisablerUiAction::Dirty);
                    }
                }
                Some(PackDisablerUiAction::None)
            }
            "key.keyboard.enter" | "key.keyboard.kp.enter" => {
                if field == PackDisablerField::WhitelistInput {
                    let raw = self.whitelist_input.clone();
                    if self.add_whitelist(&raw) {
                        self.whitelist_input.clear();
                        return Some(PackDisablerUiAction::Dirty);
                    }
                }
                self.focused_field = None;
                Some(PackDisablerUiAction::None)
            }
            "key.keyboard.escape" => {
                self.focused_field = None;
                Some(PackDisablerUiAction::None)
            }
            _ => Some(PackDisablerUiAction::None),
        }
    }

    pub fn on_scroll(&mut self, delta_y: f64) {
        let len = match self.tab {
            PackDisablerTab::Whitelist => self.whitelist.len(),
            PackDisablerTab::Replacements => self.replacements.len(),
        };
        if len == 0 {
            self.scroll = 0;
            return;
        }
        if delta_y < 0.0 {
            self.scroll = (self.scroll + 1).min(len - 1);
        } else {
            self.scroll = self.scroll.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_url_matching_respects_mode() {
        let hp = "https://resourcepacks.hypixel.net/SkyBlock/8e430cda-e31e-47f1-9e9a-720ae153d472/97.zip";
        let other = "https://example.com/custom.zip";
        assert!(should_block_pack_url(PackBlockMode::HypixelOnly, hp));
        assert!(!should_block_pack_url(PackBlockMode::HypixelOnly, other));
        assert!(should_block_pack_url(PackBlockMode::AllServers, hp));
        assert!(should_block_pack_url(PackBlockMode::AllServers, other));
        assert!(!should_block_pack_url(PackBlockMode::AllServers, "ftp://bad/pack.zip"));
    }

    #[test]
    fn item_rewrite_prioritizes_uuid_then_id_then_whitelist() {
        let mut st = PackDisablerState::default();
        assert!(st.add_whitelist("gyrokinetic_wand"));
        assert!(st.is_whitelisted("GYROKINETIC_WAND"));

        st.upsert_replacement(
            ReplaceMatchKind::SkyBlockId,
            "HYPERION",
            "diamond_sword",
            "",
            "",
        );
        st.upsert_replacement(
            ReplaceMatchKind::Uuid,
            "1111-2222",
            "player_head",
            "Notch",
            "",
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepWhitelisted,
                Some("HYPERION"),
                Some("1111-2222"),
                Some("skyblock:weapons/hyperion"),
                None,
                true
            ),
            Some(ItemRewrite::Replace {
                target_item: "minecraft:player_head".to_owned(),
                item_model: None,
                skull_profile: Some(SkullProfileSpec::PlayerName("Notch".to_owned())),
            })
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepWhitelisted,
                Some("HYPERION"),
                Some("other-uuid"),
                Some("skyblock:weapons/hyperion"),
                None,
                true
            ),
            Some(ItemRewrite::Replace {
                target_item: "minecraft:diamond_sword".to_owned(),
                item_model: None,
                skull_profile: None,
            })
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepWhitelisted,
                Some("GYROKINETIC_WAND"),
                None,
                Some("skyblock:wands/gyrokinetic"),
                None,
                true
            ),
            None
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepWhitelisted,
                Some("ASPECT_OF_THE_VOID"),
                None,
                Some("skyblock:weapons/aotv"),
                None,
                true
            ),
            Some(ItemRewrite::StripModel)
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepAll,
                Some("ASPECT_OF_THE_VOID"),
                None,
                Some("skyblock:weapons/aotv"),
                None,
                true
            ),
            None
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::StripAll,
                Some("GYROKINETIC_WAND"),
                None,
                Some("skyblock:wands/gyrokinetic"),
                None,
                true
            ),
            Some(ItemRewrite::StripModel)
        );
    }

    #[test]
    fn keeps_ingame_runes_when_loaded_and_strips_missing_models() {
        let mut st = PackDisablerState::default();
        st.add_whitelist("FLOWING_FALL_RUNE;3");
        assert!(is_ingame_rune(Some("RUNE"), None));
        assert!(is_ingame_rune(Some("UNIQUE_RUNE"), None));
        assert!(is_ingame_rune(Some("ANTLERS_RUNE;3"), None));
        assert!(is_ingame_rune(None, Some("skyblock:cosmetics/antlers_rune")));
        assert!(is_ingame_rune(
            None,
            Some("hypixel_skyblock:item/cosmetic/taylor/fall26/flower_petal_8_tintable")
        ));
        assert!(!is_ingame_rune(Some("RUNE_SACK"), Some("skyblock:sacks/rune_bag")));
        assert!(!is_ingame_rune(Some("RUNEBOOK"), Some("skyblock:accessories/book")));
        assert!(!is_ingame_rune(Some("RUNIC_STAFF"), Some("skyblock:weapons/aurora_staff")));
        assert_eq!(
            format_rune_whitelist_key("flowing_fall", 3),
            Some("FLOWING_FALL_RUNE;3".to_owned())
        );
        assert_eq!(
            format_rune_whitelist_key("ANTLERS_RUNE", 1),
            Some("ANTLERS_RUNE;1".to_owned())
        );

        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::StripAll,
                Some("RUNE"),
                None,
                Some("skyblock:items/blood_rune"),
                None,
                true
            ),
            None
        );
        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::StripAll,
                None,
                None,
                Some("hypixel_skyblock:item/cosmetic/taylor/fall26/flower_petal_8_tintable"),
                None,
                true
            ),
            None
        );
        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepWhitelisted,
                Some("NECRON_BOOTS"),
                None,
                Some("hypixel_skyblock:item/armor/necron_boots"),
                Some("FLOWING_FALL_RUNE;3"),
                true
            ),
            None
        );
        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepAll,
                Some("RUNE"),
                None,
                Some("hypixel_skyblock:item/cosmetic/taylor/fall26/flower_petal_8_tintable"),
                Some("FLOWING_FALL_RUNE;3"),
                false
            ),
            Some(ItemRewrite::StripModel)
        );
        assert_eq!(
            st.resolve_item_rewrite(
                ModelStripMode::KeepWhitelisted,
                Some("FLOWING_FALL_RUNE;3"),
                None,
                Some("hypixel_skyblock:item/cosmetic/taylor/fall26/flower_petal_8_tintable"),
                Some("FLOWING_FALL_RUNE;3"),
                false
            ),
            Some(ItemRewrite::StripModel)
        );
    }

    #[test]
    fn skull_profile_handles_url_hash_base64_and_name() {
        assert_eq!(
            parse_skull_profile("Notch"),
            Some(SkullProfileSpec::PlayerName("Notch".to_owned()))
        );
        let url_spec = parse_skull_profile("https://textures.minecraft.net/texture/abcd");
        assert!(matches!(url_spec, Some(SkullProfileSpec::TextureBase64(_))));
        let hash_spec = parse_skull_profile(
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        );
        assert!(matches!(hash_spec, Some(SkullProfileSpec::TextureBase64(_))));
        let b64 = "eyJ0ZXh0dXJlcyI6eyJTS0lOIjp7InVybCI6Imh0dHA6Ly90ZXh0dXJlcy5taW5lY3JhZnQubmV0L3RleHR1cmUvMSJ9fX0=";
        assert_eq!(
            parse_skull_profile(b64),
            Some(SkullProfileSpec::TextureBase64(b64.to_owned()))
        );
    }

    #[test]
    fn json_round_trip_and_editor_interactions() {
        let mut st = PackDisablerState::default();
        st.add_whitelist("ice_spray_wand");
        st.upsert_replacement(
            ReplaceMatchKind::SkyBlockId,
            "BONZO_STAFF",
            "blaze_rod",
            "",
            "minecraft:blaze_rod",
        );
        let raw = st.to_json();
        let mut loaded = PackDisablerState::default();
        loaded.load_from_json(&raw);
        assert_eq!(loaded.whitelist, vec!["ICE_SPRAY_WAND".to_owned()]);
        assert_eq!(loaded.replacements.len(), 1);
        assert_eq!(loaded.replacements[0].target_item, "minecraft:blaze_rod");

        let screen = [640.0, 360.0];
        let layout = PackDisablerState::panel_layout(screen);
        let (input, add_btn, _, _) = PackDisablerState::whitelist_toolbar_rects(&layout);
        assert_eq!(
            loaded.on_mouse_down(screen, [input[0] + 4.0, input[1] + 4.0], 0),
            PackDisablerUiAction::None
        );
        for c in "last_breath".chars() {
            loaded.on_char(c);
        }
        assert_eq!(
            loaded.on_mouse_down(screen, [add_btn[0] + 4.0, add_btn[1] + 4.0], 0),
            PackDisablerUiAction::Dirty
        );
        assert!(loaded.is_whitelisted("LAST_BREATH"));

        assert_eq!(
            loaded.on_mouse_down(
                screen,
                [layout.tab_replacements[0] + 4.0, layout.tab_replacements[1] + 4.0],
                0
            ),
            PackDisablerUiAction::None
        );
        assert_eq!(loaded.tab, PackDisablerTab::Replacements);
        let (_, _, new_btn) = PackDisablerState::replace_toolbar_rects(&layout);
        assert_eq!(
            loaded.on_mouse_down(screen, [new_btn[0] + 4.0, new_btn[1] + 4.0], 0),
            PackDisablerUiAction::Dirty
        );
        assert_eq!(loaded.replacements.len(), 2);
        assert_eq!(loaded.selected_replacement, Some(1));
    }
}
