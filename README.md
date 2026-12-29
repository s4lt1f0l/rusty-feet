# Feet-Horizon

Client-side Hypixel SkyBlock utility mod for **Horizon** (Minecraft `26.4.1` in Rust), ported from [Feet](https://github.com/s4lt1f0l/feet) (BSD 3-Clause).

## Pinned Horizon Build

- **Build:** `nightly-2026-12-28-0ee5716` (MC `26.4.1`)
- **Commit:** `0ee5716f88bfaa425dfff7755b64244b5e99f17d`
- **Mixins pin:** `4b21053b491513f3991272cca1898e39889de06c`

Core modules use `horizon-mod-api` hooks. Opt-in `PackDisabler` and `DyePreview` declare `[[native.mixin]]` targets in [horizon-mod.toml](horizon-mod.toml), making the packaged `.hmod` exact-build-only for the pinned nightly.

## Modules (58)

- **UI (1):** ClickGUI & HUD Editor
- **SkyBlock (19):** Ragnarock, Ultra Rare Book Alert, Party Commands, Corpse Profit, Croesus Profit, Sack Value, Magical Power, Item List, Dye Preview, Navigation, Corpse Path, Key Shortcuts, Loadout Keybinds, Pack Disabler, Protect Item, Slot Locking, and helpers
- **Dungeon (1):** Route Guide / Etherwarp Aim
- **Kuudra (9):** Supplies (hardcoded `5.0` reel radius), Build, Pearls, Reminders, P5 Timer, Hit Indicator, Trackers, Armor Stacks, QoL (including armor stand hiding and opt-in shop keybinds/blockers)
- **Rift (6):** Crux Talisman, Dance Room, Enigma Souls, Mirrorverse Parkour, Vampire Slayer, Timecharm Guide
- **Render (22):** Chat Waypoints, Viewmodel, Camera Tweaks, Time/Dark Mode, Block Overlay, Dropped Items, Player Visuals, Nametag Hider, Render/HUD Hiders, Loading Screen, Arrow Hitboxes, Sound Manager, Lava Replacement, Rarity Outline, Peach Blossom, and HUD widgets

ClickGUI opens with `Right Shift` (configurable). Modules can be searched by name or inner setting label; disabled modules and disabled parent settings collapse their dropdowns.

## Commands

- `/feet` — open ClickGUI / help
- `/fnav` — SkyBlock navigation waypoints
- `/feet pd` — Pack Disabler whitelist and replacement editor
- `/feet dye` — Dye Preview screen
- `/feet ks` — Key Shortcuts manager
- `/feet loadout` — Loadout Keybinds manager

## Build & Verification

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo horizon-mod build
cargo horizon-mod check target/horizon-mod/feet.hmod
```

To build natively into a local Horizon instance:

```powershell
horizon-launcher native-build C:\Users\Admin\Documents\Projects\Feet-Horizon --instance Horizon --trust-native-code
```

## License & Docs

- [LICENSE](LICENSE) (BSD 3-Clause) and [NOTICE](NOTICE) (third-party data & behavioral attributions)
- [MOD_FEATURES.md](MOD_FEATURES.md) — cross-mod feature comparison reference
- [docs/adr/](docs/adr/) — architecture decision records
- [docs/issues/](docs/issues/) — tracked open follow-ups
