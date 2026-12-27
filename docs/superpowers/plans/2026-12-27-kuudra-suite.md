# Kuudra Suite (IQ & Phantom Addons Parity) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Implement all 45 in-scope IQ and Phantom Addons Kuudra features in `Feet-Horizon` as 100% portable Rust modules (`9` cohesive modules under `Category::Kuudra`: 4 extended existing + 5 new), backed by deterministic unit and simulated-run replay tests.

**Architecture:** A single authoritative `KuudraRunState` phase/tier/party-chat state machine (`state.rs`) and built-in/overridable coordinate table (`waypoints_data.rs`) feed pure-Rust logic modules (`supplies.rs`, `pearls.rs`, `build.rs`, `reminders.rs`, `p5_timer.rs`, `hit_indicator.rs`, `trackers.rs`, `qol.rs`) with zero `mod_api` imports. Thin adapters in `src/features/kuudra/mod.rs` and `src/lib.rs` wire verified Horizon `0342a42` hooks, HUD specs, ClickGUI settings, and `/feet kuudra ...` subcommands.

**Tech Stack:** Rust 2024 edition, `horizon-mod-api` (pinned `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, MC `26.4.1`), zero external crates, built-in `cargo test` harness, `cargo clippy --all-targets -- -D warnings`, `cargo horizon-mod check --uses`, `cargo horizon-mod build`.

**Spec:** [docs/superpowers/specs/2026-12-27-kuudra-suite-design.md](../specs/2026-12-27-kuudra-suite-design.md)

## Global Constraints

- **Target repo:** `C:\Users\Admin\Documents\Projects\Feet-Horizon` only; never modify `C:\Users\Admin\Documents\Projects\Feet`.
- **Clean-room rule:** Never copy code from IQ, Phantom Addons, or GPL-3 mods.
- **Pinned Horizon build:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (`Nightly compatibility: portable`, zero `[[native.mixin]]`, never add `rust-toolchain.toml`).
- **No external crates:** Keep `Cargo.toml` dependencies unchanged (`horizon-mod-api` only).
- **Exclusions:** Exclude `Auto GFS`, `Vesuvius Solver`, `Anky Tick Timer`, and third-party profile backends (`phantomaddonsapi.com`, `sky.shiiyu.moe`, raw Hypixel profiles >1 MiB).
- **Opt-in defaults:** All 5 new modules and all opt-in automation toggles (auto `/pc` callouts, auto-requeue, auto-kick) default to **off**.
- **Party-chat throttle:** All automated chat/commands route through `PartyChatOutbox` (`>= 1_000 ms` gap + dedup).
- **Pure logic split:** Zero `mod_api` imports in `state.rs`, `waypoints_data.rs`, `supplies.rs`, `pearls.rs`, `build.rs`, `reminders.rs`, `p5_timer.rs`, `hit_indicator.rs`, `trackers.rs`, `qol.rs` (file I/O adapters take `&dyn ConfigFiles` in thin wrappers matching `core/prices.rs`).
- **Concurrency & hot path:** Recover poisoned mutexes with `unwrap_or_else(|e| e.into_inner())`; check `in_kuudra` / module enabled first and allocate nothing when idle.
- **Verification commands (PowerShell 5.1, no `&&`/`||`):** `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo horizon-mod check --uses`, `cargo horizon-mod build`. Never run `horizon-launcher native-build ... --trust-native-code` without explicit user approval.
- **Git discipline:** 1 commit per completed slice (Tasks 1–6).

## Review Focus

1. **Mid-run disconnect / level unload / lobby swap:** Must reset all volatile phase, supply, pearl, build, fresh, stun, and split-in-progress state cleanly while preserving persisted PBs, profit totals, 60-chest count, and Shitter List (`Task 1`, `Task 5`).
2. **Server TPS jitter (5–20 TPS):** Pearl throw timers and Rend/Backbone/Bonemerang tick windows must clamp TPS into `[5.0, 20.0]` and never yield `NaN`, `inf`, or negative durations (`Task 2`, `Task 4`).
3. **Duplicate or out-of-order chat lines / repeated tab reads:** Fresh procs, supply recoveries, chest completions, and Croesus/tab chest counts must be idempotent and never double-count or bypass the 1,000 ms outbox gap (`Task 1`, `Task 3`, `Task 5`).
4. **Malformed / partial / NaN `kuudra-waypoints.json`:** Missing fields, wrong JSON types, or non-finite coordinates must fall back per-field to built-in defaults without panicking (`Task 1`).
5. **Input blocker phase scoping & safety yield:** Pickobulus, Atomsplit, Boss Jump, Lava Teleport, Menu Slot, and Cannon Auto Close must strictly require `in_kuudra` AND the exact Kuudra phase, and Boss Jump Blocker must yield immediately when `P5TimerState` reports an active `JUMP!` Danger Zone (`Task 6`).

---

### Task 1 (Slice 1): Shared `KuudraRunState`, Coordinate Tables & `KuudraSupplies`

**Deliverables:** Update `AGENTS.md` (Q7=C opt-in Kuudra exception), add shared phase/tier state machine & `PartyChatOutbox`, add built-in Kuudra coordinate presets + `kuudra-waypoints.json` loader (`/feet kuudra reload`), implement `kuudra_supplies` covering `MOD_FEATURES.md` rows #1–#11 (supply/pile/drop-off beacons, Crate Priority, 0/6 progress & pickup timers, placement efficiency, Smooth Crate Pickup bar, No Pre & 2nd Supply alerts, Already Picking / Supply Dropped / Custom Recovery msg, Giant Hitbox & Pull Predictor, Tentacle Reach memory & Grab Warning).

**Files:**
- Modify: `AGENTS.md`
- Create: `src/features/kuudra/state.rs`
- Create: `src/features/kuudra/waypoints_data.rs`
- Create: `src/features/kuudra/supplies.rs`
- Modify: `src/features/kuudra/mod.rs`
- Modify: `src/core/hud.rs`, `src/core/ui.rs`, `src/core/commands.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `crate::core::text::clean_hypixel_text`, `crate::core::json::{JsonValue, parse_json}`, `crate::features::kuudra::reminders::{Pre, Pile}`
- Produces:
  - `state.rs`:
    - `pub enum KuudraTier { Basic, Hot, Burning, Fiery, Infernal }` (`from_sidebar_line(&str) -> Option<Self>`, `tier_index(self) -> usize`, `as_str(self) -> &'static str`)
    - `pub enum KuudraPhase { Idle, Supplies, Build, Stun, Dps, BossP4, BossP5, Finished }`
    - `pub struct KuudraRunState` (`pub phase: KuudraPhase`, `pub tier: Option<KuudraTier>`, `pub run_start_ms: Option<u64>`, `pub phase_start_ms: u64`, `pub phase_times_ms: [Option<u64>; 6]`, `pub outbox: PartyChatOutbox`, `on_chat(&mut self, plain: &str, now_ms: u64) -> Option<(KuudraPhase, KuudraPhase)>`, `on_level_unload(&mut self)`, `is_active(&self) -> bool`)
    - `pub struct PartyChatOutbox` (`enqueue(&mut self, key: impl Into<String>, msg: String, now_ms: u64) -> bool`, `poll(&mut self, now_ms: u64) -> Option<String>`, `clear(&mut self)`) — 1,000 ms minimum send gap + key dedup.
  - `waypoints_data.rs`:
    - `pub const KUUDRA_WAYPOINTS_REL_PATH: &str = "feet/kuudra-waypoints.json";`
    - `pub struct KuudraWaypoints` (fields: `drop_off: [[f64; 3]; 6]`, `piles: [[f64; 3]; 7]`, `pearl_spots: Vec<PearlSpot>`, `etherwarp_spots: Vec<[f64; 3]>`, `stun_spot: [f64; 3]`, `dps_spots: Vec<[f64; 3]>`, `skip_spot: [f64; 3]`, `ichor_spot: [f64; 3]`, `right_peak_block: [i32; 3]`, `tentacle_spots: Vec<[f64; 3]>`)
    - `impl Default for KuudraWaypoints`
    - `pub fn parse_waypoints_json(raw: &str) -> KuudraWaypoints`
    - `pub fn load_kuudra_waypoints(files: &dyn ConfigFiles) -> KuudraWaypoints`
  - `supplies.rs`:
    - `pub struct GiantEntity { pub id: u32, pub pos: [f64; 3], pub bbox: [[f64; 3]; 2] }`
    - `pub struct SupplyCrate { pub id: u32, pub pos: [f64; 3], pub carried: bool }`
    - `pub struct TentacleSample { pub pos: [f64; 3], pub seen_ms: u64 }`
    - `pub struct SuppliesConfig` (toggles for beacons, priority HUD, progress HUD, smooth pickup, no_pre_chat, second_supply_chat, custom_recovery_msg, giant_hitbox, tentacle_warn, through_walls)
    - `pub struct SuppliesState` (`on_run_reset(&mut self)`, `on_chat(&mut self, plain: &str, player_pos: Option<[f64; 3]>, now_ms: u64, cfg: &SuppliesConfig, outbox: &mut PartyChatOutbox)`, `on_entities(&mut self, crates: Vec<SupplyCrate>, giants: Vec<GiantEntity>, tentacles: Vec<[f64; 3]>, player_pos: [f64; 3], now_ms: u64)`, `crate_priority_order(&self, player_pos: [f64; 3]) -> Vec<(usize, f64)>`, `giant_pull_warning(&self, player_pos: [f64; 3]) -> bool`, `tentacle_danger(&self, player_pos: [f64; 3], now_ms: u64) -> Option<f64>`, `progress_lines(&self) -> Vec<String>`, `smooth_pickup_ratio(&self, now_ms: u64) -> Option<f32>`)
  - `mod.rs`: `pub fn scan_kuudra_world(host: &dyn ClientHost, player_pos: [f64; 3]) -> KuudraWorldSnapshot` (single scan covering Kuudra, arrows, players, giants, supply crates, armor stands, tentacles, cannons).

- [ ] **Step 1: Write failing unit & replay tests in `state.rs`, `waypoints_data.rs`, and `supplies.rs`**
  - `state::tests::full_run_transitions_and_level_unload_resets`: replay Elle start -> supplies -> build -> stun -> DPS -> P4 -> P5 -> kill, verify exact `KuudraPhase` sequence and `on_level_unload` clearing volatile state.
  - `state::tests::outbox_enforces_one_second_gap_and_dedups_keys`: enqueue 3 messages at `t=0`, duplicate key rejected, `poll(0)` returns msg 1, `poll(999)` returns `None`, `poll(1_000)` returns msg 2.
  - `waypoints_data::tests::malformed_partial_and_nan_json_falls_back_to_defaults`: test invalid JSON, `{"stun_spot": [NaN, 1, 2]}`, and partial override; assert no panic, valid fields override, bad fields keep defaults.
  - `supplies::tests::phase1_replay_tracks_six_supplies_timers_and_no_pre`: replay 6 recoveries with duplicate chat line; assert count stops at 6, pickup times recorded once, No Pre & 2nd Supply outbox alerts fire once each, custom recovery message formats `{count}` and `{time}`.
  - `supplies::tests::crate_priority_giant_pull_and_tentacle_reach_geometry`: assert nearest uncarried crate ranks first, player inside giant pull radius triggers warning, tentacle spot memory flags danger within reach and expires after timeout.

- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test features::kuudra::`
  - Expected: FAIL (modules not declared/defined).

- [ ] **Step 3: Update `AGENTS.md` and implement `state.rs`, `waypoints_data.rs`, `supplies.rs`**
  - Add concise Q7=C opt-in Kuudra exception bullet in `AGENTS.md` (explicitly noting all opt-in toggles default off, shared 1,000 ms outbox, Auto GFS excluded).
  - Implement minimal pure-Rust types & methods matching the Interfaces block above.

- [ ] **Step 4: Extend `mod.rs`, register `kuudra_supplies` in `core/ui.rs` + HUDs in `core/hud.rs` + `/feet kuudra reload` in `core/commands.rs`, and wire `src/lib.rs`**
  - New HUD specs: `KUUDRA_SUPPLY_PROGRESS_HUD`, `KUUDRA_CRATE_PRIORITY_HUD`, `KUUDRA_PICKUP_BAR_HUD`, `KUUDRA_SUPPLY_ALERT_HUD`.
  - Reuse `scan_kuudra_world` inside `client_tick_post` so no extra entity scans are added.
  - Render beacons/hitboxes with `WorldDepth::Always` when `through_walls` is true (default `true`), else `WorldDepth::Tested`.
  - Update `core/ui.rs` test asserting `Category::Kuudra` module count (`5` after Slice 1).

- [ ] **Step 5: Verify Slice 1**
  - Run: `cargo test; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo horizon-mod check --uses }; cargo horizon-mod build`
  - Expected: all tests pass, 0 clippy warnings in `feet`, `Nightly compatibility: portable`, `Built .\target/horizon-mod\feet.hmod`.

- [ ] **Step 6: Update `PORT.md` & `RECAP.md` and commit Slice 1**
  - `git add -A; git commit -m "kuudra(slice1): add KuudraRunState, waypoints data, and KuudraSupplies"`

---

### Task 2 (Slice 2): `KuudraPearls` — Dynamic Pearl Waypoints, Throw Timers, Double Pearl, Cancel Helper, Etherwarp & Waypoint Lines

**Deliverables:** Implement `kuudra_pearls` covering `MOD_FEATURES.md` rows #12–#16: dynamic stand/landing Pearl Waypoints based on player pre-spot, TPS/ping-compensated throw countdown, Double Pearl warning, Pearl Cancel helper, Etherwarp waypoints, and Waypoint lines/tracers.

**Files:**
- Create: `src/features/kuudra/pearls.rs`
- Modify: `src/features/kuudra/mod.rs`, `src/core/hud.rs`, `src/core/ui.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `KuudraPhase`, `KuudraWaypoints`, `Pre`
- Produces:
  - `pub struct PearlSpot { pub pre: Pre, pub stand: [f64; 3], pub target: [f64; 3], pub base_ticks: f32, pub double_pearl: bool }`
  - `pub struct PearlCue { pub target: [f64; 3], pub ticks_remaining: f32, pub seconds_remaining: f32, pub throw_now: bool, pub is_double: bool }`
  - `pub struct PearlsState` (`reset(&mut self)`, `update_tps(&mut self, tps: f32)`, `active_pearl_cue(&self, player_pos: [f64; 3], ping_ms: u64, waypoints: &KuudraWaypoints) -> Option<PearlCue>`, `on_pearl_thrown(&mut self, now_ms: u64, pos: [f64; 3]) -> bool` [returns true for double-pearl warning], `cancel_helper_offset(&self, pearl_pos: [f64; 3], target: [f64; 3]) -> [f64; 3]`, `etherwarp_targets<'a>(&self, waypoints: &'a KuudraWaypoints, phase: KuudraPhase) -> &'a [[f64; 3]]`, `waypoint_lines(&self, from: [f64; 3], cue: Option<&PearlCue>, ew: &[[f64; 3]]) -> Vec<([f64; 3], [f64; 3])>`)

- [ ] **Step 1: Write failing unit tests in `pearls.rs`**
  - `pearls::tests::selects_stand_spot_and_compensates_tps_and_ping`: verify 20 TPS vs 12 TPS vs clamped 5 TPS (plus 0 / NaN TPS clamped safely to 5.0/20.0) and ping offset produce finite non-negative `ticks_remaining` and `seconds_remaining`.
  - `pearls::tests::detects_double_pearl_throw_within_window`: throw twice within 400 ms → second returns `true`; throw after 1,500 ms → returns `false`.
  - `pearls::tests::cancel_helper_and_etherwarp_phase_gating`: verify cancel offset points from pearl back toward target, etherwarp targets only active in `Supplies`/`Stun`, waypoint lines empty when disabled or idle.

- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test features::kuudra::pearls::`
  - Expected: FAIL.

- [ ] **Step 3: Implement `src/features/kuudra/pearls.rs`**

- [ ] **Step 4: Register `kuudra_pearls` in `core/ui.rs`, add `KUUDRA_PEARL_HUD` in `core/hud.rs`, wire `client_packet_send` (pearl throw detection), `submit_custom_geometry` (`WorldDepth::Always` default + `through_walls` toggle), and `render_gui_post` in `src/lib.rs`**
  - Update `Category::Kuudra` module count test (`6`).

- [ ] **Step 5: Verify Slice 2**
  - Run: `cargo test; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo horizon-mod check --uses }; cargo horizon-mod build`

- [ ] **Step 6: Update `PORT.md` & `RECAP.md` and commit Slice 2**
  - `git add -A; git commit -m "kuudra(slice2): add KuudraPearls waypoints, TPS timers, and tracers"`

---

### Task 3 (Slice 3): `KuudraBuild` — Build Progress + ETA, Build Helper Waypoints, Fresh System, Elle & Ballista Sound

**Deliverables:** Implement `kuudra_build` covering `MOD_FEATURES.md` rows #17–#25: Build Progress HUD (%, fresh count, ETA), color-coded Build Helper Waypoints (red→orange→yellow→green), Fresh party message (with %), overhead fresh timers, personal Fresh countdown HUD, Fresh player highlight (`render_living_tint`), Elle highlight & hide Elle dialogue, Ballista build sound replace, Lucky Build tracker.

**Files:**
- Create: `src/features/kuudra/build.rs`
- Modify: `src/features/kuudra/mod.rs`, `src/core/hud.rs`, `src/core/ui.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `KuudraPhase`, `KuudraWaypoints`, `PartyChatOutbox`, `clean_hypixel_text`
- Produces:
  - `pub fn build_pile_color(pct: f32) -> u32` (0–24% red, 25–49% orange, 50–74% yellow, 75–100% green)
  - `pub fn is_elle_spam_dialogue(plain: &str) -> bool`
  - `pub fn is_ballista_build_sound(sound_id: &str) -> bool`
  - `pub struct BuildState` (`reset(&mut self)`, `update_progress(&mut self, overall_pct: f32, piles: [Option<f32>; 7], now_ms: u64)`, `eta_seconds(&self) -> Option<f32>`, `on_chat(&mut self, plain: &str, self_name: Option<&str>, now_ms: u64, send_fresh_msg: bool, outbox: &mut PartyChatOutbox) -> bool`, `is_player_fresh(&self, name: &str, now_ms: u64) -> Option<f32>`, `self_fresh_remaining(&self, now_ms: u64) -> Option<f32>`, `fresh_count(&self) -> usize`, `hud_lines(&self, now_ms: u64) -> Vec<String>`)

- [ ] **Step 1: Write failing unit tests in `build.rs`**
  - `build::tests::pile_color_thresholds_progress_red_to_green`: assert colors at 0%, 30%, 60%, 95%.
  - `build::tests::eta_computed_from_rate_and_clamps_when_stalled`: progress 20% at `t=0`, 60% at `t=10_000` → ETA ≈ 10.0 s; stalled rate → `None`.
  - `build::tests::fresh_message_dedups_and_expires_after_ten_seconds`: self fresh triggers outbox message once with build %, duplicate within 2 s ignored, overhead timer counts down and expires at 10 s.
  - `build::tests::elle_dialogue_filter_and_ballista_sound_match`: verify repetitive Elle lines suppressed while run-start/phase lines kept; ballista build sound replaced cleanly.

- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test features::kuudra::build::`
  - Expected: FAIL.

- [ ] **Step 3: Implement `src/features/kuudra/build.rs`**

- [ ] **Step 4: Register `kuudra_build` in `core/ui.rs`, add `KUUDRA_BUILD_HUD` & `KUUDRA_FRESH_HUD` in `core/hud.rs`, wire `render_living_tint` (Fresh & Elle), `render_name_tag` (overhead fresh countdown), `play_sound` (Ballista replace), `client_chat_received` (hide Elle dialogue + fresh/lucky build), `submit_custom_geometry` (pile waypoints), and `render_gui_post` in `src/lib.rs`**
  - Update `Category::Kuudra` module count test (`7`).

- [ ] **Step 5: Verify Slice 3**
  - Run: `cargo test; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo horizon-mod check --uses }; cargo horizon-mod build`

- [ ] **Step 6: Update `PORT.md` & `RECAP.md` and commit Slice 3**
  - `git add -A; git commit -m "kuudra(slice3): add KuudraBuild HUD, ETA, fresh timers, Elle & sound tweaks"`

---

### Task 4 (Slice 4): Extend `KuudraReminders`, `KuudraP5Timer` & `KuudraHitIndicator` (Stun, Boss P4/P5, Rend/Backbone & Abilities)

**Deliverables:** Cover `MOD_FEATURES.md` rows #26–#40 by extending the 3 existing Kuudra modules:
- `reminders.rs`: Stun Waypoints/Preview & Stun Reminder, Mount Timer, Fast DPS Warning, DPS/Skip Waypoints, Tux Warning.
- `p5_timer.rs`: Kuudra HP Bossbar/Health Display & Distance, Kuudra Hitbox / ESP / Predicted Outline, Kuudra Direction HUD/Alert, Right Peak Block Highlight (`WorldDepth::Tested`), Solo Detector / Announcer.
- `hit_indicator.rs`: Rend Damage Alert & Pull Attribution, Backbone Progress Bar, Bonemerang Timing Assist, Mana Drain Stack Tracker/Notify, Ichor Pool Waypoint & Radius (`WorldDepth::Tested`), Fire Veil Ring Overlay (`WorldDepth::Tested`), Hollow Wand / Ability Announce, Archfiend Helmet Tracker.

**Files:**
- Modify: `src/features/kuudra/reminders.rs`
- Modify: `src/features/kuudra/p5_timer.rs`
- Modify: `src/features/kuudra/hit_indicator.rs`
- Modify: `src/core/hud.rs`, `src/core/ui.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `KuudraPhase`, `KuudraWaypoints`, `PartyChatOutbox`, `KuudraEntityInfo`
- Produces:
  - `reminders.rs`: `pub fn is_tuxedo_chestplate(item_id: &str) -> bool`, `mount_timer_remaining(&self, now_ms: u64) -> Option<f32>`, `fast_dps_warning(&self, phase: KuudraPhase, kuudra_hp_pct: f32) -> bool`, `stun_reminder_active(&self, phase: KuudraPhase, build_pct: f32) -> bool`
  - `p5_timer.rs`: `pub enum KuudraDirection { Front, Back, Left, Right }`, `pub fn kuudra_direction(pos: [f64; 3]) -> KuudraDirection`, `pub fn kuudra_hp_summary(hp: f32, max_hp: f32) -> (f32, u32)`, `pub fn kuudra_distance(player_pos: [f64; 3], kuudra_pos: [f64; 3]) -> f64`, `pub fn predicted_kuudra_bbox(bbox: [[f64; 3]; 2], vel: [f64; 3], lookahead_ticks: f64) -> [[f64; 3]; 2]`, `solo_announced(&mut self, outbox: &mut PartyChatOutbox, now_ms: u64)`
  - `hit_indicator.rs`: `pub struct BackboneState`, `pub struct RendHit { pub damage: f64, pub time_since_boss_ms: u64, pub attributed_player: Option<String> }`, `pub fn evaluate_bonemerang_window(tps: f32, elapsed_ticks: f32) -> (bool, f32)`, `pub fn parse_ability_announce(plain: &str) -> Option<&'static str>`, `pub fn is_archfiend_helmet(item_id: &str) -> bool`, `fire_veil_remaining(&self, now_ms: u64) -> Option<f32>`, `mana_drain_stacks(&self, now_ms: u64) -> Option<(u32, f32)>`, `ichor_active_radius(&self, now_ms: u64) -> Option<([f64; 3], f64, f32)>`

- [ ] **Step 1: Write failing unit tests across `reminders.rs`, `p5_timer.rs`, and `hit_indicator.rs`**
  - `reminders::tests::stun_reminder_mount_timer_fast_dps_and_tux_warning`
  - `p5_timer::tests::direction_quadrants_hp_distance_predicted_bbox_and_solo_announce`
  - `hit_indicator::tests::rend_attribution_backbone_progress_and_bonemerang_tps_clamp`
  - `hit_indicator::tests::mana_drain_ichor_radius_fire_veil_abilities_and_archfiend`

- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test features::kuudra::`
  - Expected: FAIL.

- [ ] **Step 3: Implement extensions in `reminders.rs`, `p5_timer.rs`, `hit_indicator.rs`**

- [ ] **Step 4: Add new HUD specs (`KUUDRA_HP_HUD`, `KUUDRA_DIRECTION_HUD`, `KUUDRA_BACKBONE_HUD`, `KUUDRA_FIRE_VEIL_HUD`, `KUUDRA_MOUNT_HUD`, `KUUDRA_MANA_DRAIN_HUD`), extend settings in `core/ui.rs`, and wire `submit_custom_geometry` (depth-tested for Ichor radius, Fire Veil ring, Right Peak block; `Always` default + `through_walls` for Kuudra hitbox/predicted outline, stun/DPS/skip/Bonemerang) and `render_gui_post` in `src/lib.rs`**

- [ ] **Step 5: Verify Slice 4**
  - Run: `cargo test; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo horizon-mod check --uses }; cargo horizon-mod build`

- [ ] **Step 6: Update `PORT.md` & `RECAP.md` and commit Slice 4**
  - `git add -A; git commit -m "kuudra(slice4): extend reminders, P5 timer, and hit indicator with boss/DPS/ability tools"`

---

### Task 5 (Slice 5): `KuudraTrackers` — Phase Splits & PBs, Profit Tracker, 60-Chest Cap Counter & Notifications

**Deliverables:** Implement `kuudra_trackers` covering `MOD_FEATURES.md` rows #41–#44: Phase Split Timer & per-tier PBs (`kuudra-splits-pb.json`), Kuudra Profit Tracker (session/hourly/lifetime, sharing `PriceStore` & `CroesusProfit`, `kuudra-profit.json`), 60-Chest Cap Counter with Croesus/tab-list idempotent sync & milestone party reminders (`kuudra-chests.json`), Kuudra Phase & Misc Notifications, plus `/feet kuudra pb|chests|profit reset`.

**Files:**
- Create: `src/features/kuudra/trackers.rs`
- Modify: `src/core/hud.rs`, `src/core/ui.rs`, `src/core/commands.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `KuudraPhase`, `KuudraTier`, `KuudraRunState`, `PartyChatOutbox`, `PriceStore`, `ChestPreview`, `ConfigFiles`
- Produces:
  - `pub struct SplitPbStore` (per-tier best total & phase splits, JSON round-trip)
  - `pub struct ProfitStats` (`runs: u32`, `total_profit: f64`, `total_play_ms: u64`, `hourly_rate(&self) -> f64`)
  - `pub struct ChestCounterState` (`count: u32`, `const CAP: u32 = 60`, `sync_from_tab(&mut self, tab_lines: &[String]) -> bool`, `record_completion_once(&mut self, run_id: u64, outbox: &mut PartyChatOutbox, remind: bool, now_ms: u64) -> bool`)
  - `pub struct KuudraTrackersState` (`load(&mut self, files: &dyn ConfigFiles)`, `save_if_dirty(&mut self, files: &dyn ConfigFiles)`, `on_phase_transition(&mut self, from: KuudraPhase, to: KuudraPhase, tier: KuudraTier, now_ms: u64, run: &KuudraRunState, notify: bool)`, `record_chest_profit(&mut self, preview: &ChestPreview, run_id: u64, now_ms: u64)`, `reset_profit(&mut self, lifetime: bool)`)

- [ ] **Step 1: Write failing unit & replay tests in `trackers.rs`**
  - `trackers::tests::full_five_phase_run_replay_updates_splits_and_pbs`: simulate full run, verify per-phase split deltas, pace estimate, PB update only when faster, and JSON round-trip.
  - `trackers::tests::profit_tracker_counts_once_computes_hourly_rate_and_persists`: record same `run_id` twice → counted once; verify session vs lifetime reset and JSON round-trip.
  - `trackers::tests::chest_counter_syncs_tab_and_emits_cap_reminder_once`: verify tab-list sync parses chest count, completion increments idempotently, 60/60 emits reminder once.
  - `trackers::tests::level_unload_preserves_persisted_stats`: assert unload clears active run splits only and keeps PB/profit/chest count intact.

- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test features::kuudra::trackers::`
  - Expected: FAIL.

- [ ] **Step 3: Implement `src/features/kuudra/trackers.rs`**

- [ ] **Step 4: Register `kuudra_trackers` in `core/ui.rs`, add `KUUDRA_SPLITS_HUD`, `KUUDRA_PROFIT_HUD`, `KUUDRA_CHEST_COUNTER_HUD`, `KUUDRA_NOTIF_HUD` in `core/hud.rs`, add `/feet kuudra pb|chests|profit reset` in `core/commands.rs`, and wire `src/lib.rs`**
  - Update `Category::Kuudra` module count test (`8`).

- [ ] **Step 5: Verify Slice 5**
  - Run: `cargo test; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo horizon-mod check --uses }; cargo horizon-mod build`

- [ ] **Step 6: Update `PORT.md` & `RECAP.md` and commit Slice 5**
  - `git add -A; git commit -m "kuudra(slice5): add KuudraTrackers splits, PBs, profit, and 60-chest counter"`

---

### Task 6 (Slice 6): `KuudraQol` — Shop Cleaner, Input Blockers, Visual Hiders, Cannon Hitboxes, Shitter List & Auto Requeue

**Deliverables:** Implement `kuudra_qol` covering `MOD_FEATURES.md` row #45: Block Useless Perks / Shop Cleaner (`host.set_screen_slot(_, None)`), Shop Keybinds & Middle Click Shop, Block Pickobulus, Atomsplit Blocker, Boss Jump Blocker (yields during JUMP! Danger Zone!), Lava Teleport Blocker, Menu Slot Blocker, Cannon Hitboxes & Cannon Auto Close (`host.close_screen`), Hide Kuudra Damage Title / Vanilla Boss Bar / Explosions / Mob Nametags / Useless Armor Stands / Kuudra Mob Scale, local Shitter List (`kuudra-shitter-list.json`, `/feet kuudra shitter add|remove|list`) + PF lore/join-chat match & opt-in auto-kick, Kuudra Auto Requeue.

**Files:**
- Create: `src/features/kuudra/qol.rs`
- Modify: `src/core/ui.rs`, `src/core/commands.rs`, `src/lib.rs`

**Interfaces:**
- Consumes: `KuudraPhase`, `KuudraTier`, `PartyChatOutbox`, `ConfigFiles`
- Produces:
  - `pub const USELESS_PERKS: &[&str]` (`"Steady Hands"`, `"Bomberman"`, `"Auto Revive"`, `"Human Cannonball"`, `"Elle's Lava Rod"`, `"Elle's Pickaxe"`)
  - `pub fn is_useless_perk_slot(name: &str) -> bool`
  - `pub fn should_block_pickobulus(in_kuudra: bool, phase: KuudraPhase, held_id: Option<&str>) -> bool`
  - `pub fn should_block_atomsplit(in_kuudra: bool, phase: KuudraPhase, held_id: Option<&str>) -> bool`
  - `pub fn should_block_boss_jump(in_kuudra: bool, phase: KuudraPhase, in_danger_zone: bool) -> bool`
  - `pub fn should_block_lava_teleport(in_kuudra: bool, in_lava: bool, held_id: Option<&str>) -> bool`
  - `pub fn should_auto_close_cannon(in_kuudra: bool, screen_title: &str) -> bool`
  - `pub fn should_hide_gui_layer(in_kuudra: bool, layer_id: &str, hide_boss_bar: bool, hide_title: bool) -> bool`
  - `pub fn should_hide_armor_stand(in_kuudra: bool, custom_name: Option<&str>) -> bool`
  - `pub fn should_cancel_explosion_particle(in_kuudra: bool, particle_id: &str) -> bool`
  - `pub struct ShitterList` (`add(&mut self, name: &str, reason: String) -> bool`, `remove(&mut self, name: &str) -> bool`, `find(&self, name: &str) -> Option<&str>`, `check_pf_lore(&self, lore: &[String]) -> Option<String>`, `load(&mut self, files: &dyn ConfigFiles)`, `save_if_dirty(&mut self, files: &dyn ConfigFiles)`)
  - `pub struct RequeueState` (`on_run_end(&mut self, tier: KuudraTier, now_ms: u64, delay_secs: u64, enabled: bool)`, `on_party_leave(&mut self)`, `poll_command(&mut self, now_ms: u64) -> Option<String>`)

- [ ] **Step 1: Write failing unit tests in `qol.rs`**
  - `qol::tests::useless_perk_filter_matches_all_six_perks`
  - `qol::tests::input_blockers_strictly_gate_on_kuudra_and_phase`: assert every blocker returns `false` outside Kuudra and in wrong phases, and `should_block_boss_jump` returns `false` when `in_danger_zone == true`.
  - `qol::tests::visual_hider_predicates_filter_only_in_kuudra`
  - `qol::tests::shitter_list_roundtrip_case_insensitive_and_pf_lore_match`
  - `qol::tests::auto_requeue_waits_delay_and_cancels_on_leave`

- [ ] **Step 2: Run tests to verify failure**
  - Run: `cargo test features::kuudra::qol::`
  - Expected: FAIL.

- [ ] **Step 3: Implement `src/features/kuudra/qol.rs`**

- [ ] **Step 4: Register `kuudra_qol` in `core/ui.rs`, add `/feet kuudra shitter add|remove|list` in `core/commands.rs`, and wire `host.set_screen_slot`, `container_mouse_input_pre`, `client_click_input`, `key_mapping_pre`, `host.close_screen`, `gui_layer_pre`, `client_particle_added`, `render_name_tag`, `render_living_pre`, `living_model_posed`, `submit_custom_geometry` (cannon hitboxes), and `client_chat_received` in `src/lib.rs`**
  - Update `Category::Kuudra` module count test (`9`).

- [ ] **Step 5: Verify Slice 6**
  - Run: `cargo test; if ($LASTEXITCODE -eq 0) { cargo clippy --all-targets -- -D warnings }; if ($LASTEXITCODE -eq 0) { cargo horizon-mod check --uses }; cargo horizon-mod build`

- [ ] **Step 6: Update `PORT.md` & `RECAP.md` and commit Slice 6**
  - `git add -A; git commit -m "kuudra(slice6): add KuudraQol shop cleaner, blockers, hiders, shitter list & requeue"`

---

## Self-Review Check

- **Spec coverage:** All 45 in-scope features in `docs/superpowers/specs/2026-12-27-kuudra-suite-design.md` map 1:1 to Tasks 1–6 (`#1–#11` → Task 1, `#12–#16` → Task 2, `#17–#25` → Task 3, `#26–#40` → Task 4, `#41–#44` → Task 5, `#45` → Task 6). Exclusions (`Auto GFS`, `Vesuvius Solver`, `Anky Tick Timer`, external profile APIs) are explicitly excluded.
- **No placeholders:** Zero `TBD` or `TODO` markers; every file path, struct/function signature, config path, and command is pinned.
- **Type consistency:** `KuudraPhase`, `KuudraTier`, `KuudraRunState`, `PartyChatOutbox`, `KuudraWaypoints`, and `ConfigFiles` signatures are consistent across Tasks 1–6.
- **Review Focus coverage:** Every one of the 5 failure modes has an explicit test pinned in its owning task.
