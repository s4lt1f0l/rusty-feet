use crate::features::render::block_overlay;

pub const SNEAK_EYE_HEIGHT: f64 = 1.27;
pub const STAND_EYE_HEIGHT: f64 = 1.62;

pub const ETHERWARP_STYLES: &[&str] = &["Filled + Outline", "Outline", "Filled"];
pub const ETHERWARP_VALID_COLORS: &[&str] = &[
    "Green",
    "Cyan",
    "White",
    "Violet",
    "Gold",
    "Pink",
    "Rainbow",
];
pub const ETHERWARP_INVALID_COLORS: &[&str] = &["Red", "Orange", "White", "Magenta", "Yellow"];
pub const ETHERWARP_SOUND_OPTIONS: &[&str] = &[
    "Vanilla",
    "Mute",
    "Note Pling",
    "XP Orb",
    "Blaze Hurt",
    "Enderman Teleport",
    "Anvil Land",
    "Amethyst Chime",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockFlags {
    pub passable: bool,
    pub obstructs: bool,
    pub stand_offset: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EtherwarpHit {
    pub pos: [i32; 3],
    pub valid: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EtherwarpConfig {
    pub enabled: bool,
    pub only_sneaking: bool,
    pub show_fail: bool,
    pub render_style: usize,
    pub valid_color: usize,
    pub invalid_color: usize,
    pub fill_opacity: f64,
    pub outline_opacity: f64,
    pub line_width: f64,
    pub hud_dot: bool,
    pub dot_size: f64,
    pub sound_mode: usize,
    pub sound_volume: f64,
    pub sound_pitch: f64,
}

impl Default for EtherwarpConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            only_sneaking: true,
            show_fail: true,
            render_style: 0,
            valid_color: 0,
            invalid_color: 0,
            fill_opacity: 0.25,
            outline_opacity: 0.9,
            line_width: 2.5,
            hud_dot: false,
            dot_size: 4.0,
            sound_mode: 0,
            sound_volume: 1.0,
            sound_pitch: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EtherwarpSoundAction {
    Keep,
    Mute,
    Replace {
        identifier: &'static str,
        volume: f32,
        pitch: f32,
    },
}

pub fn classify_block(id: &str, collisions: &[[f64; 6]]) -> BlockFlags {
    let path = id.strip_prefix("minecraft:").unwrap_or(id);
    if matches!(path, "air" | "cave_air" | "void_air") {
        return BlockFlags {
            passable: true,
            obstructs: false,
            stand_offset: 1,
        };
    }
    let no_hitbox = path.ends_with("_sign")
        || path.ends_with("_banner")
        || path == "tripwire_hook"
        || path.ends_with("_pressure_plate");
    let is_skull = (path.ends_with("_skull") || path.ends_with("_head")) && path != "piston_head";
    let is_flower_pot = path == "flower_pot" || path.starts_with("potted_");
    let explicit_passable = path.ends_with("_button")
        || is_skull
        || path == "ladder"
        || path == "bubble_column"
        || is_flower_pot
        || path == "piston_head"
        || path == "lever"
        || path == "nether_wart"
        || path == "comparator"
        || path == "redstone_torch"
        || path == "redstone_wall_torch"
        || path == "repeater";
    let blocks_feet = is_skull
        || path == "comparator"
        || path == "repeater"
        || is_flower_pot
        || path == "ladder";
    let passable = !no_hitbox && (explicit_passable || collisions.is_empty());
    let obstructs = (!passable && !no_hitbox) || blocks_feet;
    let max_y = collisions
        .iter()
        .filter(|c| c[4].is_finite())
        .map(|c| c[4])
        .fold(0.0_f64, f64::max);
    let stand_offset = (max_y.ceil() as i32).max(1);
    BlockFlags {
        passable,
        obstructs,
        stand_offset,
    }
}

pub fn resolve_eye_height(is_conduit: bool, sneaking: bool) -> f64 {
    if is_conduit && !sneaking {
        STAND_EYE_HEIGHT
    } else {
        SNEAK_EYE_HEIGHT
    }
}

pub fn should_show_overlay(cfg: &EtherwarpConfig, is_conduit: bool, sneaking: bool) -> bool {
    cfg.enabled && (is_conduit || !cfg.only_sneaking || sneaking)
}

pub fn interpolate_pose(
    prev_pos: [f64; 3],
    pos: [f64; 3],
    prev_rot: [f32; 2],
    rot: [f32; 2],
    partial: f32,
) -> ([f64; 3], f32, f32) {
    let p = if partial.is_finite() {
        partial.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let pf = f64::from(p);
    let ipos = [
        prev_pos[0] + (pos[0] - prev_pos[0]) * pf,
        prev_pos[1] + (pos[1] - prev_pos[1]) * pf,
        prev_pos[2] + (pos[2] - prev_pos[2]) * pf,
    ];
    let dyaw = (rot[0] - prev_rot[0] + 180.0).rem_euclid(360.0) - 180.0;
    let iyaw = prev_rot[0] + dyaw * p;
    let ipitch = prev_rot[1] + (rot[1] - prev_rot[1]) * p;
    (ipos, iyaw, ipitch)
}

pub fn look_vector(yaw_deg: f32, pitch_deg: f32) -> [f64; 3] {
    let yaw = f64::from(yaw_deg).to_radians();
    let pitch = f64::from(pitch_deg).to_radians();
    let cp = pitch.cos();
    [-yaw.sin() * cp, -pitch.sin(), yaw.cos() * cp]
}

pub fn raycast_etherwarp<F>(
    eye: [f64; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    range: f64,
    mut classify: F,
) -> Option<EtherwarpHit>
where
    F: FnMut([i32; 3]) -> BlockFlags,
{
    if !range.is_finite() || range <= 0.0 {
        return None;
    }
    let dir = look_vector(yaw_deg, pitch_deg);
    let end_x = eye[0] + dir[0] * range;
    let end_y = eye[1] + dir[1] * range;
    let end_z = eye[2] + dir[2] * range;
    let dir_x = end_x - eye[0];
    let dir_y = end_y - eye[1];
    let dir_z = end_z - eye[2];

    let mut x = eye[0].floor() as i32;
    let mut y = eye[1].floor() as i32;
    let mut z = eye[2].floor() as i32;

    let step_x = if dir_x > 0.0 {
        1
    } else if dir_x < 0.0 {
        -1
    } else {
        0
    };
    let step_y = if dir_y > 0.0 {
        1
    } else if dir_y < 0.0 {
        -1
    } else {
        0
    };
    let step_z = if dir_z > 0.0 {
        1
    } else if dir_z < 0.0 {
        -1
    } else {
        0
    };

    let t_delta_x = if dir_x != 0.0 {
        (1.0 / dir_x).abs()
    } else {
        f64::INFINITY
    };
    let t_delta_y = if dir_y != 0.0 {
        (1.0 / dir_y).abs()
    } else {
        f64::INFINITY
    };
    let t_delta_z = if dir_z != 0.0 {
        (1.0 / dir_z).abs()
    } else {
        f64::INFINITY
    };

    let mut t_max_x = if step_x < 0 {
        (eye[0] - f64::from(x)) * t_delta_x
    } else if step_x > 0 {
        (f64::from(x + 1) - eye[0]) * t_delta_x
    } else {
        f64::INFINITY
    };
    let mut t_max_y = if step_y < 0 {
        (eye[1] - f64::from(y)) * t_delta_y
    } else if step_y > 0 {
        (f64::from(y + 1) - eye[1]) * t_delta_y
    } else {
        f64::INFINITY
    };
    let mut t_max_z = if step_z < 0 {
        (eye[2] - f64::from(z)) * t_delta_z
    } else if step_z > 0 {
        (f64::from(z + 1) - eye[2]) * t_delta_z
    } else {
        f64::INFINITY
    };

    let mut remaining = ((end_x.floor() as i32 - x).abs()
        + (end_y.floor() as i32 - y).abs()
        + (end_z.floor() as i32 - z).abs())
    .min(256);

    loop {
        let flags = classify([x, y, z]);
        if !flags.passable {
            let feet_y = y + flags.stand_offset;
            let valid = !classify([x, feet_y, z]).obstructs
                && !classify([x, feet_y + 1, z]).obstructs;
            return Some(EtherwarpHit {
                pos: [x, y, z],
                valid,
            });
        }
        if remaining == 0 {
            return None;
        }
        remaining -= 1;
        if t_max_x <= t_max_y && t_max_x <= t_max_z {
            t_max_x += t_delta_x;
            x += step_x;
        } else if t_max_y <= t_max_z {
            t_max_y += t_delta_y;
            y += step_y;
        } else {
            t_max_z += t_delta_z;
            z += step_z;
        }
    }
}

pub fn resolve_valid_rgb(choice: usize, now_ms: i64) -> u32 {
    match choice {
        0 => 0x0055_FF55,
        1 => 0x0022_D3EE,
        2 => 0x00FF_FFFF,
        3 => 0x008B_5CF6,
        4 => 0x00F5_9E0B,
        5 => 0x00F4_72B6,
        6 => {
            let hue = ((now_ms.rem_euclid(4000)) as f64 / 4000.0) * 360.0;
            block_overlay::hsv_to_rgb(hue, 0.85, 1.0)
        }
        _ => 0x0055_FF55,
    }
}

pub fn resolve_invalid_rgb(choice: usize) -> u32 {
    match choice {
        0 => 0x00FF_5555,
        1 => 0x00F9_7316,
        2 => 0x00FF_FFFF,
        3 => 0x00E8_79F9,
        4 => 0x00FA_CC15,
        _ => 0x00FF_5555,
    }
}

pub fn pack_argb(rgb: u32, opacity: f64) -> u32 {
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let a = (op * 255.0).round() as u32;
    (a << 24) | (rgb & 0x00FF_FFFF)
}

pub fn is_etherwarp_sound(identifier: &str, pitch: f32) -> bool {
    identifier.ends_with("entity.ender_dragon.hurt")
        && pitch.is_finite()
        && (pitch - 0.53968257).abs() < 0.03
}

pub fn evaluate_etherwarp_sound(
    cfg: &EtherwarpConfig,
    identifier: &str,
    pitch: f32,
) -> EtherwarpSoundAction {
    if !cfg.enabled || cfg.sound_mode == 0 || !is_etherwarp_sound(identifier, pitch) {
        return EtherwarpSoundAction::Keep;
    }
    if cfg.sound_mode == 1 {
        return EtherwarpSoundAction::Mute;
    }
    let replacement = match cfg.sound_mode {
        2 => "minecraft:block.note_block.pling",
        3 => "minecraft:entity.experience_orb.pickup",
        4 => "minecraft:entity.blaze.hurt",
        5 => "minecraft:entity.enderman.teleport",
        6 => "minecraft:block.anvil.land",
        7 => "minecraft:block.amethyst_block.chime",
        _ => return EtherwarpSoundAction::Keep,
    };
    let vol = if cfg.sound_volume.is_finite() {
        cfg.sound_volume.clamp(0.0, 2.0) as f32
    } else {
        1.0
    };
    let pt = if cfg.sound_pitch.is_finite() {
        cfg.sound_pitch.clamp(0.5, 2.0) as f32
    } else {
        1.0
    };
    EtherwarpSoundAction::Replace {
        identifier: replacement,
        volume: vol,
        pitch: pt,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL_BOX: [[f64; 6]; 1] = [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]];
    const FENCE_BOX: [[f64; 6]; 1] = [[0.375, 0.0, 0.375, 0.625, 1.5, 0.625]];
    const CARPET_BOX: [[f64; 6]; 1] = [[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]];
    const SKULL_BOX: [[f64; 6]; 1] = [[0.25, 0.0, 0.25, 0.75, 0.5, 0.75]];

    #[test]
    fn classifies_blocks_using_odin_rules() {
        assert_eq!(
            classify_block("minecraft:air", &[]),
            BlockFlags {
                passable: true,
                obstructs: false,
                stand_offset: 1
            }
        );
        assert_eq!(
            classify_block("minecraft:stone", &FULL_BOX),
            BlockFlags {
                passable: false,
                obstructs: true,
                stand_offset: 1
            }
        );
        assert_eq!(
            classify_block("minecraft:oak_fence", &FENCE_BOX),
            BlockFlags {
                passable: false,
                obstructs: true,
                stand_offset: 2
            }
        );
        assert_eq!(
            classify_block("minecraft:cobblestone_wall", &FENCE_BOX),
            BlockFlags {
                passable: false,
                obstructs: true,
                stand_offset: 2
            }
        );
        assert_eq!(
            classify_block("minecraft:red_carpet", &CARPET_BOX),
            BlockFlags {
                passable: false,
                obstructs: true,
                stand_offset: 1
            }
        );
        assert_eq!(
            classify_block("minecraft:snow", &CARPET_BOX),
            BlockFlags {
                passable: false,
                obstructs: true,
                stand_offset: 1
            }
        );
        for no_hit in [
            "minecraft:oak_sign",
            "minecraft:white_banner",
            "minecraft:oak_pressure_plate",
            "minecraft:tripwire_hook",
        ] {
            assert_eq!(
                classify_block(no_hit, &[]),
                BlockFlags {
                    passable: false,
                    obstructs: false,
                    stand_offset: 1
                }
            );
        }
        for blocking_passable in [
            "minecraft:player_head",
            "minecraft:skeleton_skull",
            "minecraft:ladder",
            "minecraft:flower_pot",
            "minecraft:potted_oak_sapling",
            "minecraft:repeater",
            "minecraft:comparator",
        ] {
            assert_eq!(
                classify_block(blocking_passable, &SKULL_BOX),
                BlockFlags {
                    passable: true,
                    obstructs: true,
                    stand_offset: 1
                }
            );
        }
        for clear_passable in [
            "minecraft:stone_button",
            "minecraft:lever",
            "minecraft:redstone_torch",
            "minecraft:piston_head",
        ] {
            assert_eq!(
                classify_block(clear_passable, &SKULL_BOX),
                BlockFlags {
                    passable: true,
                    obstructs: false,
                    stand_offset: 1
                }
            );
        }
    }

    #[test]
    fn dda_handles_horizontal_vertical_fence_headroom_signs_skulls_and_range() {
        let air = classify_block("minecraft:air", &[]);
        let stone = classify_block("minecraft:stone", &FULL_BOX);
        let fence = classify_block("minecraft:oak_fence", &FENCE_BOX);
        let sign = classify_block("minecraft:oak_sign", &[]);
        let skull = classify_block("minecraft:player_head", &SKULL_BOX);

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
                if pos == [0, 64, 10] {
                    stone
                } else {
                    air
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: true
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 65.5, 0.5], 0.0, 90.0, 57.0, |pos| {
                if pos[1] <= 60 {
                    stone
                } else {
                    air
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 60, 0],
                valid: true
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
                match pos {
                    [0, 64, 10] => fence,
                    [0, 65, 10] => stone,
                    _ => air,
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: true
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
                match pos {
                    [0, 64, 10] => fence,
                    [0, 66, 10] => stone,
                    _ => air,
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: false
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
                match pos {
                    [0, 64, 10] => fence,
                    [0, 67, 10] => stone,
                    _ => air,
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: false
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
                match pos {
                    [0, 64, 10] => stone,
                    [0, 65, 10] => sign,
                    _ => air,
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: true
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
                match pos {
                    [0, 64, 10] => stone,
                    [0, 65, 10] => skull,
                    _ => air,
                }
            }),
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: false
            })
        );

        assert_eq!(
            raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 5.0, |pos| {
                if pos == [0, 64, 10] {
                    stone
                } else {
                    air
                }
            }),
            None
        );
    }

    #[test]
    fn eye_height_visibility_and_pose_interpolation() {
        assert_eq!(resolve_eye_height(false, false), SNEAK_EYE_HEIGHT);
        assert_eq!(resolve_eye_height(false, true), SNEAK_EYE_HEIGHT);
        assert_eq!(resolve_eye_height(true, true), SNEAK_EYE_HEIGHT);
        assert_eq!(resolve_eye_height(true, false), STAND_EYE_HEIGHT);

        let cfg = EtherwarpConfig {
            enabled: true,
            only_sneaking: true,
            ..EtherwarpConfig::default()
        };
        assert!(!should_show_overlay(&cfg, false, false));
        assert!(should_show_overlay(&cfg, false, true));
        assert!(should_show_overlay(&cfg, true, false));

        let (pos, yaw, pitch) =
            interpolate_pose([0.0, 64.0, 0.0], [2.0, 66.0, 4.0], [350.0, -10.0], [10.0, 10.0], 0.5);
        assert_eq!(pos, [1.0, 65.0, 2.0]);
        assert!((yaw - 360.0).abs() < 1e-4 || yaw.abs() < 1e-4);
        assert!((pitch - 0.0).abs() < 1e-4);
    }

    #[test]
    fn colors_rainbow_and_sound_actions() {
        assert_eq!(resolve_valid_rgb(0, 0), 0x0055_FF55);
        assert_eq!(resolve_valid_rgb(1, 0), 0x0022_D3EE);
        assert_ne!(resolve_valid_rgb(6, 0), resolve_valid_rgb(6, 1500));
        assert_eq!(resolve_invalid_rgb(0), 0x00FF_5555);
        assert_eq!(resolve_invalid_rgb(4), 0x00FA_CC15);
        assert_eq!(pack_argb(0x0055_FF55, 0.5), 0x8055_FF55);

        assert!(is_etherwarp_sound("minecraft:entity.ender_dragon.hurt", 0.53968257));
        assert!(!is_etherwarp_sound("minecraft:entity.ender_dragon.hurt", 1.0));
        assert!(!is_etherwarp_sound("minecraft:entity.enderman.teleport", 0.53968257));

        let mut cfg = EtherwarpConfig {
            enabled: true,
            sound_mode: 0,
            sound_volume: 1.5,
            sound_pitch: 1.25,
            ..EtherwarpConfig::default()
        };
        assert_eq!(
            evaluate_etherwarp_sound(&cfg, "minecraft:entity.ender_dragon.hurt", 0.54),
            EtherwarpSoundAction::Keep
        );
        cfg.sound_mode = 1;
        assert_eq!(
            evaluate_etherwarp_sound(&cfg, "minecraft:entity.ender_dragon.hurt", 0.54),
            EtherwarpSoundAction::Mute
        );
        cfg.sound_mode = 2;
        assert_eq!(
            evaluate_etherwarp_sound(&cfg, "minecraft:entity.ender_dragon.hurt", 0.54),
            EtherwarpSoundAction::Replace {
                identifier: "minecraft:block.note_block.pling",
                volume: 1.5,
                pitch: 1.25
            }
        );
        cfg.sound_mode = 7;
        assert_eq!(
            evaluate_etherwarp_sound(&cfg, "minecraft:entity.ender_dragon.hurt", 0.54),
            EtherwarpSoundAction::Replace {
                identifier: "minecraft:block.amethyst_block.chime",
                volume: 1.5,
                pitch: 1.25
            }
        );
    }
}
