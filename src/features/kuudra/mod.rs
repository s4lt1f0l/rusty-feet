pub mod armor_stacks;
pub mod build;
pub mod hit_indicator;
pub mod p5_timer;
pub mod pearls;
pub mod qol;
pub mod reminders;
pub mod state;
pub mod supplies;
pub mod trackers;
pub mod waypoints_data;

use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::build::LiveBuildPile;
use crate::features::kuudra::supplies::{CrateZombie, GiantEntity, SupplyCrate};
use mod_api::{ClientHost, EquipmentSlot, ItemStack};

const SUPPLY_CRATE_OFFSET: f64 = 3.7;
const SUPPLY_ANGLE_OFFSET_DEG: f64 = 130.0;
const SUPPLY_CRATE_Y: f64 = 75.0;
const SUPPLY_GIANT_MAX_Y: f64 = 70.0;

pub fn supply_pos_from_giant(giant_x: f64, giant_z: f64, yaw_deg: f32) -> [f64; 3] {
    let angle = (f64::from(yaw_deg) + SUPPLY_ANGLE_OFFSET_DEG).to_radians();
    [
        giant_x + SUPPLY_CRATE_OFFSET * angle.cos(),
        SUPPLY_CRATE_Y,
        giant_z + SUPPLY_CRATE_OFFSET * angle.sin(),
    ]
}

pub struct KuudraEntityInfo {
    pub id: u32,
    pub pos: [f64; 3],
    pub bbox: [[f64; 3]; 2],
    pub health: f32,
}

pub struct ArrowEntityInfo {
    pub id: u32,
    pub pos: [f64; 3],
}

#[derive(Default)]
pub struct KuudraWorldSnapshot {
    pub kuudra: Option<KuudraEntityInfo>,
    pub arrows: Vec<ArrowEntityInfo>,
    pub players: Vec<String>,
    pub player_positions: Vec<(u32, String, [f64; 3])>,
    pub giants: Vec<GiantEntity>,
    pub crates: Vec<SupplyCrate>,
    pub crate_zombies: Vec<CrateZombie>,
    pub supply_stands: Vec<[f64; 3]>,
    pub completed_pile_stands: Vec<[f64; 3]>,
    pub hidden_supply_stand_ids: Vec<u32>,
    pub useless_stand_ids: Vec<u32>,
    pub build_piles: Vec<LiveBuildPile>,
    pub tentacles: Vec<[f64; 3]>,
    pub cannons: Vec<[[f64; 3]; 2]>,
    pub elle_pos: Option<[f64; 3]>,
}

pub fn worn_armor_stacks(host: &dyn ClientHost) -> [Option<ItemStack>; 4] {
    [
        host.local_equipment(EquipmentSlot::Head),
        host.local_equipment(EquipmentSlot::Chest),
        host.local_equipment(EquipmentSlot::Legs),
        host.local_equipment(EquipmentSlot::Feet),
    ]
}

pub fn scan_kuudra_world(host: &dyn ClientHost, player_pos: [f64; 3]) -> KuudraWorldSnapshot {
    let mut snap = KuudraWorldSnapshot::default();
    let Some(level) = host.client_session().client_level() else {
        return snap;
    };
    let [px, _, pz] = player_pos;
    let Some(entities) = level.entities_in(
        host,
        [px - 160.0, -64.0, pz - 160.0],
        [px + 160.0, 256.0, pz + 160.0],
    ) else {
        return snap;
    };

    for entity in entities {
        let Some(kind) = entity.kind(host) else {
            continue;
        };
        let kind_id = kind.id(host);
        if kind_id == "minecraft:magma_cube" {
            let max_health = host
                .client_living_snapshot(entity)
                .and_then(|ls| ls.max_health);
            let is_kuudra = max_health.is_some_and(|m| m >= 99_999.0);
            if is_kuudra
                && let Some(ls) = host.client_living_snapshot(entity)
                && let (Some(pos), Some(bbox)) = (entity.position(host), entity.bounding_box(host))
            {
                let h = ls.health.unwrap_or(0.0);
                if snap.kuudra.is_none() {
                    snap.kuudra = Some(KuudraEntityInfo {
                        id: entity.id(),
                        pos,
                        bbox,
                        health: h,
                    });
                }
            } else if !is_kuudra
                && host
                    .client_entity_flags(entity)
                    .is_some_and(|f| f.invisible)
                && entity
                    .custom_name(host)
                    .ok()
                    .flatten()
                    .and_then(|t| host.text_string(&t).ok())
                    .is_none_or(|s| s.trim().is_empty())
                && let Some(pos) = entity.position(host)
            {
                snap.tentacles.push(pos);
            }
        } else if kind_id == "minecraft:giant" {
            if let (Some(pos), Some(bbox)) = (entity.position(host), entity.bounding_box(host))
                && pos[1] < SUPPLY_GIANT_MAX_Y
            {
                let yaw = entity.rotation(host).map(|r| r[0]).unwrap_or(0.0);
                let crate_pos = supply_pos_from_giant(pos[0], pos[2], yaw);
                snap.giants.push(GiantEntity {
                    id: entity.id(),
                    pos,
                    bbox,
                });
                snap.crates.push(SupplyCrate {
                    id: entity.id(),
                    pos: crate_pos,
                    carried: false,
                });
            }
        } else if kind_id == "minecraft:zombie" {
            if let (Some(pos), Some(bbox)) = (entity.position(host), entity.bounding_box(host)) {
                snap.crate_zombies.push(CrateZombie {
                    id: entity.id(),
                    pos,
                    bbox,
                });
            }
        } else if kind_id == "minecraft:armor_stand" {
            if let Some(pos) = entity.position(host) {
                let raw_name = entity
                    .custom_name(host)
                    .ok()
                    .flatten()
                    .and_then(|t| host.text_string(&t).ok())
                    .unwrap_or_default();
                if qol::should_hide_armor_stand(true, (!raw_name.is_empty()).then_some(raw_name.as_str())) {
                    snap.useless_stand_ids.push(entity.id());
                }
                if raw_name.is_empty() {
                    continue;
                }
                if supplies::is_default_kuudra_supply_stand_text(&raw_name) {
                    snap.hidden_supply_stand_ids.push(entity.id());
                }
                let clean = clean_hypixel_text(&raw_name);
                let upper = clean.to_ascii_uppercase();
                if upper == "ELLE" || upper == "[NPC] ELLE" {
                    snap.elle_pos = Some(pos);
                } else if upper == "SUPPLIES"
                    || upper.contains("CLICK TO PICK UP")
                    || upper.contains("HOOK CLOSER")
                {
                    snap.supply_stands.push(pos);
                } else if upper.contains("SUPPLIES RECEIVED") {
                    snap.completed_pile_stands.push(pos);
                } else if upper.contains("PROGRESS:")
                    && upper.contains('%')
                    && let Some(pct) = build::parse_build_pct(&clean)
                {
                    snap.build_piles.push(LiveBuildPile {
                        pos,
                        label: clean,
                        pct,
                    });
                } else if upper.contains("CANNON")
                    && let Some(bbox) = entity.bounding_box(host)
                {
                    snap.cannons.push(bbox);
                }
            }
        } else if kind_id.contains("arrow") {
            if let Some(pos) = entity.position(host) {
                snap.arrows.push(ArrowEntityInfo {
                    id: entity.id(),
                    pos,
                });
            }
        } else if kind_id == "minecraft:player"
            && !host
                .client_entity_flags(entity)
                .is_some_and(|f| f.invisible)
            && let Some(name) = entity.name(host)
        {
            snap.players.push(name.clone());
            if let Some(pos) = entity.position(host) {
                snap.player_positions.push((entity.id(), name, pos));
            }
        }
    }

    snap
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supply_pos_offsets_by_giant_yaw_and_matches_skull_items() {
        let p0 = supply_pos_from_giant(-100.0, -100.0, -130.0);
        assert!((p0[0] - (-96.3)).abs() < 1e-6);
        assert!((p0[1] - 75.0).abs() < 1e-6);
        assert!((p0[2] - (-100.0)).abs() < 1e-6);

        let p90 = supply_pos_from_giant(-100.0, -100.0, -40.0);
        assert!((p90[0] - (-100.0)).abs() < 1e-6);
        assert!((p90[2] - (-96.3)).abs() < 1e-6);
    }
}
