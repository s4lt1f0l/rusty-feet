use crate::core::text::strip_control_codes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NametagHiderConfig {
    pub enabled: bool,
    pub hide_damage_numbers: bool,
    pub hide_mob_nametags: bool,
    pub hide_all_armor_stands: bool,
    pub keep_starred_mobs: bool,
    pub keep_npc_tags: bool,
    pub hide_player_nametags: bool,
}

impl Default for NametagHiderConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            hide_damage_numbers: true,
            hide_mob_nametags: false,
            hide_all_armor_stands: false,
            keep_starred_mobs: true,
            keep_npc_tags: true,
            hide_player_nametags: false,
        }
    }
}

pub fn is_skyblock_mob_nametag(raw: &str) -> bool {
    let stripped = strip_control_codes(raw);
    stripped.contains("[Lv") || ((stripped.contains('❤') || stripped.contains('♥')) && stripped.contains('/'))
}

fn is_damage_wrapper_char(c: char) -> bool {
    matches!(
        c,
        '✧' | '✯' | '⚔' | '✦' | '❤' | '🔥' | '+' | '-' | '!' | ' '
    )
}

pub fn is_damage_indicator_tag(raw: &str) -> bool {
    let stripped = strip_control_codes(raw);
    let trimmed = stripped.trim_matches(is_damage_wrapper_char);
    if trimmed.is_empty() {
        return false;
    }
    let core = if let Some(last) = trimmed.chars().last()
        && matches!(last, 'k' | 'K' | 'm' | 'M' | 'b' | 'B')
    {
        &trimmed[..trimmed.len() - last.len_utf8()]
    } else {
        trimmed
    };
    if core.is_empty() {
        return false;
    }
    let mut has_digit = false;
    for c in core.chars() {
        if c.is_ascii_digit() {
            has_digit = true;
        } else if matches!(c, ',' | '.') {
        } else {
            return false;
        }
    }
    has_digit
}

pub fn should_hide_nametag(
    cfg: &NametagHiderConfig,
    kind: &str,
    text: Option<&str>,
) -> bool {
    if !cfg.enabled {
        return false;
    }
    if kind == "minecraft:player" {
        return cfg.hide_player_nametags;
    }
    if kind == "minecraft:armor_stand"
        && cfg.hide_damage_numbers
        && text.is_some_and(is_damage_indicator_tag)
    {
        return true;
    }
    if cfg.hide_mob_nametags
        && kind != "minecraft:player"
        && kind != "minecraft:item_frame"
        && kind != "minecraft:glow_item_frame"
    {
        if cfg.keep_starred_mobs && text.is_some_and(|t| t.contains('✯') || t.contains('﴾')) {
            return false;
        }
        if cfg.keep_npc_tags
            && text.is_some_and(|t| strip_control_codes(t).contains("[NPC]"))
        {
            return false;
        }
        if kind != "minecraft:armor_stand"
            || cfg.hide_all_armor_stands
            || text.is_some_and(is_skyblock_mob_nametag)
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_skyblock_damage_indicators_and_rejects_mobs() {
        assert!(is_damage_indicator_tag("§712,345"));
        assert!(is_damage_indicator_tag("§f✧§e1§62§c3§c,§f4§e5§66§c✧"));
        assert!(is_damage_indicator_tag("§c1.5M"));
        assert!(is_damage_indicator_tag("§e+500"));
        assert!(is_damage_indicator_tag("§4-1,200!"));
        assert!(is_damage_indicator_tag("§6✯987k✯"));

        assert!(!is_damage_indicator_tag(""));
        assert!(!is_damage_indicator_tag("✧✧"));
        assert!(!is_damage_indicator_tag("M"));
        assert!(!is_damage_indicator_tag("12m3"));
        assert!(!is_damage_indicator_tag("§6[Lv100] §cZealot §a13k/13k❤"));
        assert!(!is_damage_indicator_tag("[NPC] Elle"));
        assert!(!is_damage_indicator_tag("✯ Shadow Assassin"));
    }

    #[test]
    fn hides_only_configured_nametags_and_respects_exclusions() {
        let mut cfg = NametagHiderConfig::default();
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§712,345")
        ));

        cfg.enabled = true;
        assert!(should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§712,345")
        ));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§e[NPC] Elle")
        ));
        assert!(!should_hide_nametag(&cfg, "minecraft:player", Some("Steve")));

        cfg.hide_mob_nametags = true;
        assert!(should_hide_nametag(&cfg, "minecraft:zombie", Some("Zealot")));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:zombie",
            Some("✯ Shadow Assassin")
        ));
        assert!(!should_hide_nametags_for_npc(&cfg));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:item_frame",
            Some("Map")
        ));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("Supply Drop")
        ));
        assert!(should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§6[Lv100] §cZealot §a13k/13k❤")
        ));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§e[NPC] Elle")
        ));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§6﴾ [Lv200] §cKuudra ﴿")
        ));
        cfg.hide_all_armor_stands = true;
        assert!(should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("Supply Drop")
        ));
        assert!(!should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§e[NPC] Elle")
        ));

        cfg.hide_player_nametags = true;
        assert!(should_hide_nametag(&cfg, "minecraft:player", Some("Steve")));
    }

    fn should_hide_nametags_for_npc(cfg: &NametagHiderConfig) -> bool {
        should_hide_nametag(cfg, "minecraft:villager", Some("§e[NPC] Kat"))
    }
}
