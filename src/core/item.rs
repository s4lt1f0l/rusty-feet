//! Shared SkyBlock item metadata helpers (pure parsing + thin `mod_api` adapters).

use crate::core::text::strip_control_codes;
use mod_api::{ClientHost, ItemStack, Tag};

/// Parse `"Strength: +610"` or `"Strength: +1,234.5"` from item lore lines.
pub fn parse_weapon_strength(lore_lines: &[String]) -> f64 {
    for raw in lore_lines {
        let cleaned = strip_control_codes(raw);
        let trimmed = cleaned.trim();
        let Some(rest) = trimmed.strip_prefix("Strength:") else {
            continue;
        };
        let Some(num_part) = rest.trim_start().strip_prefix('+') else {
            continue;
        };
        let mut buf = String::new();
        let mut seen_dot = false;
        for ch in num_part.chars() {
            if ch.is_ascii_digit() {
                buf.push(ch);
            } else if ch == ',' {
                continue;
            } else if ch == '.' && !seen_dot {
                seen_dot = true;
                buf.push(ch);
            } else {
                break;
            }
        }
        if !buf.is_empty()
            && let Ok(val) = buf.parse::<f64>()
            && val.is_finite()
            && val > 0.0
        {
            return val;
        }
    }
    0.0
}

/// Extract Hypixel SkyBlock item ID (`custom_data.id`) from an [`ItemStack`].
pub fn skyblock_item_id(stack: &ItemStack) -> Option<String> {
    let nbt = stack.components()?.as_nbt();
    let custom_data = nbt
        .iter()
        .find(|(k, _)| {
            let ks = k.to_string_lossy();
            ks == "minecraft:custom_data" || ks == "custom_data"
        })
        .map(|(_, v)| v)?;
    let Tag::Compound(map) = custom_data else {
        return None;
    };
    map.iter()
        .find(|(k, _)| k.to_string_lossy() == "id")
        .and_then(|(_, v)| match v {
            Tag::String(s) => Some(s.to_string_lossy()),
            _ => None,
        })
        .filter(|s| !s.is_empty())
}

/// Read an integer attribute from `custom_data`.
pub fn skyblock_custom_data_int(stack: &ItemStack, key: &str) -> Option<i32> {
    let nbt = stack.components()?.as_nbt();
    let custom_data = nbt
        .iter()
        .find(|(k, _)| {
            let ks = k.to_string_lossy();
            ks == "minecraft:custom_data" || ks == "custom_data"
        })
        .map(|(_, v)| v)?;
    let Tag::Compound(map) = custom_data else {
        return None;
    };
    map.iter()
        .find(|(k, _)| k.to_string_lossy() == key)
        .and_then(|(_, v)| match v {
            Tag::Byte(b) => Some(i32::from(*b)),
            Tag::Short(s) => Some(i32::from(*s)),
            Tag::Int(i) => Some(*i),
            Tag::Long(l) => i32::try_from(*l).ok(),
            _ => None,
        })
}

/// Read a boolean attribute from `custom_data` (handles byte/int 1 as true).
pub fn skyblock_custom_data_bool(stack: &ItemStack, key: &str) -> bool {
    skyblock_custom_data_int(stack, key).is_some_and(|v| v != 0)
}

/// Read a string attribute from `custom_data` (e.g. `uuid`, `petInfo`).
pub fn skyblock_custom_data_string(stack: &ItemStack, key: &str) -> Option<String> {
    let nbt = stack.components()?.as_nbt();
    let custom_data = nbt
        .iter()
        .find(|(k, _)| {
            let ks = k.to_string_lossy();
            ks == "minecraft:custom_data" || ks == "custom_data"
        })
        .map(|(_, v)| v)?;
    let Tag::Compound(map) = custom_data else {
        return None;
    };
    map.iter()
        .find(|(k, _)| k.to_string_lossy() == key)
        .and_then(|(_, v)| match v {
            Tag::String(s) => Some(s.to_string_lossy()),
            _ => None,
        })
        .filter(|s| !s.is_empty())
}

/// Read Hypixel `custom_data.enchantments` compound entries (used for Enchanted Books).
pub fn skyblock_enchantments(stack: &ItemStack) -> Vec<(String, i32)> {
    let Some(nbt) = stack.components().map(|c| c.as_nbt()) else {
        return Vec::new();
    };
    let Some((_, Tag::Compound(custom))) = nbt.iter().find(|(k, _)| {
        let ks = k.to_string_lossy();
        ks == "minecraft:custom_data" || ks == "custom_data"
    }) else {
        return Vec::new();
    };
    let Some((_, Tag::Compound(ench))) = custom
        .iter()
        .find(|(k, _)| k.to_string_lossy() == "enchantments")
    else {
        return Vec::new();
    };
    ench.iter()
        .filter_map(|(k, v)| {
            let lvl = match v {
                Tag::Byte(b) => i32::from(*b),
                Tag::Short(s) => i32::from(*s),
                Tag::Int(i) => *i,
                Tag::Long(l) => i32::try_from(*l).ok()?,
                _ => return None,
            };
            Some((k.to_string_lossy(), lvl))
        })
        .collect()
}

/// Read `minecraft:dyed_color` RGB value (`0xRRGGBB`) from item components.
pub fn item_dyed_color(stack: &ItemStack) -> Option<u32> {
    let nbt = stack.components()?.as_nbt();
    let (_, val) = nbt.iter().find(|(k, _)| {
        let ks = k.to_string_lossy();
        ks == "minecraft:dyed_color" || ks == "dyed_color"
    })?;
    match val {
        Tag::Int(i) => Some((*i as u32) & 0x00FF_FFFF),
        Tag::Compound(map) => map
            .iter()
            .find(|(k, _)| k.to_string_lossy() == "rgb")
            .and_then(|(_, v)| match v {
                Tag::Int(i) => Some((*i as u32) & 0x00FF_FFFF),
                _ => None,
            }),
        _ => None,
    }
}

/// Return the Etherwarp teleport range for a held SkyBlock item, if Etherwarp-capable.
pub fn etherwarp_range(stack: &ItemStack) -> Option<f64> {
    let id = skyblock_item_id(stack)?;
    let capable = id == "ETHERWARP_CONDUIT"
        || (matches!(
            id.as_str(),
            "ASPECT_OF_THE_END"
                | "ASPECT_OF_THE_VOID"
                | "ASPECT_OF_THE_LEECH_1"
                | "ASPECT_OF_THE_LEECH_2"
                | "ASPECT_OF_THE_LEECH_3"
        ) && skyblock_custom_data_bool(stack, "ethermerge"));
    if !capable {
        return None;
    }
    let tuned = skyblock_custom_data_int(stack, "tuned_transmission").unwrap_or(0);
    Some(57.0 + tuned.clamp(0, 4) as f64)
}

/// Render an item stack's lore lines to plain strings.
pub fn item_lore_plain(stack: &ItemStack, host: &dyn ClientHost) -> Vec<String> {
    stack
        .lore(host)
        .into_iter()
        .filter_map(|line| host.text_string(&line).ok())
        .collect()
}

/// Compute a SkyBlock weapon's Strength stat from its lore.
pub fn item_weapon_strength(stack: &ItemStack, host: &dyn ClientHost) -> f64 {
    let lore = item_lore_plain(stack, host);
    parse_weapon_strength(&lore)
}

/// Return the plain hover name of an item stack.
pub fn item_hover_name_plain(stack: &ItemStack, host: &dyn ClientHost) -> String {
    strip_control_codes(&host.hover_name(stack)).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_weapon_strength_from_lore_lines() {
        assert_eq!(
            parse_weapon_strength(&[
                "§7Damage: §c+250".into(),
                "§7Strength: §c+610 §e(+30)".into(),
            ]),
            610.0
        );
        assert_eq!(
            parse_weapon_strength(&["Strength: +1,234.5".into()]),
            1234.5
        );
        assert_eq!(parse_weapon_strength(&["No strength here".into()]), 0.0);
        assert_eq!(parse_weapon_strength(&["Strength: -50".into()]), 0.0);
    }
}
