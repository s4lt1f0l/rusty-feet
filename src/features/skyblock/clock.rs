//! #2 Clock — prepends receive timestamp to incoming chat messages.

use mod_api::Text;
use mod_api::text::TextStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeFormat {
    Hour24,
    Hour12,
}

impl TimeFormat {
    pub fn from_choice(choice: usize) -> Self {
        if choice == 1 {
            Self::Hour12
        } else {
            Self::Hour24
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorMode {
    Static,
    Rainbow,
}

impl ColorMode {
    pub fn from_choice(choice: usize) -> Self {
        if choice == 1 {
            Self::Rainbow
        } else {
            Self::Static
        }
    }
}

pub fn format_timestamp(hour: u8, minute: u8, fmt: TimeFormat) -> String {
    let h = hour % 24;
    let m = minute % 60;
    match fmt {
        TimeFormat::Hour24 => format!("[{h:02}:{m:02}] "),
        TimeFormat::Hour12 => {
            let suffix = if h < 12 { "AM" } else { "PM" };
            let h12 = match h % 12 {
                0 => 12,
                other => other,
            };
            format!("[{h12}:{m:02} {suffix}] ")
        }
    }
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> u32 {
    let hue = (h - h.floor()) * 6.0;
    let sector = hue.floor() as i32;
    let f = hue - sector as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    let (r, g, b) = match sector.rem_euclid(6) {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    };
    let ri = (r.clamp(0.0, 1.0) * 255.0).round() as u32;
    let gi = (g.clamp(0.0, 1.0) * 255.0).round() as u32;
    let bi = (b.clamp(0.0, 1.0) * 255.0).round() as u32;
    (ri << 16) | (gi << 8) | bi
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_hh_mm_ss(fallback_ms: u64) -> (u8, u8, u8) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(fallback_ms / 1000);
    let day = secs % 86_400;
    ((day / 3600) as u8, ((day % 3600) / 60) as u8, (day % 60) as u8)
}

#[cfg(target_arch = "wasm32")]
pub fn current_hh_mm_ss(fallback_ms: u64) -> (u8, u8, u8) {
    let day = (fallback_ms / 1000) % 86_400;
    ((day / 3600) as u8, ((day % 3600) / 60) as u8, (day % 60) as u8)
}

pub fn prepend_timestamp(
    original: &Text,
    now_ms: u64,
    fmt: TimeFormat,
    mode: ColorMode,
    speed: f32,
    wave: f32,
) -> Text {
    let (h, m, _) = current_hh_mm_ss(now_ms);
    let stamp = format_timestamp(h, m, fmt);
    let mut root = Text::literal("");
    match mode {
        ColorMode::Static => {
            let mut style = TextStyle::default();
            style.color = Some("#aaaaaa".to_owned());
            root.children.push(Text::literal(stamp).with_style(style));
        }
        ColorMode::Rainbow => {
            let base = (now_ms % 100_000) as f32 / 1000.0 * speed * 0.1;
            for (i, ch) in stamp.chars().enumerate() {
                let rgb = hsv_to_rgb(base - i as f32 * wave * 0.01, 0.8, 1.0);
                let mut style = TextStyle::default();
                style.color = Some(format!("#{rgb:06x}"));
                root.children
                    .push(Text::literal(ch.to_string()).with_style(style));
            }
        }
    }
    root.children.push(original.clone());
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_24h_and_12h_timestamps() {
        assert_eq!(format_timestamp(0, 5, TimeFormat::Hour24), "[00:05] ");
        assert_eq!(format_timestamp(14, 37, TimeFormat::Hour24), "[14:37] ");
        assert_eq!(format_timestamp(0, 5, TimeFormat::Hour12), "[12:05 AM] ");
        assert_eq!(format_timestamp(12, 0, TimeFormat::Hour12), "[12:00 PM] ");
        assert_eq!(format_timestamp(15, 9, TimeFormat::Hour12), "[3:09 PM] ");
    }

    #[test]
    fn converts_hsv_primary_colors() {
        assert_eq!(hsv_to_rgb(0.0, 1.0, 1.0), 0xFF0000);
        assert_eq!(hsv_to_rgb(1.0 / 3.0, 1.0, 1.0), 0x00FF00);
        assert_eq!(hsv_to_rgb(2.0 / 3.0, 1.0, 1.0), 0x0000FF);
    }
}
