//! Built-in Kuudra island coordinate presets and optional `feet/kuudra-waypoints.json` override loader.

use crate::core::json::{JsonValue, parse_json};
use crate::features::kuudra::reminders::Pre;
use mod_api::{ConfigFiles, ConfigPath};

pub const KUUDRA_WAYPOINTS_REL_PATH: &str = "feet/kuudra-waypoints.json";
const MAX_WAYPOINTS_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub struct PearlSpot {
    pub pre: Pre,
    pub stand: [f64; 3],
    pub target: [f64; 3],
    pub base_ticks: f32,
    pub double_pearl: bool,
}

#[derive(Debug, Clone)]
pub struct KuudraWaypoints {
    pub drop_off: [[f64; 3]; 6],
    pub piles: [[f64; 3]; 7],
    pub pearl_spots: Vec<PearlSpot>,
    pub etherwarp_spots: Vec<[f64; 3]>,
    pub stun_spot: [f64; 3],
    pub dps_spots: Vec<[f64; 3]>,
    pub skip_spot: [f64; 3],
    pub ichor_spot: [f64; 3],
    pub right_peak_block: [i32; 3],
    pub tentacle_spots: Vec<[f64; 3]>,
}

impl Default for KuudraWaypoints {
    fn default() -> Self {
        Self {
            // Six supply drop-off slots around the main Ballista platform.
            drop_off: [
                [-98.0, 78.4, -112.9], // Shop
                [-94.0, 78.4, -106.0], // Triangle
                [-106.0, 78.4, -99.1], // Equals
                [-98.0, 78.4, -99.1],  // Slash
                [-110.0, 78.4, -106.0], // X Cannon
                [-106.0, 78.4, -112.9], // X
            ],
            // Order matches `Pile`: X, XCannon, Square, Slash, Equals, Triangle, Shop.
            piles: [
                [-142.5, 77.0, -151.0],
                [-143.0, 76.0, -125.0],
                [-140.5, 78.0, -91.0],
                [-113.5, 77.0, -68.5],
                [-65.5, 76.0, -87.5],
                [-67.5, 77.0, -122.5],
                [-81.0, 76.0, -143.0],
            ],
            pearl_spots: vec![
                PearlSpot {
                    pre: Pre::Triangle,
                    stand: [-67.5, 77.0, -122.5],
                    target: [-94.0, 79.0, -106.0],
                    base_ticks: 22.0,
                    double_pearl: false,
                },
                PearlSpot {
                    pre: Pre::X,
                    stand: [-142.5, 77.0, -151.0],
                    target: [-106.0, 79.0, -112.9],
                    base_ticks: 26.0,
                    double_pearl: true,
                },
                PearlSpot {
                    pre: Pre::Equals,
                    stand: [-65.5, 76.0, -87.5],
                    target: [-106.0, 79.0, -99.1],
                    base_ticks: 24.0,
                    double_pearl: false,
                },
                PearlSpot {
                    pre: Pre::Slash,
                    stand: [-113.5, 77.0, -68.5],
                    target: [-98.0, 79.0, -99.1],
                    base_ticks: 22.0,
                    double_pearl: false,
                },
            ],
            etherwarp_spots: vec![
                [-98.0, 79.0, -106.0],
                [-106.0, 79.0, -106.0],
                [-102.0, 79.0, -112.0],
                [-102.0, 79.0, -99.0],
            ],
            stun_spot: [-161.0, 49.0, -186.0],
            dps_spots: vec![
                [-102.0, 79.0, -118.0],
                [-95.0, 79.0, -115.0],
                [-109.0, 79.0, -115.0],
            ],
            skip_spot: [-102.0, 62.0, -110.0],
            ichor_spot: [-102.0, 79.0, -106.0],
            right_peak_block: [-102, 78, -118],
            tentacle_spots: vec![
                [-72.0, 77.0, -120.0],
                [-138.0, 77.0, -145.0],
                [-70.0, 77.0, -90.0],
                [-114.0, 77.0, -72.0],
            ],
        }
    }
}

fn parse_vec3(val: &JsonValue) -> Option<[f64; 3]> {
    let arr = val.as_array()?;
    if arr.len() < 3 {
        return None;
    }
    let x = arr[0].as_f64()?;
    let y = arr[1].as_f64()?;
    let z = arr[2].as_f64()?;
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
}

fn parse_ivec3(val: &JsonValue) -> Option<[i32; 3]> {
    let [x, y, z] = parse_vec3(val)?;
    Some([x.floor() as i32, y.floor() as i32, z.floor() as i32])
}

fn parse_vec3_list(val: &JsonValue) -> Option<Vec<[f64; 3]>> {
    let arr = val.as_array()?;
    let out: Vec<[f64; 3]> = arr.iter().filter_map(parse_vec3).collect();
    (!out.is_empty()).then_some(out)
}

fn parse_pre_name(s: &str) -> Option<Pre> {
    match s.trim().to_ascii_lowercase().as_str() {
        "triangle" | "tri" => Some(Pre::Triangle),
        "x" => Some(Pre::X),
        "equals" | "eq" => Some(Pre::Equals),
        "slash" => Some(Pre::Slash),
        _ => None,
    }
}

pub fn parse_waypoints_json(raw: &str) -> KuudraWaypoints {
    let mut out = KuudraWaypoints::default();
    let Ok(root) = parse_json(raw) else {
        return out;
    };
    if let Some(arr) = root.get("drop_off").and_then(JsonValue::as_array) {
        for (i, v) in arr.iter().take(6).enumerate() {
            if let Some(p) = parse_vec3(v) {
                out.drop_off[i] = p;
            }
        }
    }
    if let Some(arr) = root.get("piles").and_then(JsonValue::as_array) {
        for (i, v) in arr.iter().take(7).enumerate() {
            if let Some(p) = parse_vec3(v) {
                out.piles[i] = p;
            }
        }
    }
    if let Some(p) = root.get("stun_spot").and_then(parse_vec3) {
        out.stun_spot = p;
    }
    if let Some(p) = root.get("skip_spot").and_then(parse_vec3) {
        out.skip_spot = p;
    }
    if let Some(p) = root.get("ichor_spot").and_then(parse_vec3) {
        out.ichor_spot = p;
    }
    if let Some(b) = root.get("right_peak_block").and_then(parse_ivec3) {
        out.right_peak_block = b;
    }
    if let Some(list) = root.get("etherwarp_spots").and_then(parse_vec3_list) {
        out.etherwarp_spots = list;
    }
    if let Some(list) = root.get("dps_spots").and_then(parse_vec3_list) {
        out.dps_spots = list;
    }
    if let Some(list) = root.get("tentacle_spots").and_then(parse_vec3_list) {
        out.tentacle_spots = list;
    }
    if let Some(arr) = root.get("pearl_spots").and_then(JsonValue::as_array) {
        let parsed: Vec<PearlSpot> = arr
            .iter()
            .filter_map(|item| {
                let pre = parse_pre_name(item.get("pre")?.as_str()?)?;
                let stand = parse_vec3(item.get("stand")?)?;
                let target = parse_vec3(item.get("target")?)?;
                let base_ticks = item
                    .get("base_ticks")
                    .and_then(JsonValue::as_f64)
                    .filter(|v| v.is_finite() && *v > 0.0 && *v <= 200.0)
                    .map(|v| v as f32)
                    .unwrap_or(22.0);
                let double_pearl = item
                    .get("double_pearl")
                    .and_then(JsonValue::as_bool)
                    .unwrap_or(false);
                Some(PearlSpot {
                    pre,
                    stand,
                    target,
                    base_ticks,
                    double_pearl,
                })
            })
            .collect();
        if !parsed.is_empty() {
            out.pearl_spots = parsed;
        }
    }
    out
}

pub fn load_kuudra_waypoints(files: &dyn ConfigFiles) -> KuudraWaypoints {
    let Ok(path) = ConfigPath::new(KUUDRA_WAYPOINTS_REL_PATH) else {
        return KuudraWaypoints::default();
    };
    let Ok(bytes) = files.read(&path) else {
        return KuudraWaypoints::default();
    };
    if bytes.len() > MAX_WAYPOINTS_BYTES {
        return KuudraWaypoints::default();
    }
    let Ok(text) = std::str::from_utf8(&bytes) else {
        return KuudraWaypoints::default();
    };
    parse_waypoints_json(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_partial_and_nan_json_falls_back_to_defaults() {
        let def = KuudraWaypoints::default();
        let bad = parse_waypoints_json("{not valid json");
        assert_eq!(bad.stun_spot, def.stun_spot);
        assert_eq!(bad.right_peak_block, def.right_peak_block);

        let raw_nan = parse_waypoints_json(r#"{"stun_spot": [NaN, 1, 2]}"#);
        assert_eq!(raw_nan.stun_spot, def.stun_spot);

        let raw_overflow = parse_waypoints_json(r#"{"skip_spot": [1e309, 1, 2]}"#);
        assert_eq!(raw_overflow.skip_spot, def.skip_spot);

        let partial_invalid = r#"{
            "stun_spot": ["bad", 1, 2],
            "ichor_spot": [-100.0, 80.0, -100.0],
            "right_peak_block": [-105, 79, -119]
        }"#;
        let parsed = parse_waypoints_json(partial_invalid);
        assert_eq!(parsed.stun_spot, def.stun_spot);
        assert_eq!(parsed.skip_spot, def.skip_spot);
        assert_eq!(parsed.ichor_spot, [-100.0, 80.0, -100.0]);
        assert_eq!(parsed.right_peak_block, [-105, 79, -119]);
        assert_eq!(parsed.pearl_spots.len(), def.pearl_spots.len());
    }

    #[test]
    fn overrides_pearl_spots_when_valid() {
        let raw = r#"{
            "pearl_spots": [
                { "pre": "triangle", "stand": [-60, 77, -120], "target": [-94, 79, -106], "base_ticks": 18, "double_pearl": true }
            ]
        }"#;
        let parsed = parse_waypoints_json(raw);
        assert_eq!(parsed.pearl_spots.len(), 1);
        assert_eq!(parsed.pearl_spots[0].pre, Pre::Triangle);
        assert_eq!(parsed.pearl_spots[0].base_ticks, 18.0);
        assert!(parsed.pearl_spots[0].double_pearl);
    }
}
