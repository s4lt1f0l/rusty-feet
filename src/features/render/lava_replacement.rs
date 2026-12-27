//! #31 Lava Replacement — replaces lava visuals with water texture (`LavaReplacement.kt`).
//! Uses Horizon's portable `BlockPart::block_render_visibility` + `SectionGeometry` (zero mixins).

use crate::core::location::Island;

pub const WATER_TINT_ARGB: u32 = 0xFF3F_76E4;
pub const FLUID_SURFACE_HEIGHT: f32 = 0.888;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LavaReplaceConfig {
    pub enabled: bool,
    pub everywhere: bool,
    pub in_kuudra: bool,
    pub in_dungeons: bool,
    pub in_crimson: bool,
}

pub fn should_replace(cfg: &LavaReplaceConfig, area: Island) -> bool {
    if !cfg.enabled || area == Island::Unknown {
        return false;
    }
    if cfg.everywhere || area == Island::SinglePlayer {
        return true;
    }
    (cfg.in_kuudra && area == Island::Kuudra)
        || (cfg.in_dungeons && area == Island::Dungeon)
        || (cfg.in_crimson && area == Island::CrimsonIsle)
}

/// Top face quad (CCW seen from +Y) in section-local coordinates `0.0..=16.0`.
pub fn water_top_quad_positions(lx: f32, ly: f32, lz: f32) -> [[f32; 3]; 4] {
    let x0 = lx.clamp(0.0, 16.0);
    let x1 = (lx + 1.0).clamp(0.0, 16.0);
    let y = (ly + FLUID_SURFACE_HEIGHT).clamp(0.0, 16.0);
    let z0 = lz.clamp(0.0, 16.0);
    let z1 = (lz + 1.0).clamp(0.0, 16.0);
    [[x0, y, z1], [x1, y, z1], [x1, y, z0], [x0, y, z0]]
}

/// Exposed horizontal side face quad (CCW seen from outside) in section-local coordinates `0.0..=16.0`.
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
        assert!(!should_replace(&all, Island::Unknown));

        let kuudra_only = LavaReplaceConfig {
            enabled: true,
            everywhere: false,
            in_kuudra: true,
            in_dungeons: false,
            in_crimson: false,
        };
        assert!(should_replace(&kuudra_only, Island::Kuudra));
        assert!(!should_replace(&kuudra_only, Island::Dungeon));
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
}
