# Issue 0001: Remove dead `parkour_frames` placeholder in `src/lib.rs`

- **Status:** Open
- **Source comment (Excuse):** `// Computed below if needed; keep read lock brief`
- **Location:** `src/lib.rs` (`parkour_frames` binding inside `submit_custom_geometry`)

## Problem

`src/lib.rs` contains a dead placeholder binding:

```rust
let parkour_frames = if st.config.module_enabled("mirrorverse_parkour", false)
    && st.location.is_current_area(&[Island::Rift])
{
    None::<()>
} else {
    None
};
let _ = parkour_frames;
```

The comment excused keeping a no-op branch instead of deleting the unused variable or computing the frames directly where they are rendered.

## Proposed Fix

Remove the `parkour_frames` binding and `let _ = parkour_frames;`, or verify whether Mirrorverse Parkour frame computation already runs later in `submit_custom_geometry` and consolidate into one clean path.
