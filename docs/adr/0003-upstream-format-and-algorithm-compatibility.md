# ADR 0003: Upstream Format and Algorithm Compatibility

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

Feet-Horizon interoperates with Hypixel server strings, Odin's dungeon room core database, and SkyBlock rendering/cache contracts. Several details look arbitrary in isolation but are required for exact compatibility.

## Decisions

1. **Dungeon room core hashing (`src/features/dungeon/route_guide.rs`):** `java_string_hash` implements Java's `String.hashCode()` over UTF-16 code units, and `compute_room_core` samples blocks from `y = 140` down to `y = 12` to match Odin's `rooms.json` and Feet's `WorldScan.kt#getRoomCore`.
2. **Lobby ID suffix cap (`src/core/location.rs`):** `parse_lobby_id` caps the scoreboard lobby suffix at 6 word characters (`\w{0,6}`) to match Hypixel formatting and Feet's `LocationUtils.kt`.
3. **Poisoning-safe item icon fallback cache (`src/core/item.rs`):** When `DrawContext::item_stack` returns `false`, `SyntheticStackCache::store_fallback` overwrites the cache entry for that item ID with a plain stack so failing payloads are never retried every frame.
4. **Third-party attributions (`NOTICE`):** Attribution for external data and grammar references (`meowdding-repo`, `Roughly Enough Items`, `NotEnoughUpdates-REPO`, `SkyHanni-REPO`, `Odin`, `IQ`) lives in the repository `NOTICE` file as the single source of truth rather than scattered inline comments.

## Consequences

- Changing `java_string_hash` to UTF-8 or a different hash algorithm invalidates all embedded room core IDs in `rooms_data.rs`.
- Removing fallback overwrite in `SyntheticStackCache::store_fallback` would cause per-frame codec/serialization churn on rejected stacks.
