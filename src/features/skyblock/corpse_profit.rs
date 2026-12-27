//! #8 Corpse Profit — Glacite Mineshaft corpse loot parser, pricing, and Session/All-Time stats.

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::location::Island;
use crate::core::prices::PriceStore;
use crate::core::text::{clean_hypixel_text, roman_to_u32, short_format_coins};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::BTreeMap;

const SAVE_REL_PATH: &str = "feet/corpse-profit.json";
const LOOT_TIMEOUT_MS: u64 = 5_000;
const RESOURCEFUL_WINDOW_MS: u64 = 5_000;
const RESOURCEFUL_TEXT: &str = "LUCKY! Your Resourceful perk saved your key from being consumed!";

const PRICELESS_NAMES: &[&str] = &[
    "Glacite Powder",
    "Opal Crystal",
    "Onyx Crystal",
    "Aquamarine Crystal",
    "Peridot Crystal",
    "Citrine Crystal",
    "Ruby Crystal",
    "Jasper Crystal",
];

const NAME_TO_ID: &[(&str, &str)] = &[
    ("Shattered Locket", "SHATTERED_PENDANT"),
    ("Frostbitten Dye", "DYE_FROSTBITTEN"),
    ("Goblin Egg", "GOBLIN_EGG"),
    ("Green Goblin Egg", "GOBLIN_EGG_GREEN"),
    ("Blue Goblin Egg", "GOBLIN_EGG_BLUE"),
    ("Red Goblin Egg", "GOBLIN_EGG_RED"),
    ("Yellow Goblin Egg", "GOBLIN_EGG_YELLOW"),
    ("Dwarven O's Metallic Minis", "DWARVEN_OS_METALLIC_MINIS"),
    ("Frozen Scute", "FROZEN_SCUTE"),
    ("Caged Wisp", "CAGED_WISP"),
    ("Glacite Jewel", "GLACITE_JEWEL"),
    ("Glacite Amalgamation", "GLACITE_AMALGAMATION"),
    ("Bejeweled Handle", "BEJEWELED_HANDLE"),
    ("Suspicious Scrap", "SUSPICIOUS_SCRAP"),
    ("Enchanted Glacite", "ENCHANTED_GLACITE"),
    ("Enchanted Umber", "ENCHANTED_UMBER"),
    ("Enchanted Tungsten", "ENCHANTED_TUNGSTEN"),
    ("Refined Umber", "REFINED_UMBER"),
    ("Refined Tungsten", "REFINED_TUNGSTEN"),
    ("Refined Mithril", "REFINED_MITHRIL"),
    ("Refined Titanium", "REFINED_TITANIUM"),
    ("Mithril Plate", "MITHRIL_PLATE"),
    ("Umber Plate", "UMBER_PLATE"),
    ("Tungsten Plate", "TUNGSTEN_PLATE"),
    ("Skeleton Key", "SKELETON_KEY"),
    ("Tungsten Key", "TUNGSTEN_KEY"),
    ("Umber Key", "UMBER_KEY"),
];

const GEMSTONE_TIERS: &[&str] = &["ROUGH", "FLAWED", "FINE", "FLAWLESS", "PERFECT"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorpseScope {
    Session,
    AllTime,
}

impl CorpseScope {
    pub fn from_choice(choice: usize) -> Self {
        if choice == 1 {
            Self::AllTime
        } else {
            Self::Session
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Session => "Session",
            Self::AllTime => "All-Time",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CorpseKind {
    Lapis,
    Tungsten,
    Umber,
    Vanguard,
}

impl CorpseKind {
    pub const ALL: &'static [Self] = &[Self::Lapis, Self::Tungsten, Self::Umber, Self::Vanguard];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Lapis => "Lapis",
            Self::Tungsten => "Tungsten",
            Self::Umber => "Umber",
            Self::Vanguard => "Vanguard",
        }
    }

    pub const fn short_code(self) -> char {
        match self {
            Self::Lapis => 'L',
            Self::Tungsten => 'T',
            Self::Umber => 'U',
            Self::Vanguard => 'V',
        }
    }

    pub const fn key_id(self) -> Option<&'static str> {
        match self {
            Self::Lapis => None,
            Self::Tungsten => Some("TUNGSTEN_KEY"),
            Self::Umber => Some("UMBER_KEY"),
            Self::Vanguard => Some("SKELETON_KEY"),
        }
    }

    pub const fn key_name(self) -> Option<&'static str> {
        match self {
            Self::Lapis => None,
            Self::Tungsten => Some("Tungsten Key"),
            Self::Umber => Some("Umber Key"),
            Self::Vanguard => Some("Skeleton Key"),
        }
    }

    fn from_header(token: &str) -> Option<Self> {
        match token {
            "LAPIS" => Some(Self::Lapis),
            "TUNGSTEN" => Some(Self::Tungsten),
            "UMBER" => Some(Self::Umber),
            "VANGUARD" => Some(Self::Vanguard),
            _ => None,
        }
    }

    fn from_serde_name(name: &str) -> Option<Self> {
        match name {
            "LAPIS" => Some(Self::Lapis),
            "TUNGSTEN" => Some(Self::Tungsten),
            "UMBER" => Some(Self::Umber),
            "VANGUARD" => Some(Self::Vanguard),
            _ => None,
        }
    }

    const fn serde_name(self) -> &'static str {
        match self {
            Self::Lapis => "LAPIS",
            Self::Tungsten => "TUNGSTEN",
            Self::Umber => "UMBER",
            Self::Vanguard => "VANGUARD",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDrop {
    pub display_name: String,
    pub item_id: Option<String>,
    pub amount: u32,
    pub priceless: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CorpseChatReport {
    pub summary: String,
    pub hover_lines: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct CorpseStats {
    pub corpses: BTreeMap<CorpseKind, u64>,
    pub keys_used: BTreeMap<String, u64>,
    pub keys_saved: BTreeMap<String, u64>,
    pub items: BTreeMap<String, u64>,
    pub display_names: BTreeMap<String, String>,
}

impl CorpseStats {
    pub fn total_corpses(&self) -> u64 {
        self.corpses.values().sum()
    }

    pub fn record(&mut self, kind: CorpseKind, drops: &[ParsedDrop], key_consumed: bool) {
        *self.corpses.entry(kind).or_insert(0) += 1;
        for drop in drops {
            if drop.priceless {
                continue;
            }
            if let Some(id) = &drop.item_id {
                *self.items.entry(id.clone()).or_insert(0) += u64::from(drop.amount);
                self.display_names
                    .insert(id.clone(), drop.display_name.clone());
            }
        }
        if let Some(key_id) = kind.key_id() {
            if key_consumed {
                *self.keys_used.entry(key_id.to_owned()).or_insert(0) += 1;
            } else {
                *self.keys_saved.entry(key_id.to_owned()).or_insert(0) += 1;
            }
        }
    }

    pub fn clear(&mut self) {
        self.corpses.clear();
        self.keys_used.clear();
        self.keys_saved.clear();
        self.items.clear();
        self.display_names.clear();
    }

    pub fn to_json(&self) -> JsonValue {
        let corpses = self
            .corpses
            .iter()
            .filter(|(_, v)| **v > 0)
            .map(|(k, v)| (k.serde_name().to_owned(), JsonValue::Number(*v as f64)))
            .collect();
        let keys_used = self
            .keys_used
            .iter()
            .filter(|(_, v)| **v > 0)
            .map(|(k, v)| (k.clone(), JsonValue::Number(*v as f64)))
            .collect();
        let keys_saved = self
            .keys_saved
            .iter()
            .filter(|(_, v)| **v > 0)
            .map(|(k, v)| (k.clone(), JsonValue::Number(*v as f64)))
            .collect();
        let items = self
            .items
            .iter()
            .filter(|(_, v)| **v > 0)
            .map(|(k, v)| (k.clone(), JsonValue::Number(*v as f64)))
            .collect();
        let display_names = self
            .display_names
            .iter()
            .map(|(k, v)| (k.clone(), JsonValue::String(v.clone())))
            .collect();
        JsonValue::Object(vec![
            ("corpses".into(), JsonValue::Object(corpses)),
            ("keysUsed".into(), JsonValue::Object(keys_used)),
            ("keysSaved".into(), JsonValue::Object(keys_saved)),
            ("items".into(), JsonValue::Object(items)),
            ("displayNames".into(), JsonValue::Object(display_names)),
        ])
    }

    pub fn load_from_json(&mut self, value: &JsonValue) {
        self.clear();
        if let Some(entries) = value.get("corpses").and_then(JsonValue::as_object) {
            for (k, v) in entries {
                if let (Some(kind), Some(n)) = (CorpseKind::from_serde_name(k), v.as_f64())
                    && n.is_finite()
                    && n > 0.0
                {
                    self.corpses.insert(kind, n as u64);
                }
            }
        }
        load_u64_map(value.get("keysUsed"), &mut self.keys_used);
        load_u64_map(value.get("keysSaved"), &mut self.keys_saved);
        load_u64_map(value.get("items"), &mut self.items);
        if let Some(entries) = value.get("displayNames").and_then(JsonValue::as_object) {
            for (k, v) in entries {
                if let Some(s) = v.as_str() {
                    self.display_names.insert(k.clone(), s.to_owned());
                }
            }
        }
    }
}

fn load_u64_map(val: Option<&JsonValue>, out: &mut BTreeMap<String, u64>) {
    if let Some(entries) = val.and_then(JsonValue::as_object) {
        for (k, v) in entries {
            if let Some(n) = v.as_f64()
                && n.is_finite()
                && n > 0.0
            {
                out.insert(k.clone(), n as u64);
            }
        }
    }
}

fn to_upper_snake(s: &str) -> String {
    s.chars()
        .filter_map(|c| match c {
            '\'' => None,
            '-' | ' ' => Some('_'),
            other => Some(other.to_ascii_uppercase()),
        })
        .collect()
}

pub fn resolve_item_id(clean_name: &str, prices: &PriceStore) -> Option<String> {
    if let Some(&(_, id)) = NAME_TO_ID.iter().find(|(name, _)| *name == clean_name) {
        return Some(id.to_owned());
    }
    if let Some(without_suffix) = clean_name.strip_suffix(" Gemstone") {
        let mut parts = without_suffix.split_whitespace();
        if let (Some(tier), Some(gem), None) = (parts.next(), parts.next(), parts.next()) {
            let tier_up = tier.to_ascii_uppercase();
            if GEMSTONE_TIERS.contains(&tier_up.as_str())
                && gem.bytes().all(|b| b.is_ascii_alphabetic())
            {
                return Some(format!("{tier_up}_{}_GEM", gem.to_ascii_uppercase()));
            }
        }
    }
    if let Some(inner) = clean_name
        .strip_prefix("Enchanted Book (")
        .and_then(|s| s.strip_suffix(')'))
        && let Some((ench_raw, lvl_raw)) = inner.rsplit_once(' ')
        && let Some(lvl) = roman_to_u32(lvl_raw)
    {
        let ench = to_upper_snake(ench_raw.trim());
        let normal = format!("ENCHANTMENT_{ench}_{lvl}");
        let ultimate = format!("ENCHANTMENT_ULTIMATE_{ench}_{lvl}");
        if !prices.bazaar.is_empty() {
            if prices.bazaar.contains_key(&normal) || prices.item_ids.contains(&normal) {
                return Some(normal);
            }
            if prices.bazaar.contains_key(&ultimate) || prices.item_ids.contains(&ultimate) {
                return Some(ultimate);
            }
        }
        return Some(normal);
    }

    let guess = to_upper_snake(clean_name);
    if prices.bazaar.contains_key(&guess)
        || prices.item_ids.contains(&guess)
        || prices.lowest_bins.contains_key(&guess)
    {
        return Some(guess);
    }
    None
}

pub fn parse_loot_line(raw: &str, prices: &PriceStore) -> Option<ParsedDrop> {
    let trimmed = clean_hypixel_text(raw);
    if trimmed.is_empty()
        || trimmed.starts_with('+')
        || trimmed.eq_ignore_ascii_case("REWARDS")
        || trimmed
            .to_ascii_lowercase()
            .contains("heart of the mountain")
    {
        return None;
    }

    let (base_name, amount) = if let Some((left, right)) = trimmed.rsplit_once(" x") {
        let digits: String = right.chars().filter(|c| *c != ',').collect();
        if !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
            (left.trim(), digits.parse::<u32>().unwrap_or(1).max(1))
        } else {
            (trimmed.as_str(), 1)
        }
    } else {
        (trimmed.as_str(), 1)
    };

    let clean_name = base_name
        .trim_start_matches(|c: char| !c.is_alphanumeric())
        .trim();
    if clean_name.is_empty() {
        return None;
    }
    if PRICELESS_NAMES.contains(&clean_name) || clean_name.ends_with(" Crystal") {
        return Some(ParsedDrop {
            display_name: clean_name.to_owned(),
            item_id: None,
            amount,
            priceless: true,
        });
    }
    Some(ParsedDrop {
        display_name: clean_name.to_owned(),
        item_id: resolve_item_id(clean_name, prices),
        amount,
        priceless: false,
    })
}

fn unit_price(item_id: &str, prices: &PriceStore) -> Option<f64> {
    if let Some(&p) = prices.bazaar.get(item_id) {
        return Some(p);
    }
    prices.lowest_bins.get(item_id).copied()
}

fn signed_format(value: f64) -> String {
    if value >= 0.0 {
        format!("+{}", short_format_coins(value))
    } else {
        short_format_coins(value)
    }
}

pub fn in_glacite_area(area: Island, sidebar_lines: &[String]) -> bool {
    if area == Island::Mineshaft || area == Island::SinglePlayer {
        return true;
    }
    if area != Island::DwarvenMines {
        return false;
    }
    sidebar_lines.iter().any(|l| {
        let c = clean_hypixel_text(l);
        c.contains("Glacite Tunnels")
            || c.contains("Dwarven Base Camp")
            || c.contains("Great Glacite Lake")
            || c.contains("Fossil Research Center")
    })
}

#[derive(Debug, Default)]
pub struct CorpseProfitState {
    pub session: CorpseStats,
    pub total: CorpseStats,
    pub total_loaded: bool,
    pub total_dirty: bool,
    in_loot: bool,
    loot_started_ms: u64,
    current_kind: Option<CorpseKind>,
    current_key_saved: bool,
    key_saved_pending: bool,
    key_saved_at_ms: u64,
    pending_drops: Vec<ParsedDrop>,
}

impl CorpseProfitState {
    pub fn clear_capture(&mut self) {
        self.in_loot = false;
        self.loot_started_ms = 0;
        self.current_kind = None;
        self.current_key_saved = false;
        self.pending_drops.clear();
    }

    pub fn on_chat_message(
        &mut self,
        raw_msg: &str,
        area: Island,
        now_ms: u64,
        prices: &PriceStore,
        chat_profit: bool,
    ) -> (bool, Option<CorpseChatReport>) {
        if !self.in_loot && area != Island::Mineshaft && area != Island::SinglePlayer {
            return (false, None);
        }
        let clean = clean_hypixel_text(raw_msg);
        if clean.contains(RESOURCEFUL_TEXT) {
            if self.in_loot {
                self.current_key_saved = true;
            } else {
                self.key_saved_pending = true;
                self.key_saved_at_ms = now_ms;
            }
            return (false, None);
        }

        if let Some(kind_tok) = clean.strip_suffix(" CORPSE LOOT!")
            && let Some(kind) = CorpseKind::from_header(kind_tok.trim())
        {
            self.in_loot = true;
            self.loot_started_ms = now_ms;
            self.current_kind = Some(kind);
            self.current_key_saved = self.key_saved_pending
                && now_ms.saturating_sub(self.key_saved_at_ms) < RESOURCEFUL_WINDOW_MS;
            self.key_saved_pending = false;
            self.pending_drops.clear();
            return (true, None);
        }

        if !self.in_loot {
            return (false, None);
        }
        if now_ms.saturating_sub(self.loot_started_ms) > LOOT_TIMEOUT_MS {
            self.clear_capture();
            return (false, None);
        }

        let bar_count = clean.chars().filter(|&c| c == '▬').count();
        if bar_count >= 20 && clean.chars().all(|c| c == '▬') {
            let kind = self.current_kind;
            let drops = std::mem::take(&mut self.pending_drops);
            let key_consumed = !self.current_key_saved;
            self.clear_capture();
            if let Some(k) = kind {
                return (false, self.finish_corpse(k, &drops, key_consumed, prices, chat_profit));
            }
            return (false, None);
        }

        if let Some(drop) = parse_loot_line(raw_msg, prices) {
            self.pending_drops.push(drop);
        }
        (false, None)
    }

    fn finish_corpse(
        &mut self,
        kind: CorpseKind,
        drops: &[ParsedDrop],
        key_consumed: bool,
        prices: &PriceStore,
        chat_profit: bool,
    ) -> Option<CorpseChatReport> {
        self.session.record(kind, drops, key_consumed);
        self.total.record(kind, drops, key_consumed);
        self.total_dirty = true;
        if !chat_profit {
            return None;
        }

        let mut total_loot = 0.0;
        let mut priced: Vec<(f64, String)> = Vec::new();
        let mut unpriced: Vec<String> = Vec::new();
        let mut priceless: Vec<String> = Vec::new();

        for drop in drops {
            if drop.priceless {
                let tag = if drop.display_name == "Glacite Powder" {
                    format!("{}x Glacite Powder (powder)", drop.amount)
                } else {
                    format!("{}x {} (crystal)", drop.amount, drop.display_name)
                };
                priceless.push(tag);
                continue;
            }
            if let Some(unit) = drop.item_id.as_deref().and_then(|id| unit_price(id, prices))
                && unit > 0.0
            {
                let value = unit * f64::from(drop.amount);
                total_loot += value;
                priced.push((
                    value,
                    format!(
                        "+{} {}x {} ({} ea)",
                        short_format_coins(value),
                        drop.amount,
                        drop.display_name,
                        short_format_coins(unit)
                    ),
                ));
            } else {
                unpriced.push(format!("? {}x {} (no price)", drop.amount, drop.display_name));
            }
        }

        let key_cost = if key_consumed {
            kind.key_id()
                .and_then(|id| unit_price(id, prices))
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let net = total_loot - key_cost;

        priced.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut hover_lines: Vec<String> = priced.into_iter().map(|(_, s)| s).collect();
        hover_lines.extend(unpriced);
        hover_lines.extend(priceless);
        if let Some(key_name) = kind.key_name() {
            if key_consumed {
                hover_lines.push(format!("-{} {key_name}", short_format_coins(key_cost)));
            } else {
                hover_lines.push(format!("Saved {key_name} (Resourceful)"));
            }
        }
        hover_lines.push(format!("Net Profit: {}", signed_format(net)));

        let summary = format!(
            "Profit for {} Corpse: {} (hover)",
            kind.label(),
            signed_format(net)
        );
        Some(CorpseChatReport {
            summary,
            hover_lines,
        })
    }

    pub fn hud_lines(
        &self,
        scope: CorpseScope,
        top_drops: usize,
        prices: &PriceStore,
    ) -> Vec<String> {
        let stats = match scope {
            CorpseScope::Session => &self.session,
            CorpseScope::AllTime => &self.total,
        };
        let total_count = stats.total_corpses();
        if total_count == 0 {
            return Vec::new();
        }
        let breakdown: String = CorpseKind::ALL
            .iter()
            .filter_map(|&k| {
                let c = stats.corpses.get(&k).copied().unwrap_or(0);
                (c > 0).then(|| format!("{c}{}", k.short_code()))
            })
            .collect::<Vec<_>>()
            .join(" ");

        let mut total_loot = 0.0;
        let mut valued: Vec<(&str, u64, f64)> = Vec::new();
        for (id, &count) in &stats.items {
            if let Some(unit) = unit_price(id, prices) {
                let value = unit * count as f64;
                total_loot += value;
                let name = stats
                    .display_names
                    .get(id)
                    .map(String::as_str)
                    .unwrap_or(id.as_str());
                valued.push((name, count, value));
            }
        }
        let mut total_keys = 0.0;
        for (key_id, &count) in &stats.keys_used {
            if let Some(unit) = unit_price(key_id, prices) {
                total_keys += unit * count as f64;
            }
        }
        let net = total_loot - total_keys;
        let per_corpse = net / total_count as f64;

        let mut lines = vec![
            format!("Corpse Profit ({})", scope.label()),
            format!("Corpses: {total_count} ({breakdown})"),
            format!(
                "Loot: +{}  Keys: -{}",
                short_format_coins(total_loot),
                short_format_coins(total_keys)
            ),
            format!(
                "Net: {} ({}/corpse)",
                signed_format(net),
                short_format_coins(per_corpse)
            ),
        ];
        let saved: u64 = stats.keys_saved.values().sum();
        if saved > 0 {
            lines.push(format!("Keys Saved: {saved}"));
        }
        if top_drops > 0 && !valued.is_empty() {
            valued.sort_by(|a, b| b.2.total_cmp(&a.2));
            for (name, count, value) in valued.into_iter().take(top_drops) {
                lines.push(format!("· {count}x {name} +{}", short_format_coins(value)));
            }
        }
        lines
    }
}

pub fn load_total(files: &dyn ConfigFiles, state: &mut CorpseProfitState) {
    state.total_loaded = true;
    let Ok(path) = ConfigPath::new(SAVE_REL_PATH) else {
        return;
    };
    let Ok(bytes) = files.read(&path) else {
        return;
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return;
    };
    if let Ok(value) = parse_json(text) {
        state.total.load_from_json(&value);
    }
}

pub fn save_total(files: &dyn ConfigFiles, state: &CorpseProfitState) {
    let Ok(path) = ConfigPath::new(SAVE_REL_PATH) else {
        return;
    };
    let text = to_json_string(&state.total.to_json());
    let _ = files.write(&path, text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_ten_corpse_profit_cases() {
        let prices = PriceStore::default();
        assert_eq!(
            parse_loot_line("Fine Onyx Gemstone x2", &prices).and_then(|d| d.item_id),
            Some("FINE_ONYX_GEM".into())
        );
        assert_eq!(
            parse_loot_line("Flawless Peridot Gemstone", &prices).and_then(|d| d.item_id),
            Some("FLAWLESS_PERIDOT_GEM".into())
        );
        assert_eq!(
            parse_loot_line("Enchanted Book (Ice Cold I)", &prices).and_then(|d| d.item_id),
            Some("ENCHANTMENT_ICE_COLD_1".into())
        );
        assert_eq!(
            parse_loot_line("Shattered Locket", &prices).and_then(|d| d.item_id),
            Some("SHATTERED_PENDANT".into())
        );
        assert_eq!(
            parse_loot_line("Frostbitten Dye", &prices).and_then(|d| d.item_id),
            Some("DYE_FROSTBITTEN".into())
        );
        let egg = parse_loot_line("Blue Goblin Egg x3", &prices).expect("egg");
        assert_eq!(egg.item_id.as_deref(), Some("GOBLIN_EGG_BLUE"));
        assert_eq!(egg.amount, 3);
        assert_eq!(
            parse_loot_line("Dwarven O's Metallic Minis", &prices).and_then(|d| d.item_id),
            Some("DWARVEN_OS_METALLIC_MINIS".into())
        );
        let powder = parse_loot_line("Glacite Powder x4,500", &prices).expect("powder");
        assert!(powder.priceless);
        assert_eq!(powder.amount, 4500);
        let crystal = parse_loot_line("Opal Crystal", &prices).expect("crystal");
        assert!(crystal.priceless);
        assert!(parse_loot_line("+1,200 Heart of the Mountain XP", &prices).is_none());
    }

    #[test]
    fn captures_corpse_block_with_resourceful_and_stats_roundtrip() {
        let mut prices = PriceStore::default();
        prices.bazaar.insert("UMBER_KEY".into(), 1_000_000.0);
        prices.bazaar.insert("UMBER_PLATE".into(), 4_200_000.0);

        let mut st = CorpseProfitState::default();
        let bar = "▬".repeat(25);
        st.on_chat_message(RESOURCEFUL_TEXT, Island::Mineshaft, 1_000, &prices, true);
        st.on_chat_message("UMBER CORPSE LOOT!", Island::Mineshaft, 1_500, &prices, true);
        st.on_chat_message("  Umber Plate", Island::Mineshaft, 1_600, &prices, true);
        st.on_chat_message("  Glacite Powder x1,000", Island::Mineshaft, 1_700, &prices, true);
        let (_, report) = st.on_chat_message(&bar, Island::Mineshaft, 1_800, &prices, true);
        let report = report.expect("report emitted");
        assert!(report.summary.contains("Umber Corpse: +4.20M"));
        assert!(report.hover_lines.iter().any(|l| l.contains("Saved Umber Key")));

        let mut loaded = CorpseStats::default();
        loaded.load_from_json(&st.total.to_json());
        assert_eq!(loaded.total_corpses(), 1);
        assert_eq!(loaded.keys_saved.get("UMBER_KEY"), Some(&1));
        assert_eq!(loaded.items.get("UMBER_PLATE"), Some(&1));
        assert!(!loaded.items.is_empty());

        let hud = st.hud_lines(CorpseScope::Session, 5, &prices);
        assert!(hud.iter().any(|l| l.contains("Net: +4.20M")));
    }
}
