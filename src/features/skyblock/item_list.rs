//! #27 Item List — clean native Rust searchable SkyBlock item side panel, calculator & tooltip extras.

use crate::core::json::parse_json;
use crate::core::prices::PriceStore;
use crate::core::text::short_format_coins;
use std::collections::BTreeMap;

/// Evaluate simple arithmetic expressions with `+`, `-`, `*`, `/`, parentheses,
/// and SkyBlock numeric suffixes (`k`, `m`, `b`).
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
    pub name: String,
    pub price: Option<f64>,
}

pub fn pretty_item_name(id: &str) -> String {
    id.split('_')
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => {
                    format!("{}{}", first.to_ascii_uppercase(), chars.as_str().to_ascii_lowercase())
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn build_catalog(prices: &PriceStore) -> Vec<CatalogEntry> {
    let mut map: BTreeMap<String, CatalogEntry> = BTreeMap::new();
    for (id, &price) in &prices.bazaar {
        map.insert(
            id.clone(),
            CatalogEntry {
                id: id.clone(),
                name: pretty_item_name(id),
                price: Some(price),
            },
        );
    }
    for (id, &price) in &prices.lowest_bins {
        map.entry(id.clone()).or_insert_with(|| CatalogEntry {
            id: id.clone(),
            name: pretty_item_name(id),
            price: Some(price),
        });
    }
    for info in prices.accessories.values() {
        map.entry(info.id.clone())
            .and_modify(|e| e.name = info.name.clone())
            .or_insert_with(|| CatalogEntry {
                id: info.id.clone(),
                name: info.name.clone(),
                price: prices.price_cached(&info.id),
            });
    }
    map.into_values().collect()
}

pub fn matches_search(name: &str, id: &str, query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return true;
    }
    name.to_ascii_lowercase().contains(&q) || id.to_ascii_lowercase().contains(&q)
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
    pub search_focused: bool,
    pub page: usize,
    pub catalog: Vec<CatalogEntry>,
    pub catalog_key: (usize, usize, usize),
    pub last_panel_rect: Option<[f32; 4]>,
    pub last_search_rect: Option<[f32; 4]>,
}

impl ItemListState {
    pub fn ensure_catalog(&mut self, prices: &PriceStore) {
        let key = (
            prices.bazaar.len(),
            prices.lowest_bins.len(),
            prices.accessories.len(),
        );
        if key != self.catalog_key {
            self.catalog_key = key;
            self.catalog = build_catalog(prices);
            self.page = 0;
        }
    }

    pub fn filtered(&self) -> Vec<&CatalogEntry> {
        if self.query.trim().is_empty() {
            return self.catalog.iter().collect();
        }
        self.catalog
            .iter()
            .filter(|e| matches_search(&e.name, &e.id, &self.query))
            .collect()
    }

    pub fn format_entry_line(entry: &CatalogEntry) -> (String, String) {
        let price_txt = entry
            .price
            .map(short_format_coins)
            .unwrap_or_else(|| "-".to_owned());
        (entry.name.clone(), price_txt)
    }

    pub fn calc_preview(&self) -> Option<String> {
        let val = eval_calculator(&self.query)?;
        Some(format!("= {}", short_format_coins(val)))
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
    fn formats_tooltips_and_matches_search() {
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
        assert!(matches_search("Necron's Handle", "NECRON_HANDLE", "necron"));
        assert!(!matches_search("Necron's Handle", "NECRON_HANDLE", "storm"));
    }
}
