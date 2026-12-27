//! #7 Party Commands — `!` commands in party chat, confirm/auto queue, blacklist, and `!dt`.

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::party::PartyState;
use crate::core::text::clean_hypixel_text;
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::{BTreeSet, VecDeque};

const BLACKLIST_REL_PATH: &str = "feet/party-blacklist.json";
const SEND_GAP_MS: u64 = 1_000;
const MAX_PENDING: usize = 5;

const FLOORS: &[&str] = &["one", "two", "three", "four", "five", "six", "seven"];
const KUUDRA_TIERS: &[&str] = &["normal", "hot", "burning", "fiery", "infernal"];

const EIGHT_BALL: &[&str] = &[
    "It is certain",
    "It is decidedly so",
    "Without a doubt",
    "Yes definitely",
    "You may rely on it",
    "As I see it, yes",
    "Most likely",
    "Outlook good",
    "Yes",
    "Signs point to yes",
    "Reply hazy, try again",
    "Ask again later",
    "Better not tell you now",
    "Cannot predict now",
    "Concentrate and ask again",
    "Don't count on it",
    "My reply is no",
    "My sources say no",
    "Outlook not so good",
    "Very doubtful",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyCmdMode {
    Confirm,
    Auto,
}

impl PartyCmdMode {
    pub fn from_choice(choice: usize) -> Self {
        if choice == 1 {
            Self::Auto
        } else {
            Self::Confirm
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Confirm => "Confirm",
            Self::Auto => "Auto",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PartyCmdConfig {
    pub mode: PartyCmdMode,
    pub pending_timeout_secs: u64,
    pub request_sound: bool,
    pub delay_ticks: u64,
    pub join_cooldown_secs: u64,
    pub requeue_dungeon: bool,
    pub requeue_kuudra: bool,
    pub requeue_delay_secs: u64,
    pub stop_on_leave: bool,
    pub info: bool,
    pub fun_cmds: bool,
    pub warp: bool,
    pub transfer: bool,
    pub kick: bool,
    pub all_invite: bool,
    pub promote_demote: bool,
    pub kick_offline: bool,
    pub invite: bool,
    pub reinvite: bool,
    pub queue: bool,
    pub downtime: bool,
}

#[derive(Debug, Clone)]
pub struct PartyCmdContext<'a> {
    pub self_name: Option<&'a str>,
    pub coords: Option<[i32; 3]>,
    pub fps: u32,
    pub ping_ms: u32,
    pub tps_summary: &'a str,
    pub area_name: &'a str,
    pub holding_name: &'a str,
    pub time_label: &'a str,
    pub now_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartyCmdAction {
    LocalChat(String),
    TaggedConfirm {
        tag: String,
        id: u64,
        sender: String,
        typed: String,
        command: String,
    },
    RemoveTagged(String),
    PlayPing,
    TitleAlert(String),
}

#[derive(Debug, Clone)]
struct PendingConfirm {
    id: u64,
    tag: String,
    command: String,
    created_at_ms: u64,
}

#[derive(Debug, Default)]
pub struct PartyCommandsState {
    outbox: VecDeque<(u64, String)>,
    pending: Vec<PendingConfirm>,
    next_pending_id: u64,
    last_sent_ms: u64,
    last_join_ms: u64,
    run_start_ms: u64,
    rng_state: u64,
    dt_reasons: Vec<(String, String)>,
    pub blacklist: BTreeSet<String>,
    pub blacklist_loaded: bool,
    pub blacklist_dirty: bool,
}

pub fn instance_for(cmd: &str) -> Option<&'static str> {
    if cmd == "e" {
        return Some("catacombs_entrance");
    }
    let bytes = cmd.as_bytes();
    if bytes.len() != 2 || !bytes[1].is_ascii_digit() {
        return None;
    }
    let n = (bytes[1] - b'0') as usize;
    if n == 0 {
        return None;
    }
    match bytes[0] {
        b'f' => FLOORS.get(n - 1).map(|f| match *f {
            "one" => "catacombs_floor_one",
            "two" => "catacombs_floor_two",
            "three" => "catacombs_floor_three",
            "four" => "catacombs_floor_four",
            "five" => "catacombs_floor_five",
            "six" => "catacombs_floor_six",
            _ => "catacombs_floor_seven",
        }),
        b'm' => FLOORS.get(n - 1).map(|f| match *f {
            "one" => "master_catacombs_floor_one",
            "two" => "master_catacombs_floor_two",
            "three" => "master_catacombs_floor_three",
            "four" => "master_catacombs_floor_four",
            "five" => "master_catacombs_floor_five",
            "six" => "master_catacombs_floor_six",
            _ => "master_catacombs_floor_seven",
        }),
        b't' => KUUDRA_TIERS.get(n - 1).map(|t| match *t {
            "normal" => "kuudra_normal",
            "hot" => "kuudra_hot",
            "burning" => "kuudra_burning",
            "fiery" => "kuudra_fiery",
            _ => "kuudra_infernal",
        }),
        _ => None,
    }
}

fn is_valid_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn parse_party_message(clean: &str) -> Option<(&str, &str)> {
    let rest = clean.strip_prefix("Party > ")?;
    let (sender_raw, body) = rest.split_once(": ")?;
    let sender_stripped = sender_raw
        .trim_end()
        .trim_end_matches(['\u{1317}', '\u{2692}'])
        .trim_end();
    let sender = if let Some(after_open) = sender_stripped.strip_prefix('[') {
        let close = after_open.find(']')?;
        after_open[close + 1..].trim_start()
    } else {
        sender_stripped
    };
    is_valid_name(sender).then_some((sender, body.trim()))
}

fn is_instance_enter(clean: &str) -> bool {
    clean.split_once(" entered ").is_some_and(|(who, rest)| {
        let cand = who.split_whitespace().last().unwrap_or(who);
        is_valid_name(cand)
            && (rest.starts_with("The Catacombs")
                || rest.starts_with("MM The Catacombs")
                || rest.starts_with("Kuudra")
                || rest.starts_with("MM Kuudra"))
    })
}

impl PartyCommandsState {
    pub fn clear_runtime(&mut self, actions: &mut Vec<PartyCmdAction>) {
        self.outbox.clear();
        for p in self.pending.drain(..) {
            actions.push(PartyCmdAction::RemoveTagged(p.tag));
        }
    }

    pub fn enabled_commands(cfg: &PartyCmdConfig) -> Vec<&'static str> {
        let mut list = Vec::new();
        if cfg.info {
            list.extend(["coords", "fps", "ping", "tps", "location", "holding", "time", "help"]);
        }
        if cfg.fun_cmds {
            list.extend(["cf", "dice", "8ball", "boop"]);
        }
        if cfg.warp {
            list.push("warp");
        }
        if cfg.transfer {
            list.push("pt");
        }
        if cfg.kick {
            list.push("kick");
        }
        if cfg.all_invite {
            list.push("allinv");
        }
        if cfg.promote_demote {
            list.extend(["promote", "demote"]);
        }
        if cfg.kick_offline {
            list.push("ko");
        }
        if cfg.invite {
            list.push("inv");
        }
        if cfg.reinvite {
            list.push("reinvite");
        }
        if cfg.queue {
            list.extend(["f1-7", "m1-7", "t1-5", "e"]);
        }
        if cfg.downtime {
            list.push("dt");
        }
        list
    }

    pub fn describe(&self, cfg: &PartyCmdConfig) -> String {
        let cmds = Self::enabled_commands(cfg).join(" !");
        format!(
            "Mode: {} | Pending: {} | Blacklist: {} | Commands: !{cmds}",
            cfg.mode.label(),
            self.pending.len(),
            self.blacklist.len()
        )
    }

    pub fn set_blacklisted(&mut self, name: &str, add: bool) -> bool {
        let key = name.trim().to_ascii_lowercase();
        if key.is_empty() {
            return false;
        }
        let changed = if add {
            self.blacklist.insert(key)
        } else {
            self.blacklist.remove(&key)
        };
        if changed {
            self.blacklist_dirty = true;
        }
        changed
    }

    pub fn on_chat_message(
        &mut self,
        raw_msg: &str,
        party: &PartyState,
        cfg: &PartyCmdConfig,
        ctx: &PartyCmdContext<'_>,
    ) -> Vec<PartyCmdAction> {
        let mut actions = Vec::new();
        let clean = clean_hypixel_text(raw_msg);
        if is_instance_enter(&clean) {
            self.last_join_ms = ctx.now_ms;
            self.run_start_ms = ctx.now_ms;
            return actions;
        }
        if clean.contains("> EXTRA STATS <") {
            self.on_run_end(cfg.requeue_dungeon, party, cfg, ctx, &mut actions);
            return actions;
        }
        if clean.contains("Click HERE to re-queue into Kuudra's Hollow!") {
            self.on_run_end(cfg.requeue_kuudra, party, cfg, ctx, &mut actions);
            return actions;
        }

        let Some((sender, body)) = parse_party_message(&clean) else {
            return actions;
        };
        if !body.starts_with('!') {
            return actions;
        }
        let cmd_word = body[1..]
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_dt = cmd_word == "dt" || cmd_word == "downtime";
        if self.blacklist.contains(&sender.to_ascii_lowercase()) && !is_dt {
            return actions;
        }
        self.handle_command(sender, body, party, cfg, ctx, &mut actions);
        actions
    }

    pub fn tick_outbox(&mut self, now_ms: u64) -> Option<String> {
        let &(ready_at, _) = self.outbox.front()?;
        if now_ms < ready_at {
            return None;
        }
        if self.last_sent_ms != 0 && now_ms.saturating_sub(self.last_sent_ms) < SEND_GAP_MS {
            return None;
        }
        let (_, cmd) = self.outbox.pop_front()?;
        self.last_sent_ms = now_ms;
        Some(format!("/{cmd}"))
    }

    pub fn run_pending_by_id(
        &mut self,
        id: u64,
        cfg: &PartyCmdConfig,
        now_ms: u64,
    ) -> Vec<PartyCmdAction> {
        let mut actions = Vec::new();
        let Some(pos) = self.pending.iter().position(|p| p.id == id) else {
            actions.push(PartyCmdAction::LocalChat("Feet: already handled.".into()));
            return actions;
        };
        let item = self.pending.remove(pos);
        actions.push(PartyCmdAction::RemoveTagged(item.tag));
        if now_ms.saturating_sub(item.created_at_ms) > cfg.pending_timeout_secs * 1_000 {
            actions.push(PartyCmdAction::LocalChat(format!(
                "Feet: expired ({}s).",
                cfg.pending_timeout_secs
            )));
            return actions;
        }
        self.last_sent_ms = 0;
        self.outbox.push_front((0, item.command));
        actions
    }

    pub fn drop_pending_by_id(&mut self, id: u64) -> Vec<PartyCmdAction> {
        let mut actions = Vec::new();
        if let Some(pos) = self.pending.iter().position(|p| p.id == id) {
            let item = self.pending.remove(pos);
            actions.push(PartyCmdAction::RemoveTagged(item.tag));
        }
        actions
    }

    pub fn run_newest(&mut self, cfg: &PartyCmdConfig, now_ms: u64) -> Vec<PartyCmdAction> {
        let mut actions = Vec::new();
        let timeout_ms = cfg.pending_timeout_secs * 1_000;
        let mut kept = Vec::with_capacity(self.pending.len());
        for p in self.pending.drain(..) {
            if now_ms.saturating_sub(p.created_at_ms) > timeout_ms {
                actions.push(PartyCmdAction::RemoveTagged(p.tag));
            } else {
                kept.push(p);
            }
        }
        self.pending = kept;
        let Some(last_id) = self.pending.last().map(|p| p.id) else {
            actions.push(PartyCmdAction::LocalChat(
                "Feet: no waiting party command.".into(),
            ));
            return actions;
        };
        actions.extend(self.run_pending_by_id(last_id, cfg, now_ms));
        actions
    }

    pub fn clear_pending(&mut self) -> Vec<PartyCmdAction> {
        let mut actions = Vec::new();
        for p in self.pending.drain(..) {
            actions.push(PartyCmdAction::RemoveTagged(p.tag));
        }
        actions.push(PartyCmdAction::LocalChat(
            "Feet: cleared waiting party commands.".into(),
        ));
        actions
    }

    fn next_rand(&mut self, seed_ms: u64) -> u64 {
        if self.rng_state == 0 {
            self.rng_state = seed_ms.wrapping_mul(0x9E37_79B9_7F4A_7C15).max(1);
        }
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        x
    }

    fn enqueue(&mut self, cmd: String, now_ms: u64, cfg: &PartyCmdConfig, extra_delay_ms: u64) {
        let ready = now_ms
            .saturating_add(cfg.delay_ticks.saturating_mul(50))
            .saturating_add(extra_delay_ms);
        self.outbox.push_back((ready, cmd));
    }

    fn reply(&mut self, text: &str, now_ms: u64, cfg: &PartyCmdConfig) {
        self.enqueue(format!("pc {text}"), now_ms, cfg, 0);
    }

    fn request_confirm(
        &mut self,
        sender: &str,
        typed: &str,
        command: String,
        cfg: &PartyCmdConfig,
        now_ms: u64,
        actions: &mut Vec<PartyCmdAction>,
    ) {
        if cfg.mode == PartyCmdMode::Auto {
            self.enqueue(command, now_ms, cfg, 0);
            return;
        }
        self.next_pending_id = self.next_pending_id.wrapping_add(1).max(1);
        let id = self.next_pending_id;
        let tag = format!("feet-pcmd-{id}");
        self.pending.push(PendingConfirm {
            id,
            tag: tag.clone(),
            command: command.clone(),
            created_at_ms: now_ms,
        });
        while self.pending.len() > MAX_PENDING {
            let old = self.pending.remove(0);
            actions.push(PartyCmdAction::RemoveTagged(old.tag));
        }
        actions.push(PartyCmdAction::TaggedConfirm {
            tag,
            id,
            sender: sender.to_owned(),
            typed: typed.to_owned(),
            command,
        });
        if cfg.request_sound {
            actions.push(PartyCmdAction::PlayPing);
        }
    }

    fn handle_command(
        &mut self,
        sender: &str,
        text: &str,
        party: &PartyState,
        cfg: &PartyCmdConfig,
        ctx: &PartyCmdContext<'_>,
        actions: &mut Vec<PartyCmdAction>,
    ) {
        let words: Vec<&str> = text[1..].split_whitespace().collect();
        let Some(&raw_cmd) = words.first() else {
            return;
        };
        let cmd = raw_cmd.to_ascii_lowercase();
        let arg = words.get(1).copied().filter(|w| is_valid_name(w));
        let leader = party.is_leader(ctx.self_name);

        match cmd.as_str() {
            "coords" | "co" if cfg.info => {
                if let Some([x, y, z]) = ctx.coords {
                    self.reply(&format!("x: {x}, y: {y}, z: {z}"), ctx.now_ms, cfg);
                }
            }
            "fps" if cfg.info => self.reply(&format!("FPS: {}", ctx.fps), ctx.now_ms, cfg),
            "ping" if cfg.info => {
                self.reply(&format!("Ping: {}ms", ctx.ping_ms), ctx.now_ms, cfg);
            }
            "tps" if cfg.info => {
                self.reply(&format!("TPS: {}", ctx.tps_summary), ctx.now_ms, cfg);
            }
            "location" | "loc" if cfg.info => {
                self.reply(&format!("Location: {}", ctx.area_name), ctx.now_ms, cfg);
            }
            "holding" if cfg.info => {
                self.reply(&format!("Holding: {}", ctx.holding_name), ctx.now_ms, cfg);
            }
            "time" if cfg.info => {
                self.reply(&format!("Time: {}", ctx.time_label), ctx.now_ms, cfg);
            }
            "help" | "h" if cfg.info => {
                let list = Self::enabled_commands(cfg).join(" !");
                self.reply(&format!("Commands: !{list}"), ctx.now_ms, cfg);
            }
            "cf" if cfg.fun_cmds => {
                let side = if self.next_rand(ctx.now_ms) & 1 == 0 {
                    "Heads"
                } else {
                    "Tails"
                };
                self.reply(side, ctx.now_ms, cfg);
            }
            "dice" if cfg.fun_cmds => {
                let roll = (self.next_rand(ctx.now_ms) % 6) + 1;
                self.reply(&format!("Dice: {roll}"), ctx.now_ms, cfg);
            }
            "8ball" if cfg.fun_cmds => {
                let idx = (self.next_rand(ctx.now_ms) as usize) % EIGHT_BALL.len();
                self.reply(EIGHT_BALL[idx], ctx.now_ms, cfg);
            }
            "boop" if cfg.fun_cmds => {
                if let Some(target) = arg {
                    self.enqueue(format!("boop {target}"), ctx.now_ms, cfg, 0);
                }
            }
            "warp" | "w" if cfg.warp && leader => {
                self.request_confirm(sender, text, "p warp".into(), cfg, ctx.now_ms, actions);
            }
            "pt" | "ptme" | "transfer" if cfg.transfer && leader => {
                let target = if cmd == "ptme" {
                    sender
                } else {
                    arg.map(|a| party.find_member(a)).unwrap_or(sender)
                };
                if !ctx
                    .self_name
                    .is_some_and(|me| target.eq_ignore_ascii_case(me))
                {
                    self.request_confirm(
                        sender,
                        text,
                        format!("p transfer {target}"),
                        cfg,
                        ctx.now_ms,
                        actions,
                    );
                }
            }
            "kick" | "k" if cfg.kick && leader => {
                if let Some(a) = arg {
                    let target = party.find_member(a);
                    if !ctx
                        .self_name
                        .is_some_and(|me| target.eq_ignore_ascii_case(me))
                    {
                        self.request_confirm(
                            sender,
                            text,
                            format!("p kick {target}"),
                            cfg,
                            ctx.now_ms,
                            actions,
                        );
                    }
                }
            }
            "allinvite" | "allinv" if cfg.all_invite && leader => {
                self.enqueue("p settings allinvite".into(), ctx.now_ms, cfg, 0);
            }
            "promote" if cfg.promote_demote && leader => {
                let target = arg.map(|a| party.find_member(a)).unwrap_or(sender);
                self.enqueue(format!("p promote {target}"), ctx.now_ms, cfg, 0);
            }
            "demote" if cfg.promote_demote && leader => {
                let target = arg.map(|a| party.find_member(a)).unwrap_or(sender);
                self.enqueue(format!("p demote {target}"), ctx.now_ms, cfg, 0);
            }
            "kickoffline" | "ko" if cfg.kick_offline && leader => {
                self.enqueue("p kickoffline".into(), ctx.now_ms, cfg, 0);
            }
            "inv" | "invite" if cfg.invite && leader => {
                if let Some(target) = arg {
                    self.enqueue(format!("p invite {target}"), ctx.now_ms, cfg, 0);
                }
            }
            "reinvite" | "reinv" if cfg.reinvite && leader => {
                self.enqueue(format!("p invite {sender}"), ctx.now_ms, cfg, 5_000);
            }
            "downtime" | "dt" if cfg.downtime => {
                if self.dt_reasons.iter().any(|(who, _)| who.eq_ignore_ascii_case(sender)) {
                    actions.push(PartyCmdAction::LocalChat(format!(
                        "{sender} already has a downtime reminder."
                    )));
                    return;
                }
                let reason = if words.len() > 1 {
                    words[1..].join(" ")
                } else {
                    "no reason given".to_owned()
                };
                actions.push(PartyCmdAction::LocalChat(format!(
                    "Downtime reminder set for {sender}: {reason}"
                )));
                self.dt_reasons.push((sender.to_owned(), reason));
            }
            other if cfg.queue && leader => {
                if let Some(instance) = instance_for(other) {
                    let cd_ms = cfg.join_cooldown_secs.saturating_mul(1_000);
                    let elapsed = ctx.now_ms.saturating_sub(self.last_join_ms);
                    if self.last_join_ms != 0 && elapsed < cd_ms {
                        let left = (cd_ms - elapsed).div_ceil(1_000);
                        self.reply(&format!("Queue cooldown: {left}s"), ctx.now_ms, cfg);
                        return;
                    }
                    if self
                        .outbox
                        .iter()
                        .any(|(_, c)| c.starts_with("joininstance") || c == "instancerequeue")
                    {
                        return;
                    }
                    self.enqueue(format!("joininstance {instance}"), ctx.now_ms, cfg, 0);
                }
            }
            _ => {}
        }
    }

    fn on_run_end(
        &mut self,
        requeue: bool,
        party: &PartyState,
        cfg: &PartyCmdConfig,
        ctx: &PartyCmdContext<'_>,
        actions: &mut Vec<PartyCmdAction>,
    ) {
        let had_dt = !self.dt_reasons.is_empty();
        if requeue {
            if had_dt {
                actions.push(PartyCmdAction::LocalChat(
                    "Auto requeue skipped: downtime requested.".into(),
                ));
            } else if cfg.stop_on_leave
                && party.last_leave_ms != 0
                && party.last_leave_ms > self.run_start_ms
            {
                actions.push(PartyCmdAction::LocalChat(
                    "Auto requeue skipped: someone left the party.".into(),
                ));
            } else if party.in_party && !party.is_leader(ctx.self_name) {
                // Non-leader never requeues.
            } else {
                self.enqueue(
                    "instancerequeue".into(),
                    ctx.now_ms,
                    cfg,
                    cfg.requeue_delay_secs.saturating_mul(1_000),
                );
            }
        }
        self.run_start_ms = ctx.now_ms;
        if !cfg.downtime || !had_dt {
            return;
        }
        let reasons = std::mem::take(&mut self.dt_reasons);
        actions.push(PartyCmdAction::TitleAlert("Downtime needed".into()));
        let joined = reasons
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        actions.push(PartyCmdAction::LocalChat(format!("Downtime: {joined}")));
        if let Some((_, my_reason)) = reasons.iter().find(|(k, _)| {
            ctx.self_name
                .is_some_and(|me| k.eq_ignore_ascii_case(me))
        }) {
            self.reply(&format!("Downtime needed: {my_reason}"), ctx.now_ms, cfg);
        }
    }

    pub fn blacklist_to_json(&self) -> JsonValue {
        JsonValue::Array(
            self.blacklist
                .iter()
                .map(|s| JsonValue::String(s.clone()))
                .collect(),
        )
    }

    pub fn load_blacklist_json(&mut self, value: &JsonValue) {
        self.blacklist.clear();
        if let Some(arr) = value.as_array() {
            for item in arr {
                if let Some(s) = item.as_str() {
                    let key = s.trim().to_ascii_lowercase();
                    if !key.is_empty() {
                        self.blacklist.insert(key);
                    }
                }
            }
        }
    }
}

pub fn load_blacklist(files: &dyn ConfigFiles, state: &mut PartyCommandsState) {
    state.blacklist_loaded = true;
    let Ok(path) = ConfigPath::new(BLACKLIST_REL_PATH) else {
        return;
    };
    let Ok(bytes) = files.read(&path) else {
        return;
    };
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return;
    };
    if let Ok(value) = parse_json(text) {
        state.load_blacklist_json(&value);
    }
}

pub fn save_blacklist(files: &dyn ConfigFiles, state: &PartyCommandsState) {
    let Ok(path) = ConfigPath::new(BLACKLIST_REL_PATH) else {
        return;
    };
    let text = to_json_string(&state.blacklist_to_json());
    let _ = files.write(&path, text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cfg(mode: PartyCmdMode) -> PartyCmdConfig {
        PartyCmdConfig {
            mode,
            pending_timeout_secs: 30,
            request_sound: true,
            delay_ticks: 0,
            join_cooldown_secs: 30,
            requeue_dungeon: true,
            requeue_kuudra: true,
            requeue_delay_secs: 0,
            stop_on_leave: true,
            info: true,
            fun_cmds: true,
            warp: true,
            transfer: true,
            kick: true,
            all_invite: true,
            promote_demote: true,
            kick_offline: true,
            invite: true,
            reinvite: true,
            queue: true,
            downtime: true,
        }
    }

    fn test_ctx(now_ms: u64) -> PartyCmdContext<'static> {
        PartyCmdContext {
            self_name: Some("Me"),
            coords: Some([10, 64, -5]),
            fps: 120,
            ping_ms: 45,
            tps_summary: "20.0",
            area_name: "Catacombs",
            holding_name: "Hyperion",
            time_label: "12:00",
            now_ms,
        }
    }

    #[test]
    fn maps_instance_queue_commands() {
        assert_eq!(instance_for("e"), Some("catacombs_entrance"));
        assert_eq!(instance_for("f7"), Some("catacombs_floor_seven"));
        assert_eq!(instance_for("m4"), Some("master_catacombs_floor_four"));
        assert_eq!(instance_for("t5"), Some("kuudra_infernal"));
        assert_eq!(instance_for("f8"), None);
        assert_eq!(instance_for("t0"), None);
    }

    #[test]
    fn confirm_mode_gates_warp_and_auto_runs_directly() {
        let mut st = PartyCommandsState::default();
        let party = PartyState {
            leader: Some("Me".into()),
            in_party: true,
            ..PartyState::default()
        };

        let actions = st.on_chat_message(
            "Party > [MVP+] Alice: !w",
            &party,
            &test_cfg(PartyCmdMode::Confirm),
            &test_ctx(1_000),
        );
        assert!(matches!(actions[0], PartyCmdAction::TaggedConfirm { .. }));
        assert!(actions.contains(&PartyCmdAction::PlayPing));
        assert!(st.tick_outbox(2_000).is_none());

        let run_actions = st.run_newest(&test_cfg(PartyCmdMode::Confirm), 2_000);
        assert!(matches!(run_actions[0], PartyCmdAction::RemoveTagged(_)));
        assert_eq!(st.tick_outbox(2_000), Some("/p warp".into()));

        st.on_chat_message(
            "Party > [MVP+] Alice: !f7",
            &party,
            &test_cfg(PartyCmdMode::Auto),
            &test_ctx(3_500),
        );
        assert_eq!(st.tick_outbox(3_500), Some("/joininstance catacombs_floor_seven".into()));
    }

    #[test]
    fn dt_bypasses_blacklist_and_skips_requeue() {
        let mut st = PartyCommandsState::default();
        st.set_blacklisted("Troll", true);
        let party = PartyState {
            leader: Some("Me".into()),
            in_party: true,
            ..PartyState::default()
        };
        let cfg = test_cfg(PartyCmdMode::Auto);

        // Regular command ignored for blacklisted player.
        st.on_chat_message("Party > Troll: !fps", &party, &cfg, &test_ctx(1_000));
        assert!(st.tick_outbox(1_000).is_none());

        // !dt still works for blacklisted player and suppresses auto requeue.
        st.on_chat_message("Party > Troll: !dt brb water", &party, &cfg, &test_ctx(1_100));
        let end_actions = st.on_chat_message("> EXTRA STATS <", &party, &cfg, &test_ctx(2_000));
        assert!(end_actions.iter().any(|a| matches!(a, PartyCmdAction::TitleAlert(_))));
        assert!(st.tick_outbox(5_000).is_none());

        // Blacklist JSON roundtrip.
        let mut other = PartyCommandsState::default();
        other.load_blacklist_json(&st.blacklist_to_json());
        assert!(other.blacklist.contains("troll"));
    }

    #[test]
    fn outbox_enforces_one_second_gap() {
        let mut st = PartyCommandsState::default();
        let party = PartyState::default();
        let cfg = test_cfg(PartyCmdMode::Auto);

        st.on_chat_message("Party > Bob: !fps", &party, &cfg, &test_ctx(1_000));
        st.on_chat_message("Party > Bob: !ping", &party, &cfg, &test_ctx(1_000));
        assert_eq!(st.tick_outbox(1_000), Some("/pc FPS: 120".into()));
        assert_eq!(st.tick_outbox(1_500), None);
        assert_eq!(st.tick_outbox(2_000), Some("/pc Ping: 45ms".into()));
    }
}
