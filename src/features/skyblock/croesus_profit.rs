//! #24 Croesus Profit — reward chest profit preview, best-slot highlight & big profit alerts.

use crate::core::prices::PriceStore;
use crate::core::text::{clean_hypixel_text, roman_to_u32, short_format_coins};
use std::collections::HashSet;

const DUNGEON_KEY_ID: &str = "DUNGEON_CHEST_KEY";
const RECENT_ALERT_MS: u64 = 30_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChestReward {
    pub id: String,
    pub amount: u32,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KuudraPetRarity {
    None,
    Rare,
    Epic,
    Legendary,
}

impl KuudraPetRarity {
    pub fn from_choice(choice: usize) -> Self {
        match choice {
            1 => Self::Rare,
            2 => Self::Epic,
            3 => Self::Legendary,
            _ => Self::None,
        }
    }

    pub const fn percent(self) -> u32 {
        match self {
            Self::None => 0,
            Self::Rare => 15,
            Self::Epic | Self::Legendary => 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KuudraKey {
    Basic,
    Hot,
    Burning,
    Fiery,
    Infernal,
}

impl KuudraKey {
    pub const ALL_REV: &[Self] = &[
        Self::Infernal,
        Self::Fiery,
        Self::Burning,
        Self::Hot,
        Self::Basic,
    ];

    pub const fn key_name(self) -> &'static str {
        match self {
            Self::Basic => "Kuudra Key",
            Self::Hot => "Hot Kuudra Key",
            Self::Burning => "Burning Kuudra Key",
            Self::Fiery => "Fiery Kuudra Key",
            Self::Infernal => "Infernal Kuudra Key",
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Basic => "KUUDRA_TIER_KEY",
            Self::Hot => "KUUDRA_HOT_TIER_KEY",
            Self::Burning => "KUUDRA_BURNING_TIER_KEY",
            Self::Fiery => "KUUDRA_FIERY_TIER_KEY",
            Self::Infernal => "KUUDRA_INFERNAL_TIER_KEY",
        }
    }

    pub fn price(self, prices: &PriceStore) -> Option<f64> {
        let (coins, mat_count) = match self {
            Self::Basic => (160_000.0 * 0.97, 2.0),
            Self::Hot => (320_000.0 * 0.97, 4.0),
            Self::Burning => (600_000.0 * 0.97, 16.0),
            Self::Fiery => (1_200_000.0 * 0.97, 40.0),
            Self::Infernal => (2_328_000.0, 80.0),
        };
        let mat = prices.price_cached("ENCHANTED_MYCELIUM")?;
        let star = prices.price_cached("CORRUPTED_NETHER_STAR")?;
        Some(coins + mat_count * mat + 2.0 * star)
    }
}

pub fn is_dungeon_chest_title(title: &str) -> bool {
    let clean = clean_hypixel_text(title);
    let base = clean.strip_suffix(" Chest").unwrap_or(&clean);
    matches!(
        base,
        "Wood" | "Iron" | "Gold" | "Diamond" | "Emerald" | "Obsidian" | "Bedrock"
    )
}

pub fn is_kuudra_chest_title(title: &str) -> bool {
    let clean = clean_hypixel_text(title);
    matches!(clean.as_str(), "Free Chest" | "Paid Chest")
}

pub fn is_croesus_run_title(title: &str) -> bool {
    let clean = clean_hypixel_text(title);
    let rest = clean.strip_prefix("Master ").unwrap_or(&clean);
    let rest = rest.strip_prefix("The ").unwrap_or(rest);
    if let Some(floor) = rest.strip_prefix("Catacombs - ") {
        floor == "Entrance" || floor.starts_with("Floor ")
    } else {
        false
    }
}

pub fn strip_stars(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(*c, '✪' | '➊' | '➋' | '➌' | '➍' | '➎'))
        .collect::<String>()
        .trim_end()
        .to_owned()
}

pub fn parse_coin_cost(lore: &[String]) -> u64 {
    for raw in lore {
        let clean = clean_hypixel_text(raw);
        if let Some(num) = clean.strip_suffix(" Coins") {
            let digits: String = num.chars().filter(|c| c.is_ascii_digit()).collect();
            if !digits.is_empty()
                && digits.len() == num.replace(',', "").len()
                && let Ok(val) = digits.parse::<u64>()
            {
                return val;
            }
        }
    }
    0
}

pub fn detect_kuudra_key(lore: &[String]) -> Option<KuudraKey> {
    KuudraKey::ALL_REV
        .iter()
        .find(|&&key| {
            lore.iter()
                .any(|l| clean_hypixel_text(l).eq_ignore_ascii_case(key.key_name()))
        })
        .copied()
}

fn item_replacement(name: &str) -> Option<&'static str> {
    match name {
        "Shiny Wither Chestplate" => Some("WITHER_CHESTPLATE"),
        "Shiny Wither Leggings" => Some("WITHER_LEGGINGS"),
        "Shiny Wither Helmet" => Some("WITHER_HELMET"),
        "Shiny Wither Boots" => Some("WITHER_BOOTS"),
        "Shiny Necron's Handle" | "Necron's Handle" => Some("NECRON_HANDLE"),
        "Wither Shield" => Some("WITHER_SHIELD_SCROLL"),
        "Implosion" => Some("IMPLOSION_SCROLL"),
        "Shadow Warp" => Some("SHADOW_WARP_SCROLL"),
        "Necron Dye" => Some("DYE_NECRON"),
        "Livid Dye" => Some("DYE_LIVID"),
        "Giant's Sword" => Some("GIANTS_SWORD"),
        "Dusty Travel Scroll to the Kuudra Skull" => Some("NETHER_FORTRESS_BOSS_TRAVEL_SCROLL"),
        _ => None,
    }
}

fn enchant_rename(name: &str) -> &str {
    match name {
        "VAMPIRIC_VITALITY" => "MANA_VAMPIRE",
        "STRONG_VITALITY" => "STRONG_MANA",
        "HARDENED_VITALITY" => "HARDENED_MANA",
        "VIVACIOUS_VITALITY" => "FEROCIOUS_MANA",
        other => other,
    }
}

pub fn parse_reward_line<F>(line: &str, price_exists: F) -> Option<ChestReward>
where
    F: Fn(&str) -> bool,
{
    let plain = clean_hypixel_text(line);
    if plain.is_empty() {
        return None;
    }
    // "<Type> Essence x<N>"
    if let Some((left, amt_raw)) = plain.rsplit_once(" x")
        && let Some(etype) = left.strip_suffix(" Essence")
        && let Ok(amount) = amt_raw.replace(',', "").parse::<u32>()
    {
        return Some(ChestReward {
            id: format!("ESSENCE_{}", etype.to_ascii_uppercase()),
            amount,
            name: format!("{etype} Essence"),
        });
    }
    // "Enchanted Book (<Name> <Roman>)"
    if let Some(inner) = plain
        .strip_prefix("Enchanted Book (")
        .and_then(|s| s.strip_suffix(')'))
        && let Some((name_raw, roman_raw)) = inner.rsplit_once(' ')
        && let Some(level) = roman_to_u32(roman_raw)
    {
        let upper = name_raw
            .to_ascii_uppercase()
            .replace('\'', "")
            .replace(['-', ' '], "_");
        let key = enchant_rename(&upper);
        let normal_id = format!("ENCHANTMENT_{key}_{level}");
        let ult_id = format!("ENCHANTMENT_ULTIMATE_{key}_{level}");
        let id = if price_exists(&normal_id) {
            normal_id
        } else if price_exists(&ult_id) {
            ult_id
        } else {
            return None;
        };
        return Some(ChestReward {
            id,
            amount: 1,
            name: plain,
        });
    }
    // "<Name> Shard [x<N>]"
    if let Some(shard_part) = plain.strip_suffix(" Shard") {
        let id = format!(
            "SHARD_{}",
            shard_part
                .to_ascii_uppercase()
                .replace("'S", "")
                .replace('\'', "")
                .replace(' ', "_")
        );
        return Some(ChestReward {
            id,
            amount: 1,
            name: plain,
        });
    }
    if let Some((left, amt_raw)) = plain.rsplit_once(" x")
        && let Some(shard_part) = left.strip_suffix(" Shard")
        && let Ok(amount) = amt_raw.replace(',', "").parse::<u32>()
    {
        let id = format!(
            "SHARD_{}",
            shard_part
                .to_ascii_uppercase()
                .replace("'S", "")
                .replace('\'', "")
                .replace(' ', "_")
        );
        return Some(ChestReward {
            id,
            amount,
            name: plain,
        });
    }

    let stripped = strip_stars(&plain);
    let (name, amount) = if let Some((l, a)) = stripped.rsplit_once(" x")
        && let Ok(n) = a.replace(',', "").parse::<u32>()
    {
        (l.to_owned(), n)
    } else {
        (stripped, 1)
    };
    if let Some(id) = item_replacement(&name) {
        return Some(ChestReward {
            id: id.to_owned(),
            amount,
            name,
        });
    }
    let guess = name
        .to_ascii_uppercase()
        .replace('\'', "")
        .replace(" -", "")
        .replace(' ', "_");
    price_exists(&guess).then_some(ChestReward {
        id: guess,
        amount,
        name,
    })
}

pub fn resolve_chest_slot_reward(
    sb_id: Option<&str>,
    enchants: &[(String, i32)],
    hover: &str,
    count: u32,
    prices: &PriceStore,
) -> Result<ChestReward, Option<String>> {
    if (sb_id.is_none() || sb_id == Some("ENCHANTED_BOOK"))
        && let Some((ek, el)) = enchants.first()
    {
        let upper = ek.to_ascii_uppercase();
        let key = enchant_rename(&upper);
        let normal = format!("ENCHANTMENT_{key}_{el}");
        let ult = format!("ENCHANTMENT_ULTIMATE_{key}_{el}");
        let id = if prices.exists(&normal) {
            normal
        } else if prices.exists(&ult) {
            ult
        } else {
            normal
        };
        return Ok(ChestReward {
            id,
            amount: count.max(1),
            name: hover.to_owned(),
        });
    }
    if let Some(id) = sb_id {
        return Ok(ChestReward {
            id: id.to_owned(),
            amount: count.max(1),
            name: hover.to_owned(),
        });
    }
    if let Some(parsed) = parse_reward_line(hover, |id| prices.exists(id)) {
        return Ok(parsed);
    }
    if !hover.is_empty()
        && !hover.contains("Reroll")
        && !hover.contains("Close")
        && !hover.contains("Go Back")
    {
        return Err(Some(hover.to_owned()));
    }
    Err(None)
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ChestPreview {
    pub name: String,
    pub slot_idx: Option<usize>,
    pub items: Vec<ChestReward>,
    pub unknown: Vec<String>,
    pub coin_cost: u64,
    pub key_id: Option<String>,
    pub opened: bool,
    pub kuudra: bool,
    pub value: f64,
    pub cost: f64,
    pub profit: f64,
}

impl ChestPreview {
    #[allow(clippy::too_many_arguments)]
    pub fn compute(
        name: String,
        slot_idx: Option<usize>,
        items: Vec<ChestReward>,
        unknown: Vec<String>,
        coin_cost: u64,
        key_id: Option<String>,
        opened: bool,
        kuudra: bool,
        prices: &PriceStore,
        count_key_cost: bool,
        essence_bonus_pct: u32,
    ) -> Self {
        let value: f64 = items
            .iter()
            .map(|it| {
                let unit = prices.price_cached(&it.id).unwrap_or(0.0);
                let amt = if kuudra && it.id == "ESSENCE_CRIMSON" {
                    f64::from(it.amount) * (1.0 + f64::from(essence_bonus_pct) / 100.0)
                } else {
                    f64::from(it.amount)
                };
                unit * amt
            })
            .sum();
        let key_price = if count_key_cost && let Some(kid) = key_id.as_deref() {
            KuudraKey::ALL_REV
                .iter()
                .find(|k| k.id() == kid)
                .and_then(|k| k.price(prices))
                .or_else(|| prices.price_cached(kid))
                .unwrap_or(0.0)
        } else {
            0.0
        };
        let cost = coin_cost as f64 + key_price;
        let profit = value - cost;
        Self {
            name,
            slot_idx,
            items,
            unknown,
            coin_cost,
            key_id,
            opened,
            kuudra,
            value,
            cost,
            profit,
        }
    }
}

pub fn format_profit_signed(profit: f64) -> String {
    if profit >= 0.0 {
        format!("+{}", short_format_coins(profit))
    } else {
        format!("-{}", short_format_coins(-profit))
    }
}

pub fn parse_croesus_slot_lore(
    slot_idx: usize,
    hover_name: &str,
    lore: &[String],
    prices: &PriceStore,
    count_key_cost: bool,
    essence_bonus_pct: u32,
) -> Option<ChestPreview> {
    let name = clean_hypixel_text(hover_name);
    let kuudra = is_kuudra_chest_title(&name);
    if !kuudra && !is_dungeon_chest_title(&name) {
        return None;
    }
    let contents_at = lore
        .iter()
        .position(|l| clean_hypixel_text(l).eq_ignore_ascii_case("Contents"))?;
    let mut items = Vec::new();
    let mut unknown = Vec::new();
    for raw in &lore[contents_at + 1..] {
        let clean = clean_hypixel_text(raw);
        if clean.is_empty() || clean.eq_ignore_ascii_case("Cost") {
            break;
        }
        match parse_reward_line(&clean, |id| prices.exists(id)) {
            Some(r) => items.push(r),
            None => unknown.push(clean),
        }
    }
    let cost_lore: Vec<String> = lore
        .iter()
        .skip_while(|l| !clean_hypixel_text(l).eq_ignore_ascii_case("Cost"))
        .cloned()
        .collect();
    let opened = lore.iter().any(|l| {
        let c = clean_hypixel_text(l).to_ascii_lowercase();
        c.contains("already opened") || c.contains("no more chests")
    });
    let key_id = if kuudra {
        detect_kuudra_key(&cost_lore).map(|k| k.id().to_owned())
    } else if cost_lore
        .iter()
        .any(|l| clean_hypixel_text(l) == "Dungeon Chest Key")
    {
        Some(DUNGEON_KEY_ID.to_owned())
    } else {
        None
    };
    let short_name = name.strip_suffix(" Chest").unwrap_or(&name).to_owned();
    Some(ChestPreview::compute(
        short_name,
        Some(slot_idx),
        items,
        unknown,
        parse_coin_cost(&cost_lore),
        key_id,
        opened,
        kuudra,
        prices,
        count_key_cost,
        essence_bonus_pct,
    ))
}

#[derive(Debug, Default)]
pub struct CroesusProfitState {
    pub last_screen_title: String,
    pub chests: Vec<ChestPreview>,
    pub best_slot: Option<(usize, f64)>,
    pub list_lines: Vec<String>,
    pub alert: Option<(String, String, u32, u64)>,
    alerted_in_screen: HashSet<String>,
    last_alert_ms: u64,
    pub frame_counter: u32,
}

impl CroesusProfitState {
    pub fn on_screen_closed(&mut self) {
        self.last_screen_title.clear();
        self.chests.clear();
        self.best_slot = None;
        self.list_lines.clear();
        self.alerted_in_screen.clear();
    }

    pub fn update(
        &mut self,
        title: String,
        chests: Vec<ChestPreview>,
        prices_loaded: bool,
        alert_enabled: bool,
        threshold_millions: f64,
        now_ms: u64,
    ) -> bool {
        if self.last_screen_title != title {
            self.last_screen_title = title.clone();
            self.alerted_in_screen.clear();
        }
        let best = chests
            .iter()
            .filter(|c| !c.opened)
            .max_by(|a, b| a.profit.total_cmp(&b.profit));
        self.best_slot = best.and_then(|b| b.slot_idx.map(|idx| (idx, b.profit)));

        let mut lines = Vec::new();
        if !chests.is_empty() {
            lines.push(format!("Chest Profit · {title}"));
            let mut sorted: Vec<&ChestPreview> = chests.iter().collect();
            sorted.sort_by(|a, b| a.opened.cmp(&b.opened).then(b.profit.total_cmp(&a.profit)));
            for c in sorted {
                if c.opened {
                    lines.push(format!("  {} (opened)", c.name));
                    continue;
                }
                let star = if best.is_some_and(|b| b.slot_idx == c.slot_idx && b.name == c.name) {
                    "★ "
                } else {
                    "  "
                };
                let q = if !c.unknown.is_empty() { " ?" } else { "" };
                let cost_note = if c.cost > 0.0 {
                    format!(
                        " ({} - {}{})",
                        short_format_coins(c.value),
                        short_format_coins(c.cost),
                        if c.key_id.is_some() { " key" } else { "" }
                    )
                } else {
                    String::new()
                };
                lines.push(format!(
                    "{star}{} {}{q}{cost_note}",
                    c.name,
                    format_profit_signed(c.profit)
                ));
            }
            if !prices_loaded {
                lines.push("Prices not loaded yet.".to_owned());
            }
        }
        self.list_lines = lines;

        let mut trigger_sound = false;
        if alert_enabled
            && prices_loaded
            && now_ms.saturating_sub(self.last_alert_ms) >= RECENT_ALERT_MS
        {
            let thresh = threshold_millions * 1_000_000.0;
            if let Some(big) = chests
                .iter()
                .filter(|c| {
                    !c.opened && c.profit >= thresh && !self.alerted_in_screen.contains(&c.name)
                })
                .max_by(|a, b| a.profit.total_cmp(&b.profit))
            {
                self.alerted_in_screen.insert(big.name.clone());
                self.last_alert_ms = now_ms;
                let top_item = big
                    .items
                    .first()
                    .map(|i| i.name.as_str())
                    .unwrap_or(&big.name);
                let title_txt = format!(
                    "{} +{}!",
                    top_item.to_ascii_uppercase(),
                    short_format_coins(big.profit)
                );
                let sub = format!("{title} · {} Chest", big.name);
                self.alert = Some((title_txt, sub, 0x55FF55, now_ms + 3_500));
                trigger_sound = true;
            }
        }

        self.chests = chests;
        trigger_sound
    }

    pub fn active_alert(&self, now_ms: u64) -> Option<(&str, &str, u32)> {
        let (t, s, c, exp) = self.alert.as_ref()?;
        (now_ms < *exp).then_some((t.as_str(), s.as_str(), *c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_reward_lines_essence_books_shards_and_handle() {
        assert_eq!(
            parse_reward_line("Wither Essence x45", |_| false),
            Some(ChestReward {
                id: "ESSENCE_WITHER".into(),
                amount: 45,
                name: "Wither Essence".into(),
            })
        );
        assert_eq!(
            parse_reward_line("Enchanted Book (Strong Vitality V)", |id| {
                id == "ENCHANTMENT_STRONG_MANA_5"
            }),
            Some(ChestReward {
                id: "ENCHANTMENT_STRONG_MANA_5".into(),
                amount: 1,
                name: "Enchanted Book (Strong Vitality V)".into(),
            })
        );
        assert_eq!(
            parse_reward_line("Necron's Handle", |_| false).map(|r| r.id),
            Some("NECRON_HANDLE".into())
        );
        assert_eq!(
            parse_reward_line("Lava Leech Shard x2", |_| false).map(|r| (r.id, r.amount)),
            Some(("SHARD_LAVA_LEECH".into(), 2))
        );
    }

    #[test]
    fn resolves_open_chest_enchanted_book_and_essence_slots() {
        let mut prices = PriceStore::default();
        prices
            .bazaar
            .insert("ENCHANTMENT_ULTIMATE_WISE_1".into(), 22_000.0);
        assert_eq!(
            resolve_chest_slot_reward(
                Some("ENCHANTED_BOOK"),
                &[("ultimate_wise".into(), 1)],
                "Enchanted Book",
                1,
                &prices,
            ),
            Ok(ChestReward {
                id: "ENCHANTMENT_ULTIMATE_WISE_1".into(),
                amount: 1,
                name: "Enchanted Book".into(),
            })
        );
        assert_eq!(
            resolve_chest_slot_reward(None, &[], "Wither Essence x45", 1, &prices),
            Ok(ChestReward {
                id: "ESSENCE_WITHER".into(),
                amount: 45,
                name: "Wither Essence".into(),
            })
        );
        assert_eq!(
            resolve_chest_slot_reward(None, &[], "Close", 1, &prices),
            Err(None)
        );
    }

    #[test]
    fn selects_best_chest_applies_kuudra_essence_bonus_and_dedups_alert() {
        let mut prices = PriceStore::default();
        prices.bazaar.insert("ESSENCE_CRIMSON".into(), 1_000.0);
        prices.lowest_bins.insert("NECRON_HANDLE".into(), 500_000_000.0);
        prices.item_ids.insert("NECRON_HANDLE".into());

        let lore = vec![
            "Contents".into(),
            "Necron's Handle".into(),
            "".into(),
            "Cost".into(),
            "100,000,000 Coins".into(),
        ];
        let bedrock = parse_croesus_slot_lore(12, "Bedrock Chest", &lore, &prices, true, 30)
            .expect("parsed chest");
        assert!((bedrock.profit - 400_000_000.0).abs() < 1.0);

        let mut st = CroesusProfitState::default();
        assert!(st.update("Catacombs - Floor VII".into(), vec![bedrock.clone()], true, true, 20.0, 50_000));
        assert_eq!(st.best_slot.map(|(i, _)| i), Some(12));
        // Duplicate within same screen does not re-trigger.
        assert!(!st.update("Catacombs - Floor VII".into(), vec![bedrock], true, true, 20.0, 51_000));
    }
}
