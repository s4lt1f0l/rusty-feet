pub const HUMANOID_ROOT_PARTS: &[&str] = &[
    "head",
    "body",
    "right_arm",
    "left_arm",
    "right_leg",
    "left_leg",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerVisualsConfig {
    pub enabled: bool,
    pub hide_other_players: bool,
    pub hide_near_only: bool,
    pub hide_near_distance: f64,
    pub keep_party_members: bool,
    pub player_opacity: f64,
    pub opacity_affects_self: bool,
    pub player_scale: f64,
    pub scale_self: bool,
    pub scale_others: bool,
    pub hide_other_armor: bool,
}

impl Default for PlayerVisualsConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            hide_other_players: false,
            hide_near_only: false,
            hide_near_distance: 4.0,
            keep_party_members: true,
            player_opacity: 1.0,
            opacity_affects_self: false,
            player_scale: 1.0,
            scale_self: false,
            scale_others: true,
            hide_other_armor: false,
        }
    }
}

pub fn clamped_scale(cfg: &PlayerVisualsConfig) -> f32 {
    if cfg.player_scale.is_finite() {
        cfg.player_scale.clamp(0.3, 2.0) as f32
    } else {
        1.0
    }
}

pub fn should_hide_player(
    cfg: &PlayerVisualsConfig,
    is_local: bool,
    is_party: bool,
    dist_sq: Option<f64>,
) -> bool {
    if !cfg.enabled || !cfg.hide_other_players || is_local {
        return false;
    }
    if cfg.keep_party_members && is_party {
        return false;
    }
    if cfg.hide_near_only {
        let max_d = if cfg.hide_near_distance.is_finite() {
            cfg.hide_near_distance.clamp(1.0, 16.0)
        } else {
            4.0
        };
        return dist_sq.is_some_and(|d2| d2 <= max_d * max_d);
    }
    true
}

pub fn apply_opacity_to_tint(existing_tint: u32, cfg: &PlayerVisualsConfig, is_local: bool) -> u32 {
    if !cfg.enabled || (is_local && !cfg.opacity_affects_self) {
        return existing_tint;
    }
    let op = if cfg.player_opacity.is_finite() {
        cfg.player_opacity.clamp(0.1, 1.0)
    } else {
        1.0
    };
    if op >= 0.999 {
        return existing_tint;
    }
    let base_a = ((existing_tint >> 24) & 0xFF) as f64;
    let new_a = (base_a * op).round().clamp(1.0, 255.0) as u32;
    (existing_tint & 0x00FF_FFFF) | (new_a << 24)
}

pub fn should_scale_player(cfg: &PlayerVisualsConfig, is_local: bool) -> Option<f32> {
    if !cfg.enabled {
        return None;
    }
    let s = clamped_scale(cfg);
    if (s - 1.0).abs() <= 0.01 {
        return None;
    }
    if (is_local && cfg.scale_self) || (!is_local && cfg.scale_others) {
        Some(s)
    } else {
        None
    }
}

pub fn scale_pose_components(
    x: f32,
    y: f32,
    z: f32,
    xs: f32,
    ys: f32,
    zs: f32,
    s: f32,
) -> (f32, f32, f32, f32, f32, f32) {
    (
        x * s,
        24.0 - (24.0 - y) * s,
        z * s,
        xs * s,
        ys * s,
        zs * s,
    )
}

pub fn is_player_model_layer(layer: &str) -> bool {
    layer.starts_with("minecraft:player#") || layer.starts_with("minecraft:player_slim#")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_hides_local_player_and_respects_party_and_distance() {
        let mut cfg = PlayerVisualsConfig {
            enabled: true,
            hide_other_players: true,
            keep_party_members: true,
            hide_near_only: false,
            hide_near_distance: 4.0,
            ..PlayerVisualsConfig::default()
        };
        assert!(!should_hide_player(&cfg, true, false, Some(0.0)));
        assert!(!should_hide_player(&cfg, false, true, Some(1.0)));
        assert!(should_hide_player(&cfg, false, false, Some(100.0)));

        cfg.hide_near_only = true;
        assert!(should_hide_player(&cfg, false, false, Some(16.0)));
        assert!(!should_hide_player(&cfg, false, false, Some(16.1)));
        assert!(!should_hide_player(&cfg, false, false, None));
    }

    #[test]
    fn composes_opacity_with_existing_rgb_tint() {
        let cfg = PlayerVisualsConfig {
            enabled: true,
            player_opacity: 0.5,
            opacity_affects_self: false,
            ..PlayerVisualsConfig::default()
        };
        assert_eq!(apply_opacity_to_tint(0xFF55_FF55, &cfg, true), 0xFF55_FF55);
        assert_eq!(apply_opacity_to_tint(0xFF55_FF55, &cfg, false), 0x8055_FF55);
    }

    #[test]
    fn feet_anchored_scaling_preserves_ground_plane() {
        for s in [0.5_f32, 1.0, 1.5] {
            let (nx, ny, nz, nxs, nys, nzs) = scale_pose_components(0.0, 24.0, 0.0, 1.0, 1.0, 1.0, s);
            assert!((nx - 0.0).abs() < 1e-6);
            assert!((ny - 24.0).abs() < 1e-6);
            assert!((nz - 0.0).abs() < 1e-6);
            assert!((nxs - s).abs() < 1e-6);
            assert!((nys - s).abs() < 1e-6);
            assert!((nzs - s).abs() < 1e-6);
        }
        let (_, ny, _, _, _, _) = scale_pose_components(0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.5);
        assert!((ny - 12.0).abs() < 1e-6);
        assert!(is_player_model_layer("minecraft:player#main"));
        assert!(is_player_model_layer("minecraft:player_slim#main"));
        assert!(!is_player_model_layer("minecraft:zombie#main"));
    }
}
