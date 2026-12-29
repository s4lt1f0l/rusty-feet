use crate::core::config::{FeetConfig, HudPosition, MOD_VERSION};
use mod_api::DrawContext;

const LINE_HEIGHT: f32 = 9.0;
const LINE_GAP: f32 = 1.0;
const MIN_HUD_SCALE: f32 = 0.5;
const MAX_HUD_SCALE: f32 = 3.0;
const SCROLL_SCALE_STEP: f32 = 0.1;
const KEY_SCALE_STEP: f32 = 0.1;
const DRAG_SCALE_STEP: f32 = 0.05;
const SCALE_HANDLE_SIZE: f32 = 7.0;
const SCALE_BADGE_MS: u64 = 900;
const NUDGE_STEP: f32 = 5.0;

pub struct HudSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub default_pos: HudPosition,
    pub preview_text: &'static str,
}

pub const CPS_HUD: HudSpec = HudSpec {
    id: "cps_counter",
    title: "CPS Counter",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.06,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "CPS: 12 | 8\nMax: 15 | 11\nAvg: 10.4 | 6.2",
};

pub const RAGNAROCK_HUD: HudSpec = HudSpec {
    id: "ragnarock_alert",
    title: "Ragnarock Alerts",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.22,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Casted Rag\n+915 Strength",
};

pub const ULTRA_RARE_HUD: HudSpec = HudSpec {
    id: "ultra_rare_alert",
    title: "Ultra Rare Alert",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.12,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "ULTRA-RARE BOOK!\nSmite VII",
};

pub const CORPSE_PROFIT_HUD: HudSpec = HudSpec {
    id: "corpse_profit",
    title: "Corpse Profit",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.35,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Corpse Profit (Session)\nCorpses: 4 (2L 1T 1U)\nNet: +9.3M (2.3M/corpse)",
};

pub const ARMOR_STACKS_HUD: HudSpec = HudSpec {
    id: "armor_stacks",
    title: "Armor Stacks",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.72,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "10⁑",
};

pub const P5_COUNTDOWN_HUD: HudSpec = HudSpec {
    id: "p5_countdown",
    title: "P5 Countdown",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.38,
        scale: 1.8,
        enabled: true,
    },
    preview_text: "P5 in 2.45s",
};

pub const P5_DANGER_HUD: HudSpec = HudSpec {
    id: "p5_danger",
    title: "P5 Danger",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.46,
        scale: 1.2,
        enabled: true,
    },
    preview_text: "DANGER 1.2s",
};

pub const SOLO_DPS_HUD: HudSpec = HudSpec {
    id: "solo_dps",
    title: "Solo DPS",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.55,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Solo DPS Player 13.42M/s",
};

pub const KUUDRA_REMINDER_HUD: HudSpec = HudSpec {
    id: "kuudra_alerts",
    title: "Kuudra Reminder Alerts",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.22,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "SWAP TO HOLLOW!",
};

pub const EATEN_TIMER_HUD: HudSpec = HudSpec {
    id: "eaten_timer",
    title: "Eaten Timer",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.62,
        scale: 1.4,
        enabled: true,
    },
    preview_text: "Eaten In ✈ 9",
};

pub const STOMACH_HP_HUD: HudSpec = HudSpec {
    id: "stomach_hp",
    title: "Stomach Kuudra HP",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.54,
        scale: 1.2,
        enabled: true,
    },
    preview_text: "❤ 75,000 (75.0%)",
};

pub const KUUDRA_HITS_HUD: HudSpec = HudSpec {
    id: "kuudra_hits",
    title: "Kuudra Hits",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.65,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Freeze 3.2s\nTwilight 14.1s",
};

pub const ARROW_POISONS_HUD: HudSpec = HudSpec {
    id: "arrow_poisons",
    title: "Arrow Poisons",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.75,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "▶ Twilight 32\nToxic 64",
};

pub const KUUDRA_HIT_ALERT_HUD: HudSpec = HudSpec {
    id: "kuudra_hit_alerts",
    title: "Kuudra Hit Alerts",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.28,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "FROZEN!\nIce Spray · 5s",
};

pub const KUUDRA_SUPPLY_PROGRESS_HUD: HudSpec = HudSpec {
    id: "kuudra_supply_progress",
    title: "Kuudra Supply Progress",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.26,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Supplies: 3/6\nAvg Pickup: 11.4s\n  Player 10.2s",
};

pub const KUUDRA_CRATE_PRIORITY_HUD: HudSpec = HudSpec {
    id: "kuudra_crate_priority",
    title: "Kuudra Crate Priority",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.36,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Next Crate: #1 (14m)\n#2 (28m)",
};

pub const KUUDRA_PICKUP_BAR_HUD: HudSpec = HudSpec {
    id: "kuudra_pickup_bar",
    title: "Kuudra Pickup Bar",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.58,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Pickup [██████░░░░] 60%",
};

pub const KUUDRA_SUPPLY_ALERT_HUD: HudSpec = HudSpec {
    id: "kuudra_supply_alerts",
    title: "Kuudra Supply Alerts",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.18,
        scale: 1.2,
        enabled: true,
    },
    preview_text: "ALREADY PICKING!\nSwitch to another supply",
};

pub const KUUDRA_PEARL_HUD: HudSpec = HudSpec {
    id: "kuudra_pearl_hud",
    title: "Kuudra Pearl Timer",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.32,
        scale: 1.2,
        enabled: true,
    },
    preview_text: "Pearl: THROW NOW (2.0t / 0.10s)",
};

pub const KUUDRA_BUILD_HUD: HudSpec = HudSpec {
    id: "kuudra_build_hud",
    title: "Kuudra Build Progress",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.44,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Build: 64% | Fresh: 2\nETA: 9.0s",
};

pub const KUUDRA_FRESH_HUD: HudSpec = HudSpec {
    id: "kuudra_fresh_hud",
    title: "Kuudra Fresh Countdown",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.42,
        scale: 1.3,
        enabled: true,
    },
    preview_text: "FRESH 6.4s",
};

pub const KUUDRA_HP_HUD: HudSpec = HudSpec {
    id: "kuudra_hp_hud",
    title: "Kuudra HP",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.06,
        scale: 1.1,
        enabled: true,
    },
    preview_text: "Kuudra: 75.0% (38m)",
};

pub const KUUDRA_DIRECTION_HUD: HudSpec = HudSpec {
    id: "kuudra_direction_hud",
    title: "Kuudra Direction",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.12,
        scale: 1.5,
        enabled: true,
    },
    preview_text: "FRONT",
};

pub const KUUDRA_BACKBONE_HUD: HudSpec = HudSpec {
    id: "kuudra_backbone_hud",
    title: "Kuudra Backbone",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.84,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Backbone [█████░░░░░] 50%",
};

pub const KUUDRA_FIRE_VEIL_HUD: HudSpec = HudSpec {
    id: "kuudra_fire_veil_hud",
    title: "Fire Veil Timer",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.66,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Fire Veil: 3.4s",
};

pub const KUUDRA_MOUNT_HUD: HudSpec = HudSpec {
    id: "kuudra_mount_hud",
    title: "Kuudra Mount Timer",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.69,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Mount: 4.1s",
};

pub const KUUDRA_MANA_DRAIN_HUD: HudSpec = HudSpec {
    id: "kuudra_mana_drain_hud",
    title: "Mana Drain Stacks",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.89,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Mana Drain: 3 stacks",
};

pub const KUUDRA_SPLITS_HUD: HudSpec = HudSpec {
    id: "kuudra_splits_hud",
    title: "Kuudra Splits",
    default_pos: HudPosition {
        rx: 0.86,
        ry: 0.25,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "T5 · 1:25\nSup: 20.0s\nBld: 20.0s",
};

pub const KUUDRA_PROFIT_HUD: HudSpec = HudSpec {
    id: "kuudra_profit_hud",
    title: "Kuudra Profit Tracker",
    default_pos: HudPosition {
        rx: 0.86,
        ry: 0.45,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Profit: 24.5M (3 runs)\nRate: 49.0M/hr",
};

pub const KUUDRA_CHEST_COUNTER_HUD: HudSpec = HudSpec {
    id: "kuudra_chest_counter_hud",
    title: "Kuudra Chest Counter",
    default_pos: HudPosition {
        rx: 0.86,
        ry: 0.56,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Chests: 12/60",
};

pub const KUUDRA_NOTIF_HUD: HudSpec = HudSpec {
    id: "kuudra_notif_hud",
    title: "Kuudra Phase Notifications",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.16,
        scale: 1.2,
        enabled: true,
    },
    preview_text: "Ballista ready — STUN!",
};

pub const NAV_HUD: HudSpec = HudSpec {
    id: "navigation",
    title: "Navigation",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.14,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Navigating to Auction House [24.5m] (61.2%)",
};

pub const CORPSE_PATH_HUD: HudSpec = HudSpec {
    id: "corpse_path",
    title: "Corpse Path",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.44,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Corpses left: 3 | Next: 18.2m",
};

pub const CRUX_HUD: HudSpec = HudSpec {
    id: "crux_talisman",
    title: "Crux Talisman",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.18,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Crux Talisman Progress: 62.5%\n  1 Shy: 88/100 kills\n  2 Shadow: MAXED",
};

pub const DANCE_ROOM_HUD: HudSpec = HudSpec {
    id: "dance_room",
    title: "Dance Room",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.28,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Now: Move 0:950\nNext: Sneak\nLater: Stand",
};

pub const VAMPIRE_ALERT_HUD: HudSpec = HudSpec {
    id: "vampire_alert",
    title: "Vampire Slayer Alerts",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.22,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "STEAK!\nBloodfiend",
};

pub const ARMOR_HUD: HudSpec = HudSpec {
    id: "armor_hud",
    title: "Armor HUD",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.82,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Helmet 100%\nChestplate 98%\nLeggings 95%\nBoots 92%",
};

pub const CROESUS_LIST_HUD: HudSpec = HudSpec {
    id: "croesus_list",
    title: "Croesus Profit List",
    default_pos: HudPosition {
        rx: 0.72,
        ry: 0.25,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Chest Profit · M7\n★ Bedrock +32.5M\n  Obsidian +1.2M",
};

pub const CROESUS_ALERT_HUD: HudSpec = HudSpec {
    id: "croesus_alert",
    title: "Big Profit Alert",
    default_pos: HudPosition {
        rx: 0.5,
        ry: 0.16,
        scale: 1.2,
        enabled: true,
    },
    preview_text: "NECRON'S HANDLE +32.5M!\nM7 · Bedrock Chest",
};

pub const SACK_VALUE_HUD: HudSpec = HudSpec {
    id: "sack_value",
    title: "Sack Value",
    default_pos: HudPosition {
        rx: 0.72,
        ry: 0.25,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Sack Value · Mining Sack\nTotal: 1.24M (instant sell)",
};

pub const TIMECHARM_HUD: HudSpec = HudSpec {
    id: "timecharm_guide",
    title: "Timecharm Guide",
    default_pos: HudPosition {
        rx: 0.008,
        ry: 0.26,
        scale: 1.0,
        enabled: true,
    },
    preview_text: "Timecharms 0/8\nSupreme Timecharm\nKill Deadgehogs for 24 Spines",
};

pub const ALL_HUDS: &[HudSpec] = &[
    CPS_HUD,
    RAGNAROCK_HUD,
    ULTRA_RARE_HUD,
    CORPSE_PROFIT_HUD,
    ARMOR_STACKS_HUD,
    P5_COUNTDOWN_HUD,
    P5_DANGER_HUD,
    SOLO_DPS_HUD,
    KUUDRA_REMINDER_HUD,
    EATEN_TIMER_HUD,
    STOMACH_HP_HUD,
    KUUDRA_HITS_HUD,
    ARROW_POISONS_HUD,
    KUUDRA_HIT_ALERT_HUD,
    KUUDRA_SUPPLY_PROGRESS_HUD,
    KUUDRA_CRATE_PRIORITY_HUD,
    KUUDRA_PICKUP_BAR_HUD,
    KUUDRA_SUPPLY_ALERT_HUD,
    KUUDRA_PEARL_HUD,
    KUUDRA_BUILD_HUD,
    KUUDRA_FRESH_HUD,
    KUUDRA_HP_HUD,
    KUUDRA_DIRECTION_HUD,
    KUUDRA_BACKBONE_HUD,
    KUUDRA_FIRE_VEIL_HUD,
    KUUDRA_MOUNT_HUD,
    KUUDRA_MANA_DRAIN_HUD,
    KUUDRA_SPLITS_HUD,
    KUUDRA_PROFIT_HUD,
    KUUDRA_CHEST_COUNTER_HUD,
    KUUDRA_NOTIF_HUD,
    NAV_HUD,
    CORPSE_PATH_HUD,
    CRUX_HUD,
    DANCE_ROOM_HUD,
    VAMPIRE_ALERT_HUD,
    ARMOR_HUD,
    CROESUS_LIST_HUD,
    CROESUS_ALERT_HUD,
    SACK_VALUE_HUD,
    TIMECHARM_HUD,
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragState {
    pub hud_id: &'static str,
    pub offset: [f32; 2],
    pub box_size: [f32; 2],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ResizeState {
    pub hud_id: &'static str,
    pub anchor: [f32; 2],
    pub base_size: [f32; 2],
    pub grab_offset: [f32; 2],
}

#[derive(Debug, Default)]
pub struct HudEditorState {
    pub dragging: Option<DragState>,
    pub resizing: Option<ResizeState>,
    pub selected: Option<&'static str>,
    pub scale_badge_until_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorAction {
    None,
    DirtyConfig,
    OpenClickGui,
}

pub fn hud_rect(pos: &HudPosition, screen: [f32; 2], base_size: [f32; 2]) -> [f32; 4] {
    let clamped = pos.clamped();
    let w = (base_size[0].max(1.0) * clamped.scale).min(screen[0].max(1.0));
    let h = (base_size[1].max(1.0) * clamped.scale).min(screen[1].max(1.0));
    let max_x = (screen[0] - w).max(0.0);
    let max_y = (screen[1] - h).max(0.0);
    [clamped.rx * max_x, clamped.ry * max_y, w, h]
}

pub fn drag_to_proportional(
    mouse: [f32; 2],
    offset: [f32; 2],
    screen: [f32; 2],
    box_size: [f32; 2],
) -> (f32, f32) {
    let max_x = (screen[0] - box_size[0]).max(0.0);
    let max_y = (screen[1] - box_size[1]).max(0.0);
    let rx = if max_x > 0.0 {
        ((mouse[0] - offset[0]) / max_x).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let ry = if max_y > 0.0 {
        ((mouse[1] - offset[1]) / max_y).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (rx, ry)
}

pub fn point_in_rect(point: [f32; 2], rect: [f32; 4]) -> bool {
    point[0] >= rect[0]
        && point[0] <= rect[0] + rect[2]
        && point[1] >= rect[1]
        && point[1] <= rect[1] + rect[3]
}

pub fn hit_test_hud<'a>(mouse: [f32; 2], items: &[(&'a str, [f32; 4])]) -> Option<&'a str> {
    items
        .iter()
        .rev()
        .find(|(_, rect)| point_in_rect(mouse, *rect))
        .map(|(id, _)| *id)
}

pub fn back_button_rect(screen: [f32; 2]) -> [f32; 4] {
    let w = 110.0_f32.min((screen[0] - 20.0).max(60.0));
    let h = 22.0;
    [(screen[0] - w) * 0.5, (screen[1] - 34.0).max(32.0), w, h]
}

const BANNER_PAD_X: f32 = 4.0;
const BANNER_PAD_Y: f32 = 3.0;

fn global_hud_scale(cfg: &FeetConfig) -> f32 {
    cfg.setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0) as f32
}

pub fn scale_handle_rect(rect: [f32; 4]) -> [f32; 4] {
    [
        rect[0] + rect[2] - 4.0,
        rect[1] + rect[3] - 4.0,
        SCALE_HANDLE_SIZE,
        SCALE_HANDLE_SIZE,
    ]
}

fn quantize_scale(scale: f32, step: f32) -> f32 {
    if !scale.is_finite() {
        return 1.0;
    }
    ((scale / step).round() * step).clamp(MIN_HUD_SCALE, MAX_HUD_SCALE)
}

fn apply_hud_scale(
    cfg: &mut FeetConfig,
    spec: &HudSpec,
    screen: [f32; 2],
    base_size: [f32; 2],
    new_scale: f32,
    keep_top_left: Option<[f32; 2]>,
) -> bool {
    let mut pos = cfg.hud_pos(spec.id, spec.default_pos);
    let clamped = new_scale.clamp(MIN_HUD_SCALE, MAX_HUD_SCALE);
    let changed = (pos.scale - clamped).abs() > 1e-4;
    pos.scale = clamped;
    if let Some([ax, ay]) = keep_top_left {
        let eff_scale = (clamped * global_hud_scale(cfg)).clamp(MIN_HUD_SCALE, MAX_HUD_SCALE);
        let scaled_w = (base_size[0].max(1.0) * eff_scale).min(screen[0].max(1.0));
        let scaled_h = (base_size[1].max(1.0) * eff_scale).min(screen[1].max(1.0));
        let (rx, ry) = drag_to_proportional([ax, ay], [0.0, 0.0], screen, [scaled_w, scaled_h]);
        pos.rx = rx;
        pos.ry = ry;
    }
    cfg.set_hud_pos(spec.id, pos);
    changed
}

fn lines_base_size(max_text_width: f32, line_count: usize) -> [f32; 2] {
    let count = line_count.max(1) as f32;
    let h = count * LINE_HEIGHT + (count - 1.0) * LINE_GAP + BANNER_PAD_Y * 2.0;
    [max_text_width + BANNER_PAD_X * 2.0, h]
}

pub fn max_preview_width(draw: &dyn DrawContext, text: &str) -> f32 {
    text.lines()
        .map(|line| draw.text_width(line))
        .fold(0.0_f32, f32::max)
}

pub fn hud_box_on_screen(
    spec: &HudSpec,
    cfg: &FeetConfig,
    screen: [f32; 2],
    text_width: f32,
) -> (HudPosition, [f32; 4], f32) {
    let stored = cfg.hud_pos(spec.id, spec.default_pos);
    let scale = (stored.scale * global_hud_scale(cfg)).clamp(0.5, 3.0);
    let effective = HudPosition { scale, ..stored };
    let line_count = spec.preview_text.lines().count().max(1);
    let base = lines_base_size(text_width, line_count);
    let rect = hud_rect(&effective, screen, base);
    (stored, rect, scale)
}

pub fn render_lines_hud(
    draw: &mut dyn DrawContext,
    spec: &HudSpec,
    cfg: &FeetConfig,
    lines: &[String],
    bg_color: Option<u32>,
    text_color: u32,
) {
    if lines.is_empty() {
        return;
    }
    let screen = draw.size();
    let max_w = lines
        .iter()
        .map(|line| draw.text_width(line))
        .fold(0.0_f32, f32::max);
    let stored = cfg.hud_pos(spec.id, spec.default_pos);
    let scale = (stored.scale * global_hud_scale(cfg)).clamp(0.5, 3.0);
    let base = lines_base_size(max_w, lines.len());
    let rect = hud_rect(&HudPosition { scale, ..stored }, screen, base);
    if let Some(bg) = bg_color {
        draw.fill(rect, bg);
    }
    let step = (LINE_HEIGHT + LINE_GAP) * scale;
    for (i, line) in lines.iter().enumerate() {
        draw.text_scaled(
            line,
            [
                rect[0] + BANNER_PAD_X * scale,
                rect[1] + BANNER_PAD_Y * scale + i as f32 * step,
            ],
            text_color,
            true,
            scale,
        );
    }
}

pub fn render_callout_hud(
    draw: &mut dyn DrawContext,
    spec: &HudSpec,
    cfg: &FeetConfig,
    title: &str,
    subtitle: &str,
    accent_rgb: u32,
) {
    let screen = draw.size();
    let title_w = draw.text_width(title);
    let sub_w = if subtitle.is_empty() {
        0.0
    } else {
        draw.text_width(subtitle)
    };
    let line_count = if subtitle.is_empty() { 1 } else { 2 };
    let pad_x = 10.0;
    let pad_y = 6.0;
    let base_w = title_w.max(sub_w) + pad_x * 2.0;
    let base_h = line_count as f32 * LINE_HEIGHT + (line_count - 1) as f32 * 2.0 + pad_y * 2.0;

    let stored = cfg.hud_pos(spec.id, spec.default_pos);
    let scale = (stored.scale * global_hud_scale(cfg)).clamp(0.5, 3.0);
    let rect = hud_rect(&HudPosition { scale, ..stored }, screen, [base_w, base_h]);
    let accent = 0xFF00_0000 | (accent_rgb & 0x00FF_FFFF);

    draw.fill(rect, 0xCC11_131D);
    draw_border(draw, rect, accent);
    draw.fill([rect[0], rect[1], 3.0 * scale.min(1.5), rect[3]], accent);

    let title_x = rect[0] + (rect[2] - title_w * scale) * 0.5;
    let title_y = rect[1] + pad_y * scale;
    draw.text_scaled(title, [title_x, title_y], accent, true, scale);

    if !subtitle.is_empty() {
        let sub_x = rect[0] + (rect[2] - sub_w * scale) * 0.5;
        let sub_y = title_y + (LINE_HEIGHT + 2.0) * scale;
        draw.text_scaled(subtitle, [sub_x, sub_y], 0xFFFF_FFFF, true, scale);
    }
}

pub fn render_hud_editor(
    draw: &mut dyn DrawContext,
    cfg: &FeetConfig,
    editor: &HudEditorState,
    mouse: [f32; 2],
    now_ms: u64,
) {
    let screen = draw.size();
    draw.fill([0.0, 0.0, screen[0], screen[1]], 0x6600_0000);

    let hint = "Feet HUD Editor — Drag to move • Scroll / corner handle / +/- to resize • Esc to save";
    let hint_w = draw.text_width(hint) + 16.0;
    let hint_x = (screen[0] - hint_w) * 0.5;
    draw.fill([hint_x, 8.0, hint_w, 18.0], 0xCC16_1822);
    draw.text(hint, [hint_x + 8.0, 13.0], 0xFFE6_E9F2, true);

    for spec in ALL_HUDS {
        let tw = max_preview_width(draw, spec.preview_text);
        let (stored, rect, scale) = hud_box_on_screen(spec, cfg, screen, tw);
        let is_drag = editor.dragging.is_some_and(|d| d.hud_id == spec.id);
        let is_resize = editor.resizing.is_some_and(|r| r.hud_id == spec.id);
        let is_selected = editor.selected == Some(spec.id);
        let is_hover = point_in_rect(mouse, rect);
        let bg = if is_drag || is_resize {
            0xAA2E_204A
        } else if is_selected || is_hover {
            0x9924_283B
        } else {
            0x7716_1822
        };
        let border = if is_selected {
            0xFFC4_B5FD
        } else if is_drag || is_resize || is_hover {
            0xFFA7_8BFA
        } else {
            0xFF6B_7280
        };
        draw.fill(rect, bg);
        draw_border(draw, rect, border);
        if is_selected || is_drag || is_resize || is_hover {
            draw.text(spec.title, [rect[0], (rect[1] - 10.0).max(0.0)], border, true);
        }
        let step = (LINE_HEIGHT + LINE_GAP) * scale;
        for (i, line) in spec.preview_text.lines().enumerate() {
            draw.text_scaled(
                line,
                [
                    rect[0] + BANNER_PAD_X * scale,
                    rect[1] + BANNER_PAD_Y * scale + i as f32 * step,
                ],
                0xFFFF_FFFF,
                true,
                scale,
            );
        }
        if is_selected {
            let handle = scale_handle_rect(rect);
            let h_hover = point_in_rect(mouse, handle);
            let h_fill = if is_resize || h_hover {
                0xFFC4_B5FD
            } else {
                0xFFA7_8BFA
            };
            draw.fill(handle, h_fill);
            draw_border(draw, handle, 0xFF11_131D);
            if is_resize || now_ms < editor.scale_badge_until_ms {
                let badge = format!("{:.0}%", (stored.scale * 100.0).round());
                let bw = draw.text_width(&badge) + 8.0;
                let bh = LINE_HEIGHT + 4.0;
                let mut bx = rect[0] + rect[2] + 4.0;
                let mut by = rect[1] + rect[3] + 4.0;
                if bx + bw > screen[0] {
                    bx = (rect[0] + rect[2] - bw).max(0.0);
                }
                if by + bh > screen[1] {
                    by = (rect[1] + rect[3] - bh - 4.0).max(0.0);
                }
                draw.fill([bx, by, bw, bh], 0xDD11_131D);
                draw_border(draw, [bx, by, bw, bh], 0xFFA7_8BFA);
                draw.text(&badge, [bx + 4.0, by + 2.0], 0xFFFF_FFFF, true);
            }
        }
    }

    let back = back_button_rect(screen);
    let back_hover = point_in_rect(mouse, back);
    draw.fill(back, if back_hover { 0xEE7C_3AED } else { 0xDD1F_2333 });
    draw_border(
        draw,
        back,
        if back_hover { 0xFFC4_B5FD } else { 0xFF4B_5563 },
    );
    let label = format!("Back to Feet {MOD_VERSION}");
    let lw = draw.text_width(&label);
    draw.text(
        &label,
        [
            back[0] + (back[2] - lw) * 0.5,
            back[1] + (back[3] - LINE_HEIGHT) * 0.5,
        ],
        0xFFFF_FFFF,
        true,
    );
}

fn draw_border(draw: &mut dyn DrawContext, rect: [f32; 4], color: u32) {
    let [x, y, w, h] = rect;
    draw.fill([x, y, w, 1.0], color);
    draw.fill([x, y + h - 1.0, w, 1.0], color);
    draw.fill([x, y, 1.0, h], color);
    draw.fill([x + w - 1.0, y, 1.0, h], color);
}

pub fn editor_mouse_down(
    screen: [f32; 2],
    mouse: [f32; 2],
    button: i32,
    cfg: &FeetConfig,
    editor: &mut HudEditorState,
    text_widths: &[f32],
    now_ms: u64,
) -> EditorAction {
    if button != 0 {
        return EditorAction::None;
    }
    if point_in_rect(mouse, back_button_rect(screen)) {
        editor.dragging = None;
        editor.resizing = None;
        editor.selected = None;
        return EditorAction::OpenClickGui;
    }

    let mut boxes: Vec<(&'static str, [f32; 4], [f32; 2])> = Vec::with_capacity(ALL_HUDS.len());
    for (idx, spec) in ALL_HUDS.iter().enumerate() {
        let tw = text_widths.get(idx).copied().unwrap_or(60.0);
        let (_, rect, _) = hud_box_on_screen(spec, cfg, screen, tw);
        let base = lines_base_size(tw, spec.preview_text.lines().count().max(1));
        boxes.push((spec.id, rect, base));
    }

    if let Some(sel_id) = editor.selected
        && let Some(&(_, rect, base_size)) = boxes.iter().find(|(k, _, _)| *k == sel_id)
        && point_in_rect(mouse, scale_handle_rect(rect))
    {
        editor.dragging = None;
        editor.resizing = Some(ResizeState {
            hud_id: sel_id,
            anchor: [rect[0], rect[1]],
            base_size,
            grab_offset: [rect[0] + rect[2] - mouse[0], rect[1] + rect[3] - mouse[1]],
        });
        editor.scale_badge_until_ms = now_ms.saturating_add(SCALE_BADGE_MS);
        return EditorAction::None;
    }

    let hit_items: Vec<(&'static str, [f32; 4])> =
        boxes.iter().map(|(id, rect, _)| (*id, *rect)).collect();
    if let Some(id) = hit_test_hud(mouse, &hit_items)
        && let Some((_, rect, _)) = boxes.iter().find(|(k, _, _)| *k == id)
    {
        editor.selected = Some(id);
        editor.resizing = None;
        editor.dragging = Some(DragState {
            hud_id: id,
            offset: [mouse[0] - rect[0], mouse[1] - rect[1]],
            box_size: [rect[2], rect[3]],
        });
    } else {
        editor.selected = None;
        editor.dragging = None;
        editor.resizing = None;
    }
    EditorAction::None
}

pub fn editor_mouse_drag(
    screen: [f32; 2],
    mouse: [f32; 2],
    button: i32,
    cfg: &mut FeetConfig,
    editor: &mut HudEditorState,
    now_ms: u64,
) -> EditorAction {
    if button != 0 {
        return EditorAction::None;
    }
    if let Some(rz) = editor.resizing {
        let Some(spec) = ALL_HUDS.iter().find(|s| s.id == rz.hud_id) else {
            return EditorAction::None;
        };
        let g_scale = global_hud_scale(cfg).max(0.1);
        let by_w = (mouse[0] - rz.anchor[0] + rz.grab_offset[0]) / (rz.base_size[0].max(1.0) * g_scale);
        let by_h = (mouse[1] - rz.anchor[1] + rz.grab_offset[1]) / (rz.base_size[1].max(1.0) * g_scale);
        let target = quantize_scale(by_w.max(by_h), DRAG_SCALE_STEP);
        let changed = apply_hud_scale(cfg, spec, screen, rz.base_size, target, Some(rz.anchor));
        editor.scale_badge_until_ms = now_ms.saturating_add(SCALE_BADGE_MS);
        return if changed {
            EditorAction::DirtyConfig
        } else {
            EditorAction::None
        };
    }
    let Some(drag) = editor.dragging else {
        return EditorAction::None;
    };
    let Some(spec) = ALL_HUDS.iter().find(|s| s.id == drag.hud_id) else {
        return EditorAction::None;
    };
    let (rx, ry) = drag_to_proportional(mouse, drag.offset, screen, drag.box_size);
    let mut pos = cfg.hud_pos(spec.id, spec.default_pos);
    pos.rx = rx;
    pos.ry = ry;
    cfg.set_hud_pos(spec.id, pos);
    EditorAction::DirtyConfig
}

pub fn editor_mouse_up(editor: &mut HudEditorState) {
    editor.dragging = None;
    editor.resizing = None;
}

fn editor_target_hud(
    screen: [f32; 2],
    mouse: [f32; 2],
    cfg: &FeetConfig,
    editor: &HudEditorState,
    text_widths: &[f32],
    prefer_hovered: bool,
) -> Option<(&'static HudSpec, [f32; 4], [f32; 2])> {
    let mut boxes: Vec<(&'static HudSpec, [f32; 4], [f32; 2])> = Vec::with_capacity(ALL_HUDS.len());
    for (idx, spec) in ALL_HUDS.iter().enumerate() {
        let tw = text_widths.get(idx).copied().unwrap_or(60.0);
        let (_, rect, _) = hud_box_on_screen(spec, cfg, screen, tw);
        let base = lines_base_size(tw, spec.preview_text.lines().count().max(1));
        boxes.push((spec, rect, base));
    }
    let hit_items: Vec<(&'static str, [f32; 4])> =
        boxes.iter().map(|(spec, rect, _)| (spec.id, *rect)).collect();
    if prefer_hovered
        && let Some(id) = hit_test_hud(mouse, &hit_items)
    {
        return boxes.into_iter().find(|(s, _, _)| s.id == id);
    }
    if let Some(sel_id) = editor.selected
        && let Some(found) = boxes.iter().copied().find(|(s, _, _)| s.id == sel_id)
    {
        return Some(found);
    }
    if !prefer_hovered
        && let Some(id) = hit_test_hud(mouse, &hit_items)
    {
        return boxes.into_iter().find(|(s, _, _)| s.id == id);
    }
    None
}

pub fn editor_mouse_scroll(
    screen: [f32; 2],
    mouse: [f32; 2],
    scroll_y: f64,
    cfg: &mut FeetConfig,
    editor: &mut HudEditorState,
    text_widths: &[f32],
    now_ms: u64,
) -> EditorAction {
    if !scroll_y.is_finite() || scroll_y.abs() < 1e-6 {
        return EditorAction::None;
    }
    let Some((spec, _, base_size)) =
        editor_target_hud(screen, mouse, cfg, editor, text_widths, true)
    else {
        return EditorAction::None;
    };
    let cur = cfg.hud_pos(spec.id, spec.default_pos).scale;
    let next = quantize_scale(cur + scroll_y.signum() as f32 * SCROLL_SCALE_STEP, DRAG_SCALE_STEP);
    editor.selected = Some(spec.id);
    editor.scale_badge_until_ms = now_ms.saturating_add(SCALE_BADGE_MS);
    if apply_hud_scale(cfg, spec, screen, base_size, next, None) {
        EditorAction::DirtyConfig
    } else {
        EditorAction::None
    }
}

pub fn editor_key_down(
    key: &str,
    screen: [f32; 2],
    mouse: [f32; 2],
    cfg: &mut FeetConfig,
    editor: &mut HudEditorState,
    text_widths: &[f32],
    now_ms: u64,
) -> Option<EditorAction> {
    if key == "key.keyboard.escape" {
        return None;
    }
    let (spec, rect, base_size) =
        editor_target_hud(screen, mouse, cfg, editor, text_widths, false)?;
    match key {
        "key.keyboard.equal" | "key.keyboard.kp.add" => {
            let cur = cfg.hud_pos(spec.id, spec.default_pos).scale;
            let next = quantize_scale(cur + KEY_SCALE_STEP, DRAG_SCALE_STEP);
            editor.selected = Some(spec.id);
            editor.scale_badge_until_ms = now_ms.saturating_add(SCALE_BADGE_MS);
            Some(if apply_hud_scale(cfg, spec, screen, base_size, next, None) {
                EditorAction::DirtyConfig
            } else {
                EditorAction::None
            })
        }
        "key.keyboard.minus" | "key.keyboard.kp.subtract" => {
            let cur = cfg.hud_pos(spec.id, spec.default_pos).scale;
            let next = quantize_scale(cur - KEY_SCALE_STEP, DRAG_SCALE_STEP);
            editor.selected = Some(spec.id);
            editor.scale_badge_until_ms = now_ms.saturating_add(SCALE_BADGE_MS);
            Some(if apply_hud_scale(cfg, spec, screen, base_size, next, None) {
                EditorAction::DirtyConfig
            } else {
                EditorAction::None
            })
        }
        "key.keyboard.0" | "key.keyboard.kp.0" => {
            editor.selected = Some(spec.id);
            editor.scale_badge_until_ms = now_ms.saturating_add(SCALE_BADGE_MS);
            Some(
                if apply_hud_scale(cfg, spec, screen, base_size, spec.default_pos.scale, None) {
                    EditorAction::DirtyConfig
                } else {
                    EditorAction::None
                },
            )
        }
        "key.keyboard.left" | "key.keyboard.right" | "key.keyboard.up" | "key.keyboard.down" => {
            let (dx, dy) = match key {
                "key.keyboard.left" => (-NUDGE_STEP, 0.0),
                "key.keyboard.right" => (NUDGE_STEP, 0.0),
                "key.keyboard.up" => (0.0, -NUDGE_STEP),
                _ => (0.0, NUDGE_STEP),
            };
            let (rx, ry) =
                drag_to_proportional([rect[0] + dx, rect[1] + dy], [0.0, 0.0], screen, [rect[2], rect[3]]);
            let mut pos = cfg.hud_pos(spec.id, spec.default_pos);
            pos.rx = rx;
            pos.ry = ry;
            cfg.set_hud_pos(spec.id, pos);
            editor.selected = Some(spec.id);
            Some(EditorAction::DirtyConfig)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hud_rect_and_drag_round_trip() {
        let screen = [800.0, 450.0];
        let base = [80.0, 20.0];
        let pos = HudPosition {
            rx: 0.25,
            ry: 0.5,
            scale: 1.5,
            enabled: true,
        };
        let rect = hud_rect(&pos, screen, base);
        assert!((rect[2] - 120.0).abs() < 1e-4);
        assert!((rect[3] - 30.0).abs() < 1e-4);
        assert!((rect[0] - 0.25 * 680.0).abs() < 1e-4);
        assert!((rect[1] - 0.5 * 420.0).abs() < 1e-4);

        let offset = [10.0, 5.0];
        let mouse = [rect[0] + offset[0], rect[1] + offset[1]];
        let (rx, ry) = drag_to_proportional(mouse, offset, screen, [rect[2], rect[3]]);
        assert!((rx - 0.25).abs() < 1e-5);
        assert!((ry - 0.5).abs() < 1e-5);
    }

    #[test]
    fn drag_clamps_to_screen_bounds_and_handles_tiny_screen() {
        let (rx, ry) =
            drag_to_proportional([-50.0, 9999.0], [0.0, 0.0], [400.0, 300.0], [80.0, 20.0]);
        assert!((rx - 0.0).abs() < 1e-6);
        assert!((ry - 1.0).abs() < 1e-6);

        let (rx_tiny, ry_tiny) =
            drag_to_proportional([50.0, 50.0], [0.0, 0.0], [60.0, 10.0], [80.0, 20.0]);
        assert!((rx_tiny - 0.0).abs() < 1e-6);
        assert!((ry_tiny - 0.0).abs() < 1e-6);
    }

    #[test]
    fn hit_test_picks_topmost_overlapping_hud() {
        let items = [
            ("bottom", [10.0, 10.0, 100.0, 40.0]),
            ("top", [20.0, 20.0, 50.0, 30.0]),
        ];
        assert_eq!(hit_test_hud([25.0, 25.0], &items), Some("top"));
        assert_eq!(hit_test_hud([12.0, 12.0], &items), Some("bottom"));
        assert_eq!(hit_test_hud([5.0, 5.0], &items), None);
    }

    #[test]
    fn banner_removed_and_editor_supports_scroll_handle_and_key_resizing() {
        assert!(!ALL_HUDS.iter().any(|h| h.id == "feet_banner"));

        let screen = [800.0, 450.0];
        let mut cfg = FeetConfig::default();
        let mut editor = HudEditorState::default();
        let widths = vec![80.0; ALL_HUDS.len()];
        let (_, rect, _) = hud_box_on_screen(&CPS_HUD, &cfg, screen, 80.0);
        let center = [rect[0] + rect[2] * 0.5, rect[1] + rect[3] * 0.5];

        assert_eq!(
            editor_mouse_scroll(screen, center, 1.0, &mut cfg, &mut editor, &widths, 1_000),
            EditorAction::DirtyConfig
        );
        assert_eq!(editor.selected, Some(CPS_HUD.id));
        assert!((cfg.hud_pos(CPS_HUD.id, CPS_HUD.default_pos).scale - 1.1).abs() < 1e-4);

        let (_, sel_rect, _) = hud_box_on_screen(&CPS_HUD, &cfg, screen, 80.0);
        let handle = scale_handle_rect(sel_rect);
        let handle_pt = [handle[0] + 2.0, handle[1] + 2.0];
        assert_eq!(
            editor_mouse_down(screen, handle_pt, 0, &cfg, &mut editor, &widths, 1_100),
            EditorAction::None
        );
        assert!(editor.resizing.is_some());
        let orig_anchor = [sel_rect[0], sel_rect[1]];
        assert_eq!(
            editor_mouse_drag(
                screen,
                [handle_pt[0] + sel_rect[2] * 0.5, handle_pt[1] + sel_rect[3] * 0.5],
                0,
                &mut cfg,
                &mut editor,
                1_200,
            ),
            EditorAction::DirtyConfig
        );
        let (_, resized_rect, _) = hud_box_on_screen(&CPS_HUD, &cfg, screen, 80.0);
        assert!(cfg.hud_pos(CPS_HUD.id, CPS_HUD.default_pos).scale > 1.3);
        assert!((resized_rect[0] - orig_anchor[0]).abs() < 1.5);
        assert!((resized_rect[1] - orig_anchor[1]).abs() < 1.5);
        editor_mouse_up(&mut editor);
        assert!(editor.resizing.is_none());

        assert_eq!(
            editor_key_down("key.keyboard.escape", screen, center, &mut cfg, &mut editor, &widths, 1_300),
            None
        );
        assert_eq!(
            editor_key_down("key.keyboard.0", screen, center, &mut cfg, &mut editor, &widths, 1_300),
            Some(EditorAction::DirtyConfig)
        );
        assert!((cfg.hud_pos(CPS_HUD.id, CPS_HUD.default_pos).scale - CPS_HUD.default_pos.scale).abs() < 1e-4);

        for _ in 0..30 {
            editor_key_down("key.keyboard.equal", screen, center, &mut cfg, &mut editor, &widths, 1_400);
        }
        assert!((cfg.hud_pos(CPS_HUD.id, CPS_HUD.default_pos).scale - MAX_HUD_SCALE).abs() < 1e-4);
        for _ in 0..40 {
            editor_key_down("key.keyboard.minus", screen, center, &mut cfg, &mut editor, &widths, 1_500);
        }
        assert!((cfg.hud_pos(CPS_HUD.id, CPS_HUD.default_pos).scale - MIN_HUD_SCALE).abs() < 1e-4);
    }
}
