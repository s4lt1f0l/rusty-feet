pub const ARROW_COLOR_OPTIONS: &[&str] = &["White", "Red", "Gold", "Cyan", "Green", "Violet"];
pub const MAX_ARROW_BOXES: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrowHitboxesConfig {
    pub enabled: bool,
    pub color: usize,
    pub opacity: f64,
    pub line_width: f64,
    pub filled: bool,
    pub max_distance: f64,
}

impl Default for ArrowHitboxesConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            color: 2,
            opacity: 0.9,
            line_width: 2.0,
            filled: false,
            max_distance: 48.0,
        }
    }
}

pub fn is_arrow_kind(kind: &str) -> bool {
    kind == "minecraft:arrow" || kind == "minecraft:spectral_arrow"
}

pub fn arrow_aabb(pos: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    (
        [pos[0] - 0.25, pos[1], pos[2] - 0.25],
        [pos[0] + 0.25, pos[1] + 0.5, pos[2] + 0.25],
    )
}

pub fn arrow_color_argb(choice: usize, opacity: f64) -> u32 {
    let rgb = match choice {
        0 => 0x00FF_FFFF,
        1 => 0x00EF_4444,
        2 => 0x00F5_9E0B,
        3 => 0x0022_D3EE,
        4 => 0x0010_B981,
        5 => 0x008B_5CF6,
        _ => 0x00F5_9E0B,
    };
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.9
    };
    let a = (op * 255.0).round() as u32;
    (a << 24) | rgb
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_arrow_kinds_and_builds_vanilla_aabb() {
        assert!(is_arrow_kind("minecraft:arrow"));
        assert!(is_arrow_kind("minecraft:spectral_arrow"));
        assert!(!is_arrow_kind("minecraft:item"));
        assert!(!is_arrow_kind("minecraft:trident"));

        let (min, max) = arrow_aabb([2.0, 64.0, -4.0]);
        assert_eq!(min, [1.75, 64.0, -4.25]);
        assert_eq!(max, [2.25, 64.5, -3.75]);
    }

    #[test]
    fn packs_arrow_color_and_clamps_opacity() {
        assert_eq!(arrow_color_argb(2, 1.0), 0xFFF5_9E0B);
        assert_eq!(arrow_color_argb(0, 0.5), 0x80FF_FFFF);
        assert_eq!(arrow_color_argb(99, 2.0), 0xFFF5_9E0B);
    }
}
