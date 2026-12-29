# ADR 0001: Horizon Portability and Host Contracts

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

Feet-Horizon targets Horizon Nightlies (`nightly-2026-12-28-0ee5716`, MC `26.4.1`, commit `0ee5716f88bfaa425dfff7755b64244b5e99f17d`, mixins pin `4b21053b491513f3991272cca1898e39889de06c`). Core features stay on portable `horizon-mod-api` hooks; only opt-in `PackDisabler` and `DyePreview` declare `[[native.mixin]]` targets (exact-build-only). Several host-boundary constants and control-flow choices encode constraints from Horizon's runtime API rather than being obvious from local code.

## Decisions

1. **HTTP concurrency cap (`src/core/http.rs`):** `MAX_IN_FLIGHT` is pinned to `6` to stay safely below Horizon's `MAX_PENDING_HTTP = 8` hard limit across concurrent price, repo, and dye requests.
2. **Portable lava replacement (`src/features/render/lava_replacement.rs`):** Lava replacement uses `BlockPart::block_render_visibility` and `SectionGeometry` instead of mixins. Quad builders emit counter-clockwise (CCW) vertex winding in section-local `0.0..=16.0` coordinates (seen from `+Y` for tops and from outside for horizontal sides).
3. **Escape key fall-through on mod screens (`src/lib.rs`, `src/core/ui.rs`):** When no search field is focused, `screen_key_pressed_pre` returns `Flow::Continue` for `key.keyboard.escape` so Horizon closes the mod screen natively instead of stranding the player in the screen.

## Consequences

- Increasing `MAX_IN_FLIGHT` past `8` will cause host HTTP refusals (`TooMany`).
- Flipping quad winding in `lava_replacement.rs` will backface-cull rendered water surfaces.
- Returning `Flow::Cancel` on unfocused Escape will break native screen closing.
