pub const TIME_PRESETS: &[&str] = &[
    "Server",
    "Sunrise",
    "Noon",
    "Sunset",
    "Midnight",
    "Custom",
];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeDarkConfig {
    pub enabled: bool,
    pub time_preset: usize,
    pub custom_time: f64,
    pub clear_weather: bool,
    pub dark_world_tint: bool,
    pub dark_world_opacity: f64,
    pub custom_gui_backdrop: bool,
    pub gui_backdrop_opacity: f64,
}

impl Default for TimeDarkConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            time_preset: 0,
            custom_time: 6000.0,
            clear_weather: false,
            dark_world_tint: false,
            dark_world_opacity: 0.25,
            custom_gui_backdrop: false,
            gui_backdrop_opacity: 0.75,
        }
    }
}

pub fn resolve_day_time(cfg: &TimeDarkConfig) -> Option<i64> {
    if !cfg.enabled {
        return None;
    }
    match cfg.time_preset {
        1 => Some(23_000),
        2 => Some(6_000),
        3 => Some(12_500),
        4 => Some(18_000),
        5 => {
            let t = if cfg.custom_time.is_finite() {
                cfg.custom_time.clamp(0.0, 24_000.0)
            } else {
                6_000.0
            };
            Some(t.round() as i64)
        }
        _ => None,
    }
}

pub fn world_tint_argb(cfg: &TimeDarkConfig) -> Option<u32> {
    if !cfg.enabled || !cfg.dark_world_tint {
        return None;
    }
    let op = if cfg.dark_world_opacity.is_finite() {
        cfg.dark_world_opacity.clamp(0.0, 0.65)
    } else {
        0.0
    };
    let alpha = (op * 255.0).round() as u32;
    (alpha > 0).then_some(alpha << 24)
}

pub fn gui_backdrop_argb(cfg: &TimeDarkConfig) -> Option<u32> {
    if !cfg.enabled || !cfg.custom_gui_backdrop {
        return None;
    }
    let op = if cfg.gui_backdrop_opacity.is_finite() {
        cfg.gui_backdrop_opacity.clamp(0.0, 0.95)
    } else {
        0.75
    };
    let alpha = (op * 255.0).round() as u32;
    Some(alpha << 24)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_keeps_server_sky_and_no_tint() {
        let cfg = TimeDarkConfig {
            time_preset: 2,
            dark_world_tint: true,
            custom_gui_backdrop: true,
            ..TimeDarkConfig::default()
        };
        assert_eq!(resolve_day_time(&cfg), None);
        assert_eq!(world_tint_argb(&cfg), None);
        assert_eq!(gui_backdrop_argb(&cfg), None);
    }

    #[test]
    fn resolves_time_presets_deterministically() {
        let mut cfg = TimeDarkConfig {
            enabled: true,
            time_preset: 0,
            ..TimeDarkConfig::default()
        };
        assert_eq!(resolve_day_time(&cfg), None);
        cfg.time_preset = 1;
        assert_eq!(resolve_day_time(&cfg), Some(23_000));
        cfg.time_preset = 2;
        assert_eq!(resolve_day_time(&cfg), Some(6_000));
        cfg.time_preset = 3;
        assert_eq!(resolve_day_time(&cfg), Some(12_500));
        cfg.time_preset = 4;
        assert_eq!(resolve_day_time(&cfg), Some(18_000));
        cfg.time_preset = 5;
        cfg.custom_time = 99_999.0;
        assert_eq!(resolve_day_time(&cfg), Some(24_000));
        cfg.custom_time = f64::NAN;
        assert_eq!(resolve_day_time(&cfg), Some(6_000));
        assert_eq!(resolve_day_time(&cfg), resolve_day_time(&cfg));
    }

    #[test]
    fn computes_world_and_gui_dark_tints() {
        let mut cfg = TimeDarkConfig {
            enabled: true,
            dark_world_tint: true,
            dark_world_opacity: 0.9,
            custom_gui_backdrop: true,
            gui_backdrop_opacity: 0.0,
            ..TimeDarkConfig::default()
        };
        assert_eq!(world_tint_argb(&cfg), Some(166 << 24));
        assert_eq!(gui_backdrop_argb(&cfg), Some(0));

        cfg.dark_world_opacity = 0.0;
        assert_eq!(world_tint_argb(&cfg), None);
        cfg.gui_backdrop_opacity = 1.5;
        assert_eq!(gui_backdrop_argb(&cfg), Some(242 << 24));
    }
}
