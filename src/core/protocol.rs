//! Client session snapshot model, Hypixel Mod API payload decoder, and TPS/ping metrics.

const MAX_MC_STRING_BYTES: usize = 32_767;
const SAMPLE_HISTORY: usize = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct BossBarSnapshot {
    pub name: String,
    pub progress: f32,
}

/// Decoded snapshot of client HUD/session state mirrored from `ClientSession`.
#[derive(Debug, Clone, Default)]
pub struct SessionSnapshot {
    pub connected: bool,
    pub external_server: bool,
    pub server_address: Option<String>,
    pub server_brand: Option<String>,
    pub sidebar_title: String,
    pub sidebar_lines: Vec<String>,
    pub tab_entries: Vec<String>,
    pub tab_header: Option<String>,
    pub tab_footer: Option<String>,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub action_bar: Option<String>,
    pub boss_bars: Vec<BossBarSnapshot>,
    pub latency_ms: Option<u32>,
}

impl SessionSnapshot {
    pub fn clear(&mut self) {
        self.connected = false;
        self.external_server = false;
        self.server_address = None;
        self.server_brand = None;
        self.sidebar_title.clear();
        self.sidebar_lines.clear();
        self.tab_entries.clear();
        self.tab_header = None;
        self.tab_footer = None;
        self.title = None;
        self.subtitle = None;
        self.action_bar = None;
        self.boss_bars.clear();
        self.latency_ms = None;
    }
}

/// Decoded Hypixel Mod API v1 `hypixel:location` / `hyevent:location` payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HypixelLocationPayload {
    pub server_name: String,
    pub server_type: Option<String>,
    pub lobby_name: Option<String>,
    pub mode: Option<String>,
    pub map: Option<String>,
}

/// Decode a standard Minecraft VarInt (at most 5 bytes).
pub fn decode_varint(buf: &[u8]) -> Option<(i32, usize)> {
    let mut num = 0u32;
    let mut shift = 0u32;
    for (idx, &byte) in buf.iter().enumerate() {
        if idx >= 5 {
            return None;
        }
        if idx == 4 && (byte & 0xF0) != 0 {
            return None;
        }
        num |= u32::from(byte & 0x7F) << shift;
        if (byte & 0x80) == 0 {
            return Some((num as i32, idx + 1));
        }
        shift += 7;
    }
    None
}

/// Decode a length-prefixed UTF-8 Minecraft protocol string.
pub fn decode_mc_string(buf: &[u8]) -> Option<(&str, usize)> {
    let (len_i32, varint_len) = decode_varint(buf)?;
    let len = usize::try_from(len_i32).ok()?;
    if len > MAX_MC_STRING_BYTES {
        return None;
    }
    let end = varint_len.checked_add(len)?;
    let bytes = buf.get(varint_len..end)?;
    let s = std::str::from_utf8(bytes).ok()?;
    Some((s, end))
}

fn decode_optional_mc_string(buf: &[u8]) -> Option<(Option<String>, usize)> {
    let &present = buf.first()?;
    if present == 0 {
        return Some((None, 1));
    }
    if present != 1 {
        return None;
    }
    let (s, consumed) = decode_mc_string(buf.get(1..)?)?;
    Some((Some(s.to_owned()), 1 + consumed))
}

/// Decode a Hypixel Mod API `hypixel:location` / `hyevent:location` custom payload.
pub fn decode_hypixel_location(data: &[u8]) -> Option<HypixelLocationPayload> {
    let (server_name, mut offset) = decode_mc_string(data)?;
    let server_name = server_name.to_owned();

    let (server_type, c1) = decode_optional_mc_string(data.get(offset..)?)?;
    offset += c1;
    let (lobby_name, c2) = decode_optional_mc_string(data.get(offset..)?)?;
    offset += c2;
    let (mode, c3) = decode_optional_mc_string(data.get(offset..)?)?;
    offset += c3;
    let (map, _c4) = decode_optional_mc_string(data.get(offset..)?)?;

    Some(HypixelLocationPayload {
        server_name,
        server_type,
        lobby_name,
        mode,
        map,
    })
}

/// Rolling TPS and ping metrics ported from `ServerUtils.kt`.
#[derive(Debug, Clone)]
pub struct ServerMetrics {
    last_time_packet_ms: Option<u64>,
    average_tps: f32,
    tps_log: [f32; SAMPLE_HISTORY],
    tps_index: usize,
    tps_count: usize,
    current_ping_ms: u32,
    average_ping_ms: u32,
    ping_log: [u32; SAMPLE_HISTORY],
    ping_index: usize,
    ping_count: usize,
}

impl Default for ServerMetrics {
    fn default() -> Self {
        Self {
            last_time_packet_ms: None,
            average_tps: 20.0,
            tps_log: [0.0; SAMPLE_HISTORY],
            tps_index: 0,
            tps_count: 0,
            current_ping_ms: 0,
            average_ping_ms: 0,
            ping_log: [0; SAMPLE_HISTORY],
            ping_index: 0,
            ping_count: 0,
        }
    }
}

impl ServerMetrics {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn on_time_packet(&mut self, now_ms: u64) {
        if let Some(prev) = self.last_time_packet_ms
            && now_ms >= prev
        {
            let dt = now_ms - prev;
            let sample = (20_000.0 / (dt.saturating_add(1) as f32)).clamp(0.0, 20.0);
            self.average_tps = sample;
            self.tps_log[self.tps_index] = sample;
            self.tps_index = (self.tps_index + 1) % SAMPLE_HISTORY;
            if self.tps_count < SAMPLE_HISTORY {
                self.tps_count += 1;
            }
        }
        self.last_time_packet_ms = Some(now_ms);
    }

    pub fn on_ping_sample(&mut self, ping_ms: u32) {
        self.current_ping_ms = ping_ms;
        self.ping_log[self.ping_index] = ping_ms;
        self.ping_index = (self.ping_index + 1) % SAMPLE_HISTORY;
        if self.ping_count < SAMPLE_HISTORY {
            self.ping_count += 1;
        }
        let sum: u64 = self.ping_log[..self.ping_count]
            .iter()
            .map(|&v| u64::from(v))
            .sum();
        self.average_ping_ms = (sum / self.ping_count as u64) as u32;
    }

    pub fn average_tps(&self) -> f32 {
        if self.tps_count == 0 {
            return self.average_tps;
        }
        let sum: f32 = self.tps_log[..self.tps_count].iter().sum();
        sum / self.tps_count as f32
    }

    pub fn min_tps(&self) -> f32 {
        if self.tps_count == 0 {
            return self.average_tps;
        }
        self.tps_log[..self.tps_count]
            .iter()
            .copied()
            .fold(f32::INFINITY, f32::min)
    }

    pub fn max_tps(&self) -> f32 {
        if self.tps_count == 0 {
            return self.average_tps;
        }
        self.tps_log[..self.tps_count]
            .iter()
            .copied()
            .fold(0.0, f32::max)
    }

    #[allow(dead_code)]
    pub fn current_ping_ms(&self) -> u32 {
        self.current_ping_ms
    }

    #[allow(dead_code)]
    pub fn average_ping_ms(&self) -> u32 {
        self.average_ping_ms
    }

    #[allow(dead_code)]
    pub fn tps_summary(&self) -> String {
        if self.tps_count == 0 {
            return format!("Current: {:.1}", self.average_tps);
        }
        format!(
            "Current: {:.1} (max/min/avg) {:.1}/{:.1}/{:.1}",
            self.average_tps,
            self.max_tps(),
            self.min_tps(),
            self.average_tps()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_mc_string(out: &mut Vec<u8>, s: &str) {
        let mut len = s.len();
        loop {
            let mut b = (len & 0x7F) as u8;
            len >>= 7;
            if len != 0 {
                b |= 0x80;
            }
            out.push(b);
            if len == 0 {
                break;
            }
        }
        out.extend_from_slice(s.as_bytes());
    }

    fn encode_opt_string(out: &mut Vec<u8>, s: Option<&str>) {
        match s {
            Some(val) => {
                out.push(1);
                encode_mc_string(out, val);
            }
            None => out.push(0),
        }
    }

    #[test]
    fn decodes_varint_and_rejects_truncated_or_overflow() {
        assert_eq!(decode_varint(&[0x00]), Some((0, 1)));
        assert_eq!(decode_varint(&[0x7F]), Some((127, 1)));
        assert_eq!(decode_varint(&[0x80, 0x01]), Some((128, 2)));
        assert_eq!(decode_varint(&[0xFF, 0xFF, 0xFF, 0xFF, 0x07]), Some((i32::MAX, 5)));
        assert_eq!(decode_varint(&[0x80, 0x80]), None);
        assert_eq!(decode_varint(&[0xFF, 0xFF, 0xFF, 0xFF, 0x10]), None);
    }

    #[test]
    fn decodes_mc_string_with_bounds_and_utf8_check() {
        let mut buf = Vec::new();
        encode_mc_string(&mut buf, "mini123A");
        assert_eq!(decode_mc_string(&buf), Some(("mini123A", buf.len())));
        assert_eq!(decode_mc_string(&[0x05, b'h', b'i']), None);
        assert_eq!(decode_mc_string(&[0x02, 0xFF, 0xFE]), None);
    }

    #[test]
    fn decodes_hypixel_location_payload_fixtures() {
        let mut full = Vec::new();
        encode_mc_string(&mut full, "m147A");
        encode_opt_string(&mut full, Some("SKYBLOCK"));
        encode_opt_string(&mut full, Some("hub"));
        encode_opt_string(&mut full, Some("mining_3"));
        encode_opt_string(&mut full, Some("Dwarven Mines"));
        assert_eq!(
            decode_hypixel_location(&full),
            Some(HypixelLocationPayload {
                server_name: "m147A".into(),
                server_type: Some("SKYBLOCK".into()),
                lobby_name: Some("hub".into()),
                mode: Some("mining_3".into()),
                map: Some("Dwarven Mines".into()),
            })
        );

        let mut minimal = Vec::new();
        encode_mc_string(&mut minimal, "limbo");
        encode_opt_string(&mut minimal, None);
        encode_opt_string(&mut minimal, None);
        encode_opt_string(&mut minimal, None);
        encode_opt_string(&mut minimal, None);
        assert_eq!(
            decode_hypixel_location(&minimal),
            Some(HypixelLocationPayload {
                server_name: "limbo".into(),
                server_type: None,
                lobby_name: None,
                mode: None,
                map: None,
            })
        );

        // Invalid optional bool tag and truncated payload.
        assert_eq!(decode_hypixel_location(&[0x01, b'a', 0x02]), None);
        assert_eq!(decode_hypixel_location(&full[..full.len() - 2]), None);
    }

    #[test]
    fn server_metrics_tracks_rolling_tps_and_ping() {
        let mut m = ServerMetrics::default();
        assert!((m.average_tps() - 20.0).abs() < 0.01);

        m.on_time_packet(1_000);
        m.on_time_packet(2_000); // ~20 TPS (clamped)
        m.on_time_packet(4_000); // ~10 TPS
        assert!(m.max_tps() > 19.9);
        assert!((m.min_tps() - 10.0).abs() < 0.1);
        assert!((m.average_tps() - 15.0).abs() < 0.2);

        m.on_ping_sample(40);
        m.on_ping_sample(60);
        assert_eq!(m.current_ping_ms(), 60);
        assert_eq!(m.average_ping_ms(), 50);

        m.reset();
        assert_eq!(m.current_ping_ms(), 0);
        assert_eq!(m.average_ping_ms(), 0);
    }
}
