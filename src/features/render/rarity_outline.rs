use crate::core::text::strip_control_codes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkyBlockRarity {
    Common,
    Uncommon,
    Rare,
    Epic,
    Legendary,
    Mythic,
    Divine,
    Special,
    VerySpecial,
    Ultimate,
    Admin,
}

impl SkyBlockRarity {
    pub const fn rgb(self) -> u32 {
        match self {
            Self::Common => 0x00FF_FFFF,
            Self::Uncommon => 0x0055_FF55,
            Self::Rare => 0x0055_55FF,
            Self::Epic => 0x00AA_00AA,
            Self::Legendary => 0x00FF_AA00,
            Self::Mythic => 0x00FF_55FF,
            Self::Divine => 0x0055_FFFF,
            Self::Special | Self::VerySpecial => 0x00FF_5555,
            Self::Ultimate | Self::Admin => 0x00AA_0000,
        }
    }

    pub fn argb(self, alpha: f32) -> u32 {
        let a = (alpha.clamp(0.0, 1.0) * 255.0).round() as u32;
        (a << 24) | self.rgb()
    }
}

fn match_single_rarity(token: &str) -> Option<SkyBlockRarity> {
    match token {
        "COMMON" => Some(SkyBlockRarity::Common),
        "UNCOMMON" => Some(SkyBlockRarity::Uncommon),
        "RARE" => Some(SkyBlockRarity::Rare),
        "EPIC" => Some(SkyBlockRarity::Epic),
        "LEGENDARY" => Some(SkyBlockRarity::Legendary),
        "MYTHIC" => Some(SkyBlockRarity::Mythic),
        "DIVINE" => Some(SkyBlockRarity::Divine),
        "SPECIAL" => Some(SkyBlockRarity::Special),
        "ULTIMATE" => Some(SkyBlockRarity::Ultimate),
        "ADMIN" => Some(SkyBlockRarity::Admin),
        _ => None,
    }
}

fn is_recomb_marker(token: &str) -> bool {
    let mut chars = token.chars();
    let Some(first) = chars.next() else {
        return true;
    };
    if chars.next().is_some() {
        return !token.chars().any(|c| c.is_ascii_alphanumeric());
    }
    first == 'a' || first == 'A' || !first.is_ascii_alphanumeric()
}

fn parse_rarity_line(raw: &str) -> Option<SkyBlockRarity> {
    let cleaned = strip_control_codes(raw);
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed.contains(':') {
        return None;
    }

    let mut tokens: Vec<&str> = trimmed.split_whitespace().collect();
    while tokens.first().is_some_and(|t| is_recomb_marker(t)) {
        tokens.remove(0);
    }
    while tokens.last().is_some_and(|t| is_recomb_marker(t)) {
        tokens.pop();
    }
    if tokens.is_empty() {
        return None;
    }

    for tok in &tokens {
        if tok.chars().any(|c| c.is_ascii_lowercase()) {
            return None;
        }
    }

    let upper: Vec<String> = tokens.iter().map(|t| t.to_ascii_uppercase()).collect();
    let slice = if matches!(upper.first().map(String::as_str), Some("SHINY")) {
        &upper[1..]
    } else {
        &upper[..]
    };

    if slice.len() >= 2 && slice[0] == "VERY" && slice[1] == "SPECIAL" {
        return Some(SkyBlockRarity::VerySpecial);
    }
    if let Some(first) = slice.first()
        && let Some(r) = match_single_rarity(first)
    {
        return Some(r);
    }
    if slice.len() >= 2 && slice[0] == "DUNGEON" {
        return match_single_rarity(&slice[1]);
    }
    None
}

pub fn parse_rarity_from_lore(lore: &[String]) -> Option<SkyBlockRarity> {
    for line in lore.iter().rev() {
        let stripped = strip_control_codes(line);
        if stripped.trim().is_empty() {
            continue;
        }
        if let Some(rarity) = parse_rarity_line(line) {
            return Some(rarity);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_and_decorated_rarities() {
        let lore = vec![
            "§7Damage: §c+260".to_owned(),
            "".to_owned(),
            "§6§lLEGENDARY SWORD".to_owned(),
        ];
        assert_eq!(parse_rarity_from_lore(&lore), Some(SkyBlockRarity::Legendary));

        let recomb = vec![
            "§7Strength: §c+150".to_owned(),
            "§d§l§ka§r §d§lMYTHIC DUNGEON SWORD §k§d§la".to_owned(),
        ];
        assert_eq!(parse_rarity_from_lore(&recomb), Some(SkyBlockRarity::Mythic));

        let shiny = vec!["§d§lSHINY MYTHIC SWORD".to_owned()];
        assert_eq!(parse_rarity_from_lore(&shiny), Some(SkyBlockRarity::Mythic));

        let very_special = vec!["§c§lVERY SPECIAL".to_owned()];
        assert_eq!(
            parse_rarity_from_lore(&very_special),
            Some(SkyBlockRarity::VerySpecial)
        );

        let soulbound = vec![
            "§6§lLEGENDARY PET".to_owned(),
            "§8* Co-op Soulbound *".to_owned(),
        ];
        assert_eq!(
            parse_rarity_from_lore(&soulbound),
            Some(SkyBlockRarity::Legendary)
        );

        let dungeon_first = vec!["§9§lDUNGEON RARE HELMET".to_owned()];
        assert_eq!(
            parse_rarity_from_lore(&dungeon_first),
            Some(SkyBlockRarity::Rare)
        );

        let ah_listing = vec![
            "§7Damage: §c+260".to_owned(),
            "".to_owned(),
            "§d§l§ka§r §d§lMYTHIC DUNGEON SWORD §d§l§ka".to_owned(),
            "§8--------------------".to_owned(),
            "§7Seller: §b[MVP+] Player".to_owned(),
            "§7Bids: §a5 bids".to_owned(),
            "".to_owned(),
            "§7Top bid: §61,200,000,000 coins".to_owned(),
            "§7Bidder: §a[VIP] Buyer".to_owned(),
            "".to_owned(),
            "§7Ends in: §e12h 30m 10s".to_owned(),
            "".to_owned(),
            "§eClick to inspect!".to_owned(),
        ];
        assert_eq!(
            parse_rarity_from_lore(&ah_listing),
            Some(SkyBlockRarity::Mythic)
        );
    }

    #[test]
    fn rejects_non_skyblock_and_prose_lines() {
        let prose = vec!["§7This is a legendary item from the sky.".to_owned()];
        assert_eq!(parse_rarity_from_lore(&prose), None);

        let stats = vec!["§7COMMON: 10%".to_owned()];
        assert_eq!(parse_rarity_from_lore(&stats), None);

        let vanilla = vec!["§7Sharpness V".to_owned(), "§9+7 Attack Damage".to_owned()];
        assert_eq!(parse_rarity_from_lore(&vanilla), None);
    }

    #[test]
    fn argb_encodes_alpha_and_rgb() {
        assert_eq!(SkyBlockRarity::Legendary.argb(1.0), 0xFFFF_AA00);
        assert_eq!(SkyBlockRarity::Epic.argb(0.5), 0x80AA_00AA);
        assert_eq!(SkyBlockRarity::Common.argb(0.0), 0x00FF_FFFF);
    }
}
