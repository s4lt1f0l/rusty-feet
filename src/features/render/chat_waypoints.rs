use crate::core::text::clean_hypixel_text;

const MAX_COORD_ABS: i32 = 5_000;
const MAX_WAYPOINTS: usize = 32;
const MAX_NOTE_CHARS: usize = 28;
const WAYPOINT_COLORS: &[u32] = &[
    0xFFFF_AA00,
    0xFF55_FF55,
    0xFFFF_55FF,
    0xFF00_AAAA,
    0xFFFF_FF55,
    0xFFFF_5555,
    0xFF55_FFFF,
    0xFF55_55FF,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatChannel {
    Party,
    Guild,
    Coop,
    All,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChatWaypointsConfig {
    pub from_party: bool,
    pub from_guild: bool,
    pub from_coop: bool,
    pub from_all: bool,
    pub personal_waypoint: bool,
    pub duration_ms: u64,
    pub through_walls: bool,
    pub show_beam: bool,
    pub show_distance: bool,
}

impl Default for ChatWaypointsConfig {
    fn default() -> Self {
        Self {
            from_party: true,
            from_guild: true,
            from_coop: true,
            from_all: true,
            personal_waypoint: false,
            duration_ms: 60_000,
            through_walls: true,
            show_beam: true,
            show_distance: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TempWaypoint {
    pub label: String,
    pub pos: [i32; 3],
    pub color: u32,
    pub created_ms: u64,
    pub expires_at_ms: u64,
}

#[derive(Debug, Default)]
pub struct ChatWaypointsState {
    pub waypoints: Vec<TempWaypoint>,
    next_color: usize,
}

fn is_valid_mc_name(s: &str) -> bool {
    let len = s.len();
    (1..=16).contains(&len)
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn extract_sender_name(prefix: &str) -> Option<String> {
    let mut best: Option<&str> = None;
    let mut in_bracket = 0usize;
    let mut in_paren = 0usize;
    let mut tok_start: Option<usize> = None;
    let bytes = prefix.as_bytes();
    for (i, ch) in prefix.char_indices() {
        match ch {
            '[' => {
                if let Some(s) = tok_start.take() {
                    let tok = &prefix[s..i];
                    if in_bracket == 0 && in_paren == 0 && is_valid_mc_name(tok) {
                        best = Some(tok);
                    }
                }
                in_bracket += 1;
            }
            ']' => in_bracket = in_bracket.saturating_sub(1),
            '(' => {
                if let Some(s) = tok_start.take() {
                    let tok = &prefix[s..i];
                    if in_bracket == 0 && in_paren == 0 && is_valid_mc_name(tok) {
                        best = Some(tok);
                    }
                }
                in_paren += 1;
            }
            ')' => in_paren = in_paren.saturating_sub(1),
            c if in_bracket == 0 && in_paren == 0 && (c.is_ascii_alphanumeric() || c == '_') => {
                if tok_start.is_none() {
                    tok_start = Some(i);
                }
            }
            _ => {
                if let Some(s) = tok_start.take() {
                    let tok = &prefix[s..i];
                    if in_bracket == 0 && in_paren == 0 && is_valid_mc_name(tok) {
                        best = Some(tok);
                    }
                }
            }
        }
    }
    if let Some(s) = tok_start {
        let tok = &prefix[s..bytes.len()];
        if in_bracket == 0 && in_paren == 0 && is_valid_mc_name(tok) {
            best = Some(tok);
        }
    }
    best.map(str::to_owned)
}

fn parse_axis_number_from(s: &str, start_idx: usize, axis: char) -> Option<(i32, usize, usize)> {
    let bytes = s.as_bytes();
    let lower_axis = axis.to_ascii_lowercase() as u8;
    let mut i = start_idx;
    while i < bytes.len() {
        let b = bytes[i].to_ascii_lowercase();
        let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if b == lower_axis && prev_ok {
            let mut j = i + 1;
            let sep_start = j;
            while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if j < bytes.len() && (bytes[j] == b':' || bytes[j] == b'=') {
                j += 1;
                while j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    j += 1;
                }
            }
            if j > sep_start {
                let num_start = j;
                if j < bytes.len() && bytes[j] == b'-' {
                    j += 1;
                }
                let mut digits = 0usize;
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                    digits += 1;
                }
                if digits > 0 && j < bytes.len() && bytes[j] == b'.' {
                    j += 1;
                    while j < bytes.len() && bytes[j].is_ascii_digit() {
                        j += 1;
                    }
                }
                if digits > 0
                    && let Ok(val) = s[num_start..j].parse::<f64>()
                    && val.is_finite()
                {
                    let rounded = val.round();
                    if rounded >= i32::MIN as f64 && rounded <= i32::MAX as f64 {
                        return Some((rounded as i32, i, j));
                    }
                }
            }
        }
        i += 1;
    }
    None
}

fn is_coord_sep(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_whitespace() || matches!(b, b',' | b';' | b'/' | b'|'))
}

pub fn parse_chat_waypoint(raw: &str) -> Option<(ChatChannel, String, [i32; 3], Option<String>)> {
    let clean = clean_hypixel_text(raw);
    let trimmed = clean.trim();
    if trimmed.is_empty() || trimmed.starts_with("[NPC] ") {
        return None;
    }
    let (channel, rest) = if let Some(r) = trimmed.strip_prefix("Party > ") {
        (ChatChannel::Party, r)
    } else if let Some(r) = trimmed.strip_prefix("Guild > ") {
        (ChatChannel::Guild, r)
    } else if let Some(r) = trimmed.strip_prefix("Co-op > ") {
        (ChatChannel::Coop, r)
    } else {
        (ChatChannel::All, trimmed)
    };
    let (sender_part, body) = rest.split_once(": ")?;
    let sender = extract_sender_name(sender_part)?;
    let mut x_search = 0usize;
    while let Some((x, x_idx, x_end)) = parse_axis_number_from(body, x_search, 'x') {
        let after_x = &body[x_end..];
        if let Some((y, y_idx, y_rel_end)) = parse_axis_number_from(after_x, 0, 'y')
            && is_coord_sep(&after_x[..y_idx])
        {
            let after_y = &after_x[y_rel_end..];
            if let Some((z, z_idx, z_rel_end)) = parse_axis_number_from(after_y, 0, 'z')
                && is_coord_sep(&after_y[..z_idx])
            {
                if x.abs() > MAX_COORD_ABS || y.abs() > MAX_COORD_ABS || z.abs() > MAX_COORD_ABS {
                    return None;
                }
                let tail = after_y[z_rel_end..]
                    .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, '|' | '-' | ',' | ':' | ';'))
                    .trim();
                let note = if tail.is_empty() {
                    None
                } else {
                    Some(tail.chars().take(MAX_NOTE_CHARS).collect::<String>())
                };
                return Some((channel, sender, [x, y, z], note));
            }
        }
        x_search = x_idx + 1;
    }
    None
}

impl ChatWaypointsState {
    pub fn on_chat(
        &mut self,
        raw: &str,
        self_name: Option<&str>,
        now_ms: u64,
        cfg: &ChatWaypointsConfig,
    ) -> Option<[i32; 3]> {
        let (channel, sender, pos, note) = parse_chat_waypoint(raw)?;
        let allowed = match channel {
            ChatChannel::Party => cfg.from_party,
            ChatChannel::Guild => cfg.from_guild,
            ChatChannel::Coop => cfg.from_coop,
            ChatChannel::All => cfg.from_all,
        };
        if !allowed {
            return None;
        }
        if !cfg.personal_waypoint
            && self_name.is_some_and(|me| me.eq_ignore_ascii_case(&sender))
        {
            return None;
        }
        let label = match note {
            Some(n) => format!("{sender}: {n}"),
            None => sender,
        };
        let expires_at_ms = now_ms.saturating_add(cfg.duration_ms.max(1_000));
        if let Some(existing) = self.waypoints.iter_mut().find(|w| w.pos == pos) {
            existing.label = label;
            existing.expires_at_ms = expires_at_ms;
            return Some(pos);
        }
        self.prune(now_ms);
        if self.waypoints.len() >= MAX_WAYPOINTS {
            self.waypoints.remove(0);
        }
        let color = WAYPOINT_COLORS[self.next_color % WAYPOINT_COLORS.len()];
        self.next_color = self.next_color.wrapping_add(1);
        self.waypoints.push(TempWaypoint {
            label,
            pos,
            color,
            created_ms: now_ms,
            expires_at_ms,
        });
        Some(pos)
    }

    pub fn prune(&mut self, now_ms: u64) {
        self.waypoints.retain(|w| now_ms < w.expires_at_ms);
    }

    pub fn clear(&mut self) {
        self.waypoints.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_party_guild_coop_and_all_chat_coords() {
        assert_eq!(
            parse_chat_waypoint("Party > [MVP+] Alice: x: 10, y: 64, z: -20"),
            Some((ChatChannel::Party, "Alice".to_owned(), [10, 64, -20], None))
        );
        assert_eq!(
            parse_chat_waypoint("Guild > [469] [VIP] Bob_123: x: 100.4, y: 70, z: 200 | Vanguard"),
            Some((
                ChatChannel::Guild,
                "Bob_123".to_owned(),
                [100, 70, 200],
                Some("Vanguard".to_owned())
            ))
        );
        assert_eq!(
            parse_chat_waypoint("Co-op > Carol: x=-5 y=80 z=15"),
            Some((ChatChannel::Coop, "Carol".to_owned(), [-5, 80, 15], None))
        );
        assert_eq!(
            parse_chat_waypoint("[18:14] [312] [MVP++] Dave ♲: x: -135, y: 78, z: -129 Lapis"),
            Some((
                ChatChannel::All,
                "Dave".to_owned(),
                [-135, 78, -129],
                Some("Lapis".to_owned())
            ))
        );
        assert_eq!(
            parse_chat_waypoint("[NPC] Elle: x: 10, y: 70, z: 10"),
            None
        );
        assert_eq!(
            parse_chat_waypoint("Party > Alice: x: 9999, y: 64, z: 10"),
            None
        );
        assert_eq!(
            parse_chat_waypoint("Party > Alice: x cannon x: -143, y: 76, z: -125"),
            Some((ChatChannel::Party, "Alice".to_owned(), [-143, 76, -125], None))
        );
        assert_eq!(
            parse_chat_waypoint("Party > Alice: x10 x: 10, y: 64, z: -20"),
            Some((ChatChannel::Party, "Alice".to_owned(), [10, 64, -20], None))
        );
        assert_eq!(
            parse_chat_waypoint("Party > Alice: box 1 y 2 z 3"),
            None
        );
        assert_eq!(
            parse_chat_waypoint("Party > Alice: hello world"),
            None
        );
    }

    #[test]
    fn filters_channels_self_messages_dedups_and_expires() {
        let mut st = ChatWaypointsState::default();
        let cfg = ChatWaypointsConfig::default();

        assert_eq!(
            st.on_chat("Party > Me: x: 10, y: 64, z: 20", Some("Me"), 1_000, &cfg),
            None
        );
        let cfg_self = ChatWaypointsConfig {
            personal_waypoint: true,
            ..cfg
        };
        assert_eq!(
            st.on_chat("Party > Me: x: 10, y: 64, z: 20", Some("Me"), 1_000, &cfg_self),
            Some([10, 64, 20])
        );
        assert_eq!(st.waypoints.len(), 1);
        assert_eq!(
            st.on_chat("Party > Friend: x: 10, y: 64, z: 20 | updated", Some("Me"), 5_000, &cfg),
            Some([10, 64, 20])
        );
        assert_eq!(st.waypoints.len(), 1);
        assert_eq!(st.waypoints[0].label, "Friend: updated");
        assert_eq!(st.waypoints[0].expires_at_ms, 65_000);

        st.prune(64_999);
        assert_eq!(st.waypoints.len(), 1);
        st.prune(65_000);
        assert!(st.waypoints.is_empty());

        let no_party = ChatWaypointsConfig {
            from_party: false,
            ..cfg
        };
        assert_eq!(
            st.on_chat("Party > Friend: x: 1, y: 2, z: 3", Some("Me"), 1_000, &no_party),
            None
        );
    }
}
