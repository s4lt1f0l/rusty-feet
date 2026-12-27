# Feet-Horizon Port Ledger

Tracks all **31 registered modules** from Feet (`0.41.0`, Fabric 26.3) ported to Horizon (`0342a42`, MC 26.4.1).

- **Strategy:** Option A — 100% portable (`horizon-mod-api` only, zero `[[native.mixin]]` unless approved).
- **Status key:** `planned` · `in_progress` · `coded` (unit tests + build pass, untested in game) · `done` (verified in game) · `blocked`

## Phase 0 & Phase 1 — Barebone & Core Backbone

| Item | Horizon API Home | Status |
|---|---|---|
| Barebone `/feet`, HUD banner, SDK check | `register_client_commands`, `command`, `render_gui_post`, `chat_line` | done |
| Phase 1B core backbone (`text`, `protocol`, `location`, `party`, `ticks`, `http`, `prices`, `render3d`, `/feet prices`) | `client_session` (`sidebar`, `tab_list`, `titles`, `boss_bars`, `server`, `latency`, `brand`), `client_packet`, `client_chat_received`, `http_get`/`client_http_response`, `client_connection_init`/`logging_out`, `client_level_load`/`unload`, `submit_custom_geometry`, `WorldDrawContext` | coded |

## Modules (1–31)

| # | Module | Category | Phase | Horizon API Home | Status |
|---|---|---|---|---|---|
| 1 | `ClickGUIModule` | UI | 1A | `mod_screen_open`, `screen_render_post`, `screen_mouse_*`, `screen_key_*`, `screen_char_typed_pre`, `config_files`, `register_key_mapping` | done |
| 2 | `Clock` | SkyBlock | 2 | `client_chat_received` | coded |
| 3 | `CpsCounter` | Render | 2 | `mouse_button_post`, `render_gui_post` | coded |
| 4 | `SendCoords` | SkyBlock | 2 | `input_key`, `raycast`, `send_chat` | coded |
| 5 | `Ragnarock` | SkyBlock | 2 | `play_sound`, `client_chat_received`, `set_title`, `play_local_sound`, `render_gui_post` | coded |
| 6 | `UltraRareBookAlert` | SkyBlock | 2 | `screen_menu`, `menu_slot`, `screen_render_post`, `play_local_sound`, `chat_line` | coded |
| 7 | `PartyCommands` | SkyBlock | 2 | `client_chat_received`, `core/party.rs`, `send_chat`, `chat_line_tagged` | coded |
| 8 | `CorpseProfit` | SkyBlock | 2 | `client_chat_received`, `core/prices.rs`, `config_files`, `TextHover` | coded |
| 9 | `ArmorStacks` | Kuudra | 3 | `client_session` (actionbar), `play_sound`, `local_equipment`, `render_gui_post` | coded |
| 10 | `KuudraP5Timer` | Kuudra | 3 | `client_session` (bossbar), `client_block_changed`, `client_chat_received`, `entities_in`, `client_living_snapshot`, `submit_custom_geometry`, `render_gui_post` | coded |
| 11 | `KuudraReminders` | Kuudra | 3 | `client_chat_received`, `living().effects`, `local_equipment`, `submit_custom_geometry`, `render_gui_post` | coded |
| 12 | `KuudraHitIndicator` | Kuudra | 3 | `client_packet_send`, `client_chat_received`, `play_sound`, `entities_in`, `client_living_snapshot`, `player.inventory`, `render_gui_post` | coded |
| 13 | `EtherwarpAim` | Dungeon | 4 | `local_held_stack`, `block_collision`, `camera`, `WorldDrawContext` | planned |
| 14 | `Navigation` | SkyBlock | 4 | `core/http.rs`, `/nav`, `WorldDrawContext` | planned |
| 15 | `CorpsePathfinder` | SkyBlock | 4 | `client_chunk_load`, `client_block_changed`, `client_living_snapshot`, `WorldDrawContext` | planned |
| 16 | `RouteGuide` | Dungeon | 4 | `assets/rooms.json`, `WorldScan`, `WorldDrawContext` | planned |
| 17 | `CruxTalisman` | Rift | 4 | `client_chat_received`, `local_player`, `render_gui_post` | planned |
| 18 | `DanceRoomHelper` | Rift | 4 | `core/protocol.rs`, `block_collision`, `render_gui_post` | planned |
| 19 | `EnigmaSouls` | Rift | 4 | `WorldDrawContext` (depth-tested) | planned |
| 20 | `MirrorverseParkour` | Rift | 4 | `WorldDrawContext` (depth-tested) | planned |
| 21 | `VampireSlayer` | Rift | 4 | `client_living_snapshot`, `client_display_text`, `play_sound`, `WorldDrawContext` (depth-tested) | planned |
| 22 | `ArmorHud` | Render | 4 | `local_player` worn slots, `DrawContext::item_stack` | planned |
| 23 | `MobHealthBars` | Render | 4 | `client_living_snapshot`, `WorldDrawContext::text` / `project` | planned |
| 24 | `CroesusProfit` | SkyBlock | 5 | `screen_render_foreground`/`post`, `menu_slot`, `menu_slot_boxes`, `core/prices.rs` | planned |
| 25 | `SackValue` | SkyBlock | 5 | `screen_render_post`, `menu_slot`, `core/prices.rs` | planned |
| 26 | `MagicalPower` | SkyBlock | 5 | `assets/accessories.json`, `core/prices.rs`, `core/http.rs`, `screen_render_post` | planned |
| 27 | `ItemList` | SkyBlock | 5 | SkyHanni/NEU cache, `screen_render_post`, `screen_exclusion_areas`, `render_tooltip_gather_components` | planned |
| 28 | `DyePreview` | SkyBlock | 5 | `mod_screen_open`, `DrawContext::item_stack` | planned |
| 29 | `TimecharmGuide` | Rift | 5 | `core/http.rs`, `screen_render_post`, `WorldDrawContext` (depth-tested) | planned |
| 30 | `PeachBlossom` | Render | 6 | `client_particle_added`, `register_particle_providers` | planned |
| 31 | `LavaReplacement` | Render | 6 | `register_fluid_models` / pack asset override | planned |
