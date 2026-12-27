# Feet-Horizon — Project Memory

- **Current Version:** `0.1.0` (Phase 1A **done & verified in game**; Phase 1B **coded, tests + portable build pass**, **not yet native-built/tested in game**; uncommitted)
- **Porting Plan:** [PORT_PLAN.md](PORT_PLAN.md) · **Port Ledger:** [PORT.md](PORT.md) (all 31 modules tracked)
- **Strategy:** **Option A — 100% Portable** (`horizon-mod-api` only, zero `[[native.mixin]]` unless approved; native Rust ClickGUI + HUD editor; Phases 1 → 6 in order).
- **Pinned Horizon Build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`, commit `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Upstream Fabric Repo:** `C:\Users\Admin\Documents\Projects\Feet` (`0.41.0`, untouched)
- **Launcher Instance:** `"Horizon"` (last installed `native-0342a42-b33fc27d3c3e`, pre-Phase 1B)
- **Installed Skills** (`.agents/skills/`): `port-mod-to-horizon`, `rust-skills`

## Phase 1A — Implemented Modules & Files (Verified In Game)

- `src/core/json.rs` — zero-dependency JSON parser (depth-capped, surrogate pairs, escapes) + pretty serializer.
- `src/core/config.rs` — `FeetConfig` schema v1, `HudPosition` (clamped proportional `rx`/`ry`/`scale`), `SettingValue`, `ConfigFiles` IO at `feet/feet-config.json`.
- `src/core/hud.rs` — proportional HUD registry (`feet_banner`), layout/inverse-drag math, live renderer, drag HUD editor with hover title & `"Back to Feet 0.1.0"` button.
- `src/core/ui.rs` — native Rust ClickGUI (`#1 ClickGUIModule`), categories, search bar, collapsible module accordion, toggle switches, stepped sliders, choice pills, accent theme selector, `"Edit HUD"` & `"X"` buttons. Renamed local `SettingSpec` → `FeetSettingSpec` in Phase 1B to clear `check --uses` advisory.
- `src/core/commands.rs` — `/feet`, `/feet gui`, `/feet hud`, `/feet status`, `/feet prices`, `/feet toggle <module>`, `/feet help`.

## Phase 1B — Core Runtime Backbone (Coded)

- `src/core/text.rs` — pure-Rust control code / PUA stripping (`Cow::Borrowed` fast paths), `clean_hypixel_text`, `short_format_coins`, `format_duration_ms`, `roman_to_u32`.
- `src/core/protocol.rs` — `SessionSnapshot` mirrored from Horizon's native `host.client_session()` (`client_server`, `client_sidebar`, `client_tab_list`, `client_titles`, `client_boss_bars`, `client_latency`, `client_server_brand`), bounds-checked VarInt/string + `hypixel:location`/`hyevent:location` payload decoder, rolling 20-sample `ServerMetrics` (TPS & ping).
- `src/core/location.rs` — all 27 `Island` variants, `from_area_line`, `from_hypixel_mode`, `parse_lobby_id` (`MM/DD/YY \w{1,6}`), `LocationState`.
- `src/core/party.rs` — pure-Rust `PartyState` (no `regex` crate) covering all 19 Hypixel party chat patterns from `PartyUtils.kt`.
- `src/core/ticks.rs` — `TickScheduler` (one-shot, repeating, replace, cancel, zero-alloc idle advance).
- `src/core/http.rs` — bounded, deduplicated `HttpQueue` (`MAX_IN_FLIGHT = 6`, under Horizon's limit of 8).
- `src/core/prices.rs` — `PriceStore`, pure-Rust parsers for Hypixel Bazaar, LowestBINs, Coflnet BIN/Bazaar/Pet, Hypixel Items/Accessories, `TooLarge` (>1 MiB) fallback to per-item Coflnet lookups, disk cache at `feet/prices-cache.json`.
- `src/core/render3d.rs` — pure geometry builders (`Aabb`, `BoxStyle`, `CylinderSpec`, box edges/faces, cylinder segments, `multiply_alpha`) + thin `WorldDrawContext` helpers.
- `horizon-mod.toml` — added `http = true` under `[native]` (stays **portable**).
- `src/lib.rs` — wired `client_connection_init`, `client_player_logging_out`, `client_level_load`/`unload`, `client_packet`, `client_chat_received`, `client_http_response`, `submit_custom_geometry` (fast-path no-op), `/feet prices`, enhanced `/feet status`, and 10-tick / dirty session sync without holding mutex across host calls.

## Verification Results (Phase 1B)

- `cargo test`: **35/35 passed** (`commands`, `config`, `http`, `hud`, `json`, `location`, `party`, `prices`, `protocol`, `render3d`, `text`, `ticks`, `ui`)
- `cargo clippy --all-targets -- -D warnings`: **0 warnings, 0 errors**
- `cargo horizon-mod check --uses`: **passed** (**500 API items, 23 hooks**, **`Nightly compatibility: portable`**)
- `cargo horizon-mod build`: **passed** (`target/horizon-mod/feet.hmod`, **`Nightly compatibility: portable`**)
- `cargo horizon-mod check target/horizon-mod/feet.hmod`: skipped native check due to upstream SDK release missing `windows-msvc` archive (`runtime-x86_64-pc-windows-msvc.tar.xz`, `api-x86_64-pc-windows-msvc.tar.xz`); Horizon launcher uses GNU toolchain for `native-build`.
- `horizon-launcher native-build`: **not run** (awaiting explicit user approval per `AGENTS.md`).

## Notes & Gotchas

- **No Cargo env vars in `native-build`:** `horizon-launcher native-build` compiles staged mods directly with `rustc` (GNU), so `env!("CARGO_PKG_VERSION")` fails — always use `MOD_VERSION = "0.1.0"`.
- **GUI-subsystem launcher CLI:** On Windows, pipe `horizon-launcher.exe native-build ... | Out-String` in PowerShell so stdout attaches and the shell waits.
- **Native `ClientSession` replaces packet decoding for HUD text:** Horizon `0342a42` exposes decoded sidebar, tab list, titles/actionbar, boss bars, latency, and server info directly via `host.client_session()` + `host.text_string(&Text)`.
- **Verified in game (2026-12-27):** Phase 0 barebone + Phase 1A (`Right Shift`, ClickGUI, toggles/sliders/accent/search, HUD editor drag, config persistence). Pending re-test: deferred `/feet` command screen open fix + all Phase 1B hooks (`/feet status`, `/feet prices`, SkyBlock location/party/TPS tracking).
