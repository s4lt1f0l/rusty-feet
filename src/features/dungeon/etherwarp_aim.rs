//! #13 Etherwarp Aim — visual-only Etherwarp raycast simulation (`EtherwarpSim.kt`).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Passable,
    ValidSolid,
    InvalidSolid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EtherwarpHit {
    pub pos: [i32; 3],
    pub valid: bool,
}

const PASSABLE_SUBSTRINGS: &[&str] = &[
    "carpet",
    "snow",
    "torch",
    "sign",
    "button",
    "lever",
    "vine",
    "flower",
    "sapling",
    "tall_grass",
    "short_grass",
    "fern",
    "rail",
    "pressure_plate",
    "redstone_wire",
    "tripwire",
    "sugar_cane",
    "cobweb",
    "fire",
    "water",
    "lava",
    "banner",
    "skull",
    "head",
    "ladder",
    "kelp",
    "seagrass",
    "dead_bush",
    "tulip",
    "dandelion",
    "poppy",
    "orchid",
    "allium",
    "bluet",
    "daisy",
    "cornflower",
    "lily_of_the_valley",
    "rose",
    "mushroom",
    "wheat",
    "carrots",
    "potatoes",
    "beetroots",
];

const INVALID_SOLID_SUBSTRINGS: &[&str] = &[
    "fence",
    "wall",
    "gate",
    "iron_bars",
    "glass_pane",
    "barrier",
];

/// Classify a Minecraft block ID for Etherwarp target / headroom simulation.
pub fn classify_block_id(id: &str, has_collision: bool) -> BlockKind {
    let path = id.strip_prefix("minecraft:").unwrap_or(id);
    if path == "air" || path == "cave_air" || path == "void_air" {
        return BlockKind::Passable;
    }
    if PASSABLE_SUBSTRINGS.iter().any(|s| path.contains(s)) {
        return BlockKind::Passable;
    }
    if !has_collision {
        return BlockKind::Passable;
    }
    if INVALID_SOLID_SUBSTRINGS.iter().any(|s| path.contains(s)) {
        return BlockKind::InvalidSolid;
    }
    BlockKind::ValidSolid
}

/// Minecraft look unit vector from yaw and pitch in degrees.
pub fn look_vector(yaw_deg: f32, pitch_deg: f32) -> [f64; 3] {
    let yaw = f64::from(yaw_deg).to_radians();
    let pitch = f64::from(pitch_deg).to_radians();
    let cp = pitch.cos();
    [-yaw.sin() * cp, -pitch.sin(), yaw.cos() * cp]
}

fn step_bound(coord: f64, dir: f64) -> f64 {
    if dir > 0.0 {
        let next = coord.floor() + 1.0;
        (next - coord) / dir
    } else if dir < 0.0 {
        let next = coord.floor();
        if (coord - next).abs() < 1e-12 {
            1.0 / -dir
        } else {
            (coord - next) / -dir
        }
    } else {
        f64::INFINITY
    }
}

/// Amanatides-Woo 3D DDA Etherwarp raycast up to `range` blocks.
pub fn raycast_etherwarp<F>(
    eye: [f64; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    range: f64,
    mut classify: F,
) -> Option<EtherwarpHit>
where
    F: FnMut([i32; 3]) -> BlockKind,
{
    if !range.is_finite() || range <= 0.0 {
        return None;
    }
    let dir = look_vector(yaw_deg, pitch_deg);
    let mut bx = eye[0].floor() as i32;
    let mut by = eye[1].floor() as i32;
    let mut bz = eye[2].floor() as i32;

    let step_x = if dir[0] > 0.0 { 1 } else if dir[0] < 0.0 { -1 } else { 0 };
    let step_y = if dir[1] > 0.0 { 1 } else if dir[1] < 0.0 { -1 } else { 0 };
    let step_z = if dir[2] > 0.0 { 1 } else if dir[2] < 0.0 { -1 } else { 0 };

    let t_delta_x = if dir[0] != 0.0 { (1.0 / dir[0]).abs() } else { f64::INFINITY };
    let t_delta_y = if dir[1] != 0.0 { (1.0 / dir[1]).abs() } else { f64::INFINITY };
    let t_delta_z = if dir[2] != 0.0 { (1.0 / dir[2]).abs() } else { f64::INFINITY };

    let mut t_max_x = step_bound(eye[0], dir[0]);
    let mut t_max_y = step_bound(eye[1], dir[1]);
    let mut t_max_z = step_bound(eye[2], dir[2]);

    let max_steps = (range * 3.5).ceil() as usize + 8;
    for _ in 0..max_steps {
        let kind = classify([bx, by, bz]);
        if kind != BlockKind::Passable {
            let above1 = classify([bx, by + 1, bz]);
            let above2 = classify([bx, by + 2, bz]);
            let valid = kind == BlockKind::ValidSolid
                && above1 == BlockKind::Passable
                && above2 == BlockKind::Passable;
            return Some(EtherwarpHit {
                pos: [bx, by, bz],
                valid,
            });
        }

        let next_t = t_max_x.min(t_max_y).min(t_max_z);
        if next_t > range {
            break;
        }
        if t_max_x <= t_max_y && t_max_x <= t_max_z {
            bx += step_x;
            t_max_x += t_delta_x;
        } else if t_max_y <= t_max_z {
            by += step_y;
            t_max_y += t_delta_y;
        } else {
            bz += step_z;
            t_max_z += t_delta_z;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dda_hits_horizontal_and_vertical_blocks_and_checks_headroom() {
        // Looking along +Z toward a stone block at (0, 64, 10) with air above.
        let hit = raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
            if pos == [0, 64, 10] {
                BlockKind::ValidSolid
            } else {
                BlockKind::Passable
            }
        });
        assert_eq!(
            hit,
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: true
            })
        );

        // Headroom blocked at (0, 66, 10) => invalid.
        let blocked = raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 57.0, |pos| {
            if pos == [0, 64, 10] || pos == [0, 66, 10] {
                BlockKind::ValidSolid
            } else {
                BlockKind::Passable
            }
        });
        assert_eq!(
            blocked,
            Some(EtherwarpHit {
                pos: [0, 64, 10],
                valid: false
            })
        );

        // Looking straight down hits floor at (0, 60, 0).
        let down = raycast_etherwarp([0.5, 65.5, 0.5], 0.0, 90.0, 57.0, |pos| {
            if pos[1] <= 60 {
                BlockKind::ValidSolid
            } else {
                BlockKind::Passable
            }
        });
        assert_eq!(
            down,
            Some(EtherwarpHit {
                pos: [0, 60, 0],
                valid: true
            })
        );

        // Out of range => None.
        let miss = raycast_etherwarp([0.5, 64.5, 0.5], 0.0, 0.0, 5.0, |pos| {
            if pos == [0, 64, 10] {
                BlockKind::ValidSolid
            } else {
                BlockKind::Passable
            }
        });
        assert_eq!(miss, None);
    }

    #[test]
    fn classifies_passable_invalid_and_solid_blocks() {
        assert_eq!(classify_block_id("minecraft:air", false), BlockKind::Passable);
        assert_eq!(classify_block_id("minecraft:red_carpet", true), BlockKind::Passable);
        assert_eq!(classify_block_id("minecraft:oak_fence", true), BlockKind::InvalidSolid);
        assert_eq!(classify_block_id("minecraft:stone", true), BlockKind::ValidSolid);
        assert_eq!(classify_block_id("minecraft:stone", false), BlockKind::Passable);
    }
}
