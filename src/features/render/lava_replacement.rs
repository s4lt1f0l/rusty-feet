use crate::core::location::Island;

pub const WATER_TINT_ARGB: u32 = 0xFF3F_76E4;
pub const FLUID_SURFACE_HEIGHT: f32 = 0.888;

pub const LAVA_COLOR_OPTIONS: &[&str] = &[
    "Water Blue",
    "Cyan",
    "Violet",
    "Emerald",
    "Crimson",
    "White",
    "Lava Orange",
];

pub const WATER_COLOR_OPTIONS: &[&str] = &[
    "Vanilla",
    "Crystal Cyan",
    "Deep Blue",
    "Emerald",
    "Violet",
    "Clear White",
];

pub fn lava_color_argb(choice: usize, opacity: f64) -> u32 {
    let rgb = match choice {
        1 => 0x0022_D3EE,
        2 => 0x008B_5CF6,
        3 => 0x0010_B981,
        4 => 0x00EF_4444,
        5 => 0x00F8_FAFC,
        6 => 0x00F9_7316,
        _ => WATER_TINT_ARGB & 0x00FF_FFFF,
    };
    let clamped = if opacity.is_finite() {
        opacity.clamp(0.1, 1.0)
    } else {
        1.0
    };
    let alpha = (clamped * 255.0).round().clamp(1.0, 255.0) as u32;
    (alpha << 24) | rgb
}

pub fn water_color_rgb(choice: usize) -> Option<u32> {
    match choice {
        1 => Some(0x0022_D3EE),
        2 => Some(0x001D_4ED8),
        3 => Some(0x0010_B981),
        4 => Some(0x008B_5CF6),
        5 => Some(0x00E2_E8F0),
        _ => None,
    }
}

pub const fn is_translucent_argb(argb: u32) -> bool {
    (argb >> 24) < 0xFF
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LavaReplaceConfig {
    pub enabled: bool,
    pub everywhere: bool,
    pub in_kuudra: bool,
    pub in_dungeons: bool,
    pub in_crimson: bool,
}

pub fn should_replace(cfg: &LavaReplaceConfig, area: Island) -> bool {
    if !cfg.enabled {
        return false;
    }
    if cfg.everywhere || area == Island::SinglePlayer {
        return true;
    }
    (cfg.in_kuudra && area == Island::Kuudra)
        || (cfg.in_dungeons && area == Island::Dungeon)
        || (cfg.in_crimson && area == Island::CrimsonIsle)
}

pub fn water_top_quad_positions(lx: f32, ly: f32, lz: f32) -> [[f32; 3]; 4] {
    let x0 = lx.clamp(0.0, 16.0);
    let x1 = (lx + 1.0).clamp(0.0, 16.0);
    let y = (ly + FLUID_SURFACE_HEIGHT).clamp(0.0, 16.0);
    let z0 = lz.clamp(0.0, 16.0);
    let z1 = (lz + 1.0).clamp(0.0, 16.0);
    [[x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0]]
}

pub fn water_side_quad_positions(lx: f32, ly: f32, lz: f32, dir: [i32; 3]) -> Option<[[f32; 3]; 4]> {
    let x0 = lx.clamp(0.0, 16.0);
    let x1 = (lx + 1.0).clamp(0.0, 16.0);
    let y0 = ly.clamp(0.0, 16.0);
    let y1 = (ly + FLUID_SURFACE_HEIGHT).clamp(0.0, 16.0);
    let z0 = lz.clamp(0.0, 16.0);
    let z1 = (lz + 1.0).clamp(0.0, 16.0);
    match dir {
        [0, 0, 1] => Some([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]]),
        [0, 0, -1] => Some([[x1, y0, z0], [x0, y0, z0], [x0, y1, z0], [x1, y1, z0]]),
        [1, 0, 0] => Some([[x1, y0, z1], [x1, y0, z0], [x1, y1, z0], [x1, y1, z1]]),
        [-1, 0, 0] => Some([[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]]),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gates_replacement_by_enabled_and_island_flags() {
        let off = LavaReplaceConfig {
            enabled: false,
            everywhere: true,
            in_kuudra: true,
            in_dungeons: true,
            in_crimson: true,
        };
        assert!(!should_replace(&off, Island::Hub));

        let all = LavaReplaceConfig {
            enabled: true,
            ..off
        };
        assert!(should_replace(&all, Island::Hub));
        assert!(should_replace(&all, Island::Unknown));

        let kuudra_only = LavaReplaceConfig {
            enabled: true,
            everywhere: false,
            in_kuudra: true,
            in_dungeons: false,
            in_crimson: false,
        };
        assert!(should_replace(&kuudra_only, Island::Kuudra));
        assert!(!should_replace(&kuudra_only, Island::Dungeon));
        assert!(!should_replace(&kuudra_only, Island::Unknown));
        assert!(should_replace(&kuudra_only, Island::SinglePlayer));
    }

    #[test]
    fn quad_positions_stay_within_section_bounds() {
        let top = water_top_quad_positions(15.0, 15.0, 0.0);
        for p in top {
            assert!((0.0..=16.0).contains(&p[0]));
            assert!((0.0..=16.0).contains(&p[1]));
            assert!((0.0..=16.0).contains(&p[2]));
        }
        let side = water_side_quad_positions(0.0, 0.0, 15.0, [0, 0, 1]).unwrap();
        for p in side {
            assert!((0.0..=16.0).contains(&p[0]));
            assert!((0.0..=16.0).contains(&p[1]));
            assert!((0.0..=16.0).contains(&p[2]));
        }
        assert!(water_side_quad_positions(0.0, 0.0, 0.0, [0, 1, 0]).is_none());
    }

    #[test]
    fn color_presets_and_opacity_pack_correctly() {
        assert_eq!(lava_color_argb(0, 1.0), WATER_TINT_ARGB);
        assert!(!is_translucent_argb(lava_color_argb(0, 1.0)));
        let half = lava_color_argb(1, 0.5);
        assert_eq!(half & 0x00FF_FFFF, 0x0022_D3EE);
        assert_eq!(half >> 24, 128);
        assert!(is_translucent_argb(half));
        assert_eq!(lava_color_argb(2, -5.0) >> 24, 26);
        assert_eq!(lava_color_argb(3, f64::NAN) >> 24, 255);
        assert_eq!(lava_color_argb(99, 1.0), WATER_TINT_ARGB);

        assert_eq!(water_color_rgb(0), None);
        assert_eq!(water_color_rgb(1), Some(0x0022_D3EE));
        assert_eq!(water_color_rgb(5), Some(0x00E2_E8F0));
        assert_eq!(water_color_rgb(99), None);
    }
}
