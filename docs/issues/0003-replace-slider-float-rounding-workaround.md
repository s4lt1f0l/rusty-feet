# Issue 0003: Replace slider `* 1000.0 / 1000.0` float rounding hack in ClickGUI

- **Status:** Open
- **Source comment (Excuse):** `// Avoid ugly float tails like 1.2000000000000002 in display/JSON.`
- **Location:** `src/core/ui.rs` (slider snapping helper)

## Problem

Slider values are snapped and then rounded using `(snapped.clamp(min, max) * 1000.0).round() / 1000.0` to hide IEEE-754 decimal tails like `1.2000000000000002`. This silently truncates any slider step finer than `0.001` and still leaves binary floating-point artifacts in memory.

## Proposed Fix

Derive display/JSON decimal precision directly from the slider's `step` (or store integer step indices in config/UI and compute `min + idx * step` when reading).
