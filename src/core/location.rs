//! SkyBlock island detection ported from `Island.kt` and `LocationUtils.kt`.

use crate::core::protocol::{HypixelLocationPayload, SessionSnapshot};
use crate::core::text::clean_hypixel_text;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(clippy::enum_variant_names)]
pub enum Island {
    SinglePlayer,
    PrivateIsland,
    Garden,
    SpiderDen,
    CrimsonIsle,
    TheEnd,
    GoldMine,
    DeepCaverns,
    DwarvenMines,
    CrystalHollows,
    FarmingIsland,
    ThePark,
    Dungeon,
    DungeonHub,
    Hub,
    DarkAuction,
    JerryWorkshop,
    Kuudra,
    Mineshaft,
    Rift,
    BackwaterBayou,
    MoongladeMarsh,
    LotusAtoll,
    TorrhusCanyon,
    Safari,
    Galatea,
    Unknown,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Self::SinglePlayer,
        Self::PrivateIsland,
        Self::Garden,
        Self::SpiderDen,
        Self::CrimsonIsle,
        Self::TheEnd,
        Self::GoldMine,
        Self::DeepCaverns,
        Self::DwarvenMines,
        Self::CrystalHollows,
        Self::FarmingIsland,
        Self::ThePark,
        Self::Dungeon,
        Self::DungeonHub,
        Self::Hub,
        Self::DarkAuction,
        Self::JerryWorkshop,
        Self::Kuudra,
        Self::Mineshaft,
        Self::Rift,
        Self::BackwaterBayou,
        Self::MoongladeMarsh,
        Self::LotusAtoll,
        Self::TorrhusCanyon,
        Self::Safari,
        Self::Galatea,
        Self::Unknown,
    ];

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::SinglePlayer => "Singleplayer",
            Self::PrivateIsland => "Private Island",
            Self::Garden => "Garden",
            Self::SpiderDen => "Spider's Den",
            Self::CrimsonIsle => "Crimson Isle",
            Self::TheEnd => "The End",
            Self::GoldMine => "Gold Mine",
            Self::DeepCaverns => "Deep Caverns",
            Self::DwarvenMines => "Dwarven Mines",
            Self::CrystalHollows => "Crystal Hollows",
            Self::FarmingIsland => "The Farming Islands",
            Self::ThePark => "The Park",
            Self::Dungeon => "Catacombs",
            Self::DungeonHub => "Dungeon Hub",
            Self::Hub => "Hub",
            Self::DarkAuction => "Dark Auction",
            Self::JerryWorkshop => "Jerry's Workshop",
            Self::Kuudra => "Kuudra",
            Self::Mineshaft => "Mineshaft",
            Self::Rift => "The Rift",
            Self::BackwaterBayou => "Backwater Bayou",
            Self::MoongladeMarsh => "Moonglade Marsh",
            Self::LotusAtoll => "Lotus Atoll",
            Self::TorrhusCanyon => "Torrhus Canyon",
            Self::Safari => "Safari",
            Self::Galatea => "Galatea",
            Self::Unknown => "(Unknown)",
        }
    }

    /// Match a tab-list `"Area: ..."` or `"Dungeon: ..."` line against known islands.
    pub fn from_area_line(line: &str) -> Option<Self> {
        let cleaned = clean_hypixel_text(line);
        if !cleaned.starts_with("Area: ") && !cleaned.starts_with("Dungeon: ") {
            return None;
        }
        let lower = cleaned.to_ascii_lowercase();
        Self::ALL.iter().copied().find(|island| {
            !matches!(island, Self::Unknown | Self::SinglePlayer)
                && lower.contains(&island.display_name().to_ascii_lowercase())
        })
    }

    /// Map a Hypixel Mod API `mode` string to an [`Island`].
    pub fn from_hypixel_mode(mode: &str) -> Option<Self> {
        match mode.trim().to_ascii_lowercase().as_str() {
            "hub" => Some(Self::Hub),
            "dynamic" => Some(Self::PrivateIsland),
            "garden" => Some(Self::Garden),
            "combat_1" => Some(Self::SpiderDen),
            "crimson_isle" => Some(Self::CrimsonIsle),
            "combat_3" => Some(Self::TheEnd),
            "mining_1" => Some(Self::GoldMine),
            "mining_2" => Some(Self::DeepCaverns),
            "mining_3" => Some(Self::DwarvenMines),
            "crystal_hollows" => Some(Self::CrystalHollows),
            "farming_1" => Some(Self::FarmingIsland),
            "foraging_1" => Some(Self::ThePark),
            "dungeon" => Some(Self::Dungeon),
            "dungeon_hub" => Some(Self::DungeonHub),
            "dark_auction" => Some(Self::DarkAuction),
            "winter" => Some(Self::JerryWorkshop),
            "kuudra" => Some(Self::Kuudra),
            "mineshaft" => Some(Self::Mineshaft),
            "rift" => Some(Self::Rift),
            "fishing_1" => Some(Self::BackwaterBayou),
            "foraging_2" => Some(Self::Galatea),
            _ => None,
        }
    }
}

/// Extract a lobby ID matching `\d\d/\d\d/\d\d (\w{1,6})` from a cleaned scoreboard line.
pub fn parse_lobby_id(line: &str) -> Option<String> {
    let cleaned = clean_hypixel_text(line);
    let bytes = cleaned.as_bytes();
    if bytes.len() < 10 {
        return None;
    }
    for i in 0..=bytes.len().saturating_sub(9) {
        let is_date = bytes[i].is_ascii_digit()
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2] == b'/'
            && bytes[i + 3].is_ascii_digit()
            && bytes[i + 4].is_ascii_digit()
            && bytes[i + 5] == b'/'
            && bytes[i + 6].is_ascii_digit()
            && bytes[i + 7].is_ascii_digit()
            && bytes[i + 8] == b' ';
        if !is_date {
            continue;
        }
        let start = i + 9;
        let mut end = start;
        while end < bytes.len()
            && end - start < 6
            && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_')
        {
            end += 1;
        }
        if end > start {
            return Some(cleaned[start..end].to_owned());
        }
    }
    None
}

#[derive(Debug, Clone)]
pub struct LocationState {
    pub in_skyblock: bool,
    pub current_area: Island,
    pub lobby_id: Option<String>,
    pub change_count: u64,
}

impl Default for LocationState {
    fn default() -> Self {
        Self {
            in_skyblock: false,
            current_area: Island::Unknown,
            lobby_id: None,
            change_count: 0,
        }
    }
}

impl LocationState {
    pub fn reset_on_level_load(&mut self, is_singleplayer: bool) {
        self.current_area = if is_singleplayer {
            Island::SinglePlayer
        } else {
            Island::Unknown
        };
        self.in_skyblock = false;
        self.lobby_id = None;
    }

    #[allow(dead_code)]
    pub fn on_objective_name(&mut self, name: &str) {
        if !self.in_skyblock && name == "SBScoreboard" {
            self.in_skyblock = true;
        }
    }

    pub fn apply_hypixel_location(&mut self, payload: &HypixelLocationPayload) -> bool {
        let mut changed = false;
        if payload
            .server_type
            .as_deref()
            .is_some_and(|t| t.eq_ignore_ascii_case("SKYBLOCK"))
            && !self.in_skyblock
        {
            self.in_skyblock = true;
            changed = true;
        }
        if !payload.server_name.is_empty()
            && self.lobby_id.as_deref() != Some(payload.server_name.as_str())
        {
            self.lobby_id = Some(payload.server_name.clone());
            changed = true;
        }
        if let Some(mode) = payload.mode.as_deref()
            && let Some(island) = Island::from_hypixel_mode(mode)
            && self.set_area(island)
        {
            changed = true;
        }
        changed
    }

    pub fn update_from_session(&mut self, snap: &SessionSnapshot) -> bool {
        let mut changed = false;
        if snap.connected && !snap.external_server {
            if self.current_area != Island::SinglePlayer {
                self.current_area = Island::SinglePlayer;
                changed = true;
            }
            if self.in_skyblock {
                self.in_skyblock = false;
                changed = true;
            }
            return changed;
        }

        if !self.in_skyblock {
            let cleaned_title = clean_hypixel_text(&snap.sidebar_title);
            if cleaned_title.to_ascii_uppercase().contains("SKYBLOCK") {
                self.in_skyblock = true;
                changed = true;
            }
        }

        if let Some(area) = snap.tab_entries.iter().find_map(|e| Island::from_area_line(e))
            && self.set_area(area)
        {
            changed = true;
        }

        if self.lobby_id.is_none()
            && let Some(id) = snap.sidebar_lines.iter().find_map(|l| parse_lobby_id(l))
        {
            self.lobby_id = Some(id);
            changed = true;
        }

        changed
    }

    #[allow(dead_code)]
    pub fn is_current_area(&self, areas: &[Island]) -> bool {
        self.current_area == Island::SinglePlayer || areas.contains(&self.current_area)
    }

    fn set_area(&mut self, island: Island) -> bool {
        if self.current_area == island {
            return false;
        }
        self.current_area = island;
        if island != Island::Unknown {
            self.change_count = self.change_count.saturating_add(1);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_island_names_from_tab_area_lines() {
        assert_eq!(Island::from_area_line("§bArea: §eDwarven Mines"), Some(Island::DwarvenMines));
        assert_eq!(
            Island::from_area_line("\u{E001}Dungeon: Catacombs"),
            Some(Island::Dungeon)
        );
        assert_eq!(Island::from_area_line("Area: The Rift"), Some(Island::Rift));
        assert_eq!(Island::from_area_line("Area: Kuudra"), Some(Island::Kuudra));
        assert_eq!(Island::from_area_line("Area: Mineshaft"), Some(Island::Mineshaft));
        assert_eq!(Island::from_area_line("Profile: Peach"), None);
    }

    #[test]
    fn maps_hypixel_mode_ids() {
        assert_eq!(Island::from_hypixel_mode("hub"), Some(Island::Hub));
        assert_eq!(Island::from_hypixel_mode("dynamic"), Some(Island::PrivateIsland));
        assert_eq!(Island::from_hypixel_mode("mining_3"), Some(Island::DwarvenMines));
        assert_eq!(Island::from_hypixel_mode("fishing_1"), Some(Island::BackwaterBayou));
        assert_eq!(Island::from_hypixel_mode("foraging_2"), Some(Island::Galatea));
        assert_eq!(Island::from_hypixel_mode("unknown_mode"), None);
    }

    #[test]
    fn extracts_lobby_id_from_cleaned_scoreboard_line() {
        assert_eq!(parse_lobby_id("§712/27/26 §8m147A"), Some("m147A".into()));
        assert_eq!(parse_lobby_id("01/02/26 mini9A  "), Some("mini9A".into()));
        // Matches LocationUtils.kt's `\w{0,6}` cap.
        assert_eq!(parse_lobby_id("01/02/26 mini99Z  "), Some("mini99".into()));
        assert_eq!(parse_lobby_id("12/27/26 "), None);
        assert_eq!(parse_lobby_id("Not a date"), None);
    }

    #[test]
    fn updates_location_from_session_and_hypixel_payload() {
        let mut loc = LocationState::default();
        let snap = SessionSnapshot {
            connected: true,
            external_server: true,
            sidebar_title: "\u{E010}§e§lSKYBLOCK".into(),
            sidebar_lines: vec!["§712/27/26 §8m42B".into()],
            tab_entries: vec!["Area: §aHub".into()],
            ..SessionSnapshot::default()
        };
        assert!(loc.update_from_session(&snap));
        assert!(loc.in_skyblock);
        assert_eq!(loc.current_area, Island::Hub);
        assert_eq!(loc.lobby_id.as_deref(), Some("m42B"));
        assert_eq!(loc.change_count, 1);

        let payload = HypixelLocationPayload {
            server_name: "m99C".into(),
            server_type: Some("SKYBLOCK".into()),
            lobby_name: None,
            mode: Some("kuudra".into()),
            map: None,
        };
        assert!(loc.apply_hypixel_location(&payload));
        assert_eq!(loc.current_area, Island::Kuudra);
        assert_eq!(loc.lobby_id.as_deref(), Some("m99C"));
        assert_eq!(loc.change_count, 2);
        assert!(loc.is_current_area(&[Island::Kuudra]));

        loc.reset_on_level_load(true);
        assert_eq!(loc.current_area, Island::SinglePlayer);
        assert!(!loc.in_skyblock);
        assert!(loc.lobby_id.is_none());
        assert!(loc.is_current_area(&[Island::Kuudra]));
    }
}
