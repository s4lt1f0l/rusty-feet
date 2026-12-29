pub const PARTICLE_EXPLOSIONS: u32 = 1 << 0;
pub const PARTICLE_DAMAGE_HEARTS: u32 = 1 << 1;
pub const PARTICLE_POTION_SWIRLS: u32 = 1 << 2;
pub const PARTICLE_CRITS: u32 = 1 << 3;
pub const PARTICLE_FIRE_SMOKE: u32 = 1 << 4;
pub const PARTICLE_FIREWORKS: u32 = 1 << 5;

pub const OVERLAY_FIRE: u32 = 1 << 0;
pub const OVERLAY_WATER: u32 = 1 << 1;
pub const OVERLAY_BLOCK: u32 = 1 << 2;
pub const OVERLAY_VIGNETTE: u32 = 1 << 3;
pub const OVERLAY_PUMPKIN: u32 = 1 << 4;
pub const OVERLAY_POWDER_SNOW: u32 = 1 << 5;
pub const OVERLAY_PORTAL: u32 = 1 << 6;
pub const OVERLAY_SPYGLASS: u32 = 1 << 7;
pub const OVERLAY_BOSS_BAR: u32 = 1 << 8;
pub const OVERLAY_WEATHER: u32 = 1 << 9;
pub const OVERLAY_ENTITY_FIRE: u32 = 1 << 10;
pub const OVERLAY_NAUSEA: u32 = 1 << 11;
pub const OVERLAY_DARKNESS: u32 = 1 << 12;

pub const ENTITY_FALLING_BLOCKS: u32 = 1 << 0;
pub const ENTITY_LIGHTNING: u32 = 1 << 1;
pub const ENTITY_ARROWS: u32 = 1 << 2;
pub const ENTITY_FIREWORKS: u32 = 1 << 3;
pub const ENTITY_XP_ORBS: u32 = 1 << 4;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ParticleFlags {
    pub explosions: bool,
    pub damage_hearts: bool,
    pub potion_swirls: bool,
    pub crits: bool,
    pub fire_smoke: bool,
    pub fireworks: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverlayFlags {
    pub fire: bool,
    pub water: bool,
    pub block: bool,
    pub vignette: bool,
    pub pumpkin: bool,
    pub portal: bool,
    pub boss_bar: bool,
    pub weather: bool,
    pub entity_fire: bool,
    pub nausea: bool,
    pub darkness: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EntityFlags {
    pub falling_blocks: bool,
    pub lightning: bool,
    pub arrows: bool,
    pub fireworks: bool,
    pub xp_orbs: bool,
}

pub fn particle_mask_from_flags(f: ParticleFlags) -> u32 {
    let mut m = 0;
    if f.explosions {
        m |= PARTICLE_EXPLOSIONS;
    }
    if f.damage_hearts {
        m |= PARTICLE_DAMAGE_HEARTS;
    }
    if f.potion_swirls {
        m |= PARTICLE_POTION_SWIRLS;
    }
    if f.crits {
        m |= PARTICLE_CRITS;
    }
    if f.fire_smoke {
        m |= PARTICLE_FIRE_SMOKE;
    }
    if f.fireworks {
        m |= PARTICLE_FIREWORKS;
    }
    m
}

pub fn overlay_mask_from_flags(f: OverlayFlags) -> u32 {
    let mut m = 0;
    if f.fire {
        m |= OVERLAY_FIRE;
    }
    if f.water {
        m |= OVERLAY_WATER;
    }
    if f.block {
        m |= OVERLAY_BLOCK;
    }
    if f.vignette {
        m |= OVERLAY_VIGNETTE;
    }
    if f.pumpkin {
        m |= OVERLAY_PUMPKIN;
    }
    if f.portal {
        m |= OVERLAY_PORTAL;
    }
    if f.boss_bar {
        m |= OVERLAY_BOSS_BAR;
    }
    if f.weather {
        m |= OVERLAY_WEATHER;
    }
    if f.entity_fire {
        m |= OVERLAY_ENTITY_FIRE;
    }
    if f.nausea {
        m |= OVERLAY_NAUSEA;
    }
    if f.darkness {
        m |= OVERLAY_DARKNESS;
    }
    m
}

pub fn entity_mask_from_flags(f: EntityFlags) -> u32 {
    let mut m = 0;
    if f.falling_blocks {
        m |= ENTITY_FALLING_BLOCKS;
    }
    if f.lightning {
        m |= ENTITY_LIGHTNING;
    }
    if f.arrows {
        m |= ENTITY_ARROWS;
    }
    if f.fireworks {
        m |= ENTITY_FIREWORKS;
    }
    if f.xp_orbs {
        m |= ENTITY_XP_ORBS;
    }
    m
}

pub fn should_hide_non_living_kind(mask: u32, kind: &str) -> bool {
    if mask == 0 {
        return false;
    }
    match kind {
        "minecraft:falling_block" => (mask & ENTITY_FALLING_BLOCKS) != 0,
        "minecraft:lightning_bolt" => (mask & ENTITY_LIGHTNING) != 0,
        "minecraft:arrow" | "minecraft:spectral_arrow" => (mask & ENTITY_ARROWS) != 0,
        "minecraft:firework_rocket" => (mask & ENTITY_FIREWORKS) != 0,
        "minecraft:experience_orb" => (mask & ENTITY_XP_ORBS) != 0,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_masks_and_maps_non_living_kinds() {
        let pm = particle_mask_from_flags(ParticleFlags {
            explosions: true,
            crits: true,
            ..ParticleFlags::default()
        });
        assert_eq!(pm, PARTICLE_EXPLOSIONS | PARTICLE_CRITS);

        let om = overlay_mask_from_flags(OverlayFlags {
            fire: true,
            vignette: true,
            boss_bar: true,
            weather: true,
            entity_fire: true,
            nausea: true,
            darkness: true,
            ..OverlayFlags::default()
        });
        assert_eq!(
            om,
            OVERLAY_FIRE
                | OVERLAY_VIGNETTE
                | OVERLAY_BOSS_BAR
                | OVERLAY_WEATHER
                | OVERLAY_ENTITY_FIRE
                | OVERLAY_NAUSEA
                | OVERLAY_DARKNESS
        );
        assert_eq!(om & OVERLAY_POWDER_SNOW, 0);
        assert_eq!(om & OVERLAY_SPYGLASS, 0);

        let em = entity_mask_from_flags(EntityFlags {
            falling_blocks: true,
            arrows: true,
            ..EntityFlags::default()
        });
        assert!(should_hide_non_living_kind(em, "minecraft:falling_block"));
        assert!(should_hide_non_living_kind(em, "minecraft:arrow"));
        assert!(should_hide_non_living_kind(em, "minecraft:spectral_arrow"));
        assert!(!should_hide_non_living_kind(em, "minecraft:lightning_bolt"));
        assert!(!should_hide_non_living_kind(em, "minecraft:item"));
        assert!(!should_hide_non_living_kind(0, "minecraft:arrow"));
    }
}
