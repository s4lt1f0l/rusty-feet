# Feet-Horizon — Project Memory

- **Current Version:** `0.1.0` (Phase 1A **done**; Phase 1B & Phase 2 **coded, tests + portable build pass**, **not yet native-built/tested in game**)
- **Porting Plan:** [PORT_PLAN.md](PORT_PLAN.md) · **Port Ledger:** [PORT.md](PORT.md) (all 31 modules tracked; 8 done/coded)
- **Strategy:** **Option A — 100% Portable** (`horizon-mod-api` only, zero `[[native.mixin]]` unless approved; Phases 1 → 6 in order; 1 commit + push per phase to `origin main`).
- **Pinned Horizon Build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, commit `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Upstream Fabric Repo:** `C:\Users\Admin\Documents\Projects\Feet` (`0.41.0`, untouched)
- **Launcher Instance:** `"Horizon"` (last installed `native-0342a42-b33fc27d3c3e`, pre-Phase 1B)

## Phase Summary

- **Phase 1A (`done`, verified in game):** `json.rs`, `config.rs`, `hud.rs`, `ui.rs` (`#1 ClickGUIModule`), `commands.rs`.
- **Phase 1B (`coded`, commit `5b17360`):** `text.rs`, `protocol.rs` (native `ClientSession`), `location.rs`, `party.rs`, `ticks.rs`, `http.rs`, `prices.rs`, `render3d.rs`, `http = true`.
- **Phase 2 (`coded`, Batch 1 — #2–#8):**
  - `src/core/item.rs` — `parse_weapon_strength`, `skyblock_item_id`, `item_lore_plain`, `item_hover_name_plain`.
  - `src/core/hud.rs` — multi-line preview sizing, `render_lines_hud`, `render_callout_hud`, 4 new movable HUDs (`cps_counter`, `ragnarock_alert`, `ultra_rare_alert`, `corpse_profit`).
  - `src/core/ui.rs` — registered all 7 Phase 2 modules in `MODULES` (all default off).
  - `src/core/commands.rs` — added `/feet pcmd [run|drop|clear|bl]`, `/feet corpse reset <session|alltime>`.
  - `src/features/skyblock/clock.rs` (`#2 Clock`), `src/features/render/cps_counter.rs` (`#3 CPS Counter`), `src/features/skyblock/send_coords.rs` (`#4 Send Coords`), `src/features/skyblock/ragnarock.rs` (`#5 Ragnarock`, lock-free `AtomicBool` in `play_sound`), `src/features/skyblock/ultra_rare_book_alert.rs` (`#6 Ultra Rare Book Alert`), `src/features/skyblock/party_commands.rs` (`#7 Party Commands`, `feet/party-blacklist.json`), `src/features/skyblock/corpse_profit.rs` (`#8 Corpse Profit`, `feet/corpse-profit.json`).

## Verification Results (Phase 2)

- `cargo test`: **51/51 passed**
- `cargo clippy --all-targets -- -D warnings`: **0 warnings, 0 errors**
- `cargo horizon-mod check --uses`: **passed** (**622 API items, 25 hooks**, **`Nightly compatibility: portable`**)
- `cargo horizon-mod build`: **passed** (`target/horizon-mod/feet.hmod`, **`Nightly compatibility: portable`**)
- `horizon-launcher native-build`: **not run** (awaiting explicit user approval per `AGENTS.md`).

## Notes & Gotchas

- **No Cargo env vars in `native-build`:** use explicit `MOD_VERSION = "0.1.0"`.
- **`TextStyle` is `#[non_exhaustive]`:** always mutate `let mut style = TextStyle::default(); style.color = ...;` and import `mod_api::text::{TextClick, TextStyle}`.
- **`cargo horizon-mod check target/horizon-mod/feet.hmod`** fails on Windows MSVC because upstream SDK release ships GNU archives only; Horizon launcher uses GNU for `native-build`.
