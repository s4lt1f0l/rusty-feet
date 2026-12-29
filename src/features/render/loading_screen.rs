pub const LOADING_STYLE_OPTIONS: &[&str] = &["Transparent", "Pure Black", "Dark Slate"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadingScreenConfig {
    pub enabled: bool,
    pub style: usize,
    pub hide_progress_bar: bool,
}

impl Default for LoadingScreenConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            style: 0,
            hide_progress_bar: true,
        }
    }
}

pub fn resolve_loading_colors(cfg: &LoadingScreenConfig) -> Option<(Option<u32>, u32, u32)> {
    if !cfg.enabled {
        return None;
    }
    let bg = match cfg.style {
        1 => Some(0xFF00_0000),
        2 => Some(0xFF0F_1117),
        _ => Some(0x0000_0000),
    };
    let (bar_bg, bar_fill) = if cfg.hide_progress_bar {
        (0x0000_0000, 0x0000_0000)
    } else {
        (0xFF1F_2430, 0xFF8B_5CF6)
    };
    Some((bg, bar_bg, bar_fill))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_none_when_disabled_and_maps_styles() {
        let mut cfg = LoadingScreenConfig::default();
        assert_eq!(resolve_loading_colors(&cfg), None);

        cfg.enabled = true;
        assert_eq!(
            resolve_loading_colors(&cfg),
            Some((Some(0x0000_0000), 0x0000_0000, 0x0000_0000))
        );

        cfg.style = 1;
        assert_eq!(
            resolve_loading_colors(&cfg),
            Some((Some(0xFF00_0000), 0x0000_0000, 0x0000_0000))
        );

        cfg.style = 2;
        cfg.hide_progress_bar = false;
        assert_eq!(
            resolve_loading_colors(&cfg),
            Some((Some(0xFF0F_1117), 0xFF1F_2430, 0xFF8B_5CF6))
        );
    }
}
