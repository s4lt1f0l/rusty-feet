//! Pure-Rust text cleanup and formatting helpers for Hypixel SkyBlock.

use std::borrow::Cow;

/// Strip Minecraft legacy formatting pairs (`§` followed by any single char).
/// Returns `Cow::Borrowed` without allocating when no `'§'` is present.
#[allow(dead_code)]
pub fn strip_control_codes(s: &str) -> Cow<'_, str> {
    if !s.contains('§') {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            let _ = chars.next();
        } else {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

/// Strip Unicode Private Use Area glyphs (`U+E000..=U+F8FF`) used by Hypixel.
/// Returns `Cow::Borrowed` without allocating when none are present.
#[allow(dead_code)]
pub fn strip_private_use(s: &str) -> Cow<'_, str> {
    if !s.chars().any(is_private_use) {
        return Cow::Borrowed(s);
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if !is_private_use(c) {
            out.push(c);
        }
    }
    Cow::Owned(out)
}

fn is_private_use(c: char) -> bool {
    matches!(c, '\u{E000}'..='\u{F8FF}')
}

/// Strip control codes and PUA glyphs, collapse repeated ASCII/Unicode whitespace
/// into single spaces, and trim leading/trailing whitespace.
pub fn clean_hypixel_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    let mut pending_space = false;
    while let Some(c) = chars.next() {
        if c == '§' {
            let _ = chars.next();
            continue;
        }
        if is_private_use(c) {
            continue;
        }
        if c.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
        } else {
            if pending_space {
                out.push(' ');
                pending_space = false;
            }
            out.push(c);
        }
    }
    out
}

/// Format coin values concisely matching Feet's `shortFormat`.
#[allow(dead_code)]
pub fn short_format_coins(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let abs = value.abs();
    let sign = if value < 0.0 { "-" } else { "" };
    if abs >= 1e9 {
        format!("{sign}{:.2}B", abs / 1e9)
    } else if abs >= 1e6 {
        format!("{sign}{:.2}M", abs / 1e6)
    } else if abs >= 1e3 {
        format!("{sign}{:.1}k", abs / 1e3)
    } else {
        format!("{sign}{abs:.0}")
    }
}

/// Format a duration in milliseconds matching Feet's `formatTime`.
#[allow(dead_code)]
pub fn format_duration_ms(ms: u64, decimals: usize) -> String {
    if ms == 0 {
        return "0s".to_owned();
    }
    let mut remaining = ms;
    let hours = remaining / 3_600_000;
    remaining %= 3_600_000;
    let minutes = remaining / 60_000;
    remaining %= 60_000;
    let seconds = remaining as f64 / 1000.0;

    let mut out = String::new();
    if hours > 0 {
        out.push_str(&hours.to_string());
        out.push_str("h ");
    }
    if minutes > 0 {
        out.push_str(&minutes.to_string());
        out.push_str("m ");
    }
    use std::fmt::Write;
    let _ = write!(out, "{seconds:.decimals$}s");
    out
}

/// Parsed span of text with legacy Minecraft (`§`) formatting applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegacySpan {
    pub text: String,
    pub color_hex: Option<&'static str>,
    pub bold: bool,
    pub italic: bool,
    pub underlined: bool,
    pub strikethrough: bool,
    pub obfuscated: bool,
}

fn legacy_color_hex(code: char) -> Option<&'static str> {
    match code.to_ascii_lowercase() {
        '0' => Some("#000000"),
        '1' => Some("#0000AA"),
        '2' => Some("#00AA00"),
        '3' => Some("#00AAAA"),
        '4' => Some("#AA0000"),
        '5' => Some("#AA00AA"),
        '6' => Some("#FFAA00"),
        '7' => Some("#AAAAAA"),
        '8' => Some("#555555"),
        '9' => Some("#5555FF"),
        'a' => Some("#55FF55"),
        'b' => Some("#55FFFF"),
        'c' => Some("#FF5555"),
        'd' => Some("#FF55FF"),
        'e' => Some("#FFFF55"),
        'f' => Some("#FFFFFF"),
        _ => None,
    }
}

/// Parse legacy Minecraft `§` formatting codes into flat styled spans.
/// Color codes and `§r` reset all active formatting flags, matching vanilla.
pub fn parse_legacy_spans(input: &str) -> Vec<LegacySpan> {
    if input.is_empty() {
        return Vec::new();
    }
    let mut spans = Vec::new();
    let mut buf = String::new();
    let mut color_hex: Option<&'static str> = None;
    let mut bold = false;
    let mut italic = false;
    let mut underlined = false;
    let mut strikethrough = false;
    let mut obfuscated = false;

    let mut chars = input.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            let Some(code) = chars.next() else {
                break;
            };
            let is_reset = code.eq_ignore_ascii_case(&'r');
            let new_color = legacy_color_hex(code);
            let is_fmt = matches!(code.to_ascii_lowercase(), 'k'..='o');
            if new_color.is_some() || is_reset || is_fmt {
                if !buf.is_empty() {
                    spans.push(LegacySpan {
                        text: std::mem::take(&mut buf),
                        color_hex,
                        bold,
                        italic,
                        underlined,
                        strikethrough,
                        obfuscated,
                    });
                }
                if is_reset {
                    color_hex = None;
                    bold = false;
                    italic = false;
                    underlined = false;
                    strikethrough = false;
                    obfuscated = false;
                } else if let Some(hex) = new_color {
                    color_hex = Some(hex);
                    bold = false;
                    italic = false;
                    underlined = false;
                    strikethrough = false;
                    obfuscated = false;
                } else {
                    match code.to_ascii_lowercase() {
                        'l' => bold = true,
                        'o' => italic = true,
                        'n' => underlined = true,
                        'm' => strikethrough = true,
                        'k' => obfuscated = true,
                        _ => {}
                    }
                }
            }
        } else {
            buf.push(c);
        }
    }
    if !buf.is_empty() {
        spans.push(LegacySpan {
            text: buf,
            color_hex,
            bold,
            italic,
            underlined,
            strikethrough,
            obfuscated,
        });
    }
    spans
}

/// Format a number with ASCII thousands separators (e.g. `1234567` -> `"1,234,567"`).
pub fn format_coins_commas(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let neg = value < 0.0;
    let rounded = value.abs().round() as u64;
    let digits = rounded.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + usize::from(neg));
    if neg {
        out.push('-');
    }
    let len = digits.len();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Parse either ASCII decimal digits or Roman numerals (case-insensitive).
#[allow(dead_code)]
pub fn roman_to_u32(s: &str) -> Option<u32> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return trimmed.parse::<u32>().ok();
    }
    let mut prev = 0u32;
    let mut total = 0u32;
    for b in trimmed.bytes().rev() {
        let val = match b.to_ascii_uppercase() {
            b'I' => 1,
            b'V' => 5,
            b'X' => 10,
            b'L' => 50,
            b'C' => 100,
            b'D' => 500,
            b'M' => 1000,
            _ => return None,
        };
        if val < prev {
            total = total.checked_sub(val)?;
        } else {
            total = total.checked_add(val)?;
            prev = val;
        }
    }
    Some(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_control_codes_borrows_when_clean_and_handles_trailing_section() {
        let clean = "SkyBlock Hub";
        assert!(matches!(strip_control_codes(clean), Cow::Borrowed("SkyBlock Hub")));
        assert_eq!(strip_control_codes("§a§lHello §cWorld§"), "Hello World");
        assert_eq!(strip_control_codes("§§a"), "a");
        assert_eq!(strip_control_codes("§"), "");
    }

    #[test]
    fn strip_private_use_borrows_when_clean_and_removes_pua() {
        let clean = "Area: Hub";
        assert!(matches!(strip_private_use(clean), Cow::Borrowed("Area: Hub")));
        assert_eq!(strip_private_use("\u{E000}Area: \u{F8FF}Hub"), "Area: Hub");
    }

    #[test]
    fn clean_hypixel_text_strips_and_collapses_spaces() {
        assert_eq!(
            clean_hypixel_text("  §6\u{E012}Party  >   §b[MVP+]  Steve :  hi  "),
            "Party > [MVP+] Steve : hi"
        );
        assert_eq!(clean_hypixel_text("§a\u{E000}   "), "");
    }

    #[test]
    fn short_format_coins_matches_feet_conventions() {
        assert_eq!(short_format_coins(0.0), "0");
        assert_eq!(short_format_coins(999.0), "999");
        assert_eq!(short_format_coins(1_500.0), "1.5k");
        assert_eq!(short_format_coins(2_345_678.0), "2.35M");
        assert_eq!(short_format_coins(-1_250_000_000.0), "-1.25B");
        assert_eq!(short_format_coins(f64::NAN), "0");
        assert_eq!(short_format_coins(f64::INFINITY), "0");
    }

    #[test]
    fn format_duration_ms_formats_hours_minutes_seconds() {
        assert_eq!(format_duration_ms(0, 2), "0s");
        assert_eq!(format_duration_ms(12_340, 2), "12.34s");
        assert_eq!(format_duration_ms(125_000, 1), "2m 5.0s");
        assert_eq!(format_duration_ms(3_784_500, 2), "1h 3m 4.50s");
    }

    #[test]
    fn roman_to_u32_parses_digits_and_numerals() {
        assert_eq!(roman_to_u32("42"), Some(42));
        assert_eq!(roman_to_u32("VII"), Some(7));
        assert_eq!(roman_to_u32("xiv"), Some(14));
        assert_eq!(roman_to_u32("MCMXCIX"), Some(1999));
        assert_eq!(roman_to_u32(""), None);
        assert_eq!(roman_to_u32("XIIZ"), None);
    }

    #[test]
    fn parse_legacy_spans_handles_colors_styles_resets_and_trailing_section() {
        let plain = parse_legacy_spans("Plain text");
        assert_eq!(
            plain,
            vec![LegacySpan {
                text: "Plain text".into(),
                color_hex: None,
                bold: false,
                italic: false,
                underlined: false,
                strikethrough: false,
                obfuscated: false,
            }]
        );

        let styled = parse_legacy_spans("§6§lHyperion §7(§c+10§7)§r done§");
        assert_eq!(styled.len(), 5);
        assert_eq!(styled[0].text, "Hyperion ");
        assert_eq!(styled[0].color_hex, Some("#FFAA00"));
        assert!(styled[0].bold);
        assert_eq!(styled[1].text, "(");
        assert_eq!(styled[1].color_hex, Some("#AAAAAA"));
        assert!(!styled[1].bold, "color code must reset formatting flags");
        assert_eq!(styled[2].text, "+10");
        assert_eq!(styled[2].color_hex, Some("#FF5555"));
        assert_eq!(styled[3].text, ")");
        assert_eq!(styled[3].color_hex, Some("#AAAAAA"));
        assert_eq!(styled[4].text, " done");
        assert_eq!(styled[4].color_hex, None);
    }

    #[test]
    fn format_coins_commas_adds_separators() {
        assert_eq!(format_coins_commas(0.0), "0");
        assert_eq!(format_coins_commas(999.0), "999");
        assert_eq!(format_coins_commas(1_234.6), "1,235");
        assert_eq!(format_coins_commas(1_234_567_890.0), "1,234,567,890");
        assert_eq!(format_coins_commas(-42_500.0), "-42,500");
    }
}
