mod core;
mod features;

use core::commands::{self, FeetCommand};
use core::config::{FeetConfig, MOD_VERSION, load_config, save_config};
use core::http::HttpQueue;
use core::hud::{
    self, ALL_HUDS, ARMOR_HUD, ARMOR_STACKS_HUD, ARROW_POISONS_HUD, CORPSE_PATH_HUD,
    CORPSE_PROFIT_HUD, CPS_HUD, CROESUS_ALERT_HUD, CROESUS_LIST_HUD, CRUX_HUD, DANCE_ROOM_HUD,
    EATEN_TIMER_HUD, EditorAction, HudEditorState, KUUDRA_BACKBONE_HUD, KUUDRA_BUILD_HUD,
    KUUDRA_CHEST_COUNTER_HUD, KUUDRA_CRATE_PRIORITY_HUD, KUUDRA_DIRECTION_HUD,
    KUUDRA_FIRE_VEIL_HUD, KUUDRA_FRESH_HUD, KUUDRA_HIT_ALERT_HUD, KUUDRA_HITS_HUD, KUUDRA_HP_HUD,
    KUUDRA_MANA_DRAIN_HUD, KUUDRA_MOUNT_HUD, KUUDRA_NOTIF_HUD, KUUDRA_PEARL_HUD,
    KUUDRA_PICKUP_BAR_HUD, KUUDRA_PROFIT_HUD, KUUDRA_REMINDER_HUD, KUUDRA_SPLITS_HUD,
    KUUDRA_SUPPLY_ALERT_HUD,
    KUUDRA_SUPPLY_PROGRESS_HUD, NAV_HUD, P5_COUNTDOWN_HUD, P5_DANGER_HUD, RAGNAROCK_HUD,
    SACK_VALUE_HUD,
    SOLO_DPS_HUD, STOMACH_HP_HUD, TIMECHARM_HUD, ULTRA_RARE_HUD, VAMPIRE_ALERT_HUD,
};
use core::item::{
    SyntheticStackCache, etherwarp_range, item_dyed_color, item_hover_name_plain, item_lore_plain,
    item_weapon_strength, legacy_to_text, skyblock_custom_data_int, skyblock_custom_data_string,
    skyblock_enchantments, skyblock_item_id,
};
use core::location::{Island, LocationState};
use core::party::PartyState;
use core::prices::{PriceStore, PriceUpdateOutcome, load_price_cache, save_price_cache};
use core::protocol::{BossBarSnapshot, ServerMetrics, SessionSnapshot, decode_hypixel_location};
use core::render3d::{self, Aabb, BoxStyle};
use core::repo::RepoStore;
use core::ticks::TickScheduler;
use core::ui::{self, ActiveScreen, ClickGuiState, UiAction};
use features::dungeon::etherwarp_aim::{self, EtherwarpHit};
use features::dungeon::route_guide::{self, RouteGuideState};
use features::kuudra::armor_stacks::{ArmorPieceSummary, ArmorStacksState, parse_max_stacks_from_lore};
use features::kuudra::build::{self, BuildState};
use features::kuudra::hit_indicator::{
    HitIndicatorAction, HitIndicatorConfig, HitIndicatorState, SPRAY_ID, SprayRay,
    arrow_poison_summary, is_archfiend_helmet, is_fero_sound, parse_ability_announce,
    poisons_hud_lines,
};
use features::kuudra::p5_timer::{
    P5TimerState, kuudra_direction, kuudra_distance, kuudra_hp_summary, predicted_kuudra_bbox,
    terracotta_danger_phase,
};
use features::kuudra::pearls::PearlsState;
use features::kuudra::qol::{self, RequeueState, ShitterList};
use features::kuudra::reminders::{
    KuudraRemindersState, format_stomach_hp, is_in_stomach, is_tuxedo_chestplate,
};
use features::kuudra::state::{KuudraRunState, KuudraTier};
use features::kuudra::supplies::{SuppliesConfig, SuppliesState};
use features::kuudra::trackers::{ChestCounterState, KuudraTrackersState};
use features::kuudra::waypoints_data::{KuudraWaypoints, load_kuudra_waypoints};
use features::kuudra::{scan_kuudra_world, worn_armor_stacks};
use features::render::armor_hud::{self, DurabilityMode};
use features::render::cps_counter::CpsState;
use features::render::lava_replacement::{self, LavaReplaceConfig, WATER_TINT_ARGB};
use features::render::mob_health_bars::{self, MobBarEntry, MobHealthBarsState};
use features::render::peach_blossom::{self, PeachBlossomRng};
use features::rift::crux_talisman::{CruxTalismanState, format_crux_hud, parse_crux_talisman_lore};
use features::rift::dance_room::{DanceRoomState, DanceSoundEvent, classify_dance_sound};
use features::rift::enigma_souls::{EnigmaSoulsState, is_enigma_unlock_chat};
use features::rift::mirrorverse_parkour::{MirrorverseParkourState, ParkourCourse};
use features::rift::timecharm_guide::{
    TimecharmGuideState, parse_effigies_repo, solve_barry_answer, standing_effigies,
};
use features::rift::vampire_slayer::{
    VampireEffect, VampireMarker, VampireScanConfig, VampireSlayerState, classify_effect_tag,
    is_bloodfiend_name, is_steakable_tag, is_twinclaws_tag,
};
use features::skyblock::clock::{self, ColorMode, TimeFormat};
use features::skyblock::corpse_pathfinder::{self, CorpsePathfinderState, VoxelGrid};
use features::skyblock::corpse_profit::{
    self, CorpseChatReport, CorpseProfitState, CorpseScope, in_glacite_area,
};
use features::skyblock::croesus_profit::{
    self, ChestPreview, CroesusProfitState, KuudraKey, KuudraPetRarity, is_croesus_run_title,
    is_dungeon_chest_title, is_kuudra_chest_title, parse_coin_cost, parse_croesus_slot_lore,
    resolve_chest_slot_reward,
};
use features::skyblock::dye_preview::{DYES_URL, DyePreviewState, DyeUiAction};
use features::skyblock::item_list::{self, ItemListState};
use features::skyblock::magical_power::{
    self, MagicalPowerState, OwnedAccessory, parse_accessory_bag_title,
};
use features::skyblock::navigation::{self, Graph, NavigationState};
use features::skyblock::sack_value::{
    SackEntry, SackValueState, instant_sell_price, is_sack_title, parse_stored_amount,
};
use features::skyblock::party_commands::{
    self, PartyCmdAction, PartyCmdConfig, PartyCmdContext, PartyCmdMode, PartyCommandsState,
};
use features::skyblock::ragnarock::{
    AlertStyle, MessageStyle, RAG_ID, RagnarockAction, RagnarockConfig, RagnarockState,
    is_ragnarock_sound,
};
use features::skyblock::send_coords::{SendChatChannel, SendCoordsState};
use features::skyblock::ultra_rare_book_alert::{
    UltraRareState, detect_ultra_rare_slot, is_superpairs_title,
};
use mod_api::{
    AddSectionGeometryEvent, BlockKey, BlockPart, BlockRenderVisibilityEvent, ClickInput,
    ClientBlockChangedEvent, ClientChatReceivedEvent, ClientClickInputEvent,
    ClientConnectionInitEvent, ClientHost,
    ClientHttpResponseEvent, ClientLevelLoadEvent, ClientLevelUnloadEvent, ClientPacketEvent,
    ClientPacketSendEvent, ClientParticleAddedEvent, ClientPlayerLoggingOutEvent,
    ClientTickPostEvent, Command, CommandEvent, ConfigFiles, ContainerMouseInput,
    ContainerMouseInputPreEvent, EquipmentSlot, Flow, GuiLayerPreEvent, Hand, Hooks, HttpFailure,
    HttpOutcome, InputKeyEvent, ItemTooltipEvent, KeyAction, KeyConflictContext,
    KeyMappingPreEvent, KeyRegistration, LightLayer, LoopContext, MenuClick, MenuSlotKind,
    MouseButton, MouseButtonPostEvent, ParticleKey, ParticleOptions, PlaySoundEvent,
    RegisterClientCommandsEvent, Registrar, RegistrationContext, RenderGuiPostEvent,
    RenderLivingTintEvent, RenderNameTagEvent, ScreenCharTypedPreEvent, ScreenClosingEvent,
    ScreenExclusionAreasEvent,
    ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    SectionGeometry, SectionGeometryContext, SectionQuad, SoundPlay, SubmitCustomGeometryEvent,
    Text, TextHover, WorldDepth,
};
use mod_api::text::{TextClick, TextStyle};
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

const MOD_ID: &str = "feet";
const SESSION_SYNC_INTERVAL_TICKS: u64 = 10;
const KEY_OPEN_GUI: &str = "open_gui";
const KEY_SEND_COORDS: &str = "send_coords";
const KEY_PCMD_RUN: &str = "pcmd_run";

struct RuntimeState {
    config: FeetConfig,
    config_loaded: bool,
    config_dirty: bool,
    active_screen: ActiveScreen,
    pending_open: Option<(ActiveScreen, u8)>,
    pending_close: bool,
    click_gui: ClickGuiState,
    hud_editor: HudEditorState,
    last_screen_size: [f32; 2],
    last_hud_text_widths: Vec<f32>,
    session: SessionSnapshot,
    session_dirty: bool,
    location: LocationState,
    party: PartyState,
    server_metrics: ServerMetrics,
    ticks: TickScheduler,
    http_queue: HttpQueue,
    prices: PriceStore,
    prices_loaded: bool,
    http_send_buf: Vec<(u64, String)>,
    due_ticks_buf: Vec<&'static str>,
    announce_next_price_refresh: bool,
    // Phase 2 feature states
    cps: CpsState,
    send_coords: SendCoordsState,
    ragnarock: RagnarockState,
    ultra_rare: UltraRareState,
    party_commands: PartyCommandsState,
    corpse_profit: CorpseProfitState,
    // Phase 3 Kuudra states
    armor_stacks: ArmorStacksState,
    last_armor_summary: ArmorPieceSummary,
    p5_timer: P5TimerState,
    last_danger_text: Option<String>,
    last_kuudra_pos: Option<[f64; 3]>,
    last_kuudra_bbox: Option<[[f64; 3]; 2]>,
    last_kuudra_vel: [f64; 3],
    last_kuudra_hp: Option<f32>,
    wearing_tux: bool,
    reminders: KuudraRemindersState,
    last_stomach_hp: Option<f32>,
    hit_indicator: HitIndicatorState,
    last_poison_summary: (u32, u32, Option<&'static str>),
    // Kuudra Suite shared state (Slices 1–6)
    kuudra_run: KuudraRunState,
    kuudra_waypoints: KuudraWaypoints,
    kuudra_waypoints_loaded: bool,
    kuudra_supplies: SuppliesState,
    kuudra_pearls: PearlsState,
    kuudra_build: BuildState,
    kuudra_elle_pos: Option<[f64; 3]>,
    kuudra_fresh_ids: Vec<(u32, String)>,
    kuudra_trackers: KuudraTrackersState,
    kuudra_shitter: ShitterList,
    kuudra_requeue: RequeueState,
    kuudra_cannons: Vec<[[f64; 3]; 2]>,
    kuudra_in_lava: bool,
    kuudra_in_danger_zone: bool,
    kuudra_held_id: Option<String>,
    pending_close_server_screen: bool,
    pending_shop_click_slot: Option<usize>,
    // Phase 4 shared repo + feature states
    repo: RepoStore,
    etherwarp_hit: Option<EtherwarpHit>,
    route_guide: RouteGuideState,
    navigation: NavigationState,
    corpse_path: CorpsePathfinderState,
    crux: CruxTalismanState,
    dance_room: DanceRoomState,
    enigma: EnigmaSoulsState,
    parkour: MirrorverseParkourState,
    vampire: VampireSlayerState,
    mob_bars: MobHealthBarsState,
    last_player_pos: Option<[f64; 3]>,
    last_player_on_ground: bool,
    // Phase 5 container overlays, tooltips & custom screens
    croesus: CroesusProfitState,
    sack_value: SackValueState,
    magical_power: MagicalPowerState,
    item_list: ItemListState,
    item_stacks: SyntheticStackCache,
    dye_preview: DyePreviewState,
    timecharm: TimecharmGuideState,
    peach_rng: PeachBlossomRng,
}

impl Default for RuntimeState {
    fn default() -> Self {
        Self {
            config: FeetConfig::default(),
            config_loaded: false,
            config_dirty: false,
            active_screen: ActiveScreen::None,
            pending_open: None,
            pending_close: false,
            click_gui: ClickGuiState::default(),
            hud_editor: HudEditorState::default(),
            last_screen_size: [480.0, 270.0],
            last_hud_text_widths: Vec::new(),
            session: SessionSnapshot::default(),
            session_dirty: false,
            location: LocationState::default(),
            party: PartyState::default(),
            server_metrics: ServerMetrics::default(),
            ticks: TickScheduler::default(),
            http_queue: HttpQueue::default(),
            prices: PriceStore::with_embedded_accessories(),
            prices_loaded: false,
            http_send_buf: Vec::new(),
            due_ticks_buf: Vec::new(),
            announce_next_price_refresh: false,
            cps: CpsState::default(),
            send_coords: SendCoordsState::default(),
            ragnarock: RagnarockState::default(),
            ultra_rare: UltraRareState::default(),
            party_commands: PartyCommandsState::default(),
            corpse_profit: CorpseProfitState::default(),
            armor_stacks: ArmorStacksState::default(),
            last_armor_summary: ArmorPieceSummary::default(),
            p5_timer: P5TimerState::default(),
            last_danger_text: None,
            last_kuudra_pos: None,
            last_kuudra_bbox: None,
            last_kuudra_vel: [0.0; 3],
            last_kuudra_hp: None,
            wearing_tux: false,
            reminders: KuudraRemindersState::default(),
            last_stomach_hp: None,
            hit_indicator: HitIndicatorState::default(),
            last_poison_summary: (0, 0, None),
            kuudra_run: KuudraRunState::default(),
            kuudra_waypoints: KuudraWaypoints::default(),
            kuudra_waypoints_loaded: false,
            kuudra_supplies: SuppliesState::default(),
            kuudra_pearls: PearlsState::default(),
            kuudra_build: BuildState::default(),
            kuudra_elle_pos: None,
            kuudra_fresh_ids: Vec::new(),
            kuudra_trackers: KuudraTrackersState::default(),
            kuudra_shitter: ShitterList::default(),
            kuudra_requeue: RequeueState::default(),
            kuudra_cannons: Vec::new(),
            kuudra_in_lava: false,
            kuudra_in_danger_zone: false,
            kuudra_held_id: None,
            pending_close_server_screen: false,
            pending_shop_click_slot: None,
            repo: RepoStore::default(),
            etherwarp_hit: None,
            route_guide: RouteGuideState::default(),
            navigation: NavigationState::default(),
            corpse_path: CorpsePathfinderState::default(),
            crux: CruxTalismanState::default(),
            dance_room: DanceRoomState::default(),
            enigma: EnigmaSoulsState::default(),
            parkour: MirrorverseParkourState::default(),
            vampire: VampireSlayerState::default(),
            mob_bars: MobHealthBarsState::default(),
            last_player_pos: None,
            last_player_on_ground: false,
            croesus: CroesusProfitState::default(),
            sack_value: SackValueState::default(),
            magical_power: MagicalPowerState::default(),
            item_list: ItemListState::default(),
            item_stacks: SyntheticStackCache::default(),
            dye_preview: DyePreviewState::default(),
            timecharm: TimecharmGuideState::default(),
            peach_rng: PeachBlossomRng::default(),
        }
    }
}

impl RuntimeState {
    fn ensure_loaded(&mut self, files: &dyn ConfigFiles) {
        if !self.config_loaded {
            self.config = load_config(files);
            self.config_loaded = true;
            self.config_dirty = false;
        }
        if !self.prices_loaded {
            self.prices = load_price_cache(files);
            self.prices.seed_embedded_accessories();
            self.prices_loaded = true;
        }
        if !self.party_commands.blacklist_loaded {
            party_commands::load_blacklist(files, &mut self.party_commands);
        }
        if !self.corpse_profit.total_loaded {
            corpse_profit::load_total(files, &mut self.corpse_profit);
        }
        if !self.enigma.loaded {
            self.enigma.load_found(files);
        }
        if !self.route_guide.waypoints_loaded {
            self.route_guide.reload_waypoints(files);
        }
        if !self.sack_value.loaded {
            self.sack_value.load(files);
        }
        if !self.magical_power.loaded {
            self.magical_power.load(files);
        }
        if !self.dye_preview.loaded {
            self.dye_preview.load(files);
        }
        if !self.timecharm.loaded {
            self.timecharm.load(files);
        }
        if !self.kuudra_waypoints_loaded {
            self.kuudra_waypoints = load_kuudra_waypoints(files);
            self.kuudra_waypoints_loaded = true;
        }
        if !self.kuudra_trackers.loaded {
            self.kuudra_trackers.load(files);
        }
        if !self.kuudra_shitter.loaded {
            self.kuudra_shitter.load(files);
        }
    }

    fn supplies_cfg(&self) -> SuppliesConfig {
        SuppliesConfig {
            beacons: self.config.setting_bool("kuudra_supplies", "beacons", true),
            priority_hud: self
                .config
                .setting_bool("kuudra_supplies", "priority_hud", true),
            progress_hud: self
                .config
                .setting_bool("kuudra_supplies", "progress_hud", true),
            smooth_pickup: self
                .config
                .setting_bool("kuudra_supplies", "smooth_pickup", true),
            no_pre_chat: self
                .config
                .setting_bool("kuudra_supplies", "no_pre_chat", false),
            second_supply_chat: self
                .config
                .setting_bool("kuudra_supplies", "second_supply_chat", false),
            already_picking_alert: self
                .config
                .setting_bool("kuudra_supplies", "already_picking_alert", true),
            custom_recovery_enabled: self
                .config
                .setting_bool("kuudra_supplies", "custom_recovery_msg", false),
            custom_recovery_template: "Recovered supply {count}/6 ({time}s)".to_owned(),
            giant_hitbox: self
                .config
                .setting_bool("kuudra_supplies", "giant_hitbox", true),
            tentacle_warn: self
                .config
                .setting_bool("kuudra_supplies", "tentacle_warn", true),
            through_walls: self
                .config
                .setting_bool("kuudra_supplies", "through_walls", true),
        }
    }

    fn flush_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if self.config_loaded && self.config_dirty {
            save_config(files, &self.config);
            self.config_dirty = false;
        }
        if self.prices_loaded && self.prices.cache_dirty {
            save_price_cache(files, &self.prices);
            self.prices.cache_dirty = false;
        }
        if self.party_commands.blacklist_loaded && self.party_commands.blacklist_dirty {
            party_commands::save_blacklist(files, &self.party_commands);
            self.party_commands.blacklist_dirty = false;
        }
        if self.corpse_profit.total_loaded && self.corpse_profit.total_dirty {
            corpse_profit::save_total(files, &self.corpse_profit);
            self.corpse_profit.total_dirty = false;
        }
        self.enigma.save_if_dirty(files);
        self.sack_value.save_if_dirty(files);
        self.magical_power.save_if_dirty(files);
        self.dye_preview.save_if_dirty(files);
        self.timecharm.save_if_dirty(files);
        self.kuudra_trackers.save_if_dirty(files);
        self.kuudra_shitter.save_if_dirty(files);
    }

    fn reset_kuudra_transient_state(&mut self) {
        self.armor_stacks.reset();
        self.last_armor_summary = ArmorPieceSummary::default();
        self.p5_timer.reset_level();
        self.last_danger_text = None;
        self.last_kuudra_pos = None;
        self.last_kuudra_bbox = None;
        self.last_kuudra_vel = [0.0; 3];
        self.last_kuudra_hp = None;
        self.wearing_tux = false;
        self.reminders.reset_level();
        self.last_stomach_hp = None;
        self.hit_indicator.reset_level();
        self.last_poison_summary = (0, 0, None);
        self.kuudra_run.on_level_unload();
        self.kuudra_supplies.on_run_reset();
        self.kuudra_pearls.reset();
        self.kuudra_build.reset();
        self.kuudra_trackers.on_level_unload();
        self.kuudra_elle_pos = None;
        self.kuudra_fresh_ids.clear();
        self.kuudra_requeue.on_party_leave();
        self.kuudra_cannons.clear();
        self.kuudra_in_lava = false;
        self.kuudra_in_danger_zone = false;
        self.kuudra_held_id = None;
        self.pending_close_server_screen = false;
        self.pending_shop_click_slot = None;
    }

    fn reset_connection_state(&mut self, connected: bool, external_server: bool) {
        self.session.clear();
        self.session.connected = connected;
        self.session.external_server = external_server;
        self.session_dirty = connected;
        self.location
            .reset_on_level_load(connected && !external_server);
        self.party.reset();
        self.server_metrics.reset();
        self.http_queue.clear_in_flight();
        self.cps.reset();
        self.ragnarock.reset_level();
        self.ultra_rare.on_screen_closed();
        self.corpse_profit.clear_capture();
        self.reset_kuudra_transient_state();
        self.etherwarp_hit = None;
        self.route_guide.reset_level();
        self.navigation.reset_world();
        self.corpse_path.reset_level();
        self.crux.lines.clear();
        self.dance_room.reset_level();
        self.parkour.reset_progress();
        self.vampire.reset_level();
        self.mob_bars.bars.clear();
        self.item_stacks.clear();
        self.last_player_pos = None;
    }

    fn screen_size_or_rect(&self, rect: [f32; 4]) -> [f32; 2] {
        if self.last_screen_size[0] > 1.0 && self.last_screen_size[1] > 1.0 {
            self.last_screen_size
        } else {
            [rect[2].max(1.0), rect[3].max(1.0)]
        }
    }

    fn ragnarock_cfg(&self) -> RagnarockConfig {
        RagnarockConfig {
            strength_gained: self
                .config
                .setting_bool("ragnarock", "strength_gained", true),
            announce_party: self
                .config
                .setting_bool("ragnarock", "announce_party", false),
            message_style: MessageStyle::from_choice(self.config.setting_choice(
                "ragnarock",
                "message_style",
                3,
                0,
            )),
            cast_alert: self.config.setting_bool("ragnarock", "cast_alert", true),
            cancel_alert: self.config.setting_bool("ragnarock", "cancel_alert", true),
            alert_sound: self.config.setting_bool("ragnarock", "alert_sound", true),
            alert_style: AlertStyle::from_choice(self.config.setting_choice(
                "ragnarock",
                "alert_style",
                2,
                0,
            )),
        }
    }

    fn hit_indicator_cfg(&self) -> HitIndicatorConfig {
        HitIndicatorConfig {
            hit_alert: self
                .config
                .setting_bool("kuudra_hit_indicator", "hit_alert", true),
            ending_warning: self
                .config
                .setting_bool("kuudra_hit_indicator", "ending_warning", true),
            alert_sound: self
                .config
                .setting_bool("kuudra_hit_indicator", "alert_sound", true),
            last_breath: self
                .config
                .setting_bool("kuudra_hit_indicator", "last_breath", true),
            lb_reset_after_s: self
                .config
                .setting_number("kuudra_hit_indicator", "lb_reset_after", 1.0, 60.0, 10.0)
                as u64,
            lb_party_chat: self
                .config
                .setting_bool("kuudra_hit_indicator", "lb_party_chat", false),
        }
    }

    fn party_cmd_cfg(&self) -> PartyCmdConfig {
        PartyCmdConfig {
            mode: PartyCmdMode::from_choice(
                self.config
                    .setting_choice("party_commands", "mode", 2, 0),
            ),
            pending_timeout_secs: self
                .config
                .setting_number("party_commands", "pending_timeout", 5.0, 120.0, 30.0)
                as u64,
            request_sound: self
                .config
                .setting_bool("party_commands", "request_sound", true),
            delay_ticks: self
                .config
                .setting_number("party_commands", "delay", 0.0, 20.0, 6.0) as u64,
            join_cooldown_secs: self
                .config
                .setting_number("party_commands", "join_cooldown", 0.0, 120.0, 30.0)
                as u64,
            requeue_dungeon: self
                .config
                .setting_bool("party_commands", "requeue_dungeon", false),
            requeue_kuudra: self
                .config
                .setting_bool("party_commands", "requeue_kuudra", false),
            requeue_delay_secs: self
                .config
                .setting_number("party_commands", "requeue_delay", 0.0, 30.0, 2.0)
                as u64,
            stop_on_leave: self
                .config
                .setting_bool("party_commands", "stop_on_leave", true),
            info: self.config.setting_bool("party_commands", "info", true),
            fun_cmds: self
                .config
                .setting_bool("party_commands", "fun_cmds", true),
            warp: self.config.setting_bool("party_commands", "warp", true),
            transfer: self
                .config
                .setting_bool("party_commands", "transfer", true),
            kick: self.config.setting_bool("party_commands", "kick", true),
            all_invite: self
                .config
                .setting_bool("party_commands", "all_invite", true),
            promote_demote: self
                .config
                .setting_bool("party_commands", "promote_demote", true),
            kick_offline: self
                .config
                .setting_bool("party_commands", "kick_offline", true),
            invite: self.config.setting_bool("party_commands", "invite", true),
            reinvite: self
                .config
                .setting_bool("party_commands", "reinvite", true),
            queue: self.config.setting_bool("party_commands", "queue", true),
            downtime: self
                .config
                .setting_bool("party_commands", "downtime", true),
        }
    }
}

fn read_session_snapshot(host: &dyn ClientHost) -> SessionSnapshot {
    let cs = host.client_session();
    let mut snap = SessionSnapshot::default();
    if let Some(server) = cs.client_server() {
        snap.connected = true;
        snap.external_server = !server.integrated_local;
        snap.server_address = server.address;
    }
    snap.server_brand = cs.client_server_brand();
    snap.latency_ms = cs.client_latency();

    if let Some(sidebar) = cs.client_sidebar() {
        snap.sidebar_title = host.text_string(&sidebar.title).unwrap_or_default();
        snap.sidebar_lines.reserve(sidebar.lines.len());
        for line in &sidebar.lines {
            let mut text = host.text_string(&line.name).unwrap_or_default();
            if let Ok(score) = host.text_string(&line.score)
                && !score.is_empty()
            {
                text.push(' ');
                text.push_str(&score);
            }
            snap.sidebar_lines.push(text);
        }
    }

    if let Some(tab) = cs.client_tab_list() {
        snap.tab_entries.reserve(tab.entries.len());
        for entry in &tab.entries {
            if let Ok(display) = host.text_string(&entry.display) {
                snap.tab_entries.push(display);
            }
        }
        snap.tab_header = tab.header.as_ref().and_then(|t| host.text_string(t).ok());
        snap.tab_footer = tab.footer.as_ref().and_then(|t| host.text_string(t).ok());
    }

    if let Some(titles) = cs.client_titles() {
        snap.title = titles.title.as_ref().and_then(|t| host.text_string(t).ok());
        snap.subtitle = titles
            .subtitle
            .as_ref()
            .and_then(|t| host.text_string(t).ok());
        snap.action_bar = titles
            .action_bar
            .as_ref()
            .and_then(|t| host.text_string(t).ok());
    }

    if let Some(bars) = cs.client_boss_bars() {
        snap.boss_bars.reserve(bars.len());
        for bar in &bars {
            if let Ok(name) = host.text_string(&bar.name) {
                snap.boss_bars.push(BossBarSnapshot {
                    name,
                    progress: bar.progress,
                });
            }
        }
    }

    snap
}

fn dispatch_ragnarock_actions(host: &mut dyn ClientHost, actions: Vec<RagnarockAction>) {
    for action in actions {
        match action {
            RagnarockAction::LocalChat(msg) => {
                let _ = host.chat_line(Text::literal(msg));
            }
            RagnarockAction::PartyChat(cmd) => {
                let _ = host.send_chat(&cmd);
            }
            RagnarockAction::TitleAlert(title) => {
                let _ = host.set_title(Text::literal(title));
            }
            RagnarockAction::PlayPling => {
                let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
            }
        }
    }
}

fn dispatch_party_cmd_actions(host: &mut dyn ClientHost, actions: Vec<PartyCmdAction>) {
    for action in actions {
        match action {
            PartyCmdAction::LocalChat(msg) => {
                let _ = host.chat_line(Text::literal(msg));
            }
            PartyCmdAction::TaggedConfirm {
                tag,
                id,
                sender,
                typed,
                command,
            } => {
                let mut root = Text::literal(format!("Feet » {sender}: {typed} → /{command} "));
                let mut run_style = TextStyle::default();
                run_style.color = Some("#55ff55".to_owned());
                run_style.click = Some(TextClick::RunCommand(format!("/feet pcmd run {id}")));
                run_style.hover = Some(TextHover::Text(Box::new(Text::literal(format!(
                    "Send /{command}"
                )))));
                let mut drop_style = TextStyle::default();
                drop_style.color = Some("#ff5555".to_owned());
                drop_style.click = Some(TextClick::RunCommand(format!("/feet pcmd drop {id}")));
                drop_style.hover = Some(TextHover::Text(Box::new(Text::literal("Drop request"))));
                root.children
                    .push(Text::literal("[Run]").with_style(run_style));
                root.children.push(Text::literal(" "));
                root.children
                    .push(Text::literal("[Ignore]").with_style(drop_style));
                let _ = host.chat_line_tagged(&tag, root);
            }
            PartyCmdAction::RemoveTagged(tag) => {
                let _ = host.chat_remove_tagged(&tag);
            }
            PartyCmdAction::PlayPing => {
                let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
            }
            PartyCmdAction::TitleAlert(title) => {
                let _ = host.set_title(Text::literal(title));
            }
        }
    }
}

fn send_corpse_report(host: &mut dyn ClientHost, report: CorpseChatReport) {
    let hover = Text::literal(report.hover_lines.join("\n"));
    let mut style = TextStyle::default();
    style.hover = Some(TextHover::Text(Box::new(hover)));
    let line = Text::literal(report.summary).with_style(style);
    let _ = host.chat_line(line);
}

fn dispatch_hit_actions(host: &mut dyn ClientHost, actions: Vec<HitIndicatorAction>) {
    for action in actions {
        match action {
            HitIndicatorAction::LocalChat(msg) => {
                let _ = host.chat_line(Text::literal(msg));
            }
            HitIndicatorAction::PlaySound { id, pitch } => {
                let _ = host.play_local_sound(&SoundPlay::ui(id).with_pitch(pitch), 0);
            }
        }
    }
}

struct LavaVisibilityPart {
    active: Arc<AtomicBool>,
}

#[mod_api::horizon_part]
impl BlockPart for LavaVisibilityPart {
    fn block_render_visibility(
        &self,
        _host: &dyn ClientHost,
        event: &mut BlockRenderVisibilityEvent,
    ) {
        event.hidden = self.active.load(Ordering::Acquire);
    }
}

struct LavaWaterSectionGeometry {
    lava_key: Arc<OnceLock<BlockKey>>,
    active: Arc<AtomicBool>,
}

impl SectionGeometry for LavaWaterSectionGeometry {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        if !self.active.load(Ordering::Acquire) {
            return;
        }
        let Some(&lava_key) = self.lava_key.get() else {
            return;
        };
        let mut quads: Vec<(&'static str, SectionQuad)> = Vec::new();
        {
            let level = context.level();
            let [ox, oy, oz] = origin;
            for y in 0..16_i32 {
                for z in 0..16_i32 {
                    for x in 0..16_i32 {
                        let wp = [ox + x, oy + y, oz + z];
                        if level.block_state(wp).block() != lava_key {
                            continue;
                        }
                        let sky = level
                            .brightness(LightLayer::Sky, [wp[0], wp[1] + 1, wp[2]])
                            .clamp(0, 15) as u8;
                        let blk = level
                            .brightness(LightLayer::Block, [wp[0], wp[1] + 1, wp[2]])
                            .clamp(0, 15) as u8;
                        let light = [sky, blk];
                        if level.block_state([wp[0], wp[1] + 1, wp[2]]).block() != lava_key {
                            quads.push((
                                "minecraft:block/water_still",
                                SectionQuad {
                                    positions: lava_replacement::water_top_quad_positions(
                                        x as f32, y as f32, z as f32,
                                    ),
                                    uvs: [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
                                    color: WATER_TINT_ARGB,
                                    light,
                                    translucent: false,
                                },
                            ));
                        }
                        for dir in [[0, 0, 1], [0, 0, -1], [1, 0, 0], [-1, 0, 0]] {
                            let np = [wp[0] + dir[0], wp[1] + dir[1], wp[2] + dir[2]];
                            if level.block_state(np).block() == lava_key {
                                continue;
                            }
                            if level.fluid_state(np).is_some_and(|fs| !fs.is_empty()) {
                                continue;
                            }
                            if let Some(positions) = lava_replacement::water_side_quad_positions(
                                x as f32, y as f32, z as f32, dir,
                            ) {
                                quads.push((
                                    "minecraft:block/water_flow",
                                    SectionQuad {
                                        positions,
                                        uvs: [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
                                        color: WATER_TINT_ARGB,
                                        light,
                                        translucent: false,
                                    },
                                ));
                            }
                        }
                    }
                }
            }
        }
        for (sprite, quad) in quads {
            if !context.add(sprite, quad) {
                return;
            }
        }
    }
}

#[derive(Default)]
struct Feet {
    state: Mutex<RuntimeState>,
    ragnarock_sound_pending: AtomicBool,
    arrow_hit_sound_pending: AtomicBool,
    fero_sound_pos: Mutex<Option<[f64; 3]>>,
    outgoing_use_item: AtomicBool,
    outgoing_release: AtomicBool,
    outgoing_swing: AtomicBool,
    dance_sound_queue: Mutex<Vec<DanceSoundEvent>>,
    current_client_tick: AtomicU64,
    last_wither_sound_tick: AtomicU64,
    fix_vampire_sound_spam: AtomicBool,
    cherry_particle_key: Mutex<Option<ParticleKey>>,
    lava_active: Arc<AtomicBool>,
    lava_block_key: Arc<OnceLock<BlockKey>>,
    ballista_sound_replace: AtomicBool,
    kuudra_build_active: AtomicBool,
    explosion_key: OnceLock<ParticleKey>,
    explosion_emitter_key: OnceLock<ParticleKey>,
    kuudra_qol_in_kuudra: AtomicBool,
    kuudra_qol_hide_boss_bar: AtomicBool,
    kuudra_qol_hide_title: AtomicBool,
    kuudra_qol_hide_explosions: AtomicBool,
    kuudra_qol_hide_stands: AtomicBool,
    kuudra_qol_block_jump: AtomicBool,
}

impl Feet {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, RuntimeState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn clear_kuudra_qol_flags(&self) {
        self.ballista_sound_replace.store(false, Ordering::Release);
        self.kuudra_build_active.store(false, Ordering::Release);
        self.arrow_hit_sound_pending.store(false, Ordering::Release);
        *self.fero_sound_pos.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.outgoing_use_item.store(false, Ordering::Release);
        self.outgoing_release.store(false, Ordering::Release);
        self.outgoing_swing.store(false, Ordering::Release);
        self.kuudra_qol_in_kuudra.store(false, Ordering::Release);
        self.kuudra_qol_hide_boss_bar.store(false, Ordering::Release);
        self.kuudra_qol_hide_title.store(false, Ordering::Release);
        self.kuudra_qol_hide_explosions.store(false, Ordering::Release);
        self.kuudra_qol_hide_stands.store(false, Ordering::Release);
        self.kuudra_qol_block_jump.store(false, Ordering::Release);
    }
}

#[mod_api::horizon_mod]
impl Hooks for Feet {
    fn register(&self, r: &mut dyn Registrar, _cx: &RegistrationContext) {
        r.register_key_mapping(
            KeyRegistration::new(KEY_OPEN_GUI, "key.keyboard.right.shift")
                .label("Open Feet GUI")
                .category("Feet")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(KEY_SEND_COORDS, "key.keyboard.unknown")
                .label("Send Coords")
                .category("Feet")
                .context(KeyConflictContext::InGame),
        );
        r.register_key_mapping(
            KeyRegistration::new(KEY_PCMD_RUN, "key.keyboard.unknown")
                .label("Run Pending Party Cmd")
                .category("Feet")
                .context(KeyConflictContext::InGame),
        );
        let cherry = r.particle_key("minecraft:cherry_leaves");
        *self
            .cherry_particle_key
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(cherry);
        let _ = self.explosion_key.set(r.particle_key("minecraft:explosion"));
        let _ = self
            .explosion_emitter_key
            .set(r.particle_key("minecraft:explosion_emitter"));
        let lava = r.block_key("minecraft:lava");
        let _ = self.lava_block_key.set(lava);
        r.block_part(
            lava,
            LavaVisibilityPart {
                active: Arc::clone(&self.lava_active),
            },
        );
    }

    fn add_section_geometry(
        &self,
        _context: &RegistrationContext,
        event: &mut AddSectionGeometryEvent<'_>,
    ) {
        event.renderers.register(Arc::new(LavaWaterSectionGeometry {
            lava_key: Arc::clone(&self.lava_block_key),
            active: Arc::clone(&self.lava_active),
        }));
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        for spec in [
            "feet",
            "feet gui",
            "feet hud",
            "feet status",
            "feet prices",
            "feet toggle <module:word>",
            "feet pcmd",
            "feet pcmd run",
            "feet pcmd run <id:integer>",
            "feet pcmd drop <id:integer>",
            "feet pcmd clear",
            "feet pcmd bl list",
            "feet pcmd bl add <name:word>",
            "feet pcmd bl remove <name:word>",
            "feet corpse reset session",
            "feet corpse reset alltime",
            "feet dye",
            "feet timecharm",
            "feet timecharm reset",
            "feet routes reload",
            "feet enigma mark",
            "feet enigma reset",
            "feet kuudra reload",
            "feet kuudra pb",
            "feet kuudra pb <tier:word>",
            "feet kuudra chests",
            "feet kuudra chests set <count:integer>",
            "feet kuudra chests reset",
            "feet kuudra profit reset session",
            "feet kuudra profit reset lifetime",
            "feet kuudra shitter",
            "feet kuudra shitter list",
            "feet kuudra shitter remove <name:word>",
            "feet kuudra shitter add <name:word>",
            "feet kuudra shitter add <name:word> <reason:text>",
            "feet help",
        ] {
            event.commands.push(Command::new(spec));
        }
        for nav_spec in [
            "fnav",
            "fnav stop",
            "fnav skip",
            "fnav undo",
            "fnav reload",
            "fnav clipboard",
            "fnav clipboard ordered",
            "fnav clipboard optimized",
            "fnav all <tag:text>",
            "fnav <query:text>",
        ] {
            event.commands.push(Command::new(nav_spec).alias("feetnav"));
        }
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let Some(cmd) = commands::parse_command_line(event.command) else {
            return Flow::Continue;
        };
        let now_ms = host.millis();
        let files = host.config_files();
        let (reply, pcmd_actions) = {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            match cmd {
                FeetCommand::OpenGui => {
                    st.pending_open = Some((ActiveScreen::ClickGui, 5));
                    st.pending_close = false;
                    (None, Vec::new())
                }
                FeetCommand::OpenHudEditor => {
                    st.pending_open = Some((ActiveScreen::HudEditor, 5));
                    st.pending_close = false;
                    (None, Vec::new())
                }
                FeetCommand::Status => {
                    let area = st.location.current_area.display_name();
                    let sb = if st.location.in_skyblock { "yes" } else { "no" };
                    let lobby = st
                        .location
                        .lobby_id
                        .as_deref()
                        .map(|id| format!(", Lobby: {id}"))
                        .unwrap_or_default();
                    let party = st.party.members.len();
                    let tps = st.server_metrics.average_tps();
                    let bz = st.prices.bazaar.len();
                    let lbin = st.prices.lowest_bins.len();
                    (
                        Some(format!(
                            "Feet {MOD_VERSION} | Area: {area} (SB: {sb}{lobby}) | Party: {party} | TPS: {tps:.1} | Prices: {bz} bz / {lbin} lbin"
                        )),
                        Vec::new(),
                    )
                }
                FeetCommand::Prices => {
                    let RuntimeState {
                        prices, http_queue, ..
                    } = &mut *st;
                    prices.request_refresh(now_ms, true, http_queue);
                    st.announce_next_price_refresh = true;
                    (Some("Feet: refreshing item prices...".to_owned()), Vec::new())
                }
                FeetCommand::ToggleModule(id) => {
                    if let Some(spec) = ui::find_module(&id) {
                        let next = !st.config.module_enabled(spec.id, spec.default_enabled);
                        st.config.set_module_enabled(spec.id, next);
                        st.config_dirty = true;
                        let mut cleared = Vec::new();
                        if spec.id == "party_commands" && !next {
                            st.party_commands.clear_runtime(&mut cleared);
                        }
                        st.flush_if_dirty(files);
                        let label = if next { "on" } else { "off" };
                        (Some(format!("Feet {}: {label}", spec.name)), cleared)
                    } else {
                        (Some(format!("Unknown Feet module: {id}")), Vec::new())
                    }
                }
                FeetCommand::PcmdStatus => {
                    let cfg = st.party_cmd_cfg();
                    (Some(st.party_commands.describe(&cfg)), Vec::new())
                }
                FeetCommand::PcmdRun(id) => {
                    let cfg = st.party_cmd_cfg();
                    let actions = match id {
                        Some(n) => st.party_commands.run_pending_by_id(n, &cfg, now_ms),
                        None => st.party_commands.run_newest(&cfg, now_ms),
                    };
                    (None, actions)
                }
                FeetCommand::PcmdDrop(id) => {
                    (None, st.party_commands.drop_pending_by_id(id))
                }
                FeetCommand::PcmdClear => (None, st.party_commands.clear_pending()),
                FeetCommand::PcmdBlacklistList => {
                    let msg = if st.party_commands.blacklist.is_empty() {
                        "Party blacklist is empty.".to_owned()
                    } else {
                        let names: Vec<&str> = st
                            .party_commands
                            .blacklist
                            .iter()
                            .map(String::as_str)
                            .collect();
                        format!("Party blacklist: {}", names.join(", "))
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::PcmdBlacklistAdd(name) => {
                    let added = st.party_commands.set_blacklisted(&name, true);
                    st.flush_if_dirty(files);
                    let msg = if added {
                        format!("Added {name} to party blacklist.")
                    } else {
                        format!("{name} is already blacklisted.")
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::PcmdBlacklistRemove(name) => {
                    let removed = st.party_commands.set_blacklisted(&name, false);
                    st.flush_if_dirty(files);
                    let msg = if removed {
                        format!("Removed {name} from party blacklist.")
                    } else {
                        format!("{name} was not blacklisted.")
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::CorpseResetSession => {
                    st.corpse_profit.session.clear();
                    (
                        Some("Cleared session corpse profit stats.".to_owned()),
                        Vec::new(),
                    )
                }
                FeetCommand::CorpseResetAllTime => {
                    st.corpse_profit.total.clear();
                    st.corpse_profit.total_dirty = true;
                    st.flush_if_dirty(files);
                    (
                        Some("Cleared all-time corpse profit stats.".to_owned()),
                        Vec::new(),
                    )
                }
                FeetCommand::OpenDyePreview => {
                    if !st.dye_preview.dyes_requested {
                        st.dye_preview.dyes_requested = true;
                        st.http_queue
                            .enqueue(DYES_URL, core::http::HttpPurpose::DyeList);
                    }
                    st.pending_open = Some((ActiveScreen::DyePreview, 5));
                    st.pending_close = false;
                    (None, Vec::new())
                }
                FeetCommand::TimecharmStatus => {
                    let lines = st.timecharm.hud_lines().join(" | ");
                    (Some(format!("Timecharm Guide: {lines}")), Vec::new())
                }
                FeetCommand::TimecharmReset => {
                    st.timecharm.reset();
                    st.flush_if_dirty(files);
                    (Some("Reset Timecharm Guide progress.".to_owned()), Vec::new())
                }
                FeetCommand::RoutesReload => {
                    let count = st.route_guide.reload_waypoints(files);
                    (
                        Some(format!("Feet: reloaded {count} dungeon waypoints.")),
                        Vec::new(),
                    )
                }
                FeetCommand::EnigmaMark => {
                    let msg = match st.last_player_pos {
                        Some(pp) => match st.enigma.mark_nearest(pp) {
                            Some(name) => {
                                st.flush_if_dirty(files);
                                format!("Marked Enigma Soul as found: {name}")
                            }
                            None => "No unfound Enigma Soul loaded.".to_owned(),
                        },
                        None => "Player position unavailable.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::EnigmaReset => {
                    st.enigma.reset_found();
                    st.flush_if_dirty(files);
                    (Some("Reset found Enigma Souls.".to_owned()), Vec::new())
                }
                FeetCommand::KuudraReload => {
                    st.kuudra_waypoints = load_kuudra_waypoints(files);
                    st.kuudra_waypoints_loaded = true;
                    (
                        Some("Feet: reloaded kuudra-waypoints.json.".to_owned()),
                        Vec::new(),
                    )
                }
                FeetCommand::KuudraPb(tier_opt) => {
                    let msg = match tier_opt.as_deref() {
                        Some(ts) => match KuudraTier::parse(ts) {
                            Some(t) => st.kuudra_trackers.pbs.summary_line(t),
                            None => format!("Unknown Kuudra tier: {ts} (use T1..T5)"),
                        },
                        None => KuudraTier::ALL
                            .iter()
                            .map(|&t| st.kuudra_trackers.pbs.summary_line(t))
                            .collect::<Vec<_>>()
                            .join(" | "),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::KuudraChestsShow => (
                    Some(format!(
                        "Kuudra chests: {}/{}",
                        st.kuudra_trackers.chests.count,
                        ChestCounterState::CAP
                    )),
                    Vec::new(),
                ),
                FeetCommand::KuudraChestsSet(n) => {
                    st.kuudra_trackers.chests.count = n.min(ChestCounterState::CAP);
                    st.kuudra_trackers.dirty_chests = true;
                    st.flush_if_dirty(files);
                    (
                        Some(format!(
                            "Kuudra chests set to {}/{}",
                            st.kuudra_trackers.chests.count,
                            ChestCounterState::CAP
                        )),
                        Vec::new(),
                    )
                }
                FeetCommand::KuudraChestsReset => {
                    st.kuudra_trackers.chests.count = 0;
                    st.kuudra_trackers.dirty_chests = true;
                    st.flush_if_dirty(files);
                    (Some("Kuudra chests reset to 0/60.".to_owned()), Vec::new())
                }
                FeetCommand::KuudraProfitReset { lifetime } => {
                    st.kuudra_trackers.reset_profit(lifetime);
                    st.flush_if_dirty(files);
                    let label = if lifetime { "lifetime" } else { "session" };
                    (
                        Some(format!("Reset Kuudra {label} profit tracker.")),
                        Vec::new(),
                    )
                }
                FeetCommand::KuudraShitterList => {
                    let msg = if st.kuudra_shitter.entries.is_empty() {
                        "Kuudra shitter list is empty.".to_owned()
                    } else {
                        let items: Vec<String> = st
                            .kuudra_shitter
                            .entries
                            .iter()
                            .map(|(n, r)| format!("{n} ({r})"))
                            .collect();
                        format!("Kuudra shitter list: {}", items.join(", "))
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::KuudraShitterAdd { name, reason } => {
                    let ok = st.kuudra_shitter.add(&name, reason);
                    st.flush_if_dirty(files);
                    let msg = if ok {
                        format!("Added {name} to Kuudra shitter list.")
                    } else {
                        "Invalid player name.".to_owned()
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::KuudraShitterRemove(name) => {
                    let removed = st.kuudra_shitter.remove(&name);
                    st.flush_if_dirty(files);
                    let msg = if removed {
                        format!("Removed {name} from Kuudra shitter list.")
                    } else {
                        format!("{name} was not on Kuudra shitter list.")
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::NavOpen => {
                    let count = st
                        .navigation
                        .graph
                        .as_ref()
                        .map(|g| g.search_nodes("").len())
                        .unwrap_or(0);
                    (
                        Some(format!(
                            "Navigation: {count} named nodes loaded. Use /fnav <name|coords|stop|skip|undo|all <tag>|clipboard|reload>"
                        )),
                        Vec::new(),
                    )
                }
                FeetCommand::NavStop => {
                    st.navigation.stop();
                    (Some("Navigation stopped.".to_owned()), Vec::new())
                }
                FeetCommand::NavSkip => {
                    let msg = match st.last_player_pos {
                        Some(pp) => match st.navigation.skip(pp) {
                            Some(next) => format!("Skipped to: {next}"),
                            None => "Navigation queue finished.".to_owned(),
                        },
                        None => {
                            st.navigation.stop();
                            "Navigation stopped.".to_owned()
                        }
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::NavUndo => {
                    let msg = match st.last_player_pos {
                        Some(pp) => match st.navigation.undo(pp) {
                            Some(prev) => format!("Returned to: {prev}"),
                            None => "No previous navigation target.".to_owned(),
                        },
                        None => "Player position unavailable.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::NavReload => {
                    let area = st.location.current_area;
                    let sidebar = st.session.sidebar_lines.clone();
                    let msg = if let Some(name) = navigation::island_graph_name(area, &sidebar) {
                        let path = format!("island_graphs/{name}");
                        let RuntimeState {
                            repo, http_queue, ..
                        } = &mut *st;
                        repo.ensure_loaded(&path, files, http_queue, true);
                        format!("Reloading navigation graph {name}...")
                    } else {
                        "No navigation graph for this island.".to_owned()
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::NavAll(tag) => {
                    let pp = st.last_player_pos.unwrap_or([0.0, 64.0, 0.0]);
                    let msg = if let Some(g) = &st.navigation.graph {
                        let indices = g.nodes_with_tag(&tag);
                        if indices.is_empty() {
                            let valid = g.available_multi_tags().join(", ");
                            format!("No nodes for tag '{tag}'. Available: {valid}")
                        } else {
                            let ordered = g.route_multi(pp, &indices);
                            let items: Vec<(String, [f64; 3])> = ordered
                                .into_iter()
                                .map(|i| {
                                    let n = &g.nodes[i];
                                    (
                                        n.clean_name
                                            .clone()
                                            .unwrap_or_else(|| format!("{} #{}", tag, n.id)),
                                        n.pos,
                                    )
                                })
                                .collect();
                            let count = st.navigation.start_queue(items, pp);
                            format!("Started multi-target tour ({count} stops) for '{tag}'.")
                        }
                    } else {
                        "No navigation graph loaded for this island.".to_owned()
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::NavClipboard { optimized } => {
                    let _ = optimized;
                    (
                        Some("Feet: clipboard read is only available during input callbacks in Horizon.".to_owned()),
                        Vec::new(),
                    )
                }
                FeetCommand::NavQuery(query) => {
                    let pp = st.last_player_pos.unwrap_or([0.0, 64.0, 0.0]);
                    let msg = if let Some(coords) = navigation::parse_coords(&query) {
                        st.navigation.start_to(coords, "Custom Goal".to_owned(), pp);
                        format!(
                            "Navigating to {:.0} {:.0} {:.0}",
                            coords[0], coords[1], coords[2]
                        )
                    } else if let Some(g) = &st.navigation.graph {
                        let matches = g.search_nodes(&query);
                        if let Some(&first) = matches.first() {
                            let label = g.nodes[first]
                                .clean_name
                                .clone()
                                .unwrap_or_else(|| query.clone());
                            let pos = g.nodes[first].pos;
                            st.navigation.start_to(pos, label.clone(), pp);
                            format!("Navigating to {label} ({} matches)", matches.len())
                        } else {
                            format!("No navigation node matches '{query}'.")
                        }
                    } else {
                        "No navigation graph loaded for this island.".to_owned()
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::Help => (
                    Some("Usage: /feet [gui|hud|status|prices|toggle <module>|pcmd|corpse reset <session|alltime>|routes reload|enigma <mark|reset>|help] | /fnav".to_owned()),
                    Vec::new(),
                ),
            }
        };
        dispatch_party_cmd_actions(host, pcmd_actions);
        if let Some(line) = reply {
            let _ = host.chat_line(Text::literal(line));
        }
        Flow::Cancel
    }

    fn client_connection_init(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut ClientConnectionInitEvent,
    ) {
        self.ragnarock_sound_pending.store(false, Ordering::Release);
        self.ballista_sound_replace.store(false, Ordering::Release);
        self.kuudra_build_active.store(false, Ordering::Release);
        self.clear_kuudra_qol_flags();
        let mut st = self.lock_state();
        st.reset_connection_state(true, event.external_server);
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingOutEvent,
    ) {
        self.ragnarock_sound_pending.store(false, Ordering::Release);
        self.ballista_sound_replace.store(false, Ordering::Release);
        self.kuudra_build_active.store(false, Ordering::Release);
        self.clear_kuudra_qol_flags();
        let files = host.config_files();
        let mut st = self.lock_state();
        st.flush_if_dirty(files);
        st.reset_connection_state(false, false);
    }

    fn client_level_load(&self, _host: &mut dyn ClientHost, _event: &mut ClientLevelLoadEvent<'_>) {
        self.ragnarock_sound_pending.store(false, Ordering::Release);
        self.clear_kuudra_qol_flags();
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
        st.cps.reset();
        st.ragnarock.reset_level();
        st.corpse_profit.clear_capture();
        st.reset_kuudra_transient_state();
        st.etherwarp_hit = None;
        st.route_guide.reset_level();
        st.navigation.reset_world();
        st.corpse_path.reset_level();
        st.dance_room.reset_level();
        st.parkour.reset_progress();
        st.vampire.reset_level();
        st.mob_bars.bars.clear();
        self.dance_sound_queue
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        st.session_dirty = true;
    }

    fn client_level_unload(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientLevelUnloadEvent<'_>,
    ) {
        self.clear_kuudra_qol_flags();
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
        st.corpse_profit.clear_capture();
        st.reset_kuudra_transient_state();
        st.session_dirty = true;
    }

    fn client_packet(&self, host: &mut dyn ClientHost, event: &mut ClientPacketEvent<'_>) {
        if event.packet.id.namespace() != "minecraft" {
            return;
        }
        match event.packet.id.path() {
            "set_time" => {
                let now_ms = host.millis();
                self.lock_state().server_metrics.on_time_packet(now_ms);
            }
            "custom_payload" => {
                let Some(payload) = &event.packet.custom_payload else {
                    return;
                };
                if payload.channel != "hypixel:location" && payload.channel != "hyevent:location" {
                    return;
                }
                if let Some(decoded) = decode_hypixel_location(&payload.data) {
                    self.lock_state().location.apply_hypixel_location(&decoded);
                }
            }
            "set_objective"
            | "set_player_team"
            | "player_info_update"
            | "player_info_remove"
            | "boss_event"
            | "set_title_text"
            | "set_subtitle_text"
            | "set_action_bar_text"
            | "clear_titles" => {
                self.lock_state().session_dirty = true;
            }
            _ => {}
        }
    }

    fn client_block_changed(
        &self,
        host: &dyn ClientHost,
        event: &mut ClientBlockChangedEvent<'_>,
    ) {
        let mut st = self.lock_state();
        if st.config.module_enabled("corpse_pathfinder", false) {
            st.corpse_path.mark_dirty();
        }
        if !st.config.module_enabled("kuudra_p5_timer", false) || !st.p5_timer.in_lair() {
            return;
        }
        let id = event.new.block().id(host);
        st.p5_timer
            .on_block_changed([event.pos.x, event.pos.y, event.pos.z], &id);
    }

    fn client_packet_send(
        &self,
        _host: &dyn ClientHost,
        event: &mut ClientPacketSendEvent<'_>,
    ) -> Flow {
        if event.packet.id.namespace() == "minecraft" {
            match event.packet.id.path() {
                "use_item" => self.outgoing_use_item.store(true, Ordering::Release),
                "player_action" => self.outgoing_release.store(true, Ordering::Release),
                "swing" => self.outgoing_swing.store(true, Ordering::Release),
                _ => {}
            }
        }
        Flow::Continue
    }

    fn play_sound(&self, _context: &dyn LoopContext, event: &mut PlaySoundEvent<'_>) {
        if is_ragnarock_sound(&event.original.identifier, event.original.pitch) {
            self.ragnarock_sound_pending.store(true, Ordering::Release);
        }
        if event.original.identifier.ends_with("entity.arrow.hit_player") {
            self.arrow_hit_sound_pending.store(true, Ordering::Release);
        }
        if is_fero_sound(&event.original.identifier, event.original.pitch) {
            *self.fero_sound_pos.lock().unwrap_or_else(|e| e.into_inner()) =
                Some(event.original.position);
        }
        if let Some(ev) = classify_dance_sound(
            &event.original.identifier,
            event.original.pitch,
            event.original.volume,
        ) {
            self.dance_sound_queue
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(ev);
        }
        if self.fix_vampire_sound_spam.load(Ordering::Acquire)
            && event.original.identifier.ends_with("entity.wither.shoot")
        {
            let tick = self.current_client_tick.load(Ordering::Acquire);
            let prev = self.last_wither_sound_tick.swap(tick, Ordering::AcqRel);
            if prev == tick {
                *event.sound = None;
            }
        }
        if self.ballista_sound_replace.load(Ordering::Acquire)
            && build::is_ballista_build_sound(&event.original.identifier)
        {
            *event.sound = Some(SoundPlay::ui("minecraft:block.note_block.hat").with_pitch(1.3));
        }
    }

    fn render_living_tint(&self, host: &dyn ClientHost, event: &mut RenderLivingTintEvent<'_>) {
        if !self.kuudra_build_active.load(Ordering::Acquire) {
            return;
        }
        let st = self.lock_state();
        if !st.config.module_enabled("kuudra_build", false) {
            return;
        }
        if st
            .config
            .setting_bool("kuudra_build", "elle_highlight", true)
            && event.entity.kind != "minecraft:player"
            && event.entity.custom_name.is_some_and(|n| {
                let low = n.trim().to_ascii_lowercase();
                low == "elle" || low == "[npc] elle"
            })
        {
            event.tint = 0xFF55_FFFF;
            return;
        }
        if st
            .config
            .setting_bool("kuudra_build", "fresh_highlight", true)
            && event.entity.kind == "minecraft:player"
            && let Some((_, name)) = st
                .kuudra_fresh_ids
                .iter()
                .find(|(id, _)| *id == event.entity.id)
            && st.kuudra_build.is_player_fresh(name, host.millis()).is_some()
        {
            event.tint = 0xFF55_FF55;
        }
    }

    fn render_name_tag(&self, host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        if self.kuudra_qol_hide_stands.load(Ordering::Acquire)
            && event.kind == "minecraft:armor_stand"
            && qol::should_hide_armor_stand(true, event.text.as_deref())
        {
            event.visible = false;
            return;
        }
        if !self.kuudra_build_active.load(Ordering::Acquire) {
            return;
        }
        let st = self.lock_state();
        if !st.config.module_enabled("kuudra_build", false)
            || !st
                .config
                .setting_bool("kuudra_build", "fresh_timers", true)
            || event.kind != "minecraft:player"
        {
            return;
        }
        let now_ms = host.millis();
        if let Some((_, name)) = st
            .kuudra_fresh_ids
            .iter()
            .find(|(id, _)| *id == event.entity_id)
            && let Some(rem) = st.kuudra_build.is_player_fresh(name, now_ms)
        {
            *event.text = Some(format!("{name} §a[FRESH {rem:.1}s]"));
            event.visible = true;
        }
    }

    fn container_mouse_input_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ContainerMouseInputPreEvent,
    ) -> Flow {
        if !self.kuudra_qol_in_kuudra.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let ContainerMouseInput::Button {
            button,
            pressed: true,
        } = event.input
        else {
            return Flow::Continue;
        };
        let hovered = event.menu.hovered_slot(host);
        let (block_menu, middle_click, phase) = {
            let st = self.lock_state();
            if !st.config.module_enabled("kuudra_qol", false) {
                return Flow::Continue;
            }
            (
                st.config.setting_bool("kuudra_qol", "block_menu_slot", false),
                st.config
                    .setting_bool("kuudra_qol", "middle_click_shop", false),
                st.kuudra_run.phase,
            )
        };
        if block_menu
            && let Some(idx) = hovered
            && let Some(kinds) = event.menu.slot_kinds(host)
            && let Some(MenuSlotKind::Player(pslot)) = kinds.get(idx)
            && qol::should_block_menu_slot(true, phase, *pslot as usize)
        {
            return Flow::Cancel;
        }
        if middle_click
            && button == 0
            && host
                .screen_title()
                .is_some_and(|t| t.contains("Perk") || t.contains("Shop"))
            && let Some(slot) = hovered
            && event.menu.click(
                host,
                &[MenuClick::Pickup {
                    slot: Some(slot),
                    button: MouseButton::Left,
                }],
            )
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn client_click_input(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut ClientClickInputEvent,
    ) -> Option<ClickInput> {
        if !self.kuudra_qol_in_kuudra.load(Ordering::Acquire)
            || (event.vanilla.use_clicks == 0 && !event.vanilla.use_down)
        {
            return None;
        }
        let st = self.lock_state();
        if !st.config.module_enabled("kuudra_qol", false) {
            return None;
        }
        let held = st.kuudra_held_id.as_deref();
        let phase = st.kuudra_run.phase;
        let block = (st
            .config
            .setting_bool("kuudra_qol", "block_pickobulus", false)
            && qol::should_block_pickobulus(true, phase, held))
            || (st
                .config
                .setting_bool("kuudra_qol", "block_atomsplit", false)
                && qol::should_block_atomsplit(true, phase, held))
            || (st
                .config
                .setting_bool("kuudra_qol", "block_lava_tp", false)
                && qol::should_block_lava_teleport(true, st.kuudra_in_lava, held));
        block.then_some(ClickInput {
            use_clicks: 0,
            use_down: false,
            ..event.vanilla
        })
    }

    fn key_mapping_pre(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut KeyMappingPreEvent<'_>,
    ) -> Flow {
        if event.pressed
            && event.mapping == "key.jump"
            && self.kuudra_qol_block_jump.load(Ordering::Acquire)
        {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn gui_layer_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut GuiLayerPreEvent<'_>,
    ) -> Flow {
        if !self.kuudra_qol_in_kuudra.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        if qol::should_hide_gui_layer(
            true,
            event.layer,
            self.kuudra_qol_hide_boss_bar.load(Ordering::Acquire),
            self.kuudra_qol_hide_title.load(Ordering::Acquire),
        ) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_particle_added(
        &self,
        _context: &dyn LoopContext,
        event: &mut ClientParticleAddedEvent<'_>,
    ) -> Flow {
        if !self.kuudra_qol_hide_explosions.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let ty = event.options.ty;
        if self.explosion_key.get().is_some_and(|&k| k == ty)
            || self.explosion_emitter_key.get().is_some_and(|&k| k == ty)
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn mouse_button_post(&self, host: &mut dyn ClientHost, event: &mut MouseButtonPostEvent) {
        if !event.pressed || host.screen_title().is_some() || host.mod_screen().is_some() {
            return;
        }
        let now_ms = host.millis();
        let mut st = self.lock_state();
        if st.config.module_enabled("cps_counter", false) {
            st.cps.on_mouse_click(event.button, now_ms);
        }
    }

    fn client_chat_received(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientChatReceivedEvent<'_>,
    ) -> Flow {
        let Ok(plain) = host.text_string(event.message) else {
            return Flow::Continue;
        };
        let now_ms = host.millis();
        let held = host.local_held_stack(Hand::Main);
        let holding_id = held.as_ref().and_then(skyblock_item_id);
        let holding_rag = holding_id.as_deref() == Some(RAG_ID);
        let held_strength = if holding_rag {
            held.as_ref()
                .map(|s| item_weapon_strength(s, host))
                .unwrap_or(0.0)
        } else {
            0.0
        };

        if event.overlay {
            let rag_actions = {
                let mut st = self.lock_state();
                st.session.action_bar = Some(plain.clone());
                if st.config.module_enabled("armor_stacks", false) {
                    st.armor_stacks.on_action_bar(&plain);
                }
                if st.config.module_enabled("ragnarock", false) {
                    let cfg = st.ragnarock_cfg();
                    st.ragnarock
                        .on_action_bar(&plain, holding_rag, held_strength, now_ms, &cfg)
                } else {
                    Vec::new()
                }
            };
            dispatch_ragnarock_actions(host, rag_actions);
            return Flow::Continue;
        }

        let self_name = host.local_player().and_then(|p| p.entity().name(host));
        let coords = host
            .local_player()
            .and_then(|p| p.entity().position(host))
            .map(|[x, y, z]| [x.floor() as i32, y.floor() as i32, z.floor() as i32]);
        let fps = host
            .client_session()
            .client_frame_stats()
            .map(|s| s.fps.round().max(0.0) as u32)
            .unwrap_or(0);
        let holding_name = held
            .as_ref()
            .map(|s| item_hover_name_plain(s, host))
            .unwrap_or_else(|| "nothing".to_owned());
        let (hh, mm, ss) = clock::current_hh_mm_ss(now_ms);
        let time_label = format!("{hh:02}:{mm:02}:{ss:02} UTC");

        let files = host.config_files();
        let (rag_actions, pcmd_actions, corpse_report, clock_params, hit_actions, hollow_sound, barry_answer, shitter_notice, cancel_chat) = {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            st.party
                .on_chat_message(&plain, self_name.as_deref(), now_ms);

            if plain.contains("left the party")
                || plain.contains("You have been kicked from the party")
                || plain.contains("has disbanded the party")
            {
                st.kuudra_requeue.on_party_leave();
            }

            let mut shitter_notice = None;
            if st.config.module_enabled("kuudra_qol", false)
                && let Some(joiner) = qol::parse_pf_join_player(&plain)
                && let Some(reason) = st.kuudra_shitter.find(&joiner).map(str::to_owned)
            {
                if st
                    .config
                    .setting_bool("kuudra_qol", "shitter_auto_kick", false)
                {
                    st.kuudra_run.outbox.enqueue(
                        format!("shitter_kick:{}", joiner.to_ascii_lowercase()),
                        format!("/p kick {joiner}"),
                        now_ms,
                    );
                    shitter_notice = Some(format!(
                        "Feet » Auto-kicking shitter {joiner} ({reason})"
                    ));
                } else {
                    shitter_notice = Some(format!(
                        "Feet » Shitter List match: {joiner} ({reason})"
                    ));
                }
            }

            let in_kuudra = st.location.is_current_area(&[Island::Kuudra]);
            if in_kuudra {
                let transition = st.kuudra_run.on_chat(&plain, now_ms);
                if let Some((from, to)) = transition {
                    if to == features::kuudra::state::KuudraPhase::Supplies {
                        st.kuudra_supplies.on_phase_start(now_ms);
                        st.kuudra_build.reset();
                    } else if to == features::kuudra::state::KuudraPhase::Build {
                        st.kuudra_build.reset();
                    } else if to == features::kuudra::state::KuudraPhase::Finished
                        && st.config.module_enabled("kuudra_qol", false)
                    {
                        let auto_rq = st
                            .config
                            .setting_bool("kuudra_qol", "auto_requeue", false);
                        let delay_s = st
                            .config
                            .setting_number("kuudra_qol", "requeue_delay", 1.0, 15.0, 3.0)
                            as u64;
                        if let Some(tier) = st.kuudra_run.tier {
                            st.kuudra_requeue.on_run_end(tier, now_ms, delay_s, auto_rq);
                        }
                    }
                    if st.config.module_enabled("kuudra_trackers", false) {
                        let notify = st
                            .config
                            .setting_bool("kuudra_trackers", "phase_notifications", true);
                        let remind = st
                            .config
                            .setting_bool("kuudra_trackers", "chest_cap_party_remind", false);
                        let tier = st.kuudra_run.tier;
                        let RuntimeState {
                            kuudra_trackers,
                            kuudra_run,
                            ..
                        } = &mut *st;
                        let mut outbox = std::mem::take(&mut kuudra_run.outbox);
                        kuudra_trackers.on_phase_transition(
                            from,
                            to,
                            tier,
                            now_ms,
                            kuudra_run,
                            notify,
                            remind,
                            &mut outbox,
                        );
                        kuudra_run.outbox = outbox;
                        st.flush_if_dirty(files);
                    }
                }
            }
            let mut cancel_chat = false;
            if st.config.module_enabled("kuudra_build", false) && in_kuudra {
                let send_fresh = st.config.setting_bool("kuudra_build", "fresh_msg", false);
                let hide_elle = st
                    .config
                    .setting_bool("kuudra_build", "hide_elle_dialogue", false);
                let RuntimeState {
                    kuudra_build,
                    kuudra_run,
                    ..
                } = &mut *st;
                if kuudra_build.on_chat(
                    &plain,
                    self_name.as_deref(),
                    now_ms,
                    send_fresh,
                    hide_elle,
                    &mut kuudra_run.outbox,
                ) {
                    cancel_chat = true;
                }
            }
            if st.config.module_enabled("kuudra_supplies", false) && in_kuudra {
                let scfg = st.supplies_cfg();
                let RuntimeState {
                    kuudra_supplies,
                    kuudra_run,
                    ..
                } = &mut *st;
                kuudra_supplies.on_chat(
                    &plain,
                    self_name.as_deref(),
                    now_ms,
                    &scfg,
                    &mut kuudra_run.outbox,
                );
            }
            if st.config.module_enabled("kuudra_p5_timer", false) {
                st.p5_timer.on_chat(&plain, self_name.as_deref(), in_kuudra);
            }
            let hollow_sound = if st.config.module_enabled("kuudra_reminders", false) {
                let hollow_enabled = st
                    .config
                    .setting_bool("kuudra_reminders", "hollow_reminder", true);
                let second_supply = st
                    .config
                    .setting_bool("kuudra_reminders", "second_supply_line", true);
                let alert_sound = st
                    .config
                    .setting_bool("kuudra_reminders", "alert_sound", true);
                let hollow_pieces = st.last_armor_summary.hollow_count;
                st.reminders.on_chat(
                    &plain,
                    self_name.as_deref(),
                    in_kuudra,
                    now_ms,
                    hollow_pieces,
                    hollow_enabled,
                    second_supply,
                ) && alert_sound
            } else {
                false
            };
            let hit_actions = if st.config.module_enabled("kuudra_hit_indicator", false) {
                let only_k = st
                    .config
                    .setting_bool("kuudra_hit_indicator", "only_in_kuudra", true);
                if !only_k || in_kuudra {
                    let ab_announce = st
                        .config
                        .setting_bool("kuudra_hit_indicator", "ability_announce", false);
                    if let Some(ab) = parse_ability_announce(&plain) {
                        if ab == "Mana Drain!" {
                            st.hit_indicator.on_mana_drain(now_ms);
                        } else if ab == "Ichor Pool!"
                            && let Some(pp) = st.last_player_pos
                        {
                            st.hit_indicator.on_ichor_cast(pp, now_ms);
                        }
                        if ab_announce {
                            st.kuudra_run.outbox.enqueue_party(
                                format!("ab:{ab}:{}", now_ms / 2_000),
                                ab.to_owned(),
                                now_ms,
                            );
                        }
                    }
                    let cfg = st.hit_indicator_cfg();
                    st.hit_indicator.on_chat(&plain, now_ms, &cfg)
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

            let rag_actions = if st.config.module_enabled("ragnarock", false) {
                let cfg = st.ragnarock_cfg();
                st.ragnarock.on_chat(&plain, now_ms, &cfg)
            } else {
                Vec::new()
            };

            let pcmd_actions = if st.config.module_enabled("party_commands", false) {
                let cfg = st.party_cmd_cfg();
                let tps_summary = format!("{:.1}", st.server_metrics.average_tps());
                let area_name = st.location.current_area.display_name().to_owned();
                let ctx = PartyCmdContext {
                    self_name: self_name.as_deref(),
                    coords,
                    fps,
                    ping_ms: st.server_metrics.current_ping_ms(),
                    tps_summary: &tps_summary,
                    area_name: &area_name,
                    holding_name: &holding_name,
                    time_label: &time_label,
                    now_ms,
                };
                let RuntimeState {
                    party_commands,
                    party,
                    ..
                } = &mut *st;
                party_commands.on_chat_message(&plain, party, &cfg, &ctx)
            } else {
                Vec::new()
            };

            let corpse_report = if st.config.module_enabled("corpse_profit", false) {
                let chat_profit = st.config.setting_bool("corpse_profit", "chat_profit", true);
                let area = st.location.current_area;
                let RuntimeState {
                    corpse_profit,
                    prices,
                    http_queue,
                    ..
                } = &mut *st;
                let (need_refresh, report) =
                    corpse_profit.on_chat_message(&plain, area, now_ms, prices, chat_profit);
                if need_refresh {
                    prices.request_refresh(now_ms, false, http_queue);
                }
                report
            } else {
                None
            };

            if st.config.module_enabled("corpse_pathfinder", false) {
                let pp = st.last_player_pos;
                st.corpse_path.on_chat(&plain, pp);
            }
            if st.config.module_enabled("enigma_souls", false)
                && is_enigma_unlock_chat(&plain)
                && let Some(pp) = st.last_player_pos
            {
                st.enigma.mark_nearest(pp);
            }
            let barry_answer = if st.config.module_enabled("timecharm_guide", false) {
                let in_rift = st.location.is_current_area(&[Island::Rift]);
                st.timecharm.on_chat(&plain, in_rift);
                if in_rift
                    && st
                        .config
                        .setting_bool("timecharm_guide", "correct_answers", true)
                {
                    solve_barry_answer(&plain)
                } else {
                    None
                }
            } else {
                None
            };

            let clock_params = if st.config.module_enabled("clock", false) {
                Some((
                    TimeFormat::from_choice(st.config.setting_choice("clock", "format", 2, 0)),
                    ColorMode::from_choice(st.config.setting_choice("clock", "color_mode", 2, 0)),
                    st.config
                        .setting_number("clock", "chroma_speed", 1.0, 10.0, 3.0)
                        as f32,
                    st.config
                        .setting_number("clock", "chroma_wave", 0.0, 20.0, 4.0)
                        as f32,
                ))
            } else {
                None
            };

            st.flush_if_dirty(files);
            (
                rag_actions,
                pcmd_actions,
                corpse_report,
                clock_params,
                hit_actions,
                hollow_sound,
                barry_answer,
                shitter_notice,
                cancel_chat,
            )
        };

        if let Some(note) = shitter_notice {
            let _ = host.chat_line(Text::literal(note));
        }

        if let Some(ans) = barry_answer {
            let mut style = TextStyle::default();
            style.color = Some("#55ff55".to_owned());
            let mut tip = Text::literal("Feet » Correct answer: ");
            tip.children
                .push(Text::literal(format!("[{ans}]")).with_style(style));
            let _ = host.chat_line(tip);
        }

        if let Some((fmt, mode, speed, wave)) = clock_params {
            *event.message = clock::prepend_timestamp(event.message, now_ms, fmt, mode, speed, wave);
        }
        dispatch_ragnarock_actions(host, rag_actions);
        dispatch_party_cmd_actions(host, pcmd_actions);
        dispatch_hit_actions(host, hit_actions);
        if hollow_sound {
            let _ = host.play_local_sound(
                &SoundPlay::ui("minecraft:block.note_block.pling").with_pitch(1.2),
                0,
            );
        }
        if let Some(report) = corpse_report {
            send_corpse_report(host, report);
        }
        if cancel_chat {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn client_http_response(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientHttpResponseEvent<'_>,
    ) {
        let now_ms = host.millis();
        let files = host.config_files();
        let announce_line = {
            let mut st = self.lock_state();
            let Some(purpose) = st.http_queue.on_response(event.token) else {
                return;
            };
            if matches!(purpose, core::http::HttpPurpose::DyeList) {
                if let HttpOutcome::Response { status: 200, body } = event.outcome {
                    st.dye_preview.on_dyes_http(body.as_slice(), files);
                } else {
                    st.dye_preview.dyes_requested = false;
                }
                return;
            }
            if let core::http::HttpPurpose::SkyHanniRepo { path } = purpose {
                let ok = match event.outcome {
                    HttpOutcome::Response { status, body } => {
                        st.repo
                            .on_http_response(&path, Some(*status), Some(body.as_slice()), files)
                    }
                    _ => st.repo.on_http_response(&path, None, None, files),
                };
                if ok && let Some(json) = st.repo.get(&path).cloned() {
                    if path == "DanceRoomInstructions" {
                        st.dance_room.load_from_repo(&json);
                    } else if path == "EnigmaSouls" {
                        st.enigma.load_repo(&json);
                    } else if path == "RiftLavaMazeParkour" {
                        st.parkour.lava_maze =
                            ParkourCourse::from_json(&json, [0.0, 0.0, 0.0], 1.0, 1.5);
                    } else if path == "RiftUpsideDownParkour" {
                        st.parkour.upside_down =
                            ParkourCourse::from_json(&json, [0.0, 0.0, 0.0], 1.0, 1.5);
                    } else if path == "RiftTubulator" {
                        st.parkour.tubulator =
                            ParkourCourse::from_json(&json, [0.0, 0.0, 0.0], 1.0, 1.5);
                    } else if path == "RiftEffigies" {
                        st.timecharm.effigies = parse_effigies_repo(&json);
                    } else if let Some(graph_name) = path.strip_prefix("island_graphs/")
                        && st.navigation.loaded_graph_name == Some(graph_name)
                    {
                        st.navigation.graph = Graph::from_json(&json);
                        if let Some(pp) = st.last_player_pos {
                            st.navigation.recompute_path(pp);
                        }
                    }
                }
                return;
            }
            let outcome = match event.outcome {
                HttpOutcome::Response { status, body } => st.prices.on_http_response(
                    purpose,
                    Some(*status),
                    Some(body.as_slice()),
                    false,
                    now_ms,
                ),
                HttpOutcome::Failed(failure) => {
                    let too_large = matches!(failure, HttpFailure::TooLarge);
                    st.prices
                        .on_http_response(purpose, None, None, too_large, now_ms)
                }
                _ => PriceUpdateOutcome::Ignored,
            };
            st.flush_if_dirty(files);

            if st.announce_next_price_refresh
                && st.http_queue.in_flight_count() == 0
                && st.http_queue.pending_count() == 0
            {
                st.announce_next_price_refresh = false;
                let bz_note = if st.prices.bazaar_bulk_too_large {
                    "fallback (bulk >1 MiB)".to_owned()
                } else {
                    format!("{} bz", st.prices.bazaar.len())
                };
                Some(format!(
                    "Feet prices: {bz_note}, {} lbin (last: {outcome:?})",
                    st.prices.lowest_bins.len()
                ))
            } else {
                None
            }
        };
        if let Some(line) = announce_line {
            let _ = host.chat_line(Text::literal(line));
        }
    }

    fn submit_custom_geometry(
        &self,
        host: &dyn ClientHost,
        event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        let now_ms = host.millis();
        let (
            peek_tracer,
            tracer_thickness,
            kuudra_pos,
            build_spot,
            supply_target,
            supplies_draw,
            pearls_draw,
            build_draw,
            slice4_draw,
            qol_cannons,
            ether_draw,
            nav_draw,
            corpse_draw,
            route_draw,
            enigma_draw,
            parkour_frames,
            vampire_draw,
            timecharm_draw,
        ) = {
            let st = self.lock_state();
            let p5_en = st.config.module_enabled("kuudra_p5_timer", false) && st.p5_timer.in_lair();
            let rem_en = st.config.module_enabled("kuudra_reminders", false);
            let peek = p5_en
                && st
                    .config
                    .setting_bool("kuudra_p5_timer", "peek_tracer", true);
            let thick = st
                .config
                .setting_number("kuudra_p5_timer", "tracer_thickness", 1.0, 10.0, 3.0)
                as f32;
            let build = if rem_en
                && st
                    .config
                    .setting_bool("kuudra_reminders", "build_piles", true)
            {
                st.reminders.active_build_spot(now_ms)
            } else {
                None
            };
            let supply = if rem_en
                && st
                    .config
                    .setting_bool("kuudra_reminders", "second_supply_line", true)
            {
                st.reminders.active_supply_target()
            } else {
                None
            };
            let supplies_draw = if st.config.module_enabled("kuudra_supplies", false)
                && st.location.is_current_area(&[Island::Kuudra])
            {
                let cfg = st.supplies_cfg();
                let depth = if cfg.through_walls {
                    WorldDepth::ThroughWalls
                } else {
                    WorldDepth::Tested
                };
                let crates: Vec<[f64; 3]> = if cfg.beacons {
                    st.kuudra_supplies
                        .crates
                        .iter()
                        .filter(|c| !c.carried)
                        .map(|c| c.pos)
                        .collect()
                } else {
                    Vec::new()
                };
                let giants: Vec<[[f64; 3]; 2]> = if cfg.giant_hitbox {
                    st.kuudra_supplies.giants.iter().map(|g| g.bbox).collect()
                } else {
                    Vec::new()
                };
                let tentacles: Vec<[f64; 3]> = if cfg.tentacle_warn {
                    st.kuudra_supplies.tentacles.iter().map(|t| t.pos).collect()
                } else {
                    Vec::new()
                };
                let drop_offs: Vec<[f64; 3]> = if cfg.beacons {
                    st.kuudra_waypoints.drop_off.to_vec()
                } else {
                    Vec::new()
                };
                Some((crates, drop_offs, giants, tentacles, depth))
            } else {
                None
            };
            let pearls_draw = if st.config.module_enabled("kuudra_pearls", false)
                && st.location.is_current_area(&[Island::Kuudra])
                && let Some(pp) = st.last_player_pos
            {
                let tw = st
                    .config
                    .setting_bool("kuudra_pearls", "through_walls", true);
                let depth = if tw {
                    WorldDepth::ThroughWalls
                } else {
                    WorldDepth::Tested
                };
                let ping = st.server_metrics.average_ping_ms();
                let cue = if st
                    .config
                    .setting_bool("kuudra_pearls", "pearl_waypoints", true)
                {
                    st.kuudra_pearls
                        .active_pearl_cue(pp, u64::from(ping), &st.kuudra_waypoints)
                } else {
                    None
                };
                let ew: Vec<[f64; 3]> = if st
                    .config
                    .setting_bool("kuudra_pearls", "etherwarp_waypoints", true)
                {
                    st.kuudra_pearls
                        .etherwarp_targets(&st.kuudra_waypoints, st.kuudra_run.phase)
                        .to_vec()
                } else {
                    Vec::new()
                };
                let lines = if st
                    .config
                    .setting_bool("kuudra_pearls", "waypoint_lines", true)
                {
                    st.kuudra_pearls.waypoint_lines(pp, cue.as_ref(), &ew)
                } else {
                    Vec::new()
                };
                Some((cue, ew, lines, depth))
            } else {
                None
            };
            let build_draw = if st.config.module_enabled("kuudra_build", false)
                && st.location.is_current_area(&[Island::Kuudra])
            {
                let tw = st
                    .config
                    .setting_bool("kuudra_build", "through_walls", true);
                let depth = if tw {
                    WorldDepth::ThroughWalls
                } else {
                    WorldDepth::Tested
                };
                let piles: Vec<([f64; 3], u32)> = if st
                    .config
                    .setting_bool("kuudra_build", "pile_waypoints", true)
                    && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Build
                {
                    st.kuudra_waypoints
                        .piles
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &pos)| {
                            let pct = st.kuudra_build.piles[i].unwrap_or(0.0);
                            (pct < 100.0).then_some((pos, build::build_pile_color(pct)))
                        })
                        .collect()
                } else {
                    Vec::new()
                };
                let elle = if st
                    .config
                    .setting_bool("kuudra_build", "elle_highlight", true)
                {
                    st.kuudra_elle_pos
                } else {
                    None
                };
                (!piles.is_empty() || elle.is_some()).then_some((piles, elle, depth))
            } else {
                None
            };
            let slice4_draw = if st.location.is_current_area(&[Island::Kuudra]) {
                let p5_mod = st.config.module_enabled("kuudra_p5_timer", false);
                let rem_mod = st.config.module_enabled("kuudra_reminders", false);
                let hit_mod = st.config.module_enabled("kuudra_hit_indicator", false);
                let k_box = if p5_mod
                    && st
                        .config
                        .setting_bool("kuudra_p5_timer", "kuudra_hitbox", true)
                    && let Some(bb) = st.last_kuudra_bbox
                {
                    let depth = if st
                        .config
                        .setting_bool("kuudra_p5_timer", "through_walls", true)
                    {
                        WorldDepth::ThroughWalls
                    } else {
                        WorldDepth::Tested
                    };
                    Some((bb, predicted_kuudra_bbox(bb, st.last_kuudra_vel, 4.0), depth))
                } else {
                    None
                };
                let right_peak = if p5_mod
                    && st
                        .config
                        .setting_bool("kuudra_p5_timer", "right_peak_block", true)
                    && matches!(
                        st.kuudra_run.phase,
                        features::kuudra::state::KuudraPhase::BossP4
                            | features::kuudra::state::KuudraPhase::BossP5
                    )
                {
                    Some(st.kuudra_waypoints.right_peak_block)
                } else {
                    None
                };
                let stun_dps = if rem_mod
                    && st
                        .config
                        .setting_bool("kuudra_reminders", "stun_waypoints", true)
                {
                    let depth = if st
                        .config
                        .setting_bool("kuudra_reminders", "through_walls", true)
                    {
                        WorldDepth::ThroughWalls
                    } else {
                        WorldDepth::Tested
                    };
                    let mut pts = Vec::new();
                    if st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Stun {
                        pts.push((st.kuudra_waypoints.stun_spot, 0xCC55_FFFF, "Stun"));
                    } else if matches!(
                        st.kuudra_run.phase,
                        features::kuudra::state::KuudraPhase::Dps
                            | features::kuudra::state::KuudraPhase::BossP4
                    ) {
                        for &p in &st.kuudra_waypoints.dps_spots {
                            pts.push((p, 0xCCFF_5555, "DPS"));
                        }
                        pts.push((st.kuudra_waypoints.skip_spot, 0xCCFF_AA00, "Skip"));
                    }
                    (!pts.is_empty()).then_some((pts, depth))
                } else {
                    None
                };
                let ichor_ring = if hit_mod
                    && st
                        .config
                        .setting_bool("kuudra_hit_indicator", "ichor_radius", true)
                {
                    st.hit_indicator.ichor_active_radius(now_ms)
                } else {
                    None
                };
                let veil_ring = if hit_mod
                    && st
                        .config
                        .setting_bool("kuudra_hit_indicator", "fire_veil_overlay", true)
                    && st.hit_indicator.fire_veil_remaining(now_ms).is_some()
                {
                    st.last_player_pos
                } else {
                    None
                };
                (k_box.is_some()
                    || right_peak.is_some()
                    || stun_dps.is_some()
                    || ichor_ring.is_some()
                    || veil_ring.is_some())
                .then_some((k_box, right_peak, stun_dps, ichor_ring, veil_ring))
            } else {
                None
            };
            let qol_cannons = if st.config.module_enabled("kuudra_qol", false)
                && st.location.is_current_area(&[Island::Kuudra])
                && st
                    .config
                    .setting_bool("kuudra_qol", "cannon_hitboxes", true)
                && !st.kuudra_cannons.is_empty()
            {
                let depth = if st
                    .config
                    .setting_bool("kuudra_qol", "through_walls", true)
                {
                    WorldDepth::ThroughWalls
                } else {
                    WorldDepth::Tested
                };
                Some((st.kuudra_cannons.clone(), depth))
            } else {
                None
            };

            let ether_draw = if st.config.module_enabled("etherwarp_aim", false)
                && let Some(hit) = st.etherwarp_hit
            {
                let show_fail = st.config.setting_bool("etherwarp_aim", "show_fail", true);
                let style = match st.config.setting_choice("etherwarp_aim", "render_style", 3, 0) {
                    1 => BoxStyle::Outline,
                    2 => BoxStyle::Filled,
                    _ => BoxStyle::FilledOutline,
                };
                if hit.valid || show_fail {
                    Some((hit, style))
                } else {
                    None
                }
            } else {
                None
            };

            let nav_draw = if st.config.module_enabled("navigation", false)
                && let Some(target) = st.navigation.target
            {
                let beam = st.config.setting_bool("navigation", "show_beam", true);
                let lw = st
                    .config
                    .setting_number("navigation", "line_width", 1.0, 8.0, 3.0)
                    as f32;
                Some((
                    target,
                    st.navigation.target_label.clone(),
                    st.navigation.path.clone(),
                    beam,
                    lw,
                ))
            } else {
                None
            };

            let corpse_draw = if st.config.module_enabled("corpse_pathfinder", false)
                && !st.corpse_path.tour.segments.is_empty()
            {
                let all_segs =
                    st.config
                        .setting_bool("corpse_pathfinder", "show_all_segments", true);
                let labels = st
                    .config
                    .setting_bool("corpse_pathfinder", "show_labels", true);
                let lw = st
                    .config
                    .setting_number("corpse_pathfinder", "line_width", 1.0, 8.0, 3.0)
                    as f32;
                let segs: Vec<Vec<[f64; 3]>> = if all_segs {
                    st.corpse_path.tour.segments.clone()
                } else {
                    st.corpse_path.tour.segments.iter().take(1).cloned().collect()
                };
                let spots: Vec<(String, [i32; 3])> = st
                    .corpse_path
                    .spots
                    .iter()
                    .filter(|s| !s.looted)
                    .map(|s| (s.label.clone(), s.pos))
                    .collect();
                Some((segs, spots, labels, lw))
            } else {
                None
            };

            let route_draw = if st.config.module_enabled("route_guide", false)
                && st.location.is_current_area(&[Island::Dungeon])
            {
                let wps = st.route_guide.active_world_waypoints();
                if wps.is_empty() {
                    None
                } else {
                    let lines = st.config.setting_bool("route_guide", "show_lines", true);
                    let labels = st.config.setting_bool("route_guide", "show_labels", true);
                    let lw = st
                        .config
                        .setting_number("route_guide", "line_width", 1.0, 6.0, 2.5)
                        as f32;
                    Some((wps, lines, labels, lw))
                }
            } else {
                None
            };

            let enigma_draw = if st.config.module_enabled("enigma_souls", false)
                && st.location.is_current_area(&[Island::Rift])
                && let Some(pp) = st.last_player_pos
            {
                let max_d = st
                    .config
                    .setting_number("enigma_souls", "max_distance", 10.0, 150.0, 60.0);
                let labels = st.config.setting_bool("enigma_souls", "show_labels", true);
                let beam = st.config.setting_bool("enigma_souls", "show_beam", false);
                let visible: Vec<(String, [f64; 3], f64)> = st
                    .enigma
                    .visible_souls(pp, max_d)
                    .into_iter()
                    .map(|(s, d)| (s.name.clone(), s.pos, d))
                    .collect();
                (!visible.is_empty()).then_some((visible, labels, beam))
            } else {
                None
            };

            let parkour_frames = if st.config.module_enabled("mirrorverse_parkour", false)
                && st.location.is_current_area(&[Island::Rift])
            {
                None::<()> // Computed below if needed; keep read lock brief
            } else {
                None
            };
            let _ = parkour_frames;

            let vampire_draw = if st.config.module_enabled("vampire_slayer", false)
                && st.location.is_current_area(&[Island::Rift])
            {
                let hb = st
                    .config
                    .setting_bool("vampire_slayer", "highlight_boss", true);
                let hi = st
                    .config
                    .setting_bool("vampire_slayer", "highlight_ichor", true);
                let hs = st
                    .config
                    .setting_bool("vampire_slayer", "highlight_spring", true);
                let boss = hb
                    .then(|| st.vampire.boss_bbox.map(|b| (b, st.vampire.boss_steakable)))
                    .flatten();
                let markers: Vec<VampireMarker> = st
                    .vampire
                    .markers
                    .iter()
                    .filter(|m| (m.label == "Ichor" && hi) || (m.label == "Spring" && hs))
                    .cloned()
                    .collect();
                (boss.is_some() || !markers.is_empty()).then_some((boss, markers))
            } else {
                None
            };

            let timecharm_draw = if st.config.module_enabled("timecharm_guide", false)
                && st.location.is_current_area(&[Island::Rift])
            {
                let marker_on = st.config.setting_bool("timecharm_guide", "marker", true);
                let eff_on = st
                    .config
                    .setting_bool("timecharm_guide", "blood_effigies", true);
                let step_marker = if marker_on
                    && let Some((_, step)) = st.timecharm.current()
                    && let Some(pos) = step.pos
                {
                    Some((step.title.to_owned(), pos))
                } else {
                    None
                };
                let effigies: Vec<(usize, [f64; 3])> = if eff_on {
                    st.timecharm
                        .standing
                        .iter()
                        .filter_map(|&i| st.timecharm.effigies.get(i).copied().map(|p| (i + 1, p)))
                        .collect()
                } else {
                    Vec::new()
                };
                (step_marker.is_some() || !effigies.is_empty()).then_some((step_marker, effigies))
            } else {
                None
            };

            (
                peek,
                thick,
                st.last_kuudra_pos,
                build,
                supply,
                supplies_draw,
                pearls_draw,
                build_draw,
                slice4_draw,
                qol_cannons,
                ether_draw,
                nav_draw,
                corpse_draw,
                route_draw,
                enigma_draw,
                None::<Vec<features::rift::mirrorverse_parkour::ParkourRenderFrame>>,
                vampire_draw,
                timecharm_draw,
            )
        };

        // Compute Mirrorverse Parkour frames cleanly if enabled in Rift.
        let parkour_draw = {
            let mut st = self.lock_state();
            if st.config.module_enabled("mirrorverse_parkour", false)
                && st.location.is_current_area(&[Island::Rift])
                && let Some(pp) = st.last_player_pos
            {
                let on_ground = st.last_player_on_ground;
                let look_ahead = st
                    .config
                    .setting_number("mirrorverse_parkour", "look_ahead", 1.0, 6.0, 3.0)
                    as usize;
                let rainbow = st
                    .config
                    .setting_bool("mirrorverse_parkour", "rainbow", true);
                let outline = st
                    .config
                    .setting_bool("mirrorverse_parkour", "outline", true);
                let use_lava = st
                    .config
                    .setting_bool("mirrorverse_parkour", "lava_maze", true);
                let use_up = st
                    .config
                    .setting_bool("mirrorverse_parkour", "upside_down", true);
                let use_tub = st
                    .config
                    .setting_bool("mirrorverse_parkour", "tubulator", true);
                let mut frames = Vec::new();
                if use_lava && let Some(c) = &mut st.parkour.lava_maze
                    && let Some(f) =
                        c.update_and_build(pp, on_ground, look_ahead, rainbow, 0xCC55_FF55)
                {
                    frames.push(f);
                }
                if use_up && let Some(c) = &mut st.parkour.upside_down
                    && let Some(f) =
                        c.update_and_build(pp, on_ground, look_ahead, rainbow, 0xCC55_FFFF)
                {
                    frames.push(f);
                }
                if use_tub && let Some(c) = &mut st.parkour.tubulator
                    && let Some(f) =
                        c.update_and_build(pp, on_ground, look_ahead, rainbow, 0xCCFF_AA55)
                {
                    frames.push(f);
                }
                (!frames.is_empty()).then_some((frames, outline))
            } else {
                None
            }
        };
        let _ = parkour_frames;

        if !peek_tracer
            && build_spot.is_none()
            && supply_target.is_none()
            && supplies_draw.is_none()
            && pearls_draw.is_none()
            && build_draw.is_none()
            && slice4_draw.is_none()
            && qol_cannons.is_none()
            && ether_draw.is_none()
            && nav_draw.is_none()
            && corpse_draw.is_none()
            && route_draw.is_none()
            && enigma_draw.is_none()
            && parkour_draw.is_none()
            && vampire_draw.is_none()
            && timecharm_draw.is_none()
        {
            return;
        }
        let Some(cam) = host.camera() else {
            return;
        };
        let pitch = cam.pitch.to_radians() as f64;
        let yaw = cam.yaw.to_radians() as f64;
        let cp = pitch.cos();
        let origin = [
            cam.position[0] - yaw.sin() * cp,
            cam.position[1] + f64::from(cam.eye_height) - pitch.sin(),
            cam.position[2] + yaw.cos() * cp,
        ];

        if peek_tracer && let Some(kp) = kuudra_pos {
            let _ = render3d::draw_line_strip(
                event.draw,
                &[origin, [kp[0], kp[1] + 7.5, kp[2]]],
                0xFFFF_AA00,
                tracer_thickness,
                WorldDepth::Tested,
            );
        }
        if let Some(spot) = build_spot {
            let aabb = Aabb::new(
                [spot[0] - 0.5, spot[1].floor(), spot[2] - 0.5],
                [spot[0] + 0.5, spot[1].floor() + 1.0, spot[2] + 0.5],
            );
            let _ = render3d::draw_styled_box(
                event.draw,
                aabb,
                0xCC55_FF55,
                BoxStyle::FilledOutline,
                WorldDepth::Tested,
            );
            let _ = render3d::draw_beacon_beam(
                event.draw,
                [spot[0].floor() as i32, spot[1].floor() as i32, spot[2].floor() as i32],
                256,
                0xAA55_FF55,
                WorldDepth::Tested,
            );
            let _ = render3d::draw_world_text(
                event.draw,
                [spot[0], spot[1] + 2.0, spot[2]],
                "Build Here",
                0xFFFF_FFFF,
                1.5,
                WorldDepth::Tested,
            );
        }
        if let Some((crates, drop_offs, giants, tentacles, depth)) = supplies_draw {
            for pos in crates {
                let _ = render3d::draw_beacon_beam(
                    event.draw,
                    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32],
                    256,
                    0xAA55_FFFF,
                    depth,
                );
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [pos[0] - 0.6, pos[1] - 0.2, pos[2] - 0.6],
                        [pos[0] + 0.6, pos[1] + 1.0, pos[2] + 0.6],
                    ),
                    0xBB55_FFFF,
                    BoxStyle::FilledOutline,
                    depth,
                );
            }
            for pos in drop_offs {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [pos[0] - 0.5, pos[1] - 0.5, pos[2] - 0.5],
                        [pos[0] + 0.5, pos[1] + 0.5, pos[2] + 0.5],
                    ),
                    0x6655_FF55,
                    BoxStyle::Outline,
                    depth,
                );
            }
            for bbox in giants {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(bbox[0], bbox[1]),
                    0xAAFF_5555,
                    BoxStyle::Outline,
                    depth,
                );
            }
            for pos in tentacles {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [pos[0] - 0.7, pos[1], pos[2] - 0.7],
                        [pos[0] + 0.7, pos[1] + 3.0, pos[2] + 0.7],
                    ),
                    0xAAFF_AA00,
                    BoxStyle::Outline,
                    depth,
                );
            }
        }
        if let Some((cue, ew, lines, depth)) = pearls_draw {
            if let Some(c) = cue {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [c.target[0] - 0.45, c.target[1] - 0.45, c.target[2] - 0.45],
                        [c.target[0] + 0.45, c.target[1] + 0.45, c.target[2] + 0.45],
                    ),
                    if c.throw_now { 0xCC55_FF55 } else { 0xCCFF_55FF },
                    BoxStyle::FilledOutline,
                    depth,
                );
            }
            for pos in ew {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [pos[0] - 0.4, pos[1] - 0.1, pos[2] - 0.4],
                        [pos[0] + 0.4, pos[1] + 0.2, pos[2] + 0.4],
                    ),
                    0xAA55_99FF,
                    BoxStyle::Outline,
                    depth,
                );
            }
            for (from, to) in lines {
                let _ = render3d::draw_line_strip(event.draw, &[from, to], 0xAAFF_55FF, 2.0, depth);
            }
        }
        if let Some((piles, elle, depth)) = build_draw {
            for (pos, col) in piles {
                let _ = render3d::draw_beacon_beam(
                    event.draw,
                    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32],
                    256,
                    (col & 0x00FF_FFFF) | 0x8800_0000,
                    depth,
                );
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [pos[0] - 0.6, pos[1], pos[2] - 0.6],
                        [pos[0] + 0.6, pos[1] + 1.2, pos[2] + 0.6],
                    ),
                    (col & 0x00FF_FFFF) | 0xCC00_0000,
                    BoxStyle::FilledOutline,
                    depth,
                );
            }
            if let Some(ep) = elle {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [ep[0] - 0.4, ep[1], ep[2] - 0.4],
                        [ep[0] + 0.4, ep[1] + 1.9, ep[2] + 0.4],
                    ),
                    0xCC55_FFFF,
                    BoxStyle::Outline,
                    depth,
                );
            }
        }
        if let Some((k_box, right_peak, stun_dps, ichor_ring, veil_ring)) = slice4_draw {
            if let Some((bb, pred, depth)) = k_box {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(bb[0], bb[1]),
                    0xAAFF_5555,
                    BoxStyle::Outline,
                    depth,
                );
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(pred[0], pred[1]),
                    0x66FF_EE55,
                    BoxStyle::Outline,
                    depth,
                );
            }
            if let Some(blk) = right_peak {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::from_block(blk),
                    0xBB55_FF55,
                    BoxStyle::FilledOutline,
                    WorldDepth::Tested,
                );
            }
            if let Some((pts, depth)) = stun_dps {
                for (pos, col, label) in pts {
                    let _ = render3d::draw_styled_box(
                        event.draw,
                        Aabb::new(
                            [pos[0] - 0.4, pos[1], pos[2] - 0.4],
                            [pos[0] + 0.4, pos[1] + 0.8, pos[2] + 0.4],
                        ),
                        col,
                        BoxStyle::FilledOutline,
                        depth,
                    );
                    let _ = render3d::draw_world_text(
                        event.draw,
                        [pos[0], pos[1] + 1.4, pos[2]],
                        label,
                        0xFFFF_FFFF,
                        1.0,
                        depth,
                    );
                }
            }
            if let Some((pos, radius, _)) = ichor_ring {
                for (a, b) in render3d::cylinder_segments(pos, radius, 0.2, 24) {
                    let _ = render3d::draw_line_strip(
                        event.draw,
                        &[a, b],
                        0xBBAA_55FF,
                        2.0,
                        WorldDepth::Tested,
                    );
                }
            }
            if let Some(pp) = veil_ring {
                for (a, b) in render3d::cylinder_segments(pp, 4.0, 0.2, 20) {
                    let _ = render3d::draw_line_strip(
                        event.draw,
                        &[a, b],
                        0xBBFF_8800,
                        2.0,
                        WorldDepth::Tested,
                    );
                }
            }
        }
        if let Some((cannons, depth)) = qol_cannons {
            for bb in cannons {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(bb[0], bb[1]),
                    0xCC55_AAFF,
                    BoxStyle::Outline,
                    depth,
                );
            }
        }
        if let Some((label, pos)) = supply_target {
            let _ = render3d::draw_line_strip(
                event.draw,
                &[origin, pos],
                0xFFFF_55FF,
                2.5,
                WorldDepth::Tested,
            );
            let aabb = Aabb::new(
                [pos[0] - 0.5, pos[1] - 1.0, pos[2] - 0.5],
                [pos[0] + 0.5, pos[1], pos[2] + 0.5],
            );
            let _ = render3d::draw_wireframe_box(
                event.draw,
                aabb,
                0xFFFF_55FF,
                2.5,
                WorldDepth::Tested,
            );
            let _ = render3d::draw_world_text(
                event.draw,
                [pos[0], pos[1] + 1.0, pos[2]],
                label,
                0xFFFF_55FF,
                1.2,
                WorldDepth::Tested,
            );
        }
        if let Some((hit, style)) = ether_draw {
            let color = if hit.valid { 0xCC55_FF55 } else { 0xCCFF_5555 };
            let aabb = Aabb::from_block(hit.pos).inflate(0.002);
            let _ = render3d::draw_styled_box(event.draw, aabb, color, style, WorldDepth::Tested);
        }
        if let Some((target, label, path, beam, lw)) = nav_draw {
            let _ = render3d::draw_line_strip(event.draw, &path, 0xFF55_FFFF, lw, WorldDepth::Tested);
            let block_pos = [
                target[0].floor() as i32,
                target[1].floor() as i32,
                target[2].floor() as i32,
            ];
            let _ = render3d::draw_wireframe_box(
                event.draw,
                Aabb::from_block(block_pos),
                0xFF55_FFFF,
                2.5,
                WorldDepth::Tested,
            );
            if beam {
                let _ = render3d::draw_beacon_beam(
                    event.draw,
                    block_pos,
                    256,
                    0x8855_FFFF,
                    WorldDepth::Tested,
                );
            }
            let _ = render3d::draw_world_text(
                event.draw,
                [target[0], target[1] + 1.8, target[2]],
                label,
                0xFFFF_FFFF,
                1.2,
                WorldDepth::Tested,
            );
        }
        if let Some((segs, spots, labels, lw)) = corpse_draw {
            for (idx, seg) in segs.iter().enumerate() {
                let c = if idx == 0 { 0xFF55_FF55 } else { 0xAA55_FFFF };
                let _ = render3d::draw_line_strip(event.draw, seg, c, lw, WorldDepth::Tested);
            }
            for (label, pos) in spots {
                let _ = render3d::draw_wireframe_box(
                    event.draw,
                    Aabb::from_block(pos),
                    0xFFFF_AA00,
                    2.5,
                    WorldDepth::Tested,
                );
                if labels {
                    let _ = render3d::draw_world_text(
                        event.draw,
                        [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 1.6, f64::from(pos[2]) + 0.5],
                        label,
                        0xFFFF_AA00,
                        1.1,
                        WorldDepth::Tested,
                    );
                }
            }
        }
        if let Some((wps, show_lines, show_labels, lw)) = route_draw {
            if show_lines && wps.len() >= 2 {
                let pts: Vec<[f64; 3]> = wps
                    .iter()
                    .map(|(_, p, _)| [f64::from(p[0]) + 0.5, f64::from(p[1]) + 0.5, f64::from(p[2]) + 0.5])
                    .collect();
                let _ = render3d::draw_line_strip(event.draw, &pts, 0xFFAA_55FF, lw, WorldDepth::Tested);
            }
            for (label, pos, color) in wps {
                let _ = render3d::draw_wireframe_box(
                    event.draw,
                    Aabb::from_block(pos),
                    color,
                    2.5,
                    WorldDepth::Tested,
                );
                if show_labels {
                    let _ = render3d::draw_world_text(
                        event.draw,
                        [f64::from(pos[0]) + 0.5, f64::from(pos[1]) + 1.4, f64::from(pos[2]) + 0.5],
                        label,
                        color,
                        1.0,
                        WorldDepth::Tested,
                    );
                }
            }
        }
        if let Some((souls, labels, beam)) = enigma_draw {
            for (name, pos, dist) in souls {
                let bp = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
                let _ = render3d::draw_wireframe_box(
                    event.draw,
                    Aabb::from_block(bp),
                    0xFFAA_55FF,
                    2.5,
                    WorldDepth::Tested,
                );
                if beam {
                    let _ = render3d::draw_beacon_beam(
                        event.draw,
                        bp,
                        128,
                        0x66AA_55FF,
                        WorldDepth::Tested,
                    );
                }
                if labels {
                    let _ = render3d::draw_world_text(
                        event.draw,
                        [pos[0], pos[1] + 1.4, pos[2]],
                        format!("{name} ({dist:.0}m)"),
                        0xFFDD_99FF,
                        1.0,
                        WorldDepth::Tested,
                    );
                }
            }
        }
        if let Some((frames, outline)) = parkour_draw {
            for frame in frames {
                for (a, b, c) in frame.segments {
                    let _ = render3d::draw_line_strip(event.draw, &[a, b], c, 4.0, WorldDepth::Tested);
                }
                for bx in frame.boxes {
                    let _ = render3d::draw_filled_box(event.draw, bx.aabb, bx.color, WorldDepth::Tested);
                    if outline && !bx.moving {
                        let _ = render3d::draw_wireframe_box(
                            event.draw,
                            bx.aabb,
                            0xFF00_0000,
                            2.0,
                            WorldDepth::Tested,
                        );
                    }
                }
                for (a, b, target_box) in frame.shortcuts {
                    let _ = render3d::draw_line_strip(event.draw, &[a, b], 0xFFFF_0000, 3.0, WorldDepth::Tested);
                    let _ = render3d::draw_filled_box(event.draw, target_box, 0xCCFF_0000, WorldDepth::Tested);
                    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5 + 1.0, (a[2] + b[2]) * 0.5];
                    let _ = render3d::draw_world_text(
                        event.draw,
                        mid,
                        "Shortcut",
                        0xFFFF_5555,
                        1.4,
                        WorldDepth::Tested,
                    );
                }
            }
        }
        if let Some((boss, markers)) = vampire_draw {
            if let Some((bbox, can_steak)) = boss {
                let c = if can_steak { 0xCCFF_0058 } else { 0x997F_00FF };
                let _ = render3d::draw_styled_box(
                    event.draw,
                    bbox,
                    c,
                    BoxStyle::FilledOutline,
                    WorldDepth::Tested,
                );
            }
            for m in markers {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    m.aabb,
                    m.color,
                    BoxStyle::FilledOutline,
                    WorldDepth::Tested,
                );
                if m.beam {
                    let center = m.aabb.center();
                    let _ = render3d::draw_beacon_beam(
                        event.draw,
                        [center[0].floor() as i32, center[1].floor() as i32, center[2].floor() as i32],
                        96,
                        m.color,
                        WorldDepth::Tested,
                    );
                }
                let center = m.aabb.center();
                let _ = render3d::draw_world_text(
                    event.draw,
                    [center[0], m.aabb.max[1] + 0.6, center[2]],
                    m.label,
                    0xFFFF_5555,
                    1.2,
                    WorldDepth::Tested,
                );
            }
        }
        if let Some((step_marker, effigies)) = timecharm_draw {
            if let Some((title, pos)) = step_marker {
                let bp = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::from_block(bp),
                    0x8855_FFFF,
                    BoxStyle::FilledOutline,
                    WorldDepth::Tested,
                );
                let _ = render3d::draw_beacon_beam(
                    event.draw,
                    bp,
                    128,
                    0x6655_FFFF,
                    WorldDepth::Tested,
                );
                let _ = render3d::draw_world_text(
                    event.draw,
                    [pos[0] + 0.5, pos[1] + 2.0, pos[2] + 0.5],
                    title,
                    0xFF55_FFFF,
                    1.3,
                    WorldDepth::Tested,
                );
            }
            for (num, pos) in effigies {
                let bp = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::from_block(bp),
                    0xAAFF_5555,
                    BoxStyle::FilledOutline,
                    WorldDepth::Tested,
                );
                let _ = render3d::draw_world_text(
                    event.draw,
                    [pos[0] + 0.5, pos[1] + 2.0, pos[2] + 0.5],
                    format!("Effigy #{num}"),
                    0xFFFF_5555,
                    1.3,
                    WorldDepth::Tested,
                );
            }
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action != KeyAction::Press
            || host.mod_screen().is_some()
            || host.screen_title().is_some()
            || !host.playing()
        {
            return;
        }
        if host.key_mapping_matches(MOD_ID, KEY_OPEN_GUI, event.key, event.modifiers) {
            let files = host.config_files();
            {
                let mut st = self.lock_state();
                st.ensure_loaded(files);
                st.active_screen = ActiveScreen::ClickGui;
                st.pending_close = false;
            }
            if !host.mod_screen_open(MOD_ID) {
                self.lock_state().active_screen = ActiveScreen::None;
            }
            return;
        }

        if host.key_mapping_matches(MOD_ID, KEY_SEND_COORDS, event.key, event.modifiers) {
            let (enabled, channel, max_dist) = {
                let st = self.lock_state();
                (
                    st.config.module_enabled("send_coords", false),
                    SendChatChannel::from_choice(st.config.setting_choice(
                        "send_coords",
                        "chat",
                        3,
                        0,
                    )),
                    st.config
                        .setting_number("send_coords", "max_distance", 5.0, 300.0, 100.0)
                        as f32,
                )
            };
            if !enabled {
                return;
            }
            let now_ms = host.millis();
            let Some(hit) = host.raycast(max_dist) else {
                let _ = host.chat_line(Text::literal(format!(
                    "Feet: no block within {} blocks.",
                    max_dist as i32
                )));
                return;
            };
            let cmd = self.lock_state().send_coords.try_build_command(
                channel,
                [hit.block_x, hit.block_y, hit.block_z],
                now_ms,
            );
            if let Some(msg) = cmd {
                let _ = host.send_chat(&msg);
            }
            return;
        }

        if host.key_mapping_matches(MOD_ID, KEY_PCMD_RUN, event.key, event.modifiers) {
            let now_ms = host.millis();
            let actions = {
                let mut st = self.lock_state();
                if !st.config.module_enabled("party_commands", false) {
                    return;
                }
                let cfg = st.party_cmd_cfg();
                st.party_commands.run_newest(&cfg, now_ms)
            };
            dispatch_party_cmd_actions(host, actions);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let playing = host.playing();
        let now_ms = host.millis();
        let should_sync_session = {
            let mut st = self.lock_state();
            let RuntimeState {
                ticks,
                due_ticks_buf,
                ..
            } = &mut *st;
            ticks.advance_client_tick(due_ticks_buf);
            playing
                && (st.session_dirty
                    || st
                        .ticks
                        .client_ticks
                        .is_multiple_of(SESSION_SYNC_INTERVAL_TICKS))
        };

        let fresh_snapshot = should_sync_session.then(|| read_session_snapshot(host));

        // Process Ragnarock sound & held-weapon strength cache.
        let sound_fired = self.ragnarock_sound_pending.swap(false, Ordering::AcqRel);
        let rag_enabled = self.lock_state().config.module_enabled("ragnarock", false);
        let held_rag_strength = if rag_enabled && playing {
            host.local_held_stack(Hand::Main).and_then(|s| {
                (skyblock_item_id(&s).as_deref() == Some(RAG_ID))
                    .then(|| item_weapon_strength(&s, host))
            })
        } else {
            None
        };

        // Scan Superpairs container for Ultra Rare Book Alert.
        let ultra_rare_enabled = {
            let st = self.lock_state();
            st.config.module_enabled("ultra_rare_book_alert", false)
                && (st.location.current_area == Island::PrivateIsland
                    || st.location.current_area == Island::SinglePlayer)
        };
        let superpairs_hit = if ultra_rare_enabled && playing {
            match host.screen_title() {
                Some(title) if is_superpairs_title(&title) => {
                    let should_scan = self.lock_state().ultra_rare.on_superpairs_open(&title);
                    if should_scan && let Some(menu) = host.screen_menu() {
                        let count = menu.slot_count(host).unwrap_or(0);
                        let kinds = menu.slot_kinds(host).unwrap_or_default();
                        let extra = self.lock_state().ultra_rare.extra_items.clone();
                        let mut found = None;
                        for idx in 0..count {
                            if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                                continue;
                            }
                            let Some(Some(stack)) = menu.slot(host, idx) else {
                                continue;
                            };
                            let lore = item_lore_plain(&stack, host);
                            let id = skyblock_item_id(&stack);
                            let hover = item_hover_name_plain(&stack, host);
                            if let Some((name, is_book)) =
                                detect_ultra_rare_slot(&lore, id.as_deref(), &hover, &extra)
                            {
                                found = Some((name, is_book));
                                break;
                            }
                        }
                        found
                    } else {
                        None
                    }
                }
                _ => {
                    self.lock_state().ultra_rare.on_screen_closed();
                    None
                }
            }
        } else {
            None
        };

        // Phase 3 Kuudra per-tick updates (only allocates/scans when enabled & playing).
        let (
            armor_en,
            p5_en,
            rem_en,
            hit_en,
            sup_en,
            build_en,
            qol_en,
            block_boss_jump_en,
            kuudra_phase,
            in_kuudra_area,
            p5_in_lair,
        ) = {
            let st = self.lock_state();
            (
                st.config.module_enabled("armor_stacks", false),
                st.config.module_enabled("kuudra_p5_timer", false),
                st.config.module_enabled("kuudra_reminders", false),
                st.config.module_enabled("kuudra_hit_indicator", false),
                st.config.module_enabled("kuudra_supplies", false),
                st.config.module_enabled("kuudra_build", false),
                st.config.module_enabled("kuudra_qol", false),
                st.config.setting_bool("kuudra_qol", "block_boss_jump", false),
                st.kuudra_run.phase,
                st.location.is_current_area(&[Island::Kuudra]),
                st.p5_timer.in_lair(),
            )
        };
        let arrow_hit_fired = self.arrow_hit_sound_pending.swap(false, Ordering::AcqRel);
        let fero_pos = self
            .fero_sound_pos
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        let use_item_fired = self.outgoing_use_item.swap(false, Ordering::AcqRel);
        let release_fired = self.outgoing_release.swap(false, Ordering::AcqRel);
        let swing_fired = self.outgoing_swing.swap(false, Ordering::AcqRel);

        let armor_summary = if playing && (armor_en || rem_en) {
            let mut summary = ArmorPieceSummary::default();
            for stack in worn_armor_stacks(host).into_iter().flatten() {
                if let Some(id) = skyblock_item_id(&stack) {
                    if id.contains("TERROR_") {
                        summary.terror_count += 1;
                        if let Some(m) = parse_max_stacks_from_lore(&item_lore_plain(&stack, host)) {
                            summary.terror_max = if summary.terror_max == 0 {
                                m
                            } else {
                                summary.terror_max.min(m)
                            };
                        }
                    } else if id.contains("HOLLOW_") {
                        summary.hollow_count += 1;
                        if let Some(m) = parse_max_stacks_from_lore(&item_lore_plain(&stack, host)) {
                            summary.hollow_max = if summary.hollow_max == 0 {
                                m
                            } else {
                                summary.hollow_max.min(m)
                            };
                        }
                    }
                }
            }
            Some(summary)
        } else {
            None
        };

        let player_pos = if playing && (p5_en || rem_en || hit_en || sup_en || build_en || qol_en) {
            host.local_player().and_then(|p| p.entity().position(host))
        } else {
            None
        };
        let self_name = if playing && (p5_en || sup_en || build_en) {
            host.local_player().and_then(|p| p.entity().name(host))
        } else {
            None
        };
        let kuudra_scan = if playing && in_kuudra_area && (p5_en || rem_en || hit_en || sup_en || build_en || qol_en) {
            player_pos.map(|pp| scan_kuudra_world(host, pp))
        } else {
            None
        };
        let (qol_in_lava, qol_held_id) = if playing && in_kuudra_area && qol_en {
            let in_lava = host
                .local_player()
                .and_then(|p| p.entity().is_in_lava(host))
                .unwrap_or(false);
            let held_id = host
                .local_held_stack(Hand::Main)
                .and_then(|s| skyblock_item_id(&s));
            (in_lava, held_id)
        } else {
            (false, None)
        };
        let sample_danger = (p5_en && p5_in_lair)
            || (qol_en
                && block_boss_jump_en
                && matches!(
                    kuudra_phase,
                    features::kuudra::state::KuudraPhase::BossP4
                        | features::kuudra::state::KuudraPhase::BossP5
                ));
        let underfoot_danger = if playing && in_kuudra_area && sample_danger {
            if let (Some(pp), Some(level)) = (player_pos, host.client_session().client_level()) {
                let bx = pp[0].floor() as i32;
                let bz = pp[2].floor() as i32;
                let mut y = pp[1].floor() as i32;
                let mut found = None;
                for _ in 0..16 {
                    let Some(bk) = level.block(host, [bx, y, bz]) else {
                        break;
                    };
                    let id = bk.id(host);
                    if id == "minecraft:air" || id == "minecraft:cave_air" {
                        y -= 1;
                        continue;
                    }
                    if let Some(phase) = terracotta_danger_phase(&id) {
                        found = Some(([bx, y, bz], phase));
                    }
                    break;
                }
                found
            } else {
                None
            }
        } else {
            None
        };
        let has_blindness = if playing && rem_en {
            host.local_player()
                .and_then(|p| host.living(p.entity()))
                .and_then(|l| l.effects(host))
                .is_some_and(|effs| effs.iter().any(|e| e.id.id(host) == "minecraft:blindness"))
        } else {
            false
        };
        let poison_summary = if playing && hit_en {
            host.local_player()
                .and_then(|p| p.inventory(host))
                .map(|inv| {
                    let pairs: Vec<(String, u32)> = inv
                        .iter()
                        .filter_map(|s| skyblock_item_id(s).map(|id| (id, s.count())))
                        .collect();
                    let refs: Vec<(&str, u32)> =
                        pairs.iter().map(|(id, c)| (id.as_str(), *c)).collect();
                    arrow_poison_summary(&refs)
                })
        } else {
            None
        };
        let main_hand_id = if playing && hit_en && (use_item_fired || release_fired || swing_fired) {
            host.local_held_stack(Hand::Main)
                .and_then(|s| skyblock_item_id(&s))
        } else {
            None
        };
        let cam_for_spray = if playing && hit_en && use_item_fired {
            host.camera()
        } else {
            None
        };

        let files = host.config_files();
        let (rag_actions, pcmd_send, hit_actions, danger_sound, close_server_screen, shop_click_slot) = {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            if let Some(snap) = fresh_snapshot {
                if let Some(latency) = snap.latency_ms {
                    st.server_metrics.on_ping_sample(latency);
                }
                st.location.update_from_session(&snap);
                st.session = snap;
                st.session_dirty = false;
            }
            if let Some(summary) = armor_summary {
                st.last_armor_summary = summary;
            }
            if armor_en {
                let sum = st.last_armor_summary;
                st.armor_stacks.on_tick(&sum);
                if arrow_hit_fired {
                    st.armor_stacks.on_arrow_hit(&sum);
                }
            }
            let kuudra_info = kuudra_scan.as_ref().and_then(|s| s.kuudra.as_ref());
            if let Some(k) = kuudra_info {
                if let Some(prev) = st.last_kuudra_pos {
                    st.last_kuudra_vel = [k.pos[0] - prev[0], k.pos[1] - prev[1], k.pos[2] - prev[2]];
                }
                st.last_kuudra_bbox = Some(k.bbox);
                st.last_kuudra_hp = Some(k.health);
            } else {
                st.last_kuudra_bbox = None;
                st.last_kuudra_vel = [0.0; 3];
                st.last_kuudra_hp = None;
            }
            st.last_kuudra_pos = kuudra_info.map(|k| k.pos);
            if in_kuudra_area && (rem_en || hit_en) {
                let chest_id = host
                    .local_equipment(EquipmentSlot::Chest)
                    .and_then(|s| skyblock_item_id(&s));
                let head_id = host
                    .local_equipment(EquipmentSlot::Head)
                    .and_then(|s| skyblock_item_id(&s));
                st.wearing_tux = chest_id.as_deref().is_some_and(is_tuxedo_chestplate);
                st.hit_indicator.wearing_archfiend =
                    head_id.as_deref().is_some_and(is_archfiend_helmet);
                if use_item_fired
                    && host
                        .local_held_stack(Hand::Main)
                        .and_then(|s| skyblock_item_id(&s))
                        .is_some_and(|id| id == "FIRE_VEIL_WAND")
                {
                    st.hit_indicator.on_fire_veil(now_ms);
                }
            }
            if let Some(pp) = player_pos {
                st.last_player_pos = Some(pp);
            }
            st.kuudra_in_lava = qol_in_lava;
            st.kuudra_held_id = qol_held_id;
            st.kuudra_in_danger_zone = underfoot_danger.is_some();
            if let Some(scan) = &kuudra_scan {
                st.kuudra_cannons = scan.cannons.clone();
            } else if !in_kuudra_area {
                st.kuudra_cannons.clear();
            }
            if qol_en && st.config.setting_bool("kuudra_qol", "auto_requeue", false) {
                if let Some(cmd) = st.kuudra_requeue.poll_command(now_ms) {
                    let key = format!("requeue:{}", st.kuudra_run.run_id);
                    st.kuudra_run.outbox.enqueue(key, cmd, now_ms);
                }
            } else {
                st.kuudra_requeue.on_party_leave();
            }
            let qol_active = in_kuudra_area && qol_en;
            self.kuudra_qol_in_kuudra
                .store(qol_active, Ordering::Release);
            self.kuudra_qol_hide_boss_bar.store(
                qol_active && st.config.setting_bool("kuudra_qol", "hide_boss_bar", false),
                Ordering::Release,
            );
            self.kuudra_qol_hide_title.store(
                qol_active && st.config.setting_bool("kuudra_qol", "hide_damage_title", false),
                Ordering::Release,
            );
            self.kuudra_qol_hide_explosions.store(
                qol_active && st.config.setting_bool("kuudra_qol", "hide_explosions", false),
                Ordering::Release,
            );
            self.kuudra_qol_hide_stands.store(
                qol_active && st.config.setting_bool("kuudra_qol", "hide_armor_stands", false),
                Ordering::Release,
            );
            self.kuudra_qol_block_jump.store(
                qol_active
                    && st.config.setting_bool("kuudra_qol", "block_boss_jump", false)
                    && qol::should_block_boss_jump(
                        true,
                        st.kuudra_run.phase,
                        st.kuudra_in_danger_zone,
                    ),
                Ordering::Release,
            );
            let close_server_screen = std::mem::take(&mut st.pending_close_server_screen);
            let shop_click_slot = st.pending_shop_click_slot.take();
            let build_active = in_kuudra_area && build_en;
            self.kuudra_build_active.store(build_active, Ordering::Release);
            self.ballista_sound_replace.store(
                build_active
                    && st
                        .config
                        .setting_bool("kuudra_build", "ballista_sound_replace", true),
                Ordering::Release,
            );
            if build_active && let Some(scan) = &kuudra_scan {
                st.kuudra_elle_pos = scan.elle_pos;
                st.kuudra_fresh_ids = scan
                    .player_positions
                    .iter()
                    .map(|(id, name, _)| (*id, name.clone()))
                    .collect();
                let mut overall = st.kuudra_build.overall_pct;
                let mut pile_pcts = st.kuudra_build.piles;
                for stand in &scan.armor_stands {
                    if let Some(pct) = build::parse_build_pct(&stand.name) {
                        if stand.name.to_ascii_lowercase().contains("progress") {
                            overall = pct;
                        } else if let Some((idx, _)) = st
                            .kuudra_waypoints
                            .piles
                            .iter()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| {
                                let da = (a[0] - stand.pos[0]).powi(2) + (a[2] - stand.pos[2]).powi(2);
                                let db = (b[0] - stand.pos[0]).powi(2) + (b[2] - stand.pos[2]).powi(2);
                                da.total_cmp(&db)
                            })
                        {
                            pile_pcts[idx] = Some(pct);
                        }
                    }
                }
                st.kuudra_build.update_progress(overall, pile_pcts, now_ms);
            }
            if in_kuudra_area {
                let sidebar = st.session.sidebar_lines.clone();
                st.kuudra_run.update_tier_from_sidebar(&sidebar);
                if st.config.module_enabled("kuudra_trackers", false) {
                    let tab = st.session.tab_entries.clone();
                    if st.kuudra_trackers.chests.sync_from_tab(&tab) {
                        st.kuudra_trackers.dirty_chests = true;
                    }
                }
                if let Some(k) = kuudra_info {
                    st.kuudra_run.on_kuudra_y(k.pos[1], now_ms);
                }
            }
            if sup_en && in_kuudra_area {
                if let Some(bar) = st.session.action_bar.clone() {
                    st.kuudra_supplies.on_action_bar(&bar, now_ms);
                }
                if let (Some(scan), Some(pp)) = (&kuudra_scan, player_pos) {
                    st.kuudra_supplies.on_entities(
                        scan.crates.clone(),
                        scan.giants.clone(),
                        scan.tentacles.clone(),
                        pp,
                        now_ms,
                    );
                }
            }
            if st.config.module_enabled("kuudra_pearls", false) && in_kuudra_area {
                let tps = st.server_metrics.average_tps();
                st.kuudra_pearls.update_tps(tps);
                if use_item_fired
                    && let Some(pp) = player_pos
                    && host
                        .local_held_stack(Hand::Main)
                        .is_some_and(|s| s.item().id(host) == "minecraft:ender_pearl")
                    && st
                        .config
                        .setting_bool("kuudra_pearls", "double_pearl", true)
                {
                    st.kuudra_pearls.on_pearl_thrown(now_ms, pp);
                }
            }
            let danger_sound = if p5_en {
                st.p5_timer.on_tick(now_ms);
                if let Some(progress) = st
                    .session
                    .boss_bars
                    .iter()
                    .find(|b| b.name.contains("Kuudra"))
                    .map(|b| b.progress)
                {
                    st.p5_timer
                        .on_boss_bar_progress(progress, now_ms, in_kuudra_area);
                }
                if let Some(pp) = player_pos {
                    st.p5_timer.on_player_pos(pp, now_ms, in_kuudra_area);
                }
                if let Some(k) = kuudra_info {
                    st.p5_timer.on_kuudra_pos(k.pos[1]);
                }
                let sound_on = st
                    .config
                    .setting_bool("kuudra_p5_timer", "danger_sound", true);
                let (d_text, play_bass) =
                    st.p5_timer.update_danger(underfoot_danger, now_ms, sound_on);
                st.last_danger_text = d_text;
                if let Some(scan) = &kuudra_scan {
                    st.p5_timer.track_solo(
                        &scan.players,
                        self_name.as_deref(),
                        kuudra_info.map(|k| (k.id, k.health)),
                        now_ms,
                    );
                    if st
                        .config
                        .setting_bool("kuudra_p5_timer", "solo_announce", false)
                    {
                        let RuntimeState {
                            p5_timer,
                            kuudra_run,
                            ..
                        } = &mut *st;
                        p5_timer.solo_announced(&mut kuudra_run.outbox, now_ms);
                    }
                }
                play_bass
            } else {
                false
            };
            if rem_en {
                let arrive_dist = st
                    .config
                    .setting_number("kuudra_reminders", "arrive_dist", 1.0, 10.0, 3.0);
                let line_dur = st
                    .config
                    .setting_number("kuudra_reminders", "line_duration", 5.0, 120.0, 60.0);
                let second_en = st
                    .config
                    .setting_bool("kuudra_reminders", "second_supply_line", true);
                if let Some(pp) = player_pos {
                    st.reminders.on_tick(
                        pp,
                        has_blindness,
                        now_ms,
                        arrive_dist,
                        line_dur,
                        second_en,
                    );
                    st.last_stomach_hp = if in_kuudra_area && is_in_stomach(pp) {
                        kuudra_info.map(|k| k.health).or_else(|| {
                            st.session
                                .boss_bars
                                .iter()
                                .find(|b| b.name.to_ascii_lowercase().contains("kuudra"))
                                .map(|b| b.progress.clamp(0.0, 1.0) * 100_000.0)
                        })
                    } else {
                        None
                    };
                }
            }
            let hit_actions = if hit_en {
                let cfg = st.hit_indicator_cfg();
                let ping = st.server_metrics.average_ping_ms();
                let mut acts = Vec::new();
                if let Some(sum) = poison_summary {
                    st.last_poison_summary = sum;
                }
                let has_twilight = st.last_poison_summary.0 > 0;
                if use_item_fired
                    && main_hand_id.as_deref() == Some(SPRAY_ID)
                    && let Some(cam) = &cam_for_spray
                {
                    let eye = [
                        cam.position[0],
                        cam.position[1] + f64::from(cam.eye_height),
                        cam.position[2],
                    ];
                    acts.extend(st.hit_indicator.on_use_ice_spray(
                        SprayRay {
                            origin: cam.position,
                            eye,
                            yaw_deg: cam.yaw,
                            pitch_deg: cam.pitch,
                        },
                        kuudra_info.map(|k| k.bbox),
                        ping,
                        now_ms,
                        &cfg,
                    ));
                }
                if (release_fired || swing_fired)
                    && let Some(id) = main_hand_id.as_deref()
                {
                    st.hit_indicator.on_bow_shot(id, has_twilight, &cfg);
                }
                let RuntimeState {
                    hit_indicator,
                    kuudra_run,
                    ..
                } = &mut *st;
                if let (Some(sp), Some(pp)) = (fero_pos, player_pos) {
                    acts.extend(hit_indicator.on_fero_sound(
                        pp,
                        sp,
                        now_ms,
                        &cfg,
                        &mut kuudra_run.outbox,
                    ));
                }
                let arrow_pairs: Vec<(u32, [f64; 3])> = kuudra_scan
                    .as_ref()
                    .map(|scan| scan.arrows.iter().map(|a| (a.id, a.pos)).collect())
                    .unwrap_or_default();
                acts.extend(hit_indicator.on_tick(
                    kuudra_info.map(|k| (k.bbox, k.health)),
                    &arrow_pairs,
                    ping,
                    now_ms,
                    &cfg,
                    &mut kuudra_run.outbox,
                ));
                acts
            } else {
                Vec::new()
            };

            let rag_actions = if rag_enabled {
                if let Some(strength) = held_rag_strength {
                    st.ragnarock.on_held_item(Some(RAG_ID), strength, now_ms);
                }
                if sound_fired {
                    let cfg = st.ragnarock_cfg();
                    st.ragnarock.on_sound(
                        held_rag_strength.is_some(),
                        held_rag_strength.unwrap_or(0.0),
                        now_ms,
                        &cfg,
                    )
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            };

            let pcmd_send = if st.config.module_enabled("party_commands", false) {
                st.party_commands.tick_outbox(now_ms)
            } else {
                None
            };
            let pcmd_send = pcmd_send.or_else(|| st.kuudra_run.outbox.poll(now_ms));

            (rag_actions, pcmd_send, hit_actions, danger_sound, close_server_screen, shop_click_slot)
        };

        // Phase 4 per-tick updates (read-only host queries outside the state lock).
        let (
            ether_en,
            nav_en,
            corpse_path_en,
            route_en,
            crux_en,
            dance_en,
            enigma_en,
            parkour_en,
            vampire_en,
            mob_bars_en,
            fix_wither,
            tick_num,
        ) = {
            let st = self.lock_state();
            let v_en = st.config.module_enabled("vampire_slayer", false);
            let fw = v_en
                && st
                    .config
                    .setting_bool("vampire_slayer", "fix_sound_spam", true)
                && st.location.is_current_area(&[Island::Rift]);
            (
                st.config.module_enabled("etherwarp_aim", false),
                st.config.module_enabled("navigation", false),
                st.config.module_enabled("corpse_pathfinder", false),
                st.config.module_enabled("route_guide", false),
                st.config.module_enabled("crux_talisman", false),
                st.config.module_enabled("dance_room_helper", false),
                st.config.module_enabled("enigma_souls", false),
                st.config.module_enabled("mirrorverse_parkour", false),
                v_en,
                st.config.module_enabled("mob_health_bars", false),
                fw,
                st.ticks.client_ticks,
            )
        };
        self.current_client_tick.store(tick_num, Ordering::Release);
        self.fix_vampire_sound_spam.store(fix_wither, Ordering::Release);

        let any_p4 = ether_en
            || nav_en
            || corpse_path_en
            || route_en
            || crux_en
            || dance_en
            || enigma_en
            || parkour_en
            || vampire_en
            || mob_bars_en;
        let p4_player_pos = if playing && any_p4 {
            host.local_player().and_then(|p| p.entity().position(host))
        } else {
            None
        };
        let p4_on_ground = if playing && parkour_en {
            host.local_player()
                .and_then(|p| p.entity().on_ground(host))
                .unwrap_or(false)
        } else {
            false
        };

        let ether_result = if playing && ether_en {
            let only_sneak = self
                .lock_state()
                .config
                .setting_bool("etherwarp_aim", "only_sneaking", true);
            let sneaking = host
                .local_player()
                .and_then(|p| p.entity().is_shift_key_down(host))
                .unwrap_or(false);
            if (!only_sneak || sneaking)
                && let Some(range) = host
                    .local_held_stack(Hand::Main)
                    .and_then(|s| etherwarp_range(&s))
                && let Some(cam) = host.camera()
                && let Some(level) = host.client_session().client_level()
            {
                let eye = [
                    cam.position[0],
                    cam.position[1] + f64::from(cam.eye_height),
                    cam.position[2],
                ];
                etherwarp_aim::raycast_etherwarp(eye, cam.yaw, cam.pitch, range, |pos| {
                    let Some(bk) = level.block(host, pos) else {
                        return etherwarp_aim::BlockKind::Passable;
                    };
                    let id = bk.id(host);
                    let has_col = !host.block_collision(pos).is_empty();
                    etherwarp_aim::classify_block_id(&id, has_col)
                })
            } else {
                None
            }
        } else {
            None
        };

        let crux_update = if playing && crux_en && tick_num.is_multiple_of(40) {
            let (compact, show_bonuses, in_rift) = {
                let st = self.lock_state();
                let mirrorverse = st
                    .session
                    .sidebar_lines
                    .iter()
                    .any(|l| l.contains("Mirrorverse"));
                (
                    st.config
                        .setting_bool("crux_talisman", "compact_when_maxed", false),
                    st.config
                        .setting_bool("crux_talisman", "show_bonuses", true),
                    st.location.is_current_area(&[Island::Rift]) && !mirrorverse,
                )
            };
            if in_rift {
                let mut found_lines = Vec::new();
                if let Some(inv) = host.local_player().and_then(|p| p.inventory(host)) {
                    for stack in &inv {
                        if skyblock_item_id(stack)
                            .is_some_and(|id| id.starts_with("CRUX_TALISMAN"))
                        {
                            let lore = item_lore_plain(stack, host);
                            let snap = parse_crux_talisman_lore(&lore);
                            found_lines = format_crux_hud(&snap, compact, show_bonuses);
                            break;
                        }
                    }
                }
                Some(found_lines)
            } else {
                Some(Vec::new())
            }
        } else {
            None
        };

        let dance_events: Vec<DanceSoundEvent> = if dance_en {
            let mut q = self
                .dance_sound_queue
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if q.is_empty() {
                Vec::new()
            } else {
                std::mem::take(&mut *q)
            }
        } else {
            let mut q = self
                .dance_sound_queue
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            q.clear();
            Vec::new()
        };

        let mob_bar_scan = if playing && mob_bars_en && tick_num.is_multiple_of(2) {
            if let (Some(pp), Some(level)) = (p4_player_pos, host.client_session().client_level()) {
                let max_d = self
                    .lock_state()
                    .config
                    .setting_number("mob_health_bars", "max_distance", 8.0, 64.0, 32.0);
                let self_id = host.local_player().map(|p| p.entity().id());
                let min = [pp[0] - max_d, pp[1] - max_d, pp[2] - max_d];
                let max = [pp[0] + max_d, pp[1] + max_d, pp[2] + max_d];
                let mut stands: Vec<([f64; 3], String, f64, f64)> = Vec::new();
                let mut mobs = Vec::new();
                if let Some(entities) = level.entities_in(host, min, max) {
                    for ent in &entities {
                        let kind = ent
                            .kind(host)
                            .map(|k| k.id(host))
                            .unwrap_or_default();
                        if kind == "minecraft:armor_stand" {
                            if let Ok(Some(txt)) = ent.custom_name(host)
                                && let Ok(plain) = host.text_string(&txt)
                                && let Some(pos) = ent.position(host)
                                && let Some((name, hp, max_hp)) =
                                    mob_health_bars::parse_skyblock_mob_hp(&plain)
                            {
                                stands.push((pos, name, hp, max_hp));
                            }
                            continue;
                        }
                        if Some(ent.id()) == self_id {
                            continue;
                        }
                        if host
                            .client_entity_flags(*ent)
                            .is_some_and(|f| f.invisible)
                        {
                            continue;
                        }
                        let Some(snap) = host.client_living_snapshot(*ent) else {
                            continue;
                        };
                        if snap.alive == Some(false) {
                            continue;
                        }
                        let (Some(hp), Some(max_hp)) = (snap.health, snap.max_health) else {
                            continue;
                        };
                        if max_hp <= 0.0 {
                            continue;
                        }
                        let Some(bbox) = ent.bounding_box(host) else {
                            continue;
                        };
                        let name = ent.name(host).unwrap_or_default();
                        mobs.push((bbox, name, f64::from(hp), f64::from(max_hp)));
                    }
                }
                let mut entries = Vec::with_capacity(mobs.len());
                for (bbox, fallback_name, fallback_hp, fallback_max) in mobs {
                    let cx = (bbox[0][0] + bbox[1][0]) * 0.5;
                    let cz = (bbox[0][2] + bbox[1][2]) * 0.5;
                    let matched = stands.iter().find(|(sp, _, _, _)| {
                        (sp[0] - cx).abs() < 1.5
                            && (sp[2] - cz).abs() < 1.5
                            && sp[1] >= bbox[0][1] - 0.5
                            && sp[1] <= bbox[1][1] + 2.5
                    });
                    let (name, hp, max_hp) = match matched {
                        Some((_, n, h, m)) => (n.clone(), *h, *m),
                        None => (fallback_name, fallback_hp, fallback_max),
                    };
                    entries.push(MobBarEntry {
                        anchor: [cx, bbox[1][1] + 0.35, cz],
                        name,
                        hp,
                        max_hp,
                    });
                }
                Some(entries)
            } else {
                None
            }
        } else {
            None
        };

        let vampire_scan = if playing && vampire_en && tick_num.is_multiple_of(2) {
            let in_rift = self
                .lock_state()
                .location
                .is_current_area(&[Island::Rift]);
            if in_rift
                && let (Some(pp), Some(level)) =
                    (p4_player_pos, host.client_session().client_level())
            {
                let min = [pp[0] - 24.0, pp[1] - 12.0, pp[2] - 24.0];
                let max = [pp[0] + 24.0, pp[1] + 12.0, pp[2] + 24.0];
                let mut boss_cand: Option<(u32, Aabb)> = None;
                let mut steak_tag = false;
                let mut twinclaws_tag = false;
                let mut markers = Vec::new();
                if let Some(entities) = level.entities_in(host, min, max) {
                    for ent in &entities {
                        let kind = ent.kind(host).map(|k| k.id(host)).unwrap_or_default();
                        if kind == "minecraft:armor_stand" {
                            if let Ok(Some(txt)) = ent.custom_name(host)
                                && let Ok(plain) = host.text_string(&txt)
                            {
                                if is_steakable_tag(&plain) {
                                    steak_tag = true;
                                }
                                if is_twinclaws_tag(&plain) {
                                    twinclaws_tag = true;
                                }
                                if let Some(eff) = classify_effect_tag(&plain)
                                    && let Some(pos) = ent.position(host)
                                {
                                    let (label, color) = match eff {
                                        VampireEffect::Ichor => ("Ichor", 0xC764_0058),
                                        VampireEffect::Spring => ("Spring", 0xC788_00AA),
                                    };
                                    markers.push(VampireMarker {
                                        aabb: Aabb::from_block([
                                            pos[0].floor() as i32,
                                            pos[1].floor() as i32,
                                            pos[2].floor() as i32,
                                        ]),
                                        label,
                                        color,
                                        beam: matches!(eff, VampireEffect::Ichor),
                                    });
                                }
                            }
                        } else if boss_cand.is_none()
                            && let Some(name) = ent.name(host)
                            && is_bloodfiend_name(&name)
                            && let Some(bb) = ent.bounding_box(host)
                        {
                            boss_cand = Some((ent.id(), Aabb::new(bb[0], bb[1])));
                        }
                    }
                }
                Some((boss_cand.map(|(id, bb)| (id, bb, steak_tag)), twinclaws_tag, markers))
            } else {
                None
            }
        } else {
            None
        };

        let corpse_scan = if playing && corpse_path_en && tick_num.is_multiple_of(10) {
            let in_shaft = self
                .lock_state()
                .location
                .is_current_area(&[Island::Mineshaft]);
            if in_shaft
                && let (Some(pp), Some(level)) =
                    (p4_player_pos, host.client_session().client_level())
            {
                let min = [pp[0] - 64.0, pp[1] - 32.0, pp[2] - 64.0];
                let max = [pp[0] + 64.0, pp[1] + 32.0, pp[2] + 64.0];
                let mut found = Vec::new();
                if let Some(entities) = level.entities_in(host, min, max) {
                    for ent in &entities {
                        let kind = ent.kind(host).map(|k| k.id(host)).unwrap_or_default();
                        if kind != "minecraft:armor_stand" {
                            continue;
                        }
                        if let Ok(Some(txt)) = ent.custom_name(host)
                            && let Ok(plain) = host.text_string(&txt)
                            && (plain.contains("Frozen Corpse")
                                || plain.contains("Lapis Corpse")
                                || plain.contains("Tungsten Corpse")
                                || plain.contains("Umber Corpse")
                                || plain.contains("Vanguard Corpse"))
                            && let Some(pos) = ent.position(host)
                        {
                            found.push((
                                plain,
                                [
                                    pos[0].floor() as i32,
                                    pos[1].floor() as i32,
                                    pos[2].floor() as i32,
                                ],
                            ));
                        }
                    }
                }
                Some(found)
            } else {
                None
            }
        } else {
            None
        };

        let corpse_solve_input = if playing && corpse_path_en {
            let st = self.lock_state();
            if st.corpse_path.dirty
                && tick_num.saturating_sub(st.corpse_path.last_solve_tick) >= 10
                && let Some(pp) = p4_player_pos
            {
                let targets = st.corpse_path.active_spots();
                (!targets.is_empty()).then_some((pp, targets))
            } else {
                None
            }
        } else {
            None
        };
        let corpse_tour_out = corpse_solve_input.and_then(|(pp, targets)| {
            let level = host.client_session().client_level()?;
            let start = [
                pp[0].floor() as i32,
                pp[1].floor() as i32,
                pp[2].floor() as i32,
            ];
            let mut pts = Vec::with_capacity(targets.len() + 1);
            pts.push(start);
            for &(_, p) in &targets {
                pts.push(p);
            }
            let grid = VoxelGrid::from_sampler(&pts, 8, 6, 8, |pos| {
                let Some(bk) = level.block(host, pos) else {
                    return corpse_pathfinder::UNLOADED;
                };
                let id = bk.id(host);
                let max_y = host
                    .block_collision(pos)
                    .into_iter()
                    .map(|b| b[4])
                    .reduce(f64::max);
                corpse_pathfinder::classify_voxel(&id, max_y)
            });
            Some(corpse_pathfinder::solve_tour(&grid, start, &targets, 60_000))
        });

        let route_update = if playing && route_en && tick_num.is_multiple_of(10) {
            let in_dungeon = self
                .lock_state()
                .location
                .is_current_area(&[Island::Dungeon]);
            if in_dungeon
                && let (Some(pp), Some(level)) =
                    (p4_player_pos, host.client_session().client_level())
            {
                let mut st = self.lock_state();
                let floor = route_guide::detect_dungeon_floor(&st.session.sidebar_lines);
                st.route_guide.floor = floor;
                st.route_guide.in_boss = route_guide::is_in_boss_area(floor, pp[0], pp[2]);
                if !st.route_guide.in_boss {
                    st.route_guide.identify_and_update(
                        [
                            pp[0].floor() as i32,
                            pp[1].floor() as i32,
                            pp[2].floor() as i32,
                        ],
                        tick_num,
                        |pos| level.block(host, pos).map(|b| b.id(host)),
                    );
                }
            }
            false
        } else {
            false
        };
        let _ = route_update;

        let ur_notify = superpairs_hit.map(|(name, is_book)| {
                let trig = self.lock_state().ultra_rare.trigger(name, is_book, now_ms);
                let st = self.lock_state();
                (
                    trig,
                    st.config
                        .setting_bool("ultra_rare_book_alert", "sound", true),
                    st.config
                        .setting_bool("ultra_rare_book_alert", "chat", true),
                )
            });

        let timecharm_en = self
            .lock_state()
            .config
            .module_enabled("timecharm_guide", false);
        let timecharm_inv = if playing && timecharm_en && tick_num.is_multiple_of(20) {
            host.local_player()
                .and_then(|p| p.inventory(host))
                .map(|inv| {
                    let mut counts = std::collections::HashMap::new();
                    for stack in &inv {
                        if let Some(id) = skyblock_item_id(stack) {
                            *counts.entry(id).or_insert(0) += stack.count();
                        }
                    }
                    counts
                })
        } else {
            None
        };

        let files = host.config_files();
        let (
            should_close,
            pending_open,
            to_send,
            vamp_sound,
            nav_msg,
        ) = {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            st.last_player_pos = p4_player_pos;
            st.last_player_on_ground = p4_on_ground;
            st.etherwarp_hit = ether_result;
            if let Some(lines) = crux_update {
                st.crux.lines = lines;
            }
            if timecharm_en {
                let in_rift = st.location.is_current_area(&[Island::Rift]);
                if in_rift {
                    let RuntimeState {
                        repo, http_queue, ..
                    } = &mut *st;
                    repo.ensure_loaded("RiftEffigies", files, http_queue, false);
                    if st.timecharm.effigies.is_empty()
                        && let Some(j) = st.repo.get("RiftEffigies").cloned()
                    {
                        st.timecharm.effigies = parse_effigies_repo(&j);
                    }
                    if let Some(line) = st
                        .session
                        .sidebar_lines
                        .iter()
                        .find(|l| l.contains("Effigies:"))
                    {
                        st.timecharm.standing = standing_effigies(line);
                    }
                }
                if let Some(inv_counts) = timecharm_inv {
                    st.timecharm.on_inventory_counts(inv_counts);
                }
                if st.config.setting_bool("timecharm_guide", "auto_path", true)
                    && st.config.module_enabled("navigation", false)
                    && st.navigation.target.is_none()
                    && in_rift
                    && let Some(pp) = p4_player_pos
                    && let Some((_, step)) = st.timecharm.current()
                    && let Some(target) = step.pos
                {
                    st.navigation.start_to(target, step.title.to_owned(), pp);
                }
            }
            if let Some(bars) = mob_bar_scan {
                st.mob_bars.bars = bars;
            }
            if let Some(found_corpses) = corpse_scan {
                for (label, pos) in found_corpses {
                    st.corpse_path.register_corpse(&label, pos);
                }
            }
            if let Some(tour) = corpse_tour_out {
                st.corpse_path.tour = tour;
                st.corpse_path.dirty = false;
                st.corpse_path.last_solve_tick = tick_num;
            }
            let vamp_sound = if let Some((boss, twin, markers)) = vampire_scan {
                let sa = st.config.setting_bool("vampire_slayer", "steak_alert", true);
                let ta = st
                    .config
                    .setting_bool("vampire_slayer", "twinclaws_alert", true);
                let td = st
                    .config
                    .setting_number("vampire_slayer", "twinclaws_delay", 0.0, 1000.0, 0.0)
                    as u64;
                st.vampire.update_scan(
                    boss,
                    twin,
                    markers,
                    now_ms,
                    VampireScanConfig {
                        steak_alert: sa,
                        twinclaws_alert: ta,
                        twinclaws_delay_ms: td,
                    },
                )
            } else {
                false
            };

            if dance_en {
                let in_rift = st.location.is_current_area(&[Island::Rift]);
                if in_rift {
                    let RuntimeState {
                        repo, http_queue, ..
                    } = &mut *st;
                    repo.ensure_loaded("DanceRoomInstructions", files, http_queue, false);
                    if st.dance_room.instructions.is_empty()
                        && let Some(json) = st.repo.get("DanceRoomInstructions").cloned()
                    {
                        st.dance_room.load_from_repo(&json);
                    }
                }
                st.dance_room.on_tick(in_rift, p4_player_pos);
                for ev in dance_events {
                    st.dance_room.on_sound(ev);
                }
            }
            if enigma_en && st.location.is_current_area(&[Island::Rift]) {
                let RuntimeState {
                    repo, http_queue, ..
                } = &mut *st;
                repo.ensure_loaded("EnigmaSouls", files, http_queue, false);
                if st.enigma.souls.is_empty()
                    && let Some(json) = st.repo.get("EnigmaSouls").cloned()
                {
                    st.enigma.load_repo(&json);
                }
            }
            if parkour_en && st.location.is_current_area(&[Island::Rift]) {
                for name in [
                    "RiftLavaMazeParkour",
                    "RiftUpsideDownParkour",
                    "RiftTubulator",
                ] {
                    let RuntimeState {
                        repo, http_queue, ..
                    } = &mut *st;
                    repo.ensure_loaded(name, files, http_queue, false);
                }
                if st.parkour.lava_maze.is_none()
                    && let Some(j) = st.repo.get("RiftLavaMazeParkour").cloned()
                {
                    st.parkour.lava_maze =
                        ParkourCourse::from_json(&j, [0.0, 0.0, 0.0], 1.0, 1.5);
                }
                if st.parkour.upside_down.is_none()
                    && let Some(j) = st.repo.get("RiftUpsideDownParkour").cloned()
                {
                    st.parkour.upside_down =
                        ParkourCourse::from_json(&j, [0.0, 0.0, 0.0], 1.0, 1.5);
                }
                if st.parkour.tubulator.is_none()
                    && let Some(j) = st.repo.get("RiftTubulator").cloned()
                {
                    st.parkour.tubulator =
                        ParkourCourse::from_json(&j, [0.0, 0.0, 0.0], 1.0, 1.5);
                }
            }

            let mut nav_msg = None;
            if nav_en {
                let desired =
                    navigation::island_graph_name(st.location.current_area, &st.session.sidebar_lines);
                if desired != st.navigation.loaded_graph_name {
                    st.navigation.loaded_graph_name = desired;
                    st.navigation.graph = None;
                }
                if let Some(name) = desired {
                    let path = format!("island_graphs/{name}");
                    let RuntimeState {
                        repo, http_queue, ..
                    } = &mut *st;
                    repo.ensure_loaded(&path, files, http_queue, false);
                    if st.navigation.graph.is_none()
                        && let Some(json) = st.repo.get(&path).cloned()
                    {
                        st.navigation.graph = Graph::from_json(&json);
                        if let Some(pp) = p4_player_pos {
                            st.navigation.recompute_path(pp);
                        }
                    }
                }
                if let Some(pp) = p4_player_pos
                    && let Some(reached) = st.navigation.on_tick(pp)
                {
                    nav_msg = Some(format!("Feet: navigation reached {reached}!"));
                } else if st.config.setting_choice("navigation", "feedback_mode", 3, 0) == 1
                    && let Some(txt) = st.navigation.progress_text.clone()
                    && now_ms.saturating_sub(st.navigation.last_chat_ms) >= 1_000
                {
                    st.navigation.last_chat_ms = now_ms;
                    nav_msg = Some(format!("Feet: {txt}"));
                }
            }

            let need_prices = playing
                && (st.location.in_skyblock
                    || st.config.module_enabled("croesus_profit", false)
                    || st.config.module_enabled("sack_value", false)
                    || st.config.module_enabled("magical_power", false)
                    || st.config.module_enabled("item_list", false)
                    || st.config.module_enabled("corpse_profit", false));
            if need_prices {
                let RuntimeState {
                    prices, http_queue, ..
                } = &mut *st;
                prices.request_refresh(now_ms, false, http_queue);
            }

            let RuntimeState {
                http_queue,
                http_send_buf,
                ..
            } = &mut *st;
            http_queue.take_ready_to_send(http_send_buf);
            let to_send = if http_send_buf.is_empty() {
                Vec::new()
            } else {
                std::mem::take(http_send_buf)
            };
            st.flush_if_dirty(files);
            let close = st.pending_close;
            st.pending_close = false;
            (
                close,
                st.pending_open,
                to_send,
                vamp_sound,
                nav_msg,
            )
        };

        if vamp_sound {
            let _ = host.play_local_sound(
                &SoundPlay::ui("minecraft:block.note_block.pling").with_pitch(1.5),
                0,
            );
        }
        if let Some(msg) = nav_msg {
            let _ = host.chat_line(Text::literal(msg));
        }

        // Phase 6: PeachBlossom particles & LavaReplacement visibility refresh
        if playing && !host.is_paused() {
            let (peach_params, want_lava) = {
                let mut st = self.lock_state();
                let peach = if st.config.module_enabled("peach_blossom", false) {
                    let density = st
                        .config
                        .setting_number("peach_blossom", "density", 1.0, 60.0, 8.0)
                        as usize;
                    let radius = st
                        .config
                        .setting_number("peach_blossom", "radius", 2.0, 32.0, 12.0);
                    let height = st
                        .config
                        .setting_number("peach_blossom", "height", 2.0, 24.0, 8.0);
                    Some((density, radius, height, st.peach_rng.clone()))
                } else {
                    None
                };
                if peach.is_some() {
                    st.peach_rng.next_u64();
                }
                let lava_cfg = LavaReplaceConfig {
                    enabled: st.config.module_enabled("lava_replacement", false),
                    everywhere: st.config.setting_bool("lava_replacement", "everywhere", true),
                    in_kuudra: st.config.setting_bool("lava_replacement", "in_kuudra", false),
                    in_dungeons: st.config.setting_bool("lava_replacement", "in_dungeons", false),
                    in_crimson: st.config.setting_bool("lava_replacement", "in_crimson", false),
                };
                let want = lava_replacement::should_replace(&lava_cfg, st.location.current_area);
                (peach, want)
            };
            if let Some((density, radius, height, mut rng)) = peach_params
                && let Some(key) = *self
                    .cherry_particle_key
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                && let Some(pp) = host.local_player().and_then(|p| p.entity().position(host))
            {
                let opts = ParticleOptions::simple(key);
                for pos in peach_blossom::sample_petal_positions(pp, density, radius, height, &mut rng) {
                    let _ = host.add_particle(&opts, pos, [0.0, 0.0, 0.0]);
                }
            }
            if self.lava_active.swap(want_lava, Ordering::AcqRel) != want_lava {
                host.refresh_render_visibility();
            }
        }

        dispatch_ragnarock_actions(host, rag_actions);
        dispatch_hit_actions(host, hit_actions);
        if danger_sound {
            let _ = host.play_local_sound(
                &SoundPlay::ui("minecraft:block.note_block.bass").with_pitch(0.6),
                0,
            );
        }
        if let Some(cmd) = pcmd_send {
            let _ = host.send_chat(&cmd);
        }
        if close_server_screen {
            let _ = host.close_screen();
        }
        if let Some(slot_idx) = shop_click_slot
            && let Some(menu) = host.screen_menu()
        {
            let _ = menu.click(
                host,
                &[MenuClick::Pickup {
                    slot: Some(slot_idx),
                    button: MouseButton::Left,
                }],
            );
        }
        if let Some((trig, play_sound, send_chat)) = ur_notify {
            if play_sound {
                let _ = host.play_local_sound(
                    &SoundPlay::ui("minecraft:entity.ender_dragon.growl"),
                    0,
                );
            }
            if send_chat {
                let _ = host.chat_line(Text::literal(format!(
                    "You have uncovered an {}! You found: {}",
                    trig.label, trig.name
                )));
            }
        }

        if !to_send.is_empty() {
            let mut refused = Vec::new();
            for (token, url) in &to_send {
                if host.http_get(url, *token).is_err() {
                    refused.push(*token);
                }
            }
            let mut st = self.lock_state();
            for token in refused {
                st.http_queue.on_send_refused(token);
            }
            st.http_send_buf = to_send;
            st.http_send_buf.clear();
        }

        if should_close {
            host.mod_screen_close(MOD_ID);
        }
        if let Some((target, ticks_left)) = pending_open {
            {
                let mut st = self.lock_state();
                st.active_screen = target;
            }
            if host.mod_screen_open(MOD_ID) {
                self.lock_state().pending_open = None;
            } else {
                let mut st = self.lock_state();
                st.active_screen = ActiveScreen::None;
                st.pending_open = (ticks_left > 1).then_some((target, ticks_left - 1));
            }
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let now_ms = host.millis();
        let files = host.config_files();
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::HudEditor && host.mod_screen() == Some(MOD_ID) {
            return;
        }
        st.ensure_loaded(files);
        hud::render_huds(event.draw, &st.config);

        if st.config.module_enabled("cps_counter", false) {
            let show_max = st.config.setting_bool("cps_counter", "show_max", true);
            let show_avg = st.config.setting_bool("cps_counter", "show_average", true);
            let bg = st.config.setting_bool("cps_counter", "background", true);
            let lines = st.cps.hud_lines(now_ms, show_max, show_avg);
            let bg_color = bg.then_some(0x7300_0000);
            hud::render_lines_hud(event.draw, &CPS_HUD, &st.config, &lines, bg_color, 0xFFFF_FFFF);
        }

        if st.config.module_enabled("ragnarock", false)
            && let Some((title, subtitle, color)) = st.ragnarock.active_callout(now_ms)
        {
            hud::render_callout_hud(event.draw, &RAGNAROCK_HUD, &st.config, title, subtitle, color);
        }

        if st.config.module_enabled("ultra_rare_book_alert", false)
            && host.screen_title().is_none()
            && let Some((title, subtitle, color)) = st.ultra_rare.active_callout(now_ms)
        {
            hud::render_callout_hud(event.draw, &ULTRA_RARE_HUD, &st.config, title, subtitle, color);
        }

        if st.config.module_enabled("corpse_profit", false) {
            let only_glacite = st
                .config
                .setting_bool("corpse_profit", "only_in_glacite", true);
            if !only_glacite
                || in_glacite_area(st.location.current_area, &st.session.sidebar_lines)
            {
                let scope = CorpseScope::from_choice(st.config.setting_choice(
                    "corpse_profit",
                    "scope",
                    2,
                    0,
                ));
                let top_drops = st
                    .config
                    .setting_number("corpse_profit", "top_drops", 0.0, 10.0, 5.0)
                    as usize;
                let lines = st.corpse_profit.hud_lines(scope, top_drops, &st.prices);
                if !lines.is_empty() {
                    hud::render_lines_hud(
                        event.draw,
                        &CORPSE_PROFIT_HUD,
                        &st.config,
                        &lines,
                        Some(0x8811_131D),
                        0xFFFF_FFFF,
                    );
                }
            }
        }

        // Phase 3 Kuudra HUDs
        if st.config.module_enabled("armor_stacks", false) {
            let entries = st.armor_stacks.hud_lines(&st.last_armor_summary);
            if !entries.is_empty() {
                let at_max = entries.iter().any(|(_, m)| *m);
                let text = entries
                    .into_iter()
                    .map(|(s, _)| s)
                    .collect::<Vec<_>>();
                let color = if at_max { 0xFFFF_5555 } else { 0xFFFF_AA00 };
                hud::render_lines_hud(
                    event.draw,
                    &ARMOR_STACKS_HUD,
                    &st.config,
                    &text,
                    None,
                    color,
                );
            }
        }

        if st.config.module_enabled("kuudra_supplies", false)
            && st.location.is_current_area(&[Island::Kuudra])
        {
            if st
                .config
                .setting_bool("kuudra_supplies", "progress_hud", true)
            {
                let lines = st.kuudra_supplies.progress_lines();
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_SUPPLY_PROGRESS_HUD,
                    &st.config,
                    &lines,
                    Some(0x7300_0000),
                    0xFF55_FFFF,
                );
            }
            if st
                .config
                .setting_bool("kuudra_supplies", "priority_hud", true)
                && let Some(pp) = st.last_player_pos
            {
                let ranked = st.kuudra_supplies.crate_priority_order(pp);
                if !ranked.is_empty() {
                    let lines: Vec<String> = ranked
                        .iter()
                        .take(3)
                        .enumerate()
                        .map(|(rank, (_, d))| format!("#{} Crate ({d:.0}m)", rank + 1))
                        .collect();
                    hud::render_lines_hud(
                        event.draw,
                        &KUUDRA_CRATE_PRIORITY_HUD,
                        &st.config,
                        &lines,
                        Some(0x7300_0000),
                        0xFFFF_EE55,
                    );
                }
            }
            if st
                .config
                .setting_bool("kuudra_supplies", "smooth_pickup", true)
                && let Some(ratio) = st.kuudra_supplies.smooth_pickup_ratio(now_ms)
            {
                let filled = (ratio * 10.0).round() as usize;
                let bar = format!(
                    "Pickup [{}{}] {:.0}%",
                    "█".repeat(filled),
                    "░".repeat(10 - filled),
                    ratio * 100.0
                );
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_PICKUP_BAR_HUD,
                    &st.config,
                    &[bar],
                    Some(0x8810_1216),
                    0xFF55_FF55,
                );
            }
            if let Some((t, s, col)) = st.kuudra_supplies.active_alert(now_ms) {
                hud::render_callout_hud(
                    event.draw,
                    &KUUDRA_SUPPLY_ALERT_HUD,
                    &st.config,
                    t,
                    s,
                    col,
                );
            } else if let Some(pp) = st.last_player_pos {
                if st
                    .config
                    .setting_bool("kuudra_supplies", "tentacle_warn", true)
                    && let Some(d) = st.kuudra_supplies.tentacle_danger(pp, now_ms)
                {
                    hud::render_callout_hud(
                        event.draw,
                        &KUUDRA_SUPPLY_ALERT_HUD,
                        &st.config,
                        "TENTACLE RANGE!",
                        &format!("{d:.1}m away"),
                        0xFF5555,
                    );
                } else if st
                    .config
                    .setting_bool("kuudra_supplies", "giant_hitbox", true)
                    && st.kuudra_supplies.giant_pull_warning(pp)
                {
                    hud::render_callout_hud(
                        event.draw,
                        &KUUDRA_SUPPLY_ALERT_HUD,
                        &st.config,
                        "GIANT PULL!",
                        "Inside giant radius",
                        0xFFAA00,
                    );
                }
            }
        }

        if st.config.module_enabled("kuudra_pearls", false)
            && st.location.is_current_area(&[Island::Kuudra])
        {
            let ping = st.server_metrics.average_ping_ms();
            let cue = st.last_player_pos.and_then(|pp| {
                st.kuudra_pearls
                    .active_pearl_cue(pp, u64::from(ping), &st.kuudra_waypoints)
            });
            let lines = st.kuudra_pearls.hud_lines(cue.as_ref(), now_ms);
            if !lines.is_empty() {
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_PEARL_HUD,
                    &st.config,
                    &lines,
                    Some(0x8810_1216),
                    0xFFFF_55FF,
                );
            }
        }

        if st.config.module_enabled("kuudra_build", false)
            && st.location.is_current_area(&[Island::Kuudra])
        {
            if st.config.setting_bool("kuudra_build", "build_hud", true) {
                let lines = st.kuudra_build.hud_lines();
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_BUILD_HUD,
                    &st.config,
                    &lines,
                    Some(0x7300_0000),
                    0xFF55_FF55,
                );
            }
            if st.config.setting_bool("kuudra_build", "fresh_timers", true)
                && let Some(rem) = st.kuudra_build.self_fresh_remaining(now_ms)
            {
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_FRESH_HUD,
                    &st.config,
                    &[format!("FRESH {rem:.1}s")],
                    Some(0x8810_2810),
                    0xFF55_FF55,
                );
            }
        }

        if st.config.module_enabled("kuudra_trackers", false)
            && st.location.is_current_area(&[Island::Kuudra])
        {
            if st.config.setting_bool("kuudra_trackers", "splits_hud", true) {
                let lines = st.kuudra_trackers.splits_hud_lines(&st.kuudra_run, now_ms);
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_SPLITS_HUD,
                    &st.config,
                    &lines,
                    Some(0x7300_0000),
                    0xFF55_FFFF,
                );
            }
            if st.config.setting_bool("kuudra_trackers", "profit_hud", true) {
                let lines = st.kuudra_trackers.profit_hud_lines();
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_PROFIT_HUD,
                    &st.config,
                    &lines,
                    Some(0x7300_0000),
                    0xFF55_FF55,
                );
            }
            if st
                .config
                .setting_bool("kuudra_trackers", "chest_counter_hud", true)
            {
                let lines = st.kuudra_trackers.chest_hud_lines();
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_CHEST_COUNTER_HUD,
                    &st.config,
                    &lines,
                    Some(0x7300_0000),
                    0xFFFF_EE55,
                );
            }
            if let Some((msg, col)) = st.kuudra_trackers.active_notif(now_ms) {
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_NOTIF_HUD,
                    &st.config,
                    &[msg.to_owned()],
                    Some(0x8810_1216),
                    col,
                );
            }
        }

        if st.config.module_enabled("kuudra_p5_timer", false) {
            if let Some(cd) = st.p5_timer.countdown_text(now_ms) {
                hud::render_lines_hud(
                    event.draw,
                    &P5_COUNTDOWN_HUD,
                    &st.config,
                    &[cd],
                    None,
                    0xFFFF_EE55,
                );
            }
            if let Some(danger) = &st.last_danger_text {
                hud::render_lines_hud(
                    event.draw,
                    &P5_DANGER_HUD,
                    &st.config,
                    std::slice::from_ref(danger),
                    Some(0x8822_0000),
                    0xFFFF_5555,
                );
            }
            if let Some(solo) = st.p5_timer.solo_text(now_ms) {
                hud::render_lines_hud(
                    event.draw,
                    &SOLO_DPS_HUD,
                    &st.config,
                    &[solo],
                    Some(0x7300_0000),
                    0xFFFF_6666,
                );
            }
            if st
                .config
                .setting_bool("kuudra_p5_timer", "kuudra_hp_hud", true)
                && let Some(hp) = st.last_kuudra_hp
            {
                let (pct, col) = kuudra_hp_summary(hp, 100_000.0);
                let dist_txt = match (st.last_player_pos, st.last_kuudra_pos) {
                    (Some(pp), Some(kp)) => format!(" ({:.0}m)", kuudra_distance(pp, kp)),
                    _ => String::new(),
                };
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_HP_HUD,
                    &st.config,
                    &[format!("Kuudra: {pct:.1}%{dist_txt}")],
                    Some(0x7300_0000),
                    col,
                );
            }
            if st
                .config
                .setting_bool("kuudra_p5_timer", "kuudra_direction", true)
                && let Some(kp) = st.last_kuudra_pos
            {
                let dir = kuudra_direction(kp);
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_DIRECTION_HUD,
                    &st.config,
                    &[dir.label().to_owned()],
                    Some(0x7300_0000),
                    0xFF00_0000 | dir.color(),
                );
            }
        }

        if st.config.module_enabled("kuudra_reminders", false) {
            if st.config.setting_bool("kuudra_reminders", "tux_warning", true) && st.wearing_tux {
                hud::render_callout_hud(
                    event.draw,
                    &KUUDRA_REMINDER_HUD,
                    &st.config,
                    "TUXEDO EQUIPPED!",
                    "Check armor before starting",
                    0xFF5555,
                );
            }
            if st
                .config
                .setting_bool("kuudra_reminders", "fast_dps_warning", true)
                && let Some(hp) = st.last_kuudra_hp
            {
                let (pct, _) = kuudra_hp_summary(hp, 100_000.0);
                if st.reminders.fast_dps_warning(st.kuudra_run.phase, pct) {
                    hud::render_callout_hud(
                        event.draw,
                        &KUUDRA_REMINDER_HUD,
                        &st.config,
                        "FAST DPS!",
                        &format!("{pct:.0}% HP"),
                        0xFFAA00,
                    );
                }
            }
            if let Some(m) = st.reminders.mount_timer_remaining(now_ms) {
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_MOUNT_HUD,
                    &st.config,
                    &[format!("Mount: {m:.1}s")],
                    Some(0x7300_0000),
                    0xFF55_FFFF,
                );
            }
            if st
                .config
                .setting_bool("kuudra_reminders", "stun_waypoints", true)
                && st
                    .reminders
                    .stun_reminder_active(st.kuudra_run.phase, st.kuudra_build.overall_pct)
            {
                hud::render_callout_hud(
                    event.draw,
                    &KUUDRA_REMINDER_HUD,
                    &st.config,
                    "STUN!",
                    "Get to stun spot",
                    0x55FFFF,
                );
            }
            if let Some((title, sub, color)) = st.reminders.active_callout(now_ms) {
                hud::render_callout_hud(
                    event.draw,
                    &KUUDRA_REMINDER_HUD,
                    &st.config,
                    title,
                    sub,
                    color,
                );
            }
            if let Some(eaten) = st.reminders.eaten_hud_text() {
                hud::render_lines_hud(
                    event.draw,
                    &EATEN_TIMER_HUD,
                    &st.config,
                    &[eaten],
                    None,
                    0xFF55_99FF,
                );
            }
            if let Some(hp) = st.last_stomach_hp {
                hud::render_lines_hud(
                    event.draw,
                    &STOMACH_HP_HUD,
                    &st.config,
                    &[format_stomach_hp(hp)],
                    Some(0x7300_0000),
                    0xFFFF_5555,
                );
            }
        }

        if st.config.module_enabled("kuudra_hit_indicator", false) {
            let only_k = st
                .config
                .setting_bool("kuudra_hit_indicator", "only_in_kuudra", true);
            if !only_k || st.location.is_current_area(&[Island::Kuudra]) {
                let hit_lines = st.hit_indicator.hits_hud_lines(now_ms);
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_HITS_HUD,
                    &st.config,
                    &hit_lines,
                    Some(0x7300_0000),
                    0xFF55_FFFF,
                );
                let poison_lines = poisons_hud_lines(st.last_poison_summary);
                hud::render_lines_hud(
                    event.draw,
                    &ARROW_POISONS_HUD,
                    &st.config,
                    &poison_lines,
                    Some(0x7300_0000),
                    0xFFFF_FFFF,
                );
            }
            if let Some((title, sub, color)) = st.hit_indicator.active_callout(now_ms) {
                hud::render_callout_hud(
                    event.draw,
                    &KUUDRA_HIT_ALERT_HUD,
                    &st.config,
                    title,
                    sub,
                    color,
                );
            }
            if let Some(ratio) = st.hit_indicator.backbone.progress_ratio(now_ms) {
                let filled = (ratio * 10.0).round() as usize;
                let bar = format!(
                    "Backbone [{}{}] {:.0}%",
                    "█".repeat(filled),
                    "░".repeat(10 - filled),
                    ratio * 100.0
                );
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_BACKBONE_HUD,
                    &st.config,
                    &[bar],
                    Some(0x7300_0000),
                    0xFFFF_AA00,
                );
            }
            if let Some(fv) = st.hit_indicator.fire_veil_remaining(now_ms) {
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_FIRE_VEIL_HUD,
                    &st.config,
                    &[format!("Fire Veil: {fv:.1}s")],
                    Some(0x7300_0000),
                    0xFFFF_8800,
                );
            }
            if let Some((count, rem)) = st.hit_indicator.mana_drain_status(now_ms) {
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_MANA_DRAIN_HUD,
                    &st.config,
                    &[format!("Mana Drain: {count} ({rem:.1}s)")],
                    Some(0x7300_0000),
                    0xFFAA_55FF,
                );
            }
        }

        // Phase 4 HUDs and 2D projections
        if st.config.module_enabled("etherwarp_aim", false)
            && st.config.setting_bool("etherwarp_aim", "hud_dot", false)
            && let Some(hit) = st.etherwarp_hit
        {
            let show_fail = st.config.setting_bool("etherwarp_aim", "show_fail", true);
            if (hit.valid || show_fail)
                && let Some(ndc) = host.project([
                    f64::from(hit.pos[0]) + 0.5,
                    f64::from(hit.pos[1]) + 0.5,
                    f64::from(hit.pos[2]) + 0.5,
                ])
            {
                let [w, h] = event.draw.size();
                let sx = (ndc[0] + 1.0) * 0.5 * w;
                let sy = (1.0 - ndc[1]) * 0.5 * h;
                let sz = st
                    .config
                    .setting_number("etherwarp_aim", "dot_size", 2.0, 12.0, 4.0)
                    as f32;
                let color = if hit.valid { 0xFF55_FF55 } else { 0xFFFF_5555 };
                event.draw.fill([sx - sz * 0.5, sy - sz * 0.5, sz, sz], color);
            }
        }

        if st.config.module_enabled("navigation", false)
            && st.config.setting_choice("navigation", "feedback_mode", 3, 0) == 0
            && let Some(text) = &st.navigation.progress_text
        {
            hud::render_lines_hud(
                event.draw,
                &NAV_HUD,
                &st.config,
                std::slice::from_ref(text),
                Some(0x7300_0000),
                0xFFFF_EE55,
            );
        }

        if st.config.module_enabled("corpse_pathfinder", false)
            && let Some(pp) = st.last_player_pos
            && let Some(text) = st.corpse_path.hud_text(pp)
        {
            hud::render_lines_hud(
                event.draw,
                &CORPSE_PATH_HUD,
                &st.config,
                &[text],
                Some(0x7300_0000),
                0xFF55_FF55,
            );
        }

        if st.config.module_enabled("route_guide", false)
            && st.config.setting_bool("route_guide", "offscreen_arrow", true)
            && st.location.is_current_area(&[Island::Dungeon])
            && let Some((pos, color)) = st
                .route_guide
                .active_world_waypoints()
                .first()
                .map(|(_, p, c)| (*p, *c))
            && let Some(ndc) = host.project([
                f64::from(pos[0]) + 0.5,
                f64::from(pos[1]) + 0.5,
                f64::from(pos[2]) + 0.5,
            ])
            && (ndc[0].abs() > 0.92 || ndc[1].abs() > 0.92)
        {
            let [w, h] = event.draw.size();
            let sx = ((ndc[0].clamp(-0.92, 0.92) + 1.0) * 0.5 * w).clamp(8.0, (w - 16.0).max(8.0));
            let sy = ((1.0 - ndc[1].clamp(-0.92, 0.92)) * 0.5 * h).clamp(8.0, (h - 16.0).max(8.0));
            event.draw.fill([sx - 4.0, sy - 4.0, 8.0, 8.0], color);
        }

        if st.config.module_enabled("crux_talisman", false)
            && st.location.is_current_area(&[Island::Rift])
            && !st.crux.lines.is_empty()
        {
            hud::render_lines_hud(
                event.draw,
                &CRUX_HUD,
                &st.config,
                &st.crux.lines,
                Some(0x7300_0000),
                0xFFFF_FFFF,
            );
        }

        if st.config.module_enabled("dance_room_helper", false) {
            let max_lines = st
                .config
                .setting_number("dance_room_helper", "lines_to_show", 1.0, 10.0, 3.0)
                as usize;
            let lines = st.dance_room.hud_lines(max_lines);
            if !lines.is_empty() {
                hud::render_lines_hud(
                    event.draw,
                    &DANCE_ROOM_HUD,
                    &st.config,
                    &lines,
                    Some(0x7300_0000),
                    0xFFFF_EE55,
                );
            }
        }

        if st.config.module_enabled("vampire_slayer", false)
            && let Some((title, sub, color)) = st.vampire.active_callout(now_ms)
        {
            hud::render_callout_hud(
                event.draw,
                &VAMPIRE_ALERT_HUD,
                &st.config,
                title,
                sub,
                color,
            );
        }

        if st.config.module_enabled("armor_hud", false) {
            let slots = [
                EquipmentSlot::Head,
                EquipmentSlot::Chest,
                EquipmentSlot::Legs,
                EquipmentSlot::Feet,
            ];
            let stacks: Vec<_> = slots
                .iter()
                .filter_map(|&slot| host.local_equipment(slot))
                .collect();
            if !stacks.is_empty() {
                let horiz = st.config.setting_bool("armor_hud", "horizontal", false);
                let show_dur = st.config.setting_bool("armor_hud", "show_durability", true);
                let mode = DurabilityMode::from_choice(st.config.setting_choice(
                    "armor_hud",
                    "durability_mode",
                    3,
                    0,
                ));
                let bg = st.config.setting_bool("armor_hud", "background", false);
                let base = armor_hud::armor_hud_base_size(stacks.len(), horiz, show_dur);
                let stored = st.config.hud_pos(ARMOR_HUD.id, ARMOR_HUD.default_pos);
                let g_scale = st
                    .config
                    .setting_number("click_gui", "hud_scale", 0.5, 2.0, 1.0)
                    as f32;
                let scale = (stored.scale * g_scale).clamp(0.5, 3.0);
                let rect = hud::hud_rect(
                    &core::config::HudPosition { scale, ..stored },
                    event.draw.size(),
                    base,
                );
                if bg {
                    event.draw.fill(rect, 0x7300_0000);
                }
                for (i, stack) in stacks.iter().enumerate() {
                    let (ix, iy) = if horiz {
                        (
                            rect[0] + (2.0 + i as f32 * if show_dur { 34.0 } else { 18.0 }) * scale,
                            rect[1] + 2.0 * scale,
                        )
                    } else {
                        (rect[0] + 2.0 * scale, rect[1] + (2.0 + i as f32 * 18.0) * scale)
                    };
                    let _ = event.draw.item_stack(stack, [ix, iy], 16.0 * scale);
                    if show_dur
                        && let Some(max_d) = host.max_damage(stack.item())
                        && let Some((txt, col)) =
                            armor_hud::format_durability(stack.damage(), max_d, mode)
                    {
                        let (tx, ty) = if horiz {
                            (ix, iy + 17.0 * scale)
                        } else {
                            (ix + 19.0 * scale, iy + 4.0 * scale)
                        };
                        event.draw.text_scaled(&txt, [tx, ty], col, true, scale);
                    }
                }
            }
        }

        if st.config.module_enabled("timecharm_guide", false)
            && st.location.is_current_area(&[Island::Rift])
        {
            let lines = st.timecharm.hud_lines();
            hud::render_lines_hud(
                event.draw,
                &TIMECHARM_HUD,
                &st.config,
                &lines,
                Some(0x7300_0000),
                0xFF55_FFFF,
            );
        }

        if st.config.module_enabled("mob_health_bars", false) && !st.mob_bars.bars.is_empty() {
            let show_name = st.config.setting_bool("mob_health_bars", "show_name", true);
            let show_nums = st
                .config
                .setting_bool("mob_health_bars", "show_numbers", true);
            let bar_w = st
                .config
                .setting_number("mob_health_bars", "bar_width", 24.0, 80.0, 44.0)
                as f32;
            let [sw, sh] = event.draw.size();
            for entry in &st.mob_bars.bars {
                let Some(ndc) = host.project(entry.anchor) else {
                    continue;
                };
                if ndc[0].abs() > 1.05 || ndc[1].abs() > 1.05 {
                    continue;
                }
                let sx = (ndc[0] + 1.0) * 0.5 * sw;
                let sy = (1.0 - ndc[1]) * 0.5 * sh;
                let ratio = if entry.max_hp > 0.0 {
                    (entry.hp / entry.max_hp).clamp(0.0, 1.0) as f32
                } else {
                    0.0
                };
                let bar_x = sx - bar_w * 0.5;
                let bar_h = 4.0;
                event
                    .draw
                    .fill([bar_x - 1.0, sy - 1.0, bar_w + 2.0, bar_h + 2.0], 0xAA00_0000);
                event.draw.fill(
                    [bar_x, sy, bar_w * ratio, bar_h],
                    mob_health_bars::health_bar_color(ratio),
                );
                if show_name && !entry.name.is_empty() {
                    let nw = event.draw.text_width(&entry.name);
                    event
                        .draw
                        .text_scaled(&entry.name, [sx - nw * 0.4, sy - 8.5], 0xFFFF_FFFF, true, 0.8);
                }
                if show_nums {
                    let hp_txt = format!(
                        "{}/{}",
                        mob_health_bars::format_hp_compact(entry.hp),
                        mob_health_bars::format_hp_compact(entry.max_hp)
                    );
                    let hw = event.draw.text_width(&hp_txt);
                    event.draw.text_scaled(
                        &hp_txt,
                        [sx - hw * 0.375, sy + bar_h + 1.5],
                        0xFFDD_DDDD,
                        true,
                        0.75,
                    );
                }
            }
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let (sack_en, sack_tip, list_en, qual_on, dye_on, pet_on) = {
            let st = self.lock_state();
            let s_en = st.config.module_enabled("sack_value", false);
            let l_en = st.config.module_enabled("item_list", false);
            if !s_en && !l_en {
                return;
            }
            (
                s_en,
                s_en && st.config.setting_bool("sack_value", "show_tooltip", true),
                l_en,
                l_en && st
                    .config
                    .setting_bool("item_list", "dungeon_quality", true),
                l_en && st.config.setting_bool("item_list", "dye_hex", true),
                l_en && st.config.setting_bool("item_list", "pet_prices", true),
            )
        };
        if sack_en && sack_tip && host.screen_title().is_some_and(|t| is_sack_title(&t)) {
            let lore = item_lore_plain(event.stack, host);
            if let Some(amt) = lore.iter().find_map(|l| parse_stored_amount(l)) {
                let id = skyblock_item_id(event.stack).unwrap_or_default();
                let unit = instant_sell_price(&self.lock_state().prices, &id);
                let line = SackValueState::format_tooltip(amt, unit);
                event.lines.push((Text::literal(line), 0xFFFF_AA00));
            }
        }
        if list_en {
            if qual_on {
                let q = skyblock_custom_data_int(event.stack, "baseStatBoostPercentage");
                let tier = skyblock_custom_data_int(event.stack, "item_tier");
                for (txt, col) in item_list::format_dungeon_quality(q, tier) {
                    event.lines.push((Text::literal(txt), col));
                }
            }
            if dye_on && let Some(rgb) = item_dyed_color(event.stack) {
                event
                    .lines
                    .push((Text::literal(item_list::format_dye_hex(rgb)), 0xFF00_0000 | rgb));
            }
            if pet_on
                && skyblock_item_id(event.stack).as_deref() == Some("PET")
                && let Some(raw) = skyblock_custom_data_string(event.stack, "petInfo")
                && let Some((ptype, ptier)) = item_list::parse_pet_info(&raw)
            {
                let line = format!("Pet: {ptier} {ptype}");
                event.lines.push((Text::literal(line), 0xFF55_FFFF));
            }
        }
    }

    fn screen_exclusion_areas(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenExclusionAreasEvent<'_>,
    ) {
        if host.mod_screen().is_some() || host.screen_title().is_none() {
            return;
        }
        let st = self.lock_state();
        if st.config.module_enabled("magical_power", false)
            && let Some(r) = st.magical_power.last_panel_rect
        {
            event.areas.push(r);
        }
        if st.config.module_enabled("item_list", false)
            && let Some(r) = st.item_list.last_panel_rect
        {
            event.areas.push(r);
        }
        if st.config.module_enabled("timecharm_guide", false)
            && let Some(r) = st.timecharm.last_panel_rect
        {
            event.areas.push(r);
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            let now_ms = host.millis();
            let files = host.config_files();
            let screen_size = event.draw.size();
            let mouse = event.screen.mouse;
            let title_opt = host.screen_title();

            let (ur_en, croesus_en, sack_en, mp_en, list_en, tc_en, qol_en) = {
                let st = self.lock_state();
                (
                    st.config.module_enabled("ultra_rare_book_alert", false),
                    st.config.module_enabled("croesus_profit", false),
                    st.config.module_enabled("sack_value", false),
                    st.config.module_enabled("magical_power", false),
                    st.config.module_enabled("item_list", false),
                    st.config.module_enabled("timecharm_guide", false),
                    st.config.module_enabled("kuudra_qol", false),
                )
            };

            if ur_en {
                let st = self.lock_state();
                if st.ultra_rare.screen_open
                    && let Some((title, subtitle, color)) = st.ultra_rare.active_callout(now_ms)
                {
                    hud::render_callout_hud(
                        event.draw,
                        &ULTRA_RARE_HUD,
                        &st.config,
                        title,
                        subtitle,
                        color,
                    );
                }
            }

            let Some(title) = title_opt else {
                let mut st = self.lock_state();
                st.magical_power.on_screen_closed();
                st.item_list.clear_layout();
                st.timecharm.last_panel_rect = None;
                return;
            };

            // Kuudra QoL: Cannon Auto Close, Shop Cleaner, Party Finder shitter highlight
            if qol_en {
                let (in_kuudra, auto_close, cleaner, has_shitters) = {
                    let st = self.lock_state();
                    (
                        st.location.is_current_area(&[Island::Kuudra]),
                        st.config
                            .setting_bool("kuudra_qol", "cannon_auto_close", false),
                        st.config.setting_bool("kuudra_qol", "shop_cleaner", true),
                        !st.kuudra_shitter.entries.is_empty(),
                    )
                };
                if in_kuudra
                    && auto_close
                    && qol::should_auto_close_cannon(true, &title)
                {
                    self.lock_state().pending_close_server_screen = true;
                }
                if in_kuudra
                    && cleaner
                    && (title.contains("Perk") || title.contains("Shop"))
                    && let Some(menu) = host.screen_menu()
                {
                    let count = menu.slot_count(host).unwrap_or(0);
                    let kinds = menu.slot_kinds(host).unwrap_or_default();
                    for idx in 0..count {
                        if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                            continue;
                        }
                        if let Some(Some(stack)) = menu.slot(host, idx) {
                            let name = item_hover_name_plain(&stack, host);
                            if qol::is_useless_perk_slot(&name) {
                                let _ = host.set_screen_slot(idx, None);
                            }
                        }
                    }
                }
                if has_shitters
                    && title.contains("Party Finder")
                    && let Some(menu) = host.screen_menu()
                    && let Some(boxes) = menu.slot_boxes(host)
                {
                    let count = menu.slot_count(host).unwrap_or(0);
                    let kinds = menu.slot_kinds(host).unwrap_or_default();
                    let st = self.lock_state();
                    for idx in 0..count {
                        if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                            continue;
                        }
                        if let Some(Some(stack)) = menu.slot(host, idx) {
                            let lore = item_lore_plain(&stack, host);
                            if st.kuudra_shitter.check_pf_lore(&lore).is_some()
                                && let Some(Some(rect)) = boxes.get(idx)
                            {
                                event.draw.fill(*rect, 0x88E6_3232);
                            }
                        }
                    }
                }
            }

            // #24 Croesus Profit overlay
            if croesus_en {
                let play_alert = {
                    let mut st = self.lock_state();
                    st.croesus.frame_counter = st.croesus.frame_counter.wrapping_add(1);
                    let refresh = st.croesus.last_screen_title != title
                        || st.croesus.frame_counter.is_multiple_of(15);
                    let is_croesus = is_croesus_run_title(&title)
                        || is_dungeon_chest_title(&title)
                        || is_kuudra_chest_title(&title);
                    if is_croesus && refresh {
                        if st.prices.bazaar.is_empty() || st.prices.lowest_bins.is_empty() {
                            let RuntimeState {
                                prices, http_queue, ..
                            } = &mut *st;
                            prices.request_refresh(now_ms, false, http_queue);
                        }
                        let key_cost = st.config.setting_bool("croesus_profit", "key_cost", true);
                        let pet = KuudraPetRarity::from_choice(st.config.setting_choice(
                            "croesus_profit",
                            "pet_rarity",
                            4,
                            2,
                        ));
                        let leech = st
                            .config
                            .setting_number("croesus_profit", "lava_leech", 0.0, 10.0, 10.0)
                            as u32;
                        let bonus_pct = pet.percent() + leech;
                        let alert_en =
                            st.config
                                .setting_bool("croesus_profit", "alert_enabled", true);
                        let thresh = st.config.setting_number(
                            "croesus_profit",
                            "alert_threshold",
                            1.0,
                            500.0,
                            20.0,
                        );
                        let mut chests = Vec::new();
                        if let Some(menu) = host.screen_menu() {
                            let count = menu.slot_count(host).unwrap_or(0);
                            let kinds = menu.slot_kinds(host).unwrap_or_default();
                            if is_dungeon_chest_title(&title) || is_kuudra_chest_title(&title) {
                                let kuudra = is_kuudra_chest_title(&title);
                                let mut items = Vec::new();
                                let mut unknown = Vec::new();
                                let mut open_slot = None;
                                let mut coin_cost = 0_u64;
                                let mut key_id = None;
                                for idx in 0..count {
                                    if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                                        continue;
                                    }
                                    let Some(Some(stack)) = menu.slot(host, idx) else {
                                        continue;
                                    };
                                    let hover = item_hover_name_plain(&stack, host);
                                    if hover.contains("Open Reward Chest") {
                                        open_slot = Some(idx);
                                        let lore = item_lore_plain(&stack, host);
                                        coin_cost = parse_coin_cost(&lore);
                                        key_id = if kuudra {
                                            croesus_profit::detect_kuudra_key(&lore)
                                                .map(|k| k.id().to_owned())
                                        } else if lore.iter().any(|l| l.contains("Dungeon Chest Key"))
                                        {
                                            Some("DUNGEON_CHEST_KEY".to_owned())
                                        } else {
                                            None
                                        };
                                        continue;
                                    }
                                    let id = skyblock_item_id(&stack);
                                    let ench = if id.is_none() || id.as_deref() == Some("ENCHANTED_BOOK") {
                                        skyblock_enchantments(&stack)
                                    } else {
                                        Vec::new()
                                    };
                                    match resolve_chest_slot_reward(
                                        id.as_deref(),
                                        &ench,
                                        &hover,
                                        stack.count(),
                                        &st.prices,
                                    ) {
                                        Ok(reward) => items.push(reward),
                                        Err(Some(unk)) => unknown.push(unk),
                                        Err(None) => {}
                                    }
                                }
                                if !items.is_empty() || !unknown.is_empty() {
                                    chests.push(ChestPreview::compute(
                                        title.clone(),
                                        open_slot,
                                        items,
                                        unknown,
                                        coin_cost,
                                        key_id,
                                        false,
                                        kuudra,
                                        &st.prices,
                                        key_cost,
                                        bonus_pct,
                                    ));
                                }
                            } else {
                                for idx in 0..count {
                                    if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                                        continue;
                                    }
                                    let Some(Some(stack)) = menu.slot(host, idx) else {
                                        continue;
                                    };
                                    let hover = item_hover_name_plain(&stack, host);
                                    let lore = item_lore_plain(&stack, host);
                                    if let Some(c) = parse_croesus_slot_lore(
                                        idx,
                                        &hover,
                                        &lore,
                                        &st.prices,
                                        key_cost,
                                        bonus_pct,
                                    ) {
                                        chests.push(c);
                                    }
                                }
                            }
                        }
                        let prices_loaded =
                            !st.prices.bazaar.is_empty() || !st.prices.lowest_bins.is_empty();
                        if prices_loaded && st.config.module_enabled("kuudra_trackers", false) {
                            let run_id = st.kuudra_run.run_id;
                            if let Some(best_kuudra) = chests
                                .iter()
                                .filter(|c| c.kuudra && !c.opened)
                                .max_by(|a, b| a.profit.total_cmp(&b.profit))
                            {
                                st.kuudra_trackers.record_chest_profit(best_kuudra, run_id);
                                st.kuudra_trackers.save_if_dirty(files);
                            }
                        }
                        let _ = KuudraKey::Basic;
                        st.croesus.update(
                            title.clone(),
                            chests,
                            prices_loaded,
                            alert_en,
                            thresh,
                            now_ms,
                        ) && st
                            .config
                            .setting_bool("croesus_profit", "alert_sound", true)
                    } else {
                        false
                    }
                };
                let _ = play_alert;
                let st = self.lock_state();
                if st.config.setting_bool("croesus_profit", "highlight_best", true)
                    && let Some((best_idx, profit)) = st.croesus.best_slot
                    && let Some(menu) = host.screen_menu()
                    && let Some(boxes) = menu.slot_boxes(host)
                    && let Some(Some(rect)) = boxes.get(best_idx)
                {
                    let col = if profit >= 0.0 {
                        0x883C_DC6E
                    } else {
                        0x77E6_4646
                    };
                    event.draw.fill(*rect, col);
                }
                if st.config.setting_bool("croesus_profit", "show_list", true)
                    && !st.croesus.list_lines.is_empty()
                {
                    hud::render_lines_hud(
                        event.draw,
                        &CROESUS_LIST_HUD,
                        &st.config,
                        &st.croesus.list_lines,
                        Some(0xC010_1216),
                        0xFFFF_FFFF,
                    );
                }
                if let Some((t, s, c)) = st.croesus.active_alert(now_ms) {
                    hud::render_callout_hud(
                        event.draw,
                        &CROESUS_ALERT_HUD,
                        &st.config,
                        t,
                        s,
                        c,
                    );
                }
            }

            // #25 Sack Value overlay
            if sack_en && is_sack_title(&title) {
                let mut st = self.lock_state();
                st.ensure_loaded(files);
                st.sack_value.frame_counter = st.sack_value.frame_counter.wrapping_add(1);
                if st.sack_value.active_title != title
                    || st.sack_value.frame_counter.is_multiple_of(15)
                {
                    let mut entries = Vec::new();
                    if let Some(menu) = host.screen_menu() {
                        let count = menu.slot_count(host).unwrap_or(0);
                        let kinds = menu.slot_kinds(host).unwrap_or_default();
                        for idx in 0..count {
                            if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                                continue;
                            }
                            let Some(Some(stack)) = menu.slot(host, idx) else {
                                continue;
                            };
                            let lore = item_lore_plain(&stack, host);
                            let Some(amount) = lore.iter().find_map(|l| parse_stored_amount(l))
                            else {
                                continue;
                            };
                            if amount == 0 {
                                continue;
                            }
                            let name = item_hover_name_plain(&stack, host);
                            let id = skyblock_item_id(&stack).unwrap_or_else(|| {
                                name.to_ascii_uppercase()
                                    .replace('\'', "")
                                    .replace(' ', "_")
                            });
                            let unit_price = instant_sell_price(&st.prices, &id);
                            entries.push(SackEntry {
                                name,
                                id,
                                amount,
                                unit_price,
                            });
                        }
                    }
                    st.sack_value.update_active(title.clone(), entries);
                    st.sack_value.save_if_dirty(files);
                }
                let show_all = st.config.setting_bool("sack_value", "show_all", true);
                let lines = st.sack_value.hud_lines(show_all, &st.prices);
                if !lines.is_empty() {
                    hud::render_lines_hud(
                        event.draw,
                        &SACK_VALUE_HUD,
                        &st.config,
                        &lines,
                        Some(0xC010_1216),
                        0xFFFF_FFFF,
                    );
                }
            }

            // #26 Magical Power left side panel
            if mp_en && let Some((page, _)) = parse_accessory_bag_title(&title) {
                let mut st = self.lock_state();
                st.ensure_loaded(files);
                if st.prices.bazaar.is_empty() || st.prices.lowest_bins.is_empty() {
                    let RuntimeState {
                        prices, http_queue, ..
                    } = &mut *st;
                    prices.request_refresh(now_ms, false, http_queue);
                }
                let show_recomb = st
                    .config
                    .setting_bool("magical_power", "show_recomb", true);
                let show_unbuy = st
                    .config
                    .setting_bool("magical_power", "show_unbuyable", true);
                if st.magical_power.should_scan(page) {
                    let mut found = Vec::new();
                    if let Some(menu) = host.screen_menu() {
                        let count = menu.slot_count(host).unwrap_or(0);
                        let kinds = menu.slot_kinds(host).unwrap_or_default();
                        for idx in 0..count {
                            if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                                continue;
                            }
                            let Some(Some(stack)) = menu.slot(host, idx) else {
                                continue;
                            };
                            if let Some(id) = skyblock_item_id(&stack) {
                                let info_opt = st.prices.accessories.get(&id);
                                let lore = item_lore_plain(&stack, host);
                                let lore_tier =
                                    magical_power::parse_accessory_rarity_from_lore(&lore);
                                if info_opt.is_some() || lore_tier.is_some() {
                                    let recombed =
                                        skyblock_custom_data_int(&stack, "rarity_upgrades")
                                            .unwrap_or(0)
                                            > 0;
                                    let tier = lore_tier.unwrap_or_else(|| {
                                        let info = info_opt.expect("checked above");
                                        if recombed && info.can_recomb {
                                            magical_power::next_tier(&info.tier)
                                                .unwrap_or(&info.tier)
                                                .to_owned()
                                        } else {
                                            info.tier.clone()
                                        }
                                    });
                                    found.push(OwnedAccessory { id, tier, recombed });
                                }
                            }
                        }
                    }
                    let RuntimeState {
                        magical_power,
                        prices,
                        ..
                    } = &mut *st;
                    magical_power.update_page(page, found, prices, show_recomb, show_unbuy);
                    magical_power.save_if_dirty(files);
                } else {
                    let RuntimeState {
                        magical_power,
                        prices,
                        ..
                    } = &mut *st;
                    magical_power.ensure_ranked(prices, show_recomb, show_unbuy);
                }

                let pw = (screen_size[0] * 0.28).clamp(130.0, 210.0);
                let ph = (screen_size[1] - 12.0).max(60.0);
                let px = 4.0;
                let py = 6.0;
                st.magical_power.last_panel_rect = Some([px, py, pw, ph]);
                event.draw.fill([px, py, pw, ph], 0xCC10_1216);
                event.draw.text(
                    &format!("Magical Power · {} MP", st.magical_power.total_mp),
                    [px + 4.0, py + 4.0],
                    0xFFFF_77FF,
                    true,
                );
                let max_rows = ((ph - 22.0) / 10.0).floor().max(1.0) as usize;
                let mut display_rows: Vec<(String, String, u32)> = st
                    .magical_power
                    .buyable
                    .iter()
                    .map(|r| {
                        let (l, right) = MagicalPowerState::format_row(r);
                        (l, right, 0xFF55_FF55)
                    })
                    .collect();
                if show_unbuy && !st.magical_power.unbuyable.is_empty() {
                    display_rows.push(("-- Not Buyable --".to_owned(), String::new(), 0xFFAA_AAAA));
                    for r in &st.magical_power.unbuyable {
                        let (l, right) = MagicalPowerState::format_row(r);
                        display_rows.push((l, right, 0xFFCC_CCDD));
                    }
                }
                if display_rows.is_empty() {
                    let msg = if st.prices.bazaar.is_empty() && st.prices.lowest_bins.is_empty() {
                        "Loading prices..."
                    } else {
                        "Open bag pages to scan"
                    };
                    event
                        .draw
                        .text_scaled(msg, [px + 4.0, py + 18.0], 0xFFAA_AABB, true, 0.8);
                } else {
                    let start = st
                        .magical_power
                        .scroll
                        .min(display_rows.len().saturating_sub(1));
                    st.magical_power.scroll = start;
                    for (i, (left, right, lcol)) in
                        display_rows.iter().skip(start).take(max_rows).enumerate()
                    {
                        let ry = py + 16.0 + i as f32 * 10.0;
                        let rw = if right.is_empty() {
                            0.0
                        } else {
                            event.draw.text_width(right) * 0.8
                        };
                        let avail_w = (pw - rw - 12.0).max(16.0);
                        let shown_left = if event.draw.text_width(left) * 0.8 > avail_w {
                            let mut s = left.clone();
                            while !s.is_empty()
                                && event.draw.text_width(&format!("{s}…")) * 0.8 > avail_w
                            {
                                s.pop();
                            }
                            if s.is_empty() {
                                s
                            } else {
                                format!("{s}…")
                            }
                        } else {
                            left.clone()
                        };
                        event
                            .draw
                            .text_scaled(&shown_left, [px + 4.0, ry], *lcol, true, 0.8);
                        if !right.is_empty() {
                            event.draw.text_scaled(
                                right,
                                [px + pw - rw - 4.0, ry],
                                0xFFFF_AA00,
                                true,
                                0.8,
                            );
                        }
                    }
                }
            } else {
                self.lock_state().magical_power.on_screen_closed();
            }

            // #27 Item List right-side 18×18 icon grid + hover tooltips + inventory slot dimming
            if list_en {
                let (show_in_chests, max_cols, search_inv, price_on_hover, pet_prices) = {
                    let st = self.lock_state();
                    (
                        st.config.setting_bool("item_list", "show_in_chests", true),
                        st.config
                            .setting_number("item_list", "columns", 0.0, 20.0, 0.0)
                            .round() as usize,
                        st.config.setting_bool("item_list", "search_inventory", true),
                        st.config.setting_bool("item_list", "price_on_hover", true),
                        st.config.setting_bool("item_list", "pet_prices", true),
                    )
                };
                let is_inv = title.eq_ignore_ascii_case("Crafting")
                    || title.eq_ignore_ascii_case("Inventory");
                if is_inv || show_in_chests {
                    let menu_boxes = host.screen_menu().and_then(|m| m.slot_boxes(host));
                    let container_right_x = menu_boxes
                        .as_deref()
                        .and_then(|boxes| {
                            boxes
                                .iter()
                                .filter_map(|b| b.map(|r| r[0] + r[2] + 8.0))
                                .reduce(f32::max)
                        })
                        .unwrap_or(screen_size[0] * 0.5 + 88.0);

                    let mut hovered_tooltip: Option<Vec<Text>> = None;
                    let mut st = self.lock_state();
                    if st.prices.bazaar.is_empty() && st.prices.lowest_bins.is_empty() {
                        let RuntimeState {
                            prices, http_queue, ..
                        } = &mut *st;
                        prices.request_refresh(now_ms, false, http_queue);
                    }
                    let RuntimeState {
                        item_list,
                        item_stacks,
                        prices,
                        ..
                    } = &mut *st;
                    item_list.ensure_catalog(prices);

                    if let Some(layout) =
                        item_list::compute_layout(screen_size, container_right_x, max_cols)
                    {
                        item_list.last_layout = Some(layout);
                        item_list.last_panel_rect = Some(layout.panel_rect);
                        item_list.last_header_rect = Some(layout.header_rect);
                        item_list.last_search_rect = Some(layout.search_rect);

                        let filtered_len = item_list.filtered_len();
                        let per_page = layout.per_page();
                        let pages = item_list.page_count(per_page);
                        if item_list.page >= pages {
                            item_list.page = pages - 1;
                        }
                        let page = item_list.page;

                        event.draw.fill(layout.panel_rect, 0xBB10_1216);
                        let header = format!("< {}/{} >  {}", page + 1, pages, filtered_len);
                        event.draw.text_scaled(
                            &header,
                            [layout.header_rect[0] + 1.0, layout.header_rect[1] + 1.0],
                            0xFFDD_DDFF,
                            true,
                            0.85,
                        );

                        let [sx, sy, sw, sh] = layout.search_rect;
                        if search_inv {
                            event
                                .draw
                                .fill([sx - 1.0, sy - 1.0, sw + 2.0, sh + 2.0], 0xFFFF_FF55);
                        }
                        event.draw.fill(
                            layout.search_rect,
                            if item_list.search_focused {
                                0xFF28_2C40
                            } else {
                                0xFF1A_1C28
                            },
                        );
                        let s_txt = if item_list.query.is_empty() {
                            "Search / calc..."
                        } else {
                            item_list.query.as_str()
                        };
                        let avail_s = (sw - 6.0).max(16.0);
                        let shown_s = if event.draw.text_width(s_txt) * 0.8 > avail_s {
                            let mut s = s_txt.to_owned();
                            while !s.is_empty() && event.draw.text_width(&s) * 0.8 > avail_s {
                                s.remove(0);
                            }
                            s
                        } else {
                            s_txt.to_owned()
                        };
                        event.draw.text_scaled(
                            &shown_s,
                            [sx + 3.0, sy + 4.0],
                            if item_list.query.is_empty() {
                                0xFF88_8899
                            } else {
                                0xFFFF_FFFF
                            },
                            true,
                            0.8,
                        );

                        if let Some(calc) = item_list.calc_preview() {
                            let cy = sy - 11.0;
                            let cw = event.draw.text_width(&calc) * 0.85 + 4.0;
                            event.draw.fill([sx, cy - 1.0, cw, 10.0], 0xC000_0000);
                            event
                                .draw
                                .text_scaled(&calc, [sx + 2.0, cy], 0xFF55_FF55, true, 0.85);
                        }

                        if filtered_len == 0 {
                            event.draw.text_scaled(
                                "No matches",
                                [layout.grid_rect[0] + 2.0, layout.grid_rect[1] + 4.0],
                                0xFFFF_5555,
                                true,
                                0.8,
                            );
                        } else {
                            let start = page * per_page;
                            let indices = item_list.filtered_indices();
                            let hovered_idx = layout.index_at(mouse, page, indices.len());
                            for (slot_i, &cat_idx) in
                                indices.iter().skip(start).take(per_page).enumerate()
                            {
                                let entry = &item_list.catalog[cat_idx];
                                let [cx, cy] = layout.cell_pos(slot_i);
                                let icon_at = [cx + 1.0, cy + 1.0];
                                let drawn = if let Some(stack) =
                                    item_stacks.get_or_build(host, entry)
                                {
                                    event.draw.item_stack(stack, icon_at, 16.0)
                                } else {
                                    false
                                };
                                if !drawn
                                    && let Some(fb) =
                                        item_stacks.store_fallback(host, &entry.id, &entry.mc_item)
                                {
                                    let _ = event.draw.item_stack(&fb, icon_at, 16.0);
                                }
                                if hovered_idx == Some(start + slot_i) {
                                    event.draw.fill([cx + 1.0, cy + 1.0, 16.0, 16.0], 0x80FF_FFFF);
                                    let legacy_lines = item_list::tooltip_legacy_lines(
                                        entry,
                                        prices,
                                        price_on_hover,
                                        pet_prices,
                                    );
                                    hovered_tooltip = Some(
                                        legacy_lines
                                            .iter()
                                            .map(|l| legacy_to_text(l))
                                            .collect(),
                                    );
                                }
                            }
                        }

                        // Dim non-matching inventory slots when searching.
                        if search_inv
                            && !item_list.parsed_query.is_empty()
                            && let Some(menu) = host.screen_menu()
                            && let Some(boxes) = menu_boxes
                        {
                            for (idx, box_opt) in boxes.iter().enumerate() {
                                let Some(rect) = box_opt else { continue };
                                let Some(Some(stack)) = menu.slot(host, idx) else {
                                    continue;
                                };
                                let h = item_hover_name_plain(&stack, host);
                                let lore = item_lore_plain(&stack, host);
                                let id = skyblock_item_id(&stack).unwrap_or_default();
                                if !item_list::matches_stack_search(
                                    &h,
                                    &lore,
                                    &id,
                                    &item_list.parsed_query,
                                ) {
                                    event.draw.fill(*rect, 0xAA00_0000);
                                }
                            }
                        }

                        if let Some(lines) = hovered_tooltip {
                            let _ = event.draw.gui_tooltip(&lines, mouse);
                        }
                    } else {
                        item_list.clear_layout();
                    }
                } else {
                    self.lock_state().item_list.clear_layout();
                }
            } else {
                self.lock_state().item_list.clear_layout();
            }

            // #29 Timecharm Guide side checklist panel on Inventory or Rift Guide
            if tc_en
                && (title.eq_ignore_ascii_case("Crafting")
                    || title.eq_ignore_ascii_case("Inventory")
                    || title.contains("Rift Guide"))
            {
                let mut st = self.lock_state();
                if st.config.setting_bool("timecharm_guide", "side_panel", true) {
                    let rows = st.timecharm.checklist_rows();
                    if !rows.is_empty() {
                        let pw = (screen_size[0] * 0.28).clamp(130.0, 210.0);
                        let ph = (rows.len() as f32 * 11.0 + 22.0).min(screen_size[1] - 12.0);
                        let px = 4.0;
                        let py = 6.0;
                        st.timecharm.last_panel_rect = Some([px, py, pw, ph]);
                        event.draw.fill([px, py, pw, ph], 0xCC10_1216);
                        event.draw.text(
                            &format!("Timecharms {}/8", st.timecharm.secured_count()),
                            [px + 4.0, py + 4.0],
                            0xFF55_FFFF,
                            true,
                        );
                        let max_rows = ((ph - 20.0) / 11.0).floor().max(1.0) as usize;
                        for (i, (_, label, is_done, _)) in rows
                            .iter()
                            .skip(st.timecharm.scroll)
                            .take(max_rows)
                            .enumerate()
                        {
                            let ry = py + 16.0 + i as f32 * 11.0;
                            if hud::point_in_rect(mouse, [px, ry, pw, 11.0]) {
                                event.draw.fill([px + 2.0, ry, pw - 4.0, 10.0], 0x30FF_FFFF);
                            }
                            let prefix = if *is_done { "✓ " } else { "○ " };
                            let col = if *is_done { 0xFF55_FF55 } else { 0xFFFF_EE88 };
                            event.draw.text_scaled(
                                &format!("{prefix}{label}"),
                                [px + 4.0, ry + 1.0],
                                col,
                                true,
                                0.78,
                            );
                        }
                    } else {
                        st.timecharm.last_panel_rect = None;
                    }
                } else {
                    st.timecharm.last_panel_rect = None;
                }
            } else {
                self.lock_state().timecharm.last_panel_rect = None;
            }
            return;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        st.ensure_loaded(files);
        st.last_screen_size = event.draw.size();
        match st.active_screen {
            ActiveScreen::ClickGui => {
                ui::render_click_gui(event.draw, &st.config, &st.click_gui, event.screen.mouse);
            }
            ActiveScreen::HudEditor => {
                st.last_hud_text_widths.clear();
                for spec in ALL_HUDS {
                    st.last_hud_text_widths
                        .push(hud::max_preview_width(event.draw, spec.preview_text));
                }
                hud::render_hud_editor(event.draw, &st.config, &st.hud_editor, event.screen.mouse);
            }
            ActiveScreen::DyePreview => {
                let screen = event.draw.size();
                let layout = DyePreviewState::panel_layout(screen);
                let now_ms = host.millis();
                event.draw.fill([0.0, 0.0, screen[0], screen[1]], 0x7700_0000);
                event.draw.fill(layout.panel, 0xEE14_1622);
                event.draw.text(
                    "Dye Preview",
                    [layout.panel[0] + 12.0, layout.panel[1] + 10.0],
                    0xFFFF_FFFF,
                    true,
                );
                event.draw.fill(layout.search_box, 0xFF22_2536);
                let q_txt = if st.dye_preview.search.is_empty() {
                    "Search dyes..."
                } else {
                    st.dye_preview.search.as_str()
                };
                event.draw.text(
                    q_txt,
                    [layout.search_box[0] + 4.0, layout.search_box[1] + 5.0],
                    0xFFDD_DDEE,
                    true,
                );
                event.draw.fill(layout.clear_btn, 0xFF3A_3D52);
                event.draw.text(
                    "Clear",
                    [layout.clear_btn[0] + 10.0, layout.clear_btn[1] + 5.0],
                    0xFFFF_FFFF,
                    true,
                );
                event.draw.fill(layout.close_btn, 0xFF7A_2E3B);
                event.draw.text(
                    "X",
                    [layout.close_btn[0] + 7.0, layout.close_btn[1] + 5.0],
                    0xFFFF_FFFF,
                    true,
                );
                let slot_names = ["Helmet", "Chestplate", "Leggings", "Boots"];
                let eq_slots = [
                    EquipmentSlot::Head,
                    EquipmentSlot::Chest,
                    EquipmentSlot::Legs,
                    EquipmentSlot::Feet,
                ];
                for (i, sname) in slot_names.iter().enumerate() {
                    let tab = DyePreviewState::slot_tab_rect(&layout, i);
                    let active = st.dye_preview.selected_slot == i;
                    event
                        .draw
                        .fill(tab, if active { 0xFF6D_28D9 } else { 0xFF24_2738 });
                    if let Some(stack) = host.local_equipment(eq_slots[i]) {
                        let _ = event.draw.item_stack(&stack, [tab[0] + 3.0, tab[1] + 3.0], 16.0);
                    }
                    event.draw.text_scaled(
                        sname,
                        [tab[0] + 22.0, tab[1] + 7.0],
                        0xFFFF_FFFF,
                        true,
                        0.85,
                    );
                }
                let cols = ((layout.grid[2] / 88.0).floor() as usize).max(1);
                let col_w = layout.grid[2] / cols as f32;
                let row_h = 24.0;
                let max_rows = ((layout.grid[3] / row_h).floor() as usize).max(1);
                let dyes = st.dye_preview.filtered_dyes();
                let picked = st.dye_preview.preview_picks[st.dye_preview.selected_slot].as_deref();
                for (idx, dye) in dyes
                    .iter()
                    .skip(st.dye_preview.scroll * cols)
                    .take(max_rows * cols)
                    .enumerate()
                {
                    let r = idx / cols;
                    let c = idx % cols;
                    let x = layout.grid[0] + c as f32 * col_w;
                    let y = layout.grid[1] + r as f32 * row_h;
                    let is_sel = picked == Some(dye.id.as_str());
                    event.draw.fill(
                        [x + 1.0, y + 1.0, col_w - 3.0, row_h - 3.0],
                        if is_sel { 0xFF4C_1D95 } else { 0xFF1F_2232 },
                    );
                    event
                        .draw
                        .fill([x + 4.0, y + 4.0, 14.0, 14.0], dye.color_at(now_ms));
                    event.draw.text_scaled(
                        &dye.name,
                        [x + 21.0, y + 7.0],
                        0xFFFF_FFFF,
                        true,
                        0.72,
                    );
                }
            }
            ActiveScreen::None => {}
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            let mut st = self.lock_state();
            if st.config.module_enabled("item_list", false) {
                if let Some(sr) = st.item_list.last_search_rect
                    && hud::point_in_rect(event.screen.mouse, sr)
                {
                    st.item_list.search_focused = true;
                    return Flow::Cancel;
                }
                if let Some(hr) = st.item_list.last_header_rect
                    && hud::point_in_rect(event.screen.mouse, hr)
                {
                    let per_page = st
                        .item_list
                        .last_layout
                        .map(|l| l.per_page())
                        .unwrap_or(1);
                    if event.screen.mouse[0] < hr[0] + hr[2] * 0.5 {
                        st.item_list.prev_page(per_page);
                    } else {
                        st.item_list.next_page(per_page);
                    }
                    return Flow::Cancel;
                }
                if let Some(pr) = st.item_list.last_panel_rect
                    && hud::point_in_rect(event.screen.mouse, pr)
                {
                    st.item_list.search_focused = false;
                    return Flow::Cancel;
                }
                st.item_list.search_focused = false;
            }
            if st.config.module_enabled("timecharm_guide", false)
                && let Some(pr) = st.timecharm.last_panel_rect
                && hud::point_in_rect(event.screen.mouse, pr)
            {
                let row_idx = ((event.screen.mouse[1] - (pr[1] + 16.0)) / 11.0).floor() as isize;
                if row_idx >= 0 {
                    let rows = st.timecharm.checklist_rows();
                    if let Some((step_id, label, _, pos_opt)) =
                        rows.get(st.timecharm.scroll + row_idx as usize)
                    {
                        if event.button == 1
                            && let Some(pos) = *pos_opt
                            && let Some(pp) = st.last_player_pos
                        {
                            st.navigation.start_to(pos, label.clone(), pp);
                        } else if event.button == 0 {
                            st.timecharm.toggle_step(step_id);
                        }
                    }
                }
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        st.ensure_loaded(files);
        let screen = st.screen_size_or_rect(event.screen.rect);
        let mouse = event.screen.mouse;
        match st.active_screen {
            ActiveScreen::ClickGui => {
                let RuntimeState {
                    config, click_gui, ..
                } = &mut *st;
                match ui::on_mouse_down(screen, mouse, event.button, config, click_gui) {
                    UiAction::DirtyConfig => {
                        st.config_dirty = true;
                        st.flush_if_dirty(files);
                    }
                    UiAction::SwitchToHudEditor => {
                        st.active_screen = ActiveScreen::HudEditor;
                        st.hud_editor.dragging = None;
                    }
                    UiAction::CloseScreen => {
                        st.pending_close = true;
                    }
                    UiAction::None => {}
                }
                Flow::Cancel
            }
            ActiveScreen::HudEditor => {
                let RuntimeState {
                    config,
                    hud_editor,
                    last_hud_text_widths,
                    ..
                } = &mut *st;
                match hud::editor_mouse_down(
                    screen,
                    mouse,
                    event.button,
                    config,
                    hud_editor,
                    last_hud_text_widths,
                ) {
                    EditorAction::OpenClickGui => {
                        st.active_screen = ActiveScreen::ClickGui;
                    }
                    EditorAction::DirtyConfig => {
                        st.config_dirty = true;
                        st.flush_if_dirty(files);
                    }
                    EditorAction::None => {}
                }
                Flow::Cancel
            }
            ActiveScreen::DyePreview => {
                match st.dye_preview.on_mouse_down(screen, mouse, event.button) {
                    DyeUiAction::Close => st.pending_close = true,
                    DyeUiAction::Picked => {
                        if st.config.setting_choice("dye_preview", "mode", 2, 0) == 1 {
                            let eq = [
                                EquipmentSlot::Head,
                                EquipmentSlot::Chest,
                                EquipmentSlot::Legs,
                                EquipmentSlot::Feet,
                            ];
                            let slot = st.dye_preview.selected_slot;
                            if let Some(stack) = host.local_equipment(eq[slot]) {
                                let key = skyblock_custom_data_string(&stack, "uuid")
                                    .or_else(|| skyblock_item_id(&stack).map(|id| format!("id:{id}")));
                                if let Some(k) = key {
                                    let picked = st.dye_preview.preview_picks[slot].clone();
                                    match picked {
                                        Some(d) => {
                                            st.dye_preview.saved.insert(k, d);
                                        }
                                        None => {
                                            st.dye_preview.saved.remove(&k);
                                        }
                                    }
                                    st.dye_preview.dirty = true;
                                    st.dye_preview.save_if_dirty(files);
                                }
                            }
                        }
                    }
                    DyeUiAction::None => {}
                }
                Flow::Cancel
            }
            ActiveScreen::None => Flow::Continue,
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        _event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        ui::on_mouse_up(&mut st.click_gui);
        hud::editor_mouse_up(&mut st.hud_editor);
        st.flush_if_dirty(files);
        Flow::Cancel
    }

    fn screen_mouse_dragged_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseDraggedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        let screen = st.screen_size_or_rect(event.screen.rect);
        let mouse = event.screen.mouse;
        match st.active_screen {
            ActiveScreen::ClickGui => {
                let RuntimeState {
                    config, click_gui, ..
                } = &mut *st;
                if ui::on_mouse_drag(screen, mouse, event.button, config, click_gui) {
                    st.config_dirty = true;
                }
                Flow::Cancel
            }
            ActiveScreen::HudEditor => {
                let RuntimeState {
                    config, hud_editor, ..
                } = &mut *st;
                if hud::editor_mouse_drag(screen, mouse, event.button, config, hud_editor)
                    == EditorAction::DirtyConfig
                {
                    st.config_dirty = true;
                }
                Flow::Cancel
            }
            ActiveScreen::DyePreview => Flow::Cancel,
            ActiveScreen::None => Flow::Continue,
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            let mut st = self.lock_state();
            if st.config.module_enabled("magical_power", false)
                && let Some(pr) = st.magical_power.last_panel_rect
                && hud::point_in_rect(event.screen.mouse, pr)
            {
                if event.scroll[1] < 0.0 {
                    st.magical_power.scroll = st.magical_power.scroll.saturating_add(3);
                } else {
                    st.magical_power.scroll = st.magical_power.scroll.saturating_sub(3);
                }
                return Flow::Cancel;
            }
            if st.config.module_enabled("item_list", false)
                && let Some(pr) = st.item_list.last_panel_rect
                && hud::point_in_rect(event.screen.mouse, pr)
            {
                let per_page = st
                    .item_list
                    .last_layout
                    .map(|l| l.per_page())
                    .unwrap_or(1);
                if event.scroll[1] < 0.0 {
                    st.item_list.next_page(per_page);
                } else {
                    st.item_list.prev_page(per_page);
                }
                return Flow::Cancel;
            }
            if st.config.module_enabled("timecharm_guide", false)
                && let Some(pr) = st.timecharm.last_panel_rect
                && hud::point_in_rect(event.screen.mouse, pr)
            {
                if event.scroll[1] < 0.0 {
                    st.timecharm.scroll = st.timecharm.scroll.saturating_add(1);
                } else {
                    st.timecharm.scroll = st.timecharm.scroll.saturating_sub(1);
                }
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui {
            let screen = st.screen_size_or_rect(event.screen.rect);
            ui::on_scroll(screen, event.scroll[1], &mut st.click_gui);
            return Flow::Cancel;
        }
        if st.active_screen == ActiveScreen::DyePreview {
            if event.scroll[1] < 0.0 {
                st.dye_preview.scroll = st.dye_preview.scroll.saturating_add(1);
            } else {
                st.dye_preview.scroll = st.dye_preview.scroll.saturating_sub(1);
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            if self.kuudra_qol_in_kuudra.load(Ordering::Acquire)
                && self
                    .lock_state()
                    .config
                    .setting_bool("kuudra_qol", "shop_keybinds", false)
                && let Some(digit_str) = event.key.strip_prefix("key.keyboard.")
                && digit_str.len() == 1
                && let Some(d) = digit_str.chars().next()
                && ('1'..='9').contains(&d)
                && host
                    .screen_title()
                    .is_some_and(|t| t.contains("Perk") || t.contains("Shop"))
                && let Some(menu) = host.screen_menu()
            {
                let target_idx = (d as u8 - b'1') as usize;
                let count = menu.slot_count(host).unwrap_or(0);
                let kinds = menu.slot_kinds(host).unwrap_or_default();
                let mut visible_idx = 0usize;
                let mut matched_slot = None;
                for idx in 0..count {
                    if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                        continue;
                    }
                    if let Some(Some(stack)) = menu.slot(host, idx) {
                        let name = item_hover_name_plain(&stack, host);
                        if !qol::is_useless_perk_slot(&name) {
                            if visible_idx == target_idx {
                                matched_slot = Some(idx);
                                break;
                            }
                            visible_idx += 1;
                        }
                    }
                }
                if let Some(slot) = matched_slot {
                    self.lock_state().pending_shop_click_slot = Some(slot);
                    return Flow::Cancel;
                }
            }
            let mut st = self.lock_state();
            if st.config.module_enabled("item_list", false) && st.item_list.search_focused {
                if event.key == "key.keyboard.backspace" {
                    let mut q = st.item_list.query.clone();
                    q.pop();
                    st.item_list.set_query(q);
                    return Flow::Cancel;
                }
                if event.key == "key.keyboard.escape"
                    || event.key == "key.keyboard.enter"
                    || event.key == "key.keyboard.kp.enter"
                {
                    st.item_list.search_focused = false;
                    return Flow::Cancel;
                }
            }
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui && ui::on_key(event.key, &mut st.click_gui) {
            return Flow::Cancel;
        }
        if st.active_screen == ActiveScreen::DyePreview
            && st.dye_preview.search_focused
            && event.key == "key.keyboard.backspace"
        {
            st.dye_preview.search.pop();
            st.dye_preview.scroll = 0;
            return Flow::Cancel;
        }
        // Let Escape fall through so Horizon closes the mod screen natively.
        if event.key == "key.keyboard.escape" {
            return Flow::Continue;
        }
        Flow::Cancel
    }

    fn screen_char_typed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenCharTypedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            let mut st = self.lock_state();
            if st.config.module_enabled("item_list", false)
                && st.item_list.search_focused
                && !event.c.is_control()
                && st.item_list.query.len() < 96
            {
                let mut q = st.item_list.query.clone();
                q.push(event.c);
                st.item_list.set_query(q);
                return Flow::Cancel;
            }
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui && ui::on_char(event.c, &mut st.click_gui) {
            return Flow::Cancel;
        }
        if st.active_screen == ActiveScreen::DyePreview
            && st.dye_preview.search_focused
            && !event.c.is_control()
            && st.dye_preview.search.len() < 48
        {
            st.dye_preview.search.push(event.c);
            st.dye_preview.scroll = 0;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_closing(&self, host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            let files = host.config_files();
            let mut st = self.lock_state();
            st.croesus.on_screen_closed();
            st.sack_value.on_screen_closed();
            st.magical_power.on_screen_closed();
            st.item_list.clear_layout();
            st.item_list.search_focused = false;
            st.timecharm.last_panel_rect = None;
            st.flush_if_dirty(files);
            return;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        st.active_screen = ActiveScreen::None;
        st.pending_close = false;
        st.click_gui.search_focused = false;
        st.dye_preview.search_focused = false;
        ui::on_mouse_up(&mut st.click_gui);
        hud::editor_mouse_up(&mut st.hud_editor);
        st.flush_if_dirty(files);
    }
}
