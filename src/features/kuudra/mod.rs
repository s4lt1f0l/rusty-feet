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

use crate::features::kuudra::supplies::{GiantEntity, SupplyCrate};
use mod_api::{ClientHost, EquipmentSlot, ItemStack};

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

#[allow(dead_code)]
pub struct KuudraArmorStandInfo {
    pub id: u32,
    pub pos: [f64; 3],
    pub name: String,
}

#[derive(Default)]
pub struct KuudraWorldSnapshot {
    pub kuudra: Option<KuudraEntityInfo>,
    pub arrows: Vec<ArrowEntityInfo>,
    pub players: Vec<String>,
    pub player_positions: Vec<(u32, String, [f64; 3])>,
    pub giants: Vec<GiantEntity>,
    pub crates: Vec<SupplyCrate>,
    pub armor_stands: Vec<KuudraArmorStandInfo>,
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
            if let Some(ls) = host.client_living_snapshot(entity)
                && ls.max_health.is_some_and(|m| m >= 99_999.0)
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
                } else {
                    snap.tentacles.push(pos);
                }
            } else if let Some(pos) = entity.position(host)
                && let Some(ls) = host.client_living_snapshot(entity)
                && ls.max_health.is_some_and(|m| m >= 200.0)
            {
                snap.tentacles.push(pos);
            }
        } else if kind_id == "minecraft:giant" {
            if let (Some(pos), Some(bbox)) = (entity.position(host), entity.bounding_box(host)) {
                snap.giants.push(GiantEntity {
                    id: entity.id(),
                    pos,
                    bbox,
                });
                snap.crates.push(SupplyCrate {
                    id: entity.id(),
                    pos: [pos[0], pos[1] + 2.0, pos[2]],
                    carried: true,
                });
            }
        } else if kind_id == "minecraft:armor_stand" {
            if let Some(pos) = entity.position(host) {
                let name = entity
                    .custom_name(host)
                    .ok()
                    .flatten()
                    .and_then(|t| host.text_string(&t).ok())
                    .unwrap_or_default();
                let lower = name.to_ascii_lowercase();
                if lower.contains("elle") {
                    snap.elle_pos = Some(pos);
                } else if lower.contains("supply") && !lower.contains("recovered") {
                    snap.crates.push(SupplyCrate {
                        id: entity.id(),
                        pos,
                        carried: false,
                    });
                } else if lower.contains("cannon")
                    && let Some(bbox) = entity.bounding_box(host)
                {
                    snap.cannons.push(bbox);
                }
                if !name.is_empty() {
                    snap.armor_stands.push(KuudraArmorStandInfo {
                        id: entity.id(),
                        pos,
                        name,
                    });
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
