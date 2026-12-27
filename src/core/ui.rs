use crate::core::config::{FeetConfig, MOD_VERSION, SettingValue};
use crate::core::hud::point_in_rect;
use crate::features::skyblock::key_shortcuts::{
    KeyShortcutsState, display_key_label, is_unbound_key, mouse_button_to_key_name,
};
use crate::features::skyblock::loadout_keybinds::LoadoutKeybindsState;
use mod_api::DrawContext;

const LINE_HEIGHT: f32 = 9.0;
const CARD_HEADER_H: f32 = 22.0;
const SETTING_ROW_H: f32 = 22.0;
const CARD_GAP: f32 = 6.0;
const SIDEBAR_CAT_H: f32 = 22.0;
const MAX_SEARCH_CHARS: usize = 48;
const MAX_SHORTCUT_CMD_CHARS: usize = 120;
const LOADOUT_EXTRA_ROWS: usize = 15;

pub const KUUDRA_SHOP_KEY_SETTINGS: [&str; 9] = [
    "shop_key_1",
    "shop_key_2",
    "shop_key_3",
    "shop_key_4",
    "shop_key_5",
    "shop_key_6",
    "shop_key_7",
    "shop_key_8",
    "shop_key_9",
];

pub const KUUDRA_SHOP_KEY_DEFAULTS: [&str; 9] = [
    "key.keyboard.1",
    "key.keyboard.2",
    "key.keyboard.3",
    "key.keyboard.4",
    "key.keyboard.5",
    "key.keyboard.6",
    "key.keyboard.7",
    "key.keyboard.8",
    "key.keyboard.9",
];

pub fn kuudra_shop_slot_for_key(cfg: &FeetConfig, key: &str) -> Option<usize> {
    if is_unbound_key(key) {
        return None;
    }
    for idx in 0..9 {
        let bound = cfg.setting_text(
            "kuudra_qol",
            KUUDRA_SHOP_KEY_SETTINGS[idx],
            KUUDRA_SHOP_KEY_DEFAULTS[idx],
        );
        if !is_unbound_key(&bound) && bound.eq_ignore_ascii_case(key) {
            return Some(idx);
        }
    }
    None
}

pub fn slot_locking_key(cfg: &FeetConfig) -> String {
    cfg.setting_text("slot_locking", "lock_key", "key.keyboard.l")
}

pub fn protect_item_key(cfg: &FeetConfig) -> String {
    cfg.setting_text("protect_item", "protect_key", "")
}

pub fn pack_disabler_whitelist_key(cfg: &FeetConfig) -> String {
    cfg.setting_text("pack_disabler", "whitelist_key", "")
}

pub fn registered_mapping_for_setting(module_id: &str, setting_key: &str) -> Option<&'static str> {
    match (module_id, setting_key) {
        ("click_gui", "open_gui_key") => Some("open_gui"),
        ("send_coords", "keybind") => Some("send_coords"),
        ("party_commands", "run_keybind") => Some("pcmd_run"),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveScreen {
    None,
    ClickGui,
    HudEditor,
    DyePreview,
    PackDisabler,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Ui,
    SkyBlock,
    Dungeon,
    Kuudra,
    Rift,
    Render,
}

impl Category {
    pub const ALL_TABS: &[Category] = &[
        Self::Ui,
        Self::SkyBlock,
        Self::Dungeon,
        Self::Kuudra,
        Self::Rift,
        Self::Render,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ui => "UI",
            Self::SkyBlock => "SkyBlock",
            Self::Dungeon => "Dungeon",
            Self::Kuudra => "Kuudra",
            Self::Rift => "Rift",
            Self::Render => "Render",
        }
    }
}

pub enum SettingKind {
    Toggle {
        default: bool,
    },
    Slider {
        min: f64,
        max: f64,
        step: f64,
        default: f64,
    },
    Choice {
        options: &'static [&'static str],
        default: usize,
    },
    Keybind {
        default: &'static str,
    },
}

pub struct FeetSettingSpec {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: SettingKind,
}

pub struct ModuleSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    pub description: &'static str,
    pub default_enabled: bool,
    pub settings: &'static [FeetSettingSpec],
}

pub const CLICK_GUI_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "banner_hud",
        label: "Show Feet Banner HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "hud_scale",
        label: "Global HUD Scale",
        kind: SettingKind::Slider {
            min: 0.5,
            max: 2.0,
            step: 0.1,
            default: 1.0,
        },
    },
    FeetSettingSpec {
        key: "theme_accent",
        label: "GUI Accent",
        kind: SettingKind::Choice {
            options: &["Violet", "Cyan", "Emerald", "Amber"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "open_gui_key",
        label: "Open GUI Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.right.shift",
        },
    },
];

pub const CLOCK_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "format",
        label: "Time Format",
        kind: SettingKind::Choice {
            options: &["24h [HH:mm]", "12h [h:mm AM]"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "color_mode",
        label: "Color Mode",
        kind: SettingKind::Choice {
            options: &["Static", "Rainbow"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "chroma_speed",
        label: "Chroma Speed",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 10.0,
            step: 0.5,
            default: 3.0,
        },
    },
    FeetSettingSpec {
        key: "chroma_wave",
        label: "Chroma Wave",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 20.0,
            step: 1.0,
            default: 4.0,
        },
    },
];

pub const CPS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_max",
        label: "Show Max",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_average",
        label: "Show Average",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "background",
        label: "Background Box",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const SEND_COORDS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "keybind",
        label: "Send Coords Key",
        kind: SettingKind::Keybind { default: "" },
    },
    FeetSettingSpec {
        key: "chat",
        label: "Target Chat",
        kind: SettingKind::Choice {
            options: &["Party", "All", "Guild"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "max_distance",
        label: "Max Distance",
        kind: SettingKind::Slider {
            min: 5.0,
            max: 300.0,
            step: 5.0,
            default: 100.0,
        },
    },
];

pub const RAGNAROCK_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "strength_gained",
        label: "Strength Gained Chat",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "announce_party",
        label: "Announce in Party",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "message_style",
        label: "Message Style",
        kind: SettingKind::Choice {
            options: &["Odin", "Compact", "Detailed"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "cast_alert",
        label: "Cast Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "cancel_alert",
        label: "Cancel Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_sound",
        label: "Alert Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_style",
        label: "Alert Style",
        kind: SettingKind::Choice {
            options: &["Title", "Callout"],
            default: 0,
        },
    },
];

pub const ULTRA_RARE_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "sound",
        label: "Play Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "chat",
        label: "Chat Message",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const PARTY_COMMANDS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "run_keybind",
        label: "Run Pending Cmd Key",
        kind: SettingKind::Keybind { default: "" },
    },
    FeetSettingSpec {
        key: "mode",
        label: "Confirm Mode",
        kind: SettingKind::Choice {
            options: &["Confirm", "Auto"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "pending_timeout",
        label: "Pending Timeout (s)",
        kind: SettingKind::Slider {
            min: 5.0,
            max: 120.0,
            step: 5.0,
            default: 30.0,
        },
    },
    FeetSettingSpec {
        key: "request_sound",
        label: "Request Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "delay",
        label: "Send Delay (ticks)",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 20.0,
            step: 1.0,
            default: 6.0,
        },
    },
    FeetSettingSpec {
        key: "join_cooldown",
        label: "Join Cooldown (s)",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 120.0,
            step: 5.0,
            default: 30.0,
        },
    },
    FeetSettingSpec {
        key: "requeue_dungeon",
        label: "Requeue Dungeon",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "requeue_kuudra",
        label: "Requeue Kuudra",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "requeue_delay",
        label: "Requeue Delay (s)",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 30.0,
            step: 1.0,
            default: 2.0,
        },
    },
    FeetSettingSpec {
        key: "stop_on_leave",
        label: "Stop On Leave",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "info",
        label: "Info Commands",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "fun_cmds",
        label: "Fun Commands",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "warp",
        label: "!warp / !w",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "transfer",
        label: "!pt / !ptme",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "kick",
        label: "!kick",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "all_invite",
        label: "!allinv",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "promote_demote",
        label: "!promote / !demote",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "kick_offline",
        label: "!ko",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "invite",
        label: "!inv",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "reinvite",
        label: "!reinvite",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "queue",
        label: "Queue (!f/!m/!t/!e)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "downtime",
        label: "!dt / !downtime",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const CORPSE_PROFIT_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "chat_profit",
        label: "Chat Profit Message",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "scope",
        label: "Display Scope",
        kind: SettingKind::Choice {
            options: &["Session", "All-Time"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "only_in_glacite",
        label: "Only in Mineshaft / Tunnels",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "top_drops",
        label: "Top Drops Shown",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 10.0,
            step: 1.0,
            default: 5.0,
        },
    },
];

pub const P5_TIMER_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "peek_tracer",
        label: "Peek Tracer",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "tracer_thickness",
        label: "Tracer Thickness",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 10.0,
            step: 0.5,
            default: 3.0,
        },
    },
    FeetSettingSpec {
        key: "danger_sound",
        label: "Danger Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "kuudra_hp_hud",
        label: "Kuudra HP & Distance",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "kuudra_direction",
        label: "Kuudra Direction HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "kuudra_hitbox",
        label: "Kuudra Hitbox ESP",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "right_peak_block",
        label: "Right Peak Block",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "solo_announce",
        label: "Solo Party Announce",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "through_walls",
        label: "Through Walls (Hitbox)",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KUUDRA_REMINDERS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "second_supply_line",
        label: "2nd Supply Line",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "arrive_dist",
        label: "Hide Distance",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 10.0,
            step: 0.5,
            default: 3.0,
        },
    },
    FeetSettingSpec {
        key: "line_duration",
        label: "Max Duration (s)",
        kind: SettingKind::Slider {
            min: 5.0,
            max: 120.0,
            step: 5.0,
            default: 60.0,
        },
    },
    FeetSettingSpec {
        key: "hollow_reminder",
        label: "Hollow Armor Reminder",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "build_piles",
        label: "Build Pile Waypoints",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_sound",
        label: "Alert Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "stun_waypoints",
        label: "Stun & DPS Waypoints",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "fast_dps_warning",
        label: "Fast DPS Warning",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "tux_warning",
        label: "Tuxedo Warning",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "through_walls",
        label: "Through Walls (3D)",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KUUDRA_QOL_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "shop_cleaner",
        label: "Hide Useless Perks",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "middle_click_shop",
        label: "Middle Click Shop",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "shop_keybinds",
        label: "Shop Keybinds",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "shop_key_1",
        label: "Shop Slot 1 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.1",
        },
    },
    FeetSettingSpec {
        key: "shop_key_2",
        label: "Shop Slot 2 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.2",
        },
    },
    FeetSettingSpec {
        key: "shop_key_3",
        label: "Shop Slot 3 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.3",
        },
    },
    FeetSettingSpec {
        key: "shop_key_4",
        label: "Shop Slot 4 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.4",
        },
    },
    FeetSettingSpec {
        key: "shop_key_5",
        label: "Shop Slot 5 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.5",
        },
    },
    FeetSettingSpec {
        key: "shop_key_6",
        label: "Shop Slot 6 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.6",
        },
    },
    FeetSettingSpec {
        key: "shop_key_7",
        label: "Shop Slot 7 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.7",
        },
    },
    FeetSettingSpec {
        key: "shop_key_8",
        label: "Shop Slot 8 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.8",
        },
    },
    FeetSettingSpec {
        key: "shop_key_9",
        label: "Shop Slot 9 Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.9",
        },
    },
    FeetSettingSpec {
        key: "block_pickobulus",
        label: "Block Bad Pickobulus",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "block_atomsplit",
        label: "Block Atomsplit (Boss)",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "block_boss_jump",
        label: "Block Boss Jump",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "block_lava_tp",
        label: "Block Lava Teleport",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "block_menu_slot",
        label: "Block Menu Slot",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "cannon_auto_close",
        label: "Cannon Auto Close",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "cannon_hitboxes",
        label: "Cannon Hitboxes (3D)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "hide_boss_bar",
        label: "Hide Vanilla Boss Bar",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "hide_damage_title",
        label: "Hide Damage Title",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "hide_explosions",
        label: "Hide Explosions",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "hide_armor_stands",
        label: "Hide Useless Stands",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "shitter_auto_kick",
        label: "Shitter Auto-Kick",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "auto_requeue",
        label: "Kuudra Auto Requeue",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "requeue_delay",
        label: "Requeue Delay (s)",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 15.0,
            step: 1.0,
            default: 3.0,
        },
    },
    FeetSettingSpec {
        key: "through_walls",
        label: "Through Walls (Cannons)",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KUUDRA_TRACKERS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "splits_hud",
        label: "Split Timer HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "profit_hud",
        label: "Profit Tracker HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "chest_counter_hud",
        label: "Chest Counter (60-cap)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "chest_cap_party_remind",
        label: "Chest Cap Party Chat",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "phase_notifications",
        label: "Phase Notifications",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KUUDRA_BUILD_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "build_hud",
        label: "Build Progress HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "pile_waypoints",
        label: "Build Helper Waypoints",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "fresh_msg",
        label: "Fresh Party Message",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "fresh_timers",
        label: "Fresh Timers & HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "fresh_highlight",
        label: "Fresh Player Highlight",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "elle_highlight",
        label: "Elle Highlight",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "hide_elle_dialogue",
        label: "Hide Elle Dialogue",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "ballista_sound_replace",
        label: "Replace Ballista Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "through_walls",
        label: "Through Walls (3D)",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KUUDRA_PEARLS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "pearl_waypoints",
        label: "Pearl Waypoints & Timer",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "double_pearl",
        label: "Double Pearl Warning",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "etherwarp_waypoints",
        label: "Etherwarp Waypoints",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "waypoint_lines",
        label: "Waypoint Lines",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "through_walls",
        label: "Through Walls (3D)",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KUUDRA_SUPPLIES_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "beacons",
        label: "Supply & Pile Beacons",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "priority_hud",
        label: "Crate Priority HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "progress_hud",
        label: "Supply Progress HUD",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "smooth_pickup",
        label: "Smooth Pickup Bar",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "no_pre_chat",
        label: "No Pre Party Chat",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "second_supply_chat",
        label: "2nd Supply Party Chat",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "already_picking_alert",
        label: "Already Picking Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "custom_recovery_msg",
        label: "Custom Recovery Msg",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "giant_hitbox",
        label: "Giant Hitbox & Pull",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "tentacle_warn",
        label: "Tentacle Reach Warn",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "through_walls",
        label: "Through Walls (3D)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "reel_range",
        label: "Supply Reel Range",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "reel_range_radius",
        label: "Reel Range Radius",
        kind: SettingKind::Slider {
            min: 6.0,
            max: 20.0,
            step: 0.5,
            default: 12.0,
        },
    },
];

pub const COPY_CHAT_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "shift_formatted",
        label: "Shift Copies Color Codes",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_feedback",
        label: "Show Copied Banner",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const RARITY_OUTLINE_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_containers",
        label: "Containers & Inventory",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_hotbar",
        label: "Hotbar",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "outline_alpha",
        label: "Outline Opacity",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 1.0,
            step: 0.05,
            default: 0.95,
        },
    },
    FeetSettingSpec {
        key: "fill_alpha",
        label: "Fill Opacity",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 1.0,
            step: 0.05,
            default: 0.25,
        },
    },
    FeetSettingSpec {
        key: "outline_thickness",
        label: "Border Thickness",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 2.0,
            step: 0.5,
            default: 1.0,
        },
    },
];

pub const VIEW_BOBBING_SETTINGS: &[FeetSettingSpec] = &[FeetSettingSpec {
    key: "mode",
    label: "Mode",
    kind: SettingKind::Choice {
        options: &["Disable Bobbing", "Force Enable"],
        default: 0,
    },
}];

pub const FULL_BRIGHT_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "max_brightness",
        label: "Max Vanilla Brightness",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "no_nv_flicker",
        label: "No Night Vision Flicker",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const HIDE_EFFECTS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "hide_inventory",
        label: "Hide in Inventory GUI",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "hide_hud",
        label: "Hide Top-Right HUD Icons",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const KEY_SHORTCUTS_SETTINGS: &[FeetSettingSpec] = &[];

pub const LOADOUT_KEYBINDS_SETTINGS: &[FeetSettingSpec] = &[FeetSettingSpec {
    key: "show_labels",
    label: "Show Keybind Labels",
    kind: SettingKind::Toggle { default: true },
}];

pub const PACK_DISABLER_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "block_server_pack",
        label: "Block Forced Server Pack",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "block_scope",
        label: "Server Pack Scope",
        kind: SettingKind::Choice {
            options: &["Hypixel SkyBlock", "All Servers"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "model_mode",
        label: "Custom Item Models",
        kind: SettingKind::Choice {
            options: &["Keep Whitelisted", "Strip All", "Keep All"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "keep_runes",
        label: "Keep In-Game Runes",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "whitelist_key",
        label: "Whitelist Hovered Key",
        kind: SettingKind::Keybind { default: "" },
    },
];

pub const KUUDRA_HIT_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "only_in_kuudra",
        label: "Only In Kuudra",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "hit_alert",
        label: "Hit Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "ending_warning",
        label: "Ending Warning",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_sound",
        label: "Alert Sound",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "last_breath",
        label: "Last Breath Counter",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "lb_reset_after",
        label: "LB Reset After (s)",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 60.0,
            step: 1.0,
            default: 10.0,
        },
    },
    FeetSettingSpec {
        key: "lb_party_chat",
        label: "LB Party Chat",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "ability_announce",
        label: "Ability Party Announce",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "ichor_radius",
        label: "Ichor Pool Radius",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "fire_veil_overlay",
        label: "Fire Veil Overlay",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const ETHERWARP_AIM_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "only_sneaking",
        label: "Only While Sneaking",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_fail",
        label: "Show Invalid Target",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "render_style",
        label: "Box Style",
        kind: SettingKind::Choice {
            options: &["Filled + Outline", "Outline", "Filled"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "hud_dot",
        label: "2D Target Dot",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "dot_size",
        label: "Dot Size",
        kind: SettingKind::Slider {
            min: 2.0,
            max: 12.0,
            step: 1.0,
            default: 4.0,
        },
    },
];

pub const NAVIGATION_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "feedback_mode",
        label: "Feedback Mode",
        kind: SettingKind::Choice {
            options: &["GUI", "Chat", "None"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "show_beam",
        label: "Target Beam",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "line_width",
        label: "Line Width",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 8.0,
            step: 0.5,
            default: 3.0,
        },
    },
];

pub const CORPSE_PATH_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_all_segments",
        label: "Show All Segments",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_labels",
        label: "Show Labels",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "line_width",
        label: "Line Width",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 8.0,
            step: 0.5,
            default: 3.0,
        },
    },
];

pub const ROUTE_GUIDE_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_lines",
        label: "Connecting Lines",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_labels",
        label: "Waypoint Labels",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "offscreen_arrow",
        label: "Off-screen Indicator",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "line_width",
        label: "Line Width",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 6.0,
            step: 0.5,
            default: 2.5,
        },
    },
];

pub const CRUX_TALISMAN_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "compact_when_maxed",
        label: "Compact When Maxed",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "show_bonuses",
        label: "Show Bonuses",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const DANCE_ROOM_SETTINGS: &[FeetSettingSpec] = &[FeetSettingSpec {
    key: "lines_to_show",
    label: "Upcoming Lines",
    kind: SettingKind::Slider {
        min: 1.0,
        max: 10.0,
        step: 1.0,
        default: 3.0,
    },
}];

pub const ENIGMA_SOULS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "max_distance",
        label: "Max Distance",
        kind: SettingKind::Slider {
            min: 10.0,
            max: 150.0,
            step: 5.0,
            default: 60.0,
        },
    },
    FeetSettingSpec {
        key: "show_labels",
        label: "Show Labels",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_beam",
        label: "Show Beam",
        kind: SettingKind::Toggle { default: false },
    },
];

pub const MIRRORVERSE_PARKOUR_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "lava_maze",
        label: "Lava Maze",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "upside_down",
        label: "Upside Down",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "tubulator",
        label: "Tubulator",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "look_ahead",
        label: "Look Ahead",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 6.0,
            step: 1.0,
            default: 3.0,
        },
    },
    FeetSettingSpec {
        key: "rainbow",
        label: "Rainbow Color",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "outline",
        label: "Block Outlines",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const VAMPIRE_SLAYER_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "steak_alert",
        label: "Steak Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "twinclaws_alert",
        label: "Twinclaws Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "twinclaws_delay",
        label: "Twinclaws Delay (ms)",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 1000.0,
            step: 50.0,
            default: 0.0,
        },
    },
    FeetSettingSpec {
        key: "highlight_boss",
        label: "Highlight Boss",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "highlight_ichor",
        label: "Highlight Blood Ichor",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "highlight_spring",
        label: "Highlight Killer Spring",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "fix_sound_spam",
        label: "Fix Wither Sound Spam",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const ARMOR_HUD_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "horizontal",
        label: "Horizontal Layout",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "show_durability",
        label: "Show Durability",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "durability_mode",
        label: "Durability Format",
        kind: SettingKind::Choice {
            options: &["Percent", "Remaining", "Fraction"],
            default: 0,
        },
    },
    FeetSettingSpec {
        key: "background",
        label: "Background Box",
        kind: SettingKind::Toggle { default: false },
    },
];

pub const MOB_HEALTH_BARS_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "max_distance",
        label: "Max Distance",
        kind: SettingKind::Slider {
            min: 8.0,
            max: 64.0,
            step: 2.0,
            default: 32.0,
        },
    },
    FeetSettingSpec {
        key: "show_name",
        label: "Show Mob Name",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_numbers",
        label: "Show HP Numbers",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "bar_width",
        label: "Bar Width",
        kind: SettingKind::Slider {
            min: 24.0,
            max: 80.0,
            step: 2.0,
            default: 44.0,
        },
    },
];

pub const CROESUS_PROFIT_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_list",
        label: "Show Profit List",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "highlight_best",
        label: "Highlight Best Chest",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "key_cost",
        label: "Count Key Cost",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "pet_rarity",
        label: "Kuudra Pet Rarity",
        kind: SettingKind::Choice {
            options: &["None", "Rare", "Epic", "Legendary"],
            default: 2,
        },
    },
    FeetSettingSpec {
        key: "lava_leech",
        label: "Lava Leech Level",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 10.0,
            step: 1.0,
            default: 10.0,
        },
    },
    FeetSettingSpec {
        key: "alert_enabled",
        label: "Big Profit Alert",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_threshold",
        label: "Alert Threshold (M)",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 500.0,
            step: 1.0,
            default: 20.0,
        },
    },
    FeetSettingSpec {
        key: "alert_sound",
        label: "Alert Sound",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const SACK_VALUE_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_all",
        label: "All Sacks Summary",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_tooltip",
        label: "Tooltip Value",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const MAGICAL_POWER_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_recomb",
        label: "Include Recombobulator",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_unbuyable",
        label: "Show Soulbound/Unpriced",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const ITEM_LIST_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "show_in_chests",
        label: "Show In Chests",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "columns",
        label: "Columns (0=Auto)",
        kind: SettingKind::Slider {
            min: 0.0,
            max: 20.0,
            step: 1.0,
            default: 0.0,
        },
    },
    FeetSettingSpec {
        key: "search_inventory",
        label: "Dim Non-matching Slots",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "price_on_hover",
        label: "Price On Hover",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "pet_prices",
        label: "Pet Prices Tooltip",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "dungeon_quality",
        label: "Dungeon Quality Tooltip",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "dye_hex",
        label: "Dye Hex Tooltip",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const DYE_PREVIEW_SETTINGS: &[FeetSettingSpec] = &[FeetSettingSpec {
    key: "mode",
    label: "Preview Mode",
    kind: SettingKind::Choice {
        options: &["Preview", "Stay"],
        default: 0,
    },
}];

pub const TIMECHARM_GUIDE_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "marker",
        label: "World Marker",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "auto_path",
        label: "Auto Path",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "side_panel",
        label: "Side Checklist Panel",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "blood_effigies",
        label: "Blood Effigies",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "correct_answers",
        label: "Highlight Barry Answers",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const PEACH_BLOSSOM_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "density",
        label: "Petals Per Tick",
        kind: SettingKind::Slider {
            min: 1.0,
            max: 60.0,
            step: 1.0,
            default: 8.0,
        },
    },
    FeetSettingSpec {
        key: "radius",
        label: "Spawn Radius",
        kind: SettingKind::Slider {
            min: 2.0,
            max: 32.0,
            step: 1.0,
            default: 12.0,
        },
    },
    FeetSettingSpec {
        key: "height",
        label: "Spawn Height",
        kind: SettingKind::Slider {
            min: 2.0,
            max: 24.0,
            step: 1.0,
            default: 8.0,
        },
    },
];

pub const LAVA_REPLACEMENT_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "everywhere",
        label: "Replace Everywhere",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "in_kuudra",
        label: "In Kuudra",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "in_dungeons",
        label: "In Dungeons",
        kind: SettingKind::Toggle { default: false },
    },
    FeetSettingSpec {
        key: "in_crimson",
        label: "In Crimson Isle",
        kind: SettingKind::Toggle { default: false },
    },
];

pub const PROTECT_ITEM_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "protect_key",
        label: "Protect Item Key",
        kind: SettingKind::Keybind { default: "" },
    },
    FeetSettingSpec {
        key: "block_drop",
        label: "Block Drop (Q / Outside)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "block_menus",
        label: "Block Sell/Salvage/Trade/AH",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "tooltip_badge",
        label: "Tooltip Badge",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "slot_badge",
        label: "Slot Badge (P)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_sound",
        label: "Alert Sound",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const SLOT_LOCKING_SETTINGS: &[FeetSettingSpec] = &[
    FeetSettingSpec {
        key: "lock_key",
        label: "Lock / Bind Key",
        kind: SettingKind::Keybind {
            default: "key.keyboard.l",
        },
    },
    FeetSettingSpec {
        key: "block_drop",
        label: "Block Drop (Q)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "enable_binding",
        label: "Slot Binding (Hold Key)",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_lock_overlay",
        label: "Lock Overlay",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "show_bind_lines",
        label: "Binding Lines",
        kind: SettingKind::Toggle { default: true },
    },
    FeetSettingSpec {
        key: "alert_sound",
        label: "Alert Sound",
        kind: SettingKind::Toggle { default: true },
    },
];

pub const MODULES: &[ModuleSpec] = &[
    ModuleSpec {
        id: "click_gui",
        name: "ClickGUI",
        category: Category::Ui,
        description: "Settings menu, accent theme, and global HUD options.",
        default_enabled: true,
        settings: CLICK_GUI_SETTINGS,
    },
    ModuleSpec {
        id: "clock",
        name: "Clock",
        category: Category::SkyBlock,
        description: "Prepends receive timestamp to incoming chat messages.",
        default_enabled: false,
        settings: CLOCK_SETTINGS,
    },
    ModuleSpec {
        id: "cps_counter",
        name: "CPS Counter",
        category: Category::Render,
        description: "Left and right clicks per second, max, and average.",
        default_enabled: false,
        settings: CPS_SETTINGS,
    },
    ModuleSpec {
        id: "send_coords",
        name: "Send Coords",
        category: Category::SkyBlock,
        description: "Keybind to send looked-at block coords to party/all/guild.",
        default_enabled: false,
        settings: SEND_COORDS_SETTINGS,
    },
    ModuleSpec {
        id: "ragnarock",
        name: "Ragnarock",
        category: Category::SkyBlock,
        description: "Strength gained and cast/cancel alerts for Ragnarock Axe.",
        default_enabled: false,
        settings: RAGNAROCK_SETTINGS,
    },
    ModuleSpec {
        id: "ultra_rare_book_alert",
        name: "Ultra Rare Book Alert",
        category: Category::SkyBlock,
        description: "Superpairs alert when uncovering an ULTRA-RARE reward.",
        default_enabled: false,
        settings: ULTRA_RARE_SETTINGS,
    },
    ModuleSpec {
        id: "party_commands",
        name: "Party Commands",
        category: Category::SkyBlock,
        description: "Responds to !commands in party chat (use /feet pcmd).",
        default_enabled: false,
        settings: PARTY_COMMANDS_SETTINGS,
    },
    ModuleSpec {
        id: "corpse_profit",
        name: "Corpse Profit",
        category: Category::SkyBlock,
        description: "Glacite Mineshaft corpse profit tracker & hover breakdown.",
        default_enabled: false,
        settings: CORPSE_PROFIT_SETTINGS,
    },
    ModuleSpec {
        id: "armor_stacks",
        name: "Armor Stacks",
        category: Category::Kuudra,
        description: "Hydra Strike (Terror) and Spirit (Hollow) fast stack counter.",
        default_enabled: false,
        settings: &[],
    },
    ModuleSpec {
        id: "kuudra_p5_timer",
        name: "P5 Timer",
        category: Category::Kuudra,
        description: "P5 lair countdown, danger zone timer, peek tracer, and Solo DPS.",
        default_enabled: false,
        settings: P5_TIMER_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_reminders",
        name: "Kuudra Reminders",
        category: Category::Kuudra,
        description: "2nd supply line, Hollow swap, build piles, eaten timer, stomach HP.",
        default_enabled: false,
        settings: KUUDRA_REMINDERS_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_hit_indicator",
        name: "Kuudra Hit Indicator",
        category: Category::Kuudra,
        description: "Ice Spray / Twilight timers, Arrow Poisons HUD, and Last Breath hits.",
        default_enabled: false,
        settings: KUUDRA_HIT_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_supplies",
        name: "Kuudra Supplies",
        category: Category::Kuudra,
        description: "Supply/pile beacons, crate priority, pickup bar, giant & tentacle warnings.",
        default_enabled: false,
        settings: KUUDRA_SUPPLIES_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_pearls",
        name: "Kuudra Pearls",
        category: Category::Kuudra,
        description: "Dynamic pearl waypoints, TPS throw timers, double pearl & etherwarp spots.",
        default_enabled: false,
        settings: KUUDRA_PEARLS_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_build",
        name: "Kuudra Build",
        category: Category::Kuudra,
        description: "Build progress + ETA, pile helper colors, fresh timers, Elle & sound tweaks.",
        default_enabled: false,
        settings: KUUDRA_BUILD_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_trackers",
        name: "Kuudra Trackers",
        category: Category::Kuudra,
        description: "Phase splits & PBs, profit tracker, 60-chest counter & phase notifications.",
        default_enabled: false,
        settings: KUUDRA_TRACKERS_SETTINGS,
    },
    ModuleSpec {
        id: "kuudra_qol",
        name: "Kuudra QoL",
        category: Category::Kuudra,
        description: "Shop cleaner, blockers, hiders, cannons, shitter list & auto requeue.",
        default_enabled: false,
        settings: KUUDRA_QOL_SETTINGS,
    },
    ModuleSpec {
        id: "etherwarp_aim",
        name: "Etherwarp Aim",
        category: Category::Dungeon,
        description: "Visual-only Etherwarp raycast simulation & target block highlight.",
        default_enabled: false,
        settings: ETHERWARP_AIM_SETTINGS,
    },
    ModuleSpec {
        id: "navigation",
        name: "Navigation",
        category: Category::SkyBlock,
        description: "SkyHanni island graph pathfinding (/fnav).",
        default_enabled: false,
        settings: NAVIGATION_SETTINGS,
    },
    ModuleSpec {
        id: "corpse_pathfinder",
        name: "Corpse Pathfinder",
        category: Category::SkyBlock,
        description: "3D voxel A* + TSP tour across Glacite Mineshaft corpses.",
        default_enabled: false,
        settings: CORPSE_PATH_SETTINGS,
    },
    ModuleSpec {
        id: "route_guide",
        name: "Route Guide",
        category: Category::Dungeon,
        description: "Dungeon room matching & Odin waypoint routes (depth-tested).",
        default_enabled: false,
        settings: ROUTE_GUIDE_SETTINGS,
    },
    ModuleSpec {
        id: "crux_talisman",
        name: "Crux Talisman",
        category: Category::Rift,
        description: "Rift Crux Talisman progress and bonuses HUD.",
        default_enabled: false,
        settings: CRUX_TALISMAN_SETTINGS,
    },
    ModuleSpec {
        id: "dance_room_helper",
        name: "Dance Room Helper",
        category: Category::Rift,
        description: "Mirrorverse Dance Room upcoming move cues & countdown.",
        default_enabled: false,
        settings: DANCE_ROOM_SETTINGS,
    },
    ModuleSpec {
        id: "enigma_souls",
        name: "Enigma Souls",
        category: Category::Rift,
        description: "Rift Enigma Soul depth-tested markers with saved progress.",
        default_enabled: false,
        settings: ENIGMA_SOULS_SETTINGS,
    },
    ModuleSpec {
        id: "mirrorverse_parkour",
        name: "Mirrorverse Parkour",
        category: Category::Rift,
        description: "Lava Maze, Upside Down, and Tubulator parkour guides.",
        default_enabled: false,
        settings: MIRRORVERSE_PARKOUR_SETTINGS,
    },
    ModuleSpec {
        id: "vampire_slayer",
        name: "Vampire Slayer",
        category: Category::Rift,
        description: "STEAK!/TWINCLAWS alerts, boss/ichor/spring boxes, sound dedup.",
        default_enabled: false,
        settings: VAMPIRE_SLAYER_SETTINGS,
    },
    ModuleSpec {
        id: "armor_hud",
        name: "Armor HUD",
        category: Category::Render,
        description: "Worn armor icons with color-coded durability display.",
        default_enabled: false,
        settings: ARMOR_HUD_SETTINGS,
    },
    ModuleSpec {
        id: "mob_health_bars",
        name: "Mob Health Bars",
        category: Category::Render,
        description: "World-projected HP bars with SkyBlock nametag parsing.",
        default_enabled: false,
        settings: MOB_HEALTH_BARS_SETTINGS,
    },
    ModuleSpec {
        id: "croesus_profit",
        name: "Croesus Profit",
        category: Category::SkyBlock,
        description: "Dungeon/Kuudra chest profit preview, best slot highlight & alerts.",
        default_enabled: false,
        settings: CROESUS_PROFIT_SETTINGS,
    },
    ModuleSpec {
        id: "sack_value",
        name: "Sack Value",
        category: Category::SkyBlock,
        description: "Instant-sell value breakdown and tooltips for SkyBlock sacks.",
        default_enabled: false,
        settings: SACK_VALUE_SETTINGS,
    },
    ModuleSpec {
        id: "magical_power",
        name: "Magical Power",
        category: Category::SkyBlock,
        description: "Ranks cheapest MP upgrades beside the Accessory Bag.",
        default_enabled: false,
        settings: MAGICAL_POWER_SETTINGS,
    },
    ModuleSpec {
        id: "item_list",
        name: "Item List",
        category: Category::SkyBlock,
        description: "Searchable side panel, calculator & quality/dye/pet tooltips.",
        default_enabled: false,
        settings: ITEM_LIST_SETTINGS,
    },
    ModuleSpec {
        id: "dye_preview",
        name: "Dye Preview",
        category: Category::SkyBlock,
        description: "Standalone armor dye preview screen (/feet dye).",
        default_enabled: false,
        settings: DYE_PREVIEW_SETTINGS,
    },
    ModuleSpec {
        id: "timecharm_guide",
        name: "Timecharm Guide",
        category: Category::Rift,
        description: "All 8 Rift Timecharms tracker, Barry answers & Blood Effigies.",
        default_enabled: false,
        settings: TIMECHARM_GUIDE_SETTINGS,
    },
    ModuleSpec {
        id: "peach_blossom",
        name: "Peach Blossom",
        category: Category::Render,
        description: "Makes cherry blossom petals rain gently around you.",
        default_enabled: false,
        settings: PEACH_BLOSSOM_SETTINGS,
    },
    ModuleSpec {
        id: "lava_replacement",
        name: "Lava Replacement",
        category: Category::Render,
        description: "Replaces lava visuals with water texture (portable, zero mixins).",
        default_enabled: false,
        settings: LAVA_REPLACEMENT_SETTINGS,
    },
    ModuleSpec {
        id: "protect_item",
        name: "Protect Item",
        category: Category::SkyBlock,
        description: "Blocks dropping or selling/salvaging/trading protected items (/feet protect).",
        default_enabled: false,
        settings: PROTECT_ITEM_SETTINGS,
    },
    ModuleSpec {
        id: "slot_locking",
        name: "Slot Locking",
        category: Category::SkyBlock,
        description: "Locks slots (tap L) and binds hotbar/inventory pairs (hold L).",
        default_enabled: false,
        settings: SLOT_LOCKING_SETTINGS,
    },
    ModuleSpec {
        id: "copy_chat",
        name: "Copy Chat",
        category: Category::SkyBlock,
        description: "Ctrl+Click any chat line to copy (Ctrl+Shift for color codes).",
        default_enabled: false,
        settings: COPY_CHAT_SETTINGS,
    },
    ModuleSpec {
        id: "rarity_outline",
        name: "Rarity Outline",
        category: Category::Render,
        description: "Draws SkyBlock rarity borders and fill tint on containers and hotbar.",
        default_enabled: false,
        settings: RARITY_OUTLINE_SETTINGS,
    },
    ModuleSpec {
        id: "view_bobbing",
        name: "View Bobbing",
        category: Category::Render,
        description: "Controls vanilla View Bobbing while walking.",
        default_enabled: false,
        settings: VIEW_BOBBING_SETTINGS,
    },
    ModuleSpec {
        id: "full_bright",
        name: "Full Bright",
        category: Category::Render,
        description: "Enables fullbright, max brightness, and disables night vision flicker.",
        default_enabled: false,
        settings: FULL_BRIGHT_SETTINGS,
    },
    ModuleSpec {
        id: "hide_effects",
        name: "Hide Effects",
        category: Category::Render,
        description: "Hides potion effect panels in inventory GUIs and top-right HUD icons.",
        default_enabled: false,
        settings: HIDE_EFFECTS_SETTINGS,
    },
    ModuleSpec {
        id: "key_shortcuts",
        name: "Key Shortcuts",
        category: Category::SkyBlock,
        description: "Run chat commands with keys or mouse buttons (/feet ks).",
        default_enabled: false,
        settings: KEY_SHORTCUTS_SETTINGS,
    },
    ModuleSpec {
        id: "loadout_keybinds",
        name: "Loadout Keybinds",
        category: Category::SkyBlock,
        description: "1-press slot and page keybinds inside /loadout (/feet loadout).",
        default_enabled: false,
        settings: LOADOUT_KEYBINDS_SETTINGS,
    },
    ModuleSpec {
        id: "pack_disabler",
        name: "Pack Disabler",
        category: Category::SkyBlock,
        description: "Opt-in forced server pack bypass, item model whitelist, and skull/item replacements (/feet pd).",
        default_enabled: false,
        settings: PACK_DISABLER_SETTINGS,
    },
];

pub fn find_module(id: &str) -> Option<&'static ModuleSpec> {
    MODULES.iter().find(|m| m.id.eq_ignore_ascii_case(id))
}

pub fn accent_color(cfg: &FeetConfig) -> u32 {
    match cfg.setting_choice("click_gui", "theme_accent", 4, 0) {
        1 => 0xFF06_B6D4,
        2 => 0xFF10_B981,
        3 => 0xFFF5_9E0B,
        _ => 0xFF8B_5CF6,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeybindTarget {
    Setting {
        module_id: &'static str,
        setting_key: &'static str,
        default_enabled: bool,
    },
    LoadoutPrev,
    LoadoutNext,
    LoadoutSlot(usize),
    Shortcut(usize),
}

pub struct ClickGuiState {
    pub selected_category: Category,
    pub search: String,
    pub search_focused: bool,
    pub scroll: f32,
    pub expanded_module: Option<&'static str>,
    pub dragging_slider: Option<(&'static str, &'static str)>,
    pub listening_keybind: Option<KeybindTarget>,
    pub editing_shortcut_cmd: Option<usize>,
}

impl Default for ClickGuiState {
    fn default() -> Self {
        Self {
            selected_category: Category::SkyBlock,
            search: String::new(),
            search_focused: false,
            scroll: 0.0,
            expanded_module: None,
            dragging_slider: None,
            listening_keybind: None,
            editing_shortcut_cmd: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UiAction {
    None,
    DirtyConfig,
    DirtyConfigAndSyncKeybind {
        mapping_id: &'static str,
        key: String,
    },
    DirtyKeybinds,
    OpenPackDisabler,
    SwitchToHudEditor,
    CloseScreen,
}

#[derive(Debug, Clone, Copy)]
pub struct GuiLayout {
    pub panel: [f32; 4],
    pub header: [f32; 4],
    pub search_box: [f32; 4],
    pub edit_hud_btn: [f32; 4],
    pub close_btn: [f32; 4],
    pub sidebar: [f32; 4],
    pub content: [f32; 4],
}

impl GuiLayout {
    pub fn compute(screen: [f32; 2]) -> Self {
        let w = (screen[0] - 48.0).clamp(260.0, 560.0).min(screen[0].max(1.0));
        let h = (screen[1] - 48.0).clamp(180.0, 360.0).min(screen[1].max(1.0));
        let x = ((screen[0] - w) * 0.5).max(0.0);
        let y = ((screen[1] - h) * 0.5).max(0.0);
        let header_h = 30.0;
        let sidebar_w = (w * 0.23).clamp(78.0, 112.0);
        let close_w = 20.0;
        let edit_w = 62.0;
        let close_btn = [x + w - close_w - 6.0, y + 6.0, close_w, 18.0];
        let edit_hud_btn = [close_btn[0] - edit_w - 6.0, y + 6.0, edit_w, 18.0];
        let search_x = x + sidebar_w + 8.0;
        let search_w = (edit_hud_btn[0] - search_x - 8.0).max(40.0);
        Self {
            panel: [x, y, w, h],
            header: [x, y, w, header_h],
            search_box: [search_x, y + 6.0, search_w, 18.0],
            edit_hud_btn,
            close_btn,
            sidebar: [x, y + header_h, sidebar_w, (h - header_h).max(0.0)],
            content: [
                x + sidebar_w + 8.0,
                y + header_h + 8.0,
                (w - sidebar_w - 16.0).max(1.0),
                (h - header_h - 16.0).max(1.0),
            ],
        }
    }

    pub fn category_rect(&self, index: usize) -> [f32; 4] {
        [
            self.sidebar[0] + 6.0,
            self.sidebar[1] + 6.0 + index as f32 * (SIDEBAR_CAT_H + 3.0),
            (self.sidebar[2] - 12.0).max(1.0),
            SIDEBAR_CAT_H,
        ]
    }
}

pub fn filter_modules(category: Category, search: &str) -> Vec<&'static ModuleSpec> {
    let q = search.trim().to_ascii_lowercase();
    MODULES
        .iter()
        .filter(|m| {
            if q.is_empty() {
                return m.category == category;
            }
            m.name.to_ascii_lowercase().contains(&q)
                || m.description.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

fn extra_row_count(module_id: &str, shortcuts: &KeyShortcutsState) -> usize {
    match module_id {
        "loadout_keybinds" => LOADOUT_EXTRA_ROWS,
        "key_shortcuts" => shortcuts.entries.len() + 1,
        "pack_disabler" => 1,
        _ => 0,
    }
}

fn card_height(module: &ModuleSpec, expanded: bool, shortcuts: &KeyShortcutsState) -> f32 {
    let rows = module.settings.len() + extra_row_count(module.id, shortcuts);
    if expanded && rows > 0 {
        CARD_HEADER_H + rows as f32 * SETTING_ROW_H + 6.0
    } else {
        CARD_HEADER_H
    }
}

fn toggle_rect(card: [f32; 4]) -> [f32; 4] {
    [card[0] + card[2] - 34.0, card[1] + 4.0, 26.0, 14.0]
}

fn expand_rect(card: [f32; 4]) -> [f32; 4] {
    [card[0], card[1], (card[2] - 40.0).max(1.0), CARD_HEADER_H]
}

fn setting_row_rect(card: [f32; 4], row_idx: usize) -> [f32; 4] {
    [
        card[0] + 10.0,
        card[1] + CARD_HEADER_H + 2.0 + row_idx as f32 * SETTING_ROW_H,
        (card[2] - 20.0).max(1.0),
        SETTING_ROW_H - 2.0,
    ]
}

fn keybind_pill_rect(row: [f32; 4]) -> [f32; 4] {
    let w = 72.0_f32.min((row[2] * 0.45).max(40.0));
    [row[0] + row[2] - w - 6.0, row[1] + 2.0, w, row[3] - 4.0]
}

fn action_button_left_rect(row: [f32; 4]) -> [f32; 4] {
    let w = ((row[2] - 18.0) * 0.5).max(30.0);
    [row[0] + 6.0, row[1] + 2.0, w, row[3] - 4.0]
}

fn action_button_right_rect(row: [f32; 4]) -> [f32; 4] {
    let w = ((row[2] - 18.0) * 0.5).max(30.0);
    [row[0] + row[2] - w - 6.0, row[1] + 2.0, w, row[3] - 4.0]
}

fn shortcut_row_rects(row: [f32; 4]) -> ([f32; 4], [f32; 4], [f32; 4], [f32; 4]) {
    let toggle = [row[0] + 4.0, row[1] + 2.0, 26.0, row[3] - 4.0];
    let del = [row[0] + row[2] - 20.0, row[1] + 2.0, 16.0, row[3] - 4.0];
    let key_w = 58.0_f32.min((row[2] * 0.25).max(40.0));
    let key_pill = [del[0] - key_w - 4.0, row[1] + 2.0, key_w, row[3] - 4.0];
    let cmd_x = toggle[0] + toggle[2] + 4.0;
    let cmd_w = (key_pill[0] - cmd_x - 4.0).max(20.0);
    let cmd_box = [cmd_x, row[1] + 2.0, cmd_w, row[3] - 4.0];
    (toggle, cmd_box, key_pill, del)
}

fn slider_track_rect(row: [f32; 4]) -> [f32; 4] {
    let w = (row[2] * 0.42).clamp(60.0, 140.0);
    [row[0] + row[2] - w - 32.0, row[1] + 7.0, w, 6.0]
}

fn snap_slider(mouse_x: f32, track: [f32; 4], min: f64, max: f64, step: f64) -> f64 {
    let t = if track[2] > 0.0 {
        f64::from(((mouse_x - track[0]) / track[2]).clamp(0.0, 1.0))
    } else {
        0.0
    };
    let raw = min + t * (max - min);
    let snapped = if step > 0.0 {
        ((raw - min) / step).round() * step + min
    } else {
        raw
    };
    (snapped.clamp(min, max) * 1000.0).round() / 1000.0
}

fn max_scroll(layout: &GuiLayout, ui: &ClickGuiState, shortcuts: &KeyShortcutsState) -> f32 {
    let items = filter_modules(ui.selected_category, &ui.search);
    let total_h: f32 = items
        .iter()
        .map(|m| card_height(m, ui.expanded_module == Some(m.id), shortcuts) + CARD_GAP)
        .sum();
    (total_h - layout.content[3]).max(0.0)
}

fn apply_keybind(
    target: KeybindTarget,
    raw_key: &str,
    cfg: &mut FeetConfig,
    loadout: &mut LoadoutKeybindsState,
    shortcuts: &mut KeyShortcutsState,
) -> UiAction {
    let norm = if is_unbound_key(raw_key) {
        String::new()
    } else {
        raw_key.trim().to_ascii_lowercase()
    };
    match target {
        KeybindTarget::Setting {
            module_id,
            setting_key,
            default_enabled,
        } => {
            cfg.set_setting_preserving_default(
                module_id,
                default_enabled,
                setting_key,
                SettingValue::Text(norm.clone()),
            );
            if let Some(mapping_id) = registered_mapping_for_setting(module_id, setting_key) {
                UiAction::DirtyConfigAndSyncKeybind {
                    mapping_id,
                    key: norm,
                }
            } else {
                UiAction::DirtyConfig
            }
        }
        KeybindTarget::LoadoutPrev => {
            if loadout.set_prev_key(&norm) {
                UiAction::DirtyKeybinds
            } else {
                UiAction::None
            }
        }
        KeybindTarget::LoadoutNext => {
            if loadout.set_next_key(&norm) {
                UiAction::DirtyKeybinds
            } else {
                UiAction::None
            }
        }
        KeybindTarget::LoadoutSlot(idx) => {
            if loadout.set_slot_key(idx, &norm) {
                UiAction::DirtyKeybinds
            } else {
                UiAction::None
            }
        }
        KeybindTarget::Shortcut(idx) => {
            if shortcuts.set_entry_key(idx, &norm) {
                UiAction::DirtyKeybinds
            } else {
                UiAction::None
            }
        }
    }
}

pub fn finish_editing_shortcut_cmd(
    ui: &mut ClickGuiState,
    shortcuts: &mut KeyShortcutsState,
) -> bool {
    let Some(idx) = ui.editing_shortcut_cmd.take() else {
        return false;
    };
    shortcuts.normalize_entry_command(idx)
}

fn loadout_row_info(extra_idx: usize) -> Option<(&'static str, KeybindTarget)> {
    match extra_idx {
        0 => Some(("Previous Page", KeybindTarget::LoadoutPrev)),
        1 => Some(("Next Page", KeybindTarget::LoadoutNext)),
        2 => Some(("Slot 1 Key", KeybindTarget::LoadoutSlot(0))),
        3 => Some(("Slot 2 Key", KeybindTarget::LoadoutSlot(1))),
        4 => Some(("Slot 3 Key", KeybindTarget::LoadoutSlot(2))),
        5 => Some(("Slot 4 Key", KeybindTarget::LoadoutSlot(3))),
        6 => Some(("Slot 5 Key", KeybindTarget::LoadoutSlot(4))),
        7 => Some(("Slot 6 Key", KeybindTarget::LoadoutSlot(5))),
        8 => Some(("Slot 7 Key", KeybindTarget::LoadoutSlot(6))),
        9 => Some(("Slot 8 Key", KeybindTarget::LoadoutSlot(7))),
        10 => Some(("Slot 9 Key", KeybindTarget::LoadoutSlot(8))),
        11 => Some(("Slot 10 Key", KeybindTarget::LoadoutSlot(9))),
        12 => Some(("Slot 11 Key", KeybindTarget::LoadoutSlot(10))),
        13 => Some(("Slot 12 Key", KeybindTarget::LoadoutSlot(11))),
        _ => None,
    }
}

fn loadout_key_for_extra(loadout: &LoadoutKeybindsState, extra_idx: usize) -> &str {
    match extra_idx {
        0 => loadout.config.previous_page.as_str(),
        1 => loadout.config.next_page.as_str(),
        n if (2..14).contains(&n) => loadout.config.slots[n - 2].as_str(),
        _ => "",
    }
}

pub fn on_mouse_down(
    screen: [f32; 2],
    mouse: [f32; 2],
    button: i32,
    cfg: &mut FeetConfig,
    loadout: &mut LoadoutKeybindsState,
    shortcuts: &mut KeyShortcutsState,
    ui: &mut ClickGuiState,
) -> UiAction {
    if let Some(target) = ui.listening_keybind.take() {
        if button == 1 {
            return apply_keybind(target, "", cfg, loadout, shortcuts);
        }
        if button >= 2
            && let Some(key_name) = mouse_button_to_key_name(button)
        {
            return apply_keybind(target, &key_name, cfg, loadout, shortcuts);
        }
        return UiAction::None;
    }

    if button != 0 && button != 1 {
        return UiAction::None;
    }

    let layout = GuiLayout::compute(screen);

    if button == 0 {
        if point_in_rect(mouse, layout.close_btn) {
            ui.dragging_slider = None;
            ui.listening_keybind = None;
            let _ = finish_editing_shortcut_cmd(ui, shortcuts);
            return UiAction::CloseScreen;
        }
        if point_in_rect(mouse, layout.edit_hud_btn) {
            ui.dragging_slider = None;
            ui.listening_keybind = None;
            let _ = finish_editing_shortcut_cmd(ui, shortcuts);
            return UiAction::SwitchToHudEditor;
        }

        if point_in_rect(mouse, layout.search_box) {
            let _ = finish_editing_shortcut_cmd(ui, shortcuts);
            ui.search_focused = true;
            return UiAction::None;
        }
        ui.search_focused = false;

        for (idx, cat) in Category::ALL_TABS.iter().enumerate() {
            if point_in_rect(mouse, layout.category_rect(idx)) {
                let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                ui.selected_category = *cat;
                ui.scroll = 0.0;
                return UiAction::None;
            }
        }
    }

    if !point_in_rect(mouse, layout.content) {
        if button == 0 && finish_editing_shortcut_cmd(ui, shortcuts) {
            return UiAction::DirtyKeybinds;
        }
        return UiAction::None;
    }

    let items = filter_modules(ui.selected_category, &ui.search);
    let mut y = layout.content[1] - ui.scroll;
    for module in items {
        let expanded = ui.expanded_module == Some(module.id);
        let h = card_height(module, expanded, shortcuts);
        let card = [layout.content[0], y, layout.content[2], h];
        y += h + CARD_GAP;

        if button == 0 {
            if point_in_rect(mouse, toggle_rect(card)) {
                let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                let cur = cfg.module_enabled(module.id, module.default_enabled);
                cfg.set_module_enabled(module.id, !cur);
                return UiAction::DirtyConfig;
            }
            if point_in_rect(mouse, expand_rect(card)) {
                let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                ui.expanded_module = if expanded { None } else { Some(module.id) };
                return UiAction::None;
            }
        }

        if !expanded {
            continue;
        }

        for (r_idx, setting) in module.settings.iter().enumerate() {
            let row = setting_row_rect(card, r_idx);
            if !point_in_rect(mouse, row) {
                continue;
            }
            if button == 1 {
                if matches!(setting.kind, SettingKind::Keybind { .. })
                    && point_in_rect(mouse, keybind_pill_rect(row))
                {
                    let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                    return apply_keybind(
                        KeybindTarget::Setting {
                            module_id: module.id,
                            setting_key: setting.key,
                            default_enabled: module.default_enabled,
                        },
                        "",
                        cfg,
                        loadout,
                        shortcuts,
                    );
                }
                return UiAction::None;
            }
            let _ = finish_editing_shortcut_cmd(ui, shortcuts);
            match setting.kind {
                SettingKind::Toggle { default } => {
                    let cur = cfg.setting_bool(module.id, setting.key, default);
                    cfg.set_setting_preserving_default(
                        module.id,
                        module.default_enabled,
                        setting.key,
                        SettingValue::Bool(!cur),
                    );
                    return UiAction::DirtyConfig;
                }
                SettingKind::Choice { options, default } => {
                    if !options.is_empty() {
                        let cur = cfg.setting_choice(module.id, setting.key, options.len(), default);
                        let next = (cur + 1) % options.len();
                        cfg.set_setting_preserving_default(
                            module.id,
                            module.default_enabled,
                            setting.key,
                            SettingValue::Choice(next),
                        );
                        return UiAction::DirtyConfig;
                    }
                }
                SettingKind::Slider {
                    min,
                    max,
                    step,
                    default: _,
                } => {
                    let track = slider_track_rect(row);
                    let hit_track = [track[0] - 4.0, row[1], track[2] + 8.0, row[3]];
                    if point_in_rect(mouse, hit_track) {
                        let val = snap_slider(mouse[0], track, min, max, step);
                        cfg.set_setting_preserving_default(
                            module.id,
                            module.default_enabled,
                            setting.key,
                            SettingValue::Number(val),
                        );
                        ui.dragging_slider = Some((module.id, setting.key));
                        return UiAction::DirtyConfig;
                    }
                }
                SettingKind::Keybind { .. } => {
                    ui.listening_keybind = Some(KeybindTarget::Setting {
                        module_id: module.id,
                        setting_key: setting.key,
                        default_enabled: module.default_enabled,
                    });
                    return UiAction::None;
                }
            }
        }

        let base_row = module.settings.len();
        if module.id == "loadout_keybinds" {
            for extra_idx in 0..LOADOUT_EXTRA_ROWS {
                let row = setting_row_rect(card, base_row + extra_idx);
                if !point_in_rect(mouse, row) {
                    continue;
                }
                if let Some((_, target)) = loadout_row_info(extra_idx) {
                    if button == 1 {
                        if point_in_rect(mouse, keybind_pill_rect(row)) {
                            let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                            return apply_keybind(target, "", cfg, loadout, shortcuts);
                        }
                        return UiAction::None;
                    }
                    let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                    ui.listening_keybind = Some(target);
                    return UiAction::None;
                }
                if extra_idx == LOADOUT_EXTRA_ROWS - 1 && button == 0 {
                    let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                    loadout.reset_defaults();
                    return UiAction::DirtyKeybinds;
                }
            }
        } else if module.id == "key_shortcuts" {
            let entry_count = shortcuts.entries.len();
            for entry_idx in 0..entry_count {
                let row = setting_row_rect(card, base_row + entry_idx);
                if !point_in_rect(mouse, row) {
                    continue;
                }
                let (toggle_btn, cmd_box, key_pill, del_btn) = shortcut_row_rects(row);
                if button == 1 {
                    if point_in_rect(mouse, key_pill) {
                        let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                        return apply_keybind(
                            KeybindTarget::Shortcut(entry_idx),
                            "",
                            cfg,
                            loadout,
                            shortcuts,
                        );
                    }
                    return UiAction::None;
                }
                if point_in_rect(mouse, cmd_box) {
                    if ui.editing_shortcut_cmd != Some(entry_idx) {
                        let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                        ui.editing_shortcut_cmd = Some(entry_idx);
                    }
                    return UiAction::None;
                }
                let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                if point_in_rect(mouse, toggle_btn) {
                    shortcuts.toggle_entry(entry_idx);
                    return UiAction::DirtyKeybinds;
                }
                if point_in_rect(mouse, key_pill) {
                    ui.listening_keybind = Some(KeybindTarget::Shortcut(entry_idx));
                    return UiAction::None;
                }
                if point_in_rect(mouse, del_btn) {
                    shortcuts.remove_entry(entry_idx);
                    let max = max_scroll(&layout, ui, shortcuts);
                    ui.scroll = ui.scroll.clamp(0.0, max);
                    return UiAction::DirtyKeybinds;
                }
                return UiAction::None;
            }
            let action_row = setting_row_rect(card, base_row + entry_count);
            if button == 0 && point_in_rect(mouse, action_row) {
                let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                if point_in_rect(mouse, action_button_left_rect(action_row)) {
                    let new_idx = shortcuts.add_empty_entry();
                    ui.editing_shortcut_cmd = Some(new_idx);
                    return UiAction::DirtyKeybinds;
                }
                if point_in_rect(mouse, action_button_right_rect(action_row)) {
                    shortcuts.reset_defaults();
                    let max = max_scroll(&layout, ui, shortcuts);
                    ui.scroll = ui.scroll.clamp(0.0, max);
                    return UiAction::DirtyKeybinds;
                }
            }
        } else if module.id == "pack_disabler" {
            let row = setting_row_rect(card, base_row);
            if button == 0 && point_in_rect(mouse, row) {
                let _ = finish_editing_shortcut_cmd(ui, shortcuts);
                return UiAction::OpenPackDisabler;
            }
        }
    }

    if button == 0 && finish_editing_shortcut_cmd(ui, shortcuts) {
        return UiAction::DirtyKeybinds;
    }
    UiAction::None
}

pub fn on_mouse_drag(
    screen: [f32; 2],
    mouse: [f32; 2],
    button: i32,
    cfg: &mut FeetConfig,
    shortcuts: &KeyShortcutsState,
    ui: &ClickGuiState,
) -> bool {
    if button != 0 {
        return false;
    }
    let Some((mod_id, key)) = ui.dragging_slider else {
        return false;
    };
    let layout = GuiLayout::compute(screen);
    let items = filter_modules(ui.selected_category, &ui.search);
    let mut y = layout.content[1] - ui.scroll;
    for module in items {
        let expanded = ui.expanded_module == Some(module.id);
        let h = card_height(module, expanded, shortcuts);
        let card = [layout.content[0], y, layout.content[2], h];
        y += h + CARD_GAP;
        if module.id != mod_id || !expanded {
            continue;
        }
        for (r_idx, setting) in module.settings.iter().enumerate() {
            if setting.key != key {
                continue;
            }
            if let SettingKind::Slider { min, max, step, .. } = setting.kind {
                let row = setting_row_rect(card, r_idx);
                let track = slider_track_rect(row);
                let val = snap_slider(mouse[0], track, min, max, step);
                cfg.set_setting_preserving_default(
                    module.id,
                    module.default_enabled,
                    setting.key,
                    SettingValue::Number(val),
                );
                return true;
            }
        }
    }
    false
}

pub fn on_mouse_up(ui: &mut ClickGuiState) {
    ui.dragging_slider = None;
}

pub fn on_scroll(
    screen: [f32; 2],
    delta_y: f64,
    shortcuts: &KeyShortcutsState,
    ui: &mut ClickGuiState,
) {
    let layout = GuiLayout::compute(screen);
    let max = max_scroll(&layout, ui, shortcuts);
    let next = ui.scroll - (delta_y as f32) * 18.0;
    ui.scroll = next.clamp(0.0, max);
}

pub fn on_char(
    c: char,
    shortcuts: &mut KeyShortcutsState,
    ui: &mut ClickGuiState,
) -> Option<UiAction> {
    if ui.listening_keybind.is_some() {
        return Some(UiAction::None);
    }
    if let Some(idx) = ui.editing_shortcut_cmd {
        if c.is_control() {
            return Some(UiAction::None);
        }
        if let Some(entry) = shortcuts.entries.get_mut(idx) {
            if entry.command.chars().count() < MAX_SHORTCUT_CMD_CHARS {
                entry.command.push(c);
                shortcuts.dirty = true;
                return Some(UiAction::DirtyKeybinds);
            }
            return Some(UiAction::None);
        }
        ui.editing_shortcut_cmd = None;
        return Some(UiAction::None);
    }
    if !ui.search_focused || c.is_control() {
        return None;
    }
    if ui.search.chars().count() < MAX_SEARCH_CHARS {
        ui.search.push(c);
        ui.scroll = 0.0;
    }
    Some(UiAction::None)
}

pub fn on_key(
    key: &str,
    cfg: &mut FeetConfig,
    loadout: &mut LoadoutKeybindsState,
    shortcuts: &mut KeyShortcutsState,
    ui: &mut ClickGuiState,
) -> Option<UiAction> {
    if let Some(target) = ui.listening_keybind.take() {
        if key == "key.keyboard.escape" {
            return Some(UiAction::None);
        }
        if key == "key.keyboard.backspace" || key == "key.keyboard.delete" {
            return Some(apply_keybind(target, "", cfg, loadout, shortcuts));
        }
        if !is_unbound_key(key) {
            return Some(apply_keybind(target, key, cfg, loadout, shortcuts));
        }
        return Some(UiAction::None);
    }
    if let Some(idx) = ui.editing_shortcut_cmd {
        return match key {
            "key.keyboard.backspace" => {
                if let Some(entry) = shortcuts.entries.get_mut(idx) {
                    entry.command.pop();
                    shortcuts.dirty = true;
                    Some(UiAction::DirtyKeybinds)
                } else {
                    ui.editing_shortcut_cmd = None;
                    Some(UiAction::None)
                }
            }
            "key.keyboard.escape" | "key.keyboard.enter" | "key.keyboard.kp.enter" => {
                if finish_editing_shortcut_cmd(ui, shortcuts) {
                    Some(UiAction::DirtyKeybinds)
                } else {
                    Some(UiAction::None)
                }
            }
            _ => Some(UiAction::None),
        };
    }
    if !ui.search_focused {
        return None;
    }
    match key {
        "key.keyboard.backspace" => {
            ui.search.pop();
            ui.scroll = 0.0;
            Some(UiAction::None)
        }
        "key.keyboard.escape" | "key.keyboard.enter" | "key.keyboard.kp.enter" => {
            ui.search_focused = false;
            Some(UiAction::None)
        }
        _ => Some(UiAction::None),
    }
}

fn draw_keybind_pill(
    draw: &mut dyn DrawContext,
    pill: [f32; 4],
    key: &str,
    listening: bool,
    accent: u32,
) {
    let label = if listening {
        "Press key...".to_owned()
    } else {
        display_key_label(key)
    };
    let bg = if listening { 0xFF33_284F } else { 0xFF28_2C3F };
    let border = if listening {
        0xFFFF_D166
    } else if is_unbound_key(key) {
        0xFF3A_3F54
    } else {
        accent
    };
    let text_color = if listening {
        0xFFFF_D166
    } else if is_unbound_key(key) {
        0xFF8C_92AB
    } else {
        0xFFFF_FFFF
    };
    draw.fill(pill, bg);
    draw_border(draw, pill, border);
    let shown = trim_text_to_width(draw, &label, (pill[2] - 6.0).max(8.0), false);
    let tw = draw.text_width(&shown);
    draw.text(
        &shown,
        [
            pill[0] + (pill[2] - tw) * 0.5,
            pill[1] + (pill[3] - LINE_HEIGHT) * 0.5,
        ],
        text_color,
        false,
    );
}

fn trim_text_to_width(draw: &mut dyn DrawContext, text: &str, max_w: f32, keep_tail: bool) -> String {
    if draw.text_width(text) <= max_w {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    if keep_tail {
        let mut start = 0;
        while start < chars.len() {
            let candidate: String = chars[start..].iter().collect();
            if draw.text_width(&candidate) <= max_w {
                return candidate;
            }
            start += 1;
        }
        String::new()
    } else {
        let mut end = chars.len();
        while end > 0 {
            let mut candidate: String = chars[..end].iter().collect();
            candidate.push_str("..");
            if draw.text_width(&candidate) <= max_w {
                return candidate;
            }
            end -= 1;
        }
        String::new()
    }
}

pub fn render_click_gui(
    draw: &mut dyn DrawContext,
    cfg: &FeetConfig,
    loadout: &LoadoutKeybindsState,
    shortcuts: &KeyShortcutsState,
    ui: &ClickGuiState,
    mouse: [f32; 2],
) {
    let screen = draw.size();
    let layout = GuiLayout::compute(screen);
    let accent = accent_color(cfg);

    draw.fill([0.0, 0.0, screen[0], screen[1]], 0x7700_0000);
    draw.fill(layout.panel, 0xEE14_161F);
    draw_border(draw, layout.panel, 0xFF2D_3142);

    draw.fill(layout.header, 0xFF1B_1E2B);
    draw.fill(
        [layout.header[0], layout.header[1] + layout.header[3] - 1.0, layout.header[2], 1.0],
        0xFF2D_3142,
    );
    let title = format!("Feet {MOD_VERSION}");
    draw.text(&title, [layout.header[0] + 10.0, layout.header[1] + 10.0], accent, true);

    let search_border = if ui.search_focused { accent } else { 0xFF3A_3F54 };
    draw.fill(layout.search_box, 0xFF10_121A);
    draw_border(draw, layout.search_box, search_border);
    let (search_text, search_color) = if ui.search.is_empty() {
        ("Search modules...", 0xFF7B_8199)
    } else {
        (ui.search.as_str(), 0xFFE6_E9F2)
    };
    draw.text(
        search_text,
        [layout.search_box[0] + 5.0, layout.search_box[1] + 5.0],
        search_color,
        false,
    );

    let edit_hover = point_in_rect(mouse, layout.edit_hud_btn);
    draw.fill(
        layout.edit_hud_btn,
        if edit_hover { accent } else { 0xFF26_2A3B },
    );
    draw_border(draw, layout.edit_hud_btn, if edit_hover { 0xFFFF_FFFF } else { 0xFF3A_3F54 });
    let edit_label = "Edit HUD";
    let ew = draw.text_width(edit_label);
    draw.text(
        edit_label,
        [
            layout.edit_hud_btn[0] + (layout.edit_hud_btn[2] - ew) * 0.5,
            layout.edit_hud_btn[1] + (layout.edit_hud_btn[3] - LINE_HEIGHT) * 0.5,
        ],
        0xFFFF_FFFF,
        true,
    );

    let close_hover = point_in_rect(mouse, layout.close_btn);
    draw.fill(
        layout.close_btn,
        if close_hover { 0xFFDC_2626 } else { 0xFF26_2A3B },
    );
    let xw = draw.text_width("X");
    draw.text(
        "X",
        [
            layout.close_btn[0] + (layout.close_btn[2] - xw) * 0.5,
            layout.close_btn[1] + (layout.close_btn[3] - LINE_HEIGHT) * 0.5,
        ],
        0xFFFF_FFFF,
        true,
    );

    draw.fill(layout.sidebar, 0xFF17_1924);
    draw.fill(
        [layout.sidebar[0] + layout.sidebar[2], layout.sidebar[1], 1.0, layout.sidebar[3]],
        0xFF2D_3142,
    );
    for (idx, cat) in Category::ALL_TABS.iter().enumerate() {
        let r = layout.category_rect(idx);
        let selected = ui.selected_category == *cat;
        let hover = point_in_rect(mouse, r);
        if selected {
            draw.fill(r, 0xFF25_2A3D);
            draw.fill([r[0], r[1], 2.5, r[3]], accent);
        } else if hover {
            draw.fill(r, 0xFF1E_2230);
        }
        draw.text(
            cat.label(),
            [r[0] + 8.0, r[1] + (r[3] - LINE_HEIGHT) * 0.5],
            if selected { 0xFFFF_FFFF } else { 0xFFA6_ACCD },
            true,
        );
    }

    let clipped = draw.push_clip(layout.content).is_ok();
    let items = filter_modules(ui.selected_category, &ui.search);
    if items.is_empty() {
        draw.text(
            "No modules match this filter.",
            [layout.content[0] + 8.0, layout.content[1] + 10.0],
            0xFF7B_8199,
            false,
        );
    }
    let mut y = layout.content[1] - ui.scroll;
    for module in items {
        let expanded = ui.expanded_module == Some(module.id);
        let h = card_height(module, expanded, shortcuts);
        let card = [layout.content[0], y, layout.content[2], h];
        y += h + CARD_GAP;

        let enabled = cfg.module_enabled(module.id, module.default_enabled);
        draw.fill(card, 0xFF1D_2030);
        draw_border(draw, card, if expanded { accent } else { 0xFF2F_3447 });

        let arrow = if expanded { "v " } else { "> " };
        draw.text(
            &format!("{arrow}{}", module.name),
            [card[0] + 8.0, card[1] + (CARD_HEADER_H - LINE_HEIGHT) * 0.5],
            if enabled { 0xFFFF_FFFF } else { 0xFFA6_ACCD },
            true,
        );

        draw_switch(draw, toggle_rect(card), enabled, accent);

        if expanded {
            for (r_idx, setting) in module.settings.iter().enumerate() {
                let row = setting_row_rect(card, r_idx);
                draw.fill(row, 0xFF16_1824);
                draw.text(
                    setting.label,
                    [row[0] + 6.0, row[1] + (row[3] - LINE_HEIGHT) * 0.5],
                    0xFFD8_DEE9,
                    false,
                );
                match setting.kind {
                    SettingKind::Toggle { default } => {
                        let on = cfg.setting_bool(module.id, setting.key, default);
                        draw_switch(draw, [row[0] + row[2] - 32.0, row[1] + 3.0, 26.0, 14.0], on, accent);
                    }
                    SettingKind::Slider {
                        min,
                        max,
                        step: _,
                        default,
                    } => {
                        let val = cfg.setting_number(module.id, setting.key, min, max, default);
                        let track = slider_track_rect(row);
                        let frac = if max > min {
                            ((val - min) / (max - min)).clamp(0.0, 1.0) as f32
                        } else {
                            0.0
                        };
                        draw.fill(track, 0xFF33_384F);
                        draw.fill([track[0], track[1], track[2] * frac, track[3]], accent);
                        let knob_x = track[0] + track[2] * frac - 2.0;
                        draw.fill([knob_x, track[1] - 2.0, 4.0, track[3] + 4.0], 0xFFFF_FFFF);
                        let val_text = format!("{val:.1}");
                        draw.text(
                            &val_text,
                            [track[0] + track[2] + 6.0, row[1] + (row[3] - LINE_HEIGHT) * 0.5],
                            0xFFFF_FFFF,
                            false,
                        );
                    }
                    SettingKind::Choice { options, default } => {
                        let idx = cfg.setting_choice(module.id, setting.key, options.len(), default);
                        let opt = options.get(idx).copied().unwrap_or("-");
                        let pill_w = (draw.text_width(opt) + 14.0).max(52.0);
                        let pill = [row[0] + row[2] - pill_w - 6.0, row[1] + 2.0, pill_w, row[3] - 4.0];
                        draw.fill(pill, 0xFF28_2C3F);
                        draw_border(draw, pill, accent);
                        let ow = draw.text_width(opt);
                        draw.text(
                            opt,
                            [pill[0] + (pill[2] - ow) * 0.5, pill[1] + (pill[3] - LINE_HEIGHT) * 0.5],
                            0xFFFF_FFFF,
                            false,
                        );
                    }
                    SettingKind::Keybind { default } => {
                        let val = cfg.setting_text(module.id, setting.key, default);
                        let target = KeybindTarget::Setting {
                            module_id: module.id,
                            setting_key: setting.key,
                            default_enabled: module.default_enabled,
                        };
                        let listening = ui.listening_keybind == Some(target);
                        draw_keybind_pill(draw, keybind_pill_rect(row), &val, listening, accent);
                    }
                }
            }

            let base_row = module.settings.len();
            if module.id == "loadout_keybinds" {
                for extra_idx in 0..LOADOUT_EXTRA_ROWS {
                    let row = setting_row_rect(card, base_row + extra_idx);
                    draw.fill(row, 0xFF16_1824);
                    if let Some((label, target)) = loadout_row_info(extra_idx) {
                        draw.text(
                            label,
                            [row[0] + 6.0, row[1] + (row[3] - LINE_HEIGHT) * 0.5],
                            0xFFD8_DEE9,
                            false,
                        );
                        let key = loadout_key_for_extra(loadout, extra_idx);
                        let listening = ui.listening_keybind == Some(target);
                        draw_keybind_pill(draw, keybind_pill_rect(row), key, listening, accent);
                    } else {
                        let btn = [row[0] + 6.0, row[1] + 2.0, (row[2] - 12.0).max(20.0), row[3] - 4.0];
                        let hover = point_in_rect(mouse, btn);
                        draw.fill(btn, if hover { accent } else { 0xFF26_2A3B });
                        draw_border(draw, btn, if hover { 0xFFFF_FFFF } else { 0xFF3A_3F54 });
                        let lbl = "Reset Loadout Keybinds";
                        let lw = draw.text_width(lbl);
                        draw.text(
                            lbl,
                            [btn[0] + (btn[2] - lw) * 0.5, btn[1] + (btn[3] - LINE_HEIGHT) * 0.5],
                            0xFFFF_FFFF,
                            false,
                        );
                    }
                }
            } else if module.id == "key_shortcuts" {
                for (entry_idx, entry) in shortcuts.entries.iter().enumerate() {
                    let row = setting_row_rect(card, base_row + entry_idx);
                    draw.fill(row, 0xFF16_1824);
                    let (toggle_btn, cmd_box, key_pill, del_btn) = shortcut_row_rects(row);
                    draw.fill(
                        toggle_btn,
                        if entry.enabled { accent } else { 0xFF33_384F },
                    );
                    let tlbl = if entry.enabled { "ON" } else { "OFF" };
                    let tw = draw.text_width(tlbl);
                    draw.text(
                        tlbl,
                        [
                            toggle_btn[0] + (toggle_btn[2] - tw) * 0.5,
                            toggle_btn[1] + (toggle_btn[3] - LINE_HEIGHT) * 0.5,
                        ],
                        0xFFFF_FFFF,
                        false,
                    );

                    let editing = ui.editing_shortcut_cmd == Some(entry_idx);
                    draw.fill(cmd_box, 0xFF10_121A);
                    draw_border(draw, cmd_box, if editing { accent } else { 0xFF3A_3F54 });
                    let (cmd_raw, cmd_color) = if entry.command.is_empty() && !editing {
                        ("/command...", 0xFF7B_8199)
                    } else if editing {
                        (entry.command.as_str(), 0xFFFF_FFFF)
                    } else {
                        (entry.command.as_str(), 0xFFD8_DEE9)
                    };
                    let shown_cmd = trim_text_to_width(
                        draw,
                        cmd_raw,
                        (cmd_box[2] - 8.0).max(8.0),
                        editing,
                    );
                    draw.text(
                        &shown_cmd,
                        [cmd_box[0] + 4.0, cmd_box[1] + (cmd_box[3] - LINE_HEIGHT) * 0.5],
                        cmd_color,
                        false,
                    );

                    let listening = ui.listening_keybind == Some(KeybindTarget::Shortcut(entry_idx));
                    draw_keybind_pill(draw, key_pill, &entry.key, listening, accent);

                    let del_hover = point_in_rect(mouse, del_btn);
                    draw.fill(del_btn, if del_hover { 0xFFDC_2626 } else { 0xFF26_2A3B });
                    let xw = draw.text_width("X");
                    draw.text(
                        "X",
                        [
                            del_btn[0] + (del_btn[2] - xw) * 0.5,
                            del_btn[1] + (del_btn[3] - LINE_HEIGHT) * 0.5,
                        ],
                        0xFFFF_FFFF,
                        false,
                    );
                }

                let action_row = setting_row_rect(card, base_row + shortcuts.entries.len());
                draw.fill(action_row, 0xFF16_1824);
                let add_btn = action_button_left_rect(action_row);
                let add_hover = point_in_rect(mouse, add_btn);
                draw.fill(add_btn, if add_hover { accent } else { 0xFF26_2A3B });
                draw_border(draw, add_btn, if add_hover { 0xFFFF_FFFF } else { 0xFF3A_3F54 });
                let add_lbl = "+ Add Shortcut";
                let aw = draw.text_width(add_lbl);
                draw.text(
                    add_lbl,
                    [
                        add_btn[0] + (add_btn[2] - aw) * 0.5,
                        add_btn[1] + (add_btn[3] - LINE_HEIGHT) * 0.5,
                    ],
                    0xFFFF_FFFF,
                    false,
                );

                let reset_btn = action_button_right_rect(action_row);
                let reset_hover = point_in_rect(mouse, reset_btn);
                draw.fill(reset_btn, if reset_hover { accent } else { 0xFF26_2A3B });
                draw_border(draw, reset_btn, if reset_hover { 0xFFFF_FFFF } else { 0xFF3A_3F54 });
                let reset_lbl = "Reset Defaults";
                let rw = draw.text_width(reset_lbl);
                draw.text(
                    reset_lbl,
                    [
                        reset_btn[0] + (reset_btn[2] - rw) * 0.5,
                        reset_btn[1] + (reset_btn[3] - LINE_HEIGHT) * 0.5,
                    ],
                    0xFFFF_FFFF,
                    false,
                );
            } else if module.id == "pack_disabler" {
                let row = setting_row_rect(card, base_row);
                draw.fill(row, 0xFF16_1824);
                let btn = [
                    row[0] + 6.0,
                    row[1] + 2.0,
                    (row[2] - 12.0).max(20.0),
                    row[3] - 4.0,
                ];
                let hover = point_in_rect(mouse, btn);
                draw.fill(btn, if hover { accent } else { 0xFF26_2A3B });
                draw_border(draw, btn, if hover { 0xFFFF_FFFF } else { 0xFF3A_3F54 });
                let lbl = "Open Whitelist & Replacements Editor";
                let lw = draw.text_width(lbl);
                draw.text(
                    lbl,
                    [
                        btn[0] + (btn[2] - lw) * 0.5,
                        btn[1] + (btn[3] - LINE_HEIGHT) * 0.5,
                    ],
                    0xFFFF_FFFF,
                    false,
                );
            }
        }
    }
    if clipped {
        let _ = draw.pop_clip();
    }
}

fn draw_switch(draw: &mut dyn DrawContext, rect: [f32; 4], on: bool, accent: u32) {
    draw.fill(rect, if on { accent } else { 0xFF33_384F });
    let knob = if on {
        [rect[0] + rect[2] - 12.0, rect[1] + 2.0, 10.0, rect[3] - 4.0]
    } else {
        [rect[0] + 2.0, rect[1] + 2.0, 10.0, rect[3] - 4.0]
    };
    draw.fill(knob, 0xFFFF_FFFF);
}

fn draw_border(draw: &mut dyn DrawContext, rect: [f32; 4], color: u32) {
    let [x, y, w, h] = rect;
    draw.fill([x, y, w, 1.0], color);
    draw.fill([x, y + h - 1.0, w, 1.0], color);
    draw.fill([x, y, 1.0, h], color);
    draw.fill([x + w - 1.0, y, 1.0, h], color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filter_modules_by_category_and_search() {
        assert_eq!(MODULES.len(), 46);
        assert!(!Category::ALL_TABS.iter().any(|c| c.label() == "All"));
        assert_eq!(filter_modules(Category::Ui, "").len(), 1);
        assert_eq!(filter_modules(Category::SkyBlock, "").len(), 19);
        assert_eq!(filter_modules(Category::Dungeon, "").len(), 2);
        assert_eq!(filter_modules(Category::Render, "").len(), 9);
        assert_eq!(filter_modules(Category::Kuudra, "").len(), 9);
        assert_eq!(filter_modules(Category::Rift, "").len(), 6);
        assert_eq!(filter_modules(Category::SkyBlock, "accent").len(), 1);
        assert_eq!(filter_modules(Category::Ui, "ragnarock").len(), 1);
        assert_eq!(filter_modules(Category::Render, "nonexistent").len(), 0);
    }

    #[test]
    fn click_gui_buttons_toggles_accordion_and_slider() {
        let screen = [640.0, 360.0];
        let layout = GuiLayout::compute(screen);
        let mut cfg = FeetConfig::default();
        let mut loadout = LoadoutKeybindsState::default();
        let mut shortcuts = KeyShortcutsState::default();
        let mut ui = ClickGuiState {
            selected_category: Category::Ui,
            ..ClickGuiState::default()
        };

        let edit = layout.edit_hud_btn;
        assert_eq!(
            on_mouse_down(
                screen,
                [edit[0] + 5.0, edit[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::SwitchToHudEditor
        );

        let close = layout.close_btn;
        assert_eq!(
            on_mouse_down(
                screen,
                [close[0] + 5.0, close[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::CloseScreen
        );

        let card = [layout.content[0], layout.content[1], layout.content[2], CARD_HEADER_H];
        assert_eq!(ui.expanded_module, None);
        assert_eq!(
            on_mouse_down(
                screen,
                [card[0] + 15.0, card[1] + 10.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::None
        );
        assert_eq!(ui.expanded_module, Some("click_gui"));

        let sw = toggle_rect(card);
        assert_eq!(
            on_mouse_down(
                screen,
                [sw[0] + 4.0, sw[1] + 4.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::DirtyConfig
        );
        assert!(!cfg.module_enabled("click_gui", true));

        let row0 = setting_row_rect(card, 0);
        assert_eq!(
            on_mouse_down(
                screen,
                [row0[0] + 10.0, row0[1] + 8.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::DirtyConfig
        );
        assert!(!cfg.setting_bool("click_gui", "banner_hud", true));

        let row1 = setting_row_rect(card, 1);
        let track = slider_track_rect(row1);
        assert_eq!(
            on_mouse_down(
                screen,
                [track[0] + track[2], track[1] + 3.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::DirtyConfig
        );
        assert!((cfg.setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0) - 2.0).abs() < 1e-6);
        assert!(on_mouse_drag(
            screen,
            [track[0], track[1] + 3.0],
            0,
            &mut cfg,
            &shortcuts,
            &ui
        ));
        assert!((cfg.setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0) - 0.5).abs() < 1e-6);
        on_mouse_up(&mut ui);
        assert_eq!(ui.dragging_slider, None);

        let row2 = setting_row_rect(card, 2);
        assert_eq!(
            on_mouse_down(
                screen,
                [row2[0] + 10.0, row2[1] + 8.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::DirtyConfig
        );
        assert_eq!(cfg.setting_choice("click_gui", "theme_accent", 4, 0), 1);

        let row3 = setting_row_rect(card, 3);
        let pill = keybind_pill_rect(row3);
        assert_eq!(
            on_mouse_down(
                screen,
                [pill[0] + 5.0, pill[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::None
        );
        assert_eq!(
            ui.listening_keybind,
            Some(KeybindTarget::Setting {
                module_id: "click_gui",
                setting_key: "open_gui_key",
                default_enabled: true,
            })
        );
        assert_eq!(
            on_key("key.keyboard.escape", &mut cfg, &mut loadout, &mut shortcuts, &mut ui),
            Some(UiAction::None)
        );
        assert_eq!(ui.listening_keybind, None);
        assert_eq!(
            cfg.setting_text("click_gui", "open_gui_key", "key.keyboard.right.shift"),
            "key.keyboard.right.shift"
        );

        assert_eq!(
            on_mouse_down(
                screen,
                [pill[0] + 5.0, pill[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::None
        );
        assert_eq!(
            on_key("key.keyboard.f7", &mut cfg, &mut loadout, &mut shortcuts, &mut ui),
            Some(UiAction::DirtyConfigAndSyncKeybind {
                mapping_id: "open_gui",
                key: "key.keyboard.f7".to_owned(),
            })
        );
        assert_eq!(
            cfg.setting_text("click_gui", "open_gui_key", "key.keyboard.right.shift"),
            "key.keyboard.f7"
        );

        assert_eq!(
            on_mouse_down(
                screen,
                [pill[0] + 5.0, pill[1] + 5.0],
                1,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::DirtyConfigAndSyncKeybind {
                mapping_id: "open_gui",
                key: String::new(),
            }
        );
        assert_eq!(
            cfg.setting_text("click_gui", "open_gui_key", "key.keyboard.right.shift"),
            ""
        );
    }

    #[test]
    fn search_focus_typing_backspace_and_escape() {
        let screen = [640.0, 360.0];
        let layout = GuiLayout::compute(screen);
        let mut cfg = FeetConfig::default();
        let mut loadout = LoadoutKeybindsState::default();
        let mut shortcuts = KeyShortcutsState::default();
        let mut ui = ClickGuiState::default();

        assert_eq!(on_char('a', &mut shortcuts, &mut ui), None);
        let sb = layout.search_box;
        assert_eq!(
            on_mouse_down(
                screen,
                [sb[0] + 4.0, sb[1] + 4.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::None
        );
        assert!(ui.search_focused);
        assert_eq!(on_char('c', &mut shortcuts, &mut ui), Some(UiAction::None));
        assert_eq!(on_char('l', &mut shortcuts, &mut ui), Some(UiAction::None));
        assert_eq!(ui.search, "cl");
        assert_eq!(
            on_key("key.keyboard.backspace", &mut cfg, &mut loadout, &mut shortcuts, &mut ui),
            Some(UiAction::None)
        );
        assert_eq!(ui.search, "c");
        assert_eq!(
            on_key("key.keyboard.escape", &mut cfg, &mut loadout, &mut shortcuts, &mut ui),
            Some(UiAction::None)
        );
        assert!(!ui.search_focused);
        assert_eq!(
            on_key("key.keyboard.escape", &mut cfg, &mut loadout, &mut shortcuts, &mut ui),
            None
        );
    }

    #[test]
    fn inline_loadout_and_shortcut_keybind_editors() {
        let screen = [640.0, 420.0];
        let layout = GuiLayout::compute(screen);
        let mut cfg = FeetConfig::default();
        let mut loadout = LoadoutKeybindsState::default();
        let mut shortcuts = KeyShortcutsState::default();

        let mut ui = ClickGuiState {
            selected_category: Category::SkyBlock,
            search: "loadout keybinds".to_owned(),
            expanded_module: Some("loadout_keybinds"),
            ..ClickGuiState::default()
        };
        let card = [layout.content[0], layout.content[1], layout.content[2], CARD_HEADER_H];
        let prev_row = setting_row_rect(card, 1);
        let prev_pill = keybind_pill_rect(prev_row);
        assert_eq!(
            on_mouse_down(
                screen,
                [prev_pill[0] + 5.0, prev_pill[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::None
        );
        assert_eq!(ui.listening_keybind, Some(KeybindTarget::LoadoutPrev));
        assert_eq!(
            on_mouse_down(
                screen,
                [10.0, 10.0],
                3,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::DirtyKeybinds
        );
        assert_eq!(loadout.config.previous_page, "key.mouse.4");

        let slot1_row = setting_row_rect(card, 3);
        let slot1_pill = keybind_pill_rect(slot1_row);
        assert_eq!(
            on_mouse_down(
                screen,
                [slot1_pill[0] + 5.0, slot1_pill[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut ui
            ),
            UiAction::None
        );
        assert_eq!(
            on_key("key.keyboard.backspace", &mut cfg, &mut loadout, &mut shortcuts, &mut ui),
            Some(UiAction::DirtyKeybinds)
        );
        assert_eq!(loadout.config.slots[0], "");

        let mut sc_ui = ClickGuiState {
            selected_category: Category::SkyBlock,
            search: "key shortcuts".to_owned(),
            expanded_module: Some("key_shortcuts"),
            ..ClickGuiState::default()
        };
        let sc_row0 = setting_row_rect(card, 0);
        let (toggle_btn, cmd_box, key_pill, _) = shortcut_row_rects(sc_row0);
        assert_eq!(
            on_mouse_down(
                screen,
                [toggle_btn[0] + 4.0, toggle_btn[1] + 4.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut sc_ui
            ),
            UiAction::DirtyKeybinds
        );
        assert!(!shortcuts.entries[0].enabled);

        assert_eq!(
            on_mouse_down(
                screen,
                [key_pill[0] + 5.0, key_pill[1] + 5.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut sc_ui
            ),
            UiAction::None
        );
        assert_eq!(
            on_key("key.keyboard.v", &mut cfg, &mut loadout, &mut shortcuts, &mut sc_ui),
            Some(UiAction::DirtyKeybinds)
        );
        assert_eq!(shortcuts.entries[0].key, "key.keyboard.v");

        assert_eq!(
            on_mouse_down(
                screen,
                [cmd_box[0] + 4.0, cmd_box[1] + 4.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut sc_ui
            ),
            UiAction::None
        );
        assert_eq!(sc_ui.editing_shortcut_cmd, Some(0));
        assert_eq!(
            on_char('2', &mut shortcuts, &mut sc_ui),
            Some(UiAction::DirtyKeybinds)
        );
        assert_eq!(shortcuts.entries[0].command, "/loadouts2");
        assert_eq!(
            on_key("key.keyboard.enter", &mut cfg, &mut loadout, &mut shortcuts, &mut sc_ui),
            Some(UiAction::None)
        );
        assert_eq!(sc_ui.editing_shortcut_cmd, None);

        let action_row = setting_row_rect(card, shortcuts.entries.len());
        let add_btn = action_button_left_rect(action_row);
        let before = shortcuts.entries.len();
        assert_eq!(
            on_mouse_down(
                screen,
                [add_btn[0] + 4.0, add_btn[1] + 4.0],
                0,
                &mut cfg,
                &mut loadout,
                &mut shortcuts,
                &mut sc_ui
            ),
            UiAction::DirtyKeybinds
        );
        assert_eq!(shortcuts.entries.len(), before + 1);
        assert_eq!(sc_ui.editing_shortcut_cmd, Some(before));
    }

    #[test]
    fn kuudra_shop_and_slot_locking_key_resolution() {
        let mut cfg = FeetConfig::default();
        assert_eq!(slot_locking_key(&cfg), "key.keyboard.l");
        assert_eq!(protect_item_key(&cfg), "");
        cfg.set_setting_preserving_default(
            "protect_item",
            false,
            "protect_key",
            SettingValue::Text("key.keyboard.p".to_owned()),
        );
        assert!(!cfg.module_enabled("protect_item", false));
        assert_eq!(protect_item_key(&cfg), "key.keyboard.p");
        assert_eq!(kuudra_shop_slot_for_key(&cfg, "key.keyboard.1"), Some(0));
        assert_eq!(kuudra_shop_slot_for_key(&cfg, "key.keyboard.9"), Some(8));
        assert_eq!(kuudra_shop_slot_for_key(&cfg, "key.keyboard.q"), None);

        cfg.set_setting_preserving_default(
            "kuudra_qol",
            false,
            "shop_key_1",
            SettingValue::Text("key.mouse.4".to_owned()),
        );
        cfg.set_setting_preserving_default(
            "kuudra_qol",
            false,
            "shop_key_2",
            SettingValue::Text(String::new()),
        );
        assert!(!cfg.module_enabled("kuudra_qol", false));
        assert_eq!(kuudra_shop_slot_for_key(&cfg, "key.mouse.4"), Some(0));
        assert_eq!(kuudra_shop_slot_for_key(&cfg, "key.keyboard.1"), None);
        assert_eq!(kuudra_shop_slot_for_key(&cfg, "key.keyboard.2"), None);
        assert_eq!(kuudra_shop_slot_for_key(&cfg, ""), None);
    }
}
