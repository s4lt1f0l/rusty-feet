//! SkyBlock item price store, pure-Rust API parsers, and disk cache ported from `ItemPrices.kt`.

use crate::core::http::{HttpPurpose, HttpQueue};
use crate::core::json::{JsonValue, parse_json, to_json_string};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::{HashMap, HashSet};

pub const BAZAAR_URL: &str = "https://lb.tricked.pro/lowestbins?type=bazaar";
#[allow(dead_code)]
pub const ITEMS_URL: &str = "https://api.hypixel.net/v2/resources/skyblock/items";
pub const LOWEST_BINS_URL: &str = "https://lb.tricked.pro/lowestbins?type=auction";
pub const COFLNET_BIN_URL_PREFIX: &str = "https://sky.coflnet.com/api/item/price/";
pub const COFLNET_BIN_URL_SUFFIX: &str = "/bin";
pub const COFLNET_BAZAAR_URL_PREFIX: &str = "https://sky.coflnet.com/api/bazaar/";
pub const COFLNET_BAZAAR_URL_SUFFIX: &str = "/snapshot";

const REFRESH_MS: u64 = 10 * 60 * 1000;
const EMPTY_RETRY_MS: u64 = 15 * 1000;
const AUCTION_TTL_MS: u64 = 5 * 60 * 1000;
const AUCTION_RETRY_MS: u64 = 60 * 1000;
const CACHE_REL_PATH: &str = "feet/prices-cache.json";
const MAX_CACHE_BYTES: usize = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessoryInfo {
    pub id: String,
    pub name: String,
    pub tier: String,
    pub obtainment: String,
    pub soulbound: bool,
    pub can_recomb: bool,
}

#[derive(Debug, Clone, Copy)]
struct CachedPrice {
    price: Option<f64>,
    fetched_at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceUpdateOutcome {
    UpdatedLowestBins(usize),
    UpdatedBazaar(usize),
    UpdatedItems(usize),
    UpdatedSingleItem,
    TooLargeFallback,
    Ignored,
}

#[derive(Debug, Default)]
pub struct PriceStore {
    pub bazaar: HashMap<String, f64>,
    pub bazaar_orders: HashMap<String, (f64, f64)>,
    pub lowest_bins: HashMap<String, f64>,
    auction_cache: HashMap<String, CachedPrice>,
    pub accessories: HashMap<String, AccessoryInfo>,
    pub item_ids: HashSet<String>,
    pub last_refresh_ms: u64,
    pub bazaar_bulk_too_large: bool,
    pub items_bulk_too_large: bool,
    pub cache_dirty: bool,
}

impl PriceStore {
    pub fn with_embedded_accessories() -> Self {
        let mut store = Self::default();
        store.seed_embedded_accessories();
        store
    }

    pub fn seed_embedded_accessories(&mut self) {
        let catalog = parse_embedded_accessories(
            crate::features::skyblock::accessories_data::ACCESSORY_CATALOG_JSON,
        );
        for (id, info) in catalog {
            self.item_ids.insert(id.clone());
            self.accessories.entry(id).or_insert(info);
        }
    }

    pub fn request_refresh(&mut self, now_ms: u64, force: bool, queue: &mut HttpQueue) -> bool {
        if !force && self.last_refresh_ms != 0 {
            let min_interval = if self.bazaar.is_empty() && self.lowest_bins.is_empty() {
                EMPTY_RETRY_MS
            } else {
                REFRESH_MS
            };
            if now_ms.saturating_sub(self.last_refresh_ms) < min_interval {
                return false;
            }
        }
        self.last_refresh_ms = now_ms.max(1);
        if force {
            self.auction_cache.clear();
            self.bazaar_bulk_too_large = false;
            self.items_bulk_too_large = false;
        }
        let mut any = false;
        any |= queue.enqueue(LOWEST_BINS_URL, HttpPurpose::LowestBins);
        if !self.bazaar_bulk_too_large {
            any |= queue.enqueue(BAZAAR_URL, HttpPurpose::BazaarBulk);
        }
        any
    }

    #[allow(dead_code)]
    pub fn price(&mut self, id: &str, now_ms: u64, queue: &mut HttpQueue) -> Option<f64> {
        if id.is_empty() {
            return None;
        }
        if let Some(&p) = self.bazaar.get(id) {
            return Some(p);
        }
        if let Some(&p) = self.lowest_bins.get(id) {
            return Some(p);
        }
        let url = format!("{COFLNET_BIN_URL_PREFIX}{id}{COFLNET_BIN_URL_SUFFIX}");
        self.auction_price_cached(id, &url, now_ms, HttpPurpose::CoflnetBin { item_id: id.to_owned() }, queue)
    }

    #[allow(dead_code)]
    pub fn bazaar_price(&mut self, id: &str, _now_ms: u64, queue: &mut HttpQueue) -> Option<f64> {
        if id.is_empty() {
            return None;
        }
        if let Some(&p) = self.bazaar.get(id) {
            return Some(p);
        }
        if self.bazaar_bulk_too_large {
            let url = format!("{COFLNET_BAZAAR_URL_PREFIX}{id}{COFLNET_BAZAAR_URL_SUFFIX}");
            queue.enqueue(url, HttpPurpose::CoflnetBazaar { item_id: id.to_owned() });
        }
        None
    }

    #[allow(dead_code)]
    pub fn lowest_bin(&self, id: &str) -> Option<f64> {
        self.lowest_bins.get(id).copied()
    }

    pub fn price_cached(&self, id: &str) -> Option<f64> {
        if id.is_empty() {
            return None;
        }
        if let Some(&p) = self.bazaar.get(id) {
            return Some(p);
        }
        if let Some(&p) = self.lowest_bins.get(id) {
            return Some(p);
        }
        self.auction_cache.get(id).and_then(|e| e.price)
    }

    pub fn exists(&self, id: &str) -> bool {
        self.bazaar.contains_key(id)
            || self.lowest_bins.contains_key(id)
            || self.item_ids.contains(id)
    }

    #[allow(dead_code)]
    pub fn bazaar_orders(&self, id: &str) -> Option<(f64, f64)> {
        self.bazaar_orders.get(id).copied()
    }

    #[allow(dead_code)]
    pub fn pet_price(
        &mut self,
        pet_type: &str,
        tier: &str,
        level: u32,
        now_ms: u64,
        queue: &mut HttpQueue,
    ) -> Option<f64> {
        if pet_type.is_empty() {
            return None;
        }
        let key = format!("PET_{pet_type}|{tier}|{level}");
        let url = format!(
            "{COFLNET_BIN_URL_PREFIX}PET_{pet_type}{COFLNET_BIN_URL_SUFFIX}?Rarity={tier}&PetLevel={level}"
        );
        self.auction_price_cached(&key, &url, now_ms, HttpPurpose::CoflnetPet { key: key.clone() }, queue)
    }

    fn auction_price_cached(
        &mut self,
        key: &str,
        url: &str,
        now_ms: u64,
        purpose: HttpPurpose,
        queue: &mut HttpQueue,
    ) -> Option<f64> {
        let cached = self.auction_cache.get(key).copied();
        let should_fetch = match cached {
            None => true,
            Some(entry) => {
                let ttl = if entry.price.is_some() {
                    AUCTION_TTL_MS
                } else {
                    AUCTION_RETRY_MS
                };
                now_ms.saturating_sub(entry.fetched_at_ms) > ttl
            }
        };
        if should_fetch {
            queue.enqueue(url, purpose);
        }
        cached.and_then(|e| e.price)
    }

    pub fn on_http_response(
        &mut self,
        purpose: HttpPurpose,
        status: Option<u16>,
        body: Option<&[u8]>,
        too_large: bool,
        now_ms: u64,
    ) -> PriceUpdateOutcome {
        if too_large {
            return match purpose {
                HttpPurpose::BazaarBulk => {
                    self.bazaar_bulk_too_large = true;
                    PriceUpdateOutcome::TooLargeFallback
                }
                HttpPurpose::ItemsBulk => {
                    self.items_bulk_too_large = true;
                    PriceUpdateOutcome::TooLargeFallback
                }
                _ => PriceUpdateOutcome::Ignored,
            };
        }
        let Some(200) = status else {
            return match purpose {
                HttpPurpose::CoflnetBin { item_id } => {
                    self.auction_cache.insert(
                        item_id,
                        CachedPrice {
                            price: None,
                            fetched_at_ms: now_ms,
                        },
                    );
                    PriceUpdateOutcome::Ignored
                }
                HttpPurpose::CoflnetPet { key } => {
                    self.auction_cache.insert(
                        key,
                        CachedPrice {
                            price: None,
                            fetched_at_ms: now_ms,
                        },
                    );
                    PriceUpdateOutcome::Ignored
                }
                _ => PriceUpdateOutcome::Ignored,
            };
        };
        let Some(bytes) = body else {
            return PriceUpdateOutcome::Ignored;
        };
        let Ok(text) = std::str::from_utf8(bytes) else {
            return PriceUpdateOutcome::Ignored;
        };

        match purpose {
            HttpPurpose::LowestBins => {
                if let Some(map) = parse_lowest_bins(text) {
                    let count = map.len();
                    self.lowest_bins = map;
                    self.cache_dirty = true;
                    return PriceUpdateOutcome::UpdatedLowestBins(count);
                }
                PriceUpdateOutcome::Ignored
            }
            HttpPurpose::BazaarBulk => {
                if let Some((bz, orders)) = parse_hypixel_bazaar(text) {
                    let count = bz.len();
                    self.bazaar = bz;
                    self.bazaar_orders = orders;
                    self.cache_dirty = true;
                    return PriceUpdateOutcome::UpdatedBazaar(count);
                }
                if let Some(bz) = parse_tricked_bazaar(text) {
                    let count = bz.len();
                    self.bazaar = bz;
                    self.cache_dirty = true;
                    return PriceUpdateOutcome::UpdatedBazaar(count);
                }
                PriceUpdateOutcome::Ignored
            }
            HttpPurpose::ItemsBulk => {
                if let Some((ids, accessories)) = parse_hypixel_items(text) {
                    let count = ids.len();
                    self.item_ids = ids;
                    self.accessories = accessories;
                    self.cache_dirty = true;
                    return PriceUpdateOutcome::UpdatedItems(count);
                }
                PriceUpdateOutcome::Ignored
            }
            HttpPurpose::CoflnetBin { item_id } => {
                let price = parse_coflnet_bin(text);
                self.auction_cache.insert(
                    item_id,
                    CachedPrice {
                        price,
                        fetched_at_ms: now_ms,
                    },
                );
                PriceUpdateOutcome::UpdatedSingleItem
            }
            HttpPurpose::CoflnetPet { key } => {
                let price = parse_coflnet_bin(text);
                self.auction_cache.insert(
                    key,
                    CachedPrice {
                        price,
                        fetched_at_ms: now_ms,
                    },
                );
                PriceUpdateOutcome::UpdatedSingleItem
            }
            HttpPurpose::CoflnetBazaar { item_id } => {
                if let Some((buy, sell)) = parse_coflnet_bazaar_snapshot(text) {
                    let chosen = if buy > 0.0 { buy } else { sell };
                    if chosen > 0.0 {
                        self.bazaar.insert(item_id.clone(), chosen);
                    }
                    self.bazaar_orders.insert(item_id, (buy, sell));
                    self.cache_dirty = true;
                    return PriceUpdateOutcome::UpdatedSingleItem;
                }
                PriceUpdateOutcome::Ignored
            }
            HttpPurpose::Custom { .. }
            | HttpPurpose::SkyHanniRepo { .. }
            | HttpPurpose::DyeList => PriceUpdateOutcome::Ignored,
        }
    }

    pub fn to_cache_json(&self) -> JsonValue {
        let bz = self
            .bazaar
            .iter()
            .filter(|(_, p)| p.is_finite() && **p > 0.0)
            .map(|(k, &v)| (k.clone(), JsonValue::Number(v)))
            .collect();
        let lbin = self
            .lowest_bins
            .iter()
            .filter(|(_, p)| p.is_finite() && **p > 0.0)
            .map(|(k, &v)| (k.clone(), JsonValue::Number(v)))
            .collect();
        JsonValue::Object(vec![
            ("version".into(), JsonValue::Number(1.0)),
            ("bazaar".into(), JsonValue::Object(bz)),
            ("lowest_bins".into(), JsonValue::Object(lbin)),
        ])
    }

    pub fn from_cache_json(value: &JsonValue) -> Self {
        let mut store = Self::default();
        if let Some(entries) = value.get("bazaar").and_then(JsonValue::as_object) {
            for (k, v) in entries {
                if let Some(p) = v.as_f64()
                    && p.is_finite()
                    && p > 0.0
                {
                    store.bazaar.insert(k.clone(), p);
                }
            }
        }
        if let Some(entries) = value.get("lowest_bins").and_then(JsonValue::as_object) {
            for (k, v) in entries {
                if let Some(p) = v.as_f64()
                    && p.is_finite()
                    && p > 0.0
                {
                    store.lowest_bins.insert(k.clone(), p);
                }
            }
        }
        store
    }
}

pub type BazaarMaps = (HashMap<String, f64>, HashMap<String, (f64, f64)>);

pub fn parse_hypixel_bazaar(raw: &str) -> Option<BazaarMaps> {
    let root = parse_json(raw).ok()?;
    let products = root.get("products")?.as_object()?;
    let mut prices = HashMap::with_capacity(products.len());
    let mut orders = HashMap::with_capacity(products.len());
    for (id, product) in products {
        let Some(quick) = product.get("quick_status") else {
            continue;
        };
        let buy = quick.get("buyPrice").and_then(JsonValue::as_f64).unwrap_or(0.0);
        let sell = quick.get("sellPrice").and_then(JsonValue::as_f64).unwrap_or(0.0);
        let price = if buy > 0.0 { buy } else { sell };
        if price.is_finite() && price > 0.0 {
            prices.insert(id.clone(), price);
        }
        let top_sell = first_order_price(product.get("sell_summary"));
        let top_buy = first_order_price(product.get("buy_summary"));
        orders.insert(id.clone(), (top_sell, top_buy));
    }
    Some((prices, orders))
}

fn first_order_price(summary: Option<&JsonValue>) -> f64 {
    summary
        .and_then(JsonValue::as_array)
        .and_then(|arr| arr.first())
        .and_then(|entry| entry.get("pricePerUnit"))
        .and_then(JsonValue::as_f64)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(0.0)
}

pub fn normalize_tricked_bazaar_id(id: &str) -> String {
    if let Some(rest) = id.strip_prefix("ENCHANTED_BOOK-")
        && let Some((name, lvl)) = rest.rsplit_once('-')
    {
        return format!("ENCHANTMENT_{name}_{lvl}");
    }
    id.to_owned()
}

pub fn parse_tricked_bazaar(raw: &str) -> Option<HashMap<String, f64>> {
    let root = parse_json(raw).ok()?;
    let entries = root.as_object()?;
    let mut out = HashMap::with_capacity(entries.len());
    for (id, val) in entries {
        if let Some(p) = val.as_f64()
            && p.is_finite()
            && p > 0.0
        {
            out.insert(normalize_tricked_bazaar_id(id), p);
        }
    }
    (!out.is_empty()).then_some(out)
}

pub fn parse_embedded_accessories(raw: &str) -> HashMap<String, AccessoryInfo> {
    let Ok(root) = parse_json(raw) else {
        return HashMap::new();
    };
    let Some(items) = root.as_array() else {
        return HashMap::new();
    };
    let mut out = HashMap::with_capacity(items.len());
    for item in items {
        let Some(id) = item.get("id").and_then(JsonValue::as_str) else {
            continue;
        };
        if id.is_empty() {
            continue;
        }
        out.insert(
            id.to_owned(),
            AccessoryInfo {
                id: id.to_owned(),
                name: item
                    .get("name")
                    .and_then(JsonValue::as_str)
                    .unwrap_or(id)
                    .to_owned(),
                tier: item
                    .get("tier")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("COMMON")
                    .to_owned(),
                obtainment: String::new(),
                soulbound: item.get("sb").and_then(JsonValue::as_bool).unwrap_or(false),
                can_recomb: item.get("rc").and_then(JsonValue::as_bool).unwrap_or(true),
            },
        );
    }
    out
}

pub fn parse_lowest_bins(raw: &str) -> Option<HashMap<String, f64>> {
    let root = parse_json(raw).ok()?;
    let entries = root.as_object()?;
    let mut out = HashMap::with_capacity(entries.len());
    for (id, val) in entries {
        if let Some(p) = val.as_f64()
            && p.is_finite()
            && p > 0.0
        {
            out.insert(id.clone(), p);
        }
    }
    Some(out)
}

pub fn parse_coflnet_bin(raw: &str) -> Option<f64> {
    let root = parse_json(raw).ok()?;
    let lowest = root.get("lowest")?.as_f64()?;
    (lowest.is_finite() && lowest > 0.0).then_some(lowest)
}

pub fn parse_coflnet_bazaar_snapshot(raw: &str) -> Option<(f64, f64)> {
    let root = parse_json(raw).ok()?;
    let buy = root
        .get("buyPrice")
        .and_then(JsonValue::as_f64)
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(0.0);
    let sell = root
        .get("sellPrice")
        .and_then(JsonValue::as_f64)
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(0.0);
    (buy > 0.0 || sell > 0.0).then_some((buy, sell))
}

pub fn parse_hypixel_items(raw: &str) -> Option<(HashSet<String>, HashMap<String, AccessoryInfo>)> {
    let root = parse_json(raw).ok()?;
    let items = root.get("items")?.as_array()?;
    let mut ids = HashSet::with_capacity(items.len());
    let mut accessories = HashMap::new();
    for item in items {
        let Some(id) = item.get("id").and_then(JsonValue::as_str) else {
            continue;
        };
        ids.insert(id.to_owned());
        if item.get("category").and_then(JsonValue::as_str) != Some("ACCESSORY") {
            continue;
        }
        accessories.insert(
            id.to_owned(),
            AccessoryInfo {
                id: id.to_owned(),
                name: item
                    .get("name")
                    .and_then(JsonValue::as_str)
                    .unwrap_or(id)
                    .to_owned(),
                tier: item
                    .get("tier")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("COMMON")
                    .to_owned(),
                obtainment: item
                    .get("obtainment")
                    .and_then(JsonValue::as_str)
                    .unwrap_or("")
                    .to_owned(),
                soulbound: item.get("soulbound").is_some(),
                can_recomb: item
                    .get("can_recombobulate")
                    .and_then(JsonValue::as_bool)
                    .unwrap_or(true),
            },
        );
    }
    Some((ids, accessories))
}

pub fn load_price_cache(files: &dyn ConfigFiles) -> PriceStore {
    let mut store = (|| {
        let path = ConfigPath::new(CACHE_REL_PATH).ok()?;
        let bytes = files.read(&path).ok()?;
        if bytes.len() > MAX_CACHE_BYTES {
            return None;
        }
        let text = std::str::from_utf8(&bytes).ok()?;
        let value = parse_json(text).ok()?;
        Some(PriceStore::from_cache_json(&value))
    })()
    .unwrap_or_default();
    store.seed_embedded_accessories();
    store
}

pub fn save_price_cache(files: &dyn ConfigFiles, store: &PriceStore) {
    let Ok(path) = ConfigPath::new(CACHE_REL_PATH) else {
        return;
    };
    let text = to_json_string(&store.to_cache_json());
    if text.len() <= MAX_CACHE_BYTES {
        let _ = files.write(&path, text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_all_five_price_endpoints() {
        let bz_json = r#"{
            "products": {
                "ENCHANTED_DIAMOND": {
                    "quick_status": { "buyPrice": 1280.5, "sellPrice": 1200.0 },
                    "sell_summary": [{ "pricePerUnit": 1279.0 }],
                    "buy_summary": [{ "pricePerUnit": 1201.0 }]
                }
            }
        }"#;
        let (bz, orders) = parse_hypixel_bazaar(bz_json).expect("bazaar parses");
        assert_eq!(bz.get("ENCHANTED_DIAMOND"), Some(&1280.5));
        assert_eq!(orders.get("ENCHANTED_DIAMOND"), Some(&(1279.0, 1201.0)));

        let lbin_json = r#"{"HYPERION": 1500000000, "ZERO_ITEM": 0}"#;
        let lbin = parse_lowest_bins(lbin_json).expect("lbin parses");
        assert_eq!(lbin.get("HYPERION"), Some(&1_500_000_000.0));
        assert!(!lbin.contains_key("ZERO_ITEM"));

        assert_eq!(parse_coflnet_bin(r#"{"lowest": 420000.0}"#), Some(420_000.0));
        assert_eq!(parse_coflnet_bin(r#"{"lowest": -1}"#), None);

        assert_eq!(
            parse_coflnet_bazaar_snapshot(r#"{"buyPrice": 100.5, "sellPrice": 90.0}"#),
            Some((100.5, 90.0))
        );

        let items_json = r#"{
            "items": [
                { "id": "SWORD", "category": "SWORD" },
                { "id": "TALISMAN_A", "name": "Talisman A", "category": "ACCESSORY", "tier": "RARE", "soulbound": "COOP", "can_recombobulate": false }
            ]
        }"#;
        let (ids, acc) = parse_hypixel_items(items_json).expect("items parses");
        assert!(ids.contains("SWORD"));
        let info = acc.get("TALISMAN_A").expect("accessory present");
        assert_eq!(info.tier, "RARE");
        assert!(info.soulbound);
        assert!(!info.can_recomb);
    }

    #[test]
    fn handles_too_large_fallback_ttl_and_cache_roundtrip() {
        let mut store = PriceStore::default();
        let mut q = HttpQueue::default();

        assert_eq!(
            store.on_http_response(HttpPurpose::BazaarBulk, None, None, true, 1_000),
            PriceUpdateOutcome::TooLargeFallback
        );
        assert!(store.bazaar_bulk_too_large);

        // Falls back to Coflnet bazaar snapshot when bulk was too large.
        assert_eq!(store.bazaar_price("FLAWED_RUBY_GEM", 1_000, &mut q), None);
        assert_eq!(q.pending_count(), 1);

        // Auction cache hit + miss TTL.
        assert_eq!(store.price("NECRON_HANDLE", 1_000, &mut q), None);
        store.on_http_response(
            HttpPurpose::CoflnetBin {
                item_id: "NECRON_HANDLE".into(),
            },
            Some(200),
            Some(br#"{"lowest": 650000000}"#),
            false,
            2_000,
        );
        assert_eq!(store.price("NECRON_HANDLE", 3_000, &mut q), Some(650_000_000.0));

        // Cache roundtrip for bulk maps.
        store.bazaar.insert("TEST_BZ".into(), 123.4);
        store.lowest_bins.insert("TEST_LBIN".into(), 999.0);
        let roundtripped = PriceStore::from_cache_json(&store.to_cache_json());
        assert_eq!(roundtripped.bazaar.get("TEST_BZ"), Some(&123.4));
        assert_eq!(roundtripped.lowest_bins.get("TEST_LBIN"), Some(&999.0));
    }

    #[test]
    fn parses_tricked_bazaar_and_normalizes_books() {
        assert_eq!(
            normalize_tricked_bazaar_id("ENCHANTED_BOOK-ULTIMATE_WISE-5"),
            "ENCHANTMENT_ULTIMATE_WISE_5"
        );
        assert_eq!(
            normalize_tricked_bazaar_id("ENCHANTED_BOOK-SHARPNESS-7"),
            "ENCHANTMENT_SHARPNESS_7"
        );
        assert_eq!(
            normalize_tricked_bazaar_id("ESSENCE_WITHER"),
            "ESSENCE_WITHER"
        );

        let raw = r#"{"ESSENCE_WITHER": 1900.5, "ENCHANTED_BOOK-ULTIMATE_CHIMERA-1": 120000000, "ZERO": 0}"#;
        let bz = parse_tricked_bazaar(raw).expect("tricked bazaar parses");
        assert_eq!(bz.get("ESSENCE_WITHER"), Some(&1900.5));
        assert_eq!(bz.get("ENCHANTMENT_ULTIMATE_CHIMERA_1"), Some(&120_000_000.0));
        assert!(!bz.contains_key("ZERO"));

        let mut store = PriceStore::default();
        assert_eq!(
            store.on_http_response(
                HttpPurpose::BazaarBulk,
                Some(200),
                Some(raw.as_bytes()),
                false,
                5_000,
            ),
            PriceUpdateOutcome::UpdatedBazaar(2)
        );
        assert_eq!(store.price_cached("ENCHANTMENT_ULTIMATE_CHIMERA_1"), Some(120_000_000.0));
    }

    #[test]
    fn embedded_accessory_catalog_seeds_store() {
        let store = PriceStore::with_embedded_accessories();
        assert!(store.accessories.len() > 400);
        assert!(store.item_ids.len() > 400);
        assert!(store.accessories.contains_key("HEGEMONY_ARTIFACT"));
    }
}
