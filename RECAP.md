# Feet-Horizon — Project Memory

- **Current Version:** `0.1.0` (Phase 1A **done**; Phases 1B–6 **coded, tests + portable build pass**, **not yet native-built/tested in game**)
- **Porting Plan:** [PORT_PLAN.md](PORT_PLAN.md) · **Port Ledger:** [PORT.md](PORT.md) (all 38 modules tracked; **2 done, 36 coded, 0 planned** — 9 under `Category::Kuudra`, 15 under `Category::SkyBlock`)
- **Strategy:** **Option A — 100% Portable** (`horizon-mod-api` only, zero `[[native.mixin]]` unless approved; Phases 1 → 6 in order; 1 commit + push per phase to `origin main`).
- **Pinned Horizon Build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, commit `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Upstream Fabric Repo:** `C:\Users\Admin\Documents\Projects\Feet` (`0.41.0`, untouched)
- **Launcher Instance:** `"Horizon"` (last installed `native-0342a42-b33fc27d3c3e`, pre-Phase 1B)

## Phase Summary

- **Phase 1A (`done`, verified in game):** `json.rs`, `config.rs`, `hud.rs`, `ui.rs` (`#1 ClickGUIModule`), `commands.rs`.
- **Phase 1B (`coded`, commit `5b17360`):** `text.rs`, `protocol.rs` (native `ClientSession`), `location.rs`, `party.rs`, `ticks.rs`, `http.rs`, `prices.rs`, `render3d.rs`, `http = true`.
- **Phase 2 (`coded`, commit `72f938f` — Batch 1: #2–#8):** `Clock`, `CpsCounter`, `SendCoords`, `Ragnarock`, `UltraRareBookAlert`, `PartyCommands`, `CorpseProfit`, `core/item.rs`, multi-line HUDs, `/feet pcmd`, `/feet corpse reset`.
- **Phase 3 (`coded`, commit `92f7b6b` — Batch 2: Kuudra Suite: #9–#12):**
  - `src/features/kuudra/mod.rs` — `worn_armor_stacks` (`host.local_equipment`) & `scan_kuudra_entities` (`entities_in`, `client_living_snapshot`, `client_entity_flags`).
  - `armor_stacks.rs` (`#9 ArmorStacks`), `p5_timer.rs` (`#10 KuudraP5Timer`), `reminders.rs` (`#11 KuudraReminders`), `hit_indicator.rs` (`#12 KuudraHitIndicator`).
  - 10 Kuudra HUD specs registered in `src/core/hud.rs`; 4 modules registered under `Category::Kuudra` in `src/core/ui.rs` (all default off).
  - Wired `client_block_changed`, `client_packet_send`, `play_sound` (lock-free arrow hit + ferocity pos), `submit_custom_geometry` (depth-tested `WorldDepth::Tested` P5 Peek Tracer, Build Pile box/beam, 2nd Supply line/box).
- **Phase 4 (`coded`, commit `7857914` — Batch 3: 3D World, Pathfinding, Dungeons & Rift: #13–#23):**
  - Shared SkyHanni-REPO loader (`src/core/repo.rs`) with `ConfigFiles` disk cache at `feet/repo/<sanitized>.json` and `HttpPurpose::SkyHanniRepo`.
  - Embedded `src/features/dungeon/rooms.json` (moved under `src/` so `cargo horizon-mod check --uses` validates cleanly).
  - Extended `src/core/item.rs` (`skyblock_custom_data_int/bool`, `etherwarp_range`), `src/core/commands.rs` (`/fnav` / `/feetnav`, `/feet routes reload`, `/feet enigma mark|reset`), `src/core/hud.rs` (6 new HUDs), `src/core/ui.rs` (23 modules total, all new ones default off).
  - Implemented `#13 EtherwarpAim`, `#14 Navigation`, `#15 CorpsePathfinder`, `#16 RouteGuide`, `#17 CruxTalisman`, `#18 DanceRoomHelper`, `#19 EnigmaSouls`, `#20 MirrorverseParkour`, `#21 VampireSlayer`, `#22 ArmorHud`, `#23 MobHealthBars`.
  - All Phase 4 3D world renders use `WorldDepth::Tested`.
- **Phase 5 (`coded`, commit `0911a0e` — Batch 4: Container Overlays, Tooltips & Custom Screens: #24–#29):**
  - Embedded `src/features/skyblock/accessories.json` (under `src/`).
  - Extended `src/core/http.rs` (`HttpPurpose::DyeList`), `src/core/item.rs` (`skyblock_custom_data_string`, `skyblock_enchantments`, `item_dyed_color`), `src/core/prices.rs` (`price_cached`, `exists`), `src/core/commands.rs` (`/feet dye`, `/feet timecharm [reset]`), `src/core/hud.rs` (4 new HUDs), `src/core/ui.rs` (`ActiveScreen::DyePreview`, 29 modules total).
  - Implemented `#24 CroesusProfit`, `#25 SackValue`, `#26 MagicalPower`, `#27 ItemList` (clean native Rust calculator/panel/tooltips), `#28 DyePreview`, `#29 TimecharmGuide` (all 8 charms, Barry answers, Blood Effigies `WorldDepth::Tested`).
  - Wired `item_tooltip`, `screen_exclusion_areas`, container overlays & inputs in `screen_*`.
- **Phase 6 (`coded`, Final Batch — Render Polish & Attribution: #30–#31):**
  - Implemented `src/features/render/peach_blossom.rs` (`#30 PeachBlossom`) using `register::particle_key("minecraft:cherry_leaves")`, `add_particle`, and `client_tick_post`.
  - Implemented `src/features/render/lava_replacement.rs` (`#31 LavaReplacement`) using `BlockPart::block_render_visibility`, `add_section_geometry`, and `refresh_render_visibility` (100% portable, zero `[[native.mixin]]`).
  - Registered both modules under `Category::Render` in `src/core/ui.rs` (**31/31 modules total**).
  - Added [NOTICE](NOTICE) with third-party attributions alongside BSD 3-Clause `LICENSE`.

## Kuudra Suite (IQ & Phantom Addons Port — 6 Slices, 45 In-Scope Features)

Ported per [spec](docs/superpowers/specs/2026-12-27-kuudra-suite-design.md) and [plan](docs/superpowers/plans/2026-12-27-kuudra-suite.md) (all new modules & opt-in automation toggles default off; **Auto GFS excluded**; 100% portable, zero mixins).

- **Slice 1 — State, Waypoints, `#32 KuudraSupplies` (`coded`):** `state.rs` (`KuudraTier`, `KuudraPhase`, `KuudraRunState`, `PartyChatOutbox` with `>= 1,000 ms` gap + key dedup + `enqueue_party` `/pc ` prefix), `waypoints_data.rs` (`feet/kuudra-waypoints.json`), `supplies.rs`, extended `scan_kuudra_world`, 4 HUDs, `/feet kuudra reload`.
- **Slice 2 — `#33 KuudraPearls` (`coded`):** `pearls.rs` (TPS-clamped/ping-compensated throw countdown, double-pearl 400 ms warning, cancel offset, phase-gated etherwarp targets, waypoint lines), `KUUDRA_PEARL_HUD`.
- **Slice 3 — `#34 KuudraBuild` (`coded`):** `build.rs` (pile color progression, ETA, Fresh timers/highlights/party msg, Elle highlight & dialogue filter, ballista sound replacement via `render_living_tint`, `render_name_tag`, `play_sound`), 2 HUDs.
- **Slice 4 — Extended `#10 KuudraP5Timer`, `#11 KuudraReminders`, `#12 KuudraHitIndicator` (`coded`):** Kuudra HP/direction/distance/predicted bbox, right peak block, solo announce; mount timer, stun reminder, fast DPS & tuxedo warnings, stun/DPS/skip waypoints; Backbone/Bonemerang, ability announce, Fire Veil, Mana Drain, Ichor radius, Archfiend helmet; 6 HUDs.
- **Slice 5 — `#35 KuudraTrackers` (`coded`):** `trackers.rs` (split PBs `feet/kuudra-splits-pb.json`, profit tracker `feet/kuudra-profit.json` hooked into Croesus, 60-cap chest counter `feet/kuudra-chests.json` with tab sync & party reminder, phase notifications), 4 HUDs, `/feet kuudra pb|chests|profit reset`.
- **Slice 6 — `#36 KuudraQol` (`coded`):** `qol.rs` (shop cleaner via `set_screen_slot`, opt-in 1-press shop keybinds & middle-click shop via `MenuClick::Pickup`, phase-gated input blockers for Pickobulus, Atomsplit, Boss Jump **always yielding on Danger Zone**, Lava Teleport, Menu Slot via `MenuSlotKind::Player`, Cannon Auto Close via `close_screen`, cannon hitboxes, boss bar/title/explosion hiders, armor-stand name-tag hider, local Shitter List `feet/kuudra-shitter-list.json` + PF lore highlight + optional auto-kick, Kuudra Auto Requeue), `/feet kuudra shitter`.

## ProtectItem & SlotLocking (`coded`, default off)

- **`#37 ProtectItem`** ([protect_item.rs](src/features/skyblock/protect_item.rs)): Noamm-compatible `feet/protected-items.json` (`{"uuids":[...],"ids":[...]}`), `/feet protect [id [ID]|list|clear]`, blocks dropping (`Q` / outside click) and moving in dangerous menus (Salvage, Trade, You, Auction, Sell, Merchant, Shop, Buyer, Trash, Personal Deletor, Museum), `§6[Protected]` tooltip badge, and rate-limited bass alert. User's 8 protected UUIDs imported directly into `%APPDATA%\horizon\config\feet\protected-items.json` (not in repo).
- **`#38 SlotLocking`** ([slot_locking.rs](src/features/skyblock/slot_locking.rs)): `feet/slot-locks.json`, hover + tap `L` to lock/unlock player slots (`0..=35`), hold `L` + drag/click to bind/unbind hotbar (`0..=8`) ↔ inventory (`9..=35`) 1-to-1 pairs, shift+left-click swaps via `MenuClick::Swap` + `SwapWith::Hotbar`, blocks clicking/dropping/hotbar-swapping locked slots, amber lock border + `"L"` label and cyan binding border/lines.

## Verification Results (ProtectItem & SlotLocking)

- `cargo test`: **149/149 passed** (0 failed, 0 doc-tests, including `comment_ratchet_holds`)
- `cargo clippy --all-targets -- -D warnings`: **0 warnings, 0 errors**
- `cargo horizon-mod check --uses`: **passed** (**1031 API items, 39 hooks**, **`Nightly compatibility: portable`**)
- `cargo horizon-mod build`: **built** (`target/horizon-mod/feet.hmod`, **`Nightly compatibility: portable`**; upstream Windows MSVC self-check error only)
- `horizon-launcher native-build`: **not run** (awaiting explicit user approval per `AGENTS.md`).

## Notes & Gotchas

- **Armor stands in Horizon `0342a42`:** `render_living_pre` and `render_non_living_pre` are not invoked for `minecraft:armor_stand` (documented on `render_non_living_pre`), so armor-stand hiding hides their name tags via `render_name_tag`.

- **Client equipment & effects:** use `host.local_equipment(EquipmentSlot::{Head,Chest,Legs,Feet})` and `host.living(player.entity()).and_then(|l| l.effects(host))`.
- **No Cargo env vars in `native-build`:** use explicit `MOD_VERSION = "0.1.0"`.
- **`TextStyle` is `#[non_exhaustive]`:** always mutate `TextStyle::default()` and import `mod_api::text::{TextClick, TextStyle}`.
- **`cargo horizon-mod check target/horizon-mod/feet.hmod`** fails on Windows MSVC because upstream SDK release ships GNU archives only; Horizon launcher uses GNU for `native-build`.
