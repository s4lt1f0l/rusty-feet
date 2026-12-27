# Kuudra Suite Design Spec (IQ & Phantom Addons Parity)

- **Date:** 2026-12-27
- **Target Repo:** `C:\Users\Admin\Documents\Projects\Feet-Horizon` (Rust `.hmod`, Horizon `0342a42`, MC `26.4.1`)
- **Source Scope:** All 45 in-scope Kuudra features attributed to **IQ** (`iqaddons/IQ`) and **Phantom Addons** (`PhantomOrigin/Phantom-Addons`) in [MOD_FEATURES.md](../../../MOD_FEATURES.md#2-kuudra)
- **Status:** Design approved via Grilling Rounds 1–3; ready for implementation planning

---

## 1. Intent & Scope

Extend `Feet-Horizon`'s Kuudra capabilities to cover every IQ and Phantom Addons feature from Section 2 of `MOD_FEATURES.md` (excluding `Auto GFS`), implemented cleanly in pure Rust with deterministic unit and simulated-run replay tests.

- **Clean-room rule:** Implement purely from observed/documented behavior and Kuudra island geometry. You can copy IQ, Phantom Addons code/logic if feasible and make it work.
- **Fabric repo untouched:** Do not edit `C:\Users\Admin\Documents\Projects\Feet`.

### Explicit Exclusions

| Feature / Item | Reason |
| --- | --- |
| `Kuudra Auto GFS / Arrow Poisons` | Excluded per user decision (Q2). |
| `Vesuvius Solver` | Listed as NoFrills-only in `MOD_FEATURES.md`. |
| `Anky Tick Timer` | Listed as Devonian-only in `MOD_FEATURES.md`. |
| External profile backends (`phantomaddonsapi.com`, `sky.shiiyu.moe`, raw >1 MiB Hypixel profiles) | HTTP 403 / private API / exceeds Horizon's 1 MiB `http_get` cap (Q12=A). Replaced by local Shitter List + Party Finder lore/chat parsing. |

---

## 2. Locked-In Decisions & Constraints

1. **100% Portable (`Nightly compatibility: portable`):** Zero `[[native.mixin]]`, zero `rust-toolchain.toml`, zero external crates added to `Cargo.toml`. Every feature maps to verified Horizon `0342a42` hooks:
   - World & entity rendering: `submit_custom_geometry`, `render_living_pre`, `render_living_tint`, `render_name_tag`, `living_model_posed`
   - HUD & vanilla hiders: `render_gui_post`, `gui_layer_pre`
   - Input & containers: `container_mouse_input_pre`, `client_click_input`, `key_mapping_pre`, `host.set_screen_slot`, `host.close_screen`
   - Events & particles: `client_chat_received`, `client_block_changed`, `client_packet_send`, `play_sound`, `client_particle_added`
   - Note: Both previously suspected SDK gaps are **portable** in `0342a42` (`Boss Jump Blocker` via `key_mapping_pre`, `Cannon Auto Close` via `ClientHost::close_screen`). Zero features are blocked.
2. **Rule Alignment (Q7=C):** At the start of Slice 1, update `AGENTS.md` to record the user's explicit opt-in exception for Kuudra features:
   - Automatic `/pc` callouts, Kuudra Auto Requeue, local Shitter List / PF auto-kick, and 1-press Shop Keybinds / Middle-Click Shop are allowed **when explicitly toggled on** (all **default off**).
   - All automated chat/command sends pass through a shared `PartyChatOutbox` enforcing a minimum **1,000 ms** gap between messages and idempotent deduplication.
   - `Auto GFS` remains excluded.
3. **3D Depth Defaults (Q8):** Match upstream IQ/Phantom defaults per feature, with a `through_walls` toggle on every 3D module:
   - **`WorldDepth::Always` (default):** Supply/Pile/Drop-Off beacons, Pearl/Etherwarp/Stun/DPS/Skip/Ichor waypoints, Waypoint lines/tracers, Giant hitboxes, Tentacle reach warnings, Elle & Fresh player highlights, Kuudra hitbox/predicted outline, Cannon hitboxes.
   - **`WorldDepth::Tested` (default):** Ground rings and block highlights — Ichor Pool radius, Fire Veil ring, Right Peak block, Danger Zone terracotta.
4. **Coordinate Presets & Overrides (Q9):** Ship clean built-in Kuudra island coordinates in `src/features/kuudra/waypoints_data.rs`, plus optional user overrides loaded from `config/feet/kuudra-waypoints.json` and reloaded via `/feet kuudra reload`. Invalid, partial, or non-finite values fall back safely to built-in defaults.
5. **Persistence, Shared Pricing & Commands (Q10):**
   - Persist under `config/feet/`:
     - `kuudra-waypoints.json` (optional user coordinate overrides)
     - `kuudra-splits-pb.json` (per-tier phase splits & overall personal bests)
     - `kuudra-profit.json` (session & lifetime profit stats)
     - `kuudra-chests.json` (60-chest cap counter & sync timestamp)
     - `kuudra-shitter-list.json` (local blacklist entries with optional reason)
   - Reuse `src/core/prices.rs` (`PriceStore`) and `src/features/skyblock/croesus_profit.rs` (`KuudraKey`, valuation helpers) directly — zero duplicate price fetching or valuation math.
   - Extend `/feet` with:
     - `/feet kuudra pb [tier]`
     - `/feet kuudra chests [set <n>|reset]`
     - `/feet kuudra profit reset <session|lifetime>`
     - `/feet kuudra shitter add <name> [reason]`
     - `/feet kuudra shitter remove <name>`
     - `/feet kuudra shitter list`
     - `/feet kuudra reload`
6. **Module Layout (Q11):** **9 cohesive modules** under `Category::Kuudra` (4 existing + 5 new; all new modules **default off**, sub-features toggled via settings inside each module):
   1. `armor_stacks` *(existing, untouched)*
   2. `kuudra_supplies` *(new — Slice 1)*
   3. `kuudra_pearls` *(new — Slice 2)*
   4. `kuudra_build` *(new — Slice 3)*
   5. `kuudra_reminders` *(existing, extended — Slice 4)*
   6. `kuudra_p5_timer` *(existing, extended — Slice 4)*
   7. `kuudra_hit_indicator` *(existing, extended — Slice 4)*
   8. `kuudra_trackers` *(new — Slice 5)*
   9. `kuudra_qol` *(new — Slice 6)*
7. **Shitter List / PF Checks (Q12=A):** 100% offline/instant matching against `config/feet/kuudra-shitter-list.json` plus Party Finder menu lore & join-chat parsing.
8. **Architecture Rules:** Plain Rust logic modules under `src/features/kuudra/` with **zero `mod_api` imports** (unit-tested with `cargo test`). Thin Horizon hook adapters live in `src/features/kuudra/mod.rs` and `src/lib.rs`. Poisoned-mutex recovery uses `unwrap_or_else(|e| e.into_inner())`. Hot paths check `in_kuudra` / module enabled first and allocate nothing when idle.

---

## 3. Approaches Considered

| Approach | Summary | Decision |
| --- | --- | --- |
| **1. Shared `KuudraRunState` + 9 Cohesive Modules (6 Vertical Slices)** | Single authoritative phase/tier/player state machine & `PartyChatOutbox`, feeding 4 extended existing modules + 5 new modules. Each slice ships with deterministic unit + replay tests. | **Chosen** — avoids sidebar bloat, shares entity scan & pricing, keeps every slice independently testable. |
| **2. ~40 Standalone ClickGUI Modules** | One module per row in `MOD_FEATURES.md`. | **Rejected** — clutters UI, duplicates entity scans, phase detection, and waypoint loading. |
| **3. Single Monolithic `kuudra.rs`** | Put all Kuudra features in one file. | **Rejected** — violates single-responsibility, slows iteration, weakens test isolation. |

---

## 4. Complete 45-Feature Traceability Matrix

| # | Feature (`MOD_FEATURES.md`) | Module | Slice | Horizon Hook(s) | 3D Depth Default | Persistence / Cmd |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | Supply Waypoints, Beacons & Highlights | `kuudra_supplies` | 1 | `submit_custom_geometry`, entity scan | `Always` | `kuudra-waypoints.json` |
| 2 | Drop-Off & Pile Waypoints / Highlights | `kuudra_supplies` | 1 | `submit_custom_geometry`, `client_chat_received` | `Always` | `kuudra-waypoints.json` |
| 3 | Supply Progress Widget & Timers (0/6, pickup, start, efficiency) | `kuudra_supplies` | 1 | `render_gui_post`, `client_chat_received`, entity scan | — | — |
| 4 | Smooth Crate Pickup HUD | `kuudra_supplies` | 1 | `render_gui_post`, `client_session` (actionbar/title) | — | — |
| 5 | Crate Priority HUD | `kuudra_supplies` | 1 | `render_gui_post`, entity scan | — | — |
| 6 | No Pre Alert | `kuudra_supplies` | 1 | `client_chat_received`, `send_chat` (outbox) | — | — |
| 7 | Second Supply Alert | `kuudra_supplies` / `kuudra_reminders` | 1 | `client_chat_received`, `send_chat` (outbox) | `Always` | — |
| 8 | Already Picking / Supply Dropped Alert | `kuudra_supplies` | 1 | `client_chat_received`, `render_gui_post` | — | — |
| 9 | Custom Supply Recovery Message | `kuudra_supplies` | 1 | `client_chat_received`, `send_chat` (outbox) | — | config setting |
| 10 | Supply Giant Hitbox & Pull Predictor | `kuudra_supplies` | 1 | `submit_custom_geometry`, `render_gui_post` | `Always` | — |
| 11 | Tentacle Grab Warning & Reach Highlight | `kuudra_supplies` | 1 | `submit_custom_geometry`, `render_gui_post`, entity scan | `Always` | `kuudra-waypoints.json` |
| 12 | Pearl Waypoints & Throw Timers (TPS/ping-aware) | `kuudra_pearls` | 2 | `submit_custom_geometry`, `render_gui_post` | `Always` | `kuudra-waypoints.json` |
| 13 | Double Pearl Warning | `kuudra_pearls` | 2 | `client_packet_send`, `render_gui_post` | `Always` | `kuudra-waypoints.json` |
| 14 | Pearl Cancel Helper | `kuudra_pearls` | 2 | `submit_custom_geometry`, `render_gui_post`, entity scan | `Always` | — |
| 15 | Etherwarp Waypoints (Kuudra) | `kuudra_pearls` | 2 | `submit_custom_geometry` | `Always` | `kuudra-waypoints.json` |
| 16 | Waypoint Lines / Tracers | `kuudra_pearls` | 2 | `submit_custom_geometry` | `Always` | — |
| 17 | Build Progress HUD (%, fresh count, ETA) | `kuudra_build` | 3 | `render_gui_post`, entity scan | — | — |
| 18 | Build Helper Waypoints (red→orange→yellow→green) | `kuudra_build` | 3 | `submit_custom_geometry`, entity scan | `Always` | `kuudra-waypoints.json` |
| 19 | Fresh Message (with build %) | `kuudra_build` | 3 | `client_chat_received`, `send_chat` (outbox) | — | — |
| 20 | Fresh Timers (overhead) | `kuudra_build` | 3 | `submit_custom_geometry` (`WorldText`), `render_name_tag` | `Always` | — |
| 21 | Fresh Countdown (personal HUD) | `kuudra_build` | 3 | `render_gui_post`, `client_chat_received` | — | — |
| 22 | Fresh Highlight (glow/tint override) | `kuudra_build` | 3 | `render_living_tint`, `submit_custom_geometry` | `Always` | — |
| 23 | Elle Highlight & Hide Elle Dialogue | `kuudra_build` | 3 | `render_living_tint`, `submit_custom_geometry`, `client_chat_received` | `Always` | — |
| 24 | Ballista Build Sound Replace | `kuudra_build` | 3 | `play_sound`, `play_local_sound` | — | — |
| 25 | Lucky Build Tracker | `kuudra_build` | 3 | `client_chat_received`, `render_gui_post` | — | — |
| 26 | Stun Waypoints / Preview & Stun Reminder | `kuudra_reminders` | 4 | `submit_custom_geometry`, `render_gui_post`, `play_local_sound` | `Always` | `kuudra-waypoints.json` |
| 27 | Eaten Timer, Mount Timer & Stomach HP | `kuudra_reminders` | 4 | `render_gui_post`, entity scan | — | — |
| 28 | Fast DPS Warning & DPS / Skip Waypoints | `kuudra_reminders` | 4 | `submit_custom_geometry`, `render_gui_post` | `Always` | `kuudra-waypoints.json` |
| 29 | Tux Warning | `kuudra_reminders` | 4 | `local_equipment`, `render_gui_post` | — | — |
| 30 | Kuudra HP Bossbar, Health Display & Distance | `kuudra_p5_timer` | 4 | `render_gui_post`, entity scan | — | — |
| 31 | Kuudra Hitbox / ESP / Predicted Outline | `kuudra_p5_timer` | 4 | `submit_custom_geometry`, entity scan | `Always` | — |
| 32 | Kuudra Direction Alert / HUD | `kuudra_p5_timer` | 4 | `render_gui_post`, entity scan | — | — |
| 33 | Right Peak Block Highlight | `kuudra_p5_timer` | 4 | `submit_custom_geometry` | `Tested` | `kuudra-waypoints.json` |
| 34 | Danger Zone ("JUMP!") Alert & Solo Detector/Announcer | `kuudra_p5_timer` | 4 | `client_block_changed`, `render_gui_post`, `send_chat` (outbox) | `Tested` | — |
| 35 | Rend / Backbone Tracker, Damage Alert & Attribution | `kuudra_hit_indicator` | 4 | `render_gui_post`, `play_sound`, entity scan | — | — |
| 36 | Bonemerang Timing Assist | `kuudra_hit_indicator` | 4 | `submit_custom_geometry`, `render_gui_post` | `Always` | — |
| 37 | Mana Drain Notify & Tracker | `kuudra_hit_indicator` | 4 | `client_chat_received`, `render_gui_post`, `send_chat` (outbox) | — | — |
| 38 | Ichor Pool Waypoint & Radius | `kuudra_hit_indicator` | 4 | `submit_custom_geometry`, `client_chat_received` | `Tested` | `kuudra-waypoints.json` |
| 39 | Fire Veil Overlay | `kuudra_hit_indicator` | 4 | `submit_custom_geometry`, `render_gui_post`, `client_packet_send` | `Tested` | — |
| 40 | Hollow Wand / Ability Announce & Archfiend Helmet Tracker | `kuudra_hit_indicator` | 4 | `client_chat_received`, `local_equipment`, `send_chat` (outbox) | — | — |
| 41 | Kuudra Split Timer & Phase PBs | `kuudra_trackers` | 5 | `render_gui_post`, `client_chat_received` | — | `kuudra-splits-pb.json`, `/feet kuudra pb` |
| 42 | Kuudra Profit Tracker & Chest Value | `kuudra_trackers` | 5 | `render_gui_post`, `screen_render_post`, `PriceStore` | — | `kuudra-profit.json`, `/feet kuudra profit reset` |
| 43 | Chest Counter Tracker (60-cap), Tab Sync & Party Reminders | `kuudra_trackers` | 5 | `render_gui_post`, `client_session`, `send_chat` (outbox) | — | `kuudra-chests.json`, `/feet kuudra chests` |
| 44 | Kuudra Phase & Misc Notifications | `kuudra_trackers` | 5 | `client_chat_received`, `render_gui_post`, `play_local_sound` | — | — |
| 45 | Kuudra QoL Suite (Block Useless Perks/Shop Cleaner, Shop Keybinds/Middle Click, Block Pickobulus, Atomsplit/Boss Jump/Lava TP/Menu Slot Blockers, Cannon Hitboxes & Auto Close, Visual Hiders & Mob Scale, Shitter List / PF Auto-Kick, Auto Requeue) | `kuudra_qol` | 6 | `host.set_screen_slot`, `container_mouse_input_pre`, `client_click_input`, `key_mapping_pre`, `host.close_screen`, `gui_layer_pre`, `client_particle_added`, `render_name_tag`, `render_living_pre`, `living_model_posed`, `submit_custom_geometry`, `client_chat_received` | `Always` (cannons) | `kuudra-shitter-list.json`, `/feet kuudra shitter` |

*(Note: `Party Commands` (`!t1`-`!t5`, `!w`, `!pt`, `!dt`, `!ping`, `!tps`) and `CroesusProfit` already exist in `Feet-Horizon` and are reused/integrated rather than duplicated.)*

---

## 5. What Is Left to the Builder

- Exact RGB/ARGB palette values (consistent with existing `Feet-Horizon` Kuudra styling).
- Fine tuning of default HUD positions so none of the new Kuudra HUDs overlap on 1080p/720p screens.
- Exact regex/prefix strings for Hypixel Kuudra chat lines where existing modules do not already pin them (keep parsing helpers cleanly isolated so live-game tweaks are 1-line edits).
