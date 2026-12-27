//! #25 Sack Value — instant-sell value breakdown & tooltips for Hypixel sacks (`SackValue.kt`).

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::prices::PriceStore;
use crate::core::text::{clean_hypixel_text, short_format_coins};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::HashMap;

const SACK_CACHE_PATH: &str = "feet/sack-cache.json";
const MAX_ROWS: usize = 15;
const MAX_SACK_ROWS: usize = 10;

pub fn is_sack_title(title: &str) -> bool {
    clean_hypixel_text(title).contains("Sack")
}

/// Parse `"Stored: 2,560/20,160"` or `"Stored: 1.5k/20k"` into `u64`.
pub fn parse_stored_amount(raw: &str) -> Option<u64> {
    let clean = clean_hypixel_text(raw);
    let rest = clean.strip_prefix("Stored: ")?;
    let (amt_part, _) = rest.split_once('/')?;
    let trimmed = amt_part.trim().replace(',', "");
    if trimmed.is_empty() {
        return None;
    }
    let (num_s, mult) = match trimmed.as_bytes().last() {
        Some(b'k' | b'K') => (&trimmed[..trimmed.len() - 1], 1e3),
        Some(b'm' | b'M') => (&trimmed[..trimmed.len() - 1], 1e6),
        Some(b'b' | b'B') => (&trimmed[..trimmed.len() - 1], 1e9),
        _ => (trimmed.as_str(), 1.0),
    };
    let val = num_s.parse::<f64>().ok()?;
    (val.is_finite() && val >= 0.0).then_some((val * mult) as u64)
}

#[derive(Debug, Clone, PartialEq)]
pub struct SackEntry {
    pub name: String,
    pub id: String,
    pub amount: u64,
    pub unit_price: Option<f64>,
}

impl SackEntry {
    pub fn value(&self) -> f64 {
        self.unit_price.unwrap_or(0.0) * self.amount as f64
    }
}

pub fn instant_sell_price(prices: &PriceStore, id: &str) -> Option<f64> {
    prices
        .bazaar_orders(id)
        .map(|(sell, _)| sell)
        .filter(|&p| p > 0.0)
        .or_else(|| prices.price_cached(id))
}

#[derive(Debug, Default)]
pub struct SackValueState {
    pub active_title: String,
    pub entries: Vec<SackEntry>,
    pub remembered: HashMap<String, Vec<(String, String, u64)>>,
    pub loaded: bool,
    pub dirty: bool,
    pub frame_counter: u32,
}

impl SackValueState {
    pub fn load(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = ConfigPath::new(SACK_CACHE_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(json) = parse_json(text)
        {
            self.load_json(&json);
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded || !self.dirty {
            return;
        }
        if let Ok(path) = ConfigPath::new(SACK_CACHE_PATH) {
            let _ = files.write(&path, to_json_string(&self.to_json()).as_bytes());
        }
        self.dirty = false;
    }

    pub fn load_json(&mut self, json: &JsonValue) {
        self.remembered.clear();
        let Some(obj) = json.as_object() else {
            return;
        };
        for (sack_name, arr_v) in obj {
            let Some(arr) = arr_v.as_array() else {
                continue;
            };
            let mut list = Vec::new();
            for item in arr {
                if let (Some(name), Some(id), Some(amt)) = (
                    item.get("name").and_then(JsonValue::as_str),
                    item.get("id").and_then(JsonValue::as_str),
                    item.get("amount").and_then(JsonValue::as_f64),
                ) {
                    list.push((name.to_owned(), id.to_owned(), amt.max(0.0) as u64));
                }
            }
            if !list.is_empty() {
                self.remembered.insert(sack_name.clone(), list);
            }
        }
    }

    pub fn to_json(&self) -> JsonValue {
        let mut entries = Vec::new();
        for (k, list) in &self.remembered {
            let arr = list
                .iter()
                .map(|(name, id, amt)| {
                    JsonValue::Object(vec![
                        ("name".into(), JsonValue::String(name.clone())),
                        ("id".into(), JsonValue::String(id.clone())),
                        ("amount".into(), JsonValue::Number(*amt as f64)),
                    ])
                })
                .collect();
            entries.push((k.clone(), JsonValue::Array(arr)));
        }
        JsonValue::Object(entries)
    }

    pub fn update_active(&mut self, title: String, entries: Vec<SackEntry>) {
        self.active_title = title.clone();
        if !entries.is_empty() {
            let stored: Vec<(String, String, u64)> = entries
                .iter()
                .map(|e| (e.name.clone(), e.id.clone(), e.amount))
                .collect();
            if self.remembered.get(&title) != Some(&stored) {
                self.remembered.insert(title, stored);
                self.dirty = true;
            }
        }
        self.entries = entries;
    }

    pub fn on_screen_closed(&mut self) {
        self.active_title.clear();
        self.entries.clear();
    }

    pub fn hud_lines(&self, show_all: bool, prices: &PriceStore) -> Vec<String> {
        if self.entries.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::new();
        let total: f64 = self.entries.iter().map(SackEntry::value).sum();
        out.push(format!("Sack Value · {}", self.active_title));
        out.push(format!("Total: {} (instant sell)", short_format_coins(total)));

        let mut sorted: Vec<&SackEntry> = self.entries.iter().collect();
        sorted.sort_by(|a, b| b.value().total_cmp(&a.value()));
        for e in sorted.iter().take(MAX_ROWS) {
            let val_txt = match e.unit_price {
                Some(_) => short_format_coins(e.value()),
                None => "?".to_owned(),
            };
            out.push(format!(" {}x {}: {val_txt}", e.amount, e.name));
        }
        if sorted.len() > MAX_ROWS {
            let rest: f64 = sorted[MAX_ROWS..].iter().map(|e| e.value()).sum();
            out.push(format!(
                " +{} more: {}",
                sorted.len() - MAX_ROWS,
                short_format_coins(rest)
            ));
        }
        if show_all && !self.remembered.is_empty() {
            let mut per_sack: Vec<(&str, f64)> = self
                .remembered
                .iter()
                .map(|(sack, list)| {
                    let s: f64 = list
                        .iter()
                        .map(|(_, id, amt)| instant_sell_price(prices, id).unwrap_or(0.0) * *amt as f64)
                        .sum();
                    (sack.as_str(), s)
                })
                .collect();
            per_sack.sort_by(|a, b| b.1.total_cmp(&a.1));
            let all_total: f64 = per_sack.iter().map(|(_, v)| *v).sum();
            out.push(format!(
                "All Sacks · {} ({} sacks)",
                short_format_coins(all_total),
                per_sack.len()
            ));
            for (name, v) in per_sack.into_iter().take(MAX_SACK_ROWS) {
                out.push(format!(" {name}: {}", short_format_coins(v)));
            }
        }
        out
    }

    pub fn format_tooltip(amount: u64, unit_price: Option<f64>) -> String {
        match unit_price {
            Some(p) => format!(
                "Sack Value: {} ({} × {})",
                short_format_coins(p * amount as f64),
                amount,
                short_format_coins(p)
            ),
            None => "Sack Value: ?".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stored_amounts_and_round_trips_cache() {
        assert_eq!(parse_stored_amount("§7Stored: §e2,560§7/20,160"), Some(2560));
        assert_eq!(parse_stored_amount("Stored: 1.5k/20k"), Some(1500));
        assert_eq!(parse_stored_amount("Stored: 2M/5M"), Some(2_000_000));
        assert_eq!(parse_stored_amount("No amount here"), None);

        let mut st = SackValueState::default();
        st.update_active(
            "Large Mining Sack".into(),
            vec![SackEntry {
                name: "Enchanted Coal".into(),
                id: "ENCHANTED_COAL".into(),
                amount: 100,
                unit_price: Some(500.0),
            }],
        );
        let json = st.to_json();
        let mut loaded = SackValueState::default();
        loaded.load_json(&json);
        assert_eq!(loaded.remembered.get("Large Mining Sack").map(Vec::len), Some(1));
        assert_eq!(
            SackValueState::format_tooltip(100, Some(500.0)),
            "Sack Value: 50.0k (100 × 500)"
        );
    }
}
