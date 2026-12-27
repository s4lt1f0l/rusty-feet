//! #26 Magical Power — cheapest MP upgrades side panel (`MagicalPower.kt`).

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::prices::PriceStore;
use crate::core::text::{clean_hypixel_text, short_format_coins};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::{HashMap, HashSet};

use super::accessories_data::ACCESSORIES_JSON;
const BAG_SAVE_PATH: &str = "feet/accessory-bag.json";
const RECOMB_ID: &str = "RECOMBOBULATOR_3000";
const RARITIES: &[&str] = &[
    "COMMON",
    "UNCOMMON",
    "RARE",
    "EPIC",
    "LEGENDARY",
    "MYTHIC",
    "DIVINE",
];

#[derive(Debug, Clone, Default)]
pub struct WikiAccessories {
    pub soulbound: HashSet<String>,
    pub families: Vec<Vec<String>>,
}

impl WikiAccessories {
    pub fn load_embedded() -> Self {
        let mut out = Self::default();
        let Ok(json) = parse_json(ACCESSORIES_JSON) else {
            return out;
        };
        if let Some(sb) = json.get("soulbound").and_then(JsonValue::as_object) {
            for (k, _) in sb {
                out.soulbound.insert(k.clone());
            }
        }
        if let Some(fams) = json.get("families").and_then(JsonValue::as_array) {
            for fam in fams {
                if let Some(arr) = fam.as_array() {
                    let members: Vec<String> = arr
                        .iter()
                        .filter_map(|v| v.as_str().map(str::to_owned))
                        .collect();
                    if !members.is_empty() {
                        out.families.push(members);
                    }
                }
            }
        }
        out
    }
}

pub fn parse_accessory_bag_title(raw: &str) -> Option<(usize, usize)> {
    let clean = clean_hypixel_text(raw);
    if !clean.contains("Accessory Bag") {
        return None;
    }
    // Handles "(1/5) Accessory Bag", "Accessory Bag (1/5)", or plain "Accessory Bag".
    if let Some(open) = clean.find('(')
        && let Some(close) = clean[open..].find(')')
        && let Some((a, b)) = clean[open + 1..open + close].split_once('/')
        && let (Ok(page), Ok(count)) = (a.trim().parse::<usize>(), b.trim().parse::<usize>())
    {
        return Some((page, count));
    }
    Some((1, 1))
}

pub fn parse_accessory_rarity_from_lore(lore: &[String]) -> Option<String> {
    for raw in lore.iter().rev() {
        let upper = clean_hypixel_text(raw).to_ascii_uppercase();
        if !upper.contains("ACCESSORY") && !upper.contains("HATCCESSORY") {
            continue;
        }
        const TIERS: &[(&str, &str)] = &[
            ("VERY SPECIAL", "VERY_SPECIAL"),
            ("SPECIAL", "SPECIAL"),
            ("DIVINE", "DIVINE"),
            ("MYTHIC", "MYTHIC"),
            ("LEGENDARY", "LEGENDARY"),
            ("EPIC", "EPIC"),
            ("RARE", "RARE"),
            ("UNCOMMON", "UNCOMMON"),
            ("COMMON", "COMMON"),
        ];
        for (needle, tier) in TIERS {
            if upper.contains(needle) {
                return Some((*tier).to_owned());
            }
        }
    }
    None
}

pub fn mp_for_tier(id: &str, tier: &str) -> u32 {
    let base = match tier {
        "COMMON" => 3,
        "UNCOMMON" => 5,
        "RARE" => 8,
        "EPIC" => 12,
        "LEGENDARY" => 16,
        "MYTHIC" => 22,
        _ => 0,
    };
    if id == "HEGEMONY_ARTIFACT" {
        base * 2
    } else {
        base
    }
}

pub fn next_tier(tier: &str) -> Option<&'static str> {
    if tier == "SPECIAL" {
        return Some("VERY_SPECIAL");
    }
    if tier == "VERY_SPECIAL" {
        return None;
    }
    let idx = RARITIES.iter().position(|&r| r == tier)?;
    let next = *RARITIES.get(idx + 1)?;
    (mp_for_tier("", next) > 0).then_some(next)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedAccessory {
    pub id: String,
    pub tier: String,
    pub recombed: bool,
}

#[derive(Debug, Clone)]
pub struct MpRow {
    pub label: String,
    pub gain: u32,
    pub price: Option<f64>,
    pub coins_per_mp: Option<f64>,
}

fn find_root(parent: &mut HashMap<String, String>, id: &str) -> String {
    let mut cur = id.to_owned();
    while let Some(p) = parent.get(&cur) {
        if p == &cur {
            break;
        }
        cur = p.clone();
    }
    cur
}

pub fn rank_upgrades(
    wiki: &WikiAccessories,
    owned_list: &[OwnedAccessory],
    prices: &PriceStore,
    show_recomb: bool,
    show_unbuyable: bool,
) -> (u32, Vec<MpRow>, Vec<MpRow>) {
    let mut parent: HashMap<String, String> = HashMap::new();
    for fam in &wiki.families {
        if let Some(first) = fam.first() {
            let root = find_root(&mut parent, first);
            for member in &fam[1..] {
                let m_root = find_root(&mut parent, member);
                if m_root != root {
                    parent.insert(m_root, root.clone());
                }
            }
        }
    }

    let mut owned_ids = HashSet::new();
    let mut best_by_family: HashMap<String, &OwnedAccessory> = HashMap::new();
    for o in owned_list {
        owned_ids.insert(o.id.as_str());
        let root = find_root(&mut parent, &o.id);
        let mp = mp_for_tier(&o.id, &o.tier);
        let replace = best_by_family
            .get(&root)
            .is_none_or(|prev| mp > mp_for_tier(&prev.id, &prev.tier));
        if replace {
            best_by_family.insert(root, o);
        }
    }
    let total_mp: u32 = best_by_family
        .values()
        .map(|o| mp_for_tier(&o.id, &o.tier))
        .sum();

    let mut buyable = Vec::new();
    let mut unbuyable = Vec::new();
    for info in prices.accessories.values() {
        if info.id == "RIFT_PRISM" || owned_ids.contains(info.id.as_str()) {
            continue;
        }
        let root = find_root(&mut parent, &info.id);
        let have_mp = best_by_family
            .get(&root)
            .map(|o| mp_for_tier(&o.id, &o.tier))
            .unwrap_or(0);
        let base_mp = mp_for_tier(&info.id, &info.tier);
        if base_mp <= have_mp {
            continue;
        }
        let gain = base_mp - have_mp;
        let price = if wiki.soulbound.contains(&info.id) || info.soulbound {
            None
        } else {
            prices.price_cached(&info.id)
        };
        if let Some(p) = price {
            buyable.push(MpRow {
                label: info.name.clone(),
                gain,
                price: Some(p),
                coins_per_mp: Some(p / f64::from(gain)),
            });
        } else if show_unbuyable {
            unbuyable.push(MpRow {
                label: info.name.clone(),
                gain,
                price: None,
                coins_per_mp: None,
            });
        }
    }

    if show_recomb
        && let Some(recomb_price) = prices.price_cached(RECOMB_ID)
    {
        for o in best_by_family.values() {
            if o.recombed {
                continue;
            }
            let Some(info) = prices.accessories.get(&o.id) else {
                continue;
            };
            if !info.can_recomb {
                continue;
            }
            let Some(nt) = next_tier(&o.tier) else {
                continue;
            };
            let gain = mp_for_tier(&o.id, nt).saturating_sub(mp_for_tier(&o.id, &o.tier));
            if gain > 0 {
                buyable.push(MpRow {
                    label: format!("Recomb {}", info.name),
                    gain,
                    price: Some(recomb_price),
                    coins_per_mp: Some(recomb_price / f64::from(gain)),
                });
            }
        }
    }

    buyable.sort_by(|a, b| {
        a.coins_per_mp
            .unwrap_or(f64::INFINITY)
            .total_cmp(&b.coins_per_mp.unwrap_or(f64::INFINITY))
            .then_with(|| b.gain.cmp(&a.gain))
            .then_with(|| a.label.cmp(&b.label))
    });
    unbuyable.sort_by(|a, b| b.gain.cmp(&a.gain).then_with(|| a.label.cmp(&b.label)));
    (total_mp, buyable, unbuyable)
}

#[derive(Debug)]
pub struct MagicalPowerState {
    pub wiki: WikiAccessories,
    pub pages: HashMap<usize, Vec<OwnedAccessory>>,
    pub total_mp: u32,
    pub buyable: Vec<MpRow>,
    pub unbuyable: Vec<MpRow>,
    pub scroll: usize,
    pub last_panel_rect: Option<[f32; 4]>,
    pub loaded: bool,
    pub dirty: bool,
    pages_version: u64,
    rank_key: Option<(u64, u64, usize, usize, usize, bool, bool)>,
    scan_frame: u32,
    last_page: Option<usize>,
}

impl Default for MagicalPowerState {
    fn default() -> Self {
        Self {
            wiki: WikiAccessories::load_embedded(),
            pages: HashMap::new(),
            total_mp: 0,
            buyable: Vec::new(),
            unbuyable: Vec::new(),
            scroll: 0,
            last_panel_rect: None,
            loaded: false,
            dirty: false,
            pages_version: 0,
            rank_key: None,
            scan_frame: 0,
            last_page: None,
        }
    }
}

impl MagicalPowerState {
    pub fn load(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = ConfigPath::new(BAG_SAVE_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(JsonValue::Object(obj)) = parse_json(text)
        {
            for (k, v) in obj {
                if let (Ok(page), Some(arr)) = (k.parse::<usize>(), v.as_array()) {
                    let list: Vec<OwnedAccessory> = arr
                        .iter()
                        .filter_map(|item| {
                            Some(OwnedAccessory {
                                id: item.get("id")?.as_str()?.to_owned(),
                                tier: item.get("tier")?.as_str()?.to_owned(),
                                recombed: item
                                    .get("recombed")
                                    .and_then(JsonValue::as_bool)
                                    .unwrap_or(false),
                            })
                        })
                        .collect();
                    if !list.is_empty() {
                        self.pages.insert(page, list);
                        self.pages_version = self.pages_version.wrapping_add(1);
                    }
                }
            }
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded || !self.dirty {
            return;
        }
        if let Ok(path) = ConfigPath::new(BAG_SAVE_PATH) {
            let entries: Vec<(String, JsonValue)> = self
                .pages
                .iter()
                .map(|(p, list)| {
                    let arr = list
                        .iter()
                        .map(|o| {
                            JsonValue::Object(vec![
                                ("id".into(), JsonValue::String(o.id.clone())),
                                ("tier".into(), JsonValue::String(o.tier.clone())),
                                ("recombed".into(), JsonValue::Bool(o.recombed)),
                            ])
                        })
                        .collect();
                    (p.to_string(), JsonValue::Array(arr))
                })
                .collect();
            let _ = files.write(
                &path,
                to_json_string(&JsonValue::Object(entries)).as_bytes(),
            );
        }
        self.dirty = false;
    }

    pub fn should_scan(&mut self, page: usize) -> bool {
        if self.last_page != Some(page) {
            self.last_page = Some(page);
            self.scan_frame = 1;
            return true;
        }
        self.scan_frame = self.scan_frame.wrapping_add(1);
        self.scan_frame.is_multiple_of(10)
    }

    pub fn on_screen_closed(&mut self) {
        self.last_panel_rect = None;
        self.last_page = None;
        self.scan_frame = 0;
    }

    pub fn ensure_ranked(
        &mut self,
        prices: &PriceStore,
        show_recomb: bool,
        show_unbuyable: bool,
    ) {
        let key = (
            self.pages_version,
            prices.last_refresh_ms,
            prices.bazaar.len(),
            prices.lowest_bins.len(),
            prices.accessories.len(),
            show_recomb,
            show_unbuyable,
        );
        if self.rank_key == Some(key) {
            return;
        }
        self.rank_key = Some(key);
        let all_owned: Vec<OwnedAccessory> =
            self.pages.values().flat_map(|v| v.iter().cloned()).collect();
        let (mp, buy, unbuy) =
            rank_upgrades(&self.wiki, &all_owned, prices, show_recomb, show_unbuyable);
        self.total_mp = mp;
        self.buyable = buy;
        self.unbuyable = unbuy;
    }

    pub fn update_page(
        &mut self,
        page: usize,
        found: Vec<OwnedAccessory>,
        prices: &PriceStore,
        show_recomb: bool,
        show_unbuyable: bool,
    ) {
        if !found.is_empty() && self.pages.get(&page) != Some(&found) {
            self.pages.insert(page, found);
            self.dirty = true;
            self.pages_version = self.pages_version.wrapping_add(1);
        }
        self.ensure_ranked(prices, show_recomb, show_unbuyable);
    }

    pub fn format_row(row: &MpRow) -> (String, String) {
        let left = format!("+{} {}", row.gain, row.label);
        let right = match (row.price, row.coins_per_mp) {
            (Some(p), Some(cpm)) => {
                format!("{} {}/MP", short_format_coins(p), short_format_coins(cpm))
            }
            _ => "Soulbound".to_owned(),
        };
        (left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::prices::AccessoryInfo;

    #[test]
    fn embedded_accessories_json_loads_cleanly() {
        let wiki = WikiAccessories::load_embedded();
        assert!(wiki.soulbound.len() > 30);
        assert!(wiki.families.len() > 20);
    }

    #[test]
    fn parses_accessory_rarity_from_lore_lines() {
        let lore = vec![
            "§7Grants +5 Speed".into(),
            "§a§lUNCOMMON ACCESSORY".into(),
        ];
        assert_eq!(
            parse_accessory_rarity_from_lore(&lore),
            Some("UNCOMMON".into())
        );
        let recombed = vec!["§d§l§ka§r §d§lMYTHIC HATCCESSORY §k§da".into()];
        assert_eq!(
            parse_accessory_rarity_from_lore(&recombed),
            Some("MYTHIC".into())
        );
        let special = vec!["§c§lVERY SPECIAL ACCESSORY".into()];
        assert_eq!(
            parse_accessory_rarity_from_lore(&special),
            Some("VERY_SPECIAL".into())
        );
        assert_eq!(parse_accessory_rarity_from_lore(&["§7Just lore".into()]), None);
    }

    #[test]
    fn parses_bag_titles_with_pua_glyphs_and_ranks_upgrades() {
        assert_eq!(
            parse_accessory_bag_title("\u{E001}(2/5) Accessory Bag"),
            Some((2, 5))
        );
        assert_eq!(parse_accessory_bag_title("Accessory Bag (1/3)"), Some((1, 3)));
        assert_eq!(parse_accessory_bag_title("Chest"), None);

        let wiki = WikiAccessories {
            soulbound: HashSet::new(),
            families: vec![vec!["SPEED_TALISMAN".into(), "SPEED_RING".into()]],
        };
        let mut prices = PriceStore::default();
        prices.lowest_bins.insert("SPEED_RING".into(), 100_000.0);
        prices.bazaar.insert("RECOMBOBULATOR_3000".into(), 8_000_000.0);
        prices.accessories.insert(
            "SPEED_TALISMAN".into(),
            AccessoryInfo {
                id: "SPEED_TALISMAN".into(),
                name: "Speed Talisman".into(),
                tier: "COMMON".into(),
                obtainment: String::new(),
                soulbound: false,
                can_recomb: true,
            },
        );
        prices.accessories.insert(
            "SPEED_RING".into(),
            AccessoryInfo {
                id: "SPEED_RING".into(),
                name: "Speed Ring".into(),
                tier: "UNCOMMON".into(),
                obtainment: String::new(),
                soulbound: false,
                can_recomb: true,
            },
        );
        let owned = vec![OwnedAccessory {
            id: "SPEED_TALISMAN".into(),
            tier: "COMMON".into(),
            recombed: false,
        }];
        let (mp, buy, _) = rank_upgrades(&wiki, &owned, &prices, true, true);
        assert_eq!(mp, 3);
        assert_eq!(buy.len(), 2);
        assert_eq!(buy[0].label, "Speed Ring");
        assert_eq!(buy[0].gain, 2);
    }

    #[test]
    fn rank_upgrades_order_is_deterministic_across_repeated_calls() {
        let wiki = WikiAccessories::default();
        let mut prices = PriceStore::default();
        prices.bazaar.insert(RECOMB_ID.into(), 8_000_000.0);

        let mut owned = Vec::new();
        for name in ["Echo", "Alpha", "Delta", "Bravo", "Charlie"] {
            let id = format!("OWNED_{}", name.to_ascii_uppercase());
            prices.accessories.insert(
                id.clone(),
                AccessoryInfo {
                    id: id.clone(),
                    name: format!("{name} Talisman"),
                    tier: "COMMON".into(),
                    obtainment: String::new(),
                    soulbound: false,
                    can_recomb: true,
                },
            );
            owned.push(OwnedAccessory {
                id,
                tier: "COMMON".into(),
                recombed: false,
            });
        }
        for name in ["Zulu", "Mike", "Foxtrot", "Oscar", "Lima"] {
            let id = format!("SB_{}", name.to_ascii_uppercase());
            prices.accessories.insert(
                id.clone(),
                AccessoryInfo {
                    id,
                    name: format!("{name} Relic"),
                    tier: "RARE".into(),
                    obtainment: String::new(),
                    soulbound: true,
                    can_recomb: true,
                },
            );
        }

        let (_, first_buy, first_unbuy) = rank_upgrades(&wiki, &owned, &prices, true, true);
        let expected_buy: Vec<String> = first_buy.iter().map(|r| r.label.clone()).collect();
        let expected_unbuy: Vec<String> = first_unbuy.iter().map(|r| r.label.clone()).collect();
        assert_eq!(
            expected_buy,
            vec![
                "Recomb Alpha Talisman",
                "Recomb Bravo Talisman",
                "Recomb Charlie Talisman",
                "Recomb Delta Talisman",
                "Recomb Echo Talisman",
            ]
        );
        assert_eq!(
            expected_unbuy,
            vec![
                "Foxtrot Relic",
                "Lima Relic",
                "Mike Relic",
                "Oscar Relic",
                "Zulu Relic",
            ]
        );

        for _ in 0..20 {
            let (_, buy, unbuy) = rank_upgrades(&wiki, &owned, &prices, true, true);
            assert_eq!(
                buy.iter().map(|r| r.label.clone()).collect::<Vec<_>>(),
                expected_buy
            );
            assert_eq!(
                unbuy.iter().map(|r| r.label.clone()).collect::<Vec<_>>(),
                expected_unbuy
            );
        }
    }

    #[test]
    fn should_scan_triggers_on_page_change_and_throttles_idle_frames() {
        let mut st = MagicalPowerState::default();
        assert!(st.should_scan(1));
        for _ in 0..8 {
            assert!(!st.should_scan(1));
        }
        assert!(st.should_scan(1));
        assert!(st.should_scan(2));
        st.on_screen_closed();
        assert!(st.should_scan(2));
    }
}
