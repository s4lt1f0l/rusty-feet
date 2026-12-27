# ADR 0002: Kuudra Safety and Waypoint Invariants

- **Status:** Accepted
- **Date:** 2026-12-27

## Context

Opt-in Kuudra modules under `Category::Kuudra` include local input blockers, chat filters, and hardcoded island geometry. Certain behaviors are safety or ordering invariants that must not regress during refactors.

## Decisions

1. **Boss jump blocker yields on Danger Zone (`src/features/kuudra/qol.rs`):** `should_block_boss_jump` MUST always return `false` when `in_danger_zone` is `true`, so players are never blocked from jumping out of a `JUMP!` terracotta danger zone during Boss P4/P5.
2. **Ballista drop-off and pile ordering (`src/features/kuudra/waypoints_data.rs`):**
   - `drop_off` holds the six supply drop-off coordinates around the main Ballista platform in order: Shop, Triangle, Equals, Slash, X Cannon, X.
   - `piles` is indexed strictly in `Pile` enum order: `X`, `XCannon`, `Square`, `Slash`, `Equals`, `Triangle`, `Shop`.
3. **Elle dialogue filter preserves phase transitions (`src/features/kuudra/build.rs`):** The Elle spam dialogue filter must always keep critical phase-transition and start lines so run state tracking is never dropped.

## Consequences

- Reordering `piles` without updating `Pile` enum discriminants will render beacons at the wrong landmarks.
- Suppressing critical Elle lines breaks phase transitions and downstream timers.
- Blocking jumps inside a `JUMP!` Danger Zone causes unfair boss deaths.
