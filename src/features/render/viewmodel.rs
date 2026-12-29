pub const SWING_STYLES: &[&str] = &["Vanilla", "No Swing", "Subtle", "1.7 Poke", "Spin"];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewmodelConfig {
    pub enabled: bool,
    pub offset_x: f64,
    pub offset_y: f64,
    pub offset_z: f64,
    pub rot_pitch: f64,
    pub rot_yaw: f64,
    pub rot_roll: f64,
    pub scale: f64,
    pub mirror_offhand: bool,
    pub affect_empty_hand: bool,
    pub anchor_pivot: bool,
    pub no_equip_bob: bool,
    pub swing_style: usize,
    pub swing_scale: f64,
    pub item_alpha: f64,
    pub hide_offhand: bool,
    pub no_reequip_nbt: bool,
    pub no_reequip_all: bool,
    pub custom_hand_fov: bool,
    pub hand_fov: f64,
}

impl Default for ViewmodelConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            offset_x: 0.0,
            offset_y: 0.0,
            offset_z: 0.0,
            rot_pitch: 0.0,
            rot_yaw: 0.0,
            rot_roll: 0.0,
            scale: 1.0,
            mirror_offhand: true,
            affect_empty_hand: true,
            anchor_pivot: true,
            no_equip_bob: false,
            swing_style: 0,
            swing_scale: 1.0,
            item_alpha: 1.0,
            hide_offhand: false,
            no_reequip_nbt: true,
            no_reequip_all: false,
            custom_hand_fov: false,
            hand_fov: 70.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CustomHandPose {
    pub outer_translation: [f32; 3],
    pub outer_rotation: [f32; 3],
    pub outer_scale: f32,
    pub anchor: [f32; 3],
    pub swing_translation: [f32; 3],
    pub swing_rot_y_first: f32,
    pub swing_rot_z: f32,
    pub swing_rot_x: f32,
    pub swing_rot_y_last: f32,
    pub argb: u32,
}

fn clamp_finite(v: f64, min: f64, max: f64, fallback: f64) -> f32 {
    if v.is_finite() {
        v.clamp(min, max) as f32
    } else {
        fallback as f32
    }
}

fn rotate_xyz(v: [f32; 3], rx_deg: f32, ry_deg: f32, rz_deg: f32) -> [f32; 3] {
    let (sx, cx) = rx_deg.to_radians().sin_cos();
    let (sy, cy) = ry_deg.to_radians().sin_cos();
    let (sz, cz) = rz_deg.to_radians().sin_cos();
    let x1 = cz * v[0] - sz * v[1];
    let y1 = sz * v[0] + cz * v[1];
    let z1 = v[2];
    let x2 = cy * x1 + sy * z1;
    let y2 = y1;
    let z2 = -sy * x1 + cy * z1;
    let x3 = x2;
    let y3 = cx * y2 - sx * z2;
    let z3 = sx * y2 + cx * z2;
    [x3, y3, z3]
}

pub fn clamped_item_alpha(cfg: &ViewmodelConfig) -> f32 {
    clamp_finite(cfg.item_alpha, 0.1, 1.0, 1.0)
}

pub fn clamped_swing_scale(cfg: &ViewmodelConfig) -> f32 {
    clamp_finite(cfg.swing_scale, 0.0, 2.0, 1.0)
}

pub fn uses_custom_hand_draw(cfg: &ViewmodelConfig) -> bool {
    cfg.enabled && (cfg.swing_style != 0 || clamped_item_alpha(cfg) < 0.999)
}

pub fn should_cancel_hand(cfg: &ViewmodelConfig, is_offhand: bool) -> bool {
    cfg.enabled && is_offhand && cfg.hide_offhand
}

pub fn compute_hand_transform(
    cfg: &ViewmodelConfig,
    is_offhand: bool,
    has_item: bool,
    equip: f32,
) -> Option<([f32; 3], [f32; 3], f32)> {
    if !cfg.enabled || (!has_item && !cfg.affect_empty_hand) {
        return None;
    }
    let sign = if is_offhand && cfg.mirror_offhand {
        -1.0_f32
    } else {
        1.0_f32
    };
    let hand_sign = if is_offhand { -1.0_f32 } else { 1.0_f32 };
    let mut tx = clamp_finite(cfg.offset_x, -1.5, 1.5, 0.0) * sign;
    let mut ty = clamp_finite(cfg.offset_y, -1.5, 1.5, 0.0);
    let mut tz = clamp_finite(cfg.offset_z, -1.5, 1.5, 0.0);
    let rx = clamp_finite(cfg.rot_pitch, -180.0, 180.0, 0.0);
    let ry = clamp_finite(cfg.rot_yaw, -180.0, 180.0, 0.0) * sign;
    let rz = clamp_finite(cfg.rot_roll, -180.0, 180.0, 0.0) * sign;
    let scale = clamp_finite(cfg.scale, 0.2, 2.0, 1.0);
    if cfg.anchor_pivot {
        let a = [hand_sign * 0.56_f32, -0.52_f32, -0.72_f32];
        let rotated = rotate_xyz([a[0] * scale, a[1] * scale, a[2] * scale], rx, ry, rz);
        tx += a[0] - rotated[0];
        ty += a[1] - rotated[1];
        tz += a[2] - rotated[2];
    }
    if cfg.no_equip_bob && equip.is_finite() {
        ty += 0.6 * equip;
    }
    Some(([tx, ty, tz], [rx, ry, rz], scale))
}

pub fn compute_custom_hand_pose(
    cfg: &ViewmodelConfig,
    is_offhand: bool,
    equip: f32,
    swing: f32,
) -> Option<CustomHandPose> {
    let (outer_translation, outer_rotation, outer_scale) =
        compute_hand_transform(cfg, is_offhand, true, 0.0)?;
    let hand_sign = if is_offhand { -1.0_f32 } else { 1.0_f32 };
    let eff_equip = if cfg.no_equip_bob || !equip.is_finite() {
        0.0
    } else {
        equip
    };
    let anchor = [hand_sign * 0.56, -0.52 - eff_equip * 0.6, -0.72];
    let atk = if swing.is_finite() {
        swing.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let root = atk.sqrt();
    let pi = std::f32::consts::PI;
    let ss = clamped_swing_scale(cfg);
    let (swing_translation, swing_rot_y_first, swing_rot_z, swing_rot_x, swing_rot_y_last) =
        match cfg.swing_style {
            1 => ([0.0; 3], 0.0, 0.0, 0.0, 0.0),
            2 => (
                [
                    hand_sign * -0.14 * (root * pi).sin() * ss,
                    0.07 * (root * std::f32::consts::TAU).sin() * ss,
                    -0.07 * (atk * pi).sin() * ss,
                ],
                hand_sign * (45.0 - (atk * atk * pi).sin() * 7.0 * ss),
                hand_sign * (root * pi).sin() * -7.0 * ss,
                (root * pi).sin() * -28.0 * ss,
                hand_sign * -45.0,
            ),
            3 => (
                [
                    hand_sign * -0.15 * (root * pi).sin() * ss,
                    0.08 * (root * std::f32::consts::TAU).sin() * ss,
                    -0.35 * (atk * pi).sin() * ss,
                ],
                hand_sign * (45.0 - (atk * atk * pi).sin() * 10.0 * ss),
                hand_sign * (root * pi).sin() * -12.0 * ss,
                (root * pi).sin() * -45.0 * ss,
                hand_sign * -45.0,
            ),
            4 => (
                [
                    0.0,
                    0.08 * (root * pi).sin() * ss,
                    -0.12 * (atk * pi).sin() * ss,
                ],
                hand_sign * (45.0 + atk * 360.0 * ss),
                0.0,
                (root * pi).sin() * -25.0 * ss,
                hand_sign * -45.0,
            ),
            _ => (
                [
                    hand_sign * -0.4 * (root * pi).sin() * ss,
                    0.2 * (root * std::f32::consts::TAU).sin() * ss,
                    -0.2 * (atk * pi).sin() * ss,
                ],
                hand_sign * (45.0 - (atk * atk * pi).sin() * 20.0 * ss),
                hand_sign * (root * pi).sin() * -20.0 * ss,
                (root * pi).sin() * -80.0 * ss,
                hand_sign * -45.0,
            ),
        };
    let alpha = (clamped_item_alpha(cfg) * 255.0).round().clamp(0.0, 255.0) as u32;
    let argb = (alpha << 24) | 0x00FF_FFFF;
    Some(CustomHandPose {
        outer_translation,
        outer_rotation,
        outer_scale,
        anchor,
        swing_translation,
        swing_rot_y_first,
        swing_rot_z,
        swing_rot_x,
        swing_rot_y_last,
        argb,
    })
}

pub fn should_suppress_reequip(cfg: &ViewmodelConfig, slot_changed: bool) -> bool {
    cfg.enabled && (cfg.no_reequip_all || (cfg.no_reequip_nbt && !slot_changed))
}

pub fn override_hand_fov(cfg: &ViewmodelConfig) -> Option<f32> {
    if cfg.enabled && cfg.custom_hand_fov {
        Some(clamp_finite(cfg.hand_fov, 30.0, 120.0, 70.0))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn apply_hand_pose(t: [f32; 3], r: [f32; 3], s: f32, p: [f32; 3]) -> [f32; 3] {
        let rot = rotate_xyz([p[0] * s, p[1] * s, p[2] * s], r[0], r[1], r[2]);
        [rot[0] + t[0], rot[1] + t[1], rot[2] + t[2]]
    }

    #[test]
    fn disabled_and_empty_hand_defaults() {
        let mut cfg = ViewmodelConfig::default();
        assert!(cfg.affect_empty_hand);
        assert!(cfg.anchor_pivot);
        assert!(!cfg.no_equip_bob);
        assert_eq!(compute_hand_transform(&cfg, false, true, 0.0), None);
        assert!(!should_cancel_hand(&cfg, true));
        assert!(!should_suppress_reequip(&cfg, false));
        assert!(!uses_custom_hand_draw(&cfg));
        assert_eq!(override_hand_fov(&cfg), None);

        cfg.enabled = true;
        assert_eq!(
            compute_hand_transform(&cfg, false, false, 0.0),
            Some(([0.0; 3], [0.0; 3], 1.0))
        );
        cfg.affect_empty_hand = false;
        assert_eq!(compute_hand_transform(&cfg, false, false, 0.0), None);
    }

    #[test]
    fn anchor_pivot_keeps_anchor_fixed_and_no_equip_bob_offsets_y() {
        let cfg = ViewmodelConfig {
            enabled: true,
            offset_x: 0.1,
            offset_y: -0.05,
            offset_z: 0.2,
            rot_pitch: 25.0,
            rot_yaw: -40.0,
            rot_roll: 15.0,
            scale: 0.65,
            anchor_pivot: true,
            no_equip_bob: true,
            ..ViewmodelConfig::default()
        };
        for (is_offhand, sign) in [(false, 1.0_f32), (true, -1.0_f32)] {
            let anchor = [sign * 0.56, -0.52, -0.72];
            let (t, r, s) = compute_hand_transform(&cfg, is_offhand, true, 0.5).unwrap();
            let mapped = apply_hand_pose(t, r, s, anchor);
            let off_x = if is_offhand { -0.1 } else { 0.1 };
            assert!((mapped[0] - (anchor[0] + off_x)).abs() < 1e-4);
            assert!((mapped[1] - (anchor[1] - 0.05 + 0.3)).abs() < 1e-4);
            assert!((mapped[2] - (anchor[2] + 0.2)).abs() < 1e-4);
        }
    }

    #[test]
    fn mirrors_offhand_and_clamps_bounds_without_anchor_pivot() {
        let cfg = ViewmodelConfig {
            enabled: true,
            offset_x: 0.4,
            offset_y: -0.2,
            offset_z: 9.0,
            rot_pitch: 15.0,
            rot_yaw: 30.0,
            rot_roll: -10.0,
            scale: 5.0,
            mirror_offhand: true,
            anchor_pivot: false,
            ..ViewmodelConfig::default()
        };
        assert_eq!(
            compute_hand_transform(&cfg, false, true, 0.0),
            Some(([0.4, -0.2, 1.5], [15.0, 30.0, -10.0], 2.0))
        );
        assert_eq!(
            compute_hand_transform(&cfg, true, true, 0.0),
            Some(([-0.4, -0.2, 1.5], [15.0, -30.0, 10.0], 2.0))
        );

        let unmirrored = ViewmodelConfig {
            mirror_offhand: false,
            scale: f64::NAN,
            offset_x: f64::INFINITY,
            ..cfg
        };
        assert_eq!(
            compute_hand_transform(&unmirrored, true, true, 0.0),
            Some(([0.0, -0.2, 1.5], [15.0, 30.0, -10.0], 1.0))
        );
    }

    #[test]
    fn computes_all_five_swing_styles_and_item_alpha() {
        assert_eq!(SWING_STYLES.len(), 5);
        let mut cfg = ViewmodelConfig {
            enabled: true,
            swing_style: 0,
            swing_scale: 1.0,
            item_alpha: 1.0,
            no_equip_bob: true,
            ..ViewmodelConfig::default()
        };
        assert!(!uses_custom_hand_draw(&cfg));

        let vanilla = compute_custom_hand_pose(&cfg, false, 0.5, 0.25).unwrap();
        assert_eq!(vanilla.argb, 0xFFFF_FFFF);
        assert!((vanilla.anchor[1] - (-0.52)).abs() < 1e-5);
        assert!(vanilla.swing_rot_x < -70.0);

        cfg.swing_style = 1;
        cfg.item_alpha = 0.5;
        assert!(uses_custom_hand_draw(&cfg));
        let no_swing = compute_custom_hand_pose(&cfg, false, 0.5, 0.5).unwrap();
        assert_eq!(no_swing.swing_translation, [0.0; 3]);
        assert_eq!(no_swing.swing_rot_x, 0.0);
        assert_eq!(no_swing.argb >> 24, 128);

        cfg.swing_style = 2;
        let subtle = compute_custom_hand_pose(&cfg, false, 0.0, 0.25).unwrap();
        assert!(subtle.swing_rot_x.abs() < vanilla.swing_rot_x.abs());

        cfg.swing_style = 3;
        let poke = compute_custom_hand_pose(&cfg, false, 0.0, 0.5).unwrap();
        assert!(poke.swing_translation[2] < -0.3);

        cfg.swing_style = 4;
        let spin = compute_custom_hand_pose(&cfg, false, 0.0, 0.5).unwrap();
        assert!((spin.swing_rot_y_first - 225.0).abs() < 1e-3);
    }

    #[test]
    fn reequip_cancel_and_fov_rules() {
        let mut cfg = ViewmodelConfig {
            enabled: true,
            hide_offhand: true,
            no_reequip_nbt: true,
            no_reequip_all: false,
            custom_hand_fov: true,
            hand_fov: 150.0,
            ..ViewmodelConfig::default()
        };
        assert!(should_cancel_hand(&cfg, true));
        assert!(!should_cancel_hand(&cfg, false));
        assert!(should_suppress_reequip(&cfg, false));
        assert!(!should_suppress_reequip(&cfg, true));
        assert_eq!(override_hand_fov(&cfg), Some(120.0));

        cfg.no_reequip_all = true;
        assert!(should_suppress_reequip(&cfg, true));
        cfg.hand_fov = 10.0;
        assert_eq!(override_hand_fov(&cfg), Some(30.0));
    }
}
