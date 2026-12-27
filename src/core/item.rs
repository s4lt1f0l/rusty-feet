//! Shared SkyBlock item metadata helpers (pure parsing + thin `mod_api` adapters).

use crate::core::text::{parse_legacy_spans, strip_control_codes};
use crate::features::skyblock::item_list::{
    CatalogEntry, build_skull_texture_b64, deterministic_uuid_ints,
};
use mod_api::text::TextStyle;
use mod_api::{ClientHost, Compound, Identifier, ItemKey, ItemStack, Tag, Text};
use std::collections::HashMap;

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

/// Convert legacy Minecraft `§`-formatted text into a styled Horizon [`Text`] tree.
pub fn legacy_to_text(input: &str) -> Text {
    let spans = parse_legacy_spans(input);
    if spans.is_empty() {
        return Text::literal("");
    }
    if spans.len() == 1 {
        let s = &spans[0];
        if s.color_hex.is_none()
            && !s.bold
            && !s.italic
            && !s.underlined
            && !s.strikethrough
            && !s.obfuscated
        {
            return Text::literal(s.text.clone());
        }
    }
    let mut root = Text::literal("");
    root.children.reserve(spans.len());
    for span in spans {
        let mut style = TextStyle::default();
        if let Some(hex) = span.color_hex {
            style.color = Some(hex.to_owned());
        }
        if span.bold {
            style.bold = Some(true);
        }
        if span.italic {
            style.italic = Some(true);
        }
        if span.underlined {
            style.underlined = Some(true);
        }
        if span.strikethrough {
            style.strikethrough = Some(true);
        }
        if span.obfuscated {
            style.obfuscated = Some(true);
        }
        root.children
            .push(Text::literal(span.text).with_style(style));
    }
    root
}

const MAX_CACHED_STACKS: usize = 2048;

/// Bounded cache of synthetic [`ItemStack`] icons built for `ItemList`.
#[derive(Default)]
pub struct SyntheticStackCache {
    item_keys: HashMap<String, Option<ItemKey>>,
    fallback_key: Option<ItemKey>,
    stacks: HashMap<String, ItemStack>,
}

impl SyntheticStackCache {
    pub fn clear(&mut self) {
        self.stacks.clear();
        self.item_keys.clear();
        self.fallback_key = None;
    }

    fn resolve_key(&mut self, host: &dyn ClientHost, mc_item: &str) -> Option<ItemKey> {
        if let Some(&cached) = self.item_keys.get(mc_item) {
            return cached.or_else(|| self.paper_key(host));
        }
        let id_str = if mc_item.contains(':') {
            mc_item.to_owned()
        } else {
            format!("minecraft:{mc_item}")
        };
        let resolved = Identifier::parse(&id_str)
            .ok()
            .and_then(|id| host.item_key(&id));
        self.item_keys.insert(mc_item.to_owned(), resolved);
        resolved.or_else(|| self.paper_key(host))
    }

    fn paper_key(&mut self, host: &dyn ClientHost) -> Option<ItemKey> {
        if let Some(k) = self.fallback_key {
            return Some(k);
        }
        let k = Identifier::parse("minecraft:paper")
            .ok()
            .and_then(|id| host.item_key(&id));
        self.fallback_key = k;
        k
    }

    fn build_skull_stack(
        &self,
        host: &dyn ClientHost,
        key: ItemKey,
        hash: &str,
        glint: bool,
    ) -> ItemStack {
        let b64 = build_skull_texture_b64(hash);
        let [w0, w1, w2, w3] = deterministic_uuid_ints(hash);
        let glint_field = if glint {
            r#","minecraft:enchantment_glint_override":true"#
        } else {
            ""
        };
        let json_full = format!(
            r#"{{"id":"minecraft:player_head","count":1,"components":{{"minecraft:profile":{{"name":"_","id":[{w0},{w1},{w2},{w3}],"properties":[{{"name":"textures","value":"{b64}"}}]}}{glint_field}}}}}"#
        );
        if let Ok(Some(stack)) = host.item_from_json(&json_full) {
            return stack;
        }
        let json_minimal = format!(
            r#"{{"id":"minecraft:player_head","count":1,"components":{{"minecraft:profile":{{"properties":[{{"name":"textures","value":"{b64}"}}]}}{glint_field}}}}}"#
        );
        if let Ok(Some(stack)) = host.item_from_json(&json_minimal) {
            return stack;
        }

        // Fallback when outside a loaded world or codec refuses: build NBT directly.
        let mut stack = ItemStack::of(key);
        let mut prop = Compound::new();
        prop.insert("name".into(), Tag::String("textures".into()));
        prop.insert("value".into(), Tag::String(b64.as_str().into()));

        let mut profile = Compound::new();
        profile.insert("name".into(), Tag::String("_".into()));
        profile.insert("id".into(), Tag::IntArray(vec![w0, w1, w2, w3]));
        profile.insert("properties".into(), Tag::List(vec![Tag::Compound(prop)]));

        let mut patch = Compound::new();
        patch.insert("minecraft:profile".into(), Tag::Compound(profile));
        let _ = stack.apply_components(&patch);
        if glint {
            stack.set_glint_override(host, Some(true));
        }
        stack
    }

    pub fn get_or_build(
        &mut self,
        host: &dyn ClientHost,
        entry: &CatalogEntry,
    ) -> Option<&ItemStack> {
        if self.stacks.contains_key(&entry.id) {
            return self.stacks.get(&entry.id);
        }
        if self.stacks.len() >= MAX_CACHED_STACKS {
            self.stacks.clear();
        }
        let key = self.resolve_key(host, &entry.mc_item)?;
        let stack = if entry.mc_item == "player_head"
            && let Some(hash) = entry.skull_hash.as_deref()
        {
            self.build_skull_stack(host, key, hash, entry.glint)
        } else {
            let mut s = ItemStack::of(key);
            if entry.glint {
                s.set_glint_override(host, Some(true));
            }
            if let Some(rgb) = entry.dyed_color {
                s.set_leather_color(host, Some(rgb));
            }
            s
        };
        Some(self.stacks.entry(entry.id.clone()).or_insert(stack))
    }

    /// Plain fallback stack without profile/component payloads, and overwrites the
    /// cache entry for `id` so failing payloads are not retried every frame.
    pub fn store_fallback(
        &mut self,
        host: &dyn ClientHost,
        id: &str,
        mc_item: &str,
    ) -> Option<ItemStack> {
        let key = self.resolve_key(host, mc_item)?;
        let stack = ItemStack::of(key);
        self.stacks.insert(id.to_owned(), stack.clone());
        Some(stack)
    }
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
