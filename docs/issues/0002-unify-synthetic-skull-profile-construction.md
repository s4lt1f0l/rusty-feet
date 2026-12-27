# Issue 0002: Unify synthetic skull profile construction in `SyntheticStackCache`

- **Status:** Open
- **Source comment (Excuse):** `// Fallback when outside a loaded world or codec refuses: build NBT directly.`
- **Location:** `src/core/item.rs` (`SyntheticStackCache::build_skull_stack`)

## Problem

`build_skull_stack` attempts three separate representations sequentially:

1. Full `host.item_from_json(...)` with `name`, `id`, and `properties`.
2. Minimal `host.item_from_json(...)` with only `properties`.
3. Manual `ItemStack::apply_components` constructing `minecraft:profile` NBT directly.

The comment excused keeping speculative fallback layers instead of establishing and testing the single canonical `minecraft:profile` format accepted by Horizon.

## Proposed Fix

Verify in-game which `minecraft:profile` encoding Horizon's renderer and `item_from_json` require (both in-world and outside a world), collapse `build_skull_stack` to that single path, and add a targeted regression test or fallback telemetry if a payload is ever refused.
