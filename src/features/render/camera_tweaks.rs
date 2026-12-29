#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraTweaksConfig {
    pub enabled: bool,
    pub no_selfie: bool,
    pub no_hurt_cam: bool,
    pub hurt_cam_scale: f64,
    pub old_straight_roll: bool,
    pub custom_distance: bool,
    pub third_person_distance: f64,
    pub riding_camera_fix: bool,
}

impl Default for CameraTweaksConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            no_selfie: true,
            no_hurt_cam: true,
            hurt_cam_scale: 0.0,
            old_straight_roll: false,
            custom_distance: false,
            third_person_distance: 4.0,
            riding_camera_fix: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HurtCamAction {
    Continue,
    Cancel,
    Modify { strength: f64, straight_roll: bool },
}

pub fn should_skip_front_perspective(cfg: &CameraTweaksConfig, is_front: bool) -> bool {
    cfg.enabled && cfg.no_selfie && is_front
}

pub fn evaluate_hurt_camera(cfg: &CameraTweaksConfig, current_strength: f64) -> HurtCamAction {
    if !cfg.enabled {
        return HurtCamAction::Continue;
    }
    let scale = if cfg.hurt_cam_scale.is_finite() {
        cfg.hurt_cam_scale.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if cfg.no_hurt_cam {
        if scale <= 0.001 {
            HurtCamAction::Cancel
        } else {
            let base = if current_strength.is_finite() {
                current_strength.max(0.0)
            } else {
                0.0
            };
            HurtCamAction::Modify {
                strength: base * scale,
                straight_roll: cfg.old_straight_roll,
            }
        }
    } else if cfg.old_straight_roll {
        HurtCamAction::Modify {
            strength: current_strength,
            straight_roll: true,
        }
    } else {
        HurtCamAction::Continue
    }
}

pub fn evaluate_camera_distance(
    cfg: &CameraTweaksConfig,
    is_riding: bool,
    living_scale: f32,
) -> Option<f32> {
    if !cfg.enabled {
        return None;
    }
    let custom = if cfg.third_person_distance.is_finite() {
        cfg.third_person_distance.clamp(1.0, 16.0) as f32
    } else {
        4.0
    };
    if cfg.riding_camera_fix && is_riding {
        if cfg.custom_distance {
            Some(custom)
        } else {
            let ls = if living_scale.is_finite() && living_scale > 0.0 {
                living_scale
            } else {
                1.0
            };
            Some((4.0 * ls).clamp(1.0, 16.0))
        }
    } else if cfg.custom_distance {
        Some(custom)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_leaves_camera_unchanged() {
        let cfg = CameraTweaksConfig::default();
        assert!(!should_skip_front_perspective(&cfg, true));
        assert_eq!(evaluate_hurt_camera(&cfg, 1.0), HurtCamAction::Continue);
        assert_eq!(evaluate_camera_distance(&cfg, true, 1.0), None);
    }

    #[test]
    fn selfie_and_hurt_cam_actions() {
        let mut cfg = CameraTweaksConfig {
            enabled: true,
            ..CameraTweaksConfig::default()
        };
        assert!(should_skip_front_perspective(&cfg, true));
        assert!(!should_skip_front_perspective(&cfg, false));
        assert_eq!(evaluate_hurt_camera(&cfg, 1.0), HurtCamAction::Cancel);

        cfg.hurt_cam_scale = 0.25;
        cfg.old_straight_roll = true;
        assert_eq!(
            evaluate_hurt_camera(&cfg, 0.8),
            HurtCamAction::Modify {
                strength: 0.2,
                straight_roll: true
            }
        );

        cfg.no_hurt_cam = false;
        assert_eq!(
            evaluate_hurt_camera(&cfg, 0.8),
            HurtCamAction::Modify {
                strength: 0.8,
                straight_roll: true
            }
        );
        cfg.old_straight_roll = false;
        assert_eq!(evaluate_hurt_camera(&cfg, 0.8), HurtCamAction::Continue);
    }

    #[test]
    fn riding_and_custom_distance_clamp() {
        let mut cfg = CameraTweaksConfig {
            enabled: true,
            riding_camera_fix: true,
            custom_distance: false,
            third_person_distance: 25.0,
            ..CameraTweaksConfig::default()
        };
        assert_eq!(evaluate_camera_distance(&cfg, true, 1.0), Some(4.0));
        assert_eq!(evaluate_camera_distance(&cfg, true, 2.0), Some(8.0));
        assert_eq!(evaluate_camera_distance(&cfg, false, 1.0), None);

        cfg.custom_distance = true;
        assert_eq!(evaluate_camera_distance(&cfg, false, 1.0), Some(16.0));
        assert_eq!(evaluate_camera_distance(&cfg, true, 1.0), Some(16.0));
        cfg.third_person_distance = 0.1;
        assert_eq!(evaluate_camera_distance(&cfg, false, 1.0), Some(1.0));
    }
}
