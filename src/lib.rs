mod core;
mod features;

use core::commands::{self, FeetCommand};
use core::config::{FeetConfig, MOD_VERSION, SettingValue, load_config, save_config};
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
    SyntheticStackCache, etherwarp_item_info, item_dyed_color, item_hover_name_plain,
    item_lore_plain, item_weapon_strength, legacy_to_text, skyblock_custom_data_int,
    skyblock_custom_data_string, skyblock_enchantments, skyblock_item_id,
    skyblock_rune_whitelist_key,
};
use core::location::{Island, LocationState};
use core::party::PartyState;
use core::prices::{PriceStore, PriceUpdateOutcome, load_price_cache, save_price_cache};
use core::protocol::{BossBarSnapshot, ServerMetrics, SessionSnapshot, decode_hypixel_location};
use core::render3d::{self, Aabb, BoxStyle};
use core::repo::RepoStore;
use core::text::strip_control_codes;
use core::ticks::TickScheduler;
use core::ui::{self, ActiveScreen, ClickGuiState, UiAction};
use features::dungeon::etherwarp_aim::{
    self, BlockFlags, EtherwarpConfig, EtherwarpHit, EtherwarpSoundAction,
};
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
use features::kuudra::pearls::{PearlMarker, PearlsState};
use features::kuudra::qol::{self, RequeueState, ShitterList};
use features::kuudra::reminders::{
    KuudraRemindersState, format_stomach_hp, is_in_stomach, is_tuxedo_chestplate,
};
use features::kuudra::state::{KuudraRunState, KuudraTier};
use features::kuudra::supplies::{
    self, SUPPLY_REEL_RADIUS, SuppliesConfig, SuppliesState, bobber_in_reel_range,
    crate_in_reel_range, pile_from_no_pre_id,
};
use features::kuudra::trackers::{ChestCounterState, KuudraTrackersState};
use features::kuudra::waypoints_data::{KuudraWaypoints, load_kuudra_waypoints};
use features::kuudra::{scan_kuudra_world, worn_armor_stacks};
use features::render::armor_hud::{self, DurabilityMode};
use features::render::arrow_hitboxes::{self, ArrowHitboxesConfig};
use features::render::block_overlay::{self, BlockOverlayConfig};
use features::render::camera_tweaks::{self, CameraTweaksConfig, HurtCamAction};
use features::render::chat_waypoints::{ChatWaypointsConfig, ChatWaypointsState};
use features::render::cps_counter::CpsState;
use features::render::dropped_items::{self, DroppedItemsConfig};
use features::render::hud_hiders::{self, HudHidersConfig, StatusHeartKind, StatusRowSnapshot};
use features::render::lava_replacement::{self, LavaReplaceConfig, WATER_TINT_ARGB};
use features::render::loading_screen::{self, LoadingScreenConfig};
use features::render::mob_health_bars::{self, MobBarEntry, MobHealthBarsState};
use features::render::nametag_hider::{self, NametagHiderConfig};
use features::render::peach_blossom::{self, PeachBlossomRng};
use features::render::player_visuals::{self, PlayerVisualsConfig};
use features::render::rarity_outline::{self, SkyBlockRarity};
use features::render::render_hiders;
use features::render::sound_manager::{
    self, SOUND_MANAGER_FILE, SoundDecision, SoundManagerPresetFlags, SoundManagerState,
    SoundRule,
};
use features::render::time_dark_mode::{self, TimeDarkConfig};
use features::render::viewmodel::{self, ViewmodelConfig};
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
use features::skyblock::copy_chat::{self, CopyChatState};
use features::skyblock::corpse_pathfinder::{self, CorpsePathfinderState, VoxelGrid};
use features::skyblock::corpse_profit::{
    self, CorpseChatReport, CorpseProfitState, CorpseScope, in_glacite_area,
};
use features::skyblock::croesus_profit::{
    self, ChestPreview, CroesusProfitState, KuudraKey, KuudraPetRarity, is_croesus_run_title,
    is_dungeon_chest_title, is_kuudra_chest_title, parse_coin_cost, parse_croesus_slot_lore,
    resolve_chest_slot_reward,
};
use features::skyblock::dye_preview::{
    self, DYES_URL, DyePreviewState, DyeUiAction,
};
use features::skyblock::item_list::{self, ItemListState};
use features::skyblock::key_shortcuts::{
    KEY_SHORTCUTS_FILE, KeyShortcutsState, display_key_label, is_unbound_key,
    mouse_button_to_key_name,
};
use features::skyblock::loadout_keybinds::{
    self, ContainerSlotInfo, LOADOUT_KEYBINDS_FILE, LoadoutAction, LoadoutKeybindsState,
};
use features::skyblock::magical_power::{
    self, MagicalPowerState, OwnedAccessory, parse_accessory_bag_title,
};
use features::skyblock::navigation::{self, Graph, NavigationState};
use features::skyblock::pack_disabler::{
    self, ModelStripMode, PACK_DISABLER_FILE, PackBlockMode, PackDisablerField, PackDisablerState,
    PackDisablerTab, PackDisablerUiAction, ReplaceMatchKind,
};
pub use features::skyblock::pack_disabler::{
    ItemRewrite as PackDisablerItemRewrite, SkullProfileSpec as PackDisablerSkullProfile,
};
use features::skyblock::sack_value::{
    SackEntry, SackValueState, instant_sell_price, is_sack_title, parse_stored_amount,
};
use features::skyblock::party_commands::{
    self, PartyCmdAction, PartyCmdConfig, PartyCmdContext, PartyCmdMode, PartyCommandsState,
};
use features::skyblock::protect_item::{
    PROTECTED_ITEMS_PATH, ProtectedItemsState, is_dangerous_menu_title,
};
use features::skyblock::ragnarock::{
    AlertStyle, MessageStyle, RAG_ID, RagnarockAction, RagnarockConfig, RagnarockState,
    is_ragnarock_sound,
};
use features::skyblock::send_coords::{SendChatChannel, SendCoordsState};
use features::skyblock::slot_locking::{self, LockKeyOutcome, SLOT_LOCKS_PATH, SlotLockingState};
use features::skyblock::ultra_rare_book_alert::{
    UltraRareState, detect_ultra_rare_slot, is_superpairs_title,
};
use mod_api::{
    AddSectionGeometryEvent, BiomeColorsEvent, BlockEntityDrawContext, BlockHighlightEvent,
    BlockKey, BlockPart,
    BlockRenderVisibilityEvent, BlockScreenEffect,
    CameraDistanceEvent, CameraOverlay, CameraOverlayPreEvent, CameraSubmersionEvent, CameraType,
    CameraTypeCycleEvent, ClickInput,
    ClientBlockChangedEvent, ClientChatClearEvent, ClientChatReceivedEvent, ClientClickInputEvent,
    ClientConnectionInitEvent, ClientHost,
    ClientHttpResponseEvent, ClientLevelLoadEvent, ClientLevelUnloadEvent, ClientOption,
    ClientOptionValue, ClientPacketEvent,
    ClientPacketSendEvent, ClientParticleAddedEvent, ClientPlayerLoggingOutEvent,
    ClientTickPostEvent, Command, CommandEvent, ComputeHandFovEvent, ConfigFiles, ConfigPath,
    ContainerMouseInput,
    ContainerMouseInputPreEvent, DarknessScaleEvent, DrawContext, EquipmentRenderPart,
    EquipmentRenderSlot,
    EquipmentSlot, ExtractBlockScreenEffectEvent, FogType, Flow, GuiDraw, GuiEntity,
    GuiEntityLook, GuiEntityView, GuiLayerPreEvent, Hand, HealthHudEvent, Hooks,
    HttpFailure,
    HttpOutcome, HurtCameraEvent, Identifier, InputKeyEvent, ItemDisplayContext, ItemStack,
    ItemTooltipEvent, KeyAction,
    KeyConflictContext,
    KeyMappingPreEvent, KeyRegistration, LevelLoadingStyleEvent, LightLayer, LivingModelPosedEvent,
    LoopContext, MenuClick,
    MenuSlotKind,
    MouseButton, MouseButtonPostEvent, NauseaDistortionPreEvent, NightVisionScaleEvent,
    ParticleKey, ParticleOptions,
    PlaySoundEvent,
    RegisterClientCommandsEvent, Registrar, RegistrationContext, RenderEntityFlamesPreEvent,
    RenderFramePreEvent,
    RenderGuiPostEvent,
    RenderHandEvent, RenderLivingTintEvent, RenderNameTagEvent, RenderNonLivingPreEvent,
    RenderPlayerPreEvent, RenderWeatherEvent, RenderWornEquipmentEvent, ScreenCharTypedPreEvent,
    ScreenClosingEvent,
    ScreenExclusionAreasEvent,
    ScreenKeyPressedPreEvent, ScreenKeyReleasedPreEvent, ScreenMouseButtonPressedPreEvent,
    ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderForegroundEvent,
    ScreenRenderInventoryMobEffectsEvent, ScreenRenderPostEvent,
    ScreenTransparentBackgroundEvent, SectionGeometry, SectionGeometryContext, SectionQuad,
    ShouldCauseReequipAnimationInSlotEvent, SkyEnvironmentEvent,
    SoundPlay, SubmitCustomGeometryEvent,
    SwapWith, Text, TextHover, TickWeatherEffectsEvent, WorldDepth, WorldDrawContext,
};
use mod_api::client::hud_layout::{Blend, HeartKind};
use mod_api::text::{TextClick, TextStyle};
use std::borrow::Cow;
use std::cell::Cell;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering};

const MOD_ID: &str = "feet";
const SESSION_SYNC_INTERVAL_TICKS: u64 = 10;
const KEY_OPEN_GUI: &str = "open_gui";
const KEY_SEND_COORDS: &str = "send_coords";
const KEY_PCMD_RUN: &str = "pcmd_run";

struct PackDisablerLive {
    block_mode: PackBlockMode,
    strip_mode: ModelStripMode,
    state: PackDisablerState,
}

impl Default for PackDisablerLive {
    fn default() -> Self {
        Self {
            block_mode: PackBlockMode::HypixelOnly,
            strip_mode: ModelStripMode::KeepWhitelisted,
            state: PackDisablerState::default(),
        }
    }
}

static PACK_DISABLER_BLOCK_ACTIVE: AtomicBool = AtomicBool::new(false);
static PACK_DISABLER_ITEM_ACTIVE: AtomicBool = AtomicBool::new(false);
static PACK_DISABLER_LIVE: OnceLock<Mutex<PackDisablerLive>> = OnceLock::new();

thread_local! {
    static PACK_DISABLER_REENTRY: Cell<bool> = const { Cell::new(false) };
}

fn pack_disabler_live() -> &'static Mutex<PackDisablerLive> {
    PACK_DISABLER_LIVE.get_or_init(|| Mutex::new(PackDisablerLive::default()))
}

pub struct PackDisablerRewriteGuard;

impl Drop for PackDisablerRewriteGuard {
    fn drop(&mut self) {
        PACK_DISABLER_REENTRY.with(|f| f.set(false));
    }
}

pub fn pack_disabler_enter_rewrite() -> PackDisablerRewriteGuard {
    PACK_DISABLER_REENTRY.with(|f| f.set(true));
    PackDisablerRewriteGuard
}

pub fn pack_disabler_on_pack_push(url: &str) -> bool {
    if !PACK_DISABLER_BLOCK_ACTIVE.load(Ordering::Acquire) {
        return false;
    }
    let mut live = pack_disabler_live()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if pack_disabler::should_block_pack_url(live.block_mode, url) {
        live.state.last_pack_url = Some(url.to_owned());
        true
    } else {
        false
    }
}

pub fn pack_disabler_item_active() -> bool {
    PACK_DISABLER_ITEM_ACTIVE.load(Ordering::Acquire)
        && !PACK_DISABLER_REENTRY.with(Cell::get)
}

pub fn pack_disabler_hotbar_uncached() -> bool {
    PACK_DISABLER_ITEM_ACTIVE.load(Ordering::Acquire)
        || DYE_PREVIEW_ACTIVE.load(Ordering::Acquire)
}

pub fn pack_disabler_format_rune_key(rune_name: &str, level: i32) -> Option<String> {
    pack_disabler::format_rune_whitelist_key(rune_name, level)
}

pub fn pack_disabler_resolve_rewrite(
    sb_id: Option<&str>,
    uuid: Option<&str>,
    item_model: Option<&str>,
    rune_key: Option<&str>,
    model_loaded: bool,
) -> Option<PackDisablerItemRewrite> {
    let live = pack_disabler_live()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    live.state.resolve_item_rewrite(
        live.strip_mode,
        sb_id,
        uuid,
        item_model,
        rune_key,
        model_loaded,
    )
}

fn sync_pack_disabler_live(config: &FeetConfig, state: &PackDisablerState) {
    let mod_en = config.module_enabled("pack_disabler", false);
    let block_en = mod_en && config.setting_bool("pack_disabler", "block_server_pack", false);
    let block_mode = PackBlockMode::from_choice(config.setting_choice(
        "pack_disabler",
        "block_scope",
        2,
        0,
    ));
    let strip_mode = ModelStripMode::from_choice(config.setting_choice(
        "pack_disabler",
        "model_mode",
        3,
        0,
    ));
    let item_en = mod_en;
    {
        let mut live = pack_disabler_live()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let last_url = live.state.last_pack_url.clone();
        live.block_mode = block_mode;
        live.strip_mode = strip_mode;
        live.state.whitelist = state.whitelist.clone();
        live.state.replacements = state.replacements.clone();
        if live.state.last_pack_url.is_none() {
            live.state.last_pack_url = last_url;
        }
    }
    PACK_DISABLER_BLOCK_ACTIVE.store(block_en, Ordering::Release);
    PACK_DISABLER_ITEM_ACTIVE.store(item_en, Ordering::Release);
}

#[derive(Default)]
struct DyePreviewLive {
    preview_open: bool,
    stay_enabled: bool,
    preview_picks: [Option<String>; 4],
    worn_keys: [Option<String>; 4],
    saved: std::collections::HashMap<String, String>,
    dyes: std::collections::HashMap<String, Vec<u32>>,
}

static DYE_PREVIEW_ACTIVE: AtomicBool = AtomicBool::new(false);
static DYE_PREVIEW_NOW_MS: AtomicU64 = AtomicU64::new(0);
static DYE_PREVIEW_LIVE: OnceLock<Mutex<DyePreviewLive>> = OnceLock::new();

thread_local! {
    static DYE_LOCAL_ARMOR: Cell<bool> = const { Cell::new(false) };
}

fn dye_preview_live() -> &'static Mutex<DyePreviewLive> {
    DYE_PREVIEW_LIVE.get_or_init(|| Mutex::new(DyePreviewLive::default()))
}

pub fn dye_preview_enter_local_armor() {
    DYE_LOCAL_ARMOR.with(|d| d.set(true));
}

pub fn dye_preview_exit_local_armor() {
    DYE_LOCAL_ARMOR.with(|d| d.set(false));
}

pub fn dye_preview_local_armor_active() -> bool {
    DYE_PREVIEW_ACTIVE.load(Ordering::Acquire) && DYE_LOCAL_ARMOR.with(Cell::get)
}

pub fn dye_preview_item_active() -> bool {
    DYE_PREVIEW_ACTIVE.load(Ordering::Acquire) && !PACK_DISABLER_REENTRY.with(Cell::get)
}

pub fn dye_preview_armor_abgr(
    item_id: &str,
    uuid: Option<&str>,
    sb_id: Option<&str>,
) -> Option<u32> {
    let slot = dye_preview::armor_slot_for_item(item_id)?;
    let live = dye_preview_live()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let dye_id = if live.preview_open {
        live.preview_picks[slot].as_deref()
    } else if live.stay_enabled {
        let key = dye_preview::item_save_key(uuid, sb_id, Some(item_id))?;
        live.saved.get(&key).map(String::as_str)
    } else {
        None
    }?;
    let frames = live.dyes.get(dye_id)?;
    let rgb = dye_preview::color_from_frames(frames, DYE_PREVIEW_NOW_MS.load(Ordering::Relaxed))? as u32;
    Some(dye_preview::rgb_to_abgr(rgb))
}

pub fn dye_preview_item_color(
    item_id: &str,
    uuid: Option<&str>,
    sb_id: Option<&str>,
) -> Option<i32> {
    if !dye_preview::is_dyeable_item(item_id) {
        return None;
    }
    let key = dye_preview::item_save_key(uuid, sb_id, Some(item_id))?;
    let live = dye_preview_live()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let dye_id = if live.preview_open {
        live.worn_keys
            .iter()
            .enumerate()
            .find_map(|(i, wk)| (wk.as_deref() == Some(key.as_str())).then_some(i))
            .and_then(|slot| live.preview_picks[slot].as_deref())
            .or_else(|| live.stay_enabled.then(|| live.saved.get(&key).map(String::as_str)).flatten())
    } else if live.stay_enabled {
        live.saved.get(&key).map(String::as_str)
    } else {
        None
    }?;
    let frames = live.dyes.get(dye_id)?;
    dye_preview::color_from_frames(frames, DYE_PREVIEW_NOW_MS.load(Ordering::Relaxed))
}

fn sync_dye_preview_live(config: &FeetConfig, state: &DyePreviewState, preview_open: bool) {
    let mod_en = config.module_enabled("dye_preview", false);
    let stay_enabled = mod_en && config.setting_choice("dye_preview", "mode", 2, 0) == 1;
    let has_picks = state.preview_picks.iter().any(Option::is_some);
    let active = !state.dyes.is_empty()
        && ((preview_open && has_picks) || (stay_enabled && !state.saved.is_empty()));
    {
        let mut live = dye_preview_live()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        live.preview_open = preview_open;
        live.stay_enabled = stay_enabled;
        live.preview_picks = state.preview_picks.clone();
        live.worn_keys = state.worn_keys.clone();
        live.saved = state.saved.clone();
        if live.dyes.len() != state.dyes.len() {
            live.dyes = state
                .dyes
                .iter()
                .map(|d| (d.id.clone(), d.frames.clone()))
                .collect();
        }
    }
    DYE_PREVIEW_ACTIVE.store(active, Ordering::Release);
}

fn read_worn_dye_keys(host: &dyn ClientHost) -> [Option<String>; 4] {
    let eq = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
    ];
    std::array::from_fn(|i| {
        let stack = host.local_equipment(eq[i])?;
        let uuid = skyblock_custom_data_string(&stack, "uuid");
        let sb_id = skyblock_item_id(&stack);
        let mc_item = stack.item().id(host);
        dye_preview::item_save_key(uuid.as_deref(), sb_id.as_deref(), Some(&mc_item))
    })
}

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
    cps: CpsState,
    send_coords: SendCoordsState,
    ragnarock: RagnarockState,
    ultra_rare: UltraRareState,
    party_commands: PartyCommandsState,
    corpse_profit: CorpseProfitState,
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
    kuudra_run: KuudraRunState,
    kuudra_waypoints: KuudraWaypoints,
    kuudra_waypoints_loaded: bool,
    kuudra_supplies: SuppliesState,
    kuudra_pearls: PearlsState,
    kuudra_pearl_markers: Vec<PearlMarker>,
    last_title_packet_seq: u64,
    last_title_clear_seq: u64,
    last_title_text: Option<String>,
    last_subtitle_text: Option<String>,
    chat_waypoints: ChatWaypointsState,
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
    repo: RepoStore,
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
    croesus: CroesusProfitState,
    sack_value: SackValueState,
    magical_power: MagicalPowerState,
    item_list: ItemListState,
    item_stacks: SyntheticStackCache,
    dye_preview: DyePreviewState,
    timecharm: TimecharmGuideState,
    peach_rng: PeachBlossomRng,
    protect_item: ProtectedItemsState,
    slot_locking: SlotLockingState,
    pending_slot_lock_msg: Option<String>,
    copy_chat: CopyChatState,
    key_shortcuts: KeyShortcutsState,
    loadout_keybinds: LoadoutKeybindsState,
    pack_disabler: PackDisablerState,
    sound_manager: SoundManagerState,
    pending_loadout_click_slot: Option<usize>,
    saved_fullbright: Option<bool>,
    saved_brightness: Option<f32>,
    applied_fullbright: Option<bool>,
    lava_remesh_pulse: bool,
    pending_keybind_updates: Vec<(&'static str, String)>,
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
            kuudra_pearl_markers: Vec::new(),
            last_title_packet_seq: 0,
            last_title_clear_seq: 0,
            last_title_text: None,
            last_subtitle_text: None,
            chat_waypoints: ChatWaypointsState::default(),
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
            protect_item: ProtectedItemsState::default(),
            slot_locking: SlotLockingState::default(),
            pending_slot_lock_msg: None,
            copy_chat: CopyChatState::default(),
            key_shortcuts: KeyShortcutsState::default(),
            loadout_keybinds: LoadoutKeybindsState::default(),
            pack_disabler: PackDisablerState::default(),
            sound_manager: SoundManagerState::default(),
            pending_loadout_click_slot: None,
            saved_fullbright: None,
            saved_brightness: None,
            applied_fullbright: None,
            lava_remesh_pulse: false,
            pending_keybind_updates: Vec::new(),
        }
    }
}

impl RuntimeState {
    fn sync_registered_keybinds_from_host(&mut self, host: &dyn ClientHost) {
        for (mapping_id, module_id, setting_key, default_enabled) in [
            (KEY_OPEN_GUI, "click_gui", "open_gui_key", true),
            (KEY_SEND_COORDS, "send_coords", "keybind", false),
            (KEY_PCMD_RUN, "party_commands", "run_keybind", false),
        ] {
            if let Some((key, _)) = host.mod_key(MOD_ID, mapping_id) {
                let norm = if is_unbound_key(&key) {
                    String::new()
                } else {
                    key.to_ascii_lowercase()
                };
                self.config.set_setting_preserving_default(
                    module_id,
                    default_enabled,
                    setting_key,
                    SettingValue::Text(norm),
                );
            }
        }
    }

    fn apply_ui_action(&mut self, action: UiAction, files: &dyn ConfigFiles) {
        match action {
            UiAction::DirtyConfig => {
                self.config_dirty = true;
                self.flush_if_dirty(files);
            }
            UiAction::DirtyConfigAndSyncKeybind { mapping_id, key } => {
                self.config_dirty = true;
                self.pending_keybind_updates.push((mapping_id, key));
                self.flush_if_dirty(files);
            }
            UiAction::DirtyKeybinds => {
                self.flush_if_dirty(files);
            }
            UiAction::OpenPackDisabler => {
                self.active_screen = ActiveScreen::PackDisabler;
                self.pack_disabler.focused_field = None;
            }
            UiAction::OpenDyePreview => {
                if self.dye_preview.dyes.is_empty() && !self.dye_preview.dyes_requested {
                    self.dye_preview.dyes_requested = true;
                    self.http_queue
                        .enqueue(DYES_URL, core::http::HttpPurpose::DyeList);
                }
                self.active_screen = ActiveScreen::DyePreview;
                self.dye_preview.search_focused = false;
                sync_dye_preview_live(&self.config, &self.dye_preview, true);
            }
            UiAction::SwitchToHudEditor => {
                self.active_screen = ActiveScreen::HudEditor;
                self.hud_editor.dragging = None;
                self.hud_editor.resizing = None;
                self.hud_editor.selected = None;
            }
            UiAction::CloseScreen => {
                self.pending_close = true;
            }
            UiAction::None => {}
        }
    }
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
            if !self.dye_preview.saved.is_empty()
                && self.dye_preview.dyes.is_empty()
                && !self.dye_preview.dyes_requested
            {
                self.dye_preview.dyes_requested = true;
                self.http_queue
                    .enqueue(DYES_URL, core::http::HttpPurpose::DyeList);
            }
            sync_dye_preview_live(
                &self.config,
                &self.dye_preview,
                self.active_screen == ActiveScreen::DyePreview,
            );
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
        if !self.protect_item.loaded {
            let raw = ConfigPath::new(PROTECTED_ITEMS_PATH)
                .ok()
                .and_then(|p| files.read(&p).ok())
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            self.protect_item.load_from_json(&raw);
        }
        if !self.slot_locking.loaded {
            let raw = ConfigPath::new(SLOT_LOCKS_PATH)
                .ok()
                .and_then(|p| files.read(&p).ok())
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            self.slot_locking.load_from_json(&raw);
        }
        if !self.key_shortcuts.loaded {
            let raw = ConfigPath::new(KEY_SHORTCUTS_FILE)
                .ok()
                .and_then(|p| files.read(&p).ok())
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            self.key_shortcuts.load_from_json(&raw);
        }
        if !self.loadout_keybinds.loaded {
            let raw = ConfigPath::new(LOADOUT_KEYBINDS_FILE)
                .ok()
                .and_then(|p| files.read(&p).ok())
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            self.loadout_keybinds.load_from_json(&raw);
        }
        if !self.pack_disabler.loaded {
            let raw = ConfigPath::new(PACK_DISABLER_FILE)
                .ok()
                .and_then(|p| files.read(&p).ok())
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            self.pack_disabler.load_from_json(&raw);
            sync_pack_disabler_live(&self.config, &self.pack_disabler);
        }
        if !self.sound_manager.loaded {
            let raw = ConfigPath::new(SOUND_MANAGER_FILE)
                .ok()
                .and_then(|p| files.read(&p).ok())
                .and_then(|b| String::from_utf8(b).ok())
                .unwrap_or_default();
            self.sound_manager.load_from_json(&raw);
        }
    }

    fn chat_waypoints_cfg(&self) -> ChatWaypointsConfig {
        ChatWaypointsConfig {
            from_party: self
                .config
                .setting_bool("chat_waypoints", "from_party", true),
            from_guild: self
                .config
                .setting_bool("chat_waypoints", "from_guild", true),
            from_coop: self
                .config
                .setting_bool("chat_waypoints", "from_coop", true),
            from_all: self.config.setting_bool("chat_waypoints", "from_all", true),
            personal_waypoint: self
                .config
                .setting_bool("chat_waypoints", "personal_waypoint", false),
            duration_ms: (self.config.setting_number(
                "chat_waypoints",
                "duration_secs",
                10.0,
                300.0,
                60.0,
            ) * 1_000.0)
                .round() as u64,
            through_walls: self
                .config
                .setting_bool("chat_waypoints", "through_walls", true),
            show_beam: self
                .config
                .setting_bool("chat_waypoints", "show_beam", true),
            show_distance: self
                .config
                .setting_bool("chat_waypoints", "show_distance", true),
        }
    }

    fn supplies_cfg(&self) -> SuppliesConfig {
        SuppliesConfig {
            beacons: self.config.setting_bool("kuudra_supplies", "beacons", true),
            pile_waypoints: self
                .config
                .setting_bool("kuudra_supplies", "pile_waypoints", true),
            hide_supply_stands: self
                .config
                .setting_bool("kuudra_supplies", "hide_supply_stands", true),
            second_supply_alert: self
                .config
                .setting_bool("kuudra_supplies", "second_supply_alert", true),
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
            reel_range: self
                .config
                .setting_bool("kuudra_supplies", "reel_range", true),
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
        if self.protect_item.loaded && self.protect_item.dirty {
            if let Ok(path) = ConfigPath::new(PROTECTED_ITEMS_PATH) {
                let text = self.protect_item.to_json();
                let _ = files.write(&path, text.as_bytes());
            }
            self.protect_item.dirty = false;
        }
        if self.slot_locking.loaded && self.slot_locking.dirty {
            if let Ok(path) = ConfigPath::new(SLOT_LOCKS_PATH) {
                let text = self.slot_locking.to_json();
                let _ = files.write(&path, text.as_bytes());
            }
            self.slot_locking.dirty = false;
        }
        if self.key_shortcuts.loaded && self.key_shortcuts.dirty {
            if let Ok(path) = ConfigPath::new(KEY_SHORTCUTS_FILE) {
                let text = self.key_shortcuts.to_json();
                let _ = files.write(&path, text.as_bytes());
            }
            self.key_shortcuts.dirty = false;
        }
        if self.loadout_keybinds.loaded && self.loadout_keybinds.dirty {
            if let Ok(path) = ConfigPath::new(LOADOUT_KEYBINDS_FILE) {
                let text = self.loadout_keybinds.to_json();
                let _ = files.write(&path, text.as_bytes());
            }
            self.loadout_keybinds.dirty = false;
        }
        if self.pack_disabler.loaded && self.pack_disabler.dirty {
            if let Ok(path) = ConfigPath::new(PACK_DISABLER_FILE) {
                let text = self.pack_disabler.to_json();
                let _ = files.write(&path, text.as_bytes());
            }
            self.pack_disabler.dirty = false;
        }
        if self.sound_manager.loaded && self.sound_manager.dirty {
            if let Ok(path) = ConfigPath::new(SOUND_MANAGER_FILE) {
                let text = self.sound_manager.to_json();
                let _ = files.write(&path, text.as_bytes());
            }
            self.sound_manager.dirty = false;
        }
        if self.config_loaded && self.pack_disabler.loaded {
            sync_pack_disabler_live(&self.config, &self.pack_disabler);
        }
        if self.config_loaded && self.dye_preview.loaded {
            sync_dye_preview_live(
                &self.config,
                &self.dye_preview,
                self.active_screen == ActiveScreen::DyePreview,
            );
        }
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
        self.kuudra_pearl_markers.clear();
        self.last_title_text = None;
        self.last_subtitle_text = None;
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
        self.pending_loadout_click_slot = None;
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
        self.slot_locking.on_screen_closed();
        self.pending_slot_lock_msg = None;
        self.corpse_profit.clear_capture();
        self.reset_kuudra_transient_state();
        self.chat_waypoints.clear();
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
    tint_argb: Arc<AtomicU32>,
}

impl SectionGeometry for LavaWaterSectionGeometry {
    fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext) {
        if !self.active.load(Ordering::Acquire) {
            return;
        }
        let Some(&lava_key) = self.lava_key.get() else {
            return;
        };
        let raw_color = self.tint_argb.load(Ordering::Acquire);
        let quad_color = if raw_color == 0 {
            WATER_TINT_ARGB
        } else {
            raw_color
        };
        let translucent = lava_replacement::is_translucent_argb(quad_color);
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
                                    color: quad_color,
                                    light,
                                    translucent,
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
                                        color: quad_color,
                                        light,
                                        translucent,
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

struct BlockOverlayFrameTarget {
    seen_frame: u64,
    boxes: Vec<([f64; 3], [f64; 3])>,
}

#[derive(Default)]
struct DroppedItemFrameDraws {
    seen_frame: u64,
    entries: Vec<([f64; 3], u32, f32)>,
}

#[derive(Default)]
struct ArrowFramePositions {
    seen_frame: u64,
    positions: Vec<[f64; 3]>,
}

#[derive(Default)]
struct SoundManagerLive {
    presets: SoundManagerPresetFlags,
    rules: Vec<SoundRule>,
}

struct RenderHiderParticleKeys {
    damage_indicator: ParticleKey,
    heart: ParticleKey,
    entity_effect: ParticleKey,
    instant_effect: ParticleKey,
    crit: ParticleKey,
    enchanted_hit: ParticleKey,
    sweep_attack: ParticleKey,
    flame: ParticleKey,
    soul_fire_flame: ParticleKey,
    small_flame: ParticleKey,
    lava: ParticleKey,
    smoke: ParticleKey,
    large_smoke: ParticleKey,
    firework: ParticleKey,
    flash: ParticleKey,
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
    lava_tint_argb: Arc<AtomicU32>,
    lava_clear_fog: AtomicBool,
    water_clear_fog: AtomicBool,
    water_tint_packed: AtomicU32,
    ballista_sound_replace: AtomicBool,
    kuudra_build_active: AtomicBool,
    explosion_key: OnceLock<ParticleKey>,
    explosion_emitter_key: OnceLock<ParticleKey>,
    kuudra_qol_in_kuudra: AtomicBool,
    kuudra_qol_hide_boss_bar: AtomicBool,
    kuudra_qol_hide_title: AtomicBool,
    kuudra_supplies_hide_title: AtomicBool,
    kuudra_qol_hide_explosions: AtomicBool,
    kuudra_qol_hide_stands: AtomicBool,
    kuudra_hide_supply_stands: AtomicBool,
    kuudra_hidden_supply_stand_ids: Mutex<HashSet<u32>>,
    kuudra_useless_stand_ids: Mutex<HashSet<u32>>,
    title_packet_seq: AtomicU64,
    title_clear_seq: AtomicU64,
    pending_pearl_ready_sound: AtomicBool,
    kuudra_qol_block_jump: AtomicBool,
    protect_item_en: AtomicBool,
    slot_locking_en: AtomicBool,
    hide_inv_effects: AtomicBool,
    hide_hud_effects: AtomicBool,
    full_bright_no_flicker: AtomicBool,
    viewmodel_active: AtomicBool,
    viewmodel_cfg: Mutex<ViewmodelConfig>,
    camera_tweaks_active: AtomicBool,
    camera_tweaks_cfg: Mutex<CameraTweaksConfig>,
    time_dark_sky_active: AtomicBool,
    time_dark_day_time: AtomicI64,
    time_dark_clear_weather: AtomicBool,
    time_dark_world_argb: AtomicU32,
    time_dark_gui_active: AtomicBool,
    time_dark_gui_argb: AtomicU32,
    frame_counter: AtomicU64,
    block_overlay_active: AtomicBool,
    block_overlay_cfg: Mutex<BlockOverlayConfig>,
    block_overlay_target: Mutex<Option<BlockOverlayFrameTarget>>,
    dropped_items_active: AtomicBool,
    dropped_items_cfg: Mutex<DroppedItemsConfig>,
    dropped_item_draws: Mutex<DroppedItemFrameDraws>,
    player_visuals_active: AtomicBool,
    player_scale_active: AtomicBool,
    local_player_entity_id: AtomicU32,
    player_visuals_cfg: Mutex<PlayerVisualsConfig>,
    nametag_hider_active: AtomicBool,
    nametag_hider_cfg: Mutex<NametagHiderConfig>,
    render_hiders_particles: AtomicU32,
    render_hiders_overlays: AtomicU32,
    render_hiders_entities: AtomicU32,
    render_hider_keys: OnceLock<RenderHiderParticleKeys>,
    hud_hiders_status_active: AtomicBool,
    hud_hiders_offhand_active: AtomicBool,
    hud_hiders_cfg: Mutex<HudHidersConfig>,
    loading_screen_active: AtomicBool,
    loading_screen_cfg: Mutex<LoadingScreenConfig>,
    arrow_hitboxes_active: AtomicBool,
    arrow_hitboxes_cfg: Mutex<ArrowHitboxesConfig>,
    arrow_frame_positions: Mutex<ArrowFramePositions>,
    sound_manager_active: AtomicBool,
    sound_manager_live: Mutex<SoundManagerLive>,
    sound_log_queue: Mutex<Vec<String>>,
    section11_synced_once: AtomicBool,
    lava_refresh_pending: AtomicBool,
    water_refresh_pending: AtomicBool,
    etherwarp_active: AtomicBool,
    etherwarp_sound_active: AtomicBool,
    etherwarp_cfg: Mutex<EtherwarpConfig>,
    etherwarp_frame_hit: Mutex<Option<EtherwarpHit>>,
}

impl Feet {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, RuntimeState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn sync_section11_caches_from_state(
        &self,
        st: &mut RuntimeState,
        local_id: u32,
        advance_lava_pulse: bool,
    ) -> (bool, bool) {
        let lava_en = st.config.module_enabled("lava_replacement", false);
        let lava_cfg = LavaReplaceConfig {
            enabled: lava_en,
            everywhere: st.config.setting_bool("lava_replacement", "everywhere", true),
            in_kuudra: st.config.setting_bool("lava_replacement", "in_kuudra", false),
            in_dungeons: st.config.setting_bool("lava_replacement", "in_dungeons", false),
            in_crimson: st.config.setting_bool("lava_replacement", "in_crimson", false),
        };
        let want_lava = lava_replacement::should_replace(&lava_cfg, st.location.current_area);
        let lava_choice = st.config.setting_choice(
            "lava_replacement",
            "lava_color",
            lava_replacement::LAVA_COLOR_OPTIONS.len(),
            0,
        );
        let lava_opacity = st
            .config
            .setting_number("lava_replacement", "lava_opacity", 0.1, 1.0, 1.0);
        let lava_argb = lava_replacement::lava_color_argb(lava_choice, lava_opacity);
        let clear_lava_fog =
            lava_en && st.config.setting_bool("lava_replacement", "clear_lava_fog", true);
        let clear_water_fog =
            lava_en && st.config.setting_bool("lava_replacement", "clear_water_fog", false);
        let w_recolor =
            lava_en && st.config.setting_bool("lava_replacement", "water_recolor", false);
        let w_choice = st.config.setting_choice(
            "lava_replacement",
            "water_color",
            lava_replacement::WATER_COLOR_OPTIONS.len(),
            1,
        );
        let water_packed = if w_recolor {
            lava_replacement::water_color_rgb(w_choice).map_or(0, |rgb| 0xFF00_0000 | rgb)
        } else {
            0
        };
        let prev_tint = self.lava_tint_argb.swap(lava_argb, Ordering::AcqRel);
        let tint_changed = prev_tint != 0 && prev_tint != lava_argb;
        let prev_lava = self.lava_active.load(Ordering::Acquire);
        let pulse = if !want_lava || (advance_lava_pulse && st.lava_remesh_pulse) {
            st.lava_remesh_pulse = false;
            false
        } else if st.lava_remesh_pulse {
            true
        } else if tint_changed && prev_lava {
            st.lava_remesh_pulse = true;
            true
        } else {
            false
        };
        self.lava_clear_fog.store(clear_lava_fog, Ordering::Release);
        self.water_clear_fog
            .store(clear_water_fog, Ordering::Release);
        let water_changed = self.water_tint_packed.swap(water_packed, Ordering::AcqRel) != water_packed;
        let effective_lava = want_lava && !pulse;
        let lava_vis_changed =
            self.lava_active.swap(effective_lava, Ordering::AcqRel) != effective_lava;

        let vm_cfg = if st.config.module_enabled("viewmodel", false) {
            ViewmodelConfig {
                enabled: true,
                offset_x: st.config.setting_number("viewmodel", "offset_x", -1.5, 1.5, 0.0),
                offset_y: st.config.setting_number("viewmodel", "offset_y", -1.5, 1.5, 0.0),
                offset_z: st.config.setting_number("viewmodel", "offset_z", -1.5, 1.5, 0.0),
                rot_pitch: st
                    .config
                    .setting_number("viewmodel", "rot_pitch", -180.0, 180.0, 0.0),
                rot_yaw: st
                    .config
                    .setting_number("viewmodel", "rot_yaw", -180.0, 180.0, 0.0),
                rot_roll: st
                    .config
                    .setting_number("viewmodel", "rot_roll", -180.0, 180.0, 0.0),
                scale: st.config.setting_number("viewmodel", "scale", 0.2, 2.0, 1.0),
                mirror_offhand: st
                    .config
                    .setting_bool("viewmodel", "mirror_offhand", true),
                affect_empty_hand: st
                    .config
                    .setting_bool("viewmodel", "affect_empty_hand", true),
                anchor_pivot: st
                    .config
                    .setting_bool("viewmodel", "anchor_pivot", true),
                no_equip_bob: st
                    .config
                    .setting_bool("viewmodel", "no_equip_bob", false),
                swing_style: st.config.setting_choice(
                    "viewmodel",
                    "swing_style",
                    viewmodel::SWING_STYLES.len(),
                    0,
                ),
                swing_scale: st
                    .config
                    .setting_number("viewmodel", "swing_scale", 0.0, 2.0, 1.0),
                item_alpha: st
                    .config
                    .setting_number("viewmodel", "item_alpha", 0.1, 1.0, 1.0),
                hide_offhand: st
                    .config
                    .setting_bool("viewmodel", "hide_offhand", false),
                no_reequip_nbt: st
                    .config
                    .setting_bool("viewmodel", "no_reequip_nbt", true),
                no_reequip_all: st
                    .config
                    .setting_bool("viewmodel", "no_reequip_all", false),
                custom_hand_fov: st
                    .config
                    .setting_bool("viewmodel", "custom_hand_fov", false),
                hand_fov: st
                    .config
                    .setting_number("viewmodel", "hand_fov", 30.0, 120.0, 70.0),
            }
        } else {
            ViewmodelConfig::default()
        };
        self.viewmodel_active.store(vm_cfg.enabled, Ordering::Release);
        *self.viewmodel_cfg.lock().unwrap_or_else(|e| e.into_inner()) = vm_cfg;

        let cam_cfg = if st.config.module_enabled("camera_tweaks", false) {
            CameraTweaksConfig {
                enabled: true,
                no_selfie: st.config.setting_bool("camera_tweaks", "no_selfie", true),
                no_hurt_cam: st.config.setting_bool("camera_tweaks", "no_hurt_cam", true),
                hurt_cam_scale: st.config.setting_number(
                    "camera_tweaks",
                    "hurt_cam_scale",
                    0.0,
                    1.0,
                    0.0,
                ),
                old_straight_roll: st
                    .config
                    .setting_bool("camera_tweaks", "old_straight_roll", false),
                custom_distance: st
                    .config
                    .setting_bool("camera_tweaks", "custom_distance", false),
                third_person_distance: st.config.setting_number(
                    "camera_tweaks",
                    "third_person_distance",
                    1.5,
                    12.0,
                    4.0,
                ),
                riding_camera_fix: st
                    .config
                    .setting_bool("camera_tweaks", "riding_camera_fix", true),
            }
        } else {
            CameraTweaksConfig::default()
        };
        self.camera_tweaks_active
            .store(cam_cfg.enabled, Ordering::Release);
        *self
            .camera_tweaks_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = cam_cfg;

        let td_cfg = if st.config.module_enabled("time_dark_mode", false) {
            TimeDarkConfig {
                enabled: true,
                time_preset: st.config.setting_choice(
                    "time_dark_mode",
                    "time_preset",
                    time_dark_mode::TIME_PRESETS.len(),
                    0,
                ),
                custom_time: st.config.setting_number(
                    "time_dark_mode",
                    "custom_time",
                    0.0,
                    24_000.0,
                    6_000.0,
                ),
                clear_weather: st
                    .config
                    .setting_bool("time_dark_mode", "clear_weather", false),
                dark_world_tint: st
                    .config
                    .setting_bool("time_dark_mode", "dark_world_tint", false),
                dark_world_opacity: st.config.setting_number(
                    "time_dark_mode",
                    "dark_world_opacity",
                    0.0,
                    0.65,
                    0.25,
                ),
                custom_gui_backdrop: st
                    .config
                    .setting_bool("time_dark_mode", "custom_gui_backdrop", false),
                gui_backdrop_opacity: st.config.setting_number(
                    "time_dark_mode",
                    "gui_backdrop_opacity",
                    0.0,
                    0.95,
                    0.75,
                ),
            }
        } else {
            TimeDarkConfig::default()
        };
        let dt_opt = time_dark_mode::resolve_day_time(&td_cfg);
        let sky_active = dt_opt.is_some() || (td_cfg.enabled && td_cfg.clear_weather);
        self.time_dark_day_time
            .store(dt_opt.unwrap_or(-1), Ordering::Release);
        self.time_dark_clear_weather
            .store(td_cfg.enabled && td_cfg.clear_weather, Ordering::Release);
        self.time_dark_sky_active
            .store(sky_active, Ordering::Release);
        self.time_dark_world_argb.store(
            time_dark_mode::world_tint_argb(&td_cfg).unwrap_or(0),
            Ordering::Release,
        );
        let gui_argb_opt = time_dark_mode::gui_backdrop_argb(&td_cfg);
        self.time_dark_gui_argb
            .store(gui_argb_opt.unwrap_or(0), Ordering::Release);
        self.time_dark_gui_active
            .store(gui_argb_opt.is_some(), Ordering::Release);

        let bo_cfg = if st.config.module_enabled("block_overlay", false) {
            BlockOverlayConfig {
                enabled: true,
                style: st.config.setting_choice(
                    "block_overlay",
                    "style",
                    block_overlay::BLOCK_OVERLAY_STYLES.len(),
                    2,
                ),
                color: st.config.setting_choice(
                    "block_overlay",
                    "color",
                    block_overlay::BLOCK_OVERLAY_COLORS.len(),
                    1,
                ),
                line_width: st
                    .config
                    .setting_number("block_overlay", "line_width", 1.0, 6.0, 2.5),
                outline_opacity: st.config.setting_number(
                    "block_overlay",
                    "outline_opacity",
                    0.1,
                    1.0,
                    0.9,
                ),
                fill_opacity: st.config.setting_number(
                    "block_overlay",
                    "fill_opacity",
                    0.05,
                    0.6,
                    0.25,
                ),
            }
        } else {
            BlockOverlayConfig::default()
        };
        self.block_overlay_active
            .store(bo_cfg.enabled, Ordering::Release);
        *self
            .block_overlay_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = bo_cfg;

        let di_cfg = if st.config.module_enabled("dropped_items", false) {
            DroppedItemsConfig {
                enabled: true,
                scale: st
                    .config
                    .setting_number("dropped_items", "scale", 0.5, 2.5, 1.0),
                highlight: st.config.setting_bool("dropped_items", "highlight", true),
                rarity_color: st
                    .config
                    .setting_bool("dropped_items", "rarity_color", true),
                box_opacity: st.config.setting_number(
                    "dropped_items",
                    "box_opacity",
                    0.1,
                    1.0,
                    0.85,
                ),
                fill_box: st.config.setting_bool("dropped_items", "fill_box", false),
                max_distance: st.config.setting_number(
                    "dropped_items",
                    "max_distance",
                    4.0,
                    48.0,
                    24.0,
                ),
            }
        } else {
            DroppedItemsConfig::default()
        };
        self.dropped_items_active
            .store(di_cfg.enabled, Ordering::Release);
        *self
            .dropped_items_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = di_cfg;

        if local_id != 0 {
            self.local_player_entity_id
                .store(local_id, Ordering::Release);
        }
        let pv_cfg = if st.config.module_enabled("player_visuals", false) {
            PlayerVisualsConfig {
                enabled: true,
                hide_other_players: st
                    .config
                    .setting_bool("player_visuals", "hide_other_players", false),
                hide_near_only: st
                    .config
                    .setting_bool("player_visuals", "hide_near_only", false),
                hide_near_distance: st.config.setting_number(
                    "player_visuals",
                    "hide_near_distance",
                    1.0,
                    16.0,
                    4.0,
                ),
                keep_party_members: st
                    .config
                    .setting_bool("player_visuals", "keep_party_members", true),
                player_opacity: st.config.setting_number(
                    "player_visuals",
                    "player_opacity",
                    0.1,
                    1.0,
                    1.0,
                ),
                opacity_affects_self: st
                    .config
                    .setting_bool("player_visuals", "opacity_affects_self", false),
                player_scale: st.config.setting_number(
                    "player_visuals",
                    "player_scale",
                    0.3,
                    2.0,
                    1.0,
                ),
                scale_self: st
                    .config
                    .setting_bool("player_visuals", "scale_self", false),
                scale_others: st
                    .config
                    .setting_bool("player_visuals", "scale_others", true),
                hide_other_armor: st
                    .config
                    .setting_bool("player_visuals", "hide_other_armor", false),
            }
        } else {
            PlayerVisualsConfig::default()
        };
        let pv_scale_on = pv_cfg.enabled
            && (player_visuals::clamped_scale(&pv_cfg) - 1.0).abs() > 0.01
            && (pv_cfg.scale_self || pv_cfg.scale_others);
        self.player_visuals_active
            .store(pv_cfg.enabled, Ordering::Release);
        self.player_scale_active
            .store(pv_scale_on, Ordering::Release);
        *self
            .player_visuals_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = pv_cfg;

        let nh_cfg = if st.config.module_enabled("nametag_hider", false) {
            NametagHiderConfig {
                enabled: true,
                hide_damage_numbers: st
                    .config
                    .setting_bool("nametag_hider", "hide_damage_numbers", true),
                hide_mob_nametags: st
                    .config
                    .setting_bool("nametag_hider", "hide_mob_nametags", false),
                hide_all_armor_stands: st
                    .config
                    .setting_bool("nametag_hider", "hide_all_armor_stands", false),
                keep_starred_mobs: st
                    .config
                    .setting_bool("nametag_hider", "keep_starred_mobs", true),
                keep_npc_tags: st
                    .config
                    .setting_bool("nametag_hider", "keep_npc_tags", true),
                hide_player_nametags: st
                    .config
                    .setting_bool("nametag_hider", "hide_player_nametags", false),
            }
        } else {
            NametagHiderConfig::default()
        };
        self.nametag_hider_active
            .store(nh_cfg.enabled, Ordering::Release);
        *self
            .nametag_hider_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = nh_cfg;

        let (rh_p, rh_o, rh_e) = if st.config.module_enabled("render_hiders", false) {
            let p = render_hiders::particle_mask_from_flags(render_hiders::ParticleFlags {
                explosions: st
                    .config
                    .setting_bool("render_hiders", "hide_explosions", false),
                damage_hearts: st.config.setting_bool(
                    "render_hiders",
                    "hide_damage_particles",
                    false,
                ),
                potion_swirls: st.config.setting_bool(
                    "render_hiders",
                    "hide_potion_particles",
                    false,
                ),
                crits: st
                    .config
                    .setting_bool("render_hiders", "hide_crit_particles", false),
                fire_smoke: st
                    .config
                    .setting_bool("render_hiders", "hide_fire_smoke", false),
                fireworks: st.config.setting_bool(
                    "render_hiders",
                    "hide_firework_particles",
                    false,
                ),
            });
            let o = render_hiders::overlay_mask_from_flags(render_hiders::OverlayFlags {
                fire: st
                    .config
                    .setting_bool("render_hiders", "hide_fire_overlay", false),
                water: st
                    .config
                    .setting_bool("render_hiders", "hide_water_overlay", false),
                block: st
                    .config
                    .setting_bool("render_hiders", "hide_block_overlay", false),
                vignette: st
                    .config
                    .setting_bool("render_hiders", "hide_vignette", false),
                pumpkin: st
                    .config
                    .setting_bool("render_hiders", "hide_pumpkin_blur", false),
                portal: st
                    .config
                    .setting_bool("render_hiders", "hide_portal_overlay", false),
                boss_bar: st
                    .config
                    .setting_bool("render_hiders", "hide_boss_bars", false),
                weather: st
                    .config
                    .setting_bool("render_hiders", "hide_weather", false),
                entity_fire: st
                    .config
                    .setting_bool("render_hiders", "hide_entity_fire", false),
                nausea: st
                    .config
                    .setting_bool("render_hiders", "hide_nausea", false),
                darkness: st
                    .config
                    .setting_bool("render_hiders", "hide_darkness", false),
            });
            let e = render_hiders::entity_mask_from_flags(render_hiders::EntityFlags {
                falling_blocks: st.config.setting_bool(
                    "render_hiders",
                    "hide_falling_blocks",
                    false,
                ),
                lightning: st
                    .config
                    .setting_bool("render_hiders", "hide_lightning", false),
                arrows: st
                    .config
                    .setting_bool("render_hiders", "hide_arrows", false),
                fireworks: st.config.setting_bool(
                    "render_hiders",
                    "hide_firework_rockets",
                    false,
                ),
                xp_orbs: st
                    .config
                    .setting_bool("render_hiders", "hide_xp_orbs", false),
            });
            (p, o, e)
        } else {
            (0, 0, 0)
        };
        self.render_hiders_particles.store(rh_p, Ordering::Release);
        self.render_hiders_overlays.store(rh_o, Ordering::Release);
        self.render_hiders_entities.store(rh_e, Ordering::Release);

        let hh_cfg = if st.config.module_enabled("hud_hiders", false) {
            HudHidersConfig {
                enabled: true,
                hide_armor_bar: st
                    .config
                    .setting_bool("hud_hiders", "hide_armor_bar", true),
                hide_offhand_slot: st
                    .config
                    .setting_bool("hud_hiders", "hide_offhand_slot", false),
                hide_food_bar: st
                    .config
                    .setting_bool("hud_hiders", "hide_food_bar", false),
                hide_health_bar: st
                    .config
                    .setting_bool("hud_hiders", "hide_health_bar", false),
                hide_air_bar: st
                    .config
                    .setting_bool("hud_hiders", "hide_air_bar", false),
            }
        } else {
            HudHidersConfig::default()
        };
        let hh_status = hh_cfg.enabled
            && (hh_cfg.hide_armor_bar
                || hh_cfg.hide_food_bar
                || hh_cfg.hide_health_bar
                || hh_cfg.hide_air_bar);
        let hh_offhand = hh_cfg.enabled && hh_cfg.hide_offhand_slot;
        self.hud_hiders_status_active
            .store(hh_status, Ordering::Release);
        self.hud_hiders_offhand_active
            .store(hh_offhand, Ordering::Release);
        *self
            .hud_hiders_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = hh_cfg;

        let ls_cfg = if st.config.module_enabled("loading_screen", false) {
            LoadingScreenConfig {
                enabled: true,
                style: st.config.setting_choice(
                    "loading_screen",
                    "style",
                    loading_screen::LOADING_STYLE_OPTIONS.len(),
                    0,
                ),
                hide_progress_bar: st
                    .config
                    .setting_bool("loading_screen", "hide_progress_bar", true),
            }
        } else {
            LoadingScreenConfig::default()
        };
        self.loading_screen_active
            .store(ls_cfg.enabled, Ordering::Release);
        *self
            .loading_screen_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = ls_cfg;

        let ah_cfg = if st.config.module_enabled("arrow_hitboxes", false) {
            ArrowHitboxesConfig {
                enabled: true,
                color: st.config.setting_choice(
                    "arrow_hitboxes",
                    "color",
                    arrow_hitboxes::ARROW_COLOR_OPTIONS.len(),
                    2,
                ),
                opacity: st.config.setting_number(
                    "arrow_hitboxes",
                    "opacity",
                    0.1,
                    1.0,
                    0.9,
                ),
                line_width: st.config.setting_number(
                    "arrow_hitboxes",
                    "line_width",
                    1.0,
                    5.0,
                    2.0,
                ),
                filled: st.config.setting_bool("arrow_hitboxes", "filled", false),
                max_distance: st.config.setting_number(
                    "arrow_hitboxes",
                    "max_distance",
                    8.0,
                    96.0,
                    48.0,
                ),
            }
        } else {
            ArrowHitboxesConfig::default()
        };
        self.arrow_hitboxes_active
            .store(ah_cfg.enabled, Ordering::Release);
        *self
            .arrow_hitboxes_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = ah_cfg;

        let (sm_on, sm_live) = if st.config.module_enabled("sound_manager", false) {
            let presets = SoundManagerPresetFlags {
                mute_explosions: st.config.setting_bool(
                    "sound_manager",
                    "mute_explosions",
                    false,
                ),
                mute_enderman: st
                    .config
                    .setting_bool("sound_manager", "mute_enderman", false),
                mute_wither: st
                    .config
                    .setting_bool("sound_manager", "mute_wither", false),
                mute_ghast_blaze: st.config.setting_bool(
                    "sound_manager",
                    "mute_ghast_blaze",
                    false,
                ),
                mute_thunder: st
                    .config
                    .setting_bool("sound_manager", "mute_thunder", false),
                mute_hurt: st
                    .config
                    .setting_bool("sound_manager", "mute_hurt", false),
                arrow_replace: st.config.setting_choice(
                    "sound_manager",
                    "arrow_replace",
                    sound_manager::ARROW_REPLACE_OPTIONS.len(),
                    0,
                ),
                hype_replace: st.config.setting_choice(
                    "sound_manager",
                    "hype_replace",
                    sound_manager::HYPE_REPLACE_OPTIONS.len(),
                    0,
                ),
                log_sounds: st.sound_manager.log_sounds
                    || st
                        .config
                        .setting_bool("sound_manager", "log_sounds", false),
            };
            (
                true,
                SoundManagerLive {
                    presets,
                    rules: st.sound_manager.rules.clone(),
                },
            )
        } else {
            (false, SoundManagerLive::default())
        };
        self.sound_manager_active.store(sm_on, Ordering::Release);
        *self
            .sound_manager_live
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = sm_live;

        let ew_cfg = if st.config.module_enabled("etherwarp_aim", false) {
            EtherwarpConfig {
                enabled: true,
                only_sneaking: st
                    .config
                    .setting_bool("etherwarp_aim", "only_sneaking", true),
                show_fail: st.config.setting_bool("etherwarp_aim", "show_fail", true),
                render_style: st.config.setting_choice(
                    "etherwarp_aim",
                    "render_style",
                    etherwarp_aim::ETHERWARP_STYLES.len(),
                    0,
                ),
                valid_color: st.config.setting_choice(
                    "etherwarp_aim",
                    "valid_color",
                    etherwarp_aim::ETHERWARP_VALID_COLORS.len(),
                    0,
                ),
                invalid_color: st.config.setting_choice(
                    "etherwarp_aim",
                    "invalid_color",
                    etherwarp_aim::ETHERWARP_INVALID_COLORS.len(),
                    0,
                ),
                fill_opacity: st.config.setting_number(
                    "etherwarp_aim",
                    "fill_opacity",
                    0.05,
                    0.8,
                    0.25,
                ),
                outline_opacity: st.config.setting_number(
                    "etherwarp_aim",
                    "outline_opacity",
                    0.1,
                    1.0,
                    0.9,
                ),
                line_width: st.config.setting_number(
                    "etherwarp_aim",
                    "line_width",
                    1.0,
                    6.0,
                    2.5,
                ),
                hud_dot: st.config.setting_bool("etherwarp_aim", "hud_dot", false),
                dot_size: st
                    .config
                    .setting_number("etherwarp_aim", "dot_size", 2.0, 12.0, 4.0),
                sound_mode: st.config.setting_choice(
                    "etherwarp_aim",
                    "sound_mode",
                    etherwarp_aim::ETHERWARP_SOUND_OPTIONS.len(),
                    0,
                ),
                sound_volume: st.config.setting_number(
                    "etherwarp_aim",
                    "sound_volume",
                    0.0,
                    2.0,
                    1.0,
                ),
                sound_pitch: st.config.setting_number(
                    "etherwarp_aim",
                    "sound_pitch",
                    0.5,
                    2.0,
                    1.0,
                ),
            }
        } else {
            EtherwarpConfig::default()
        };
        let ew_sound_on = ew_cfg.enabled && ew_cfg.sound_mode != 0;
        self.etherwarp_active
            .store(ew_cfg.enabled, Ordering::Release);
        self.etherwarp_sound_active
            .store(ew_sound_on, Ordering::Release);
        *self
            .etherwarp_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = ew_cfg;
        if !ew_cfg.enabled {
            *self
                .etherwarp_frame_hit
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
        }

        self.section11_synced_once.store(true, Ordering::Release);
        (water_changed, lava_vis_changed)
    }

    fn draw_etherwarp_hit(
        draw: &mut dyn WorldDrawContext,
        cfg: &EtherwarpConfig,
        hit: EtherwarpHit,
        now_ms: u64,
    ) {
        if !hit.valid && !cfg.show_fail {
            return;
        }
        let rgb = if hit.valid {
            etherwarp_aim::resolve_valid_rgb(cfg.valid_color, now_ms as i64)
        } else {
            etherwarp_aim::resolve_invalid_rgb(cfg.invalid_color)
        };
        let aabb = Aabb::from_block(hit.pos).inflate(0.002);
        if cfg.render_style == 0 || cfg.render_style == 2 {
            let fill_argb = etherwarp_aim::pack_argb(rgb, cfg.fill_opacity);
            let _ = render3d::draw_filled_box(draw, aabb, fill_argb, WorldDepth::Tested);
        }
        if cfg.render_style == 0 || cfg.render_style == 1 {
            let line_argb = etherwarp_aim::pack_argb(rgb, cfg.outline_opacity);
            let width = cfg.line_width.clamp(1.0, 6.0) as f32;
            let _ = render3d::draw_wireframe_box(draw, aabb, line_argb, width, WorldDepth::Tested);
        }
    }

    fn update_and_draw_etherwarp_overlay(
        &self,
        host: &dyn ClientHost,
        draw: &mut dyn WorldDrawContext,
        cam: Option<&mod_api::Camera>,
        now_ms: u64,
    ) {
        if !self.etherwarp_active.load(Ordering::Acquire) {
            return;
        }
        let cfg = *self
            .etherwarp_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let Some((range, is_conduit)) = host
            .local_held_stack(Hand::Main)
            .and_then(|s| etherwarp_item_info(&s))
        else {
            *self
                .etherwarp_frame_hit
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            return;
        };
        let Some(player) = host.local_player() else {
            *self
                .etherwarp_frame_hit
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            return;
        };
        let ent = player.entity();
        let sneaking = ent.is_shift_key_down(host).unwrap_or(false);
        if !etherwarp_aim::should_show_overlay(&cfg, is_conduit, sneaking) {
            *self
                .etherwarp_frame_hit
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            return;
        }
        let (Some(pos), Some(rot), Some(level)) = (
            ent.position(host),
            ent.rotation(host),
            host.client_session().client_level(),
        ) else {
            *self
                .etherwarp_frame_hit
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            return;
        };
        let prev_pos = ent.previous_position(host).unwrap_or(pos);
        let prev_rot = ent.previous_rotation(host).unwrap_or(rot);
        let partial = cam.map_or(1.0, |c| c.partial_tick);
        let (ipos, iyaw, ipitch) =
            etherwarp_aim::interpolate_pose(prev_pos, pos, prev_rot, rot, partial);
        let eye = [
            ipos[0],
            ipos[1] + etherwarp_aim::resolve_eye_height(is_conduit, sneaking),
            ipos[2],
        ];
        let hit = etherwarp_aim::raycast_etherwarp(eye, iyaw, ipitch, range, |p| {
            let Some(bk) = level.block(host, p) else {
                return BlockFlags {
                    passable: true,
                    obstructs: false,
                    stand_offset: 1,
                };
            };
            let id = bk.id(host);
            let cols = host.block_collision(p);
            etherwarp_aim::classify_block(&id, &cols)
        });
        *self
            .etherwarp_frame_hit
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = hit;
        if let Some(h) = hit {
            Self::draw_etherwarp_hit(draw, &cfg, h, now_ms);
        }
    }

    fn sync_section11_and_queue_refresh(&self, st: &mut RuntimeState, local_id: u32) {
        let (water_changed, lava_vis_changed) =
            self.sync_section11_caches_from_state(st, local_id, false);
        if water_changed {
            self.water_refresh_pending.store(true, Ordering::Release);
        }
        if lava_vis_changed {
            self.lava_refresh_pending.store(true, Ordering::Release);
        }
    }

    fn draw_section11_world_overlays(
        &self,
        draw: &mut dyn WorldDrawContext,
        cam_pos: Option<[f64; 3]>,
        now_ms: u64,
    ) {
        if self.block_overlay_active.load(Ordering::Acquire) {
            let cur_frame = self.frame_counter.load(Ordering::Acquire);
            let boxes_opt = {
                let target = self
                    .block_overlay_target
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                target
                    .as_ref()
                    .filter(|t| cur_frame.saturating_sub(t.seen_frame) <= 1)
                    .map(|t| t.boxes.clone())
            };
            if let Some(boxes) = boxes_opt {
                let cfg = *self
                    .block_overlay_cfg
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let rgb = block_overlay::resolve_color_rgb(cfg.color, now_ms as i64);
                let fill_argb = block_overlay::pack_argb(rgb, cfg.fill_opacity);
                let line_argb = block_overlay::pack_argb(rgb, cfg.outline_opacity);
                let width = cfg.line_width.clamp(1.0, 6.0) as f32;
                let draw_fill = cfg.style == 1 || cfg.style == 2;
                let draw_line = cfg.style == 0 || cfg.style == 2;
                for (min, max) in boxes {
                    let aabb = Aabb::new(min, max);
                    if draw_fill {
                        let _ = render3d::draw_filled_box(
                            draw,
                            aabb,
                            fill_argb,
                            WorldDepth::Tested,
                        );
                    }
                    if draw_line {
                        let _ = render3d::draw_wireframe_box(
                            draw,
                            aabb,
                            line_argb,
                            width,
                            WorldDepth::Tested,
                        );
                    }
                }
            }
        }
        if self.dropped_items_active.load(Ordering::Acquire) {
            let cfg = *self
                .dropped_items_cfg
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if cfg.highlight {
                let cur_frame = self.frame_counter.load(Ordering::Acquire);
                let entries = {
                    let draws = self
                        .dropped_item_draws
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    if cur_frame.saturating_sub(draws.seen_frame) <= 1 {
                        draws.entries.clone()
                    } else {
                        Vec::new()
                    }
                };
                if !entries.is_empty() {
                    let max_d2 = cfg.max_distance * cfg.max_distance;
                    for (pos, rgb, scale) in entries {
                        if let Some(cp) = cam_pos {
                            let dx = pos[0] - cp[0];
                            let dy = pos[1] - cp[1];
                            let dz = pos[2] - cp[2];
                            if dx * dx + dy * dy + dz * dz > max_d2 {
                                continue;
                            }
                        }
                        let (min, max) = dropped_items::dropped_item_aabb(pos, scale);
                        let aabb = Aabb::new(min, max);
                        if cfg.fill_box {
                            let fill_argb =
                                dropped_items::pack_argb(rgb, cfg.box_opacity * 0.35);
                            let _ = render3d::draw_filled_box(
                                draw,
                                aabb,
                                fill_argb,
                                WorldDepth::Tested,
                            );
                        }
                        let line_argb = dropped_items::pack_argb(rgb, cfg.box_opacity);
                        let _ = render3d::draw_wireframe_box(
                            draw,
                            aabb,
                            line_argb,
                            2.0,
                            WorldDepth::Tested,
                        );
                    }
                }
            }
        }
        if self.arrow_hitboxes_active.load(Ordering::Acquire) {
            let cur_frame = self.frame_counter.load(Ordering::Acquire);
            let positions = {
                let arrows = self
                    .arrow_frame_positions
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if cur_frame.saturating_sub(arrows.seen_frame) <= 1 {
                    arrows.positions.clone()
                } else {
                    Vec::new()
                }
            };
            if !positions.is_empty() {
                let cfg = *self
                    .arrow_hitboxes_cfg
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let max_d2 = cfg.max_distance * cfg.max_distance;
                let line_argb = arrow_hitboxes::arrow_color_argb(cfg.color, cfg.opacity);
                let fill_argb = arrow_hitboxes::arrow_color_argb(cfg.color, cfg.opacity * 0.3);
                let width = cfg.line_width.clamp(1.0, 5.0) as f32;
                for pos in positions {
                    if let Some(cp) = cam_pos {
                        let dx = pos[0] - cp[0];
                        let dy = pos[1] - cp[1];
                        let dz = pos[2] - cp[2];
                        if dx * dx + dy * dy + dz * dz > max_d2 {
                            continue;
                        }
                    }
                    let (min, max) = arrow_hitboxes::arrow_aabb(pos);
                    let aabb = Aabb::new(min, max);
                    if cfg.filled {
                        let _ = render3d::draw_filled_box(
                            draw,
                            aabb,
                            fill_argb,
                            WorldDepth::Tested,
                        );
                    }
                    let _ = render3d::draw_wireframe_box(
                        draw,
                        aabb,
                        line_argb,
                        width,
                        WorldDepth::Tested,
                    );
                }
            }
        }
    }

    fn draw_custom_hand(
        draw: &mut dyn BlockEntityDrawContext,
        pose: &viewmodel::CustomHandPose,
        stack: &ItemStack,
        is_offhand: bool,
        seed: i32,
    ) -> bool {
        draw.push();
        draw.translate(pose.outer_translation);
        if pose.outer_rotation[0] != 0.0 {
            draw.rotate_about([1.0, 0.0, 0.0], pose.outer_rotation[0], [0.0; 3]);
        }
        if pose.outer_rotation[1] != 0.0 {
            draw.rotate_about([0.0, 1.0, 0.0], pose.outer_rotation[1], [0.0; 3]);
        }
        if pose.outer_rotation[2] != 0.0 {
            draw.rotate_about([0.0, 0.0, 1.0], pose.outer_rotation[2], [0.0; 3]);
        }
        if (pose.outer_scale - 1.0).abs() > 1e-5 {
            draw.scale([pose.outer_scale, pose.outer_scale, pose.outer_scale]);
        }
        draw.translate(pose.anchor);
        draw.translate(pose.swing_translation);
        if pose.swing_rot_y_first != 0.0 {
            draw.rotate_about([0.0, 1.0, 0.0], pose.swing_rot_y_first, [0.0; 3]);
        }
        if pose.swing_rot_z != 0.0 {
            draw.rotate_about([0.0, 0.0, 1.0], pose.swing_rot_z, [0.0; 3]);
        }
        if pose.swing_rot_x != 0.0 {
            draw.rotate_about([1.0, 0.0, 0.0], pose.swing_rot_x, [0.0; 3]);
        }
        if pose.swing_rot_y_last != 0.0 {
            draw.rotate_about([0.0, 1.0, 0.0], pose.swing_rot_y_last, [0.0; 3]);
        }
        let display = if is_offhand {
            ItemDisplayContext::FirstPersonLeftHand
        } else {
            ItemDisplayContext::FirstPersonRightHand
        };
        let ok = draw.item_tinted(stack, display, None, seed, pose.argb);
        draw.pop();
        ok
    }

    fn draw_hotbar_without_offhand(
        draw: &mut dyn DrawContext,
        inv: &[Option<ItemStack>],
        selected: usize,
    ) {
        let [wf, hf] = draw.size();
        let layout = hud_hiders::build_hotbar_without_offhand(
            wf.round() as i32,
            hf.round() as i32,
            selected,
        );
        let draws = [
            GuiDraw::Sprite {
                sprite: Cow::Borrowed(layout.bar.sprite),
                x: layout.bar.x,
                y: layout.bar.y,
                w: layout.bar.w,
                h: layout.bar.h,
                region: None,
                color: 0xFFFF_FFFF,
                blend: Blend::Textured,
            },
            GuiDraw::Sprite {
                sprite: Cow::Borrowed(layout.selection.sprite),
                x: layout.selection.x,
                y: layout.selection.y,
                w: layout.selection.w,
                h: layout.selection.h,
                region: None,
                color: 0xFFFF_FFFF,
                blend: Blend::Textured,
            },
        ];
        let _ = draw.gui_paint(&draws);
        for (i, &(ix, iy)) in layout.item_slots.iter().enumerate() {
            if let Some(Some(stack)) = inv.get(i) {
                let _ = draw.item_stack(stack, [ix as f32, iy as f32], 16.0);
                let count = stack.count();
                if count > 1 {
                    let label = count.to_string();
                    let w = draw.text_width(&label);
                    draw.text(
                        &label,
                        [ix as f32 + 17.0 - w, iy as f32 + 9.0],
                        0xFFFF_FFFF,
                        true,
                    );
                }
            }
        }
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
        self.kuudra_supplies_hide_title.store(false, Ordering::Release);
        self.kuudra_qol_hide_explosions.store(false, Ordering::Release);
        self.kuudra_qol_hide_stands.store(false, Ordering::Release);
        self.kuudra_hide_supply_stands.store(false, Ordering::Release);
        self.kuudra_hidden_supply_stand_ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        self.kuudra_useless_stand_ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        self.pending_pearl_ready_sound.store(false, Ordering::Release);
        self.kuudra_qol_block_jump.store(false, Ordering::Release);
        self.protect_item_en.store(false, Ordering::Release);
        self.slot_locking_en.store(false, Ordering::Release);
    }

    fn apply_render_name_tag(&self, now_ms: u64, event: &mut RenderNameTagEvent<'_>) {
        if self.kuudra_hide_supply_stands.load(Ordering::Acquire)
            && event.kind == "minecraft:armor_stand"
            && self
                .kuudra_hidden_supply_stand_ids
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&event.entity_id)
        {
            event.visible = false;
            return;
        }
        if self.kuudra_qol_hide_stands.load(Ordering::Acquire)
            && event.kind == "minecraft:armor_stand"
            && (self
                .kuudra_useless_stand_ids
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .contains(&event.entity_id)
                || qol::should_hide_armor_stand(true, event.text.as_deref()))
        {
            event.visible = false;
            return;
        }
        if self.nametag_hider_active.load(Ordering::Acquire) {
            let cfg = *self
                .nametag_hider_cfg
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if nametag_hider::should_hide_nametag(&cfg, event.kind, event.text.as_deref()) {
                event.visible = false;
                return;
            }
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

    fn trigger_open_gui(&self, host: &mut dyn ClientHost) {
        let files = host.config_files();
        {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            st.sync_registered_keybinds_from_host(host);
            st.active_screen = ActiveScreen::ClickGui;
            st.pending_close = false;
        }
        if !host.mod_screen_open(MOD_ID) {
            self.lock_state().active_screen = ActiveScreen::None;
        }
    }

    fn trigger_send_coords(&self, host: &mut dyn ClientHost) {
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
    }

    fn trigger_pcmd_run(&self, host: &mut dyn ClientHost) {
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

    fn resolve_kuudra_shop_slot(&self, host: &dyn ClientHost, key_name: &str) -> Option<usize> {
        if !self.kuudra_qol_in_kuudra.load(Ordering::Acquire) {
            return None;
        }
        let target_idx = {
            let st = self.lock_state();
            if st.item_list.search_focused
                || !st.config.setting_bool("kuudra_qol", "shop_keybinds", false)
            {
                return None;
            }
            ui::kuudra_shop_slot_for_key(&st.config, key_name)?
        };
        if !host
            .screen_title()
            .is_some_and(|t| t.contains("Perk") || t.contains("Shop"))
        {
            return None;
        }
        let menu = host.screen_menu()?;
        let count = menu.slot_count(host).unwrap_or(0);
        let kinds = menu.slot_kinds(host).unwrap_or_default();
        let mut visible_idx = 0usize;
        for idx in 0..count {
            if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
                continue;
            }
            if let Some(Some(stack)) = menu.slot(host, idx) {
                let name = item_hover_name_plain(&stack, host);
                if !qol::is_useless_perk_slot(&name) {
                    if visible_idx == target_idx {
                        return Some(idx);
                    }
                    visible_idx += 1;
                }
            }
        }
        None
    }

    fn handle_slot_lock_release(&self, host: &dyn ClientHost, key_name: &str) -> Flow {
        {
            let st = self.lock_state();
            if !st.slot_locking.bind_key_held {
                return Flow::Continue;
            }
            let lock_key = ui::slot_locking_key(&st.config);
            if is_unbound_key(&lock_key) || !key_name.eq_ignore_ascii_case(&lock_key) {
                return Flow::Continue;
            }
        }
        let hovered_pslot = host.screen_menu().and_then(|menu| {
            let idx = menu.hovered_slot(host)?;
            let kinds = menu.slot_kinds(host)?;
            match kinds.get(idx) {
                Some(MenuSlotKind::Player(pslot)) if *pslot <= 35 => Some(*pslot),
                _ => None,
            }
        });
        let now_ms = host.millis();
        let (outcome, play_pling, play_bass) = {
            let mut st = self.lock_state();
            if !st.slot_locking.bind_key_held {
                return Flow::Continue;
            }
            let outcome = st.slot_locking.on_lock_key_released(hovered_pslot);
            if let Some(msg) = slot_locking::format_outcome_message(outcome) {
                st.pending_slot_lock_msg = Some(msg);
            }
            st.flush_if_dirty(host.config_files());
            let l_sound = st.config.setting_bool("slot_locking", "alert_sound", true);
            match outcome {
                LockKeyOutcome::ToggledLock { .. }
                | LockKeyOutcome::Bound { .. }
                | LockKeyOutcome::Unbound { .. } => (
                    outcome,
                    l_sound && st.slot_locking.should_play_feedback(now_ms),
                    false,
                ),
                LockKeyOutcome::InvalidBindPair => (
                    outcome,
                    false,
                    l_sound && st.slot_locking.should_play_feedback(now_ms),
                ),
                LockKeyOutcome::None => (outcome, false, false),
            }
        };
        if play_pling {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
        } else if play_bass {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.bass"), 0);
        }
        if outcome != LockKeyOutcome::None {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn handle_protect_hovered_slot(
        &self,
        host: &dyn ClientHost,
        key_name: &str,
        repeat: bool,
    ) -> Flow {
        let matches_key = {
            let st = self.lock_state();
            if st.config.module_enabled("protect_item", false) && !st.item_list.search_focused {
                let protect_key = ui::protect_item_key(&st.config);
                !is_unbound_key(&protect_key) && key_name.eq_ignore_ascii_case(&protect_key)
            } else {
                false
            }
        };
        if !matches_key {
            return Flow::Continue;
        }
        let Some(menu) = host.screen_menu() else {
            return Flow::Continue;
        };
        let Some(hovered_idx) = menu.hovered_slot(host) else {
            return Flow::Continue;
        };
        let Some(stack) = menu.slot(host, hovered_idx).flatten() else {
            return Flow::Continue;
        };
        if repeat {
            return Flow::Cancel;
        }
        let uuid = skyblock_custom_data_string(&stack, "uuid").filter(|s| !s.trim().is_empty());
        let sb_id = skyblock_item_id(&stack).filter(|s| !s.trim().is_empty());
        let name = item_hover_name_plain(&stack, host);
        let now_ms = host.millis();
        let (play_pling, play_bass) = {
            let mut st = self.lock_state();
            let p_sound = st.config.setting_bool("protect_item", "alert_sound", true);
            if let Some(u) = uuid {
                let added = st.protect_item.toggle_uuid(&u);
                st.pending_slot_lock_msg = Some(if added {
                    format!("Feet: Protected {name}.")
                } else {
                    format!("Feet: Unprotected {name}.")
                });
                st.flush_if_dirty(host.config_files());
                (p_sound && st.protect_item.should_play_feedback(now_ms), false)
            } else if let Some(id) = sb_id {
                let upper = id.to_ascii_uppercase();
                let added = st.protect_item.toggle_id(&upper);
                st.pending_slot_lock_msg = Some(if added {
                    format!("Feet: Protected {name} ({upper}).")
                } else {
                    format!("Feet: Unprotected {name} ({upper}).")
                });
                st.flush_if_dirty(host.config_files());
                (p_sound && st.protect_item.should_play_feedback(now_ms), false)
            } else {
                st.pending_slot_lock_msg =
                    Some("Feet: Item has no SkyBlock UUID or ID.".to_owned());
                (false, p_sound && st.protect_item.should_play_feedback(now_ms))
            }
        };
        if play_pling {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
        } else if play_bass {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.bass"), 0);
        }
        Flow::Cancel
    }

    fn handle_pack_disabler_whitelist_hovered(
        &self,
        host: &dyn ClientHost,
        key_name: &str,
        repeat: bool,
    ) -> Flow {
        let matches_key = {
            let st = self.lock_state();
            if st.config.module_enabled("pack_disabler", false) && !st.item_list.search_focused {
                let wl_key = ui::pack_disabler_whitelist_key(&st.config);
                !is_unbound_key(&wl_key) && key_name.eq_ignore_ascii_case(&wl_key)
            } else {
                false
            }
        };
        if !matches_key {
            return Flow::Continue;
        }
        let Some(menu) = host.screen_menu() else {
            return Flow::Continue;
        };
        let Some(hovered_idx) = menu.hovered_slot(host) else {
            return Flow::Continue;
        };
        let Some(stack) = menu.slot(host, hovered_idx).flatten() else {
            return Flow::Continue;
        };
        if repeat {
            return Flow::Cancel;
        }
        let sb_id = skyblock_item_id(&stack).filter(|s| !s.trim().is_empty());
        let wl_id = match sb_id.as_deref() {
            Some("RUNE") | Some("UNIQUE_RUNE") => skyblock_rune_whitelist_key(&stack).or(sb_id),
            _ => sb_id,
        };
        let (play_pling, play_bass) = {
            let mut st = self.lock_state();
            if let Some(id) = wl_id {
                if let Some((norm, added)) = st.pack_disabler.toggle_whitelist(&id) {
                    st.pending_slot_lock_msg = Some(if added {
                        format!("Feet: PackDisabler whitelisted {norm}.")
                    } else {
                        format!("Feet: PackDisabler removed {norm} from whitelist.")
                    });
                    st.flush_if_dirty(host.config_files());
                    (true, false)
                } else {
                    (false, true)
                }
            } else {
                st.pending_slot_lock_msg =
                    Some("Feet: Item has no SkyBlock ID to whitelist.".to_owned());
                (false, true)
            }
        };
        if play_pling {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
        } else if play_bass {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.bass"), 0);
        }
        Flow::Cancel
    }
}

fn is_stack_protected(st: &RuntimeState, stack: &mod_api::ItemStack) -> bool {
    let uuid = skyblock_custom_data_string(stack, "uuid");
    let sb_id = skyblock_item_id(stack);
    st.protect_item.is_protected(uuid.as_deref(), sb_id.as_deref())
}

fn resolve_vanilla_drop_and_hotbar(host: &dyn ClientHost) -> (String, [String; 9]) {
    let mut drop_key = "key.keyboard.q".to_owned();
    let mut hotbar_keys: [String; 9] = [
        "key.keyboard.1".to_owned(),
        "key.keyboard.2".to_owned(),
        "key.keyboard.3".to_owned(),
        "key.keyboard.4".to_owned(),
        "key.keyboard.5".to_owned(),
        "key.keyboard.6".to_owned(),
        "key.keyboard.7".to_owned(),
        "key.keyboard.8".to_owned(),
        "key.keyboard.9".to_owned(),
    ];
    for kb in host.all_keybinds() {
        if !kb.owner.is_empty() {
            continue;
        }
        if kb.id == "key.drop" {
            drop_key = kb.key;
        } else if let Some(rest) = kb.id.strip_prefix("key.hotbar.")
            && let Ok(num) = rest.parse::<usize>()
            && (1..=9).contains(&num)
        {
            hotbar_keys[num - 1] = kb.key;
        }
    }
    (drop_key, hotbar_keys)
}

fn draw_rarity_slot(
    draw: &mut dyn DrawContext,
    rect: [f32; 4],
    rarity: SkyBlockRarity,
    outline_alpha: f32,
    fill_alpha: f32,
    thickness: f32,
) {
    let [x, y, w, h] = rect;
    if fill_alpha > 0.001 {
        draw.fill(rect, rarity.argb(fill_alpha));
    }
    if outline_alpha > 0.001 {
        let color = rarity.argb(outline_alpha);
        let t = thickness.max(0.5);
        draw.fill([x, y, w, t], color);
        draw.fill([x, y + h - t, w, t], color);
        draw.fill([x, y + t, t, (h - t * 2.0).max(0.0)], color);
        draw.fill([x + w - t, y + t, t, (h - t * 2.0).max(0.0)], color);
    }
}

fn collect_container_slots(
    host: &dyn ClientHost,
    menu: &mod_api::MenuRef,
) -> Vec<ContainerSlotInfo> {
    let count = menu.slot_count(host).unwrap_or(0);
    let kinds = menu.slot_kinds(host).unwrap_or_default();
    let mut out = Vec::new();
    for idx in 0..count {
        if matches!(kinds.get(idx), Some(MenuSlotKind::Player(_))) {
            continue;
        }
        if let Some(Some(stack)) = menu.slot(host, idx) {
            out.push(ContainerSlotInfo {
                slot: idx,
                name: item_hover_name_plain(&stack, host),
            });
        }
    }
    out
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
        let _ = self.render_hider_keys.set(RenderHiderParticleKeys {
            damage_indicator: r.particle_key("minecraft:damage_indicator"),
            heart: r.particle_key("minecraft:heart"),
            entity_effect: r.particle_key("minecraft:entity_effect"),
            instant_effect: r.particle_key("minecraft:instant_effect"),
            crit: r.particle_key("minecraft:crit"),
            enchanted_hit: r.particle_key("minecraft:enchanted_hit"),
            sweep_attack: r.particle_key("minecraft:sweep_attack"),
            flame: r.particle_key("minecraft:flame"),
            soul_fire_flame: r.particle_key("minecraft:soul_fire_flame"),
            small_flame: r.particle_key("minecraft:small_flame"),
            lava: r.particle_key("minecraft:lava"),
            smoke: r.particle_key("minecraft:smoke"),
            large_smoke: r.particle_key("minecraft:large_smoke"),
            firework: r.particle_key("minecraft:firework"),
            flash: r.particle_key("minecraft:flash"),
        });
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
            tint_argb: Arc::clone(&self.lava_tint_argb),
        }));
    }

    fn biome_colors(&self, _host: &dyn ClientHost, event: &mut BiomeColorsEvent<'_>) {
        let packed = self.water_tint_packed.load(Ordering::Acquire);
        if packed != 0 {
            event.colors.water = packed & 0x00FF_FFFF;
        }
    }

    fn camera_submersion(&self, _host: &dyn ClientHost, event: &mut CameraSubmersionEvent<'_>) {
        match *event.fog_type {
            FogType::Lava if self.lava_clear_fog.load(Ordering::Acquire) => {
                *event.fog_type = FogType::Atmospheric;
            }
            FogType::Water if self.water_clear_fog.load(Ordering::Acquire) => {
                *event.fog_type = FogType::Atmospheric;
            }
            _ => {}
        }
    }

    fn render_hand(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderHandEvent<'_, '_>,
    ) -> Flow {
        if !self.viewmodel_active.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let cfg = *self
            .viewmodel_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let is_offhand = event.render.hand == Hand::Off;
        if viewmodel::should_cancel_hand(&cfg, is_offhand) {
            return Flow::Cancel;
        }
        if viewmodel::uses_custom_hand_draw(&cfg)
            && let Some(stack) = event.render.stack
            && let Some(pose) = viewmodel::compute_custom_hand_pose(
                &cfg,
                is_offhand,
                event.render.equip,
                event.render.swing,
            )
        {
            let seed = event
                .render
                .player_entity_id
                .wrapping_add(if is_offhand { 1 } else { 0 });
            if Self::draw_custom_hand(event.draw, &pose, stack, is_offhand, seed) {
                return Flow::Cancel;
            }
        }
        if let Some((t, r, s)) = viewmodel::compute_hand_transform(
            &cfg,
            is_offhand,
            event.render.stack.is_some(),
            event.render.equip,
        ) {
            event.render.translation[0] += t[0];
            event.render.translation[1] += t[1];
            event.render.translation[2] += t[2];
            event.render.rotation[0] += r[0];
            event.render.rotation[1] += r[1];
            event.render.rotation[2] += r[2];
            event.render.scale *= s;
        }
        Flow::Continue
    }

    fn should_cause_reequip_animation_in_slot(
        &self,
        _host: &dyn ClientHost,
        event: &mut ShouldCauseReequipAnimationInSlotEvent<'_>,
    ) {
        if !self.viewmodel_active.load(Ordering::Acquire) {
            return;
        }
        let cfg = *self
            .viewmodel_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if viewmodel::should_suppress_reequip(&cfg, event.slot_changed) {
            event.reequip = false;
        }
    }

    fn compute_hand_fov(&self, _host: &dyn ClientHost, event: &mut ComputeHandFovEvent) {
        if !self.viewmodel_active.load(Ordering::Acquire) {
            return;
        }
        let cfg = *self
            .viewmodel_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(deg) = viewmodel::override_hand_fov(&cfg) {
            event.degrees = deg;
        }
    }

    fn camera_type_cycle(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut CameraTypeCycleEvent<'_>,
    ) {
        if !self.camera_tweaks_active.load(Ordering::Acquire) {
            return;
        }
        let cfg = *self
            .camera_tweaks_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if camera_tweaks::should_skip_front_perspective(
            &cfg,
            *event.next == CameraType::ThirdPersonFront,
        ) {
            *event.next = CameraType::FirstPerson;
        }
    }

    fn hurt_camera(&self, _host: &dyn ClientHost, event: &mut HurtCameraEvent) -> Flow {
        if !self.camera_tweaks_active.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let cfg = *self
            .camera_tweaks_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        match camera_tweaks::evaluate_hurt_camera(&cfg, event.strength) {
            HurtCamAction::Continue => Flow::Continue,
            HurtCamAction::Cancel => Flow::Cancel,
            HurtCamAction::Modify {
                strength,
                straight_roll,
            } => {
                event.strength = strength;
                if straight_roll {
                    event.hurt_dir = 0.0;
                }
                Flow::Continue
            }
        }
    }

    fn camera_distance(&self, _host: &dyn ClientHost, event: &mut CameraDistanceEvent<'_>) {
        if !self.camera_tweaks_active.load(Ordering::Acquire) {
            return;
        }
        let cfg = *self
            .camera_tweaks_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let living_scale = event.entity.living.map_or(1.0, |l| l.scale);
        if let Some(d) = camera_tweaks::evaluate_camera_distance(
            &cfg,
            event.entity.mount.is_some(),
            living_scale,
        ) {
            event.distance = d;
        }
    }

    fn sky_environment(&self, _host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
        if !self.time_dark_sky_active.load(Ordering::Acquire) {
            return;
        }
        let dt = self.time_dark_day_time.load(Ordering::Acquire);
        if dt >= 0 {
            event.day_time = dt;
        }
        if self.time_dark_clear_weather.load(Ordering::Acquire) {
            event.rain = 0.0;
            event.thunder = 0.0;
        }
    }

    fn screen_transparent_background(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenTransparentBackgroundEvent<'_>,
    ) -> Flow {
        if !self.time_dark_gui_active.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let argb = self.time_dark_gui_argb.load(Ordering::Acquire);
        if (argb >> 24) > 0 {
            let [w, h] = event.batch.size();
            event.batch.fill([0.0, 0.0, w, h], argb);
        }
        Flow::Cancel
    }

    fn render_frame_pre(&self, _host: &mut dyn ClientHost, _event: &mut RenderFramePreEvent) {
        self.frame_counter.fetch_add(1, Ordering::Relaxed);
    }

    fn block_highlight(&self, host: &dyn ClientHost, event: &mut BlockHighlightEvent) -> Flow {
        if !self.block_overlay_active.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let cols = host.block_collision(event.pos);
        let boxes = block_overlay::boxes_for_target(event.pos, &cols);
        let seen_frame = self.frame_counter.load(Ordering::Acquire);
        *self
            .block_overlay_target
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = Some(BlockOverlayFrameTarget { seen_frame, boxes });
        Flow::Cancel
    }

    fn render_non_living_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderNonLivingPreEvent<'_>,
    ) -> Flow {
        let ent_mask = self.render_hiders_entities.load(Ordering::Acquire);
        if ent_mask != 0 && render_hiders::should_hide_non_living_kind(ent_mask, event.kind) {
            return Flow::Cancel;
        }
        if self.arrow_hitboxes_active.load(Ordering::Acquire)
            && arrow_hitboxes::is_arrow_kind(event.kind)
        {
            if let Some(t) = event.draw.entity_transform() {
                let pos = t.position_at(event.entity.partial);
                let cur_frame = self.frame_counter.load(Ordering::Acquire);
                let mut arrows = self
                    .arrow_frame_positions
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if arrows.seen_frame != cur_frame {
                    arrows.seen_frame = cur_frame;
                    arrows.positions.clear();
                }
                if arrows.positions.len() < arrow_hitboxes::MAX_ARROW_BOXES {
                    arrows.positions.push(pos);
                }
            }
            return Flow::Continue;
        }
        if event.kind != "minecraft:item" || !self.dropped_items_active.load(Ordering::Acquire) {
            return Flow::Continue;
        }
        let Some(item_state) = &event.entity.item else {
            return Flow::Continue;
        };
        let Some(stack) = &item_state.stack else {
            return Flow::Continue;
        };
        let cfg = *self
            .dropped_items_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let scale = dropped_items::clamped_scale(&cfg);
        if cfg.highlight
            && let Some(t) = event.draw.entity_transform()
        {
            let pos = t.position_at(event.entity.partial);
            let cur_frame = self.frame_counter.load(Ordering::Acquire);
            let rgb = if cfg.rarity_color {
                let lore = item_lore_plain(stack, host);
                rarity_outline::parse_rarity_from_lore(&lore)
                    .map_or(0x00FF_FFFF, SkyBlockRarity::rgb)
            } else {
                0x00FF_FFFF
            };
            let mut draws = self
                .dropped_item_draws
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if draws.seen_frame != cur_frame {
                draws.seen_frame = cur_frame;
                draws.entries.clear();
            }
            if draws.entries.len() < dropped_items::MAX_HIGHLIGHT_ITEMS {
                draws.entries.push((pos, rgb, scale));
            }
        }
        if dropped_items::should_scale(&cfg) {
            let (bob, spin_deg) =
                dropped_items::dropped_item_bob_and_spin(event.entity.age, item_state.bob_offset);
            event.draw.push();
            event.draw.translate([0.0, bob + 0.125 * scale, 0.0]);
            event.draw.scale([scale, scale, scale]);
            event.draw.rotate_about([0.0, 1.0, 0.0], spin_deg, [0.0; 3]);
            let ok = event
                .draw
                .item(stack, ItemDisplayContext::Ground, None, event.entity.id as i32);
            event.draw.pop();
            if ok {
                return Flow::Cancel;
            }
        }
        Flow::Continue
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
            "feet protect",
            "feet protect id",
            "feet protect id <item:word>",
            "feet protect list",
            "feet protect clear",
            "feet ks",
            "feet ks list",
            "feet ks add <key:word> <command:text>",
            "feet ks remove <key:word>",
            "feet ks toggle <key:word>",
            "feet ks clear",
            "feet ks reset",
            "feet keyshortcuts",
            "feet keyshortcuts list",
            "feet keyshortcuts add <key:word> <command:text>",
            "feet keyshortcuts remove <key:word>",
            "feet keyshortcuts toggle <key:word>",
            "feet keyshortcuts clear",
            "feet keyshortcuts reset",
            "feet loadout",
            "feet loadout list",
            "feet loadout bind <target:word> <key:word>",
            "feet loadout reset",
            "feet sound",
            "feet sound list",
            "feet sound mute <id:word>",
            "feet sound vol <id:word> <percent:integer>",
            "feet sound replace <id:word> <replacement:word>",
            "feet sound replace <id:word> <replacement:word> <pitch:word>",
            "feet sound remove <id:word>",
            "feet sound log",
            "feet sound clear",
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
                FeetCommand::ProtectToggleHeld => {
                    let msg = match host.local_held_stack(Hand::Main) {
                        Some(stack) => match skyblock_custom_data_string(&stack, "uuid") {
                            Some(uuid) => {
                                let name = item_hover_name_plain(&stack, host);
                                let added = st.protect_item.toggle_uuid(&uuid);
                                st.flush_if_dirty(files);
                                if added {
                                    format!("Protected item: {name} ({uuid})")
                                } else {
                                    format!("Unprotected item: {name} ({uuid})")
                                }
                            }
                            None => "Held item has no SkyBlock UUID; use /feet protect id.".to_owned(),
                        },
                        None => "Hold an item to protect it.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::ProtectToggleId(explicit_id) => {
                    let target = explicit_id.or_else(|| {
                        host.local_held_stack(Hand::Main)
                            .and_then(|s| skyblock_item_id(&s))
                    });
                    let msg = match target {
                        Some(id) => {
                            let added = st.protect_item.toggle_id(&id);
                            st.flush_if_dirty(files);
                            let upper = id.to_ascii_uppercase();
                            if added {
                                format!("Protected item ID: {upper}")
                            } else {
                                format!("Unprotected item ID: {upper}")
                            }
                        }
                        None => "Hold a SkyBlock item or pass an ID: /feet protect id <ID>.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::ProtectList => {
                    let uuids = st.protect_item.uuids.len();
                    let ids = st.protect_item.ids.len();
                    let msg = if uuids == 0 && ids == 0 {
                        "Protected items list is empty.".to_owned()
                    } else if ids == 0 {
                        format!("Protected: {uuids} UUID(s), 0 ID(s).")
                    } else {
                        let list = st.protect_item.ids.iter().cloned().collect::<Vec<_>>().join(", ");
                        format!("Protected: {uuids} UUID(s), {ids} ID(s) [{list}].")
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::ProtectClear => {
                    let count = st.protect_item.clear();
                    st.flush_if_dirty(files);
                    (
                        Some(format!("Cleared {count} protected item entry/entries.")),
                        Vec::new(),
                    )
                }
                FeetCommand::KeyShortcutsList => {
                    let enabled = st.config.module_enabled("key_shortcuts", false);
                    let state_str = if enabled { "ON" } else { "OFF" };
                    let mut lines = vec![format!(
                        "Key Shortcuts [{state_str}] ({} bound):",
                        st.key_shortcuts.entries.len()
                    )];
                    for (i, e) in st.key_shortcuts.entries.iter().enumerate() {
                        let flag = if e.enabled { "" } else { " [off]" };
                        lines.push(format!(
                            "  {}. {} -> {}{flag}",
                            i + 1,
                            display_key_label(&e.key),
                            e.command
                        ));
                    }
                    (Some(lines.join("\n")), Vec::new())
                }
                FeetCommand::KeyShortcutsAdd { key, command } => {
                    match st.key_shortcuts.add_or_replace(&key, &command) {
                        Ok(entry) => {
                            st.flush_if_dirty(files);
                            (
                                Some(format!(
                                    "Shortcut set: {} -> {}",
                                    display_key_label(&entry.key),
                                    entry.command
                                )),
                                Vec::new(),
                            )
                        }
                        Err(err) => (Some(err), Vec::new()),
                    }
                }
                FeetCommand::KeyShortcutsRemove(target) => {
                    let msg = match st.key_shortcuts.remove_by_key_or_index(&target) {
                        Some(removed) => {
                            st.flush_if_dirty(files);
                            format!(
                                "Removed shortcut: {} -> {}",
                                display_key_label(&removed.key),
                                removed.command
                            )
                        }
                        None => format!("No shortcut matched '{target}'."),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::KeyShortcutsToggle(target) => {
                    let msg = match st.key_shortcuts.toggle_by_key_or_index(&target) {
                        Some(toggled) => {
                            st.flush_if_dirty(files);
                            let label = if toggled.enabled { "ON" } else { "OFF" };
                            format!(
                                "Shortcut {} ({}) is now {label}.",
                                display_key_label(&toggled.key),
                                toggled.command
                            )
                        }
                        None => format!("No shortcut matched '{target}'."),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::KeyShortcutsClear => {
                    let count = st.key_shortcuts.clear();
                    st.flush_if_dirty(files);
                    (Some(format!("Cleared {count} key shortcut(s).")), Vec::new())
                }
                FeetCommand::KeyShortcutsReset => {
                    st.key_shortcuts.reset_defaults();
                    st.flush_if_dirty(files);
                    (
                        Some("Reset Key Shortcuts to dungeon 26.3 defaults (6 entries).".to_owned()),
                        Vec::new(),
                    )
                }
                FeetCommand::SoundList => {
                    let en = st.config.module_enabled("sound_manager", false);
                    let flag = if en { "ON" } else { "OFF" };
                    let mut lines = vec![format!(
                        "Sound Manager [{flag}] | {} rule(s) | log: {}",
                        st.sound_manager.rules.len(),
                        if st.sound_manager.log_sounds { "ON" } else { "OFF" }
                    )];
                    for r in &st.sound_manager.rules {
                        let pct = (r.volume * 100.0).round() as i32;
                        let mut detail = if pct == 0 {
                            "mute".to_owned()
                        } else {
                            format!("{pct}%")
                        };
                        if let Some(rep) = &r.replace_with {
                            detail.push_str(&format!(" -> {rep}"));
                        }
                        if let Some(p) = r.pitch {
                            detail.push_str(&format!(" (pitch {p:.2})"));
                        }
                        lines.push(format!(" - {}: {detail}", r.id));
                    }
                    (Some(lines.join("\n")), Vec::new())
                }
                FeetCommand::SoundMute(id) => {
                    let msg = match st.sound_manager.set_mute(&id) {
                        Some(norm) => {
                            st.flush_if_dirty(files);
                            format!("Muted sound {norm}.")
                        }
                        None => "Invalid sound id.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::SoundVolume { id, percent } => {
                    let msg = match st.sound_manager.set_volume(&id, percent) {
                        Some((norm, pct)) => {
                            st.flush_if_dirty(files);
                            format!("Set volume of {norm} to {pct}%.")
                        }
                        None => "Invalid sound id.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::SoundReplace {
                    id,
                    replacement,
                    pitch,
                } => {
                    let parsed_pitch = pitch.as_deref().and_then(|s| s.parse::<f32>().ok());
                    let msg = match st.sound_manager.set_replace(&id, &replacement, parsed_pitch) {
                        Some((norm, rep)) => {
                            st.flush_if_dirty(files);
                            match parsed_pitch {
                                Some(p) => format!(
                                    "Replaced {norm} -> {rep} (pitch {:.2}).",
                                    p.clamp(0.5, 2.0)
                                ),
                                None => format!("Replaced {norm} -> {rep}."),
                            }
                        }
                        None => "Invalid sound id or replacement.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::SoundRemove(id) => {
                    let msg = if st.sound_manager.remove(&id) {
                        st.flush_if_dirty(files);
                        format!("Removed rule for {}.", sound_manager::normalize_sound_id(&id))
                    } else {
                        format!("No rule for {}.", sound_manager::normalize_sound_id(&id))
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::SoundLogToggle => {
                    st.sound_manager.log_sounds = !st.sound_manager.log_sounds;
                    st.sound_manager.dirty = true;
                    st.flush_if_dirty(files);
                    let en = st.config.module_enabled("sound_manager", false);
                    let suffix = if en {
                        ""
                    } else {
                        " (enable Sound Manager module to activate)"
                    };
                    (
                        Some(format!(
                            "Sound logger: {}{suffix}.",
                            if st.sound_manager.log_sounds { "ON" } else { "OFF" }
                        )),
                        Vec::new(),
                    )
                }
                FeetCommand::SoundClear => {
                    let n = st.sound_manager.clear();
                    st.flush_if_dirty(files);
                    (Some(format!("Cleared {n} sound rule(s).")), Vec::new())
                }
                FeetCommand::LoadoutList => {
                    let enabled = st.config.module_enabled("loadout_keybinds", false);
                    let state_str = if enabled { "ON" } else { "OFF" };
                    let cfg = &st.loadout_keybinds.config;
                    let mut lines = vec![format!(
                        "Loadout Keybinds [{state_str}] | Prev: {} | Next: {}",
                        display_key_label(&cfg.previous_page),
                        display_key_label(&cfg.next_page)
                    )];
                    let pairs: Vec<String> = cfg
                        .slots
                        .iter()
                        .enumerate()
                        .map(|(i, k)| format!("{}:{}", i + 1, display_key_label(k)))
                        .collect();
                    lines.push(format!("  {}", pairs.join("  ")));
                    (Some(lines.join("\n")), Vec::new())
                }
                FeetCommand::LoadoutBind { target, key } => {
                    match st.loadout_keybinds.set_binding(&target, &key) {
                        Ok(()) => {
                            st.flush_if_dirty(files);
                            (
                                Some(format!("Bound loadout '{target}' to '{key}'.")),
                                Vec::new(),
                            )
                        }
                        Err(err) => (Some(err), Vec::new()),
                    }
                }
                FeetCommand::LoadoutReset => {
                    st.loadout_keybinds.reset_defaults();
                    st.flush_if_dirty(files);
                    (
                        Some("Reset Loadout Keybinds to Odin defaults.".to_owned()),
                        Vec::new(),
                    )
                }
                FeetCommand::PackDisablerOpen => {
                    st.pending_open = Some((ActiveScreen::PackDisabler, 5));
                    (None, Vec::new())
                }
                FeetCommand::PackDisablerWhitelistList => {
                    let count = st.pack_disabler.whitelist.len();
                    let msg = if count == 0 {
                        "PackDisabler whitelist is empty.".to_owned()
                    } else {
                        format!(
                            "PackDisabler whitelist ({count}): {}",
                            st.pack_disabler.whitelist.join(", ")
                        )
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::PackDisablerWhitelistAdd(id_opt) => {
                    let target_id = id_opt.or_else(|| {
                        host.local_held_stack(Hand::Main)
                            .and_then(|s| skyblock_item_id(&s))
                    });
                    let msg = match target_id {
                        Some(id) => {
                            let norm = id.trim().to_ascii_uppercase();
                            if st.pack_disabler.add_whitelist(&norm) {
                                st.flush_if_dirty(files);
                                format!("PackDisabler whitelisted: {norm}")
                            } else {
                                format!("PackDisabler already whitelisted: {norm}")
                            }
                        }
                        None => "Hold a SkyBlock item or pass an ID: /feet pd whitelist add <ID>".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::PackDisablerWhitelistRemove(id) => {
                    let msg = if st.pack_disabler.remove_whitelist(&id) {
                        st.flush_if_dirty(files);
                        format!("PackDisabler removed from whitelist: {}", id.to_ascii_uppercase())
                    } else {
                        format!("PackDisabler whitelist does not contain '{}'.", id)
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::PackDisablerReplace {
                    target_key,
                    target_item,
                    extra,
                } => {
                    let kind = if target_key.contains('-') && target_key.len() >= 32 {
                        ReplaceMatchKind::Uuid
                    } else {
                        ReplaceMatchKind::SkyBlockId
                    };
                    let (skull, model) = if extra.contains(':')
                        && !extra.starts_with("http://")
                        && !extra.starts_with("https://")
                    {
                        ("", extra.as_str())
                    } else {
                        (extra.as_str(), "")
                    };
                    let msg = match st.pack_disabler.upsert_replacement(
                        kind,
                        &target_key,
                        &target_item,
                        skull,
                        model,
                    ) {
                        Some(_) => {
                            st.flush_if_dirty(files);
                            format!("PackDisabler replacement set: {target_key} -> {target_item}")
                        }
                        None => "Invalid replacement arguments.".to_owned(),
                    };
                    (Some(msg), Vec::new())
                }
                FeetCommand::PackDisablerClear => {
                    let (w, r) = st.pack_disabler.clear_all();
                    st.flush_if_dirty(files);
                    (
                        Some(format!(
                            "Cleared {w} whitelisted ID(s) and {r} replacement rule(s)."
                        )),
                        Vec::new(),
                    )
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
                    Some("Usage: /feet [gui|hud|status|prices|toggle <module>|ks|loadout|protect|pcmd|corpse reset <session|alltime>|routes reload|enigma <mark|reset>|help] | /fnav".to_owned()),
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
        *self
            .etherwarp_frame_hit
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        let mut st = self.lock_state();
        st.reset_connection_state(true, event.external_server);
        self.sync_section11_and_queue_refresh(&mut st, 0);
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
        *self
            .etherwarp_frame_hit
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        let files = host.config_files();
        let mut st = self.lock_state();
        st.flush_if_dirty(files);
        st.reset_connection_state(false, false);
    }

    fn client_level_load(&self, _host: &mut dyn ClientHost, _event: &mut ClientLevelLoadEvent<'_>) {
        self.ragnarock_sound_pending.store(false, Ordering::Release);
        self.clear_kuudra_qol_flags();
        *self
            .etherwarp_frame_hit
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
        st.cps.reset();
        st.ragnarock.reset_level();
        st.corpse_profit.clear_capture();
        st.reset_kuudra_transient_state();
        st.chat_waypoints.clear();
        st.slot_locking.on_screen_closed();
        if st.config.module_enabled("full_bright", false) {
            st.applied_fullbright = None;
        }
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
        self.sync_section11_and_queue_refresh(&mut st, 0);
    }

    fn client_level_unload(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientLevelUnloadEvent<'_>,
    ) {
        self.clear_kuudra_qol_flags();
        *self
            .etherwarp_frame_hit
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
        st.corpse_profit.clear_capture();
        st.reset_kuudra_transient_state();
        st.chat_waypoints.clear();
        st.slot_locking.on_screen_closed();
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
            | "boss_event" => {
                self.lock_state().session_dirty = true;
            }
            "set_title_text" | "set_subtitle_text" => {
                self.title_packet_seq.fetch_add(1, Ordering::AcqRel);
                self.lock_state().session_dirty = true;
            }
            "set_action_bar_text" => {
                self.lock_state().session_dirty = true;
            }
            "clear_titles" => {
                self.title_clear_seq.fetch_add(1, Ordering::AcqRel);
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
        if self.etherwarp_sound_active.load(Ordering::Acquire) {
            let ew_cfg = *self
                .etherwarp_cfg
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            match etherwarp_aim::evaluate_etherwarp_sound(
                &ew_cfg,
                &event.original.identifier,
                event.original.pitch,
            ) {
                EtherwarpSoundAction::Keep => {}
                EtherwarpSoundAction::Mute => {
                    *event.sound = None;
                    return;
                }
                EtherwarpSoundAction::Replace {
                    identifier,
                    volume,
                    pitch,
                } => {
                    *event.sound = Some(
                        SoundPlay::ui(identifier)
                            .with_volume(volume)
                            .with_pitch(pitch),
                    );
                    return;
                }
            }
        }
        if !self.sound_manager_active.load(Ordering::Acquire) {
            return;
        }
        let log_line = {
            let live = self
                .sound_manager_live
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let log_opt = if live.presets.log_sounds && event.starting {
                Some(format!(
                    "[Sound] {} (vol {:.2}, pitch {:.2})",
                    event.original.identifier, event.original.volume, event.original.pitch
                ))
            } else {
                None
            };
            if let Some(sound) = event.sound.as_mut() {
                match sound_manager::evaluate_sound(&live.presets, &live.rules, &sound.identifier) {
                    SoundDecision::Keep => {}
                    SoundDecision::Mute => {
                        *event.sound = None;
                    }
                    SoundDecision::Modify {
                        identifier,
                        volume_mul,
                        pitch_override,
                    } => {
                        if let Some(id) = identifier {
                            sound.identifier = id;
                        }
                        sound.volume = (sound.volume * volume_mul).clamp(0.0, 4.0);
                        if let Some(p) = pitch_override {
                            sound.pitch = p;
                        }
                    }
                }
            }
            log_opt
        };
        if let Some(line) = log_line {
            let mut q = self
                .sound_log_queue
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if q.len() < 16 {
                q.push(line);
            }
        }
    }

    fn render_player_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderPlayerPreEvent<'_>,
    ) -> Flow {
        if !self.player_visuals_active.load(Ordering::Acquire) || event.who.local {
            return Flow::Continue;
        }
        let cfg = *self
            .player_visuals_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if !cfg.hide_other_players {
            return Flow::Continue;
        }
        let is_party = if cfg.keep_party_members {
            let st = self.lock_state();
            st.party
                .members
                .iter()
                .any(|m| m.eq_ignore_ascii_case(event.who.name))
        } else {
            false
        };
        let dist_sq = if cfg.hide_near_only {
            let cam_opt = host.camera().map(|c| c.position);
            let pos_opt = event
                .draw
                .entity_transform()
                .map(|t| t.position_at(event.player.partial));
            match (cam_opt, pos_opt) {
                (Some(cp), Some(pp)) => {
                    let dx = pp[0] - cp[0];
                    let dy = pp[1] - cp[1];
                    let dz = pp[2] - cp[2];
                    Some(dx * dx + dy * dy + dz * dz)
                }
                _ => None,
            }
        } else {
            None
        };
        if player_visuals::should_hide_player(&cfg, false, is_party, dist_sq) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_living_tint(&self, host: &dyn ClientHost, event: &mut RenderLivingTintEvent<'_>) {
        if self.kuudra_build_active.load(Ordering::Acquire) {
            let st = self.lock_state();
            if st.config.module_enabled("kuudra_build", false) {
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
        }
        if self.player_visuals_active.load(Ordering::Acquire)
            && event.entity.kind == "minecraft:player"
        {
            let cfg = *self
                .player_visuals_cfg
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let local_id = self.local_player_entity_id.load(Ordering::Acquire);
            let is_local = local_id != 0 && event.entity.id == local_id;
            event.tint = player_visuals::apply_opacity_to_tint(event.tint, &cfg, is_local);
        }
    }

    fn living_model_posed(&self, _context: &dyn LoopContext, event: &mut LivingModelPosedEvent<'_>) {
        if !self.player_scale_active.load(Ordering::Acquire)
            || !player_visuals::is_player_model_layer(event.layer)
        {
            return;
        }
        let cfg = *self
            .player_visuals_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let local_id = self.local_player_entity_id.load(Ordering::Acquire);
        let is_local = local_id != 0 && event.entity.id == local_id;
        let Some(scale) = player_visuals::should_scale_player(&cfg, is_local) else {
            return;
        };
        if let Some(idx) = event.model.index("root") {
            if let Some(mut pose) = event.model.pose(idx) {
                let (nx, ny, nz, nxs, nys, nzs) = player_visuals::scale_pose_components(
                    pose.x,
                    pose.y,
                    pose.z,
                    pose.x_scale,
                    pose.y_scale,
                    pose.z_scale,
                    scale,
                );
                pose.x = nx;
                pose.y = ny;
                pose.z = nz;
                pose.x_scale = nxs;
                pose.y_scale = nys;
                pose.z_scale = nzs;
                event.model.set_pose(idx, pose);
            }
        } else {
            for name in player_visuals::HUMANOID_ROOT_PARTS {
                if let Some(idx) = event.model.index(name)
                    && let Some(mut pose) = event.model.pose(idx)
                {
                    let (nx, ny, nz, nxs, nys, nzs) = player_visuals::scale_pose_components(
                        pose.x,
                        pose.y,
                        pose.z,
                        pose.x_scale,
                        pose.y_scale,
                        pose.z_scale,
                        scale,
                    );
                    pose.x = nx;
                    pose.y = ny;
                    pose.z = nz;
                    pose.x_scale = nxs;
                    pose.y_scale = nys;
                    pose.z_scale = nzs;
                    event.model.set_pose(idx, pose);
                }
            }
        }
    }

    fn render_worn_equipment(
        &self,
        _host: &dyn ClientHost,
        event: &mut RenderWornEquipmentEvent<'_>,
    ) {
        if !self.player_visuals_active.load(Ordering::Acquire)
            || event.entity.kind != "minecraft:player"
        {
            return;
        }
        let cfg = *self
            .player_visuals_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let local_id = self.local_player_entity_id.load(Ordering::Acquire);
        if cfg.hide_other_armor && local_id != 0 && event.entity.id != local_id {
            for slot in [
                EquipmentRenderSlot::Head,
                EquipmentRenderSlot::Chest,
                EquipmentRenderSlot::Legs,
                EquipmentRenderSlot::Feet,
            ] {
                event.equipment.hide(slot, EquipmentRenderPart::Base);
            }
        }
    }

    fn render_name_tag(&self, host: &dyn ClientHost, event: &mut RenderNameTagEvent<'_>) {
        self.apply_render_name_tag(host.millis(), event);
    }

    fn container_mouse_input_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ContainerMouseInputPreEvent,
    ) -> Flow {
        let kuudra_qol_active = self.kuudra_qol_in_kuudra.load(Ordering::Acquire);
        let protect_active = self.protect_item_en.load(Ordering::Acquire);
        let lock_active = self.slot_locking_en.load(Ordering::Acquire);
        if !kuudra_qol_active && !protect_active && !lock_active {
            return Flow::Continue;
        }
        let button = match event.input {
            ContainerMouseInput::Button {
                button,
                pressed: true,
            } => button,
            ContainerMouseInput::Drag { button: 0, .. } => {
                if !lock_active {
                    return Flow::Continue;
                }
                let st = self.lock_state();
                if st.config.module_enabled("slot_locking", false)
                    && st.config.setting_bool("slot_locking", "enable_binding", true)
                    && st.slot_locking.bind_key_held
                {
                    return Flow::Cancel;
                }
                return Flow::Continue;
            }
            ContainerMouseInput::Button {
                button: 0,
                pressed: false,
            } => {
                if !lock_active {
                    return Flow::Continue;
                }
                let hovered = event.menu.hovered_slot(host);
                let kinds = event.menu.slot_kinds(host);
                let hovered_pslot = hovered.and_then(|idx| {
                    kinds.as_ref().and_then(|k| match k.get(idx) {
                        Some(MenuSlotKind::Player(pslot)) if *pslot <= 35 => Some(*pslot),
                        _ => None,
                    })
                });
                let now_ms = host.millis();
                let (cancel, play_pling, play_bass, msg) = {
                    let mut st = self.lock_state();
                    let l_en = st.config.module_enabled("slot_locking", false);
                    let l_bind =
                        l_en && st.config.setting_bool("slot_locking", "enable_binding", true);
                    if !l_bind || !st.slot_locking.bind_key_held {
                        return Flow::Continue;
                    }
                    let l_sound = st.config.setting_bool("slot_locking", "alert_sound", true);
                    let mut pling = false;
                    let mut bass = false;
                    let mut msg = None;
                    if let Some(pslot) = hovered_pslot
                        && st.slot_locking.drag_origin.is_some_and(|o| o != pslot)
                    {
                        let outcome = st.slot_locking.on_click_while_holding_lock(pslot);
                        st.flush_if_dirty(host.config_files());
                        msg = slot_locking::format_outcome_message(outcome);
                        match outcome {
                            LockKeyOutcome::Bound { .. } | LockKeyOutcome::Unbound { .. } => {
                                if l_sound && st.slot_locking.should_play_feedback(now_ms) {
                                    pling = true;
                                }
                            }
                            LockKeyOutcome::InvalidBindPair => {
                                if l_sound && st.slot_locking.should_play_feedback(now_ms) {
                                    bass = true;
                                }
                            }
                            _ => {}
                        }
                    }
                    (true, pling, bass, msg)
                };
                if play_pling {
                    let _ =
                        host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
                } else if play_bass {
                    let _ =
                        host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.bass"), 0);
                }
                if let Some(text) = msg {
                    let _ = host.chat_line(Text::literal(text));
                }
                return if cancel {
                    Flow::Cancel
                } else {
                    Flow::Continue
                };
            }
            _ => return Flow::Continue,
        };
        let hovered = event.menu.hovered_slot(host);
        let kinds = event.menu.slot_kinds(host);
        let hovered_pslot = hovered.and_then(|idx| {
            kinds.as_ref().and_then(|k| match k.get(idx) {
                Some(MenuSlotKind::Player(pslot)) if *pslot <= 35 => Some(*pslot),
                _ => None,
            })
        });
        let hovered_stack = hovered.and_then(|idx| event.menu.slot(host, idx).flatten());
        let carried_stack = event.menu.carried(host).flatten();
        let screen_title = host.screen_title().unwrap_or_default();
        let now_ms = host.millis();

        let mut feedback_sound = false;
        let mut feedback_pling = false;
        let mut feedback_msg: Option<String> = None;
        let mut bind_swap: Option<(usize, u8)> = None;
        let mut should_cancel = false;
        let mut do_middle_click = false;

        {
            let mut st = self.lock_state();
            let p_en = st.config.module_enabled("protect_item", false);
            let p_drop = p_en && st.config.setting_bool("protect_item", "block_drop", true);
            let p_menus = p_en && st.config.setting_bool("protect_item", "block_menus", true);
            let p_sound = p_en && st.config.setting_bool("protect_item", "alert_sound", true);
            let l_en = st.config.module_enabled("slot_locking", false);
            let l_bind = l_en && st.config.setting_bool("slot_locking", "enable_binding", true);
            let l_sound = l_en && st.config.setting_bool("slot_locking", "alert_sound", true);
            let q_en = kuudra_qol_active && st.config.module_enabled("kuudra_qol", false);
            let q_block_menu = q_en && st.config.setting_bool("kuudra_qol", "block_menu_slot", false);
            let q_mid = q_en && st.config.setting_bool("kuudra_qol", "middle_click_shop", false);
            let phase = st.kuudra_run.phase;

            if l_bind && button == 0 && st.slot_locking.bind_key_held {
                if let Some(pslot) = hovered_pslot {
                    let outcome = st.slot_locking.on_click_while_holding_lock(pslot);
                    st.flush_if_dirty(host.config_files());
                    feedback_msg = slot_locking::format_outcome_message(outcome);
                    match outcome {
                        LockKeyOutcome::Bound { .. } | LockKeyOutcome::Unbound { .. } => {
                            if l_sound && st.slot_locking.should_play_feedback(now_ms) {
                                feedback_pling = true;
                            }
                        }
                        LockKeyOutcome::InvalidBindPair => {
                            if l_sound && st.slot_locking.should_play_feedback(now_ms) {
                                feedback_sound = true;
                            }
                        }
                        _ => {}
                    }
                }
                should_cancel = true;
            } else if p_drop
                && hovered.is_none()
                && carried_stack
                    .as_ref()
                    .is_some_and(|s| is_stack_protected(&st, s))
            {
                if p_sound && st.protect_item.should_play_feedback(now_ms) {
                    feedback_sound = true;
                }
                should_cancel = true;
            } else if p_menus && is_dangerous_menu_title(&screen_title) {
                let hovered_prot = hovered_stack
                    .as_ref()
                    .is_some_and(|s| is_stack_protected(&st, s));
                let placing_prot_into_container = hovered.is_some()
                    && hovered_pslot.is_none()
                    && carried_stack
                        .as_ref()
                        .is_some_and(|s| is_stack_protected(&st, s));
                if hovered_prot || placing_prot_into_container {
                    if p_sound && st.protect_item.should_play_feedback(now_ms) {
                        feedback_sound = true;
                    }
                    should_cancel = true;
                }
            }
            if !should_cancel
                && q_block_menu
                && let Some(pslot) = hovered_pslot
                && qol::should_block_menu_slot(true, phase, pslot as usize)
            {
                should_cancel = true;
            }
            if !should_cancel
                && l_bind
                && button == 0
                && (event.modifiers & 1) != 0
                && let Some(pslot) = hovered_pslot
                && let Some((inv_pslot, hotbar_idx)) = st.slot_locking.swap_pair_for(pslot)
                && let Some(inv_menu_idx) = kinds.as_ref().and_then(|k| {
                    k.iter()
                        .position(|kind| matches!(kind, MenuSlotKind::Player(s) if *s == inv_pslot))
                })
            {
                bind_swap = Some((inv_menu_idx, hotbar_idx));
                should_cancel = true;
            }
            if !should_cancel
                && l_en
                && let Some(pslot) = hovered_pslot
                && st.slot_locking.is_locked(pslot)
            {
                if l_sound && st.slot_locking.should_play_feedback(now_ms) {
                    feedback_sound = true;
                }
                should_cancel = true;
            }
            if !should_cancel
                && q_mid
                && button == 0
                && (screen_title.contains("Perk") || screen_title.contains("Shop"))
                && hovered.is_some()
            {
                do_middle_click = true;
            }
        }

        if let Some((slot, hotbar)) = bind_swap {
            let _ = event.menu.click(
                host,
                &[MenuClick::Swap {
                    slot,
                    with: SwapWith::Hotbar(hotbar),
                }],
            );
            return Flow::Cancel;
        }
        if feedback_pling {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.pling"), 0);
        } else if feedback_sound {
            let _ = host.play_local_sound(&SoundPlay::ui("minecraft:block.note_block.bass"), 0);
        }
        if let Some(msg) = feedback_msg {
            let _ = host.chat_line(Text::literal(msg));
        }
        if should_cancel {
            return Flow::Cancel;
        }
        if do_middle_click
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
        host: &mut dyn ClientHost,
        event: &mut KeyMappingPreEvent<'_>,
    ) -> Flow {
        if event.pressed
            && event.mapping == "key.jump"
            && self.kuudra_qol_block_jump.load(Ordering::Acquire)
        {
            return Flow::Cancel;
        }
        if event.pressed
            && event.mapping == "key.drop"
            && (self.protect_item_en.load(Ordering::Acquire)
                || self.slot_locking_en.load(Ordering::Acquire))
        {
            let held = host.local_held_stack(Hand::Main);
            let sel = host.local_player().and_then(|p| p.selected_slot(host));
            let now_ms = host.millis();
            let (blocked, play_sound) = {
                let mut st = self.lock_state();
                let p_drop = st.config.module_enabled("protect_item", false)
                    && st.config.setting_bool("protect_item", "block_drop", true);
                let p_sound = st.config.setting_bool("protect_item", "alert_sound", true);
                let l_drop = st.config.module_enabled("slot_locking", false)
                    && st.config.setting_bool("slot_locking", "block_drop", true);
                let l_sound = st.config.setting_bool("slot_locking", "alert_sound", true);
                if p_drop && held.as_ref().is_some_and(|s| is_stack_protected(&st, s)) {
                    let s = p_sound && st.protect_item.should_play_feedback(now_ms);
                    (true, s)
                } else if l_drop
                    && sel.is_some_and(|idx| idx <= 8 && st.slot_locking.is_locked(idx as u32))
                {
                    let s = l_sound && st.slot_locking.should_play_feedback(now_ms);
                    (true, s)
                } else {
                    (false, false)
                }
            };
            if blocked {
                if play_sound {
                    let _ = host.play_local_sound(
                        &SoundPlay::ui("minecraft:block.note_block.bass"),
                        0,
                    );
                }
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn gui_layer_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut GuiLayerPreEvent<'_>,
    ) -> Flow {
        if event.layer == "minecraft:effects" && self.hide_hud_effects.load(Ordering::Acquire) {
            return Flow::Cancel;
        }
        if event.layer == "minecraft:boss_overlay"
            && (self.render_hiders_overlays.load(Ordering::Acquire)
                & render_hiders::OVERLAY_BOSS_BAR)
                != 0
        {
            return Flow::Cancel;
        }
        if event.layer == "minecraft:hotbar"
            && self.hud_hiders_offhand_active.load(Ordering::Acquire)
            && host.local_equipment(EquipmentSlot::OffHand).is_some()
            && let (Ok(bar_id), Ok(sel_id)) = (
                Identifier::parse("minecraft:hud/hotbar"),
                Identifier::parse("minecraft:hud/hotbar_selection"),
            )
            && host.gui_sprite(&bar_id).is_some()
            && host.gui_sprite(&sel_id).is_some()
            && let Some(selected) = host.local_player().and_then(|p| p.selected_slot(host))
            && let Some(inv) = host.local_inventory()
        {
            Self::draw_hotbar_without_offhand(event.draw, &inv, selected);
            return Flow::Cancel;
        }
        if event.layer == "minecraft:crosshair" {
            let tint = self.time_dark_world_argb.load(Ordering::Acquire);
            if tint != 0 {
                let [w, h] = event.draw.size();
                event.draw.fill([0.0, 0.0, w, h], tint);
            }
        }
        if self.kuudra_supplies_hide_title.load(Ordering::Acquire)
            && qol::should_hide_gui_layer(true, event.layer, false, true)
        {
            return Flow::Cancel;
        }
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

    fn health_hud(
        &self,
        host: &mut dyn ClientHost,
        event: &mut HealthHudEvent<'_>,
    ) -> Option<Vec<GuiDraw>> {
        if !self.hud_hiders_status_active.load(Ordering::Acquire) {
            return None;
        }
        let heart_ok = Identifier::parse("minecraft:hud/heart/full")
            .is_ok_and(|id| host.gui_sprite(&id).is_some());
        let food_ok = Identifier::parse("minecraft:hud/food_full")
            .is_ok_and(|id| host.gui_sprite(&id).is_some());
        if !heart_ok || !food_ok {
            return None;
        }
        let cfg = *self
            .hud_hiders_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let kind = match event.inputs.kind {
            HeartKind::Normal => StatusHeartKind::Normal,
            HeartKind::Poisoned => StatusHeartKind::Poisoned,
            HeartKind::Withered => StatusHeartKind::Withered,
            HeartKind::Frozen => StatusHeartKind::Frozen,
        };
        let snap = StatusRowSnapshot {
            health: event.inputs.health,
            max_health: event.inputs.max_health,
            absorption: event.inputs.absorption,
            armor: event.inputs.armor,
            food: event.inputs.food,
            kind,
            hunger: event.inputs.hunger,
            hardcore: event.inputs.hardcore,
            air: event.inputs.air,
            max_air: event.inputs.max_air,
            under_water: event.inputs.under_water,
            vehicle_hearts: event.inputs.vehicle_hearts,
        };
        let sprites = hud_hiders::build_status_sprites(&cfg, &snap, event.wi, event.hi)?;
        Some(
            sprites
                .into_iter()
                .map(|s| GuiDraw::Sprite {
                    sprite: Cow::Borrowed(s.sprite),
                    x: s.x,
                    y: s.y,
                    w: s.w,
                    h: s.h,
                    region: None,
                    color: 0xFFFF_FFFF,
                    blend: Blend::Textured,
                })
                .collect(),
        )
    }

    fn screen_render_inventory_mob_effects(
        &self,
        _host: &dyn ClientHost,
        _event: &mut ScreenRenderInventoryMobEffectsEvent<'_>,
    ) -> Flow {
        if self.hide_inv_effects.load(Ordering::Acquire) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn level_loading_style(
        &self,
        _host: &dyn ClientHost,
        event: &mut LevelLoadingStyleEvent<'_>,
    ) {
        if !self.loading_screen_active.load(Ordering::Acquire) {
            return;
        }
        let cfg = *self
            .loading_screen_cfg
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some((bg, bar_bg, bar_fill)) = loading_screen::resolve_loading_colors(&cfg) {
            event.style.background = bg;
            event.style.bar_background = bar_bg;
            event.style.bar_fill = bar_fill;
        }
    }

    fn night_vision_scale(&self, _host: &dyn ClientHost, event: &mut NightVisionScaleEvent) {
        if self.full_bright_no_flicker.load(Ordering::Acquire) {
            event.scale = 1.0;
        }
    }

    fn client_chat_clear(&self, _host: &mut dyn ClientHost, _event: &mut ClientChatClearEvent) -> Flow {
        self.lock_state().copy_chat.clear();
        Flow::Continue
    }

    fn extract_block_screen_effect(
        &self,
        _host: &dyn ClientHost,
        event: &mut ExtractBlockScreenEffectEvent,
    ) -> Flow {
        let mask = self.render_hiders_overlays.load(Ordering::Acquire);
        if mask == 0 {
            return Flow::Continue;
        }
        let hide = match event.effect {
            BlockScreenEffect::Fire => (mask & render_hiders::OVERLAY_FIRE) != 0,
            BlockScreenEffect::Water => (mask & render_hiders::OVERLAY_WATER) != 0,
            BlockScreenEffect::Block => (mask & render_hiders::OVERLAY_BLOCK) != 0,
        };
        if hide {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn camera_overlay_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut CameraOverlayPreEvent<'_>,
    ) -> Flow {
        let mask = self.render_hiders_overlays.load(Ordering::Acquire);
        if mask == 0 {
            return Flow::Continue;
        }
        let hide = match event.overlay {
            CameraOverlay::Vignette => (mask & render_hiders::OVERLAY_VIGNETTE) != 0,
            CameraOverlay::Equipment => (mask & render_hiders::OVERLAY_PUMPKIN) != 0,
            CameraOverlay::PowderSnow => (mask & render_hiders::OVERLAY_POWDER_SNOW) != 0,
            CameraOverlay::Portal => (mask & render_hiders::OVERLAY_PORTAL) != 0,
            CameraOverlay::Spyglass => (mask & render_hiders::OVERLAY_SPYGLASS) != 0,
            _ => false,
        };
        if hide {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_weather(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut RenderWeatherEvent<'_>,
    ) -> Flow {
        if (self.render_hiders_overlays.load(Ordering::Acquire) & render_hiders::OVERLAY_WEATHER)
            != 0
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn tick_weather_effects(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut TickWeatherEffectsEvent<'_>,
    ) -> Flow {
        if (self.render_hiders_overlays.load(Ordering::Acquire) & render_hiders::OVERLAY_WEATHER)
            != 0
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn render_entity_flames_pre(
        &self,
        _host: &dyn ClientHost,
        _event: &mut RenderEntityFlamesPreEvent<'_>,
    ) -> Flow {
        if (self.render_hiders_overlays.load(Ordering::Acquire)
            & render_hiders::OVERLAY_ENTITY_FIRE)
            != 0
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn nausea_distortion_pre(
        &self,
        _host: &dyn ClientHost,
        _event: &mut NauseaDistortionPreEvent,
    ) -> Flow {
        if (self.render_hiders_overlays.load(Ordering::Acquire) & render_hiders::OVERLAY_NAUSEA)
            != 0
        {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn darkness_scale(&self, _host: &dyn ClientHost, event: &mut DarknessScaleEvent) {
        if (self.render_hiders_overlays.load(Ordering::Acquire) & render_hiders::OVERLAY_DARKNESS)
            != 0
        {
            event.scale = 0.0;
        }
    }

    fn client_particle_added(
        &self,
        _context: &dyn LoopContext,
        event: &mut ClientParticleAddedEvent<'_>,
    ) -> Flow {
        let ty = event.options.ty;
        let hide_explosions_qol = self.kuudra_qol_hide_explosions.load(Ordering::Acquire);
        let p_mask = self.render_hiders_particles.load(Ordering::Acquire);
        if !hide_explosions_qol && p_mask == 0 {
            return Flow::Continue;
        }
        let is_explosion = self.explosion_key.get().is_some_and(|&k| k == ty)
            || self.explosion_emitter_key.get().is_some_and(|&k| k == ty);
        if is_explosion
            && (hide_explosions_qol || (p_mask & render_hiders::PARTICLE_EXPLOSIONS) != 0)
        {
            return Flow::Cancel;
        }
        if p_mask != 0
            && let Some(keys) = self.render_hider_keys.get()
        {
            let hide = ((p_mask & render_hiders::PARTICLE_DAMAGE_HEARTS) != 0
                && (ty == keys.damage_indicator || ty == keys.heart))
                || ((p_mask & render_hiders::PARTICLE_POTION_SWIRLS) != 0
                    && (ty == keys.entity_effect || ty == keys.instant_effect))
                || ((p_mask & render_hiders::PARTICLE_CRITS) != 0
                    && (ty == keys.crit || ty == keys.enchanted_hit || ty == keys.sweep_attack))
                || ((p_mask & render_hiders::PARTICLE_FIRE_SMOKE) != 0
                    && (ty == keys.flame
                        || ty == keys.soul_fire_flame
                        || ty == keys.small_flame
                        || ty == keys.lava
                        || ty == keys.smoke
                        || ty == keys.large_smoke))
                || ((p_mask & render_hiders::PARTICLE_FIREWORKS) != 0
                    && (ty == keys.firework || ty == keys.flash));
            if hide {
                return Flow::Cancel;
            }
        }
        Flow::Continue
    }

    fn mouse_button_post(&self, host: &mut dyn ClientHost, event: &mut MouseButtonPostEvent) {
        if !event.pressed
            || host.current_screen().is_some()
            || host.mod_screen().is_some()
            || !host.playing()
        {
            return;
        }
        let now_ms = host.millis();
        let shortcut_cmd = {
            let mut st = self.lock_state();
            if st.config.module_enabled("cps_counter", false) {
                st.cps.on_mouse_click(event.button, now_ms);
            }
            if st.config.module_enabled("key_shortcuts", false)
                && let Some(key_name) = mouse_button_to_key_name(event.button)
            {
                st.key_shortcuts.trigger_for_key(&key_name, now_ms)
            } else {
                None
            }
        };
        if let Some(cmd) = shortcut_cmd {
            let _ = host.send_chat(&cmd);
        }
        if host.key_mapping_matches_mouse(MOD_ID, KEY_OPEN_GUI, event.button, event.modifiers) {
            self.trigger_open_gui(host);
            return;
        }
        if host.key_mapping_matches_mouse(MOD_ID, KEY_SEND_COORDS, event.button, event.modifiers) {
            self.trigger_send_coords(host);
            return;
        }
        if host.key_mapping_matches_mouse(MOD_ID, KEY_PCMD_RUN, event.button, event.modifiers) {
            self.trigger_pcmd_run(host);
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
                    } else if matches!(
                        to,
                        features::kuudra::state::KuudraPhase::Stun
                            | features::kuudra::state::KuudraPhase::Dps
                            | features::kuudra::state::KuudraPhase::BossP4
                            | features::kuudra::state::KuudraPhase::BossP5
                    ) {
                        st.kuudra_build.mark_complete();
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
            if st.config.module_enabled("chat_waypoints", true) {
                let cw_cfg = st.chat_waypoints_cfg();
                st.chat_waypoints
                    .on_chat(&plain, self_name.as_deref(), now_ms, &cw_cfg);
            }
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
            let sup_en_chat = st.config.module_enabled("kuudra_supplies", false);
            let pearls_en_chat = st.config.module_enabled("kuudra_pearls", false);
            let mut second_supply_sound = false;
            if (sup_en_chat || pearls_en_chat) && in_kuudra {
                let mut scfg = st.supplies_cfg();
                let alert_en = scfg.second_supply_alert;
                if !sup_en_chat {
                    scfg.no_pre_chat = false;
                    scfg.second_supply_chat = false;
                    scfg.custom_recovery_enabled = false;
                }
                let last_pp = st.last_player_pos;
                let rem_second_en = st.config.module_enabled("kuudra_reminders", false)
                    && st
                        .config
                        .setting_bool("kuudra_reminders", "second_supply_line", true);
                let RuntimeState {
                    kuudra_supplies,
                    kuudra_pearls,
                    kuudra_run,
                    reminders,
                    ..
                } = &mut *st;
                if plain.contains("Head over to the main platform")
                    && let Some(pp) = last_pp
                {
                    kuudra_supplies.lock_pre_spot(pp);
                }
                if plain.contains("Not again!")
                    && let Some(pp) = last_pp
                {
                    kuudra_supplies.detect_and_check_no_pre(
                        pp,
                        now_ms,
                        &scfg,
                        &mut kuudra_run.outbox,
                        true,
                    );
                }
                if kuudra_supplies.on_chat(
                    &plain,
                    self_name.as_deref(),
                    now_ms,
                    &scfg,
                    &mut kuudra_run.outbox,
                ) {
                    kuudra_pearls.clear_pickup();
                }
                if kuudra_supplies.evaluate_second_supply_alert(now_ms, alert_en) {
                    second_supply_sound = true;
                }
                if let Some(mid) = kuudra_supplies.missing_pre_id
                    && let Some(pile) = pile_from_no_pre_id(mid)
                {
                    reminders.sync_external_missing_pile(
                        kuudra_supplies.detected_pre,
                        pile,
                        now_ms,
                        rem_second_en,
                    );
                }
            }
            if st.config.module_enabled("kuudra_p5_timer", false) {
                st.p5_timer.on_chat(&plain, self_name.as_deref(), in_kuudra);
            }
            let hollow_sound = (if st.config.module_enabled("kuudra_reminders", false) {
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
            }) || second_supply_sound;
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
            return Flow::Cancel;
        }
        let record_copy_chat = self.lock_state().config.module_enabled("copy_chat", false);
        if record_copy_chat {
            let displayed = host
                .text_string(event.message)
                .unwrap_or_else(|_| plain.clone());
            let chat_opts = host.chat_options();
            let width_px = copy_chat::chat_width_px(chat_opts.width);
            let wrapped = host
                .text_split(event.message, width_px)
                .map(|v| v.len().max(1))
                .unwrap_or(1);
            let clean = strip_control_codes(&displayed).into_owned();
            self.lock_state()
                .copy_chat
                .push_message(clean, displayed, wrapped);
        }
        Flow::Continue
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
                    sync_dye_preview_live(
                        &st.config,
                        &st.dye_preview,
                        st.active_screen == ActiveScreen::DyePreview,
                    );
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
            supply_target_depth,
            supplies_draw,
            pearls_draw,
            build_draw,
            slice4_draw,
            qol_cannons,
            nav_draw,
            corpse_draw,
            route_draw,
            enigma_draw,
            parkour_frames,
            vampire_draw,
            timecharm_draw,
            chat_waypoints_draw,
        ) = {
            let cam_opt = host.camera();
            let bobber_pos = host
                .client_session()
                .client_fishing_hook()
                .map(|h| [h.position.x, h.position.y, h.position.z]);
            let sneaking = host
                .local_player()
                .and_then(|p| p.entity().is_shift_key_down(host))
                .unwrap_or(false);
            let mut st = self.lock_state();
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
            let supply_depth = if st
                .config
                .setting_bool("kuudra_reminders", "through_walls", true)
            {
                WorldDepth::ThroughWalls
            } else {
                WorldDepth::Tested
            };
            let supplies_draw = if st.config.module_enabled("kuudra_supplies", false)
                && st.location.is_current_area(&[Island::Kuudra])
                && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Supplies
            {
                let cfg = st.supplies_cfg();
                let depth = if cfg.through_walls {
                    WorldDepth::ThroughWalls
                } else {
                    WorldDepth::Tested
                };
                let crates: Vec<[f64; 3]> = if cfg.beacons {
                    st.kuudra_supplies.crates.iter().map(|c| c.pos).collect()
                } else {
                    Vec::new()
                };
                let drop_off_spots: Vec<([f64; 3], &'static str, bool)> = if cfg.pile_waypoints {
                    let piles = st.kuudra_waypoints.drop_off_piles;
                    st.kuudra_supplies
                        .remaining_drop_off_piles(&piles)
                        .into_iter()
                        .map(|(_, p, is_missing)| (p.pos, p.name, is_missing))
                        .collect()
                } else {
                    Vec::new()
                };
                let crate_boxes: Vec<[[f64; 3]; 2]> = if cfg.beacons {
                    st.kuudra_supplies.crate_hitboxes.clone()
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
                let reel_crates: Vec<[f64; 3]> = if cfg.reel_range {
                    st.kuudra_supplies
                        .crates
                        .iter()
                        .filter(|c| !c.carried)
                        .map(|c| c.pos)
                        .collect()
                } else {
                    Vec::new()
                };
                let reel_radius = SUPPLY_REEL_RADIUS;
                let player_pos = st.last_player_pos;
                Some((
                    crates,
                    drop_off_spots,
                    crate_boxes,
                    giants,
                    tentacles,
                    reel_crates,
                    reel_radius,
                    player_pos,
                    bobber_pos,
                    depth,
                ))
            } else {
                None
            };
            let pearls_draw = if st.config.module_enabled("kuudra_pearls", false)
                && st.location.is_current_area(&[Island::Kuudra])
                && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Supplies
                && let (Some(pp), Some(cam)) = (st.last_player_pos, cam_opt.as_ref())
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
                let eye = cam.position;
                let tier = st.kuudra_run.tier;
                let missing_id = st.kuudra_supplies.missing_pre_id;
                let completed_ids = st
                    .kuudra_supplies
                    .completed_pile_ids(&st.kuudra_waypoints.drop_off_piles);
                let (markers, stand_blocks, play_ready_sound) = if st
                    .config
                    .setting_bool("kuudra_pearls", "pearl_waypoints", true)
                {
                    let RuntimeState {
                        kuudra_pearls,
                        kuudra_waypoints,
                        ..
                    } = &mut *st;
                    kuudra_pearls.active_pearl_markers(
                        pp,
                        eye,
                        sneaking,
                        u64::from(ping),
                        tier,
                        missing_id,
                        &completed_ids,
                        kuudra_waypoints,
                        now_ms,
                    )
                } else {
                    (Vec::new(), Vec::new(), false)
                };
                if play_ready_sound {
                    self.pending_pearl_ready_sound.store(true, Ordering::Release);
                }
                st.kuudra_pearl_markers = markers.clone();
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
                let draw_lines = st
                    .config
                    .setting_bool("kuudra_pearls", "waypoint_lines", true);
                Some((markers, stand_blocks, ew, draw_lines, eye, depth))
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
                let piles: Vec<([f64; 3], String, u32)> = if st
                    .config
                    .setting_bool("kuudra_build", "pile_waypoints", true)
                    && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Build
                {
                    st.kuudra_build
                        .active_piles
                        .iter()
                        .filter(|p| p.pct < 100.0)
                        .map(|p| (p.pos, format!("{:.0}%", p.pct), build::build_pile_color(p.pct)))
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
                None::<()>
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

            let chat_waypoints_draw = if st.config.module_enabled("chat_waypoints", true) {
                st.chat_waypoints.prune(now_ms);
                if st.chat_waypoints.waypoints.is_empty() {
                    None
                } else {
                    let cw_cfg = st.chat_waypoints_cfg();
                    let depth = if cw_cfg.through_walls {
                        WorldDepth::ThroughWalls
                    } else {
                        WorldDepth::Tested
                    };
                    Some((
                        st.chat_waypoints.waypoints.clone(),
                        cw_cfg.show_beam,
                        cw_cfg.show_distance,
                        depth,
                    ))
                }
            } else {
                None
            };

            (
                peek,
                thick,
                st.last_kuudra_pos,
                build,
                supply,
                supply_depth,
                supplies_draw,
                pearls_draw,
                build_draw,
                slice4_draw,
                qol_cannons,
                nav_draw,
                corpse_draw,
                route_draw,
                enigma_draw,
                None::<Vec<features::rift::mirrorverse_parkour::ParkourRenderFrame>>,
                vampire_draw,
                timecharm_draw,
                chat_waypoints_draw,
            )
        };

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

        let cam_opt = host.camera();
        self.draw_section11_world_overlays(event.draw, cam_opt.as_ref().map(|c| c.position), now_ms);
        self.update_and_draw_etherwarp_overlay(host, event.draw, cam_opt.as_ref(), now_ms);

        if !peek_tracer
            && build_spot.is_none()
            && supply_target.is_none()
            && supplies_draw.is_none()
            && pearls_draw.is_none()
            && build_draw.is_none()
            && slice4_draw.is_none()
            && qol_cannons.is_none()
            && nav_draw.is_none()
            && corpse_draw.is_none()
            && route_draw.is_none()
            && enigma_draw.is_none()
            && parkour_draw.is_none()
            && vampire_draw.is_none()
            && timecharm_draw.is_none()
            && chat_waypoints_draw.is_none()
        {
            return;
        }
        let Some(cam) = cam_opt else {
            return;
        };
        let pitch = cam.pitch.to_radians() as f64;
        let yaw = cam.yaw.to_radians() as f64;
        let cp = pitch.cos();
        let origin = [
            cam.position[0] - yaw.sin() * cp,
            cam.position[1] - pitch.sin(),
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
        if let Some((crates, drop_off_spots, crate_boxes, giants, tentacles, reel_crates, reel_radius, player_pos, bobber_pos, depth)) = supplies_draw {
            for pos in crates {
                let c = [pos[0] + 0.5, pos[1], pos[2] + 1.5];
                let _ = render3d::draw_beacon_beam_at(
                    event.draw,
                    [c[0], c[1] - 1.0, c[2]],
                    100,
                    0xAA55_FFFF,
                    depth,
                );
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [c[0] - 0.5, c[1] - 1.0, c[2] - 0.5],
                        [c[0] + 0.5, c[1], c[2] + 0.5],
                    ),
                    0xBB55_FFFF,
                    BoxStyle::FilledOutline,
                    depth,
                );
            }
            for (pos, name, is_missing_pre) in drop_off_spots {
                let col = if is_missing_pre {
                    0xCC55_FF55
                } else {
                    0xCCFF_AA33
                };
                let center = [pos[0] + 0.5, 79.1, pos[2] + 0.5];
                let _ = render3d::draw_beacon_beam_at(
                    event.draw,
                    [pos[0] + 0.5, pos[1], pos[2] + 0.5],
                    40,
                    (col & 0x00FF_FFFF) | 0x8800_0000,
                    depth,
                );
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(pos, [pos[0] + 1.0, pos[1] + 1.0, pos[2] + 1.0]),
                    col,
                    BoxStyle::FilledOutline,
                    depth,
                );
                let inside = player_pos.is_some_and(|pp| crate_in_reel_range(pp, center, 2.0));
                let ring_col = if inside { 0xDD55_FF55 } else { col };
                let _ = render3d::draw_ring(
                    event.draw,
                    center,
                    2.0,
                    48,
                    ring_col,
                    2.0,
                    depth,
                );
                let _ = render3d::draw_world_text(
                    event.draw,
                    [pos[0] + 0.5, pos[1] + 2.5, pos[2] + 0.5],
                    name.to_ascii_uppercase(),
                    col,
                    1.3,
                    depth,
                );
            }
            for pos in reel_crates {
                let c = [pos[0] + 0.5, pos[1], pos[2] + 1.5];
                let in_range = bobber_pos
                    .is_some_and(|bp| bobber_in_reel_range(bp, c, reel_radius));
                let col = if in_range { 0xDD55_FF55 } else { 0xCCFF_5555 };
                let _ = render3d::draw_ring(
                    event.draw,
                    [c[0], c[1] + 0.95, c[2]],
                    reel_radius,
                    60,
                    col,
                    3.0,
                    WorldDepth::ThroughWalls,
                );
            }
            for bbox in crate_boxes {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(bbox[0], bbox[1]),
                    0xCC55_FF55,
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
        if let Some((markers, stand_blocks, ew, draw_lines, eye, depth)) = pearls_draw {
            for m in &markers {
                let col = if m.ready {
                    0xFF55_FF55
                } else {
                    match m.arc {
                        features::kuudra::waypoints_data::PearlArcKind::Flat => 0xEE55_FFFF,
                        features::kuudra::waypoints_data::PearlArcKind::Sky => 0xEEFF_EE55,
                        features::kuudra::waypoints_data::PearlArcKind::DoubleHigh => 0xEEFF_55FF,
                    }
                };
                let half = 0.14;
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [
                            m.render_pos[0] - half,
                            m.render_pos[1] - half,
                            m.render_pos[2] - half,
                        ],
                        [
                            m.render_pos[0] + half,
                            m.render_pos[1] + half,
                            m.render_pos[2] + half,
                        ],
                    ),
                    col,
                    BoxStyle::FilledOutline,
                    WorldDepth::ThroughWalls,
                );
                let label_text = if let Some(t) = m.timer_text.as_deref() {
                    format!("{} {t}", m.label)
                } else {
                    m.label.clone()
                };
                let _ = render3d::draw_world_text(
                    event.draw,
                    [m.render_pos[0], m.render_pos[1] + 0.35, m.render_pos[2]],
                    label_text,
                    col,
                    1.0,
                    WorldDepth::ThroughWalls,
                );
                if m.pile_id.is_some() {
                    let _ = render3d::draw_styled_box(
                        event.draw,
                        Aabb::new(
                            [m.target[0] - 0.5, m.target[1] - 1.0, m.target[2] - 0.5],
                            [m.target[0] + 0.5, m.target[1], m.target[2] + 0.5],
                        ),
                        col,
                        BoxStyle::Outline,
                        WorldDepth::ThroughWalls,
                    );
                }
                if draw_lines {
                    let _ = render3d::draw_line_strip(
                        event.draw,
                        &[eye, m.render_pos],
                        (col & 0x00FF_FFFF) | 0x5500_0000,
                        1.5,
                        depth,
                    );
                }
            }
            for blk in stand_blocks {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::from_block(blk),
                    0xCC55_FFFF,
                    BoxStyle::Outline,
                    WorldDepth::ThroughWalls,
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
        }
        if let Some((piles, elle, depth)) = build_draw {
            for (pos, label, col) in piles {
                let _ = render3d::draw_beacon_beam(
                    event.draw,
                    [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32],
                    25,
                    (col & 0x00FF_FFFF) | 0x8800_0000,
                    depth,
                );
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::new(
                        [pos[0] - 0.5, pos[1], pos[2] - 0.5],
                        [pos[0] + 0.5, pos[1] + 1.0, pos[2] + 0.5],
                    ),
                    (col & 0x00FF_FFFF) | 0xCC00_0000,
                    BoxStyle::FilledOutline,
                    depth,
                );
                let _ = render3d::draw_world_text(
                    event.draw,
                    [pos[0], pos[1] + 1.8, pos[2]],
                    label,
                    col,
                    1.2,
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
                supply_target_depth,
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
                supply_target_depth,
            );
            let _ = render3d::draw_world_text(
                event.draw,
                [pos[0], pos[1] + 1.0, pos[2]],
                label,
                0xFFFF_55FF,
                1.2,
                supply_target_depth,
            );
        }
        if let Some((wps, show_beam, show_dist, depth)) = chat_waypoints_draw {
            for wp in wps {
                let _ = render3d::draw_styled_box(
                    event.draw,
                    Aabb::from_block(wp.pos),
                    wp.color,
                    BoxStyle::FilledOutline,
                    depth,
                );
                if show_beam {
                    let _ = render3d::draw_beacon_beam(
                        event.draw,
                        wp.pos,
                        256,
                        render3d::multiply_alpha(wp.color, 0.7),
                        depth,
                    );
                }
                let center = [
                    f64::from(wp.pos[0]) + 0.5,
                    f64::from(wp.pos[1]) + 1.8,
                    f64::from(wp.pos[2]) + 0.5,
                ];
                let text = if show_dist {
                    let dx = center[0] - cam.position[0];
                    let dy = center[1] - cam.position[1];
                    let dz = center[2] - cam.position[2];
                    let d = (dx * dx + dy * dy + dz * dz).sqrt();
                    format!("{} ({d:.0}m)", wp.label)
                } else {
                    wp.label
                };
                let _ = render3d::draw_world_text(event.draw, center, text, wp.color, 1.2, depth);
            }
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
            || host.current_screen().is_some()
            || !host.playing()
        {
            return;
        }
        let shortcut_cmd = {
            let mut st = self.lock_state();
            if st.config.module_enabled("key_shortcuts", false) {
                st.key_shortcuts.trigger_for_key(event.key, host.millis())
            } else {
                None
            }
        };
        if let Some(cmd) = shortcut_cmd {
            let _ = host.send_chat(&cmd);
        }
        if host.key_mapping_matches(MOD_ID, KEY_OPEN_GUI, event.key, event.modifiers) {
            self.trigger_open_gui(host);
            return;
        }

        if host.key_mapping_matches(MOD_ID, KEY_SEND_COORDS, event.key, event.modifiers) {
            self.trigger_send_coords(host);
            return;
        }

        if host.key_mapping_matches(MOD_ID, KEY_PCMD_RUN, event.key, event.modifiers) {
            self.trigger_pcmd_run(host);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let keybind_updates = {
            let mut st = self.lock_state();
            if !st.config_loaded || !st.pack_disabler.loaded {
                st.ensure_loaded(host.config_files());
            }
            if st.pending_keybind_updates.is_empty() {
                Vec::new()
            } else {
                std::mem::take(&mut st.pending_keybind_updates)
            }
        };
        for (mapping_id, key) in keybind_updates {
            let horizon_key = if is_unbound_key(&key) {
                "key.keyboard.unknown"
            } else {
                key.as_str()
            };
            let _ = host.set_keybind(MOD_ID, mapping_id, horizon_key, 0);
        }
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

        let (
            armor_en,
            p5_en,
            rem_en,
            hit_en,
            sup_en,
            build_en,
            pearls_en,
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
                st.config.module_enabled("kuudra_pearls", false),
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

        let player_pos = if playing && (p5_en || rem_en || hit_en || sup_en || build_en || pearls_en || qol_en) {
            host.local_player().and_then(|p| p.entity().position(host))
        } else {
            None
        };
        let self_name = if playing && (p5_en || sup_en || pearls_en || build_en) {
            host.local_player().and_then(|p| p.entity().name(host))
        } else {
            None
        };
        let kuudra_scan = if playing && in_kuudra_area && (p5_en || rem_en || hit_en || sup_en || pearls_en || build_en || qol_en) {
            player_pos.map(|pp| scan_kuudra_world(host, pp))
        } else {
            None
        };
        let live_supply_titles = if playing
            && (sup_en || pearls_en)
            && in_kuudra_area
            && kuudra_phase == features::kuudra::state::KuudraPhase::Supplies
        {
            host.client_session().client_titles().map(|t| {
                let title = t.title.as_ref().and_then(|tx| host.text_string(tx).ok());
                let subtitle = t.subtitle.as_ref().and_then(|tx| host.text_string(tx).ok());
                (title, subtitle)
            })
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
        let (rag_actions, pcmd_send, hit_actions, danger_sound, pling_alert, close_server_screen, shop_click_slot, loadout_click_slot, fb_sync) = {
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
            let in_world = host.client_session().client_level().is_some();
            self.kuudra_qol_in_kuudra
                .store(qol_active, Ordering::Release);
            self.protect_item_en.store(
                in_world && st.config.module_enabled("protect_item", false),
                Ordering::Release,
            );
            self.slot_locking_en.store(
                in_world && st.config.module_enabled("slot_locking", false),
                Ordering::Release,
            );
            let hide_eff_en = st.config.module_enabled("hide_effects", false);
            self.hide_inv_effects.store(
                hide_eff_en && st.config.setting_bool("hide_effects", "hide_inventory", true),
                Ordering::Release,
            );
            self.hide_hud_effects.store(
                hide_eff_en && st.config.setting_bool("hide_effects", "hide_hud", true),
                Ordering::Release,
            );
            let fb_en = st.config.module_enabled("full_bright", false);
            let fb_max_b = st.config.setting_bool("full_bright", "max_brightness", true);
            self.full_bright_no_flicker.store(
                fb_en && st.config.setting_bool("full_bright", "no_nv_flicker", true),
                Ordering::Release,
            );
            let fb_sync = if fb_en {
                if st.applied_fullbright != Some(fb_max_b) {
                    st.applied_fullbright = Some(fb_max_b);
                    Some((true, fb_max_b))
                } else {
                    None
                }
            } else if st.applied_fullbright.take().is_some() {
                Some((false, false))
            } else {
                None
            };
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
            let hide_qol_stands =
                qol_active && st.config.setting_bool("kuudra_qol", "hide_armor_stands", false);
            self.kuudra_qol_hide_stands
                .store(hide_qol_stands, Ordering::Release);
            let hide_sup_stands = in_kuudra_area
                && sup_en
                && st
                    .config
                    .setting_bool("kuudra_supplies", "hide_supply_stands", true);
            self.kuudra_hide_supply_stands
                .store(hide_sup_stands, Ordering::Release);
            if let Some(scan) = &kuudra_scan {
                let mut hset = self
                    .kuudra_hidden_supply_stand_ids
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                hset.clear();
                if hide_sup_stands {
                    hset.extend(scan.hidden_supply_stand_ids.iter().copied());
                }
                let mut uset = self
                    .kuudra_useless_stand_ids
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                uset.clear();
                if hide_qol_stands {
                    uset.extend(scan.useless_stand_ids.iter().copied());
                }
            } else if !in_kuudra_area || (!sup_en && !qol_en) {
                self.kuudra_hidden_supply_stand_ids
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clear();
                self.kuudra_useless_stand_ids
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clear();
            }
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
            let loadout_click_slot = st.pending_loadout_click_slot.take();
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
                if st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Build {
                    st.kuudra_build
                        .update_live_piles(scan.build_piles.clone(), now_ms);
                }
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
            let mut second_supply_sound = false;
            if (sup_en || pearls_en)
                && in_kuudra_area
                && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Supplies
            {
                let cur_title_seq = self.title_packet_seq.load(Ordering::Acquire);
                let cur_clear_seq = self.title_clear_seq.load(Ordering::Acquire);
                let (live_title, live_subtitle) = live_supply_titles
                    .unwrap_or((None, None));
                let tier = st.kuudra_run.tier;
                let mut live_supply_pct = None;
                if live_title.is_none() && live_subtitle.is_none() {
                    st.last_title_clear_seq = cur_clear_seq;
                    st.last_title_packet_seq = cur_title_seq;
                    if st.last_title_text.is_some() || st.last_subtitle_text.is_some() {
                        st.last_title_text = None;
                        st.last_subtitle_text = None;
                        st.kuudra_supplies.clear_pickup();
                        st.kuudra_pearls.clear_pickup();
                    }
                } else if cur_clear_seq != st.last_title_clear_seq
                    && cur_title_seq == st.last_title_packet_seq
                {
                    st.last_title_clear_seq = cur_clear_seq;
                    st.last_title_text = None;
                    st.last_subtitle_text = None;
                    st.kuudra_supplies.clear_pickup();
                    st.kuudra_pearls.clear_pickup();
                } else {
                    st.last_title_clear_seq = cur_clear_seq;
                    live_supply_pct = supplies::parse_supply_progress_titles(
                        live_title.as_deref(),
                        live_subtitle.as_deref(),
                    );
                    if cur_title_seq != st.last_title_packet_seq
                        || live_title != st.last_title_text
                        || live_subtitle != st.last_subtitle_text
                    {
                        st.last_title_packet_seq = cur_title_seq;
                        st.last_title_text = live_title.clone();
                        st.last_subtitle_text = live_subtitle.clone();
                        if let Some(pct) = live_supply_pct {
                            st.kuudra_supplies.on_title_progress(pct, tier, now_ms);
                            if pct < 100 {
                                st.kuudra_pearls.on_pickup_progress(pct, tier, now_ms);
                            } else {
                                st.kuudra_pearls.clear_pickup();
                            }
                        } else {
                            st.kuudra_supplies.clear_pickup();
                            st.kuudra_pearls.clear_pickup();
                        }
                    }
                }
                if let (Some(scan), Some(pp)) = (&kuudra_scan, player_pos) {
                    let drop_offs = st.kuudra_waypoints.drop_off_piles;
                    st.kuudra_supplies.on_entities(
                        scan.crates.clone(),
                        &scan.crate_zombies,
                        &scan.supply_stands,
                        scan.giants.clone(),
                        &scan.completed_pile_stands,
                        &drop_offs,
                        scan.tentacles.clone(),
                        pp,
                        now_ms,
                    );
                    let mut scfg = st.supplies_cfg();
                    let alert_en = scfg.second_supply_alert;
                    if !sup_en {
                        scfg.no_pre_chat = false;
                        scfg.second_supply_chat = false;
                        scfg.custom_recovery_enabled = false;
                    }
                    let rem_second_en = st.config.module_enabled("kuudra_reminders", false)
                        && st
                            .config
                            .setting_bool("kuudra_reminders", "second_supply_line", true);
                    let RuntimeState {
                        kuudra_supplies,
                        kuudra_run,
                        reminders,
                        ..
                    } = &mut *st;
                    kuudra_supplies.detect_and_check_no_pre(
                        pp,
                        now_ms,
                        &scfg,
                        &mut kuudra_run.outbox,
                        false,
                    );
                    if kuudra_supplies.evaluate_second_supply_alert(now_ms, alert_en) {
                        second_supply_sound = true;
                    }
                    if let Some(mid) = kuudra_supplies.missing_pre_id
                        && let Some(pile) = pile_from_no_pre_id(mid)
                    {
                        reminders.sync_external_missing_pile(
                            kuudra_supplies.detected_pre,
                            pile,
                            now_ms,
                            rem_second_en,
                        );
                    }
                }
                let hide_supply_title = sup_en
                    && st
                        .config
                        .hud_pos(KUUDRA_PICKUP_BAR_HUD.id, KUUDRA_PICKUP_BAR_HUD.default_pos)
                        .enabled
                    && (live_supply_pct.is_some()
                        || st.kuudra_supplies.smooth_pickup_ratio(now_ms).is_some());
                self.kuudra_supplies_hide_title
                    .store(hide_supply_title, Ordering::Release);
            } else {
                self.kuudra_supplies_hide_title
                    .store(false, Ordering::Release);
            }
            if pearls_en && in_kuudra_area {
                let tps = st.server_metrics.average_tps();
                st.kuudra_pearls.update_tps(tps);
                if use_item_fired
                    && host
                        .local_held_stack(Hand::Main)
                        .is_some_and(|s| s.item().id(host) == "minecraft:ender_pearl")
                    && st
                        .config
                        .setting_bool("kuudra_pearls", "double_pearl", true)
                {
                    st.kuudra_pearls.on_pearl_thrown(now_ms);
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
            let pearl_ready_sound = self.pending_pearl_ready_sound.swap(false, Ordering::AcqRel);
            let pling_alert = second_supply_sound || pearl_ready_sound;

            (rag_actions, pcmd_send, hit_actions, danger_sound, pling_alert, close_server_screen, shop_click_slot, loadout_click_slot, fb_sync)
        };

        let (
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

        let any_p4 = nav_en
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

        if self.water_refresh_pending.swap(false, Ordering::AcqRel) {
            host.refresh_biome_colors();
        }
        if self.lava_refresh_pending.swap(false, Ordering::AcqRel) {
            host.refresh_render_visibility();
        }
        let local_id = if playing {
            host.local_player().map_or(0, |p| p.entity().id())
        } else {
            0
        };
        let (water_changed, lava_vis_changed) = {
            let mut st = self.lock_state();
            self.sync_section11_caches_from_state(&mut st, local_id, true)
        };
        if water_changed {
            host.refresh_biome_colors();
        }
        if lava_vis_changed {
            host.refresh_render_visibility();
        }

        if playing && !host.is_paused() {
            let peach_params = {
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
                peach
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
        }

        if playing {
            let sound_logs: Vec<String> = {
                let mut q = self
                    .sound_log_queue
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if q.is_empty() {
                    Vec::new()
                } else {
                    std::mem::take(&mut *q)
                }
            };
            for line in sound_logs {
                let _ = host.chat_line(Text::literal(line));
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
        if pling_alert {
            let _ = host.play_local_sound(
                &SoundPlay::ui("minecraft:block.note_block.pling").with_pitch(1.5),
                0,
            );
        }
        if let Some(cmd) = pcmd_send {
            let _ = host.send_chat(&cmd);
        }
        if close_server_screen {
            let _ = host.close_screen();
        }
        if let Some((enable, max_b)) = fb_sync {
            if enable {
                let (need_fb, need_b) = {
                    let st = self.lock_state();
                    (st.saved_fullbright.is_none(), st.saved_brightness.is_none())
                };
                if need_fb || need_b {
                    let cur_fb = host.fullbright();
                    let cur_b = host.graphics_options().brightness;
                    let mut st = self.lock_state();
                    if st.saved_fullbright.is_none() {
                        st.saved_fullbright = Some(cur_fb);
                    }
                    if st.saved_brightness.is_none() {
                        st.saved_brightness = Some(cur_b);
                    }
                }
                let _ = host.set_fullbright(true);
                if max_b {
                    let _ = host.set_client_option(
                        ClientOption::Brightness,
                        ClientOptionValue::Float(1.0),
                    );
                } else if let Some(prev_b) = self.lock_state().saved_brightness {
                    let _ = host.set_client_option(
                        ClientOption::Brightness,
                        ClientOptionValue::Float(f64::from(prev_b)),
                    );
                }
            } else {
                let (prev_fb, prev_b) = {
                    let mut st = self.lock_state();
                    (st.saved_fullbright.take(), st.saved_brightness.take())
                };
                if let Some(fb) = prev_fb {
                    let _ = host.set_fullbright(fb);
                }
                if let Some(b) = prev_b {
                    let _ = host.set_client_option(
                        ClientOption::Brightness,
                        ClientOptionValue::Float(f64::from(b)),
                    );
                }
            }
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
        if let Some(slot_idx) = loadout_click_slot
            && host
                .screen_title()
                .is_some_and(|t| loadout_keybinds::is_loadout_screen_title(&t))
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
        if host.client_session().client_level().is_some()
            && let Some(msg) = self.lock_state().pending_slot_lock_msg.take()
        {
            let _ = host.chat_line(Text::literal(msg));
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
            let files = host.config_files();
            let worn_keys = if target == ActiveScreen::DyePreview {
                Some(read_worn_dye_keys(host))
            } else {
                None
            };
            {
                let mut st = self.lock_state();
                st.ensure_loaded(files);
                if target == ActiveScreen::ClickGui {
                    st.sync_registered_keybinds_from_host(host);
                }
                if let Some(keys) = worn_keys {
                    st.dye_preview.open_with_worn(keys);
                }
                st.active_screen = target;
                if target == ActiveScreen::DyePreview {
                    sync_dye_preview_live(&st.config, &st.dye_preview, true);
                }
            }
            if host.mod_screen_open(MOD_ID) {
                self.lock_state().pending_open = None;
            } else {
                let mut st = self.lock_state();
                st.active_screen = ActiveScreen::None;
                if target == ActiveScreen::DyePreview {
                    sync_dye_preview_live(&st.config, &st.dye_preview, false);
                }
                st.pending_open = (ticks_left > 1).then_some((target, ticks_left - 1));
            }
        }
    }

    fn render_gui_post(&self, host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let now_ms = host.millis();
        DYE_PREVIEW_NOW_MS.store(now_ms, Ordering::Relaxed);
        let files = host.config_files();
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::HudEditor && host.mod_screen() == Some(MOD_ID) {
            return;
        }
        st.ensure_loaded(files);
        if !self.section11_synced_once.load(Ordering::Acquire) {
            self.sync_section11_and_queue_refresh(&mut st, 0);
        }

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

        let sup_hud_en = st.config.module_enabled("kuudra_supplies", false);
        let pearls_hud_en = st.config.module_enabled("kuudra_pearls", false);
        let in_kuudra_hud = st.location.is_current_area(&[Island::Kuudra]);
        let mut drew_second_supply_alert = false;
        if (sup_hud_en || pearls_hud_en)
            && in_kuudra_hud
            && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Supplies
            && st
                .config
                .setting_bool("kuudra_supplies", "second_supply_alert", true)
            && let Some((t, s, col)) = st.kuudra_supplies.active_second_supply_callout(now_ms)
        {
            hud::render_callout_hud(
                event.draw,
                &KUUDRA_SUPPLY_ALERT_HUD,
                &st.config,
                t,
                s,
                col,
            );
            drew_second_supply_alert = true;
        }

        if sup_hud_en && in_kuudra_hud {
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
                let mut lines: Vec<String> = Vec::new();
                if let Some(dest) = st.kuudra_supplies.second_supply_dest {
                    lines.push(format!("2nd: GO {dest}"));
                }
                lines.extend(
                    ranked
                        .iter()
                        .take(3)
                        .enumerate()
                        .map(|(rank, (_, d))| format!("#{} Crate ({d:.0}m)", rank + 1)),
                );
                if !lines.is_empty() {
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
            if let Some((ratio, exact_pct)) = st.kuudra_supplies.smooth_pickup_ratio(now_ms) {
                let smooth = st
                    .config
                    .setting_bool("kuudra_supplies", "smooth_pickup", true);
                let disp_ratio = if smooth {
                    ratio
                } else {
                    (exact_pct as f32 / 100.0).clamp(0.0, 1.0)
                };
                let disp_pct = if smooth {
                    (disp_ratio * 100.0).round() as u32
                } else {
                    exact_pct
                };
                let filled = (disp_ratio * 20.0).round() as usize;
                let bar_color = if disp_ratio < 0.30 {
                    0xFFFF_5555
                } else if disp_ratio < 0.65 {
                    0xFFFF_AA00
                } else {
                    0xFF55_FF55
                };
                let bar = format!(
                    "Pickup [{}{}] {disp_pct}%",
                    "█".repeat(filled.min(20)),
                    "░".repeat(20usize.saturating_sub(filled))
                );
                hud::render_lines_hud(
                    event.draw,
                    &KUUDRA_PICKUP_BAR_HUD,
                    &st.config,
                    &[bar],
                    Some(0x8810_1216),
                    bar_color,
                );
            }
            if !drew_second_supply_alert {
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
        }

        if pearls_hud_en
            && in_kuudra_hud
            && st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Supplies
        {
            let lines = st
                .kuudra_pearls
                .hud_lines(&st.kuudra_pearl_markers, now_ms);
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
            if st.kuudra_run.phase == features::kuudra::state::KuudraPhase::Build
                && st.config.setting_bool("kuudra_build", "build_hud", true)
            {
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

        if self.etherwarp_active.load(Ordering::Acquire) {
            let ew_cfg = *self
                .etherwarp_cfg
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if ew_cfg.hud_dot
                && let Some(hit) = *self
                    .etherwarp_frame_hit
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                && (hit.valid || ew_cfg.show_fail)
                && let Some(ndc) = host.project([
                    f64::from(hit.pos[0]) + 0.5,
                    f64::from(hit.pos[1]) + 0.5,
                    f64::from(hit.pos[2]) + 0.5,
                ])
            {
                let [w, h] = event.draw.size();
                let sx = (ndc[0] + 1.0) * 0.5 * w;
                let sy = (1.0 - ndc[1]) * 0.5 * h;
                let sz = ew_cfg.dot_size.clamp(2.0, 12.0) as f32;
                let rgb = if hit.valid {
                    etherwarp_aim::resolve_valid_rgb(ew_cfg.valid_color, now_ms as i64)
                } else {
                    etherwarp_aim::resolve_invalid_rgb(ew_cfg.invalid_color)
                };
                event
                    .draw
                    .fill([sx - sz * 0.5, sy - sz * 0.5, sz, sz], 0xFF00_0000 | rgb);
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

        let ro_cfg = if st.config.module_enabled("rarity_outline", false)
            && st.config.setting_bool("rarity_outline", "show_hotbar", true)
        {
            Some((
                st.config
                    .setting_number("rarity_outline", "outline_alpha", 0.0, 1.0, 0.95)
                    as f32,
                st.config
                    .setting_number("rarity_outline", "fill_alpha", 0.0, 1.0, 0.25)
                    as f32,
                st.config
                    .setting_number("rarity_outline", "outline_thickness", 1.0, 2.0, 1.0)
                    as f32,
            ))
        } else {
            None
        };
        drop(st);
        if let Some((oa, fa, th)) = ro_cfg
            && let Some(inv) = host.local_inventory()
        {
            let [gw, gh] = event.draw.size();
            let hx = (gw - 182.0) * 0.5;
            let hy = gh - 22.0;
            for (slot, stack_opt) in inv.iter().take(9).enumerate() {
                if let Some(stack) = stack_opt {
                    let lore = item_lore_plain(stack, host);
                    if let Some(rarity) = rarity_outline::parse_rarity_from_lore(&lore) {
                        draw_rarity_slot(
                            event.draw,
                            [hx + 3.0 + slot as f32 * 20.0, hy + 3.0, 16.0, 16.0],
                            rarity,
                            oa,
                            fa,
                            th,
                        );
                    }
                }
            }
        }
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let (sack_en, sack_tip, list_en, qual_on, dye_on, pet_on, prot_badge) = {
            let st = self.lock_state();
            let s_en = st.config.module_enabled("sack_value", false);
            let l_en = st.config.module_enabled("item_list", false);
            let p_badge = st.config.module_enabled("protect_item", false)
                && st.config.setting_bool("protect_item", "tooltip_badge", true)
                && is_stack_protected(&st, event.stack);
            if !s_en && !l_en && !p_badge {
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
                p_badge,
            )
        };
        if prot_badge {
            event
                .lines
                .push((legacy_to_text("§6[Protected]"), 0xFFFF_AA00));
        }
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
        if host.mod_screen().is_some() {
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

    fn screen_render_foreground(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenRenderForegroundEvent<'_>,
    ) {
        if host.mod_screen() == Some(MOD_ID) {
            return;
        }
        let (
            ro_on,
            ro_oa,
            ro_fa,
            ro_th,
            lk_labels,
            lock_en,
            protect_badge,
            croesus_best,
            pf_shitters,
        ) = {
            let st = self.lock_state();
            let ro = st.config.module_enabled("rarity_outline", false)
                && st.config.setting_bool("rarity_outline", "show_containers", true);
            let lk = st.config.module_enabled("loadout_keybinds", false)
                && st.config.setting_bool("loadout_keybinds", "show_labels", true);
            let lock = st.config.module_enabled("slot_locking", false);
            let prot = st.config.module_enabled("protect_item", false)
                && st.config.setting_bool("protect_item", "slot_badge", true)
                && (!st.protect_item.uuids.is_empty() || !st.protect_item.ids.is_empty());
            let croesus_best = if st.config.module_enabled("croesus_profit", false)
                && st.config.setting_bool("croesus_profit", "highlight_best", true)
            {
                st.croesus.best_slot
            } else {
                None
            };
            let pf_sh = st.config.module_enabled("kuudra_qol", false)
                && !st.kuudra_shitter.entries.is_empty();
            (
                ro,
                st.config
                    .setting_number("rarity_outline", "outline_alpha", 0.0, 1.0, 0.95)
                    as f32,
                st.config
                    .setting_number("rarity_outline", "fill_alpha", 0.0, 1.0, 0.25)
                    as f32,
                st.config
                    .setting_number("rarity_outline", "outline_thickness", 1.0, 2.0, 1.0)
                    as f32,
                lk,
                lock,
                prot,
                croesus_best,
                pf_sh,
            )
        };
        if !ro_on
            && !lk_labels
            && !lock_en
            && !protect_badge
            && croesus_best.is_none()
            && !pf_shitters
        {
            return;
        }
        let Some(menu) = host.screen_menu() else {
            return;
        };
        let Some(boxes) = menu.slot_boxes(host) else {
            return;
        };
        let title_opt = if lk_labels || croesus_best.is_some() || pf_shitters {
            host.screen_title()
        } else {
            None
        };
        if ro_on {
            for (idx, box_opt) in boxes.iter().enumerate() {
                if let Some(rect) = *box_opt
                    && let Some(Some(stack)) = menu.slot(host, idx)
                {
                    let lore = item_lore_plain(&stack, host);
                    if let Some(rarity) = rarity_outline::parse_rarity_from_lore(&lore) {
                        draw_rarity_slot(event.draw, rect, rarity, ro_oa, ro_fa, ro_th);
                    }
                }
            }
        }
        if let Some((best_idx, profit)) = croesus_best
            && title_opt.as_deref().is_some_and(|t| {
                is_croesus_run_title(t) || is_dungeon_chest_title(t) || is_kuudra_chest_title(t)
            })
            && let Some(Some(rect)) = boxes.get(best_idx)
        {
            let col = if profit >= 0.0 {
                0x883C_DC6E
            } else {
                0x77E6_4646
            };
            event.draw.fill(*rect, col);
        }
        if pf_shitters
            && title_opt.as_deref().is_some_and(|t| t.contains("Party Finder"))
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
        if lock_en && let Some(kinds) = menu.slot_kinds(host) {
            let mut player_rects: [Option<[f32; 4]>; 36] = [None; 36];
            for (idx, kind) in kinds.iter().enumerate() {
                if let MenuSlotKind::Player(pslot) = kind
                    && (*pslot as usize) < 36
                {
                    player_rects[*pslot as usize] = boxes.get(idx).copied().flatten();
                }
            }
            let hovered_pslot = menu.hovered_slot(host).and_then(|idx| match kinds.get(idx) {
                Some(MenuSlotKind::Player(pslot)) if *pslot <= 35 => Some(*pslot),
                _ => None,
            });
            let (show_lock, show_lines, bind_en, drag_origin, bind_held, locked_mask, partner) = {
                let st = self.lock_state();
                let mut mask = [false; 36];
                for &s in &st.slot_locking.locked_slots {
                    if (s as usize) < 36 {
                        mask[s as usize] = true;
                    }
                }
                let sl = st.config.setting_bool("slot_locking", "show_lock_overlay", true);
                let sb = st.config.setting_bool("slot_locking", "show_bind_lines", true);
                let eb = st.config.setting_bool("slot_locking", "enable_binding", true);
                let partner = hovered_pslot.and_then(|h| st.slot_locking.bound_partner(h));
                (
                    sl,
                    sb,
                    eb,
                    st.slot_locking.drag_origin,
                    st.slot_locking.bind_key_held,
                    mask,
                    partner,
                )
            };
            if show_lock {
                for (pslot, rect_opt) in player_rects.iter().enumerate() {
                    if locked_mask[pslot]
                        && let Some([x, y, _, _]) = rect_opt
                    {
                        event
                            .draw
                            .text_scaled("L", [x + 1.5, y + 1.0], 0xFFFF_CC33, true, 0.55);
                    }
                }
            }
            if show_lines && bind_en {
                let mouse = event.screen.mouse;
                if bind_held
                    && let Some(origin) = drag_origin
                    && let Some([x1, y1, w1, h1]) = player_rects.get(origin as usize).copied().flatten()
                {
                    let p1 = [x1 + w1 * 0.5, y1 + h1 * 0.5];
                    let p2 = hovered_pslot
                        .and_then(|h| player_rects.get(h as usize).copied().flatten())
                        .map(|[x, y, w, h]| [x + w * 0.5, y + h * 0.5])
                        .unwrap_or(mouse);
                    for dot in slot_locking::line_points_2d(p1, p2) {
                        event.draw.fill(dot, 0xCC00_E5FF);
                    }
                } else if let Some(h) = hovered_pslot
                    && let Some(p) = partner
                    && let (Some([x1, y1, w1, h1]), Some([x2, y2, w2, h2])) = (
                        player_rects.get(h as usize).copied().flatten(),
                        player_rects.get(p as usize).copied().flatten(),
                    )
                {
                    let p1 = [x1 + w1 * 0.5, y1 + h1 * 0.5];
                    let p2 = [x2 + w2 * 0.5, y2 + h2 * 0.5];
                    for dot in slot_locking::line_points_2d(p1, p2) {
                        event.draw.fill(dot, 0xEE00_E5FF);
                    }
                }
            }
        }
        if protect_badge {
            let st = self.lock_state();
            let pw = event.draw.text_width("P") * 0.55;
            for (idx, box_opt) in boxes.iter().enumerate() {
                if let Some([x, y, w, _]) = *box_opt
                    && let Some(Some(stack)) = menu.slot(host, idx)
                    && is_stack_protected(&st, &stack)
                {
                    event.draw.text_scaled(
                        "P",
                        [x + w - pw - 1.0, y + 1.0],
                        0xFF55_FF55,
                        true,
                        0.55,
                    );
                }
            }
        }
        if lk_labels
            && title_opt
                .as_deref()
                .is_some_and(loadout_keybinds::is_loadout_screen_title)
        {
            let slots = collect_container_slots(host, &menu);
            let cfg = self.lock_state().loadout_keybinds.config.clone();
            let mut badges: Vec<(usize, String)> = Vec::new();
            for (idx, key) in cfg.slots.iter().enumerate() {
                let badge = loadout_keybinds::short_key_badge(key);
                if !badge.is_empty()
                    && let Some(slot_idx) =
                        loadout_keybinds::resolve_action_slot(LoadoutAction::Slot(idx), &slots)
                {
                    badges.push((slot_idx, badge));
                }
            }
            let prev_badge = loadout_keybinds::short_key_badge(&cfg.previous_page);
            if !prev_badge.is_empty()
                && let Some(slot_idx) =
                    loadout_keybinds::resolve_action_slot(LoadoutAction::PreviousPage, &slots)
            {
                badges.push((slot_idx, prev_badge));
            }
            let next_badge = loadout_keybinds::short_key_badge(&cfg.next_page);
            if !next_badge.is_empty()
                && let Some(slot_idx) =
                    loadout_keybinds::resolve_action_slot(LoadoutAction::NextPage, &slots)
            {
                badges.push((slot_idx, next_badge));
            }
            for (slot_idx, badge) in badges {
                if let Some(Some(rect)) = boxes.get(slot_idx) {
                    event.draw.text_scaled(
                        &badge,
                        [rect[0] + 1.0, rect[1] + 1.0],
                        0xFFFF_FF55,
                        true,
                        0.75,
                    );
                }
            }
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            let now_ms = host.millis();
            DYE_PREVIEW_NOW_MS.store(now_ms, Ordering::Relaxed);
            if event.screen.id == "chat" {
                let banner = {
                    let st = self.lock_state();
                    if st.config.module_enabled("copy_chat", false)
                        && st.config.setting_bool("copy_chat", "show_feedback", true)
                    {
                        st.copy_chat
                            .active_banner(now_ms)
                            .map(str::to_owned)
                    } else {
                        None
                    }
                };
                if let Some(preview) = banner {
                    let msg = format!("Copied: {preview}");
                    let tw = event.draw.text_width(&msg);
                    let y = (event.screen.rect[3] - 32.0).max(4.0);
                    event.draw.fill([4.0, y - 2.0, tw + 8.0, 12.0], 0xCC11_131D);
                    event.draw.text(&msg, [8.0, y], 0xFF55_FF55, true);
                }
            }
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

            if list_en && event.screen.id == "inventory" && host.screen_menu().is_some() {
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
                let is_inv = (event.screen.menu.is_none() && title_opt.is_none())
                    || title_opt.as_deref().is_some_and(|t| {
                        t.eq_ignore_ascii_case("Crafting") || t.eq_ignore_ascii_case("Inventory")
                    });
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

            let Some(title) = title_opt else {
                let mut st = self.lock_state();
                st.magical_power.on_screen_closed();
                st.timecharm.last_panel_rect = None;
                return;
            };

            if qol_en {
                let (in_kuudra, auto_close, cleaner) = {
                    let st = self.lock_state();
                    (
                        st.location.is_current_area(&[Island::Kuudra]),
                        st.config
                            .setting_bool("kuudra_qol", "cannon_auto_close", false),
                        st.config.setting_bool("kuudra_qol", "shop_cleaner", true),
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
            }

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
                ui::render_click_gui(
                    event.draw,
                    &st.config,
                    &st.loadout_keybinds,
                    &st.key_shortcuts,
                    &st.click_gui,
                    event.screen.mouse,
                );
            }
            ActiveScreen::HudEditor => {
                st.last_hud_text_widths.clear();
                for spec in ALL_HUDS {
                    st.last_hud_text_widths
                        .push(hud::max_preview_width(event.draw, spec.preview_text));
                }
                hud::render_hud_editor(
                    event.draw,
                    &st.config,
                    &st.hud_editor,
                    event.screen.mouse,
                    host.millis(),
                );
            }
            ActiveScreen::DyePreview => {
                let screen = event.draw.size();
                let layout = DyePreviewState::panel_layout(screen);
                let accent = ui::accent_color(&st.config);
                let mouse = event.screen.mouse;
                let now_ms = host.millis();
                DYE_PREVIEW_NOW_MS.store(now_ms, Ordering::Relaxed);
                event.draw.fill([0.0, 0.0, screen[0], screen[1]], 0x7700_0000);
                event.draw.fill(layout.panel, 0xEE14_1622);
                event.draw.fill(layout.left_panel, 0xFF19_1B26);
                event.draw.text(
                    "Dye Preview",
                    [layout.panel[0] + 10.0, layout.panel[1] + 9.0],
                    accent,
                    true,
                );
                let close_hover = hud::point_in_rect(mouse, layout.close_btn);
                event.draw.fill(
                    layout.close_btn,
                    if close_hover { 0xFFDC_2626 } else { 0xFF26_2A3B },
                );
                event.draw.text(
                    "X",
                    [layout.close_btn[0] + 6.0, layout.close_btn[1] + 4.0],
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
                for (i, eq_slot) in eq_slots.iter().enumerate() {
                    let tab = DyePreviewState::slot_tab_rect(&layout, i);
                    let active = st.dye_preview.apply_all || st.dye_preview.selected_slot == i;
                    event
                        .draw
                        .fill(tab, if active { accent } else { 0xFF2F_3447 });
                    event.draw.fill(
                        [tab[0] + 1.0, tab[1] + 1.0, tab[2] - 2.0, tab[3] - 2.0],
                        0xFF24_2738,
                    );
                    if let Some(stack) = host.local_equipment(*eq_slot) {
                        let _ = event
                            .draw
                            .item_stack(&stack, [tab[0] + 2.0, tab[1] + 2.0], 16.0);
                    }
                }

                let pb = layout.player_box;
                event.draw.fill(
                    [pb[0], pb[1], (pb[2] - pb[0]).max(1.0), (pb[3] - pb[1]).max(1.0)],
                    0xFF10_121A,
                );
                if let Some(player) = host.local_player() {
                    let view = GuiEntityView::new(pb, 36.0, 0.0625, GuiEntityLook::At(mouse));
                    let _ = event.draw.entity(&GuiEntity::existing(player.entity()), view);
                }

                let info_y = pb[3] + 6.0;
                let slot_label = if st.dye_preview.apply_all {
                    "Full Set"
                } else {
                    slot_names[st.dye_preview.selected_slot.min(3)]
                };
                event.draw.text_scaled(
                    slot_label,
                    [layout.left_panel[0] + 6.0, info_y],
                    0xFFA6_ACCD,
                    true,
                    0.85,
                );
                let picked_id = st.dye_preview.preview_picks[st.dye_preview.selected_slot].as_deref();
                let picked_entry = picked_id.and_then(|id| st.dye_preview.dye_by_id(id));
                let picked_name = picked_entry.map(|d| d.name.as_str()).unwrap_or("Own look");
                event.draw.text_scaled(
                    picked_name,
                    [layout.left_panel[0] + 6.0, info_y + 11.0],
                    0xFFFF_FFFF,
                    true,
                    0.8,
                );
                if let Some(entry) = picked_entry {
                    let hex = format!("#{:06X}", entry.color_at(now_ms) & 0x00FF_FFFF);
                    event.draw.text_scaled(
                        &hex,
                        [layout.left_panel[0] + 6.0, info_y + 21.0],
                        0xFF8C_92AB,
                        false,
                        0.78,
                    );
                }

                let all_hover = hud::point_in_rect(mouse, layout.apply_all_btn);
                event.draw.fill(
                    layout.apply_all_btn,
                    if st.dye_preview.apply_all {
                        accent
                    } else if all_hover {
                        0xFF33_384F
                    } else {
                        0xFF26_2A3B
                    },
                );
                let all_lbl = if st.dye_preview.apply_all {
                    "Applying: Full Set"
                } else {
                    "Apply to Full Set"
                };
                event.draw.text_scaled(
                    all_lbl,
                    [layout.apply_all_btn[0] + 6.0, layout.apply_all_btn[1] + 4.0],
                    0xFFFF_FFFF,
                    true,
                    0.8,
                );

                let clr_hover = hud::point_in_rect(mouse, layout.clear_btn);
                event.draw.fill(
                    layout.clear_btn,
                    if clr_hover { 0xFF3A_3D52 } else { 0xFF26_2A3B },
                );
                let clr_lbl = if st.dye_preview.apply_all {
                    "Reset Full Set"
                } else {
                    "Reset Slot"
                };
                event.draw.text_scaled(
                    clr_lbl,
                    [layout.clear_btn[0] + 6.0, layout.clear_btn[1] + 4.0],
                    0xFFFF_FFFF,
                    true,
                    0.8,
                );

                event.draw.fill(layout.search_box, 0xFF10_121A);
                event.draw.fill(
                    [
                        layout.search_box[0],
                        layout.search_box[1] + layout.search_box[3] - 1.0,
                        layout.search_box[2],
                        1.0,
                    ],
                    if st.dye_preview.search_focused {
                        accent
                    } else {
                        0xFF3A_3F54
                    },
                );
                let (q_txt, q_col) = if st.dye_preview.search.is_empty() {
                    ("Search dyes... (right-click to clear)", 0xFF7B_8199)
                } else {
                    (st.dye_preview.search.as_str(), 0xFFFF_FFFF)
                };
                event.draw.text_scaled(
                    q_txt,
                    [layout.search_box[0] + 4.0, layout.search_box[1] + 5.0],
                    q_col,
                    false,
                    0.85,
                );

                let cols = ((layout.grid[2] / 92.0).floor() as usize).max(1);
                let col_w = layout.grid[2] / cols as f32;
                let row_h = 22.0;
                let max_rows = ((layout.grid[3] / row_h).floor() as usize).max(1);
                let dyes = st.dye_preview.filtered_dyes();
                if dyes.is_empty() {
                    let msg = if st.dye_preview.dyes.is_empty() {
                        "Loading dyes..."
                    } else {
                        "No dyes match."
                    };
                    event.draw.text_scaled(
                        msg,
                        [layout.grid[0] + 4.0, layout.grid[1] + 6.0],
                        0xFF8C_92AB,
                        true,
                        0.85,
                    );
                }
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
                    let is_sel = picked_id == Some(dye.id.as_str());
                    let cell_rect = [x + 1.0, y + 1.0, col_w - 3.0, row_h - 3.0];
                    let hovered = hud::point_in_rect(mouse, cell_rect);
                    event.draw.fill(
                        cell_rect,
                        if is_sel {
                            accent
                        } else if hovered {
                            0xFF2B_2F45
                        } else {
                            0xFF1F_2232
                        },
                    );
                    event
                        .draw
                        .fill([x + 4.0, y + 4.0, 12.0, 12.0], dye.color_at(now_ms));
                    let short_name = dye.name.strip_suffix(" Dye").unwrap_or(&dye.name);
                    let label = if dye.is_animated() {
                        format!("{short_name} *")
                    } else {
                        short_name.to_owned()
                    };
                    event.draw.text_scaled(
                        &label,
                        [x + 19.0, y + 6.0],
                        0xFFFF_FFFF,
                        true,
                        0.72,
                    );
                }
            }
            ActiveScreen::PackDisabler => {
                let screen = event.draw.size();
                let layout = PackDisablerState::panel_layout(screen);
                let accent = ui::accent_color(&st.config);
                let mouse = event.screen.mouse;
                event.draw.fill([0.0, 0.0, screen[0], screen[1]], 0x7700_0000);
                event.draw.fill(layout.panel, 0xEE14_161F);
                event.draw.fill(layout.header, 0xFF1B_1E2B);
                event.draw.text(
                    "Pack Disabler Editor",
                    [layout.header[0] + 10.0, layout.header[1] + 9.0],
                    accent,
                    true,
                );
                let back_hover = hud::point_in_rect(mouse, layout.back_btn);
                event.draw.fill(
                    layout.back_btn,
                    if back_hover { accent } else { 0xFF26_2A3B },
                );
                event.draw.text(
                    "Back",
                    [layout.back_btn[0] + 18.0, layout.back_btn[1] + 5.0],
                    0xFFFF_FFFF,
                    true,
                );
                let close_hover = hud::point_in_rect(mouse, layout.close_btn);
                event.draw.fill(
                    layout.close_btn,
                    if close_hover { 0xFFDC_2626 } else { 0xFF26_2A3B },
                );
                event.draw.text(
                    "X",
                    [layout.close_btn[0] + 6.0, layout.close_btn[1] + 5.0],
                    0xFFFF_FFFF,
                    true,
                );

                let wl_sel = st.pack_disabler.tab == PackDisablerTab::Whitelist;
                event.draw.fill(
                    layout.tab_whitelist,
                    if wl_sel { accent } else { 0xFF24_2738 },
                );
                event.draw.text(
                    &format!("Whitelist ({})", st.pack_disabler.whitelist.len()),
                    [layout.tab_whitelist[0] + 6.0, layout.tab_whitelist[1] + 5.0],
                    0xFFFF_FFFF,
                    true,
                );
                event.draw.fill(
                    layout.tab_replacements,
                    if !wl_sel { accent } else { 0xFF24_2738 },
                );
                event.draw.text(
                    &format!("Replacements ({})", st.pack_disabler.replacements.len()),
                    [
                        layout.tab_replacements[0] + 6.0,
                        layout.tab_replacements[1] + 5.0,
                    ],
                    0xFFFF_FFFF,
                    true,
                );

                match st.pack_disabler.tab {
                    PackDisablerTab::Whitelist => {
                        let (input, add_btn, held_btn, clear_btn) =
                            PackDisablerState::whitelist_toolbar_rects(&layout);
                        let focused =
                            st.pack_disabler.focused_field == Some(PackDisablerField::WhitelistInput);
                        event.draw.fill(input, 0xFF10_121A);
                        event.draw.fill(
                            [input[0], input[1] + input[3] - 1.0, input[2], 1.0],
                            if focused { accent } else { 0xFF3A_3F54 },
                        );
                        let (txt, col) = if st.pack_disabler.whitelist_input.is_empty() && !focused {
                            ("SkyBlock ID (e.g. GYROKINETIC_WAND)...", 0xFF7B_8199)
                        } else {
                            (st.pack_disabler.whitelist_input.as_str(), 0xFFFF_FFFF)
                        };
                        event.draw.text_scaled(txt, [input[0] + 4.0, input[1] + 6.0], col, false, 0.85);
                        for (rect, lbl) in [
                            (add_btn, "+ Add"),
                            (held_btn, "+ Held"),
                            (clear_btn, "Clear"),
                        ] {
                            let h = hud::point_in_rect(mouse, rect);
                            event.draw.fill(rect, if h { accent } else { 0xFF26_2A3B });
                            let tw = event.draw.text_width(lbl);
                            event.draw.text(
                                lbl,
                                [rect[0] + (rect[2] - tw) * 0.5, rect[1] + 5.0],
                                0xFFFF_FFFF,
                                false,
                            );
                        }
                        let max_rows = st.pack_disabler.visible_rows(&layout);
                        let row_h = PackDisablerState::list_row_height();
                        if st.pack_disabler.whitelist.is_empty() {
                            event.draw.text(
                                "No whitelisted SkyBlock IDs. Add above or bind Whitelist Hovered Key.",
                                [layout.list[0] + 4.0, layout.list[1] + 6.0],
                                0xFF7B_8199,
                                false,
                            );
                        }
                        for vis in 0..max_rows {
                            let idx = st.pack_disabler.scroll + vis;
                            let Some(id) = st.pack_disabler.whitelist.get(idx) else {
                                break;
                            };
                            let row = [
                                layout.list[0],
                                layout.list[1] + vis as f32 * row_h,
                                layout.list[2],
                                row_h - 2.0,
                            ];
                            event.draw.fill(row, 0xFF1A_1D2A);
                            event.draw.text(id, [row[0] + 6.0, row[1] + 4.0], 0xFFE6_E9F2, false);
                            let del = [row[0] + row[2] - 20.0, row[1] + 1.0, 18.0, row[3] - 2.0];
                            let dh = hud::point_in_rect(mouse, del);
                            event.draw.fill(del, if dh { 0xFFDC_2626 } else { 0xFF26_2A3B });
                            event.draw.text("X", [del[0] + 6.0, del[1] + 3.0], 0xFFFF_FFFF, false);
                        }
                    }
                    PackDisablerTab::Replacements => {
                        let (held_id_btn, held_uuid_btn, new_btn) =
                            PackDisablerState::replace_toolbar_rects(&layout);
                        for (rect, lbl) in [
                            (held_id_btn, "+ Held (ID)"),
                            (held_uuid_btn, "+ Held (UUID)"),
                            (new_btn, "+ New Rule"),
                        ] {
                            let h = hud::point_in_rect(mouse, rect);
                            event.draw.fill(rect, if h { accent } else { 0xFF26_2A3B });
                            let tw = event.draw.text_width(lbl);
                            event.draw.text(
                                lbl,
                                [rect[0] + (rect[2] - tw) * 0.5, rect[1] + 5.0],
                                0xFFFF_FFFF,
                                false,
                            );
                        }
                        let max_rows = st.pack_disabler.visible_rows(&layout);
                        let row_h = PackDisablerState::list_row_height();
                        if st.pack_disabler.replacements.is_empty() {
                            event.draw.text(
                                "No item/skull replacement rules. Use + Held or + New Rule above.",
                                [layout.list[0] + 4.0, layout.list[1] + 6.0],
                                0xFF7B_8199,
                                false,
                            );
                        }
                        for vis in 0..max_rows {
                            let idx = st.pack_disabler.scroll + vis;
                            let Some(rule) = st.pack_disabler.replacements.get(idx) else {
                                break;
                            };
                            let row = [
                                layout.list[0],
                                layout.list[1] + vis as f32 * row_h,
                                layout.list[2],
                                row_h - 2.0,
                            ];
                            let sel = st.pack_disabler.selected_replacement == Some(idx);
                            event.draw.fill(row, if sel { 0xFF26_2B3E } else { 0xFF1A_1D2A });
                            let toggle_btn = [row[0] + 2.0, row[1] + 1.0, 26.0, row[3] - 2.0];
                            let kind_btn = [
                                toggle_btn[0] + toggle_btn[2] + 3.0,
                                row[1] + 1.0,
                                32.0,
                                row[3] - 2.0,
                            ];
                            let del_btn = [row[0] + row[2] - 20.0, row[1] + 1.0, 18.0, row[3] - 2.0];
                            event.draw.fill(
                                toggle_btn,
                                if rule.enabled { accent } else { 0xFF33_384F },
                            );
                            event.draw.text(
                                if rule.enabled { "ON" } else { "OFF" },
                                [toggle_btn[0] + 5.0, toggle_btn[1] + 3.0],
                                0xFFFF_FFFF,
                                false,
                            );
                            event.draw.fill(kind_btn, 0xFF28_2C3F);
                            event.draw.text(
                                rule.match_kind.label(),
                                [kind_btn[0] + 4.0, kind_btn[1] + 3.0],
                                0xFFFF_D166,
                                false,
                            );
                            let summary = format!(
                                "{} -> {}{}",
                                if rule.match_value.is_empty() {
                                    "<match>"
                                } else {
                                    rule.match_value.as_str()
                                },
                                rule.target_item,
                                if !rule.skull_texture.is_empty() {
                                    " [skull]"
                                } else if !rule.item_model.is_empty() {
                                    " [model]"
                                } else {
                                    ""
                                }
                            );
                            event.draw.text_scaled(
                                &summary,
                                [kind_btn[0] + kind_btn[2] + 6.0, row[1] + 5.0],
                                0xFFE6_E9F2,
                                false,
                                0.85,
                            );
                            let dh = hud::point_in_rect(mouse, del_btn);
                            event.draw.fill(del_btn, if dh { 0xFFDC_2626 } else { 0xFF26_2A3B });
                            event.draw.text(
                                "X",
                                [del_btn[0] + 6.0, del_btn[1] + 3.0],
                                0xFFFF_FFFF,
                                false,
                            );
                        }

                        event.draw.fill(layout.editor, 0xFF16_1824);
                        if let Some(sel_idx) = st.pack_disabler.selected_replacement
                            && let Some(rule) = st.pack_disabler.replacements.get(sel_idx)
                        {
                            for (rect, field, label) in PackDisablerState::editor_field_rects(&layout) {
                                event.draw.text(
                                    label,
                                    [layout.editor[0] + 6.0, rect[1] + 4.0],
                                    0xFFA6_ACCD,
                                    false,
                                );
                                let focused = st.pack_disabler.focused_field == Some(field);
                                event.draw.fill(rect, 0xFF10_121A);
                                event.draw.fill(
                                    [rect[0], rect[1] + rect[3] - 1.0, rect[2], 1.0],
                                    if focused { accent } else { 0xFF3A_3F54 },
                                );
                                let val = match field {
                                    PackDisablerField::ReplaceMatch => rule.match_value.as_str(),
                                    PackDisablerField::ReplaceTarget => rule.target_item.as_str(),
                                    PackDisablerField::ReplaceSkull => rule.skull_texture.as_str(),
                                    PackDisablerField::ReplaceModel => rule.item_model.as_str(),
                                    PackDisablerField::WhitelistInput => "",
                                };
                                let placeholder = match field {
                                    PackDisablerField::ReplaceMatch => "SkyBlock ID or UUID...",
                                    PackDisablerField::ReplaceTarget => "minecraft:player_head / diamond_sword",
                                    PackDisablerField::ReplaceSkull => "Optional: player name / texture hash / URL / base64",
                                    PackDisablerField::ReplaceModel => "Optional: minecraft:item_model override",
                                    PackDisablerField::WhitelistInput => "",
                                };
                                let (shown, col) = if val.is_empty() && !focused {
                                    (placeholder, 0xFF6B_7280)
                                } else {
                                    (val, 0xFFFF_FFFF)
                                };
                                event.draw.text_scaled(
                                    shown,
                                    [rect[0] + 4.0, rect[1] + 5.0],
                                    col,
                                    false,
                                    0.8,
                                );
                            }
                        } else {
                            event.draw.text(
                                "Select a replacement rule above to edit its Match, Item, Skull, and Model.",
                                [layout.editor[0] + 8.0, layout.editor[1] + 36.0],
                                0xFF7B_8199,
                                false,
                            );
                        }
                    }
                }

                let last_url = pack_disabler_live()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .state
                    .last_pack_url
                    .clone();
                let footer_txt = match last_url {
                    Some(u) => format!("Last blocked pack: {u}"),
                    None => "No server pack intercepted yet.".to_owned(),
                };
                event.draw.text_scaled(
                    &footer_txt,
                    [layout.footer[0] + 4.0, layout.footer[1] + 5.0],
                    0xFF8C_92AB,
                    false,
                    0.78,
                );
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
            if event.screen.id == "chat" && event.button == 0 && (event.modifiers & 2) != 0 {
                let copy_cfg = {
                    let st = self.lock_state();
                    st.config.module_enabled("copy_chat", false).then(|| {
                        st.config
                            .setting_bool("copy_chat", "shift_formatted", true)
                    })
                };
                if let Some(shift_fmt) = copy_cfg {
                    let chat_opts = host.chat_options();
                    let pick_formatted = shift_fmt && (event.modifiers & 1) != 0;
                    let text_opt = self
                        .lock_state()
                        .copy_chat
                        .hit_test(
                            event.screen.mouse,
                            event.screen.rect[3],
                            chat_opts.scale,
                            chat_opts.width,
                            chat_opts.height_focused,
                            chat_opts.line_spacing,
                        )
                        .map(|rec| {
                            if pick_formatted {
                                rec.formatted.clone()
                            } else {
                                rec.plain.clone()
                            }
                        });
                    if let Some(text) = text_opt {
                        #[cfg(not(target_arch = "wasm32"))]
                        let copied = host.set_clipboard_text(&text);
                        #[cfg(target_arch = "wasm32")]
                        let copied = false;
                        if copied {
                            let now_ms = host.millis();
                            let mut st = self.lock_state();
                            st.copy_chat.record_copied(&text, now_ms);
                            st.copy_chat.cancel_next_release = true;
                            return Flow::Cancel;
                        }
                    }
                }
            }
            if let Some(key_name) = mouse_button_to_key_name(event.button) {
                if let Some(slot) = self.resolve_kuudra_shop_slot(host, &key_name) {
                    self.lock_state().pending_shop_click_slot = Some(slot);
                    return Flow::Cancel;
                }
                if host
                    .screen_title()
                    .is_some_and(|t| loadout_keybinds::is_loadout_screen_title(&t))
                    && let Some(menu) = host.screen_menu()
                {
                    let (matched, action_opt) = {
                        let mut st = self.lock_state();
                        if st.config.module_enabled("loadout_keybinds", false)
                            && !st.item_list.search_focused
                        {
                            let act = st.loadout_keybinds.action_for_key(&key_name);
                            let fire = act.filter(|_| st.loadout_keybinds.can_click(host.millis()));
                            (act.is_some(), fire)
                        } else {
                            (false, None)
                        }
                    };
                    if let Some(action) = action_opt {
                        let slots = collect_container_slots(host, &menu);
                        if let Some(slot_idx) =
                            loadout_keybinds::resolve_action_slot(action, &slots)
                        {
                            self.lock_state().pending_loadout_click_slot = Some(slot_idx);
                        }
                    }
                    if matched {
                        return Flow::Cancel;
                    }
                }
                if self.handle_protect_hovered_slot(host, &key_name, false) == Flow::Cancel {
                    return Flow::Cancel;
                }
                if self.handle_pack_disabler_whitelist_hovered(host, &key_name, false)
                    == Flow::Cancel
                {
                    return Flow::Cancel;
                }
                let lock_matches = {
                    let st = self.lock_state();
                    if st.config.module_enabled("slot_locking", false)
                        && !st.item_list.search_focused
                    {
                        let lock_key = ui::slot_locking_key(&st.config);
                        !is_unbound_key(&lock_key) && key_name.eq_ignore_ascii_case(&lock_key)
                    } else {
                        false
                    }
                };
                if lock_matches {
                    let hovered_pslot = host.screen_menu().and_then(|menu| {
                        let idx = menu.hovered_slot(host)?;
                        let kinds = menu.slot_kinds(host)?;
                        match kinds.get(idx) {
                            Some(MenuSlotKind::Player(pslot)) if *pslot <= 35 => Some(*pslot),
                            _ => None,
                        }
                    });
                    let mut st = self.lock_state();
                    if hovered_pslot.is_some()
                        || st.slot_locking.bind_key_held
                        || (event.screen.id == "inventory" && event.screen.menu.is_none())
                    {
                        st.slot_locking.on_lock_key_pressed(hovered_pslot);
                        return Flow::Cancel;
                    }
                }
            }
            let mut st = self.lock_state();
            if st.config.module_enabled("item_list", false) {
                if let Some(sr) = st.item_list.last_search_rect
                    && hud::point_in_rect(event.screen.mouse, sr)
                {
                    let cur_si = st.config.setting_bool("item_list", "search_inventory", true);
                    if let Some(next_si) =
                        st.item_list.on_search_click(event.button, host.millis(), cur_si)
                    {
                        st.config.set_setting_preserving_default(
                            "item_list",
                            false,
                            "search_inventory",
                            SettingValue::Bool(next_si),
                        );
                        st.config_dirty = true;
                        st.flush_if_dirty(host.config_files());
                    }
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
                let action = {
                    let RuntimeState {
                        config,
                        loadout_keybinds,
                        key_shortcuts,
                        click_gui,
                        ..
                    } = &mut *st;
                    ui::on_mouse_down(
                        screen,
                        mouse,
                        event.button,
                        config,
                        loadout_keybinds,
                        key_shortcuts,
                        click_gui,
                    )
                };
                if matches!(action, UiAction::OpenDyePreview) {
                    let worn_keys = read_worn_dye_keys(host);
                    st.dye_preview.open_with_worn(worn_keys);
                }
                let sync_s11 = matches!(
                    action,
                    UiAction::DirtyConfig | UiAction::DirtyConfigAndSyncKeybind { .. }
                );
                st.apply_ui_action(action, files);
                if sync_s11 {
                    self.sync_section11_and_queue_refresh(&mut st, 0);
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
                    host.millis(),
                ) {
                    EditorAction::OpenClickGui => {
                        st.sync_registered_keybinds_from_host(host);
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
                        st.dye_preview.worn_keys = read_worn_dye_keys(host);
                        if st.config.setting_choice("dye_preview", "mode", 2, 0) == 1 {
                            st.dye_preview.commit_picks_to_saved();
                            st.dye_preview.save_if_dirty(files);
                        }
                        sync_dye_preview_live(&st.config, &st.dye_preview, true);
                    }
                    DyeUiAction::None => {}
                }
                Flow::Cancel
            }
            ActiveScreen::PackDisabler => {
                match st.pack_disabler.on_mouse_down(screen, mouse, event.button) {
                    PackDisablerUiAction::Close => st.pending_close = true,
                    PackDisablerUiAction::BackToClickGui => {
                        st.sync_registered_keybinds_from_host(host);
                        st.active_screen = ActiveScreen::ClickGui;
                    }
                    PackDisablerUiAction::Dirty => {
                        st.flush_if_dirty(files);
                    }
                    PackDisablerUiAction::AddHeldWhitelist => {
                        if let Some(stack) = host.local_held_stack(Hand::Main) {
                            let sb_id = skyblock_item_id(&stack);
                            let wl_id = match sb_id.as_deref() {
                                Some("RUNE") | Some("UNIQUE_RUNE") => {
                                    skyblock_rune_whitelist_key(&stack).or(sb_id)
                                }
                                _ => sb_id,
                            };
                            if let Some(id) = wl_id
                                && st.pack_disabler.add_whitelist(&id)
                            {
                                st.flush_if_dirty(files);
                            }
                        }
                    }
                    PackDisablerUiAction::AddHeldReplace(kind) => {
                        if let Some(stack) = host.local_held_stack(Hand::Main) {
                            let key = match kind {
                                ReplaceMatchKind::SkyBlockId => skyblock_item_id(&stack),
                                ReplaceMatchKind::Uuid => {
                                    skyblock_custom_data_string(&stack, "uuid")
                                }
                            };
                            if let Some(k) = key
                                && let Some(idx) = st.pack_disabler.upsert_replacement(
                                    kind,
                                    &k,
                                    &stack.item().id(host),
                                    "",
                                    "",
                                )
                            {
                                st.pack_disabler.selected_replacement = Some(idx);
                                st.pack_disabler.focused_field =
                                    Some(PackDisablerField::ReplaceTarget);
                                st.flush_if_dirty(files);
                            }
                        }
                    }
                    PackDisablerUiAction::None => {}
                }
                Flow::Cancel
            }
            ActiveScreen::None => Flow::Continue,
        }
    }

    fn screen_mouse_button_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            if event.screen.id == "chat" && event.button == 0 {
                let mut st = self.lock_state();
                if st.copy_chat.cancel_next_release {
                    st.copy_chat.cancel_next_release = false;
                    return Flow::Cancel;
                }
            }
            if let Some(key_name) = mouse_button_to_key_name(event.button) {
                return self.handle_slot_lock_release(host, &key_name);
            }
            return Flow::Continue;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        ui::on_mouse_up(&mut st.click_gui);
        hud::editor_mouse_up(&mut st.hud_editor);
        let was_dirty = st.config_dirty;
        st.flush_if_dirty(files);
        if was_dirty {
            self.sync_section11_and_queue_refresh(&mut st, 0);
        }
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
                    config,
                    key_shortcuts,
                    click_gui,
                    ..
                } = &mut *st;
                if ui::on_mouse_drag(screen, mouse, event.button, config, key_shortcuts, click_gui)
                {
                    st.config_dirty = true;
                    self.sync_section11_and_queue_refresh(&mut st, 0);
                }
                Flow::Cancel
            }
            ActiveScreen::HudEditor => {
                let RuntimeState {
                    config, hud_editor, ..
                } = &mut *st;
                if hud::editor_mouse_drag(screen, mouse, event.button, config, hud_editor, host.millis())
                    == EditorAction::DirtyConfig
                {
                    st.config_dirty = true;
                }
                Flow::Cancel
            }
            ActiveScreen::DyePreview | ActiveScreen::PackDisabler => Flow::Cancel,
            ActiveScreen::None => Flow::Continue,
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            if event.screen.id == "chat" {
                let copy_on = self.lock_state().config.module_enabled("copy_chat", false);
                if copy_on {
                    let chat_opts = host.chat_options();
                    let visible = copy_chat::chat_visible_lines(
                        chat_opts.height_focused,
                        chat_opts.line_spacing,
                    );
                    self.lock_state()
                        .copy_chat
                        .on_scroll(event.scroll[1], visible);
                }
            }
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
            let RuntimeState {
                config,
                key_shortcuts,
                click_gui,
                ..
            } = &mut *st;
            ui::on_scroll(screen, event.scroll[1], config, key_shortcuts, click_gui);
            return Flow::Cancel;
        }
        if st.active_screen == ActiveScreen::HudEditor {
            let screen = st.screen_size_or_rect(event.screen.rect);
            let mouse = event.screen.mouse;
            let RuntimeState {
                config,
                hud_editor,
                last_hud_text_widths,
                ..
            } = &mut *st;
            if hud::editor_mouse_scroll(
                screen,
                mouse,
                event.scroll[1],
                config,
                hud_editor,
                last_hud_text_widths,
                host.millis(),
            ) == EditorAction::DirtyConfig
            {
                st.config_dirty = true;
                st.flush_if_dirty(host.config_files());
            }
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
        if st.active_screen == ActiveScreen::PackDisabler {
            st.pack_disabler.on_scroll(event.scroll[1]);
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
            if let Some(slot) = self.resolve_kuudra_shop_slot(host, event.key) {
                self.lock_state().pending_shop_click_slot = Some(slot);
                return Flow::Cancel;
            }
            let mut st = self.lock_state();
            if st.config.module_enabled("item_list", false)
                && st.item_list.search_focused
                && st.item_list.last_search_rect.is_some()
            {
                if event.key == "key.keyboard.backspace" {
                    let mut q = st.item_list.query.clone();
                    q.pop();
                    st.item_list.set_query(q);
                    return Flow::Cancel;
                }
                if event.key == "key.keyboard.escape" {
                    let cur_si = st.config.setting_bool("item_list", "search_inventory", true);
                    if let Some(next_si) = st.item_list.on_search_escape(cur_si) {
                        st.config.set_setting_preserving_default(
                            "item_list",
                            false,
                            "search_inventory",
                            SettingValue::Bool(next_si),
                        );
                        st.config_dirty = true;
                        st.flush_if_dirty(host.config_files());
                    }
                    return Flow::Cancel;
                }
                if event.key == "key.keyboard.enter" || event.key == "key.keyboard.kp.enter" {
                    st.item_list.search_focused = false;
                    return Flow::Cancel;
                }
                return Flow::Cancel;
            }
            let (loadout_matched, loadout_action) = if st
                .config
                .module_enabled("loadout_keybinds", false)
                && host
                    .screen_title()
                    .is_some_and(|t| loadout_keybinds::is_loadout_screen_title(&t))
            {
                let act = st.loadout_keybinds.action_for_key(event.key);
                let fire = if !event.repeat {
                    act.filter(|_| st.loadout_keybinds.can_click(host.millis()))
                } else {
                    None
                };
                (act.is_some(), fire)
            } else {
                (false, None)
            };
            drop(st);
            if let Some(action) = loadout_action
                && let Some(menu) = host.screen_menu()
            {
                let slots = collect_container_slots(host, &menu);
                if let Some(slot_idx) = loadout_keybinds::resolve_action_slot(action, &slots) {
                    self.lock_state().pending_loadout_click_slot = Some(slot_idx);
                }
            }
            if loadout_matched {
                return Flow::Cancel;
            }
            if self.handle_protect_hovered_slot(host, event.key, event.repeat) == Flow::Cancel {
                return Flow::Cancel;
            }
            if self.handle_pack_disabler_whitelist_hovered(host, event.key, event.repeat)
                == Flow::Cancel
            {
                return Flow::Cancel;
            }
            if let Some(menu) = host.screen_menu() {
                let hovered_idx = menu.hovered_slot(host);
                let kinds = menu.slot_kinds(host);
                let hovered_pslot = hovered_idx.and_then(|idx| {
                    kinds.as_ref().and_then(|k| match k.get(idx) {
                        Some(MenuSlotKind::Player(pslot)) if *pslot <= 35 => Some(*pslot),
                        _ => None,
                    })
                });
                let lock_matches = {
                    let st = self.lock_state();
                    if st.config.module_enabled("slot_locking", false) {
                        let lock_key = ui::slot_locking_key(&st.config);
                        !is_unbound_key(&lock_key) && event.key.eq_ignore_ascii_case(&lock_key)
                    } else {
                        false
                    }
                };
                if lock_matches {
                    let mut st = self.lock_state();
                    if hovered_pslot.is_some()
                        || st.slot_locking.bind_key_held
                        || (event.screen.id == "inventory" && event.screen.menu.is_none())
                    {
                        st.slot_locking.on_lock_key_pressed(hovered_pslot);
                        return Flow::Cancel;
                    }
                } else {
                    let (l_en, p_en) = {
                        let st = self.lock_state();
                        (
                            st.config.module_enabled("slot_locking", false),
                            st.config.module_enabled("protect_item", false),
                        )
                    };
                    if l_en || p_en {
                        let (drop_key, hotbar_keys) = resolve_vanilla_drop_and_hotbar(host);
                        if event.key == drop_key {
                            let hovered_stack =
                                hovered_idx.and_then(|idx| menu.slot(host, idx).flatten());
                            let now_ms = host.millis();
                            let (cancel, sound) = {
                                let mut st = self.lock_state();
                                let l_drop = l_en
                                    && st.config.setting_bool("slot_locking", "block_drop", true);
                                let p_drop = p_en
                                    && st.config.setting_bool("protect_item", "block_drop", true);
                                if l_drop
                                    && hovered_pslot.is_some_and(|s| st.slot_locking.is_locked(s))
                                {
                                    let snd = st.config.setting_bool("slot_locking", "alert_sound", true)
                                        && st.slot_locking.should_play_feedback(now_ms);
                                    (true, snd)
                                } else if p_drop
                                    && hovered_stack
                                        .as_ref()
                                        .is_some_and(|s| is_stack_protected(&st, s))
                                {
                                    let snd = st.config.setting_bool("protect_item", "alert_sound", true)
                                        && st.protect_item.should_play_feedback(now_ms);
                                    (true, snd)
                                } else {
                                    (false, false)
                                }
                            };
                            if cancel {
                                if sound {
                                    let _ = host.play_local_sound(
                                        &SoundPlay::ui("minecraft:block.note_block.bass"),
                                        0,
                                    );
                                }
                                return Flow::Cancel;
                            }
                        } else if let Some(hotbar_idx) =
                            hotbar_keys.iter().position(|k| k == event.key)
                        {
                            let hotbar = hotbar_idx as u32;
                            let screen_title = host.screen_title().unwrap_or_default();
                            let hotbar_stack = kinds.as_ref().and_then(|k| {
                                let idx = k
                                    .iter()
                                    .position(|kind| matches!(kind, MenuSlotKind::Player(s) if *s == hotbar))?;
                                menu.slot(host, idx).flatten()
                            });
                            let now_ms = host.millis();
                            let (cancel, sound) = {
                                let mut st = self.lock_state();
                                let p_menus = p_en
                                    && st.config.setting_bool("protect_item", "block_menus", true);
                                if l_en
                                    && (hovered_pslot.is_some_and(|s| st.slot_locking.is_locked(s))
                                        || st.slot_locking.is_locked(hotbar))
                                {
                                    let snd = st.config.setting_bool("slot_locking", "alert_sound", true)
                                        && st.slot_locking.should_play_feedback(now_ms);
                                    (true, snd)
                                } else if p_menus
                                    && hovered_idx.is_some()
                                    && hovered_pslot.is_none()
                                    && is_dangerous_menu_title(&screen_title)
                                    && hotbar_stack
                                        .as_ref()
                                        .is_some_and(|s| is_stack_protected(&st, s))
                                {
                                    let snd = st.config.setting_bool("protect_item", "alert_sound", true)
                                        && st.protect_item.should_play_feedback(now_ms);
                                    (true, snd)
                                } else {
                                    (false, false)
                                }
                            };
                            if cancel {
                                if sound {
                                    let _ = host.play_local_sound(
                                        &SoundPlay::ui("minecraft:block.note_block.bass"),
                                        0,
                                    );
                                }
                                return Flow::Cancel;
                            }
                        }
                    }
                }
            }
            return Flow::Continue;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui {
            let handled = {
                let RuntimeState {
                    config,
                    loadout_keybinds,
                    key_shortcuts,
                    click_gui,
                    ..
                } = &mut *st;
                ui::on_key(event.key, config, loadout_keybinds, key_shortcuts, click_gui)
            };
            if let Some(action) = handled {
                let sync_s11 = matches!(
                    action,
                    UiAction::DirtyConfig | UiAction::DirtyConfigAndSyncKeybind { .. }
                );
                st.apply_ui_action(action, files);
                if sync_s11 {
                    self.sync_section11_and_queue_refresh(&mut st, 0);
                }
                return Flow::Cancel;
            }
        }
        if st.active_screen == ActiveScreen::HudEditor {
            let screen = st.screen_size_or_rect(event.screen.rect);
            let mouse = event.screen.mouse;
            let handled = {
                let RuntimeState {
                    config,
                    hud_editor,
                    last_hud_text_widths,
                    ..
                } = &mut *st;
                hud::editor_key_down(
                    event.key,
                    screen,
                    mouse,
                    config,
                    hud_editor,
                    last_hud_text_widths,
                    host.millis(),
                )
            };
            if let Some(action) = handled {
                if action == EditorAction::DirtyConfig {
                    st.config_dirty = true;
                    st.flush_if_dirty(files);
                }
                return Flow::Cancel;
            }
        }
        if st.active_screen == ActiveScreen::DyePreview && st.dye_preview.search_focused {
            if event.key == "key.keyboard.backspace" {
                st.dye_preview.search.pop();
                st.dye_preview.scroll = 0;
                return Flow::Cancel;
            }
            if event.key == "key.keyboard.escape"
                || event.key == "key.keyboard.enter"
                || event.key == "key.keyboard.kp.enter"
            {
                st.dye_preview.search_focused = false;
                return Flow::Cancel;
            }
            return Flow::Cancel;
        }
        if st.active_screen == ActiveScreen::PackDisabler
            && let Some(action) = st.pack_disabler.on_key(event.key)
        {
            if action == PackDisablerUiAction::Dirty {
                st.flush_if_dirty(files);
            }
            return Flow::Cancel;
        }
        if event.key == "key.keyboard.escape" {
            return Flow::Continue;
        }
        Flow::Cancel
    }

    fn screen_key_released_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenKeyReleasedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() == Some(MOD_ID) {
            return Flow::Continue;
        }
        self.handle_slot_lock_release(host, event.key)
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
                && st.item_list.last_search_rect.is_some()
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
        let files = host.config_files();
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui {
            let handled = {
                let RuntimeState {
                    key_shortcuts,
                    click_gui,
                    ..
                } = &mut *st;
                ui::on_char(event.c, key_shortcuts, click_gui)
            };
            if let Some(action) = handled {
                st.apply_ui_action(action, files);
                return Flow::Cancel;
            }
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
        if st.active_screen == ActiveScreen::PackDisabler && st.pack_disabler.focused_field.is_some()
        {
            if st.pack_disabler.on_char(event.c) == PackDisablerUiAction::Dirty {
                st.flush_if_dirty(files);
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_closing(&self, host: &dyn ClientHost, event: &mut ScreenClosingEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            let files = host.config_files();
            let mut st = self.lock_state();
            if event.screen.id == "chat" {
                st.copy_chat.reset_scroll();
                st.copy_chat.cancel_next_release = false;
            }
            st.croesus.on_screen_closed();
            st.sack_value.on_screen_closed();
            st.magical_power.on_screen_closed();
            st.item_list.clear_layout();
            st.item_list.search_focused = false;
            st.timecharm.last_panel_rect = None;
            st.slot_locking.on_screen_closed();
            st.flush_if_dirty(files);
            return;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::DyePreview
            && st.config.setting_choice("dye_preview", "mode", 2, 0) == 1
        {
            st.dye_preview.commit_picks_to_saved();
        }
        st.active_screen = ActiveScreen::None;
        st.pending_close = false;
        st.click_gui.search_focused = false;
        st.click_gui.listening_keybind = None;
        {
            let RuntimeState {
                click_gui,
                key_shortcuts,
                ..
            } = &mut *st;
            ui::finish_editing_shortcut_cmd(click_gui, key_shortcuts);
        }
        st.dye_preview.search_focused = false;
        st.pack_disabler.focused_field = None;
        ui::on_mouse_up(&mut st.click_gui);
        hud::editor_mouse_up(&mut st.hud_editor);
        st.hud_editor.selected = None;
        st.flush_if_dirty(files);
    }
}

#[cfg(test)]
mod comment_ratchet_test;

#[cfg(test)]
mod hook_integration_tests {
    use super::*;

    #[derive(Default)]
    struct MockWorldDraw {
        lines: usize,
        quads: usize,
    }

    impl WorldDrawContext for MockWorldDraw {
        fn lines(&mut self, lines: &[mod_api::WorldLine]) -> Result<(), mod_api::DrawError> {
            self.lines += lines.len();
            Ok(())
        }

        fn quads(&mut self, quads: &[mod_api::WorldQuad]) -> Result<(), mod_api::DrawError> {
            self.quads += quads.len();
            Ok(())
        }
    }

    #[derive(Default)]
    struct MockDrawContext {
        size: [f32; 2],
        sprites: Vec<(String, i32, i32)>,
        saw_gui_item: bool,
        saw_gui_blit: bool,
        item_stacks: usize,
        texts: Vec<(String, [f32; 2])>,
    }

    impl DrawContext for MockDrawContext {
        fn size(&self) -> [f32; 2] {
            self.size
        }

        fn gui_paint(&mut self, draws: &[GuiDraw]) -> Result<(), mod_api::TextFormError> {
            for d in draws {
                match d {
                    GuiDraw::Sprite { sprite, x, y, .. } => {
                        self.sprites.push((sprite.to_string(), *x, *y));
                    }
                    GuiDraw::Item { .. } => self.saw_gui_item = true,
                    GuiDraw::Blit { .. } => self.saw_gui_blit = true,
                    _ => {}
                }
            }
            Ok(())
        }

        fn item_stack(&mut self, _stack: &ItemStack, _at: [f32; 2], _size: f32) -> bool {
            self.item_stacks += 1;
            true
        }

        fn text(&mut self, text: &str, at: [f32; 2], _argb: u32, _shadow: bool) {
            self.texts.push((text.to_string(), at));
        }

        fn text_width(&self, text: &str) -> f32 {
            text.len() as f32 * 6.0
        }
    }

    fn enable_module(cfg: &mut FeetConfig, id: &str) {
        cfg.set_module_enabled(id, true);
    }

    fn set_bool(cfg: &mut FeetConfig, id: &str, key: &str, val: bool) {
        cfg.set_setting_preserving_default(id, true, key, SettingValue::Bool(val));
    }

    fn set_num(cfg: &mut FeetConfig, id: &str, key: &str, val: f64) {
        cfg.set_setting_preserving_default(id, true, key, SettingValue::Number(val));
    }

    fn set_choice(cfg: &mut FeetConfig, id: &str, key: &str, val: usize) {
        cfg.set_setting_preserving_default(id, true, key, SettingValue::Choice(val));
    }

    #[test]
    fn section11_caches_sync_while_not_playing_and_enable_all_modules() {
        let feet = Feet::default();
        let mut st = RuntimeState::default();
        for id in [
            "lava_replacement",
            "viewmodel",
            "camera_tweaks",
            "time_dark_mode",
            "block_overlay",
            "dropped_items",
            "player_visuals",
            "nametag_hider",
            "render_hiders",
            "hud_hiders",
            "loading_screen",
            "arrow_hitboxes",
            "sound_manager",
        ] {
            enable_module(&mut st.config, id);
        }
        set_bool(&mut st.config, "lava_replacement", "water_recolor", true);
        set_num(&mut st.config, "viewmodel", "offset_x", 0.1);
        set_choice(&mut st.config, "viewmodel", "swing_style", 3);
        set_num(&mut st.config, "viewmodel", "item_alpha", 0.6);
        set_bool(&mut st.config, "time_dark_mode", "clear_weather", true);
        set_bool(&mut st.config, "time_dark_mode", "custom_gui_backdrop", true);
        set_num(&mut st.config, "player_visuals", "player_scale", 0.5);
        set_bool(&mut st.config, "nametag_hider", "hide_all_armor_stands", true);
        set_bool(&mut st.config, "render_hiders", "hide_entity_fire", true);
        set_bool(&mut st.config, "render_hiders", "hide_nausea", true);
        set_bool(&mut st.config, "render_hiders", "hide_darkness", true);
        set_bool(&mut st.config, "hud_hiders", "hide_offhand_slot", true);

        let (water_changed, lava_changed) = feet.sync_section11_caches_from_state(&mut st, 42, false);
        assert!(water_changed);
        assert!(lava_changed);
        assert!(feet.section11_synced_once.load(Ordering::Acquire));
        assert!(feet.lava_active.load(Ordering::Acquire));
        assert_ne!(feet.water_tint_packed.load(Ordering::Acquire), 0);
        assert!(feet.viewmodel_active.load(Ordering::Acquire));
        assert!(feet.camera_tweaks_active.load(Ordering::Acquire));
        assert!(feet.time_dark_sky_active.load(Ordering::Acquire));
        assert!(feet.time_dark_gui_active.load(Ordering::Acquire));
        assert!(feet.block_overlay_active.load(Ordering::Acquire));
        assert!(feet.dropped_items_active.load(Ordering::Acquire));
        assert!(feet.player_visuals_active.load(Ordering::Acquire));
        assert!(feet.player_scale_active.load(Ordering::Acquire));
        assert_eq!(feet.local_player_entity_id.load(Ordering::Acquire), 42);
        assert!(feet.nametag_hider_active.load(Ordering::Acquire));
        assert!(feet.hud_hiders_status_active.load(Ordering::Acquire));
        assert!(feet.hud_hiders_offhand_active.load(Ordering::Acquire));
        assert!(feet.loading_screen_active.load(Ordering::Acquire));
        assert!(feet.arrow_hitboxes_active.load(Ordering::Acquire));
        assert!(feet.sound_manager_active.load(Ordering::Acquire));

        let mask = feet.render_hiders_overlays.load(Ordering::Acquire);
        assert_ne!(mask & render_hiders::OVERLAY_ENTITY_FIRE, 0);
        assert_ne!(mask & render_hiders::OVERLAY_NAUSEA, 0);
        assert_ne!(mask & render_hiders::OVERLAY_DARKNESS, 0);

        let vm = *feet.viewmodel_cfg.lock().unwrap_or_else(|e| e.into_inner());
        assert!(vm.affect_empty_hand);
        assert!(vm.anchor_pivot);
        assert_eq!(vm.swing_style, 3);
        assert!((vm.item_alpha - 0.6).abs() < 1e-6);

        let (_, _) = feet.sync_section11_caches_from_state(&mut st, 0, false);
        assert_eq!(feet.local_player_entity_id.load(Ordering::Acquire), 42);

        set_choice(&mut st.config, "lava_replacement", "lava_color", 2);
        let (_, pulsed_off) = feet.sync_section11_caches_from_state(&mut st, 0, false);
        assert!(pulsed_off);
        assert!(!feet.lava_active.load(Ordering::Acquire));
        assert!(st.lava_remesh_pulse);

        let (_, pulsed_on) = feet.sync_section11_caches_from_state(&mut st, 0, true);
        assert!(pulsed_on);
        assert!(feet.lava_active.load(Ordering::Acquire));
        assert!(!st.lava_remesh_pulse);
    }

    #[test]
    fn block_overlay_dropped_items_and_arrow_hitboxes_emit_world_geometry() {
        let feet = Feet::default();
        let mut st = RuntimeState::default();
        enable_module(&mut st.config, "block_overlay");
        set_choice(&mut st.config, "block_overlay", "style", 2);
        enable_module(&mut st.config, "dropped_items");
        set_bool(&mut st.config, "dropped_items", "fill_box", true);
        enable_module(&mut st.config, "arrow_hitboxes");
        set_bool(&mut st.config, "arrow_hitboxes", "filled", true);
        feet.sync_section11_caches_from_state(&mut st, 0, false);

        feet.frame_counter.store(5, Ordering::Release);
        *feet.block_overlay_target.lock().unwrap_or_else(|e| e.into_inner()) =
            Some(BlockOverlayFrameTarget {
                seen_frame: 5,
                boxes: vec![([0.0, 64.0, 0.0], [1.0, 65.0, 1.0])],
            });
        *feet.dropped_item_draws.lock().unwrap_or_else(|e| e.into_inner()) =
            DroppedItemFrameDraws {
                seen_frame: 5,
                entries: vec![([2.0, 64.0, 2.0], 0x00FF_55FF, 1.2)],
            };
        *feet.arrow_frame_positions.lock().unwrap_or_else(|e| e.into_inner()) =
            ArrowFramePositions {
                seen_frame: 5,
                positions: vec![[3.0, 65.0, 3.0]],
            };

        let mut mock = MockWorldDraw::default();
        feet.draw_section11_world_overlays(&mut mock, Some([0.0, 64.0, 0.0]), 1_000);
        assert_eq!(mock.lines, 36);
        assert_eq!(mock.quads, 18);

        feet.frame_counter.store(10, Ordering::Release);
        let mut stale = MockWorldDraw::default();
        feet.draw_section11_world_overlays(&mut stale, Some([0.0, 64.0, 0.0]), 1_000);
        assert_eq!(stale.lines, 0);
        assert_eq!(stale.quads, 0);
    }

    #[test]
    fn viewmodel_applies_anchor_compensated_transform_and_custom_swing() {
        let feet = Feet::default();
        let mut st = RuntimeState::default();
        enable_module(&mut st.config, "viewmodel");
        set_num(&mut st.config, "viewmodel", "offset_x", 0.15);
        set_num(&mut st.config, "viewmodel", "rot_yaw", 30.0);
        set_num(&mut st.config, "viewmodel", "scale", 0.75);
        set_bool(&mut st.config, "viewmodel", "no_equip_bob", true);
        set_choice(&mut st.config, "viewmodel", "swing_style", 4);
        set_num(&mut st.config, "viewmodel", "item_alpha", 0.5);
        feet.sync_section11_caches_from_state(&mut st, 0, false);

        let cfg = *feet.viewmodel_cfg.lock().unwrap_or_else(|e| e.into_inner());
        assert!(viewmodel::compute_hand_transform(&cfg, false, false, 0.4).is_some());
        assert!(viewmodel::uses_custom_hand_draw(&cfg));
        let pose = viewmodel::compute_custom_hand_pose(&cfg, false, 0.4, 0.5).unwrap();
        assert!((pose.anchor[1] - (-0.52)).abs() < 1e-5);
        assert!((pose.swing_rot_y_first - 225.0).abs() < 1e-3);
        assert_eq!(pose.argb >> 24, 128);
    }

    #[test]
    fn hotbar_without_offhand_paints_sprites_and_never_gui_draw_item() {
        let mut draw = MockDrawContext {
            size: [427.0, 240.0],
            ..MockDrawContext::default()
        };
        let inv: Vec<Option<ItemStack>> = Vec::new();
        Feet::draw_hotbar_without_offhand(&mut draw, &inv, 2);
        assert!(!draw.saw_gui_item);
        assert!(!draw.saw_gui_blit);
        assert_eq!(draw.sprites.len(), 2);
        assert_eq!(draw.sprites[0], ("hud/hotbar".to_string(), 122, 218));
        assert_eq!(draw.sprites[1], ("hud/hotbar_selection".to_string(), 161, 217));
        let layout = hud_hiders::build_hotbar_without_offhand(427, 240, 2);
        for i in 1..9 {
            assert_eq!(layout.item_slots[i].0 - layout.item_slots[i - 1].0, 20);
            assert_eq!(layout.item_slots[i].1, 221);
        }
    }

    #[test]
    fn nametag_hider_hides_skyblock_armor_stand_mobs_and_keeps_npcs_and_stars() {
        let feet = Feet::default();
        let mut st = RuntimeState::default();
        enable_module(&mut st.config, "nametag_hider");
        set_bool(&mut st.config, "nametag_hider", "hide_mob_nametags", true);
        feet.sync_section11_caches_from_state(&mut st, 0, false);

        let cfg = *feet.nametag_hider_cfg.lock().unwrap_or_else(|e| e.into_inner());
        assert!(nametag_hider::should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§6[Lv100] §cZealot §a13k/13k❤")
        ));
        assert!(!nametag_hider::should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§e[NPC] Elle")
        ));
        assert!(!nametag_hider::should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("§6﴾ [Lv200] §cKuudra ﴿")
        ));
        assert!(!nametag_hider::should_hide_nametag(
            &cfg,
            "minecraft:armor_stand",
            Some("Supply Drop")
        ));

        set_bool(&mut st.config, "nametag_hider", "hide_all_armor_stands", true);
        feet.sync_section11_caches_from_state(&mut st, 0, false);
        let cfg_all = *feet.nametag_hider_cfg.lock().unwrap_or_else(|e| e.into_inner());
        assert!(nametag_hider::should_hide_nametag(
            &cfg_all,
            "minecraft:armor_stand",
            Some("Supply Drop")
        ));
    }

    #[test]
    fn new_0ee5716_render_hiders_bits_control_entity_fire_nausea_and_darkness() {
        for (key, bit) in [
            ("hide_entity_fire", render_hiders::OVERLAY_ENTITY_FIRE),
            ("hide_nausea", render_hiders::OVERLAY_NAUSEA),
            ("hide_darkness", render_hiders::OVERLAY_DARKNESS),
        ] {
            let feet = Feet::default();
            let mut st = RuntimeState::default();
            enable_module(&mut st.config, "render_hiders");
            set_bool(&mut st.config, "render_hiders", key, true);
            feet.sync_section11_caches_from_state(&mut st, 0, false);
            assert_eq!(feet.render_hiders_overlays.load(Ordering::Acquire), bit);
        }
    }

    #[test]
    fn etherwarp_overlay_syncs_not_playing_and_draws_valid_and_invalid_hits() {
        let feet = Feet::default();
        let mut st = RuntimeState::default();
        enable_module(&mut st.config, "etherwarp_aim");
        set_choice(&mut st.config, "etherwarp_aim", "render_style", 0);
        set_choice(&mut st.config, "etherwarp_aim", "sound_mode", 2);
        set_num(&mut st.config, "etherwarp_aim", "sound_volume", 0.8);
        set_num(&mut st.config, "etherwarp_aim", "sound_pitch", 1.5);
        set_bool(&mut st.config, "etherwarp_aim", "show_fail", true);
        feet.sync_section11_caches_from_state(&mut st, 0, false);
        assert!(feet.etherwarp_active.load(Ordering::Acquire));
        assert!(feet.etherwarp_sound_active.load(Ordering::Acquire));

        let mut cfg = *feet.etherwarp_cfg.lock().unwrap_or_else(|e| e.into_inner());
        let valid_hit = EtherwarpHit {
            pos: [1, 64, 2],
            valid: true,
        };
        let invalid_hit = EtherwarpHit {
            pos: [1, 64, 5],
            valid: false,
        };

        let mut both = MockWorldDraw::default();
        Feet::draw_etherwarp_hit(&mut both, &cfg, valid_hit, 0);
        assert_eq!(both.lines, 12);
        assert_eq!(both.quads, 6);

        cfg.render_style = 1;
        let mut outline = MockWorldDraw::default();
        Feet::draw_etherwarp_hit(&mut outline, &cfg, valid_hit, 0);
        assert_eq!(outline.lines, 12);
        assert_eq!(outline.quads, 0);

        cfg.render_style = 2;
        let mut filled = MockWorldDraw::default();
        Feet::draw_etherwarp_hit(&mut filled, &cfg, valid_hit, 0);
        assert_eq!(filled.lines, 0);
        assert_eq!(filled.quads, 6);

        cfg.render_style = 0;
        let mut invalid_shown = MockWorldDraw::default();
        Feet::draw_etherwarp_hit(&mut invalid_shown, &cfg, invalid_hit, 0);
        assert_eq!(invalid_shown.lines, 12);
        assert_eq!(invalid_shown.quads, 6);

        cfg.show_fail = false;
        let mut invalid_hidden = MockWorldDraw::default();
        Feet::draw_etherwarp_hit(&mut invalid_hidden, &cfg, invalid_hit, 0);
        assert_eq!(invalid_hidden.lines, 0);
        assert_eq!(invalid_hidden.quads, 0);
    }

    #[test]
    fn chat_waypoints_default_on_and_kuudra_supply_pearl_hooks_integrate_cleanly() {
        let feet = Feet::default();
        let mut st = RuntimeState::default();
        assert!(st.config.module_enabled("chat_waypoints", true));
        assert_eq!(st.location.current_area, Island::Unknown);
        assert_eq!(feet.local_player_entity_id.load(Ordering::Acquire), 0);

        let cw_cfg = st.chat_waypoints_cfg();
        assert_eq!(
            st.chat_waypoints.on_chat(
                "Party > [MVP+] Alice: x: 10, y: 64, z: -20 | Vanguard",
                Some("Me"),
                1_000,
                &cw_cfg,
            ),
            Some([10, 64, -20])
        );
        assert_eq!(st.chat_waypoints.waypoints.len(), 1);
        st.chat_waypoints.prune(62_000);
        assert!(st.chat_waypoints.waypoints.is_empty());

        feet.kuudra_hide_supply_stands.store(true, Ordering::Release);
        feet.kuudra_hidden_supply_stand_ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(777);
        assert!(supplies::is_default_kuudra_supply_stand_text("§cBRING SUPPLY CHEST HERE"));
        assert!(supplies::is_default_kuudra_supply_stand_text("§eCLICK TO PICK UP!"));
        assert!(feet
            .kuudra_hidden_supply_stand_ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&777));

        enable_module(&mut st.config, "kuudra_supplies");
        enable_module(&mut st.config, "kuudra_pearls");
        st.kuudra_supplies.on_phase_start(1_000);
        st.kuudra_supplies.lock_pre_spot([-67.5, 77.0, -122.5]);
        let mut outbox = features::kuudra::state::PartyChatOutbox::default();
        let scfg = st.supplies_cfg();
        st.kuudra_supplies.on_chat(
            "Party > Teammate: No Triangle!",
            Some("Me"),
            1_200,
            &scfg,
            &mut outbox,
        );
        assert!(st.kuudra_supplies.evaluate_second_supply_alert(1_250, true));
        assert_eq!(st.kuudra_supplies.second_supply_dest, Some("SHOP"));
        assert_eq!(
            st.kuudra_supplies
                .active_second_supply_callout(1_300)
                .map(|(t, _, _)| t),
            Some("GO SHOP!")
        );

        let completed = st
            .kuudra_supplies
            .completed_pile_ids(&st.kuudra_waypoints.drop_off_piles);
        let (markers, _, _) = st.kuudra_pearls.active_pearl_markers(
            [-68.0, 77.0, -123.0],
            [-68.0, 78.62, -123.0],
            false,
            80,
            Some(KuudraTier::Infernal),
            st.kuudra_supplies.missing_pre_id,
            &completed,
            &st.kuudra_waypoints,
            1_300,
        );
        assert!(!markers.is_empty());
        assert!(!st.kuudra_pearls.hud_lines(&markers, 1_300).is_empty());

        st.kuudra_supplies
            .on_title_progress(41, Some(KuudraTier::Infernal), 2_000);
        assert!(st
            .kuudra_supplies
            .smooth_pickup_ratio(2_100)
            .is_some_and(|(r, pct)| pct == 41 && (0.41..0.48).contains(&r)));
        assert!(st.kuudra_supplies.smooth_pickup_ratio(3_600).is_none());
    }

    #[test]
    fn five_bug_fixes_hook_integration() {
        let mut st = RuntimeState::default();
        enable_module(&mut st.config, "pack_disabler");
        set_bool(&mut st.config, "pack_disabler", "block_server_pack", false);
        set_choice(&mut st.config, "pack_disabler", "model_mode", 0);
        st.pack_disabler.add_whitelist("FLOWING_FALL_RUNE;3");
        sync_pack_disabler_live(&st.config, &st.pack_disabler);
        assert!(pack_disabler_item_active());
        assert!(pack_disabler_hotbar_uncached());
        assert_eq!(
            pack_disabler_resolve_rewrite(
                None,
                None,
                Some("hypixel_skyblock:item/cosmetic/taylor/fall26/flower_petal_8_tintable"),
                None,
                true,
            ),
            None
        );
        assert_eq!(
            pack_disabler_resolve_rewrite(
                Some("RUNE"),
                None,
                Some("hypixel_skyblock:item/cosmetic/taylor/fall26/flower_petal_8_tintable"),
                Some("FLOWING_FALL_RUNE;3"),
                false,
            ),
            Some(PackDisablerItemRewrite::StripModel)
        );
        assert_eq!(
            pack_disabler_format_rune_key("flowing_fall", 3),
            Some("FLOWING_FALL_RUNE;3".to_owned())
        );

        assert_eq!(SUPPLY_REEL_RADIUS, 5.0);
        assert!(
            !ui::KUUDRA_SUPPLIES_SETTINGS
                .iter()
                .any(|s| s.key == "reel_range_radius")
        );
        assert!(bobber_in_reel_range([0.0, 75.9, 4.9], [0.0, 75.0, 0.0], 5.0));
        assert!(!bobber_in_reel_range([0.0, 75.9, 5.1], [0.0, 75.0, 0.0], 5.0));

        let feet = Feet::default();
        assert!(!feet.kuudra_qol_in_kuudra.load(Ordering::Acquire));
        feet.kuudra_supplies_hide_title.store(true, Ordering::Release);
        assert!(
            feet.kuudra_supplies_hide_title.load(Ordering::Acquire)
                && qol::should_hide_gui_layer(true, "minecraft:title", false, true)
        );
        assert!(qol::should_hide_gui_layer(
            true,
            "minecraft:boss_overlay",
            true,
            false
        ));
        feet.clear_kuudra_qol_flags();
        assert!(!feet.kuudra_supplies_hide_title.load(Ordering::Acquire));

        assert!(!qol::is_useless_perk_slot("§aHuman Cannonball I"));
        assert!(qol::is_useless_perk_slot("§cSteady Hands I"));

        st.kuudra_run.on_chat(
            "[NPC] Elle: Okay adventurers, I will go and fish up Kuudra!",
            1_000,
        );
        st.kuudra_run.on_chat(
            "[NPC] Elle: OMG! Great work collecting my supplies!",
            2_000,
        );
        assert_eq!(st.kuudra_run.phase, features::kuudra::state::KuudraPhase::Build);
        st.kuudra_build.update_live_piles(
            vec![build::LiveBuildPile {
                pos: [-98.5, 78.4, -113.5],
                label: "PROGRESS: 97%".into(),
                pct: 97.0,
            }],
            3_000,
        );
        let tr = st.kuudra_run.on_chat(
            "[NPC] Elle: Phew! The Ballista is finally ready!",
            4_000,
        );
        assert_eq!(
            tr,
            Some((
                features::kuudra::state::KuudraPhase::Build,
                features::kuudra::state::KuudraPhase::Stun,
            ))
        );
        st.kuudra_build.mark_complete();
        assert_eq!(st.kuudra_build.overall_pct, 100.0);
        assert!(st.kuudra_build.active_piles.is_empty());
    }

    #[test]
    fn kuudra_qol_render_name_tag_hides_build_stand_and_keeps_elle() {
        let feet = Feet::default();
        feet.kuudra_qol_hide_stands.store(true, Ordering::Release);
        assert!(qol::should_hide_armor_stand(
            true,
            Some("§e§lSHIFT + CLICK TO BUILD")
        ));
        assert!(!qol::should_hide_armor_stand(true, Some("[NPC] Elle")));
        feet.kuudra_useless_stand_ids
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(9001);

        let mut build_text = None;
        let mut build_ev = RenderNameTagEvent {
            entity_id: 9001,
            kind: "minecraft:armor_stand",
            vanilla_visible: true,
            visible: true,
            text: &mut build_text,
        };
        feet.apply_render_name_tag(1_000, &mut build_ev);
        assert!(!build_ev.visible);

        let mut elle_text = None;
        let mut elle_ev = RenderNameTagEvent {
            entity_id: 9002,
            kind: "minecraft:armor_stand",
            vanilla_visible: true,
            visible: true,
            text: &mut elle_text,
        };
        feet.apply_render_name_tag(1_000, &mut elle_ev);
        assert!(elle_ev.visible);

        feet.kuudra_qol_hide_stands.store(false, Ordering::Release);
        let mut off_text = None;
        let mut off_ev = RenderNameTagEvent {
            entity_id: 9001,
            kind: "minecraft:armor_stand",
            vanilla_visible: true,
            visible: true,
            text: &mut off_text,
        };
        feet.apply_render_name_tag(1_000, &mut off_ev);
        assert!(off_ev.visible);
    }
}
