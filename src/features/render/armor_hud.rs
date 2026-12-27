//! #22 Armor HUD — worn armor icons and durability display (`ArmorHud.kt`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurabilityMode {
    Percent,
    Remaining,
    Fraction,
}

impl DurabilityMode {
    pub fn from_choice(choice: usize) -> Self {
        match choice {
            1 => Self::Remaining,
            2 => Self::Fraction,
            _ => Self::Percent,
        }
    }
}

pub fn format_durability(damage: u32, max_damage: u32, mode: DurabilityMode) -> Option<(String, u32)> {
    if max_damage == 0 {
        return None;
    }
    let remaining = max_damage.saturating_sub(damage);
    let pct = (f64::from(remaining) / f64::from(max_damage) * 100.0).clamp(0.0, 100.0);
    let color = durability_color(pct);
    let text = match mode {
        DurabilityMode::Percent => format!("{pct:.0}%"),
        DurabilityMode::Remaining => format!("{remaining}"),
        DurabilityMode::Fraction => format!("{remaining}/{max_damage}"),
    };
    Some((text, color))
}

pub fn durability_color(percent: f64) -> u32 {
    if percent > 50.0 {
        0xFF55_FF55
    } else if percent >= 20.0 {
        0xFFFF_EE55
    } else {
        0xFFFF_5555
    }
}

pub fn armor_hud_base_size(count: usize, horizontal: bool, show_durability: bool) -> [f32; 2] {
    let n = count.max(1) as f32;
    if horizontal {
        let cell_w = if show_durability { 34.0 } else { 18.0 };
        let h = if show_durability { 28.0 } else { 18.0 };
        [n * cell_w + 4.0, h + 4.0]
    } else {
        let w = if show_durability { 54.0 } else { 18.0 };
        [w + 4.0, n * 18.0 + 4.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durability_modes_and_colors() {
        assert_eq!(
            format_durability(0, 100, DurabilityMode::Percent),
            Some(("100%".into(), 0xFF55_FF55))
        );
        assert_eq!(
            format_durability(65, 100, DurabilityMode::Remaining),
            Some(("35".into(), 0xFFFF_EE55))
        );
        assert_eq!(
            format_durability(90, 100, DurabilityMode::Fraction),
            Some(("10/100".into(), 0xFFFF_5555))
        );
        assert_eq!(format_durability(0, 0, DurabilityMode::Percent), None);
    }

    #[test]
    fn computes_vertical_and_horizontal_layout_sizes() {
        let v = armor_hud_base_size(4, false, true);
        let h = armor_hud_base_size(4, true, true);
        assert!(v[1] > v[0]);
        assert!(h[0] > h[1]);
    }
}
