pub const MAX_HIGHLIGHT_ITEMS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DroppedItemsConfig {
    pub enabled: bool,
    pub scale: f64,
    pub highlight: bool,
    pub rarity_color: bool,
    pub box_opacity: f64,
    pub fill_box: bool,
    pub max_distance: f64,
}

impl Default for DroppedItemsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            scale: 1.0,
            highlight: true,
            rarity_color: true,
            box_opacity: 0.85,
            fill_box: false,
            max_distance: 24.0,
        }
    }
}

pub fn clamped_scale(cfg: &DroppedItemsConfig) -> f32 {
    if cfg.scale.is_finite() {
        cfg.scale.clamp(0.5, 2.5) as f32
    } else {
        1.0
    }
}

pub fn should_scale(cfg: &DroppedItemsConfig) -> bool {
    cfg.enabled && (clamped_scale(cfg) - 1.0).abs() > 0.01
}

pub fn dropped_item_bob_and_spin(age: f32, bob_offset: f32) -> (f32, f32) {
    let a = if age.is_finite() { age } else { 0.0 };
    let b = if bob_offset.is_finite() {
        bob_offset
    } else {
        0.0
    };
    let bob = (a / 10.0 + b).sin() * 0.1 + 0.1;
    let spin_deg = (a / 20.0 + b).to_degrees();
    (bob, spin_deg)
}

pub fn dropped_item_aabb(pos: [f64; 3], scale: f32) -> ([f64; 3], [f64; 3]) {
    let s = if scale.is_finite() {
        f64::from(scale.clamp(0.5, 2.5))
    } else {
        1.0
    };
    let hw = 0.18 * s;
    let h = 0.36 * s;
    (
        [pos[0] - hw, pos[1], pos[2] - hw],
        [pos[0] + hw, pos[1] + h, pos[2] + hw],
    )
}

pub fn pack_argb(rgb: u32, opacity: f64) -> u32 {
    let op = if opacity.is_finite() {
        opacity.clamp(0.0, 1.0)
    } else {
        0.85
    };
    let a = (op * 255.0).round() as u32;
    (a << 24) | (rgb & 0x00FF_FFFF)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_threshold_and_clamping() {
        let mut cfg = DroppedItemsConfig::default();
        assert!(!should_scale(&cfg));
        cfg.enabled = true;
        assert!(!should_scale(&cfg));
        cfg.scale = 1.005;
        assert!(!should_scale(&cfg));
        cfg.scale = 1.5;
        assert!(should_scale(&cfg));
        cfg.scale = 9.0;
        assert_eq!(clamped_scale(&cfg), 2.5);
        cfg.scale = 0.1;
        assert_eq!(clamped_scale(&cfg), 0.5);
        cfg.scale = f64::NAN;
        assert_eq!(clamped_scale(&cfg), 1.0);
    }

    #[test]
    fn bob_spin_and_aabb_stay_finite_and_centered() {
        let (bob0, spin0) = dropped_item_bob_and_spin(0.0, 0.0);
        assert!((bob0 - 0.1).abs() < 1e-6);
        assert!((spin0 - 0.0).abs() < 1e-6);

        let (bob_bad, spin_bad) = dropped_item_bob_and_spin(f32::NAN, f32::INFINITY);
        assert!(bob_bad.is_finite() && spin_bad.is_finite());

        let (min, max) = dropped_item_aabb([5.0, 64.0, -3.0], 2.0);
        assert!((min[0] - 4.64).abs() < 1e-6);
        assert!((max[0] - 5.36).abs() < 1e-6);
        assert!((min[1] - 64.0).abs() < 1e-6);
        assert!((max[1] - 64.72).abs() < 1e-6);
    }
}
