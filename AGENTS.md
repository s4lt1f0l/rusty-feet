# AGENTS.md — Feet-Horizon

Client-side Hypixel SkyBlock utility mod for **Horizon** (Minecraft 26.4.1 in Rust), ported feature-by-feature from the separate Fabric repo at `C:\Users\Admin\Documents\Projects\Feet`.

## Mandatory Workflow Rules

- **Clarify intent before acting:** **YOU MUST ASK TO CLARIFY MY INTENTION BEFORE DOING ANYTHING.** Before editing files, implementing features, or running builds, ask concise clarifying questions to confirm scope, target behavior, and edge cases, and wait for the answer before proceeding.
- **Mandatory post-port adversarial audit (assume 0 features work until proven):** After porting any batch of features to Rust, treat the first green compile as incomplete and immediately run a second adversarial pass as if the user already reported *"absolutely 0 feature worked, this has already happened many times before — it's not porting the logic in, it's just giving a barebone."* Fix every gap before handoff:
  - **Full behavioral parity (no barebones or guessed formulas):** Port real physics, geometry, and mechanics against Feet's Kotlin source, Odin, IQ, or `MOD_FEATURES.md` — guarding against past failures: Kuudra pearl trajectory (`1.5` speed, `0.99` drag, `0.03` gravity, 7-zone areas vs stub cues), yaw-rotated giant supply offsets (`+3.7` at `yaw + 130°`, `y = 75`, `giant.y < 67` vs `giant.y + 2.0`), live build-pile stands (vs static 7-slot arrays), full `Viewmodel` (anchor pivot, swing styles, opacity, empty hand), and per-frame Odin `Etherwarp` DDA (`stand_offset`, `blocks_feet`, `no_hitbox`, Conduit vs AOTV eye height).
  - **Verify real Hypixel formats, entities, and endpoints (no circular tests):** Check primary specs (`C:\Users\Admin\Documents\Projects\Feet\recap\research\*.md`, Feet Kotlin, verified captures) — guarding against past failures: invisible unnamed magma-cube tentacles (not `max_health >= 200`), supply pickup progress on **titles** (not action bar), exact Fresh chat text (`"bonus doubles"`, not `"doubled"`), SkyBlock mob nametags on `minecraft:armor_stand`, PUA glyphs in Accessory Bag titles, and oversized Hypixel bulk endpoints (`api.hypixel.net/v2/skyblock/bazaar|items`) vs `lb.tricked.pro` + embedded catalogs. Fixtures must come verbatim from verified specs; treat colliding or nonsensical assertions as bugs, not expectations.
  - **Verify engine contracts in Horizon source (`%APPDATA%\horizon-launcher\native\source\<commit>\crates\`):** Check actual Horizon execution, not docstrings alone — guarding against past failures: slot overlays in `screen_render_foreground` behind tooltips (not `screen_render_post` over tooltips), `GuiDraw::Item` ignored in `hud_layout.rs` (use `DrawContext::item_stack`), `render_living_pre`/`render_non_living_pre` skipped for `minecraft:armor_stand` (use `render_name_tag`), `cam.position` already being camera eye/3rd-person (not feet), `host.playing() == false` in ClickGUI/pause/loading screens, `host.screen_title()` and `ScreenView::{title, menu}` being `None` on client-opened screens (Inventory `E`) while `host.mod_screen()` is `Some(MOD_ID)` only on Feet's GUI, `sky_environment` multiplayer-only, `mod_geometry.rs` ORing alpha with `0xF8` without shaders, HTTP concurrency `< 8` (`MAX_IN_FLIGHT = 6`), and unfocused `Escape` returning `Flow::Continue` on mod screens.
  - **Reachability, live-sync & runtime dry-run trace in `src/lib.rs`:** Trace every new or edited hook (`screen_render_post`, `container_mouse_input_pre`, `screen_key_*`, `submit_custom_geometry`, etc.) end-to-end with concrete boundary values (`playing = false`, `mod_screen = None`, `screen_title = None`, `area = Island::Unknown`, `local_id = 0`, `in_kuudra = false`, `pressed = true/false`). Config-to-atomic caches must sync outside `host.playing()` (tick, connect, level load, first GUI frame, live on ClickGUI click/drag/key), and no upstream early return (`submit_custom_geometry`'s Kuudra/Rift guard, `screen_title().is_none()`, `area == Island::Unknown` when `everywhere = true`, or `local_id == 0`) may skip or misfire the new code.
  - **Hook-level integration tests on `Feet`:** Pure-module tests never catch dead hook glue. Add tests in `src/lib.rs`'s `hook_integration_tests` (using mock `WorldDrawContext`/`DrawContext` and `Feet` sync/draw entry points) exercising `playing = false`, `Island::Unknown`, `local_id = 0`, and zero unrelated feature state so unreachable hooks or missing syncs fail `cargo test`.

## Pinned Horizon Build

- **Instance:** `Horizon` (launcher data in `%APPDATA%\horizon-launcher`)
- **Build:** `nightly-2026-12-28-0ee5716` (MC `26.4.1`)
- **Commit:** `0ee5716f88bfaa425dfff7755b64244b5e99f17d`
- **Mixins pin:** `4b21053b491513f3991272cca1898e39889de06c`
- **Never** add a `rust-toolchain.toml` — the pinned Horizon SDK controls the toolchain for native and WebAssembly builds.

## Porting Source & Licenses

- **Exception to `port-mod-to-horizon`'s "don't read original code" rule:** `C:\Users\Admin\Documents\Projects\Feet` is the user's own BSD 3-Clause repository. Reading Feet's own Kotlin source is allowed as the behavioral specification when porting each feature.
- Still **never** copy unlicensed (e.g., OperationPotato ItemList) or GPL-3 (e.g., Devonian) third-party code. Keep third-party attributions in `NOTICE` and keep `LICENSE` (BSD 3-Clause).
- Do not modify files inside `C:\Users\Admin\Documents\Projects\Feet` from this repo.

## Hypixel Allowed Modifications Rules

- Stay **visual / informational only**. Never rotate the camera, press keys, click, use items, move the player, or send/forge game packets on the player's behalf.
- Chat/commands are sent only on explicit user action, one message per action.
- **Explicit user-approved Kuudra exception (Q7=C, 2026-12-27):** Opt-in Kuudra modules under `Category::Kuudra` may expose automated `/pc` callouts, Kuudra Auto Requeue, local Shitter List / Party Finder auto-kick, local input blockers (Pickobulus, Atomsplit, Boss Jump yielding on Danger Zone, Lava Teleport, Menu Slot, Cannon Auto Close), and 1-press Shop Keybinds / Middle-Click Shop. All new Kuudra modules and opt-in automation toggles **default off**, and automated chat/commands route through the shared `PartyChatOutbox` (`>= 1,000 ms` minimum gap + key dedup). **Auto GFS remains excluded.**
- **Explicit user-approved PackDisabler exception (2026-12-27):** Opt-in `pack_disabler` module under `Category::SkyBlock` (default **off**) may use `[[native.mixin]]` on `server_packs::Game::handle_pack_push` (opt-in toggle default **off**) to bypass Hypixel SkyBlock's forced server resource pack and reply `ACCEPTED`/`DOWNLOADED`/`SUCCESSFULLY_LOADED`, plus `item_draw::Game::{draw_item_model, resolve_item_in_hand}` for per-item SkyBlock ID model whitelisting and custom item/skull replacements.
- Through-wall rendering (ESP, tracers, highlights), hidden-info displays, and danger zones are gray areas — ask the user before building one (Kuudra 3D defaults approved per Q8 with per-module `through_walls` toggle).

## Architecture & Coding Rules

- Keep pure feature logic in plain Rust modules (`src/rules.rs` or per-feature logic modules) with **no `mod_api` imports**, tested with `cargo test`.
- Keep `horizon-mod-api` calls in thin hook adapters (`src/lib.rs` / hook modules).
- Prefer the least powerful Horizon mechanism: `horizon-mod-api` hooks before `[[native.mixin]]`.
- Treat `.horizon/sdk/` as the source of truth for hook signatures — never guess API names.
- Hot-path hooks (tick, render) do the cheapest check first and allocate nothing when idle.
- Use poisoned-mutex recovery (`unwrap_or_else(|e| e.into_inner())`) instead of panicking with `.unwrap()`.

## Repo & Tooling Guardrails

- **Zero-comment ratchet (`docs/comment-ratchet.tsv`):** `src/comment_ratchet_test.rs` enforces `0` comments (`//`, `///`, `//!`, `/* */`) across non-excluded `.rs` files in `src/`. Never add comments in `.rs` files.
- **Windows `horizon-launcher.exe` GUI-subsystem invocation:** When approved to run `native-build`, invoke via `Start-Process -Wait -PassThru -NoNewWindow -RedirectStandardOutput ... -RedirectStandardError ...`, pass the workspace path explicitly (`native-build C:\Users\Admin\Documents\Projects\Feet-Horizon --instance Horizon --trust-native-code`), and verify `instances.json` and `native-mods.json`.

## Verification Commands

Prepend `%USERPROFILE%\.cargo\bin` to `PATH` if `cargo` is not on the default shell path:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod check --uses
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/feet.hmod
```

**Never** run `horizon-launcher native-build ... --trust-native-code` without explicit user approval.

## Skills
Local project skills in `.agents/skills/`:
- use CodeGraph mcp.
- use ponytail skill
- `port-mod-to-horizon` (from `horizon-rust/horizon`) — Horizon porting workflow and SDK verification.
- `rust-skills` (from `leonardomso/rust-skills`) — idiomatic Rust rules and Microsoft Pragmatic Rust Guidelines.


## Development Workflow

Follow these stages in order for every task.

1. **Understand the request.** Read the prompt and identify the required behavior and anything unclear or missing.

2. **Ask before coding.** Ask clarifying questions about ambiguities and wait for my answers. Do not fill gaps with silent assumptions.

3. **Implement.** Write the code according to the prompt and my answers.

4. **Verify against the original mod.** Assume your code is probably broken on the first attempt. Compare it with the original mod's source, checking:
   - Logic: control flow, conditions, order of operations, edge cases
   - Values: constants, timings, multipliers, limits, defaults, units
   - Behavior: features that are missing, added or changed
   Treat the original mod as the reference unless I have said otherwise. Fix any mismatches, and report anything you could not verify.

5. **Run an independent review.** Start a new agent with no context from the implementation. Give it the requirements, my answers, the code and the original mod. Instruct it to nitpick and to look for both obvious and subtle bugs.

6. **Fix the findings.** Confirm that each finding is real before fixing it, then verify the fix.

7. **Turn findings into lint rules.** For each confirmed issue, decide whether a lint rule could catch it automatically. If so, add the rule and check that it flags the faulty pattern but not the corrected code. If not, briefly explain why.