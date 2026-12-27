//! #16 Route Guide — Dungeon room matching (`WorldScan.kt`), Odin waypoints, and 3D routes.

use crate::core::json::{JsonValue, parse_json};
use crate::core::text::clean_hypixel_text;
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::{HashMap, HashSet};

pub const WAYPOINTS_REL_PATH: &str = "feet/dungeon-waypoints.json";
const ROOMS_JSON: &str = include_str!("rooms.json");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomType {
    Entrance,
    Fairy,
    Normal,
    Rare,
    Blood,
    Champion,
    Unknown,
    Puzzle,
    Trap,
    Undiscovered,
}

impl RoomType {
    fn from_str(s: &str) -> Self {
        match s {
            "ENTRANCE" => Self::Entrance,
            "FAIRY" => Self::Fairy,
            "NORMAL" => Self::Normal,
            "RARE" => Self::Rare,
            "BLOOD" => Self::Blood,
            "CHAMPION" => Self::Champion,
            "PUZZLE" => Self::Puzzle,
            "TRAP" => Self::Trap,
            "UNDISCOVERED" => Self::Undiscovered,
            _ => Self::Unknown,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomShape {
    L,
    OneByOne,
    TwoByOne,
    ThreeByOne,
    FourByOne,
    TwoByTwo,
}

impl RoomShape {
    fn from_str(s: &str) -> Self {
        match s {
            "L" => Self::L,
            "1x2" => Self::TwoByOne,
            "1x3" => Self::ThreeByOne,
            "1x4" => Self::FourByOne,
            "2x2" => Self::TwoByTwo,
            _ => Self::OneByOne,
        }
    }

    #[allow(dead_code)]
    pub const fn tile_amount(self) -> usize {
        match self {
            Self::OneByOne => 1,
            Self::TwoByOne => 2,
            Self::L | Self::ThreeByOne => 3,
            Self::FourByOne | Self::TwoByTwo => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RoomRotation {
    North,
    South,
    West,
    East,
}

impl RoomRotation {
    pub const ALL: &[Self] = &[Self::North, Self::South, Self::West, Self::East];

    pub const fn clay_offset(self) -> (i32, i32) {
        match self {
            Self::North => (15, 15),
            Self::South => (-15, -15),
            Self::West => (15, -15),
            Self::East => (-15, 15),
        }
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct RoomData {
    pub name: String,
    pub room_type: RoomType,
    pub shape: RoomShape,
    pub cores: Vec<i32>,
}

#[derive(Debug, Clone)]
pub struct RoomRegistry {
    core_to_room: HashMap<i32, RoomData>,
}

impl RoomRegistry {
    pub fn load_embedded() -> Self {
        let mut map = HashMap::new();
        if let Ok(JsonValue::Array(arr)) = parse_json(ROOMS_JSON) {
            for item in arr {
                let Some(name) = item.get("name").and_then(JsonValue::as_str) else {
                    continue;
                };
                let room_type = item
                    .get("type")
                    .and_then(JsonValue::as_str)
                    .map(RoomType::from_str)
                    .unwrap_or(RoomType::Unknown);
                let shape = item
                    .get("shape")
                    .and_then(JsonValue::as_str)
                    .map(RoomShape::from_str)
                    .unwrap_or(RoomShape::OneByOne);
                let mut cores = Vec::new();
                if let Some(c_arr) = item.get("cores").and_then(JsonValue::as_array) {
                    for c in c_arr {
                        if let Some(n) = c.as_f64() {
                            cores.push(n as i32);
                        }
                    }
                }
                let data = RoomData {
                    name: name.to_owned(),
                    room_type,
                    shape,
                    cores: cores.clone(),
                };
                for core in cores {
                    map.entry(core).or_insert_with(|| data.clone());
                }
            }
        }
        Self { core_to_room: map }
    }

    pub fn by_core(&self, core: i32) -> Option<&RoomData> {
        self.core_to_room.get(&core)
    }

    #[allow(dead_code)]
    pub fn room_count(&self) -> usize {
        let names: HashSet<&str> = self.core_to_room.values().map(|r| r.name.as_str()).collect();
        names.len()
    }
}

/// Java `String.hashCode()` over UTF-16 code units.
pub fn java_string_hash(s: &str) -> i32 {
    let mut h: i32 = 0;
    for u in s.encode_utf16() {
        h = h.wrapping_mul(31).wrapping_add(i32::from(u));
    }
    h
}

/// Match `WorldScan.kt#getRoomCore` over block IDs sampled from `y = 140` down to `y = 12`.
pub fn compute_room_core(column_block_ids_140_down_to_12: &[&str]) -> (i32, i32) {
    let mut sb = String::with_capacity(1024);
    let mut found_highest = false;
    let mut highest_block = 0;
    let mut bedrock = 0_u32;

    for (idx, raw_id) in column_block_ids_140_down_to_12.iter().enumerate() {
        let y = 140 - idx as i32;
        if y < 12 {
            break;
        }
        let is_air = matches!(
            *raw_id,
            "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
        );
        if !found_highest {
            if !is_air && *raw_id != "minecraft:gold_block" {
                found_highest = true;
                highest_block = y;
            } else {
                sb.push('0');
            }
        }
        if found_highest {
            if is_air && bedrock >= 2 && y < 69 {
                for _ in 0..(y - 11).max(0) {
                    sb.push('0');
                }
                break;
            }
            if *raw_id == "minecraft:bedrock" {
                bedrock += 1;
            } else {
                bedrock = 0;
                if matches!(
                    *raw_id,
                    "minecraft:oak_planks" | "minecraft:trapped_chest" | "minecraft:chest"
                ) {
                    continue;
                }
            }
            sb.push_str("Block{");
            sb.push_str(raw_id);
            sb.push('}');
        }
    }
    (java_string_hash(&sb), highest_block)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DungeonFloor {
    E,
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    M1,
    M2,
    M3,
    M4,
    M5,
    M6,
    M7,
}

impl DungeonFloor {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "E" => Some(Self::E),
            "F1" => Some(Self::F1),
            "F2" => Some(Self::F2),
            "F3" => Some(Self::F3),
            "F4" => Some(Self::F4),
            "F5" => Some(Self::F5),
            "F6" => Some(Self::F6),
            "F7" => Some(Self::F7),
            "M1" => Some(Self::M1),
            "M2" => Some(Self::M2),
            "M3" => Some(Self::M3),
            "M4" => Some(Self::M4),
            "M5" => Some(Self::M5),
            "M6" => Some(Self::M6),
            "M7" => Some(Self::M7),
            _ => None,
        }
    }

    pub const fn number(self) -> u8 {
        match self {
            Self::E => 0,
            Self::F1 | Self::M1 => 1,
            Self::F2 | Self::M2 => 2,
            Self::F3 | Self::M3 => 3,
            Self::F4 | Self::M4 => 4,
            Self::F5 | Self::M5 => 5,
            Self::F6 | Self::M6 => 6,
            Self::F7 | Self::M7 => 7,
        }
    }
}

pub fn detect_dungeon_floor(sidebar_lines: &[String]) -> Option<DungeonFloor> {
    for raw in sidebar_lines {
        let clean = clean_hypixel_text(raw);
        if let Some(idx) = clean.find("The Catacombs (") {
            let rest = &clean[idx + "The Catacombs (".len()..];
            if let Some(end) = rest.find(')')
                && let Some(floor) = DungeonFloor::from_name(&rest[..end])
            {
                return Some(floor);
            }
        }
    }
    None
}

pub fn is_in_boss_area(floor: Option<DungeonFloor>, x: f64, z: f64) -> bool {
    match floor.map(DungeonFloor::number) {
        Some(1) => x > -71.0 && z > -39.0,
        Some(2..=4) => x > -39.0 && z > -39.0,
        Some(5..=6) => x > -39.0 && z > -7.0,
        Some(7) => x > -7.0 && z > -7.0,
        _ => false,
    }
}

pub fn rotate_around_north(pos: [i32; 3], rot: RoomRotation) -> [i32; 3] {
    let [x, y, z] = pos;
    match rot {
        RoomRotation::North => [-x, y, -z],
        RoomRotation::West => [-z, y, x],
        RoomRotation::South => [x, y, z],
        RoomRotation::East => [z, y, -x],
    }
}

pub fn room_to_world(rel_pos: [i32; 3], clay_pos: [i32; 3], rot: RoomRotation) -> [i32; 3] {
    let r = rotate_around_north(rel_pos, rot);
    [r[0] + clay_pos[0], r[1], r[2] + clay_pos[2]]
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DungeonWaypoint {
    pub pos: [i32; 3],
    pub wp_type: Option<String>,
    pub title: Option<String>,
    pub color: u32,
}

pub fn parse_odin_waypoints(json_str: &str) -> HashMap<String, Vec<DungeonWaypoint>> {
    let mut out: HashMap<String, Vec<DungeonWaypoint>> = HashMap::new();
    let Ok(JsonValue::Object(rooms)) = parse_json(json_str) else {
        return out;
    };
    for (room_name, val) in rooms {
        let Some(arr) = val.as_array() else {
            continue;
        };
        let mut list = Vec::new();
        for elem in arr {
            let pos = if let Some(bp) = elem.get("blockPos") {
                if let (Some(x), Some(y), Some(z)) = (
                    bp.get("x").and_then(JsonValue::as_f64),
                    bp.get("y").and_then(JsonValue::as_f64),
                    bp.get("z").and_then(JsonValue::as_f64),
                ) {
                    Some([x as i32, y as i32, z as i32])
                } else {
                    None
                }
            } else if let (Some(x), Some(y), Some(z)) = (
                elem.get("x").and_then(JsonValue::as_f64),
                elem.get("y").and_then(JsonValue::as_f64),
                elem.get("z").and_then(JsonValue::as_f64),
            ) {
                Some([x as i32, y as i32, z as i32])
            } else {
                None
            };
            let Some(pos) = pos else {
                continue;
            };
            let wp_type = elem
                .get("type")
                .and_then(JsonValue::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    elem.get("secret")
                        .and_then(JsonValue::as_bool)
                        .and_then(|b| b.then(|| "SECRET".to_owned()))
                });
            let title = elem
                .get("title")
                .and_then(JsonValue::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
            let color = elem
                .get("color")
                .and_then(JsonValue::as_str)
                .and_then(parse_hex_rgb)
                .unwrap_or(0xFFAA_55FF);
            list.push(DungeonWaypoint {
                pos,
                wp_type,
                title,
                color,
            });
        }
        if !list.is_empty() {
            out.insert(room_name, list);
        }
    }
    out
}

fn parse_hex_rgb(raw: &str) -> Option<u32> {
    let hex = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if hex.len() != 6 && hex.len() != 8 {
        return None;
    }
    let rgb = u32::from_str_radix(&hex[..6], 16).ok()?;
    let a = if hex.len() == 8 {
        u32::from_str_radix(&hex[6..8], 16).ok()?
    } else {
        0xFF
    };
    Some((a << 24) | rgb)
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ResolvedRoom {
    pub name: String,
    pub room_type: RoomType,
    pub tiles: Vec<(i32, i32)>,
    pub clay_pos: [i32; 3],
    pub rotation: RoomRotation,
    pub highest_block: i32,
}

#[derive(Debug)]
pub struct RouteGuideState {
    pub registry: RoomRegistry,
    pub waypoints: HashMap<String, Vec<DungeonWaypoint>>,
    pub waypoints_loaded: bool,
    pub floor: Option<DungeonFloor>,
    pub in_boss: bool,
    pub current_room: Option<ResolvedRoom>,
    pub rooms: Vec<ResolvedRoom>,
    tile_to_room: [Option<usize>; 36],
    pub last_identify_tile: i32,
    pub last_identify_tick: u64,
}

impl Default for RouteGuideState {
    fn default() -> Self {
        Self {
            registry: RoomRegistry::load_embedded(),
            waypoints: HashMap::new(),
            waypoints_loaded: false,
            floor: None,
            in_boss: false,
            current_room: None,
            rooms: Vec::new(),
            tile_to_room: [None; 36],
            last_identify_tile: -1,
            last_identify_tick: 0,
        }
    }
}

impl RouteGuideState {
    pub fn reset_level(&mut self) {
        self.floor = None;
        self.in_boss = false;
        self.current_room = None;
        self.rooms.clear();
        self.tile_to_room = [None; 36];
        self.last_identify_tile = -1;
    }

    pub fn reload_waypoints(&mut self, files: &dyn ConfigFiles) -> usize {
        self.waypoints_loaded = true;
        self.waypoints.clear();
        if let Ok(path) = ConfigPath::new(WAYPOINTS_REL_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
        {
            self.waypoints = parse_odin_waypoints(text);
        }
        self.waypoints.values().map(Vec::len).sum()
    }

    pub fn real_pos(tile_x: i32, tile_z: i32) -> (i32, i32) {
        (tile_x * 32 - 185, tile_z * 32 - 185)
    }

    pub fn tile_for_player(x: i32, z: i32) -> Option<(i32, i32, usize)> {
        let tx = (x + 201) >> 5;
        let tz = (z + 201) >> 5;
        if !(0..=5).contains(&tx) || !(0..=5).contains(&tz) {
            return None;
        }
        Some((tx, tz, (tx + tz * 6) as usize))
    }

    pub fn identify_and_update<F>(
        &mut self,
        player_pos: [i32; 3],
        tick: u64,
        mut read_block: F,
    ) where
        F: FnMut([i32; 3]) -> Option<String>,
    {
        let Some((tx, tz, idx)) = Self::tile_for_player(player_pos[0], player_pos[2]) else {
            self.current_room = None;
            return;
        };

        if let Some(room_idx) = self.tile_to_room[idx] {
            let room = self.rooms[room_idx].clone();
            if player_pos[1] <= room.highest_block - 10 {
                self.current_room = Some(room);
            }
            return;
        }

        if self.last_identify_tile == idx as i32 && tick.saturating_sub(self.last_identify_tick) < 10
        {
            return;
        }
        self.last_identify_tile = idx as i32;
        self.last_identify_tick = tick;

        let Some((data, highest)) = self.scan_tile(tx, tz, &mut read_block) else {
            return;
        };
        let (rx, rz) = Self::real_pos(tx, tz);
        let (rot, clay) = if data.name == "Fairy" {
            let (dx, dz) = RoomRotation::South.clay_offset();
            (RoomRotation::South, [rx + dx, highest, rz + dz])
        } else {
            let mut found = None;
            for &cand in RoomRotation::ALL {
                let (dx, dz) = cand.clay_offset();
                let pos = [rx + dx, highest, rz + dz];
                if read_block(pos).as_deref() == Some("minecraft:blue_terracotta") {
                    found = Some((cand, pos));
                    break;
                }
            }
            match found {
                Some(pair) => pair,
                None => (RoomRotation::South, [rx - 15, highest, rz - 15]),
            }
        };

        let room = ResolvedRoom {
            name: data.name,
            room_type: data.room_type,
            tiles: vec![(tx, tz)],
            clay_pos: clay,
            rotation: rot,
            highest_block: highest,
        };
        let r_idx = self.rooms.len();
        self.rooms.push(room.clone());
        self.tile_to_room[idx] = Some(r_idx);
        self.current_room = Some(room);
    }

    fn scan_tile<F>(&self, tx: i32, tz: i32, read_block: &mut F) -> Option<(RoomData, i32)>
    where
        F: FnMut([i32; 3]) -> Option<String>,
    {
        let chunk_x = (tx - 6) * 2;
        let chunk_z = (tz - 6) * 2;
        let bx = chunk_x * 16 + 7;
        let bz = chunk_z * 16 + 7;
        let mut ids: Vec<String> = Vec::with_capacity(129);
        for y in (12..=140).rev() {
            ids.push(read_block([bx, y, bz])?);
        }
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let (core, highest) = compute_room_core(&refs);
        self.registry.by_core(core).cloned().map(|d| (d, highest))
    }

    pub fn active_world_waypoints(&self) -> Vec<(String, [i32; 3], u32)> {
        let Some(room) = &self.current_room else {
            return Vec::new();
        };
        let Some(list) = self.waypoints.get(&room.name) else {
            return Vec::new();
        };
        list.iter()
            .map(|wp| {
                let world = room_to_world(wp.pos, room.clay_pos, room.rotation);
                let label = wp
                    .title
                    .clone()
                    .or_else(|| wp.wp_type.clone())
                    .unwrap_or_else(|| "WP".to_owned());
                (label, world, wp.color)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_rooms_json_parses_many_rooms() {
        let reg = RoomRegistry::load_embedded();
        assert!(
            reg.room_count() > 50,
            "expected >50 rooms, got {}",
            reg.room_count()
        );
    }

    #[test]
    fn java_hash_and_room_rotation_work() {
        assert_eq!(java_string_hash(""), 0);
        assert_eq!(java_string_hash("abc"), 96354);
        assert_eq!(
            rotate_around_north([3, 70, 5], RoomRotation::North),
            [-3, 70, -5]
        );
        assert_eq!(
            rotate_around_north([3, 70, 5], RoomRotation::West),
            [-5, 70, 3]
        );
        assert_eq!(
            rotate_around_north([3, 70, 5], RoomRotation::South),
            [3, 70, 5]
        );
        assert_eq!(
            rotate_around_north([3, 70, 5], RoomRotation::East),
            [5, 70, -3]
        );
        assert_eq!(
            room_to_world([2, 70, 3], [100, 80, 200], RoomRotation::South),
            [102, 70, 203]
        );
    }

    #[test]
    fn detects_dungeon_floor_and_boss_area() {
        let lines = vec!["The Catacombs (M7)".to_owned()];
        let floor = detect_dungeon_floor(&lines);
        assert_eq!(floor, Some(DungeonFloor::M7));
        assert!(is_in_boss_area(floor, 0.0, 0.0));
        assert!(!is_in_boss_area(floor, -20.0, 0.0));
    }

    #[test]
    fn parses_odin_waypoints_json() {
        let sample = r##"{
            "Admin": [
                {"x": 10, "y": 70, "z": 5, "type": "ETHERWARP", "title": "Start", "color": "#55FF55FF"},
                {"blockPos": {"x": 12, "y": 72, "z": 8}, "secret": true}
            ]
        }"##;
        let map = parse_odin_waypoints(sample);
        let admin = map.get("Admin").expect("Admin room present");
        assert_eq!(admin.len(), 2);
        assert_eq!(admin[0].pos, [10, 70, 5]);
        assert_eq!(admin[0].title.as_deref(), Some("Start"));
        assert_eq!(admin[1].wp_type.as_deref(), Some("SECRET"));
    }
}
