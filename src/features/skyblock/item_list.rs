use crate::core::json::parse_json;
use crate::core::prices::PriceStore;
use crate::core::text::{format_coins_commas, short_format_coins, strip_control_codes};
use crate::features::skyblock::item_catalog_data::ITEM_CATALOG_TSV;
use std::collections::HashSet;

pub const CELL_SIZE: f32 = 18.0;
pub const PANEL_MARGIN: f32 = 6.0;
pub const HEADER_HEIGHT: f32 = 12.0;
pub const SEARCH_HEIGHT: f32 = 16.0;

const PET_TIERS: &[&str] = &[
    "COMMON",
    "UNCOMMON",
    "RARE",
    "EPIC",
    "LEGENDARY",
    "MYTHIC",
];

pub fn eval_calculator(input: &str) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let has_op = trimmed
        .chars()
        .any(|c| matches!(c, '+' | '-' | '*' | '/' | '(' | ')'));
    if !has_op {
        return None;
    }
    let mut parser = CalcParser {
        bytes: trimmed.as_bytes(),
        pos: 0,
    };
    let val = parser.parse_expr()?;
    parser.skip_ws();
    if parser.pos != parser.bytes.len() || !val.is_finite() {
        return None;
    }
    Some(val)
}

struct CalcParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> CalcParser<'a> {
    fn skip_ws(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.pos += 1;
        }
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut left = self.parse_term()?;
        loop {
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b'+') => {
                    self.pos += 1;
                    left += self.parse_term()?;
                }
                Some(b'-') => {
                    self.pos += 1;
                    left -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(left)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut left = self.parse_factor()?;
        loop {
            self.skip_ws();
            match self.bytes.get(self.pos) {
                Some(b'*') => {
                    self.pos += 1;
                    left *= self.parse_factor()?;
                }
                Some(b'/') => {
                    self.pos += 1;
                    let r = self.parse_factor()?;
                    if r.abs() < 1e-12 {
                        return None;
                    }
                    left /= r;
                }
                _ => break,
            }
        }
        Some(left)
    }

    fn parse_factor(&mut self) -> Option<f64> {
        self.skip_ws();
        match self.bytes.get(self.pos) {
            Some(b'-') => {
                self.pos += 1;
                Some(-self.parse_factor()?)
            }
            Some(b'+') => {
                self.pos += 1;
                self.parse_factor()
            }
            Some(b'(') => {
                self.pos += 1;
                let v = self.parse_expr()?;
                self.skip_ws();
                if self.bytes.get(self.pos) == Some(&b')') {
                    self.pos += 1;
                    Some(v)
                } else {
                    None
                }
            }
            _ => self.parse_number(),
        }
    }

    fn parse_number(&mut self) -> Option<f64> {
        self.skip_ws();
        let start = self.pos;
        let mut seen_dot = false;
        while let Some(&b) = self.bytes.get(self.pos) {
            if b.is_ascii_digit() || b == b',' {
                self.pos += 1;
            } else if b == b'.' && !seen_dot {
                seen_dot = true;
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return None;
        }
        let num_str: String = std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()?
            .replace(',', "");
        let mut val = num_str.parse::<f64>().ok()?;
        match self.bytes.get(self.pos) {
            Some(b'k' | b'K') => {
                self.pos += 1;
                val *= 1_000.0;
            }
            Some(b'm' | b'M') => {
                self.pos += 1;
                val *= 1_000_000.0;
            }
            Some(b'b' | b'B') => {
                self.pos += 1;
                val *= 1_000_000_000.0;
            }
            _ => {}
        }
        Some(val)
    }
}

#[derive(Debug, Clone)]
pub struct CatalogEntry {
    pub id: String,
    pub display_name: String,
    pub clean_name: String,
    pub lore: Vec<String>,
    pub lore_search: String,
    pub type_search: String,
    pub mc_item: String,
    pub dyed_color: Option<u32>,
    pub glint: bool,
    pub skull_hash: Option<String>,
}

fn unescape_lore_line(raw: &str) -> String {
    if !raw.contains('\\') {
        return raw.to_owned();
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn split_escaped_lore(encoded: &str) -> Vec<String> {
    if encoded.is_empty() {
        return Vec::new();
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    let mut chars = encoded.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => {
                    lines.push(std::mem::take(&mut current));
                }
                Some('\\') => current.push('\\'),
                Some(other) => {
                    current.push('\\');
                    current.push(other);
                }
                None => current.push('\\'),
            }
        } else {
            current.push(c);
        }
    }
    lines.push(current);
    lines
}

fn parse_meta(meta: &str) -> (bool, Option<u32>) {
    if meta.is_empty() {
        return (false, None);
    }
    let mut glint = false;
    let mut dyed_color = None;
    for part in meta.split(':') {
        if part == "g" {
            glint = true;
        } else if part.len() == 6
            && let Ok(rgb) = u32::from_str_radix(part, 16)
        {
            dyed_color = Some(rgb);
        }
    }
    (glint, dyed_color)
}

fn compute_search_fields(id: &str, display_name: &str, lore: &[String]) -> (String, String, String) {
    let mut plain_name = strip_control_codes(display_name).into_owned();
    if plain_name == "Enchanted Book" && id.contains(';') {
        for line in lore {
            let cl = strip_control_codes(line);
            let trimmed = cl.trim();
            if !trimmed.is_empty() && trimmed != "Combinable in Anvil" {
                plain_name = trimmed.to_owned();
                break;
            }
        }
    }
    let mut lore_search = String::new();
    let mut last_non_blank = String::new();
    for (i, line) in lore.iter().enumerate() {
        let plain = strip_control_codes(line);
        if i > 0 {
            lore_search.push('\n');
        }
        lore_search.push_str(&plain.to_ascii_lowercase());
        let trimmed = plain.trim();
        if !trimmed.is_empty() {
            last_non_blank = trimmed.to_ascii_lowercase();
        }
    }
    (plain_name.to_ascii_lowercase(), lore_search, last_non_blank)
}

pub fn parse_embedded_catalog(tsv: &str) -> Vec<CatalogEntry> {
    let mut out = Vec::new();
    for line in tsv.lines() {
        if line.is_empty() {
            continue;
        }
        let mut fields = line.split('\t');
        let Some(id_raw) = fields.next() else {
            continue;
        };
        let Some(name_raw) = fields.next() else {
            continue;
        };
        let Some(mc_item_raw) = fields.next() else {
            continue;
        };
        let meta_raw = fields.next().unwrap_or("");
        let skull_raw = fields.next().unwrap_or("");
        let lore_raw = fields.next().unwrap_or("");

        let id = unescape_lore_line(id_raw);
        let display_name = unescape_lore_line(name_raw);
        let mc_item = unescape_lore_line(mc_item_raw);
        let (glint, dyed_color) = parse_meta(meta_raw);
        let skull_hash = if skull_raw.is_empty() {
            None
        } else {
            Some(unescape_lore_line(skull_raw))
        };
        let lore = split_escaped_lore(lore_raw);
        let (clean_name, lore_search, type_search) =
            compute_search_fields(&id, &display_name, &lore);

        out.push(CatalogEntry {
            id,
            display_name,
            clean_name,
            lore,
            lore_search,
            type_search,
            mc_item,
            dyed_color,
            glint,
            skull_hash,
        });
    }
    out
}

pub fn pretty_item_name(id: &str) -> String {
    id.split('_')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => {
                    format!(
                        "{}{}",
                        first.to_ascii_uppercase(),
                        chars.as_str().to_ascii_lowercase()
                    )
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    let mut i = 0;
    while i + 3 <= input.len() {
        let n = (u32::from(input[i]) << 16)
            | (u32::from(input[i + 1]) << 8)
            | u32::from(input[i + 2]);
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        out.push(TABLE[(n & 0x3f) as usize] as char);
        i += 3;
    }
    match input.len() - i {
        1 => {
            let n = u32::from(input[i]) << 16;
            out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
            out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
            out.push('=');
            out.push('=');
        }
        2 => {
            let n = (u32::from(input[i]) << 16) | (u32::from(input[i + 1]) << 8);
            out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
            out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
            out.push('=');
        }
        _ => {}
    }
    out
}

pub fn build_skull_texture_b64(hash: &str) -> String {
    if let Some(raw) = hash.strip_prefix("b64:") {
        return raw.to_owned();
    }
    let json = format!(
        r#"{{"textures":{{"SKIN":{{"url":"http://textures.minecraft.net/texture/{hash}"}}}}}}"#
    );
    base64_encode(json.as_bytes())
}

fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

pub fn deterministic_uuid_ints(seed: &str) -> [i32; 4] {
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    for &b in seed.as_bytes() {
        h1 ^= u64::from(b);
        h1 = h1.wrapping_mul(0x0100_0000_01b3);
        h2 = h2.wrapping_mul(0x0100_0000_01b3);
        h2 ^= u64::from(b);
    }
    let a = splitmix64(h1);
    let b = splitmix64(h2);
    [
        (a >> 32) as i32,
        a as i32,
        (b >> 32) as i32,
        b as i32,
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SearchField {
    Text,
    Lore,
    Type,
    Id,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct SearchTerm {
    field: SearchField,
    text: String,
    inverted: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchQuery {
    groups: Vec<Vec<SearchTerm>>,
}

fn split_search_tokens(part: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let bytes = part.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'"' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'"' {
                i += 1;
            }
            tokens.push(&part[start..i]);
            if i < bytes.len() && bytes[i] == b'"' {
                i += 1;
            }
        } else {
            let start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            tokens.push(&part[start..i]);
        }
    }
    tokens
}

impl SearchQuery {
    pub fn parse(query: &str) -> Self {
        let groups = query
            .split('|')
            .map(|part| {
                split_search_tokens(part)
                    .into_iter()
                    .filter_map(parse_search_term)
                    .collect::<Vec<_>>()
            })
            .filter(|g| !g.is_empty())
            .collect();
        Self { groups }
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty()
    }
}

fn parse_search_term(raw: &str) -> Option<SearchTerm> {
    let mut s = raw;
    let mut inverted = false;
    if let Some(rest) = s.strip_prefix('-') {
        inverted = true;
        s = rest;
    }
    let field = if let Some(rest) = s.strip_prefix('#') {
        s = rest;
        SearchField::Lore
    } else if let Some(rest) = s.strip_prefix('@') {
        s = rest;
        SearchField::Type
    } else if let Some(rest) = s.strip_prefix('*') {
        s = rest;
        SearchField::Id
    } else {
        SearchField::Text
    };
    if field != SearchField::Text
        && let Some(rest) = s.strip_prefix('-')
    {
        inverted = true;
        s = rest;
    }
    if s.is_empty() {
        return None;
    }
    Some(SearchTerm {
        field,
        text: s.to_ascii_lowercase(),
        inverted,
    })
}

fn term_matches(
    term: &SearchTerm,
    clean_name_lc: &str,
    lore_lc: &str,
    type_lc: &str,
    id_lc: &str,
) -> bool {
    let hit = match term.field {
        SearchField::Text => clean_name_lc.contains(&term.text) || lore_lc.contains(&term.text),
        SearchField::Lore => lore_lc.contains(&term.text),
        SearchField::Type => type_lc.contains(&term.text),
        SearchField::Id => id_lc.contains(&term.text),
    };
    hit != term.inverted
}

pub fn matches_entry(entry: &CatalogEntry, query: &SearchQuery) -> bool {
    if query.is_empty() {
        return true;
    }
    let id_lc = entry.id.to_ascii_lowercase();
    query.groups.iter().any(|group| {
        group.iter().all(|term| {
            term_matches(
                term,
                &entry.clean_name,
                &entry.lore_search,
                &entry.type_search,
                &id_lc,
            )
        })
    })
}

pub fn rank_entry(entry: &CatalogEntry, query: &SearchQuery) -> u8 {
    let mut best = 3u8;
    for group in &query.groups {
        for term in group {
            if term.field == SearchField::Text && !term.inverted {
                let r = if entry.clean_name.starts_with(&term.text) {
                    0
                } else if entry.clean_name.contains(&term.text) {
                    1
                } else {
                    2
                };
                best = best.min(r);
            }
        }
    }
    if best == 3 { 0 } else { best }
}

pub fn matches_stack_search(name: &str, lore: &[String], id: &str, query: &SearchQuery) -> bool {
    if query.is_empty() {
        return true;
    }
    let name_lc = strip_control_codes(name).to_ascii_lowercase();
    let mut lore_lc = String::new();
    let mut type_lc = String::new();
    for (i, line) in lore.iter().enumerate() {
        let plain = strip_control_codes(line);
        if i > 0 {
            lore_lc.push('\n');
        }
        lore_lc.push_str(&plain.to_ascii_lowercase());
        let trimmed = plain.trim();
        if !trimmed.is_empty() {
            type_lc = trimmed.to_ascii_lowercase();
        }
    }
    let id_lc = id.to_ascii_lowercase();
    query.groups.iter().any(|group| {
        group
            .iter()
            .all(|term| term_matches(term, &name_lc, &lore_lc, &type_lc, &id_lc))
    })
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridLayout {
    pub panel_rect: [f32; 4],
    pub header_rect: [f32; 4],
    pub grid_rect: [f32; 4],
    pub search_rect: [f32; 4],
    pub cols: usize,
    pub rows: usize,
}

impl GridLayout {
    pub fn per_page(&self) -> usize {
        self.cols * self.rows
    }

    pub fn cell_pos(&self, index_in_page: usize) -> [f32; 2] {
        let col = (index_in_page % self.cols) as f32;
        let row = (index_in_page / self.cols) as f32;
        [
            self.grid_rect[0] + col * CELL_SIZE,
            self.grid_rect[1] + row * CELL_SIZE,
        ]
    }

    pub fn index_at(&self, mouse: [f32; 2], page: usize, total: usize) -> Option<usize> {
        let [gx, gy, gw, gh] = self.grid_rect;
        if mouse[0] < gx || mouse[0] >= gx + gw || mouse[1] < gy || mouse[1] >= gy + gh {
            return None;
        }
        let col = ((mouse[0] - gx) / CELL_SIZE).floor() as usize;
        let row = ((mouse[1] - gy) / CELL_SIZE).floor() as usize;
        if col >= self.cols || row >= self.rows {
            return None;
        }
        let idx = page.saturating_mul(self.per_page()) + row * self.cols + col;
        (idx < total).then_some(idx)
    }
}

pub fn compute_layout(
    screen_size: [f32; 2],
    container_right_x: f32,
    max_cols: usize,
) -> Option<GridLayout> {
    let free_left = container_right_x + PANEL_MARGIN;
    let available_w = (screen_size[0] - PANEL_MARGIN - free_left).max(0.0);
    let mut cols = (available_w / CELL_SIZE).floor() as usize;
    if max_cols > 0 {
        cols = cols.min(max_cols);
    }
    if cols < 3 {
        let fallback_cols = (screen_size[0] * 0.25 / CELL_SIZE).floor() as usize;
        cols = fallback_cols.max(3);
        if max_cols > 0 {
            cols = cols.min(max_cols.max(3));
        }
    }
    let rows = ((screen_size[1] - 28.0 - PANEL_MARGIN - HEADER_HEIGHT) / CELL_SIZE).floor() as isize;
    if cols < 3 || rows < 2 {
        return None;
    }
    let rows = rows as usize;
    let grid_w = cols as f32 * CELL_SIZE;
    let grid_h = rows as f32 * CELL_SIZE;
    let x0 = (screen_size[0] - PANEL_MARGIN - grid_w).max(0.0);
    let y0 = PANEL_MARGIN;
    let grid_y = y0 + HEADER_HEIGHT;
    let search_y = (screen_size[1] - 22.0).max(grid_y + grid_h + 2.0);
    let panel_rect = [
        x0 - 2.0,
        y0 - 2.0,
        grid_w + 4.0,
        (search_y + SEARCH_HEIGHT + 2.0 - (y0 - 2.0)).max(grid_h + HEADER_HEIGHT + 4.0),
    ];
    let header_rect = [x0, y0, grid_w, HEADER_HEIGHT - 2.0];
    let grid_rect = [x0, grid_y, grid_w, grid_h];
    let search_rect = [x0, search_y, grid_w, SEARCH_HEIGHT];
    Some(GridLayout {
        panel_rect,
        header_rect,
        grid_rect,
        search_rect,
        cols,
        rows,
    })
}

fn parse_pet_id(id: &str) -> Option<(&str, &str)> {
    let (pet_type, tier_str) = id.split_once(';')?;
    if pet_type.is_empty()
        || !pet_type
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
    {
        return None;
    }
    if tier_str.len() != 1 {
        return None;
    }
    let idx = (tier_str.as_bytes()[0].checked_sub(b'0')?) as usize;
    let tier = *PET_TIERS.get(idx)?;
    Some((pet_type, tier))
}

fn format_price_line(kind: &str, price: f64) -> String {
    if price <= 0.0 {
        format!("§6{kind}: §7none")
    } else {
        format!("§6{kind}: §e{}", format_coins_commas(price))
    }
}

pub fn tooltip_legacy_lines(
    entry: &CatalogEntry,
    prices: &PriceStore,
    price_on_hover: bool,
    pet_prices: bool,
) -> Vec<String> {
    let mut lines = Vec::with_capacity(entry.lore.len() + 4);
    lines.push(entry.display_name.clone());
    for l in &entry.lore {
        lines.push(l.clone());
    }
    if let Some((ptype, ptier)) = parse_pet_id(&entry.id)
        && pet_prices
    {
        for lvl in [1u32, 100u32] {
            let key = format!("PET_{ptype}|{ptier}|{lvl}");
            let price_txt = prices
                .price_cached(&key)
                .map(|p| format!("§e{}", format_coins_commas(p)))
                .unwrap_or_else(|| "§7?".to_owned());
            lines.push(format!("§6Lvl {lvl} BIN: {price_txt}"));
        }
    } else if price_on_hover {
        if let Some((buy, sell)) = prices.bazaar_orders(&entry.id) {
            lines.push(format_price_line("Buy Order", buy));
            lines.push(format_price_line("Sell Order", sell));
        } else if let Some(bin) = prices.price_cached(&entry.id) {
            lines.push(format_price_line("Lowest BIN", bin));
        }
    }
    lines.push(format!("§8{}", entry.id));
    lines
}

pub fn format_dungeon_quality(
    base_stat_boost: Option<i32>,
    item_tier: Option<i32>,
) -> Vec<(String, u32)> {
    let mut lines = Vec::new();
    if let Some(q) = base_stat_boost
        && (1..=50).contains(&q)
    {
        let col = if q == 50 { 0xFFFF_5555 } else { 0xFFAA_AAAA };
        lines.push((format!("Item Quality: {q}/50"), col));
    }
    if let Some(t) = item_tier
        && (1..=10).contains(&t)
    {
        let col = if t == 10 { 0xFFFF_5555 } else { 0xFFAA_AAAA };
        lines.push((format!("Tier: {t}/10"), col));
    }
    lines
}

pub fn format_dye_hex(rgb: u32) -> String {
    format!("Color: #{:06X}", rgb & 0x00FF_FFFF)
}

pub fn parse_pet_info(json_str: &str) -> Option<(String, String)> {
    let val = parse_json(json_str).ok()?;
    let pet_type = val.get("type")?.as_str()?.to_owned();
    let tier = val.get("tier")?.as_str()?.to_owned();
    Some((pet_type, tier))
}

#[derive(Debug, Default)]
pub struct ItemListState {
    pub query: String,
    pub parsed_query: SearchQuery,
    pub search_focused: bool,
    pub last_search_click_ms: u64,
    pub page: usize,
    pub catalog: Vec<CatalogEntry>,
    pub catalog_loaded: bool,
    known_ids: HashSet<String>,
    catalog_key: (usize, usize, usize),
    catalog_version: u64,
    filtered_indices: Vec<usize>,
    filtered_key: (u64, String),
    pub last_layout: Option<GridLayout>,
    pub last_panel_rect: Option<[f32; 4]>,
    pub last_header_rect: Option<[f32; 4]>,
    pub last_search_rect: Option<[f32; 4]>,
}

impl ItemListState {
    pub fn ensure_catalog(&mut self, prices: &PriceStore) {
        if !self.catalog_loaded {
            self.catalog = parse_embedded_catalog(ITEM_CATALOG_TSV);
            self.known_ids = self.catalog.iter().map(|e| e.id.clone()).collect();
            self.catalog_loaded = true;
            self.catalog_version = self.catalog_version.wrapping_add(1);
        }
        let key = (
            prices.bazaar.len(),
            prices.lowest_bins.len(),
            prices.accessories.len(),
        );
        if key != self.catalog_key {
            self.catalog_key = key;
            let mut added = false;
            for id in prices
                .bazaar
                .keys()
                .chain(prices.lowest_bins.keys())
            {
                if self.known_ids.insert(id.clone()) {
                    let name = pretty_item_name(id);
                    let clean_name = name.to_ascii_lowercase();
                    self.catalog.push(CatalogEntry {
                        id: id.clone(),
                        display_name: name,
                        clean_name,
                        lore: Vec::new(),
                        lore_search: String::new(),
                        type_search: String::new(),
                        mc_item: "paper".to_owned(),
                        dyed_color: None,
                        glint: false,
                        skull_hash: None,
                    });
                    added = true;
                }
            }
            for info in prices.accessories.values() {
                if self.known_ids.insert(info.id.clone()) {
                    let clean_name = info.name.to_ascii_lowercase();
                    self.catalog.push(CatalogEntry {
                        id: info.id.clone(),
                        display_name: info.name.clone(),
                        clean_name,
                        lore: Vec::new(),
                        lore_search: String::new(),
                        type_search: String::new(),
                        mc_item: "player_head".to_owned(),
                        dyed_color: None,
                        glint: false,
                        skull_hash: None,
                    });
                    added = true;
                }
            }
            if added {
                self.catalog_version = self.catalog_version.wrapping_add(1);
            }
        }
        self.ensure_filtered();
    }

    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.page = 0;
        if eval_calculator(&self.query).is_some() {
            self.parsed_query = SearchQuery::default();
        } else {
            self.parsed_query = SearchQuery::parse(&self.query);
        }
    }

    pub fn ensure_filtered(&mut self) {
        let key_changed = self.filtered_key.0 != self.catalog_version
            || self.filtered_key.1 != self.query;
        if !key_changed {
            return;
        }
        self.filtered_key = (self.catalog_version, self.query.clone());
        if eval_calculator(&self.query).is_some() {
            self.parsed_query = SearchQuery::default();
        } else {
            self.parsed_query = SearchQuery::parse(&self.query);
        }
        if self.parsed_query.is_empty() {
            self.filtered_indices = (0..self.catalog.len()).collect();
            return;
        }
        let mut ranked: Vec<(u8, usize)> = self
            .catalog
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                matches_entry(e, &self.parsed_query).then_some((rank_entry(e, &self.parsed_query), i))
            })
            .collect();
        ranked.sort_by_key(|&(rank, idx)| (rank, idx));
        self.filtered_indices = ranked.into_iter().map(|(_, idx)| idx).collect();
    }

    pub fn filtered_indices(&self) -> &[usize] {
        &self.filtered_indices
    }

    pub fn filtered_len(&self) -> usize {
        self.filtered_indices.len()
    }

    pub fn page_count(&self, per_page: usize) -> usize {
        if per_page == 0 {
            return 1;
        }
        self.filtered_indices.len().div_ceil(per_page).max(1)
    }

    pub fn next_page(&mut self, per_page: usize) {
        let pages = self.page_count(per_page);
        self.page = (self.page + 1) % pages;
    }

    pub fn prev_page(&mut self, per_page: usize) {
        let pages = self.page_count(per_page);
        self.page = (self.page + pages - 1) % pages;
    }

    pub fn calc_preview(&self) -> Option<String> {
        let val = eval_calculator(&self.query)?;
        Some(format!("= {}", short_format_coins(val)))
    }

    pub fn clear_layout(&mut self) {
        self.last_layout = None;
        self.last_panel_rect = None;
        self.last_header_rect = None;
        self.last_search_rect = None;
    }

    pub fn on_search_click(
        &mut self,
        button: i32,
        now_ms: u64,
        search_inventory: bool,
    ) -> Option<bool> {
        if button == 0 {
            self.search_focused = true;
            if self.last_search_click_ms > 0
                && now_ms.saturating_sub(self.last_search_click_ms) < 300
            {
                self.last_search_click_ms = 0;
                return Some(!search_inventory);
            }
            self.last_search_click_ms = now_ms;
            return None;
        }
        if button == 1 {
            self.search_focused = false;
            self.last_search_click_ms = 0;
            if !self.query.is_empty() {
                self.set_query(String::new());
                return None;
            }
            if search_inventory {
                return Some(false);
            }
        }
        None
    }

    pub fn on_search_escape(&mut self, search_inventory: bool) -> Option<bool> {
        self.search_focused = false;
        self.last_search_click_ms = 0;
        if !self.query.is_empty() {
            self.set_query(String::new());
            return None;
        }
        search_inventory.then_some(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_skyblock_calculator_expressions() {
        assert_eq!(eval_calculator("10m * 2 + 500k"), Some(20_500_000.0));
        assert_eq!(eval_calculator("(1.5b - 500m) / 2"), Some(500_000_000.0));
        assert_eq!(eval_calculator("10 / 0"), None);
        assert_eq!(eval_calculator("hyperion"), None);
        assert_eq!(eval_calculator("123"), None);
    }

    #[test]
    fn search_double_click_right_click_and_escape_exit_inventory_search() {
        let mut st = ItemListState::default();
        assert_eq!(st.on_search_click(0, 1000, true), None);
        assert!(st.search_focused);
        assert_eq!(st.on_search_click(0, 1200, true), Some(false));
        assert_eq!(st.on_search_click(0, 1300, false), None);
        assert_eq!(st.on_search_click(0, 1500, false), Some(true));

        st.set_query("emerald".to_owned());
        assert_eq!(st.on_search_click(1, 2000, true), None);
        assert!(!st.search_focused);
        assert!(st.query.is_empty());
        assert_eq!(st.on_search_click(1, 2200, true), Some(false));

        st.search_focused = true;
        st.set_query("necron".to_owned());
        assert_eq!(st.on_search_escape(true), None);
        assert!(!st.search_focused);
        assert!(st.query.is_empty());
        st.search_focused = true;
        assert_eq!(st.on_search_escape(true), Some(false));
        assert!(!st.search_focused);
    }

    #[test]
    fn embedded_catalog_parses_with_expected_items() {
        let entries = parse_embedded_catalog(ITEM_CATALOG_TSV);
        assert!(entries.len() > 8000, "expected >8000 items, got {}", entries.len());
        let hyp = entries
            .iter()
            .find(|e| e.id == "HYPERION")
            .expect("HYPERION must be in catalog");
        assert_eq!(hyp.mc_item, "iron_sword");
        assert!(!hyp.lore.is_empty());

        let necr_helm = entries
            .iter()
            .find(|e| e.id == "POWER_WITHER_HELMET")
            .expect("POWER_WITHER_HELMET (Necron's Helmet) must be in catalog");
        assert_eq!(necr_helm.mc_item, "player_head");
        assert!(necr_helm.skull_hash.is_some());
        assert!(entries.iter().any(|e| e.glint));
        assert!(entries.iter().any(|e| e.dyed_color.is_some()));
    }

    #[test]
    fn encodes_skull_texture_and_deterministic_uuid() {
        let b64 = build_skull_texture_b64("abc123");
        assert!(!b64.is_empty());
        assert_eq!(build_skull_texture_b64("b64:RAWDATA"), "RAWDATA");
        let u1 = deterministic_uuid_ints("abc123");
        let u2 = deterministic_uuid_ints("abc123");
        let u3 = deterministic_uuid_ints("def456");
        assert_eq!(u1, u2);
        assert_ne!(u1, u3);
    }

    #[test]
    fn rei_style_search_filters_and_ranks() {
        let tsv = concat!(
            "HYPERION\t§6Hyperion\tiron_sword\tg\t\t§7Damage: §c+260\\n§6MYTHIC DUNGEON SWORD\n",
            "ASPECT_OF_THE_VOID\t§5Aspect of the Void\tdiamond_shovel\tg\t\t§7Teleport ahead\\n§5EPIC SWORD\n",
            "NECRON_HELMET\t§6Necron's Helmet\tplayer_head\t\tdeadbeef\t§7Strength: +40\\n§6LEGENDARY DUNGEON HELMET\n",
        );
        let entries = parse_embedded_catalog(tsv);

        let q1 = SearchQuery::parse("\"aspect of the void\"");
        assert!(matches_entry(&entries[1], &q1));
        assert!(!matches_entry(&entries[0], &q1));

        let q2 = SearchQuery::parse("#teleport");
        assert!(matches_entry(&entries[1], &q2));
        assert!(!matches_entry(&entries[0], &q2));

        let q3 = SearchQuery::parse("@helmet");
        assert!(matches_entry(&entries[2], &q3));
        assert!(!matches_entry(&entries[0], &q3));

        let q4 = SearchQuery::parse("*necron");
        assert!(matches_entry(&entries[2], &q4));
        assert!(!matches_entry(&entries[0], &q4));

        let q5 = SearchQuery::parse("dungeon -helmet");
        assert!(matches_entry(&entries[0], &q5));
        assert!(!matches_entry(&entries[2], &q5));

        let q6 = SearchQuery::parse("hyperion | *necron");
        assert!(matches_entry(&entries[0], &q6));
        assert!(!matches_entry(&entries[1], &q6));
        assert!(matches_entry(&entries[2], &q6));

        assert!(matches_stack_search(
            "§6Hyperion",
            &["§7Damage: +260".into(), "§6MYTHIC SWORD".into()],
            "HYPERION",
            &SearchQuery::parse("#damage @sword *hyperion")
        ));
    }

    #[test]
    fn layout_hit_testing_and_tooltip_lines() {
        let layout = compute_layout([480.0, 270.0], 320.0, 0).expect("valid layout");
        assert!(layout.cols >= 3 && layout.rows >= 2);
        let pos0 = layout.cell_pos(0);
        assert_eq!(layout.index_at([pos0[0] + 1.0, pos0[1] + 1.0], 0, 200), Some(0));
        let pos5 = layout.cell_pos(5);
        assert_eq!(layout.index_at([pos5[0] + 2.0, pos5[1] + 2.0], 1, 200), Some(layout.per_page() + 5));
        assert_eq!(layout.index_at([0.0, 0.0], 0, 200), None);

        let entry = parse_embedded_catalog("HYPERION\t§6Hyperion\tiron_sword\tg\t\t§7Damage: +260\n")
            .pop()
            .unwrap();
        let mut prices = PriceStore::default();
        prices.lowest_bins.insert("HYPERION".into(), 1_500_000_000.0);
        let lines = tooltip_legacy_lines(&entry, &prices, true, true);
        assert_eq!(lines[0], "§6Hyperion");
        assert_eq!(lines[1], "§7Damage: +260");
        assert_eq!(lines[2], "§6Lowest BIN: §e1,500,000,000");
        assert_eq!(lines[3], "§8HYPERION");

        assert_eq!(
            format_dungeon_quality(Some(50), Some(7)),
            vec![
                ("Item Quality: 50/50".into(), 0xFFFF_5555),
                ("Tier: 7/10".into(), 0xFFAA_AAAA),
            ]
        );
        assert_eq!(format_dye_hex(0xFF00AA), "Color: #FF00AA");
        assert_eq!(
            parse_pet_info(r#"{"type":"GOLDEN_DRAGON","tier":"LEGENDARY"}"#),
            Some(("GOLDEN_DRAGON".into(), "LEGENDARY".into()))
        );
    }
}
