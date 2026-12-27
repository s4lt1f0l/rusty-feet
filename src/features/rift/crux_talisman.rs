//! #17 Crux Talisman — inventory lore parser and progress HUD (`CruxTalisman.kt`).

use crate::core::text::clean_hypixel_text;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CruxEntry {
    pub name: String,
    pub tier: String,
    pub kills: u32,
    pub needed: u32,
    pub maxed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CruxSnapshot {
    pub cruxes: Vec<CruxEntry>,
    pub bonuses: Vec<String>,
}

fn parse_crux_line(line: &str) -> Option<CruxEntry> {
    let trimmed = line.trim();
    let mut parts = trimmed.split_whitespace();
    let tier_raw = parts.next()?;
    if tier_raw.is_empty()
        || !tier_raw
            .chars()
            .all(|c| matches!(c, 'I' | 'V' | '1'..='4' | '-'))
    {
        return None;
    }
    let name_raw = parts.next()?;
    let name = name_raw.strip_suffix(':')?;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    let progress = parts.next()?;
    if progress == "MAXED" {
        return Some(CruxEntry {
            name: name.to_owned(),
            tier: tier_raw.replace('-', "0"),
            kills: 100,
            needed: 100,
            maxed: true,
        });
    }
    let (k_s, n_s) = progress.split_once('/')?;
    let kills = k_s.parse::<u32>().ok()?;
    let needed = n_s.parse::<u32>().ok()?;
    if needed == 0 {
        return None;
    }
    Some(CruxEntry {
        name: name.to_owned(),
        tier: tier_raw.replace('-', "0"),
        kills,
        needed,
        maxed: false,
    })
}

pub fn parse_crux_talisman_lore(lore: &[String]) -> CruxSnapshot {
    let mut snap = CruxSnapshot::default();
    let mut in_bonuses = false;
    for raw in lore {
        let clean = clean_hypixel_text(raw);
        if let Some(entry) = parse_crux_line(&clean) {
            snap.cruxes.push(entry);
            continue;
        }
        if clean.trim_start().starts_with("Total Bonuses") {
            in_bonuses = true;
            continue;
        }
        if in_bonuses {
            let trimmed = clean.trim();
            if trimmed.is_empty() {
                in_bonuses = false;
            } else {
                snap.bonuses.push(trimmed.to_owned());
            }
        }
    }
    snap
}

pub fn format_crux_hud(
    snap: &CruxSnapshot,
    compact_when_maxed: bool,
    show_bonuses: bool,
) -> Vec<String> {
    let mut lines = Vec::new();
    if !snap.cruxes.is_empty() {
        let all_maxed = snap.cruxes.iter().all(|c| c.maxed);
        let sum: f64 = snap
            .cruxes
            .iter()
            .map(|c| {
                if c.maxed {
                    100.0
                } else {
                    (f64::from(c.kills) / f64::from(c.needed).max(1.0) * 100.0).min(100.0)
                }
            })
            .sum();
        let percent = sum / snap.cruxes.len() as f64;
        if all_maxed && compact_when_maxed {
            lines.push("Crux Talisman Progress: MAXED!".to_owned());
        } else {
            lines.push(format!("Crux Talisman Progress: {percent:.1}%"));
            for c in &snap.cruxes {
                if c.maxed {
                    lines.push(format!("  {} {}: MAXED", c.tier, c.name));
                } else {
                    lines.push(format!("  {} {}: {}/{} kills", c.tier, c.name, c.kills, c.needed));
                }
            }
        }
    }
    if show_bonuses && !snap.bonuses.is_empty() {
        lines.push("Bonuses:".to_owned());
        for b in &snap.bonuses {
            lines.push(format!("  {b}"));
        }
    }
    lines
}

#[derive(Debug, Default)]
pub struct CruxTalismanState {
    pub lines: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_partial_and_maxed_crux_lore() {
        let lore = vec![
            "§7Not a crux line".to_owned(),
            "§71 Shy: 50/100".to_owned(),
            "§7II Shadow: MAXED".to_owned(),
            "".to_owned(),
            "§7Total Bonuses:".to_owned(),
            "§a+10 Rift Time".to_owned(),
            "".to_owned(),
        ];
        let snap = parse_crux_talisman_lore(&lore);
        assert_eq!(snap.cruxes.len(), 2);
        assert_eq!(snap.cruxes[0].kills, 50);
        assert_eq!(snap.cruxes[0].needed, 100);
        assert!(snap.cruxes[1].maxed);
        assert_eq!(snap.bonuses, vec!["+10 Rift Time"]);

        let hud = format_crux_hud(&snap, true, true);
        assert!(hud[0].contains("75.0%"));
        assert!(hud.iter().any(|l| l.contains("MAXED")));
        assert!(hud.iter().any(|l| l.contains("+10 Rift Time")));

        let maxed = CruxSnapshot {
            cruxes: vec![CruxEntry {
                name: "Shy".into(),
                tier: "II".into(),
                kills: 100,
                needed: 100,
                maxed: true,
            }],
            bonuses: vec![],
        };
        assert_eq!(
            format_crux_hud(&maxed, true, false),
            vec!["Crux Talisman Progress: MAXED!"]
        );
    }
}
