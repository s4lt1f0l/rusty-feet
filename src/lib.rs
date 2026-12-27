mod core;
mod features;

use core::commands::{self, FeetCommand};
use core::config::{FeetConfig, MOD_VERSION, load_config, save_config};
use core::http::HttpQueue;
use core::hud::{
    self, ALL_HUDS, ARMOR_STACKS_HUD, ARROW_POISONS_HUD, CORPSE_PROFIT_HUD, CPS_HUD,
    EATEN_TIMER_HUD, EditorAction, HudEditorState, KUUDRA_HIT_ALERT_HUD, KUUDRA_HITS_HUD,
    KUUDRA_REMINDER_HUD, P5_COUNTDOWN_HUD, P5_DANGER_HUD, RAGNAROCK_HUD, SOLO_DPS_HUD,
    STOMACH_HP_HUD, ULTRA_RARE_HUD,
};
use core::item::{item_hover_name_plain, item_lore_plain, item_weapon_strength, skyblock_item_id};
use core::location::{Island, LocationState};
use core::party::PartyState;
use core::prices::{PriceStore, PriceUpdateOutcome, load_price_cache, save_price_cache};
use core::protocol::{BossBarSnapshot, ServerMetrics, SessionSnapshot, decode_hypixel_location};
use core::render3d::{self, Aabb, BoxStyle};
use core::ticks::TickScheduler;
use core::ui::{self, ActiveScreen, ClickGuiState, UiAction};
use features::kuudra::armor_stacks::{ArmorPieceSummary, ArmorStacksState, parse_max_stacks_from_lore};
use features::kuudra::hit_indicator::{
    HitIndicatorAction, HitIndicatorConfig, HitIndicatorState, SPRAY_ID, SprayRay,
    arrow_poison_summary, is_fero_sound, poisons_hud_lines,
};
use features::kuudra::p5_timer::{P5TimerState, terracotta_danger_phase};
use features::kuudra::reminders::{
    KuudraRemindersState, format_stomach_hp, is_in_stomach,
};
use features::kuudra::{scan_kuudra_entities, worn_armor_stacks};
use features::render::cps_counter::CpsState;
use features::skyblock::clock::{self, ColorMode, TimeFormat};
use features::skyblock::corpse_profit::{
    self, CorpseChatReport, CorpseProfitState, CorpseScope, in_glacite_area,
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
    ClientBlockChangedEvent, ClientChatReceivedEvent, ClientConnectionInitEvent, ClientHost,
    ClientHttpResponseEvent, ClientLevelLoadEvent, ClientLevelUnloadEvent, ClientPacketEvent,
    ClientPacketSendEvent, ClientPlayerLoggingOutEvent, ClientTickPostEvent, Command, CommandEvent,
    ConfigFiles, Flow, Hand, Hooks, HttpFailure, HttpOutcome, InputKeyEvent, KeyAction,
    KeyConflictContext, KeyRegistration, LoopContext, MenuSlotKind, MouseButtonPostEvent,
    PlaySoundEvent, RegisterClientCommandsEvent, Registrar, RegistrationContext,
    RenderGuiPostEvent, ScreenCharTypedPreEvent, ScreenClosingEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent, SoundPlay,
    SubmitCustomGeometryEvent, Text, TextHover, WorldDepth,
};
use mod_api::text::{TextClick, TextStyle};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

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
    reminders: KuudraRemindersState,
    last_stomach_hp: Option<f32>,
    hit_indicator: HitIndicatorState,
    last_poison_summary: (u32, u32, Option<&'static str>),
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
            prices: PriceStore::default(),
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
            reminders: KuudraRemindersState::default(),
            last_stomach_hp: None,
            hit_indicator: HitIndicatorState::default(),
            last_poison_summary: (0, 0, None),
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
            self.prices_loaded = true;
        }
        if !self.party_commands.blacklist_loaded {
            party_commands::load_blacklist(files, &mut self.party_commands);
        }
        if !self.corpse_profit.total_loaded {
            corpse_profit::load_total(files, &mut self.corpse_profit);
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
        self.armor_stacks.reset();
        self.p5_timer.reset_level();
        self.last_danger_text = None;
        self.last_kuudra_pos = None;
        self.reminders.reset_level();
        self.last_stomach_hp = None;
        self.hit_indicator.reset_level();
        self.last_poison_summary = (0, 0, None);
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
            HitIndicatorAction::PartyChat(cmd) => {
                let _ = host.send_chat(&cmd);
            }
            HitIndicatorAction::PlaySound { id, pitch } => {
                let _ = host.play_local_sound(&SoundPlay::ui(id).with_pitch(pitch), 0);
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
}

impl Feet {
    fn lock_state(&self) -> std::sync::MutexGuard<'_, RuntimeState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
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
            "feet help",
        ] {
            event.commands.push(Command::new(spec));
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
                FeetCommand::Help => (
                    Some("Usage: /feet [gui|hud|status|prices|toggle <module>|pcmd|corpse reset <session|alltime>|help]".to_owned()),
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
        let mut st = self.lock_state();
        st.reset_connection_state(true, event.external_server);
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingOutEvent,
    ) {
        self.ragnarock_sound_pending.store(false, Ordering::Release);
        let files = host.config_files();
        let mut st = self.lock_state();
        st.flush_if_dirty(files);
        st.reset_connection_state(false, false);
    }

    fn client_level_load(&self, _host: &mut dyn ClientHost, _event: &mut ClientLevelLoadEvent<'_>) {
        self.ragnarock_sound_pending.store(false, Ordering::Release);
        self.arrow_hit_sound_pending.store(false, Ordering::Release);
        *self.fero_sound_pos.lock().unwrap_or_else(|e| e.into_inner()) = None;
        self.outgoing_use_item.store(false, Ordering::Release);
        self.outgoing_release.store(false, Ordering::Release);
        self.outgoing_swing.store(false, Ordering::Release);
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
        st.cps.reset();
        st.ragnarock.reset_level();
        st.corpse_profit.clear_capture();
        st.armor_stacks.reset();
        st.p5_timer.reset_level();
        st.last_danger_text = None;
        st.last_kuudra_pos = None;
        st.reminders.reset_level();
        st.last_stomach_hp = None;
        st.hit_indicator.reset_level();
        st.session_dirty = true;
    }

    fn client_level_unload(
        &self,
        _host: &mut dyn ClientHost,
        _event: &mut ClientLevelUnloadEvent<'_>,
    ) {
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
        st.corpse_profit.clear_capture();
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
        let (rag_actions, pcmd_actions, corpse_report, clock_params, hit_actions, hollow_sound) = {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            st.party
                .on_chat_message(&plain, self_name.as_deref(), now_ms);

            let in_kuudra = st.location.is_current_area(&[Island::Kuudra]);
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
                let cfg = st.hit_indicator_cfg();
                st.hit_indicator.on_chat(&plain, now_ms, &cfg)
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
            )
        };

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
        let (peek_tracer, tracer_thickness, kuudra_pos, build_spot, supply_target) = {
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
            (peek, thick, st.last_kuudra_pos, build, supply)
        };
        if !peek_tracer && build_spot.is_none() && supply_target.is_none() {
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
        let (armor_en, p5_en, rem_en, hit_en, in_kuudra_area, p5_in_lair) = {
            let st = self.lock_state();
            (
                st.config.module_enabled("armor_stacks", false),
                st.config.module_enabled("kuudra_p5_timer", false),
                st.config.module_enabled("kuudra_reminders", false),
                st.config.module_enabled("kuudra_hit_indicator", false),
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

        let player_pos = if playing && (p5_en || rem_en || hit_en) {
            host.local_player().and_then(|p| p.entity().position(host))
        } else {
            None
        };
        let self_name = if playing && p5_en {
            host.local_player().and_then(|p| p.entity().name(host))
        } else {
            None
        };
        let kuudra_scan = if playing && in_kuudra_area && (p5_en || rem_en || hit_en) {
            player_pos.map(|pp| scan_kuudra_entities(host, pp))
        } else {
            None
        };
        let underfoot_danger = if playing && p5_en && p5_in_lair {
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
        let (should_close, pending_open, to_send, rag_actions, pcmd_send, ur_notify, hit_actions, danger_sound) = {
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
            let kuudra_info = kuudra_scan.as_ref().and_then(|(k, _, _)| k.as_ref());
            st.last_kuudra_pos = kuudra_info.map(|k| k.pos);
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
                if let Some((_, _, players)) = &kuudra_scan {
                    st.p5_timer.track_solo(
                        players,
                        self_name.as_deref(),
                        kuudra_info.map(|k| (k.id, k.health)),
                        now_ms,
                    );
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
                if let (Some(sp), Some(pp)) = (fero_pos, player_pos) {
                    acts.extend(st.hit_indicator.on_fero_sound(pp, sp, now_ms, &cfg));
                }
                let arrow_pairs: Vec<(u32, [f64; 3])> = kuudra_scan
                    .as_ref()
                    .map(|(_, arrows, _)| arrows.iter().map(|a| (a.id, a.pos)).collect())
                    .unwrap_or_default();
                acts.extend(st.hit_indicator.on_tick(
                    kuudra_info.map(|k| (k.bbox, k.health)),
                    &arrow_pairs,
                    ping,
                    now_ms,
                    &cfg,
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

            let ur_notify = superpairs_hit.map(|(name, is_book)| {
                let trig = st.ultra_rare.trigger(name, is_book, now_ms);
                (
                    trig,
                    st.config
                        .setting_bool("ultra_rare_book_alert", "sound", true),
                    st.config
                        .setting_bool("ultra_rare_book_alert", "chat", true),
                )
            });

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
                rag_actions,
                pcmd_send,
                ur_notify,
                hit_actions,
                danger_sound,
            )
        };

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
        }

        if st.config.module_enabled("kuudra_reminders", false) {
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
        }
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            // Render Ultra Rare alert overlay on top of Superpairs container screen.
            let now_ms = host.millis();
            let st = self.lock_state();
            if st.config.module_enabled("ultra_rare_book_alert", false)
                && st.ultra_rare.screen_open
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
            ActiveScreen::None => {}
        }
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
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
            ActiveScreen::None => Flow::Continue,
        }
    }

    fn screen_mouse_scrolled_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseScrolledPreEvent<'_>,
    ) -> Flow {
        if host.mod_screen() != Some(MOD_ID) {
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui {
            let screen = st.screen_size_or_rect(event.screen.rect);
            ui::on_scroll(screen, event.scroll[1], &mut st.click_gui);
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
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui && ui::on_key(event.key, &mut st.click_gui) {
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
            return Flow::Continue;
        }
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::ClickGui && ui::on_char(event.c, &mut st.click_gui) {
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_closing(&self, host: &dyn ClientHost, _event: &mut ScreenClosingEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
            return;
        }
        let files = host.config_files();
        let mut st = self.lock_state();
        st.active_screen = ActiveScreen::None;
        st.pending_close = false;
        st.click_gui.search_focused = false;
        ui::on_mouse_up(&mut st.click_gui);
        hud::editor_mouse_up(&mut st.hud_editor);
        st.flush_if_dirty(files);
    }
}
