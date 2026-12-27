# Feet-Horizon Port Ledger

Tracks all **45 registered modules** (31 ported from Feet `0.41.0`, Fabric 26.3, 5 Kuudra Suite modules ported from IQ & Phantom Addons, `ProtectItem`, `SlotLocking`, plus 7 QoL modules) on Horizon (`0342a42`, MC 26.4.1).

- **Strategy:** Option A — 100% portable (`horizon-mod-api` only, zero `[[native.mixin]]` unless approved).
- **Status key:** `planned` · `in_progress` · `coded` (unit tests + build pass, untested in game) · `done` (verified in game) · `blocked`

## Phase 0 & Phase 1 — Barebone & Core Backbone

| Item | Horizon API Home | Status |
|---|---|---|
| Barebone `/feet`, HUD banner, SDK check | `register_client_commands`, `command`, `render_gui_post`, `chat_line` | done |
| Phase 1B core backbone (`text`, `protocol`, `location`, `party`, `ticks`, `http`, `prices`, `render3d`, `/feet prices`) | `client_session` (`sidebar`, `tab_list`, `titles`, `boss_bars`, `server`, `latency`, `brand`), `client_packet`, `client_chat_received`, `http_get`/`client_http_response`, `client_connection_init`/`logging_out`, `client_level_load`/`unload`, `submit_custom_geometry`, `WorldDrawContext` | coded |

## Modules (1–45)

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
| 10 | `KuudraP5Timer` | Kuudra | 3 + KS4 | `client_session` (bossbar), `client_block_changed`, `client_chat_received`, `entities_in`, `client_living_snapshot`, `submit_custom_geometry`, `render_gui_post` (extended: HP/direction/distance, predicted bbox, right peak block, solo announce via `PartyChatOutbox`) | coded |
| 11 | `KuudraReminders` | Kuudra | 3 + KS4 | `client_chat_received`, `living().effects`, `local_equipment`, `submit_custom_geometry`, `render_gui_post` (extended: mount timer, stun reminder, fast DPS warning, tuxedo warning, stun/DPS/skip waypoints) | coded |
| 12 | `KuudraHitIndicator` | Kuudra | 3 + KS4 | `client_packet_send`, `client_chat_received`, `play_sound`, `entities_in`, `client_living_snapshot`, `player.inventory`, `submit_custom_geometry`, `render_gui_post` (extended: Backbone/Bonemerang, ability announce, Fire Veil, Mana Drain, Ichor radius, Archfiend helmet) | coded |
| 13 | `EtherwarpAim` | Dungeon | 4 | `local_held_stack`, `entity().is_shift_key_down`, `camera`, `level.block`, `block_collision`, `submit_custom_geometry` (`WorldDepth::Tested`), `project` | coded |
| 14 | `Navigation` | SkyBlock | 4 | `core/repo.rs` (SkyHanni island graphs), `/fnav`/`/feetnav`, `submit_custom_geometry` (`WorldDepth::Tested`), `render_gui_post` | coded |
| 15 | `CorpsePathfinder` | SkyBlock | 4 | `client_block_changed`, `entities_in`, `entity().custom_name`, `level.block`, `block_collision`, `submit_custom_geometry` (`WorldDepth::Tested`), `render_gui_post` | coded |
| 16 | `RouteGuide` | Dungeon | 4 | `include_str!("rooms.json")`, `level.block`, `config_files` (Odin waypoints), `submit_custom_geometry` (`WorldDepth::Tested`), `project` | coded |
| 17 | `CruxTalisman` | Rift | 4 | `local_player().inventory`, `core/item.rs`, `render_gui_post` | coded |
| 18 | `DanceRoomHelper` | Rift | 4 | `core/repo.rs` (`DanceRoomInstructions`), `play_sound`, `render_gui_post` | coded |
| 19 | `EnigmaSouls` | Rift | 4 | `core/repo.rs` (`EnigmaSouls`), `config_files`, `client_chat_received`, `/feet enigma`, `submit_custom_geometry` (`WorldDepth::Tested`) | coded |
| 20 | `MirrorverseParkour` | Rift | 4 | `core/repo.rs` (`RiftLavaMazeParkour`, `RiftUpsideDownParkour`, `RiftTubulator`), `entity().on_ground`, `submit_custom_geometry` (`WorldDepth::Tested`) | coded |
| 21 | `VampireSlayer` | Rift | 4 | `entities_in`, `entity().custom_name`, `play_sound` (wither dedup), `submit_custom_geometry` (`WorldDepth::Tested`), `render_gui_post` | coded |
| 22 | `ArmorHud` | Render | 4 | `local_equipment`, `max_damage`, `DrawContext::item_stack`, `render_gui_post` | coded |
| 23 | `MobHealthBars` | Render | 4 | `entities_in`, `client_living_snapshot`, `client_entity_flags`, `entity().custom_name`, `project`, `render_gui_post` | coded |
| 24 | `CroesusProfit` | SkyBlock | 5 | `screen_render_post`, `menu_slot`, `menu_slot_boxes`, `core/prices.rs`, `core/item.rs` | coded |
| 25 | `SackValue` | SkyBlock | 5 | `screen_render_post`, `menu_slot`, `item_tooltip`, `config_files`, `core/prices.rs` | coded |
| 26 | `MagicalPower` | SkyBlock | 5 | `include_str!("accessories.json")`, `screen_render_post`, `screen_mouse_scrolled_pre`, `screen_exclusion_areas`, `config_files`, `core/prices.rs` | coded |
| 27 | `ItemList` | SkyBlock | 5 | `screen_render_post`, `menu_slot_boxes`, `screen_exclusion_areas`, `item_tooltip`, `screen_char_typed_pre` | coded |
| 28 | `DyePreview` | SkyBlock | 5 | `/feet dye`, `mod_screen_open`, `local_equipment`, `DrawContext::item_stack`, `http_get` (`DyeList`), `config_files` | coded |
| 29 | `TimecharmGuide` | Rift | 5 | `core/repo.rs` (`RiftEffigies`), `client_chat_received`, `screen_render_post`, `screen_exclusion_areas`, `submit_custom_geometry` (`WorldDepth::Tested`), `config_files` | coded |
| 30 | `PeachBlossom` | Render | 6 | `register::particle_key` (`minecraft:cherry_leaves`), `add_particle`, `client_tick_post` | coded |
| 31 | `LavaReplacement` | Render | 6 | `BlockPart::block_render_visibility`, `add_section_geometry`, `refresh_render_visibility` (zero mixins / portable) | coded |
| 32 | `KuudraSupplies` | Kuudra | KS1 | `client_chat_received`, `client_tick_post`, `entities_in`, `submit_custom_geometry`, `render_gui_post`, `PartyChatOutbox` (`feet/kuudra-waypoints.json`) | coded |
| 33 | `KuudraPearls` | Kuudra | KS2 | `client_tick_post`, `submit_custom_geometry`, `render_gui_post` (TPS/ping-compensated pearl timer, double-pearl warning, etherwarp waypoints) | coded |
| 34 | `KuudraBuild` | Kuudra | KS3 | `client_chat_received`, `play_sound`, `render_living_tint`, `render_name_tag`, `submit_custom_geometry`, `render_gui_post`, `PartyChatOutbox` | coded |
| 35 | `KuudraTrackers` | Kuudra | KS5 | `client_chat_received`, `client_tick_post`, `screen_render_post` (Croesus profit hook), `config_files`, `render_gui_post`, `/feet kuudra pb\|chests\|profit reset` | coded |
| 36 | `KuudraQol` | Kuudra | KS6 | `client_chat_received`, `client_tick_post`, `screen_render_post`, `screen_key_pressed_pre`, `container_mouse_input_pre`, `client_click_input`, `key_mapping_pre`, `gui_layer_pre`, `client_particle_added`, `render_name_tag` (armor-stand tag hider), `submit_custom_geometry`, `/feet kuudra shitter` | coded |
| 37 | `ProtectItem` | SkyBlock | SB | `key_mapping_pre`, `container_mouse_input_pre`, `screen_key_pressed_pre`, `item_tooltip`, `config_files` (`feet/protected-items.json`), `/feet protect [id\|list\|clear]` | coded |
| 38 | `SlotLocking` | SkyBlock | SB | `key_mapping_pre`, `container_mouse_input_pre` (`MenuClick::Swap` binding), `screen_key_pressed_pre`, `screen_key_released_pre`, `screen_render_post`, `screen_closing`, `config_files` (`feet/slot-locks.json`) | coded |
| 39 | `CopyChat` | SkyBlock | QoL | `client_chat_received`, `client_chat_clear`, `screen_mouse_button_pressed_pre` (Ctrl+Click, Shift for color codes), `screen_mouse_button_released_pre`, `screen_mouse_scrolled_pre`, `screen_render_post`, `screen_closing`, `set_clipboard_text` (native) | coded |
| 40 | `RarityOutline` | Render | QoL | `screen_render_foreground` (containers & inventory), `render_gui_post` (hotbar via `local_inventory`) | coded |
| 41 | `ViewBobbing` | Render | QoL | `client_tick_post` (`graphics_options`, `set_client_option(ClientOption::ViewBobbing)`) | coded |
| 42 | `FullBright` | Render | QoL | `client_tick_post` (`fullbright`, `set_fullbright`, `ClientOption::Brightness`), `night_vision_scale`, `client_level_load` | coded |
| 43 | `HideEffects` | Render | QoL | `screen_render_inventory_mob_effects`, `gui_layer_pre` (`minecraft:effects`) | coded |
| 44 | `KeyShortcuts` | SkyBlock | QoL | `input_key`, `mouse_button_post` (`current_screen().is_none()`), `send_chat`, `config_files` (`feet/key-shortcuts.json`, `dungeon 26.3` defaults), `/feet ks` | coded |
| 45 | `LoadoutKeybinds` | SkyBlock | QoL | `screen_key_pressed_pre`, `screen_mouse_button_pressed_pre`, `screen_render_foreground`, `client_tick_post` (`MenuClick::Pickup`), `config_files` (`feet/loadout-keybinds.json`, Odin defaults), `/feet loadout` | coded |
