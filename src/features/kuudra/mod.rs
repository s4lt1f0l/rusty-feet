pub mod armor_stacks;
pub mod hit_indicator;
pub mod p5_timer;
pub mod reminders;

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

pub fn worn_armor_stacks(host: &dyn ClientHost) -> [Option<ItemStack>; 4] {
    [
        host.local_equipment(EquipmentSlot::Head),
        host.local_equipment(EquipmentSlot::Chest),
        host.local_equipment(EquipmentSlot::Legs),
        host.local_equipment(EquipmentSlot::Feet),
    ]
}

pub fn scan_kuudra_entities(
    host: &dyn ClientHost,
    player_pos: [f64; 3],
) -> (Option<KuudraEntityInfo>, Vec<ArrowEntityInfo>, Vec<String>) {
    let Some(level) = host.client_session().client_level() else {
        return (None, Vec::new(), Vec::new());
    };
    let [px, _, pz] = player_pos;
    let Some(entities) = level.entities_in(
        host,
        [px - 160.0, -64.0, pz - 160.0],
        [px + 160.0, 256.0, pz + 160.0],
    ) else {
        return (None, Vec::new(), Vec::new());
    };

    let mut kuudra = None;
    let mut arrows = Vec::new();
    let mut players = Vec::new();

    for entity in entities {
        let Some(kind) = entity.kind(host) else {
            continue;
        };
        let kind_id = kind.id(host);
        if kind_id == "minecraft:magma_cube" {
            if let Some(snap) = host.client_living_snapshot(entity)
                && snap.max_health.is_some_and(|m| m >= 99_999.0)
                && let (Some(pos), Some(bbox)) = (entity.position(host), entity.bounding_box(host))
            {
                kuudra = Some(KuudraEntityInfo {
                    id: entity.id(),
                    pos,
                    bbox,
                    health: snap.health.unwrap_or(0.0),
                });
            }
        } else if kind_id.contains("arrow") {
            if let Some(pos) = entity.position(host) {
                arrows.push(ArrowEntityInfo {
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
            players.push(name);
        }
    }

    (kuudra, arrows, players)
}
