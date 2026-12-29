#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HudHidersConfig {
    pub enabled: bool,
    pub hide_armor_bar: bool,
    pub hide_offhand_slot: bool,
    pub hide_food_bar: bool,
    pub hide_health_bar: bool,
    pub hide_air_bar: bool,
}

impl Default for HudHidersConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            hide_armor_bar: true,
            hide_offhand_slot: false,
            hide_food_bar: false,
            hide_health_bar: false,
            hide_air_bar: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusHeartKind {
    Normal,
    Poisoned,
    Withered,
    Frozen,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StatusRowSnapshot {
    pub health: f32,
    pub max_health: f32,
    pub absorption: f32,
    pub armor: i32,
    pub food: i32,
    pub kind: StatusHeartKind,
    pub hunger: bool,
    pub hardcore: bool,
    pub air: i32,
    pub max_air: i32,
    pub under_water: bool,
    pub vehicle_hearts: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatusSpriteDraw {
    pub sprite: &'static str,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotbarLayout {
    pub bar: StatusSpriteDraw,
    pub selection: StatusSpriteDraw,
    pub item_slots: [(i32, i32); 9],
}

fn heart_sprites(kind: StatusHeartKind, hardcore: bool) -> (&'static str, &'static str) {
    match (kind, hardcore) {
        (StatusHeartKind::Normal, false) => ("hud/heart/full", "hud/heart/half"),
        (StatusHeartKind::Normal, true) => ("hud/heart/hardcore_full", "hud/heart/hardcore_half"),
        (StatusHeartKind::Poisoned, false) => ("hud/heart/poisoned_full", "hud/heart/poisoned_half"),
        (StatusHeartKind::Poisoned, true) => (
            "hud/heart/poisoned_hardcore_full",
            "hud/heart/poisoned_hardcore_half",
        ),
        (StatusHeartKind::Withered, false) => ("hud/heart/withered_full", "hud/heart/withered_half"),
        (StatusHeartKind::Withered, true) => (
            "hud/heart/withered_hardcore_full",
            "hud/heart/withered_hardcore_half",
        ),
        (StatusHeartKind::Frozen, false) => ("hud/heart/frozen_full", "hud/heart/frozen_half"),
        (StatusHeartKind::Frozen, true) => (
            "hud/heart/frozen_hardcore_full",
            "hud/heart/frozen_hardcore_half",
        ),
    }
}

fn ceil_div(num: i32, den: i32) -> i32 {
    if num <= 0 || den <= 0 {
        0
    } else {
        (num + den - 1) / den
    }
}

pub fn build_status_sprites(
    cfg: &HudHidersConfig,
    inputs: &StatusRowSnapshot,
    wi: i32,
    hi: i32,
) -> Option<Vec<StatusSpriteDraw>> {
    if !cfg.enabled {
        return None;
    }
    let has_armor = inputs.armor > 0;
    let has_food = inputs.vehicle_hearts <= 0;
    let has_air = inputs.under_water || inputs.air < inputs.max_air;
    let hides_anything = cfg.hide_health_bar
        || (cfg.hide_armor_bar && has_armor)
        || (cfg.hide_food_bar && has_food)
        || (cfg.hide_air_bar && has_air);
    if !hides_anything {
        return None;
    }

    let left = wi / 2 - 91;
    let right = wi / 2 + 91;
    let top = hi - 39;
    let mut out = Vec::with_capacity(64);

    let armor_y = if !cfg.hide_health_bar {
        let health_val = if inputs.health.is_finite() {
            inputs.health.ceil().max(0.0) as i32
        } else {
            0
        };
        let max_h = if inputs.max_health.is_finite() {
            inputs.max_health.ceil().max(0.0) as i32
        } else {
            0
        };
        let absorb = if inputs.absorption.is_finite() {
            inputs.absorption.ceil().max(0.0) as i32
        } else {
            0
        };
        let base_hearts = ceil_div(max_h, 2);
        let absorb_hearts = ceil_div(absorb, 2);
        let total_hearts = (base_hearts + absorb_hearts).max(1);
        let rows = ceil_div(total_hearts, 10);
        let row_height = (10 - (rows - 2)).clamp(3, 10);
        let container = if inputs.hardcore {
            "hud/heart/container_hardcore"
        } else {
            "hud/heart/container"
        };
        let (full_sp, half_sp) = heart_sprites(inputs.kind, inputs.hardcore);
        let (abs_full, abs_half) = if inputs.hardcore {
            (
                "hud/heart/absorbing_hardcore_full",
                "hud/heart/absorbing_hardcore_half",
            )
        } else {
            ("hud/heart/absorbing_full", "hud/heart/absorbing_half")
        };

        for idx in (0..total_hearts).rev() {
            let row = idx / 10;
            let col = idx % 10;
            let x = left + col * 8;
            let y = top - row * row_height;
            out.push(StatusSpriteDraw {
                sprite: container,
                x,
                y,
                w: 9,
                h: 9,
            });
            if idx < base_hearts {
                let hp = idx * 2;
                if hp + 1 < health_val {
                    out.push(StatusSpriteDraw {
                        sprite: full_sp,
                        x,
                        y,
                        w: 9,
                        h: 9,
                    });
                } else if hp + 1 == health_val {
                    out.push(StatusSpriteDraw {
                        sprite: half_sp,
                        x,
                        y,
                        w: 9,
                        h: 9,
                    });
                }
            } else {
                let abs_hp = (idx - base_hearts) * 2;
                if abs_hp + 1 < absorb {
                    out.push(StatusSpriteDraw {
                        sprite: abs_full,
                        x,
                        y,
                        w: 9,
                        h: 9,
                    });
                } else if abs_hp + 1 == absorb {
                    out.push(StatusSpriteDraw {
                        sprite: abs_half,
                        x,
                        y,
                        w: 9,
                        h: 9,
                    });
                }
            }
        }
        top - (rows - 1) * row_height - 10
    } else {
        top
    };

    if !cfg.hide_armor_bar && has_armor {
        for i in 0..10_i32 {
            let sprite = if i * 2 + 1 < inputs.armor {
                "hud/armor_full"
            } else if i * 2 + 1 == inputs.armor {
                "hud/armor_half"
            } else {
                "hud/armor_empty"
            };
            out.push(StatusSpriteDraw {
                sprite,
                x: left + i * 8,
                y: armor_y,
                w: 9,
                h: 9,
            });
        }
    }

    if !cfg.hide_food_bar && has_food {
        let (empty_sp, half_sp, full_sp) = if inputs.hunger {
            (
                "hud/food_empty_hunger",
                "hud/food_half_hunger",
                "hud/food_full_hunger",
            )
        } else {
            ("hud/food_empty", "hud/food_half", "hud/food_full")
        };
        for i in 0..10_i32 {
            let x = right - i * 8 - 9;
            out.push(StatusSpriteDraw {
                sprite: empty_sp,
                x,
                y: top,
                w: 9,
                h: 9,
            });
            if i * 2 + 1 < inputs.food {
                out.push(StatusSpriteDraw {
                    sprite: full_sp,
                    x,
                    y: top,
                    w: 9,
                    h: 9,
                });
            } else if i * 2 + 1 == inputs.food {
                out.push(StatusSpriteDraw {
                    sprite: half_sp,
                    x,
                    y: top,
                    w: 9,
                    h: 9,
                });
            }
        }
    }

    if !cfg.hide_air_bar && has_air {
        let air_y = if inputs.vehicle_hearts > 0 {
            top - ceil_div(inputs.vehicle_hearts, 10) * 10
        } else if !cfg.hide_food_bar {
            top - 10
        } else {
            top
        };
        let m = inputs.max_air.max(1);
        let full = ceil_div((inputs.air - 2).max(0) * 10, m).clamp(0, 10);
        let total = ceil_div(inputs.air.max(0) * 10, m).clamp(0, 10);
        for i in 0..10_i32 {
            let sprite = if i < full {
                "hud/air"
            } else if i < total {
                "hud/air_bursting"
            } else {
                "hud/air_empty"
            };
            out.push(StatusSpriteDraw {
                sprite,
                x: right - i * 8 - 9,
                y: air_y,
                w: 9,
                h: 9,
            });
        }
    }

    Some(out)
}

pub fn build_hotbar_without_offhand(wi: i32, hi: i32, selected_slot: usize) -> HotbarLayout {
    let sel = selected_slot.min(8) as i32;
    let half = wi / 2;
    let mut item_slots = [(0, 0); 9];
    for (i, slot) in item_slots.iter_mut().enumerate() {
        *slot = (half - 88 + i as i32 * 20, hi - 19);
    }
    HotbarLayout {
        bar: StatusSpriteDraw {
            sprite: "hud/hotbar",
            x: half - 91,
            y: hi - 22,
            w: 182,
            h: 22,
        },
        selection: StatusSpriteDraw {
            sprite: "hud/hotbar_selection",
            x: half - 92 + sel * 20,
            y: hi - 23,
            w: 24,
            h: 23,
        },
        item_slots,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_inputs() -> StatusRowSnapshot {
        StatusRowSnapshot {
            health: 20.0,
            max_health: 20.0,
            absorption: 0.0,
            armor: 10,
            food: 20,
            kind: StatusHeartKind::Normal,
            hunger: false,
            hardcore: false,
            air: 300,
            max_air: 300,
            under_water: false,
            vehicle_hearts: 0,
        }
    }

    #[test]
    fn returns_none_when_disabled_or_no_visible_row_is_hidden() {
        let mut cfg = HudHidersConfig::default();
        let mut inp = sample_inputs();
        assert!(build_status_sprites(&cfg, &inp, 480, 270).is_none());

        cfg.enabled = true;
        inp.armor = 0;
        assert!(build_status_sprites(&cfg, &inp, 480, 270).is_none());
    }

    #[test]
    fn omits_armor_while_keeping_hearts_and_food() {
        let cfg = HudHidersConfig {
            enabled: true,
            hide_armor_bar: true,
            ..HudHidersConfig::default()
        };
        let sprites = build_status_sprites(&cfg, &sample_inputs(), 480, 270).unwrap();
        assert!(!sprites.iter().any(|s| s.sprite.starts_with("hud/armor")));
        assert!(sprites.iter().any(|s| s.sprite == "hud/heart/full"));
        assert!(sprites.iter().any(|s| s.sprite == "hud/food_full"));
    }

    #[test]
    fn selects_effect_and_hardcore_heart_variants() {
        let cfg = HudHidersConfig {
            enabled: true,
            hide_armor_bar: true,
            ..HudHidersConfig::default()
        };
        let mut inp = sample_inputs();
        inp.kind = StatusHeartKind::Poisoned;
        inp.hardcore = true;
        inp.hunger = true;
        let sprites = build_status_sprites(&cfg, &inp, 480, 270).unwrap();
        assert!(sprites
            .iter()
            .any(|s| s.sprite == "hud/heart/poisoned_hardcore_full"));
        assert!(sprites.iter().any(|s| s.sprite == "hud/food_full_hunger"));

        inp.kind = StatusHeartKind::Withered;
        inp.hardcore = false;
        let w = build_status_sprites(&cfg, &inp, 480, 270).unwrap();
        assert!(w.iter().any(|s| s.sprite == "hud/heart/withered_full"));
    }

    #[test]
    fn hotbar_geometry_matches_vanilla_without_offhand() {
        let h = build_hotbar_without_offhand(480, 270, 3);
        assert_eq!(h.bar.x, 149);
        assert_eq!(h.bar.y, 248);
        assert_eq!(h.selection.x, 208);
        assert_eq!(h.selection.y, 247);
        assert_eq!(h.item_slots[0], (152, 251));
        assert_eq!(h.item_slots[8], (312, 251));
    }
}
