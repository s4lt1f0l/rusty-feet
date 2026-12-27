# Feet-Horizon — Feature-by-Feature Porting Plan

Complete roadmap for porting all **31 registered modules** from Feet (`C:\Users\Admin\Documents\Projects\Feet`, Fabric `0.41.0`) to Horizon (MC `26.4.1`, native Rust `.hmod`), mapped against verified `horizon-mod-api` (`0342a42`) hooks in `.horizon/sdk/`.

## Pinned Environment

- **Repo:** `C:\Users\Admin\Documents\Projects\Feet-Horizon`
- **Upstream Fabric Repo (read-only spec):** `C:\Users\Admin\Documents\Projects\Feet` (`0.41.0`, BSD-3-Clause)
- **Horizon Build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Horizon Commit:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
- **Mixins Pin:** `4b21053b491513f3991272cca1898e39889de06c`
- **Launcher Instance:** `"Horizon"` (currently running `native-0342a42-976d4512c54f`)
- **Installed Skills** (`.agents/skills/`): `port-mod-to-horizon`, `rust-skills`

---

## Core Architecture Decisions

1. **Stay 100% Portable Across Horizon Nightlies (zero `[[native.mixin]]` by default):**
   - Everything in `.horizon/sdk/` (`0342a42`) covers Feet's hooks natively — including `client_packet_body` (scoreboard, tablist, bossbar, actionbar, titles, Hypixel Mod API payloads), `http_get` + `client_http_response`, `config_files`, `menu_slot` / `menu_slot_boxes` / `screen_hovered_stack`, `mod_screen_open`, `WorldDrawContext` (`lines`, `quads`, `beam`, `text`, depth-tested and no-depth), `register_fluid_models`, and `client_particle_added`.
   - Keeping zero `[[native.mixin]]` preserves **`Nightly compatibility: portable`** so Feet carries forward automatically across Horizon Nightlies instead of breaking daily. Ask before ever adding a mixin.
2. **Strict Pure-Logic / Thin-Adapter Split:**
   - Every feature puts its parsing, math, pricing, pathfinding, and state machine in a plain Rust module (`rules.rs`, zero `mod_api` imports) with `cargo test` unit tests.
   - Hook files (`mod.rs`) stay thin adapters translating Horizon events ↔ pure Rust rules.
   - Before porting each module, read both its Kotlin source in `Feet` and its `recap/<area>/<feature>.md` so known Fabric bugs (e.g., `mouseReleased` drops, `U+E000..=U+F8FF` container title glyphs) are fixed cleanly instead of ported.
3. **5-Second Dev Loop per Slice:**
   - `cargo test` → `cargo clippy --all-targets -- -D warnings` → `cargo horizon-mod check --uses` (confirm `portable`) → `horizon-launcher.exe native-build "C:\Users\Admin\Documents\Projects\Feet-Horizon" --instance "Horizon" --trust-native-code | Out-String` → update `PORT.md` (`coded` → `done` after in-game verification) & `RECAP.md`.
   - Note: `horizon-launcher native-build` compiles staged mods directly with `rustc`, so do **not** use `env!("CARGO_PKG_VERSION")` (use explicit string constants).

---

## Phase 0 — Barebone Scaffold & Toolchain (Done & Verified In Game)

- Installed `rustup` 1.29.3 / Rust 1.101.0 (`x86_64-pc-windows-msvc`), `wasm32-unknown-unknown`, and `cargo-horizon-mod` (rev `0342a42`).
- Installed `.agents/skills/port-mod-to-horizon` and `.agents/skills/rust-skills`.
- Built and verified `/feet`, `/feet status`, `/feet hud`, `/feet help`, and top-left `"Feet 0.1.0"` HUD in Horizon (`native-0342a42-976d4512c54f`).

---

## Phase 1 — Core Framework & UI Shell (Foundation)

Shared backbone under `src/core/`:

| Component | Replaces in Fabric | Verified `0342a42` Horizon API |
|---|---|---|
| `core/config.rs` | `ModuleConfig.kt` | `host.config_files()` — versioned JSON (`feet-config.json`), bounded/sanitized reads, proportional `rx`/`ry` HUD positions |
| `core/protocol.rs` | Mixins (`Connection`, `ClientPacketListener`, `BossBar`, `SynchedEntityData`) | `Hooks::client_packet_body` — pure-Rust decoder (unit-tested with byte fixtures) for scoreboard/teams, tablist, bossbar, actionbar, titles, `hypixel:location`/`party_info`, entity metadata |
| `core/location.rs` | `LocationUtils.kt`, `Island.kt` | Fed by `core/protocol.rs` + `client_level_load`/`unload`; strips Hypixel private-use glyphs (`U+E000..=U+F8FF`) |
| `core/http.rs` & `core/prices.rs` | `ItemPrices.kt`, `SkyHanniRepo.kt`, `HypixelProfiles.kt`, `SkyblockProfile.kt` | `host.http_get(url, token)` + `Hooks::client_http_response` + disk cache via `config_files()` |
| `core/hud.rs` | `HudLayer.kt`, `HudManager.kt`, `Toasts.kt`, `ScreenAlert.kt` | `Hooks::render_gui_post` + `DrawContext` + drag-to-move HUD Editor via `host.mod_screen_open("feet")` + `host.add_toast` / `set_title` |
| `core/ui.rs` (**#1 `ClickGUIModule`**) | `ui/` Compose ClickGUI | Native Rust ClickGUI on `mod_screen_open` + `screen_draw_v2` + `screen_mouse_*` / `screen_key_*` / `screen_char_typed_pre` (categories, collapsible sections, toggles, sliders, dropdowns, keybinds, search, HUD Editor button) |
| `core/render3d.rs` | `RenderUtils.kt`, `NoDepthFeatureRenderer.kt`, `PathRenderer.kt` | `Hooks::submit_custom_geometry` / `render_level_stage` + `WorldDrawContext` (`lines`, `quads`, `beam`, `text`, depth-tested & no-depth) |
| `core/commands.rs`, `core/party.rs`, `core/ticks.rs` | `MainCommand`, `NavigationCommand`, `PartyUtils`, `TickTasks`, `ServerUtils` | `register_client_commands`, `command`, `client_tick_post`, `client_chat_received` |
| `PORT.md` | Tracking ledger | Copied from `.agents/skills/port-mod-to-horizon/assets/PORT.md` tracking all 31 modules (`planned` / `coded` / `done`) |

---

## Phase 2 — Batch 1: Chat, Keybind & HUD Modules (7 Modules)

Fastest wins to exercise `config`, `location`, `prices`, `hud`, and `ClickGUI` end-to-end:

| # | Module | Horizon Hooks / APIs | Notes |
|---|---|---|---|
| 2 | `Clock` | `render_gui_post` | System/SkyBlock clock HUD |
| 3 | `CpsCounter` | `client_click_input`, `render_gui_post` | Rolling 1s LMB/RMB window |
| 4 | `SendCoords` | `input_key` / `key_mapping_pre`, `local_player`, `send_chat` | Explicit keybind only, 1 msg per press |
| 5 | `Ragnarock` | `client_chat_received`, `play_sound`, `render_gui_post` | Cast timer + strength HUD + optional party announce (default off) |
| 6 | `UltraRareBookAlert` | `client_chat_received`, `set_title` / `add_toast`, sound | Drop regexes unit-tested in `rules.rs` |
| 7 | `PartyCommands` | `client_chat_received`, `core/party.rs`, `send_chat` | `!pt`, `!warp`, `!allinv`, `!dt`, PF leader/requeue (user-accepted risk) |
| 8 | `CorpseProfit` | `client_chat_received`, `core/prices.rs`, `core/config.rs`, `Text` hover | Mineshaft corpse loot parser + hover breakdown + saved Session/All-Time HUD |

---

## Phase 3 — Batch 2: Kuudra Suite (4 Modules)

| # | Module | Horizon Hooks / APIs | Notes |
|---|---|---|---|
| 9 | `ArmorStacks` | `core/protocol.rs` (actionbar), `client_chat_received`, `render_gui_post` | Crimson/Terror/Hollow/Fervor/Aurora stack timer HUD |
| 10 | `KuudraP5Timer` | `core/protocol.rs` (bossbar), `client_chat_received`, `client_living_snapshot`, `render_gui_post` | P5 timer, Solo DPS, P5 countdown, P5 danger zone HUD |
| 11 | `KuudraReminders` | `core/protocol.rs`, `client_chat_received`, `render_gui_post` | Eaten Timer, Stomach Kuudra HP, phase/perk reminders |
| 12 | `KuudraHitIndicator` | `client_chat_received`, `play_level_sound_at_position`, `client_living_snapshot`, `render_gui_post` | Last Breath matching + optional party auto-send (default off) |

---

## Phase 4 — Batch 3: 3D World, Pathfinding, Dungeons & Rift (11 Modules)

Biggest Rust performance & unit-testing wins (`VoxelPathfinder`, `EtherwarpSim`, `WorldScan`, graph search):

| # | Module | Horizon Hooks / APIs | Notes |
|---|---|---|---|
| 13 | `EtherwarpAim` | `local_held_stack`, `block_collision`, `camera`, `WorldDrawContext` | Visual-only `EtherwarpSim` raycast + target block outline |
| 14 | `Navigation` | `core/http.rs` (SkyHanni graphs), `/nav`, `WorldDrawContext` | `IslandGraphs` + A*/Dijkstra + 3D path & target beam |
| 15 | `CorpsePathfinder` | `client_chunk_load`/`client_block_changed`, `client_living_snapshot`, `WorldDrawContext` | Pure-Rust 3D voxel A* + Held-Karp TSP (`VoxelPathfinder`) + live corpse scan |
| 16 | `RouteGuide` | `include_str!("../assets/rooms.json")`, `WorldScan`, `WorldDrawContext` | Dungeon room matching + Odin waypoint loader + 3D route lines |
| 17 | `CruxTalisman` | `client_chat_received`, `local_player` inventory, `render_gui_post` | Rift crux progress HUD |
| 18 | `DanceRoomHelper` | `core/protocol.rs` (titles/actionbar), `block_collision`, `render_gui_post` | Mirrorverse dance cue HUD |
| 19 | `EnigmaSouls` | `WorldDrawContext` (depth-tested) | Depth-tested only per Hypixel rule |
| 20 | `MirrorverseParkour` | `WorldDrawContext` (depth-tested) | Depth-tested block markers |
| 21 | `VampireSlayer` | `client_living_snapshot`, `client_display_text`, `play_sound`, `WorldDrawContext` (depth-tested) | Mania/Twinclaw/Steak/Ichor alerts & markers |
| 22 | `ArmorHud` | `local_player` worn slots, `DrawContext::item_stack` + `text` | Worn armor + durability HUD |
| 23 | `MobHealthBars` | `client_living_snapshot`, `WorldDrawContext::text` / `host.project` | World-projected HP bars |

---

## Phase 5 — Batch 4: Container Overlays, Tooltips & Custom Screens (6 Modules)

Powered by first-class `horizon-mod-api` container hooks (`menu_slot`, `menu_slot_boxes`, `menu_hovered_slot`, `screen_hovered_stack`, `screen_title`, `screen_render_foreground`/`post`, `render_tooltip_gather_components`, `mod_screen_open`):

| # | Module | Horizon Hooks / APIs | Notes |
|---|---|---|---|
| 24 | `CroesusProfit` | `screen_render_foreground`/`post`, `menu_slot`, `menu_slot_boxes`, `core/prices.rs` | Chest profit labels + best-chest slot highlight |
| 25 | `SackValue` | `screen_render_post`, `menu_slot`, `core/prices.rs` | Sack container value side breakdown |
| 26 | `MagicalPower` | `include_str!("../assets/accessories.json")`, `core/prices.rs`, `core/http.rs`, `screen_render_post` | Cheapest MP upgrades side panel |
| 27 | `ItemList` | SkyHanni/NEU repo cache, `screen_render_post`, `screen_exclusion_areas`, `render_tooltip_gather_components` | Searchable side panel beside containers + calculator + lore fixes |
| 28 | `DyePreview` | `mod_screen_open("feet")`, `screen_draw_v2`, `DrawContext::item_stack` | Standalone dye preview screen (Armor + Item tabs) |
| 29 | `TimecharmGuide` | `core/http.rs` (Hypixel API), `screen_render_post`, `WorldDrawContext` (depth-tested) | Rift Timecharm progress + side panel + answers + highlights |

---

## Phase 6 — Batch 5: Visual / Render Overrides (2 Modules)

| # | Module | Horizon Hooks / APIs | Notes |
|---|---|---|---|
| 30 | `PeachBlossom` | `client_particle_added`, `register_particle_providers` (or `WorldDrawContext` quads) | Custom falling blossom particles |
| 31 | `LavaReplacement` | `register_fluid_models` / pack asset override | Check portability first; ask before adding any `[[native.mixin]]` |

---

## Locked-In Decisions

1. **100% Portable first (Option A):** Use `horizon-mod-api` only (zero `[[native.mixin]]` by default), decoding scoreboard/tablist/bossbar/actionbar/titles via `client_packet_body` in `core/protocol.rs`. Ask before ever adding a `[[native.mixin]]`.
2. **Native Rust ClickGUI + HUD Editor:** Lightweight UI on Horizon's `DrawContext` (categories, collapsible sections, toggles, sliders, dropdowns, search, proportional drag HUD editor) rather than recreating Compose animations/custom GLSL shaders.
3. **Follow Phases 1 → 6 in order.**
