use crate::core::json::{JsonValue, parse_json};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::HashSet;

pub const KUUDRA_WAYPOINTS_REL_PATH: &str = "feet/kuudra-waypoints.json";
const MAX_WAYPOINTS_BYTES: usize = 256 * 1024;

pub const PILE_SHOP: [f64; 3] = [-98.0, 79.0, -113.0];
pub const PILE_TRIANGLE: [f64; 3] = [-94.0, 79.0, -106.0];
pub const PILE_EQUALS: [f64; 3] = [-106.0, 79.0, -99.0];
pub const PILE_SLASH: [f64; 3] = [-98.0, 79.0, -99.0];
pub const PILE_X_CANNON: [f64; 3] = [-110.0, 79.0, -106.0];
pub const PILE_X: [f64; 3] = [-106.0, 79.0, -113.0];

const DOUBLE_X_CANNON: [f64; 3] = [-129.5, 79.0, -113.5];
const DOUBLE_SQUARE: [f64; 3] = [-140.5, 77.0, -87.0];
const DOUBLE_SHOP: [f64; 3] = [-73.5, 79.0, -133.0];

const DOUBLE_LANDING_OFFSET_TICKS: f32 = 10.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropOffPile {
    pub name: &'static str,
    pub pos: [f64; 3],
    pub no_pre_id: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PearlArcKind {
    Flat,
    Sky,
    DoubleHigh,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PearlWaypointDef {
    pub label: String,
    pub target: [f64; 3],
    pub arc: PearlArcKind,
    pub landing_offset_ticks: f32,
    pub require_missing_pre: Option<u8>,
    pub hide_for_missing_pre: Option<u8>,
    pub pile_id: Option<u8>,
}

impl PearlWaypointDef {
    pub fn should_show(&self, missing_pre_id: Option<u8>, completed_pile_ids: &HashSet<u8>) -> bool {
        if let Some(hide) = self.hide_for_missing_pre
            && missing_pre_id == Some(hide)
        {
            return false;
        }
        if let Some(pid) = self.pile_id
            && completed_pile_ids.contains(&pid)
        {
            return false;
        }
        if let Some(req) = self.require_missing_pre {
            if let Some(m) = missing_pre_id
                && !completed_pile_ids.contains(&m)
            {
                return m == req;
            }
            return true;
        }
        true
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PearlArea {
    pub name: String,
    pub min_x: f64,
    pub max_x: f64,
    pub min_z: f64,
    pub max_z: f64,
    pub waypoints: Vec<PearlWaypointDef>,
    pub stand_blocks: Vec<[i32; 3]>,
}

impl PearlArea {
    pub fn contains_xz(&self, x: f64, z: f64) -> bool {
        x >= self.min_x && x <= self.max_x && z >= self.min_z && z <= self.max_z
    }
}

fn flat_wp(
    label: &str,
    target: [f64; 3],
    require_missing_pre: Option<u8>,
    hide_for_missing_pre: Option<u8>,
    pile_id: Option<u8>,
) -> PearlWaypointDef {
    PearlWaypointDef {
        label: label.to_owned(),
        target,
        arc: PearlArcKind::Flat,
        landing_offset_ticks: 0.0,
        require_missing_pre,
        hide_for_missing_pre,
        pile_id,
    }
}

fn sky_wp(label: &str, target: [f64; 3], pile_id: Option<u8>) -> PearlWaypointDef {
    PearlWaypointDef {
        label: label.to_owned(),
        target,
        arc: PearlArcKind::Sky,
        landing_offset_ticks: 0.0,
        require_missing_pre: None,
        hide_for_missing_pre: None,
        pile_id,
    }
}

fn double_wp(
    label: &str,
    target: [f64; 3],
    hide_for_missing_pre: Option<u8>,
) -> PearlWaypointDef {
    PearlWaypointDef {
        label: label.to_owned(),
        target,
        arc: PearlArcKind::DoubleHigh,
        landing_offset_ticks: DOUBLE_LANDING_OFFSET_TICKS,
        require_missing_pre: None,
        hide_for_missing_pre,
        pile_id: None,
    }
}

pub fn pile_target_for_id(drop_off_piles: &[DropOffPile; 6], no_pre_id: u8) -> Option<(&'static str, [f64; 3])> {
    let pile = drop_off_piles.iter().find(|p| p.no_pre_id == no_pre_id)?;
    Some((pile.name, [pile.pos[0].trunc(), 79.0, pile.pos[2].trunc()]))
}

pub fn default_drop_off_piles() -> [DropOffPile; 6] {
    [
        DropOffPile {
            name: "Shop",
            pos: [-98.5, 78.4, -113.5],
            no_pre_id: 7,
        },
        DropOffPile {
            name: "Triangle",
            pos: [-94.5, 78.4, -106.5],
            no_pre_id: 6,
        },
        DropOffPile {
            name: "Equals",
            pos: [-106.5, 78.4, -99.5],
            no_pre_id: 5,
        },
        DropOffPile {
            name: "Slash",
            pos: [-98.5, 78.4, -99.5],
            no_pre_id: 4,
        },
        DropOffPile {
            name: "X Cannon",
            pos: [-110.5, 78.4, -106.5],
            no_pre_id: 2,
        },
        DropOffPile {
            name: "X",
            pos: [-106.5, 78.4, -113.5],
            no_pre_id: 1,
        },
    ]
}

pub fn default_pearl_areas() -> Vec<PearlArea> {
    vec![
        PearlArea {
            name: "x".to_owned(),
            min_x: -150.0,
            max_x: -124.0,
            min_z: -153.0,
            max_z: -133.0,
            waypoints: vec![
                flat_wp("X - X", PILE_X, None, None, Some(1)),
                double_wp("X - Square", DOUBLE_SQUARE, None),
            ],
            stand_blocks: vec![[-135, 77, -139]],
        },
        PearlArea {
            name: "x cannon".to_owned(),
            min_x: -150.0,
            max_x: -124.0,
            min_z: -133.0,
            max_z: -103.0,
            waypoints: vec![
                flat_wp("X Cannon", PILE_X_CANNON, None, None, Some(2)),
                sky_wp("Sky X Cannon", PILE_X_CANNON, Some(2)),
            ],
            stand_blocks: vec![[-131, 78, -115], [-135, 78, -129]],
        },
        PearlArea {
            name: "square".to_owned(),
            min_x: -150.0,
            max_x: -124.0,
            min_z: -94.0,
            max_z: -78.0,
            waypoints: vec![
                flat_wp("Square - X", PILE_X, Some(1), None, Some(1)),
                flat_wp("Square - XC", PILE_X_CANNON, Some(2), None, Some(2)),
                flat_wp("Square - Slash", PILE_SLASH, Some(4), None, Some(4)),
                flat_wp("Square - Equals", PILE_EQUALS, Some(5), None, Some(5)),
                flat_wp("Square - Tri", PILE_TRIANGLE, Some(6), None, Some(6)),
                flat_wp("Square - Shop", PILE_SHOP, Some(7), None, Some(7)),
            ],
            stand_blocks: vec![[-141, 78, -91], [-142, 77, -87]],
        },
        PearlArea {
            name: "slash".to_owned(),
            min_x: -124.0,
            max_x: -105.0,
            min_z: -92.0,
            max_z: -62.0,
            waypoints: vec![
                flat_wp("Slash - Slash", PILE_SLASH, None, None, Some(4)),
                double_wp("Slash - XC", DOUBLE_X_CANNON, Some(2)),
                double_wp("Slash - Square", DOUBLE_SQUARE, Some(3)),
            ],
            stand_blocks: vec![[-114, 77, -69]],
        },
        PearlArea {
            name: "equals".to_owned(),
            min_x: -84.0,
            max_x: -54.0,
            min_z: -105.0,
            max_z: -62.0,
            waypoints: vec![
                flat_wp("Equals - Equals", PILE_EQUALS, None, None, Some(5)),
                double_wp("Equals - Shop", DOUBLE_SHOP, None),
            ],
            stand_blocks: vec![[-66, 76, -87]],
        },
        PearlArea {
            name: "triangle".to_owned(),
            min_x: -78.0,
            max_x: -54.0,
            min_z: -126.0,
            max_z: -105.0,
            waypoints: vec![
                flat_wp("Tri - Tri", PILE_TRIANGLE, None, None, Some(6)),
                double_wp("Tri - Shop", DOUBLE_SHOP, None),
            ],
            stand_blocks: vec![[-68, 77, -123]],
        },
        PearlArea {
            name: "shop".to_owned(),
            min_x: -96.0,
            max_x: -54.0,
            min_z: -153.0,
            max_z: -126.0,
            waypoints: vec![
                flat_wp("Shop - Shop", PILE_SHOP, None, None, Some(7)),
                sky_wp("Sky Shop", PILE_SHOP, Some(7)),
            ],
            stand_blocks: vec![[-86, 78, -129], [-71, 79, -135]],
        },
    ]
}

#[derive(Debug, Clone)]
pub struct KuudraWaypoints {
    pub drop_off_piles: [DropOffPile; 6],
    pub drop_off: [[f64; 3]; 6],
    pub pearl_areas: Vec<PearlArea>,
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
        let drop_off_piles = default_drop_off_piles();
        let drop_off = drop_off_piles.map(|p| p.pos);
        Self {
            drop_off_piles,
            drop_off,
            pearl_areas: default_pearl_areas(),
            etherwarp_spots: vec![
                [-139.5, 78.0, -90.5],
                [-129.5, 78.0, -114.5],
                [-87.5, 78.0, -127.5],
                [-70.5, 78.0, -134.5],
                [-134.5, 78.0, -127.5],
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

pub fn parse_waypoints_json(raw: &str) -> KuudraWaypoints {
    let mut out = KuudraWaypoints::default();
    let Ok(root) = parse_json(raw) else {
        return out;
    };
    if let Some(arr) = root.get("drop_off").and_then(JsonValue::as_array) {
        for (i, v) in arr.iter().take(6).enumerate() {
            if let Some(p) = parse_vec3(v) {
                out.drop_off[i] = p;
                out.drop_off_piles[i].pos = p;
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
        assert_eq!(parsed.pearl_areas.len(), 7);
    }

    #[test]
    fn drop_off_piles_are_inner_ballista_slots_and_pearl_areas_cover_all_seven_zones() {
        let wp = KuudraWaypoints::default();
        assert_eq!(wp.drop_off_piles.len(), 6);
        for pile in &wp.drop_off_piles {
            assert!(pile.pos[0] >= -112.0 && pile.pos[0] <= -93.0, "{} x={}", pile.name, pile.pos[0]);
            assert!(pile.pos[2] >= -115.0 && pile.pos[2] <= -98.0, "{} z={}", pile.name, pile.pos[2]);
        }
        assert_eq!(wp.pearl_areas.len(), 7);
        let empty = HashSet::new();
        let sq = wp.pearl_areas.iter().find(|a| a.name == "square").expect("square area");
        assert!(sq.waypoints.iter().any(|w| w.should_show(Some(1), &empty) && w.target == PILE_X));
        assert!(sq.waypoints.iter().any(|w| w.should_show(None, &empty) && w.target == PILE_TRIANGLE));
        assert!(sq.waypoints.iter().any(|w| w.should_show(None, &empty) && w.target == PILE_SHOP));
        assert!(!sq.waypoints.iter().any(|w| w.should_show(Some(7), &empty) && w.target == PILE_X));

        let mut placed = HashSet::new();
        placed.insert(1_u8);
        assert!(!sq.waypoints.iter().any(|w| w.should_show(Some(1), &placed) && w.target == PILE_X));
        assert!(sq.waypoints.iter().any(|w| w.should_show(Some(1), &placed) && w.target == PILE_SHOP));
        assert!(pile_target_for_id(&wp.drop_off_piles, 2).is_some_and(|(n, p)| n == "X Cannon" && p == PILE_X_CANNON));
    }
}
