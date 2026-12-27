//! #23 Mob Health Bars — world-projected HP bars (`MobHealthBars.kt`).

use crate::core::text::clean_hypixel_text;

#[derive(Debug, Clone)]
pub struct MobBarEntry {
    pub anchor: [f64; 3],
    pub name: String,
    pub hp: f64,
    pub max_hp: f64,
}

fn parse_scaled_number(raw: &str) -> Option<f64> {
    let s = raw.trim().replace(',', "");
    if s.is_empty() {
        return None;
    }
    let (num_part, mult) = match s.as_bytes().last() {
        Some(b'k' | b'K') => (&s[..s.len() - 1], 1_000.0),
        Some(b'm' | b'M') => (&s[..s.len() - 1], 1_000_000.0),
        Some(b'b' | b'B') => (&s[..s.len() - 1], 1_000_000_000.0),
        _ => (s.as_str(), 1.0),
    };
    let val = num_part.parse::<f64>().ok()?;
    (val.is_finite() && val >= 0.0).then_some(val * mult)
}

/// Parse SkyBlock nametags like `"[Lv100] Zealot 13k/13k❤"` into `(name, hp, max_hp)`.
pub fn parse_skyblock_mob_hp(raw_tag: &str) -> Option<(String, f64, f64)> {
    let clean = clean_hypixel_text(raw_tag);
    let heart_idx = clean.find('❤')?;
    let before_heart = clean[..heart_idx].trim_end();
    let (left, max_raw) = before_heart.rsplit_once('/')?;
    let max_hp = parse_scaled_number(max_raw)?;
    if max_hp <= 0.0 {
        return None;
    }
    let (name_part, cur_raw) = left.rsplit_once(char::is_whitespace)?;
    let hp = parse_scaled_number(cur_raw)?;
    let name = name_part.trim();
    if name.is_empty() {
        return None;
    }
    Some((name.to_owned(), hp.min(max_hp), max_hp))
}

pub fn format_hp_compact(val: f64) -> String {
    if !val.is_finite() || val < 0.0 {
        return "0".to_owned();
    }
    if val >= 1_000_000_000.0 {
        format!("{:.1}B", val / 1_000_000_000.0)
    } else if val >= 1_000_000.0 {
        format!("{:.1}M", val / 1_000_000.0)
    } else if val >= 1_000.0 {
        format!("{:.1}k", val / 1_000.0)
    } else {
        format!("{:.0}", val)
    }
}

pub fn health_bar_color(ratio: f32) -> u32 {
    let r = ratio.clamp(0.0, 1.0);
    if r > 0.5 {
        0xFF55_EE55
    } else if r > 0.25 {
        0xFFFF_BB33
    } else {
        0xFFFF_4444
    }
}

#[derive(Debug, Default)]
pub struct MobHealthBarsState {
    pub bars: Vec<MobBarEntry>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_skyblock_mob_hp_tags() {
        assert_eq!(
            parse_skyblock_mob_hp("§8[§7Lv100§8] §cZealot §a13k§f/§a13k§c❤"),
            Some(("[Lv100] Zealot".into(), 13_000.0, 13_000.0))
        );
        assert_eq!(
            parse_skyblock_mob_hp("[Lv50] Boss 1.5M/2M❤"),
            Some(("[Lv50] Boss".into(), 1_500_000.0, 2_000_000.0))
        );
        assert_eq!(
            parse_skyblock_mob_hp("Zombie 500/1,000❤"),
            Some(("Zombie".into(), 500.0, 1_000.0))
        );
        assert_eq!(parse_skyblock_mob_hp("Just a sign"), None);
    }

    #[test]
    fn formats_compact_hp_and_bar_colors() {
        assert_eq!(format_hp_compact(450.0), "450");
        assert_eq!(format_hp_compact(13_500.0), "13.5k");
        assert_eq!(format_hp_compact(2_400_000.0), "2.4M");
        assert_eq!(format_hp_compact(1_200_000_000.0), "1.2B");
        assert_eq!(health_bar_color(0.8), 0xFF55_EE55);
        assert_eq!(health_bar_color(0.4), 0xFFFF_BB33);
        assert_eq!(health_bar_color(0.1), 0xFFFF_4444);
    }
}
