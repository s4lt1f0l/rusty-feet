mod core;

use core::commands::{self, FeetCommand};
use core::config::{FeetConfig, MOD_VERSION, load_config, save_config};
use core::http::HttpQueue;
use core::hud::{self, ALL_HUDS, EditorAction, HudEditorState};
use core::location::LocationState;
use core::party::PartyState;
use core::prices::{PriceStore, PriceUpdateOutcome, load_price_cache, save_price_cache};
use core::protocol::{BossBarSnapshot, ServerMetrics, SessionSnapshot, decode_hypixel_location};
use core::ticks::TickScheduler;
use core::ui::{self, ActiveScreen, ClickGuiState, UiAction};
use mod_api::{
    ClientChatReceivedEvent, ClientConnectionInitEvent, ClientHost, ClientHttpResponseEvent,
    ClientLevelLoadEvent, ClientLevelUnloadEvent, ClientPacketEvent, ClientPlayerLoggingOutEvent,
    ClientTickPostEvent, Command, CommandEvent, ConfigFiles, Flow, Hooks, HttpFailure,
    HttpOutcome, InputKeyEvent, KeyAction, KeyConflictContext, KeyRegistration,
    RegisterClientCommandsEvent, Registrar, RegistrationContext, RenderGuiPostEvent,
    ScreenCharTypedPreEvent, ScreenClosingEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenMouseButtonReleasedPreEvent,
    ScreenMouseDraggedPreEvent, ScreenMouseScrolledPreEvent, ScreenRenderPostEvent,
    SubmitCustomGeometryEvent, Text,
};
use std::sync::Mutex;

const MOD_ID: &str = "feet";
const SESSION_SYNC_INTERVAL_TICKS: u64 = 10;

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
    }

    fn reset_connection_state(&mut self, connected: bool, external_server: bool) {
        self.session.clear();
        self.session.connected = connected;
        self.session.external_server = external_server;
        self.session_dirty = connected;
        self.location.reset_on_level_load(connected && !external_server);
        self.party.reset();
        self.server_metrics.reset();
        self.http_queue.clear_in_flight();
    }

    fn screen_size_or_rect(&self, rect: [f32; 4]) -> [f32; 2] {
        if self.last_screen_size[0] > 1.0 && self.last_screen_size[1] > 1.0 {
            self.last_screen_size
        } else {
            [rect[2].max(1.0), rect[3].max(1.0)]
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

#[derive(Default)]
struct Feet {
    state: Mutex<RuntimeState>,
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
            KeyRegistration::new("open_gui", "key.keyboard.right.shift")
                .label("Open Feet GUI")
                .category("Feet")
                .context(KeyConflictContext::InGame),
        );
    }

    fn register_client_commands(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut RegisterClientCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("feet"));
        event.commands.push(Command::new("feet gui"));
        event.commands.push(Command::new("feet hud"));
        event.commands.push(Command::new("feet status"));
        event.commands.push(Command::new("feet prices"));
        event.commands.push(Command::new("feet toggle <module:word>"));
        event.commands.push(Command::new("feet help"));
    }

    fn command(&self, host: &mut dyn ClientHost, event: &mut CommandEvent<'_>) -> Flow {
        let Some(cmd) = commands::parse_command_line(event.command) else {
            return Flow::Continue;
        };
        let now_ms = host.millis();
        let files = host.config_files();
        let reply = {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            match cmd {
                FeetCommand::OpenGui => {
                    st.pending_open = Some((ActiveScreen::ClickGui, 5));
                    st.pending_close = false;
                    None
                }
                FeetCommand::OpenHudEditor => {
                    st.pending_open = Some((ActiveScreen::HudEditor, 5));
                    st.pending_close = false;
                    None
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
                    Some(format!(
                        "Feet {MOD_VERSION} | Area: {area} (SB: {sb}{lobby}) | Party: {party} | TPS: {tps:.1} | Prices: {bz} bz / {lbin} lbin"
                    ))
                }
                FeetCommand::Prices => {
                    let RuntimeState {
                        prices, http_queue, ..
                    } = &mut *st;
                    prices.request_refresh(now_ms, true, http_queue);
                    st.announce_next_price_refresh = true;
                    Some("Feet: refreshing item prices...".to_owned())
                }
                FeetCommand::ToggleModule(id) => {
                    if let Some(spec) = ui::find_module(&id) {
                        let next = !st.config.module_enabled(spec.id, spec.default_enabled);
                        st.config.set_module_enabled(spec.id, next);
                        st.config_dirty = true;
                        st.flush_if_dirty(files);
                        let label = if next { "on" } else { "off" };
                        Some(format!("Feet {}: {label}", spec.name))
                    } else {
                        Some(format!("Unknown Feet module: {id}"))
                    }
                }
                FeetCommand::Help => {
                    Some("Usage: /feet [gui|hud|status|prices|toggle <module>|help]".to_owned())
                }
            }
        };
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
        let mut st = self.lock_state();
        st.reset_connection_state(true, event.external_server);
    }

    fn client_player_logging_out(
        &self,
        host: &mut dyn ClientHost,
        _event: &mut ClientPlayerLoggingOutEvent,
    ) {
        let files = host.config_files();
        let mut st = self.lock_state();
        st.flush_if_dirty(files);
        st.reset_connection_state(false, false);
    }

    fn client_level_load(&self, _host: &mut dyn ClientHost, _event: &mut ClientLevelLoadEvent<'_>) {
        let mut st = self.lock_state();
        let is_sp = st.session.connected && !st.session.external_server;
        st.location.reset_on_level_load(is_sp);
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

    fn client_chat_received(
        &self,
        host: &mut dyn ClientHost,
        event: &mut ClientChatReceivedEvent<'_>,
    ) -> Flow {
        let Ok(plain) = host.text_string(event.message) else {
            return Flow::Continue;
        };
        if event.overlay {
            self.lock_state().session.action_bar = Some(plain);
            return Flow::Continue;
        }
        let self_name = host.local_player().and_then(|p| p.entity().name(host));
        let now_ms = host.millis();
        self.lock_state()
            .party
            .on_chat_message(&plain, self_name.as_deref(), now_ms);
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
                HttpOutcome::Response { status, body } => {
                    st.prices
                        .on_http_response(purpose, Some(*status), Some(body.as_slice()), false, now_ms)
                }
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
        _host: &dyn ClientHost,
        _event: &mut SubmitCustomGeometryEvent<'_>,
    ) {
        // Fast-path no-op until Phase 4 3D modules submit geometry.
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        if event.action != KeyAction::Press
            || host.mod_screen().is_some()
            || host.screen_title().is_some()
            || !host.playing()
        {
            return;
        }
        if !host.key_mapping_matches(MOD_ID, "open_gui", event.key, event.modifiers) {
            return;
        }
        let files = host.config_files();
        {
            let mut st = self.lock_state();
            st.ensure_loaded(files);
            st.active_screen = ActiveScreen::ClickGui;
            st.pending_close = false;
        }
        if !host.mod_screen_open(MOD_ID) {
            let mut st = self.lock_state();
            st.active_screen = ActiveScreen::None;
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        let playing = host.playing();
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
                    || st.ticks.client_ticks.is_multiple_of(SESSION_SYNC_INTERVAL_TICKS))
        };

        let fresh_snapshot = should_sync_session.then(|| read_session_snapshot(host));

        let files = host.config_files();
        let (should_close, pending_open, to_send) = {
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
            (close, st.pending_open, to_send)
        };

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
        let files = host.config_files();
        let mut st = self.lock_state();
        if st.active_screen == ActiveScreen::HudEditor && host.mod_screen() == Some(MOD_ID) {
            return;
        }
        st.ensure_loaded(files);
        hud::render_huds(event.draw, &st.config);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        if host.mod_screen() != Some(MOD_ID) {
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
                        .push(event.draw.text_width(spec.preview_text));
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
