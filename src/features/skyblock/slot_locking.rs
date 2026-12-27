use crate::core::json::{JsonValue, parse_json, to_json_string};
use std::collections::{BTreeMap, BTreeSet};

pub const SLOT_LOCKS_PATH: &str = "feet/slot-locks.json";
const FEEDBACK_COOLDOWN_MS: u64 = 250;
const MAX_LINE_STEPS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockKeyOutcome {
    None,
    ToggledLock { slot: u32, locked: bool },
    Bound { hotbar: u32, inv: u32 },
    Unbound { hotbar: u32, inv: u32 },
    InvalidBindPair,
}

#[derive(Debug, Default)]
pub struct SlotLockingState {
    pub locked_slots: BTreeSet<u32>,
    pub bindings: BTreeMap<u32, u32>,
    pub loaded: bool,
    pub dirty: bool,
    pub bind_key_held: bool,
    pub drag_origin: Option<u32>,
    pub bound_during_hold: bool,
    last_feedback_ms: u64,
}

fn normalize_pair(a: u32, b: u32) -> Option<(u32, u32)> {
    if a <= 8 && (9..=35).contains(&b) {
        Some((a, b))
    } else if b <= 8 && (9..=35).contains(&a) {
        Some((b, a))
    } else {
        None
    }
}

impl SlotLockingState {
    pub fn load_from_json(&mut self, raw: &str) {
        self.locked_slots.clear();
        self.bindings.clear();
        if let Ok(value) = parse_json(raw) {
            if let Some(arr) = value.get("locked").and_then(JsonValue::as_array) {
                for entry in arr {
                    if let Some(n) = entry.as_f64()
                        && n.is_finite()
                        && (0.0..=35.0).contains(&n)
                    {
                        self.locked_slots.insert(n as u32);
                    }
                }
            }
            if let Some(entries) = value.get("bindings").and_then(JsonValue::as_object) {
                for (k, v) in entries {
                    let Ok(a) = k.parse::<u32>() else {
                        continue;
                    };
                    let Some(b_f) = v.as_f64() else {
                        continue;
                    };
                    if !b_f.is_finite() || !(0.0..=35.0).contains(&b_f) {
                        continue;
                    }
                    let b = b_f as u32;
                    if let Some((hotbar, inv)) = normalize_pair(a, b) {
                        self.remove_binding_for(hotbar);
                        self.remove_binding_for(inv);
                        self.bindings.insert(hotbar, inv);
                        self.bindings.insert(inv, hotbar);
                    }
                }
            }
        }
        self.loaded = true;
        self.dirty = false;
    }

    pub fn to_json(&self) -> String {
        let locked = self
            .locked_slots
            .iter()
            .map(|&s| JsonValue::Number(f64::from(s)))
            .collect();
        let bindings = self
            .canonical_pairs()
            .into_iter()
            .map(|(hotbar, inv)| (hotbar.to_string(), JsonValue::Number(f64::from(inv))))
            .collect();
        let obj = JsonValue::Object(vec![
            ("locked".to_owned(), JsonValue::Array(locked)),
            ("bindings".to_owned(), JsonValue::Object(bindings)),
        ]);
        to_json_string(&obj)
    }

    pub fn canonical_pairs(&self) -> Vec<(u32, u32)> {
        self.bindings
            .iter()
            .filter_map(|(&k, &v)| (k <= 8 && (9..=35).contains(&v)).then_some((k, v)))
            .collect()
    }

    pub fn is_locked(&self, slot: u32) -> bool {
        self.locked_slots.contains(&slot)
    }

    pub fn bound_partner(&self, slot: u32) -> Option<u32> {
        self.bindings.get(&slot).copied()
    }

    pub fn swap_pair_for(&self, player_slot: u32) -> Option<(u32, u8)> {
        let partner = self.bound_partner(player_slot)?;
        let (hotbar, inv) = normalize_pair(player_slot, partner)?;
        Some((inv, hotbar as u8))
    }

    pub fn on_lock_key_pressed(&mut self, hovered_player_slot: Option<u32>) {
        if !self.bind_key_held {
            self.bind_key_held = true;
            self.drag_origin = hovered_player_slot.filter(|&s| s <= 35);
            self.bound_during_hold = false;
        }
    }

    pub fn on_click_while_holding_lock(&mut self, clicked_player_slot: u32) -> LockKeyOutcome {
        if !self.bind_key_held || clicked_player_slot > 35 {
            return LockKeyOutcome::None;
        }
        match self.drag_origin {
            Some(origin) if origin != clicked_player_slot => {
                self.bound_during_hold = true;
                self.drag_origin = None;
                self.toggle_binding(origin, clicked_player_slot)
            }
            Some(_) => LockKeyOutcome::None,
            None => {
                self.drag_origin = Some(clicked_player_slot);
                LockKeyOutcome::None
            }
        }
    }

    pub fn on_lock_key_released(&mut self, hovered_player_slot: Option<u32>) -> LockKeyOutcome {
        if !self.bind_key_held {
            return LockKeyOutcome::None;
        }
        let origin = self.drag_origin.take();
        let did_bind = self.bound_during_hold;
        self.bind_key_held = false;
        self.bound_during_hold = false;
        if did_bind {
            return LockKeyOutcome::None;
        }
        let hovered = hovered_player_slot.filter(|&s| s <= 35);
        match (origin, hovered) {
            (Some(a), Some(b)) if a != b => self.toggle_binding(a, b),
            (Some(slot), _) | (None, Some(slot)) => {
                let locked = if self.locked_slots.contains(&slot) {
                    self.locked_slots.remove(&slot);
                    false
                } else {
                    self.locked_slots.insert(slot);
                    true
                };
                self.dirty = true;
                LockKeyOutcome::ToggledLock { slot, locked }
            }
            (None, None) => LockKeyOutcome::None,
        }
    }

    pub fn toggle_binding(&mut self, a: u32, b: u32) -> LockKeyOutcome {
        let Some((hotbar, inv)) = normalize_pair(a, b) else {
            return LockKeyOutcome::InvalidBindPair;
        };
        if self.bindings.get(&hotbar) == Some(&inv) {
            self.bindings.remove(&hotbar);
            self.bindings.remove(&inv);
            self.dirty = true;
            LockKeyOutcome::Unbound { hotbar, inv }
        } else {
            self.remove_binding_for(hotbar);
            self.remove_binding_for(inv);
            self.bindings.insert(hotbar, inv);
            self.bindings.insert(inv, hotbar);
            self.dirty = true;
            LockKeyOutcome::Bound { hotbar, inv }
        }
    }

    pub fn on_screen_closed(&mut self) {
        self.bind_key_held = false;
        self.drag_origin = None;
        self.bound_during_hold = false;
    }

    pub fn should_play_feedback(&mut self, now_ms: u64) -> bool {
        if now_ms.saturating_sub(self.last_feedback_ms) >= FEEDBACK_COOLDOWN_MS {
            self.last_feedback_ms = now_ms;
            true
        } else {
            false
        }
    }

    fn remove_binding_for(&mut self, slot: u32) {
        if let Some(old_partner) = self.bindings.remove(&slot) {
            self.bindings.remove(&old_partner);
        }
    }
}

pub fn format_outcome_message(outcome: LockKeyOutcome) -> Option<String> {
    match outcome {
        LockKeyOutcome::None => None,
        LockKeyOutcome::ToggledLock { slot, locked } => Some(if locked {
            format!("Slot Locking: locked slot {slot}.")
        } else {
            format!("Slot Locking: unlocked slot {slot}.")
        }),
        LockKeyOutcome::Bound { hotbar, inv } => Some(format!(
            "Slot Binding: bound hotbar {} <-> slot {inv}.",
            hotbar + 1
        )),
        LockKeyOutcome::Unbound { hotbar, inv } => Some(format!(
            "Slot Binding: unbound hotbar {} <-> slot {inv}.",
            hotbar + 1
        )),
        LockKeyOutcome::InvalidBindPair => Some(
            "Slot Binding: pair one hotbar slot (1-9) with one inventory slot (9-35).".to_owned(),
        ),
    }
}

pub fn line_points_2d(from: [f32; 2], to: [f32; 2]) -> Vec<[f32; 4]> {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let dist = dx.hypot(dy);
    if !dist.is_finite() {
        return Vec::new();
    }
    let steps = (dist / 2.0).ceil().clamp(1.0, MAX_LINE_STEPS as f32) as usize;
    let mut out = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = from[0] + dx * t;
        let y = from[1] + dy * t;
        out.push([x - 1.0, y - 1.0, 2.0, 2.0]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_roundtrip_normalizes_and_keeps_symmetry() {
        let raw = r#"{"locked":[0,5,35,99],"bindings":{"9":0,"1":12,"2":3}}"#;
        let mut st = SlotLockingState::default();
        st.load_from_json(raw);
        assert!(st.loaded);
        assert!(!st.dirty);
        assert_eq!(st.locked_slots.iter().copied().collect::<Vec<_>>(), vec![0, 5, 35]);
        assert_eq!(st.bound_partner(0), Some(9));
        assert_eq!(st.bound_partner(9), Some(0));
        assert_eq!(st.bound_partner(1), Some(12));
        assert_eq!(st.bound_partner(12), Some(1));
        assert_eq!(st.bound_partner(2), None);
        assert_eq!(st.swap_pair_for(0), Some((9, 0)));
        assert_eq!(st.swap_pair_for(9), Some((9, 0)));

        let out = st.to_json();
        let mut reparsed = SlotLockingState::default();
        reparsed.load_from_json(&out);
        assert_eq!(reparsed.locked_slots, st.locked_slots);
        assert_eq!(reparsed.bindings, st.bindings);
        assert_eq!(reparsed.canonical_pairs(), vec![(0, 9), (1, 12)]);
    }

    #[test]
    fn tap_key_toggles_lock() {
        let mut st = SlotLockingState::default();
        st.on_lock_key_pressed(Some(4));
        assert_eq!(
            st.on_lock_key_released(Some(4)),
            LockKeyOutcome::ToggledLock { slot: 4, locked: true }
        );
        assert!(st.is_locked(4));
        assert!(st.dirty);

        st.on_lock_key_pressed(Some(4));
        assert_eq!(
            st.on_lock_key_released(Some(4)),
            LockKeyOutcome::ToggledLock { slot: 4, locked: false }
        );
        assert!(!st.is_locked(4));
    }

    #[test]
    fn hold_drag_and_click_bind_and_unbind() {
        let mut st = SlotLockingState::default();
        st.on_lock_key_pressed(Some(0));
        assert_eq!(
            st.on_lock_key_released(Some(18)),
            LockKeyOutcome::Bound { hotbar: 0, inv: 18 }
        );
        assert_eq!(st.swap_pair_for(0), Some((18, 0)));
        assert_eq!(st.swap_pair_for(18), Some((18, 0)));

        st.on_lock_key_pressed(Some(18));
        assert_eq!(
            st.on_click_while_holding_lock(0),
            LockKeyOutcome::Unbound { hotbar: 0, inv: 18 }
        );
        assert_eq!(st.drag_origin, None);
        assert_eq!(st.on_click_while_holding_lock(1), LockKeyOutcome::None);
        assert_eq!(
            st.on_click_while_holding_lock(19),
            LockKeyOutcome::Bound { hotbar: 1, inv: 19 }
        );
        assert_eq!(st.drag_origin, None);
        assert_eq!(st.on_lock_key_released(Some(19)), LockKeyOutcome::None);
        assert_eq!(st.bound_partner(0), None);
        assert_eq!(st.bound_partner(18), None);
        assert_eq!(st.swap_pair_for(1), Some((19, 1)));
        assert_eq!(st.swap_pair_for(19), Some((19, 1)));
    }

    #[test]
    fn formats_lock_outcome_messages() {
        assert_eq!(format_outcome_message(LockKeyOutcome::None), None);
        assert_eq!(
            format_outcome_message(LockKeyOutcome::ToggledLock {
                slot: 4,
                locked: true
            }),
            Some("Slot Locking: locked slot 4.".to_owned())
        );
        assert_eq!(
            format_outcome_message(LockKeyOutcome::ToggledLock {
                slot: 4,
                locked: false
            }),
            Some("Slot Locking: unlocked slot 4.".to_owned())
        );
        assert_eq!(
            format_outcome_message(LockKeyOutcome::Bound { hotbar: 0, inv: 18 }),
            Some("Slot Binding: bound hotbar 1 <-> slot 18.".to_owned())
        );
        assert_eq!(
            format_outcome_message(LockKeyOutcome::Unbound { hotbar: 2, inv: 20 }),
            Some("Slot Binding: unbound hotbar 3 <-> slot 20.".to_owned())
        );
        assert_eq!(
            format_outcome_message(LockKeyOutcome::InvalidBindPair),
            Some("Slot Binding: pair one hotbar slot (1-9) with one inventory slot (9-35).".to_owned())
        );
    }

    #[test]
    fn rebind_cleans_up_previous_pairs_and_rejects_invalid() {
        let mut st = SlotLockingState::default();
        assert_eq!(st.toggle_binding(0, 1), LockKeyOutcome::InvalidBindPair);
        assert_eq!(st.toggle_binding(9, 10), LockKeyOutcome::InvalidBindPair);
        assert_eq!(
            st.toggle_binding(0, 9),
            LockKeyOutcome::Bound { hotbar: 0, inv: 9 }
        );
        assert_eq!(
            st.toggle_binding(0, 10),
            LockKeyOutcome::Bound { hotbar: 0, inv: 10 }
        );
        assert_eq!(st.bound_partner(9), None);
        assert_eq!(st.bound_partner(0), Some(10));
        assert_eq!(st.bound_partner(10), Some(0));

        assert_eq!(
            st.toggle_binding(1, 10),
            LockKeyOutcome::Bound { hotbar: 1, inv: 10 }
        );
        assert_eq!(st.bound_partner(0), None);
        assert_eq!(st.bound_partner(1), Some(10));
        assert_eq!(st.bound_partner(10), Some(1));
    }

    #[test]
    fn screen_close_clears_transient_hold_state() {
        let mut st = SlotLockingState::default();
        st.on_lock_key_pressed(Some(2));
        st.on_screen_closed();
        assert!(!st.bind_key_held);
        assert_eq!(st.drag_origin, None);
        assert_eq!(st.on_lock_key_released(Some(2)), LockKeyOutcome::None);
    }

    #[test]
    fn line_points_spans_endpoints() {
        let pts = line_points_2d([0.0, 0.0], [10.0, 0.0]);
        assert_eq!(pts.len(), 6);
        assert_eq!(pts[0], [-1.0, -1.0, 2.0, 2.0]);
        assert_eq!(pts[5], [9.0, -1.0, 2.0, 2.0]);
    }
}
