# AGENTS.md — Feet-Horizon

Client-side Hypixel SkyBlock utility mod for **Horizon** (Minecraft 26.4.1 in Rust), ported feature-by-feature from the separate Fabric repo at `C:\Users\Admin\Documents\Projects\Feet`.

## Pinned Horizon Build

- **Instance:** `Horizon` (launcher data in `%APPDATA%\horizon-launcher`)
- **Build:** `nightly-2026-12-25-0342a42` (MC `26.4.1`)
- **Commit:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667`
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
- Through-wall rendering (ESP, tracers, highlights), hidden-info displays, and danger zones are gray areas — ask the user before building one (Kuudra 3D defaults approved per Q8 with per-module `through_walls` toggle).

## Architecture & Coding Rules

- Keep pure feature logic in plain Rust modules (`src/rules.rs` or per-feature logic modules) with **no `mod_api` imports**, tested with `cargo test`.
- Keep `horizon-mod-api` calls in thin hook adapters (`src/lib.rs` / hook modules).
- Prefer the least powerful Horizon mechanism: `horizon-mod-api` hooks before `[[native.mixin]]`.
- Treat `.horizon/sdk/` as the source of truth for hook signatures — never guess API names.
- Hot-path hooks (tick, render) do the cheapest check first and allocate nothing when idle.
- Use poisoned-mutex recovery (`unwrap_or_else(|e| e.into_inner())`) instead of panicking with `.unwrap()`.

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
- `port-mod-to-horizon` (from `horizon-rust/horizon`) — Horizon porting workflow, `PORT.md` tracking, SDK verification.
- `rust-skills` (from `leonardomso/rust-skills`) — idiomatic Rust rules and Microsoft Pragmatic Rust Guidelines.
- YOU MUST ASK TO CLARIFY MY INTENTION BEFORE DOING ANYTHING
