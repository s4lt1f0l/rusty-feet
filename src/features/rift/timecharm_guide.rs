//! #29 Timecharm Guide — 8 Rift Timecharms tracker, Barry answers, Effigies & checklist panel.

use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::location::Island;
use crate::core::repo::parse_sh_vec;
use crate::core::text::clean_hypixel_text;
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::{BTreeSet, HashMap};

const SAVE_PATH: &str = "feet/timecharm-guide.json";

#[derive(Debug, Clone, Copy)]
pub struct Need {
    pub id: &'static str,
    pub name: &'static str,
    pub count: u32,
}

#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Step {
    pub id: &'static str,
    pub title: &'static str,
    pub pos: Option<[f64; 3]>,
    pub island: Island,
    pub needs: &'static [Need],
    pub done_chat: Option<&'static str>,
}

#[derive(Debug, Clone, Copy)]
pub struct Charm {
    pub item_id: &'static str,
    pub name: &'static str,
    pub gate: &'static str,
    pub steps: &'static [Step],
}

const fn s(
    id: &'static str,
    title: &'static str,
    pos: Option<[f64; 3]>,
    needs: &'static [Need],
    done_chat: Option<&'static str>,
) -> Step {
    Step {
        id,
        title,
        pos,
        island: Island::Rift,
        needs,
        done_chat,
    }
}

pub const CHARMS: &[Charm] = &[
    Charm {
        item_id: "RIFT_TROPHY_WYLDLY_SUPREME",
        name: "Supreme Timecharm",
        gate: "Black Lagoon needs 4:00",
        steps: &[
            s("1.sword", "Talk to Argofay Threebrothers, buy Wyld Sword", Some([-93.0, 77.0, 109.0]), &[Need { id: "WYLD_SWORD", name: "Wyld Sword", count: 1 }], None),
            s("1.hook", "Buy Larva Hook from Bugshopper", Some([-95.0, 111.0, 95.0]), &[Need { id: "LARVA_HOOK", name: "Larva Hook", count: 1 }], None),
            s("1.silk", "Bring Bughunter 1+6 Larva Silk", Some([-85.0, 109.0, 97.0]), &[Need { id: "SILKWIRE_STICK", name: "Silkwire Stick", count: 1 }], None),
            s("1.odonata", "Catch 4 Bottled Odonata", Some([-95.0, 111.0, 95.0]), &[Need { id: "BOTTLED_ODONATA", name: "Bottled Odonata", count: 4 }], None),
            s("1.spine", "Kill Deadgehogs for 24 Spines", Some([-118.0, 70.0, 38.0]), &[Need { id: "DEADGEHOG_SPINE", name: "Deadgehog Spine", count: 24 }], None),
            s("1.pad", "Kill Lagoon Leeches for 32 Lil' Pads", Some([-163.0, 68.0, 74.0]), &[Need { id: "LIL_PAD", name: "Lil' Pad", count: 32 }], None),
            s("1.paper", "Get Very Scientific Paper from Kay", Some([-191.0, 69.0, 59.0]), &[Need { id: "VERY_SCIENTIFIC_PAPER", name: "Very Scientific Paper", count: 1 }], None),
            s("1.edwin", "Give paper to Dr. Edwin", Some([-79.0, 74.0, 10.0]), &[], Some("Dr. Edwin: I can send you to the Leeches Lair")),
            s("1.leech", "Kill Leech Supreme (8 Fragments)", Some([-79.0, 74.0, 10.0]), &[Need { id: "LEECH_SUPREME_FRAGMENT", name: "Leech Supreme Fragment", count: 8 }], None),
            s("1.craft", "Craft Supreme Timecharm", None, &[Need { id: "RIFT_TROPHY_WYLDLY_SUPREME", name: "Supreme Timecharm", count: 1 }], None),
            s("1.elise", "Show it to Elise in Wizard Tower", Some([-50.0, 123.0, 69.0]), &[], Some("Elise: Use the warp to the gallery")),
            s("1.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_MIRRORED",
        name: "mrahcemiT esrevrorriM",
        gate: "Mirrorverse needs 3:00 + Supreme",
        steps: &[
            s("2.okron", "Get Warding Diamathame from Okron", Some([-52.0, 71.0, -99.0]), &[Need { id: "WAND_OF_WARDING", name: "Warding Diamathame", count: 1 }], None),
            s("2.gloves", "Buy Disinfestor Gloves from Kat", Some([-34.0, 71.0, -90.0]), &[Need { id: "DISINFESTOR_GLOVES", name: "Disinfestor Gloves", count: 1 }], None),
            s("2.crux", "Get 10 Shadow Crux", Some([-61.0, 70.0, -48.0]), &[Need { id: "SHADOW_CRUX", name: "Shadow Crux", count: 10 }], None),
            s("2.rooms", "Clear 7 Mirrorverse rooms", Some([-83.0, 65.0, -118.0]), &[], None),
            s("2.buy", "Buy from ttemme .rD", Some([-293.0, 56.0, -87.0]), &[Need { id: "RIFT_TROPHY_MIRRORED", name: "mrahcemiT esrevrorriM", count: 1 }], None),
            s("2.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_CHICKEN_N_EGG",
        name: "Chicken N Egg Timecharm",
        gate: "Dreadfarm needs Supreme secured",
        steps: &[
            s("3.wand", "Get Wand of Farming from Shania", Some([-48.0, 73.0, -161.0]), &[Need { id: "FARMING_WAND", name: "Wand of Farming", count: 1 }], None),
            s("3.blowgun", "Craft Berberis Blowgun", Some([-63.0, 72.0, -139.0]), &[Need { id: "BERBERIS_BLOWGUN", name: "Berberis Blowgun", count: 1 }], None),
            s("3.bunches", "Craft 4 Berberis, 3 Caducous, 3 Agaricus bunches", Some([-63.0, 72.0, -139.0]), &[Need { id: "WILTED_BERBERIS_BUNCH", name: "Wilted Berberis Bunch", count: 4 }, Need { id: "CADUCOUS_STEM_BUNCH", name: "Caducous Stem Bunch", count: 3 }, Need { id: "AGARICUS_CAP_BUNCH", name: "Agaricus Cap Bunch", count: 3 }], None),
            s("3.eggs", "Shoot chickens for 8 Metaphoric Eggs", Some([-49.0, 73.0, -153.0]), &[Need { id: "METAPHORIC_EGG", name: "Metaphoric Egg", count: 8 }], None),
            s("3.craft", "Craft Chicken N Egg Timecharm", None, &[Need { id: "RIFT_TROPHY_CHICKEN_N_EGG", name: "Chicken N Egg Timecharm", count: 1 }], None),
            s("3.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_CITIZEN",
        name: "SkyBlock Citizen Timecharm",
        gate: "Village Plaza needs 8:00",
        steps: &[
            s("4.barry", "Talk to Barry in Barry HQ", Some([-45.0, 55.0, -142.0]), &[], Some("Barry: Go and hear a protestor's complaint")),
            s("4.creed", "Convince Creed", Some([-16.0, 74.0, -112.0]), &[], Some("Creed: I'll support Barry")),
            s("4.dust", "Convince Dust", Some([-12.0, 72.0, -101.0]), &[], Some("Dust: It's so simple, but so true")),
            s("4.frankie", "Convince Frankie", Some([-5.0, 74.0, -112.0]), &[], Some("Frankie: That fixed it")),
            s("4.harriette", "Convince Harriette", Some([-2.0, 75.0, -109.0]), &[], Some("Harriette: They should say so on the cover")),
            s("4.stain", "Convince Stain", Some([-7.0, 72.0, -101.0]), &[], Some("Stain: Barry, the famous wizard")),
            s("4.violetta", "Convince Violetta", Some([-5.0, 74.0, -106.0]), &[], Some("Violetta: Incredible! How did you figure it out")),
            s("4.soma", "Convince Soma", Some([-17.0, 75.0, -108.0]), &[], Some("Soma: It's not that bad after all")),
            s("4.pen", "Get Barry's Montgray Pen", Some([-45.0, 55.0, -142.0]), &[Need { id: "BARRY_PEN", name: "Barry's Montgray Pen", count: 1 }], None),
            s("4.crux", "Kill Scribes for 16 Scribe Crux", Some([2.0, 71.0, -90.0]), &[Need { id: "SCRIBE_CRUX", name: "Scribe Crux", count: 16 }], None),
            s("4.box", "Trade at Old Election Box", Some([-68.0, 57.0, -150.0]), &[Need { id: "RIFT_TROPHY_CITIZEN", name: "SkyBlock Citizen Timecharm", count: 1 }], None),
            s("4.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_LAZY_LIVING",
        name: "Living Timecharm",
        gate: "Living Cave needs 5:00",
        steps: &[
            s("5.pickaxe", "Craft Self-Recursive Pickaxe", Some([14.0, 72.0, -150.0]), &[Need { id: "SELF_RECURSIVE_PICKAXE", name: "Self-Recursive Pickaxe", count: 1 }], None),
            s("5.pungi", "Craft Frozen Water Pungi", Some([14.0, 48.0, -197.0]), &[Need { id: "FROZEN_WATER_PUNGI", name: "Frozen Water Pungi", count: 1 }], None),
            s("5.metal", "Mine 160 Living Metal", Some([14.0, 48.0, -197.0]), &[Need { id: "LIVING_METAL", name: "Living Metal", count: 160 }], None),
            s("5.crux", "Kill Frozilles for 20 Frosty Crux", Some([14.0, 48.0, -197.0]), &[Need { id: "FROSTY_CRUX", name: "Frosty Crux", count: 20 }], None),
            s("5.craft", "Craft Living Timecharm", None, &[Need { id: "RIFT_TROPHY_LAZY_LIVING", name: "Living Timecharm", count: 1 }], None),
            s("5.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_SLIME",
        name: "Globulate Timecharm",
        gate: "Colosseum needs 15:00",
        steps: &[
            s("6.bacte", "Defeat Bacte (8 Fragments)", Some([-135.0, 70.0, -52.0]), &[Need { id: "BACTE_FRAGMENT", name: "Bacte Fragment", count: 8 }], None),
            s("6.crux", "Kill Shies for 20 Shy Crux", Some([-81.0, 70.0, 112.0]), &[Need { id: "SHAME_CRUX", name: "Shy Crux", count: 20 }], None),
            s("6.craft", "Craft Globulate Timecharm", None, &[Need { id: "RIFT_TROPHY_SLIME", name: "Globulate Timecharm", count: 1 }], None),
            s("6.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_VAMPIRIC",
        name: "Vampiric Timecharm",
        gate: "Barrier Street needs 10:00",
        steps: &[
            s("7.anchor", "Craft Living Metal Anchor", Some([14.0, 69.0, -198.0]), &[Need { id: "LIVING_METAL_ANVIL", name: "Living Metal Anchor", count: 1 }], None),
            s("7.boat", "Buy Rift Boat from Reed", Some([-212.0, 73.0, 61.0]), &[Need { id: "REED_BOAT", name: "Rift Boat", count: 1 }], None),
            s("7.melon", "Craft Healing Melon", Some([168.0, 77.0, 80.0]), &[Need { id: "HEALING_MELON", name: "Healing Melon", count: 1 }], None),
            s("7.maddox", "Show Healing Melon to Maddox", Some([205.0, 78.0, 45.0]), &[], Some("Maddox the Slayer: Very good")),
            s("7.badges", "Craft 6 Bloodbadges", None, &[Need { id: "BLOODBADGE", name: "Bloodbadge", count: 6 }], None),
            s("7.craft", "Craft Vampiric Timecharm", None, &[Need { id: "RIFT_TROPHY_VAMPIRIC", name: "Vampiric Timecharm", count: 1 }], None),
            s("7.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
    Charm {
        item_id: "RIFT_TROPHY_MOUNTAIN",
        name: "Celestial Timecharm",
        gate: "Mountaintop needs 9:00",
        steps: &[
            s("8.pickaxe", "Buy Anti-Sentient Pickaxe", Some([17.0, 102.0, 27.0]), &[Need { id: "ANTI_SENTIENT_PICKAXE", name: "Anti-Sentient Pickaxe", count: 1 }], None),
            s("8.gun", "Craft Time Gun", Some([17.0, 102.0, 27.0]), &[Need { id: "TIME_GUN", name: "Time Gun", count: 1 }], None),
            s("8.mats", "Gather Ringalia materials", None, &[Need { id: "YOUNGITE", name: "Youngite", count: 20 }, Need { id: "TIMITE", name: "Timite", count: 20 }, Need { id: "OBSOLITE", name: "Obsolite", count: 20 }, Need { id: "PUFF_CRUX", name: "Puff Crux", count: 64 }], None),
            s("8.ringalia", "Buy Shen's Ringalia from Eleanor X", Some([24.0, 155.0, 43.0]), &[Need { id: "SHENS_RINGALIA", name: "Shen's Ringalia", count: 1 }], None),
            s("8.obo", "Show Shen's Ringalia to Obo", Some([-228.0, 22.0, -63.0]), &[], Some("Obo: You can go in")),
            s("8.shen", "Solve 3 button sequences", Some([-260.0, 19.0, -68.0]), &[Need { id: "RIFT_TROPHY_MOUNTAIN", name: "Celestial Timecharm", count: 1 }], None),
            s("8.secure", "Secure it in the Rift Gallery", Some([14.0, 56.0, 79.0]), &[], None),
        ],
    },
];

const BARRY_ANSWERS: &[&str] = &[
    "Give 300 Motes",
    "Patience comes to those who wait.",
    "You might be on a bad proxy.",
    "Barry said the Rift Herald is bought and paid for by the mob.",
    "Berry said that his name is Barry.",
    "In 10 years.",
    "You are in the highest tax bracket, but the tax system is progressive.",
    "5",
    "They go from 0 to 20k, then to 40k, 70k and finally 100k+.",
    "From first to last they are 10%, 20%, 30%, 40% and 50%.",
    "32,000",
];

/// Return the single matching Barry protestor answer inside a chat prompt line.
pub fn solve_barry_answer(raw: &str) -> Option<&'static str> {
    let clean = clean_hypixel_text(raw);
    if !clean.contains("Select an option:") && !clean.contains("Select the appropriate Barry rhetoric:") {
        return None;
    }
    let mut found = None;
    for &ans in BARRY_ANSWERS {
        let bracketed = format!("[{ans}]");
        if clean.contains(&bracketed) {
            if found.is_some() {
                return None;
            }
            found = Some(ans);
        }
    }
    found
}

/// Parse Blood Effigies standing indices from a formatted scoreboard line containing `⧯`.
pub fn standing_effigies(raw_line: &str) -> Vec<usize> {
    let mut result = Vec::new();
    let mut idx = 0;
    let mut red = false;
    let chars: Vec<char> = raw_line.chars().collect();
    for i in 0..chars.len() {
        if i > 0 && chars[i - 1] == '§' {
            red = chars[i] == 'c';
        }
        if chars[i] == '⧯' {
            if !red {
                result.push(idx);
            }
            idx += 1;
        }
    }
    result
}

pub fn parse_effigies_repo(json: &JsonValue) -> Vec<[f64; 3]> {
    json.get("locations")
        .and_then(JsonValue::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().and_then(parse_sh_vec))
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Debug, Default)]
pub struct TimecharmGuideState {
    pub done: BTreeSet<String>,
    pub inventory_counts: HashMap<String, u32>,
    pub effigies: Vec<[f64; 3]>,
    pub standing: Vec<usize>,
    pub scroll: usize,
    pub last_panel_rect: Option<[f32; 4]>,
    pub loaded: bool,
    pub dirty: bool,
}

impl TimecharmGuideState {
    pub fn load(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = ConfigPath::new(SAVE_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(JsonValue::Array(arr)) = parse_json(text)
        {
            for item in arr {
                if let Some(s) = item.as_str() {
                    self.done.insert(s.to_owned());
                }
            }
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded || !self.dirty {
            return;
        }
        if let Ok(path) = ConfigPath::new(SAVE_PATH) {
            let arr = JsonValue::Array(
                self.done
                    .iter()
                    .map(|s| JsonValue::String(s.clone()))
                    .collect(),
            );
            let _ = files.write(&path, to_json_string(&arr).as_bytes());
        }
        self.dirty = false;
    }

    pub fn reset(&mut self) {
        self.done.clear();
        self.dirty = true;
    }

    pub fn is_secured(&self, charm: &Charm) -> bool {
        self.done.contains(charm.item_id)
    }

    pub fn is_step_done(&self, charm: &Charm, step: &Step) -> bool {
        self.is_secured(charm) || self.done.contains(step.id)
    }

    pub fn toggle_step(&mut self, step_id: &str) {
        if !self.done.remove(step_id) {
            self.done.insert(step_id.to_owned());
        }
        self.dirty = true;
    }

    pub fn current(&self) -> Option<(&'static Charm, &'static Step)> {
        let charm = CHARMS.iter().find(|c| !self.is_secured(c))?;
        let step = charm
            .steps
            .iter()
            .find(|st| !self.is_step_done(charm, st))
            .unwrap_or(&charm.steps[charm.steps.len() - 1]);
        Some((charm, step))
    }

    pub fn secured_count(&self) -> usize {
        CHARMS.iter().filter(|c| self.is_secured(c)).count()
    }

    pub fn on_inventory_counts(&mut self, counts: HashMap<String, u32>) {
        self.inventory_counts = counts;
        if let Some((charm, step)) = self.current()
            && !step.needs.is_empty()
            && step
                .needs
                .iter()
                .all(|n| self.inventory_counts.get(n.id).copied().unwrap_or(0) >= n.count)
        {
            self.done.insert(step.id.to_owned());
            self.dirty = true;
            let _ = charm;
        }
    }

    pub fn on_chat(&mut self, raw: &str, in_rift: bool) {
        let clean = clean_hypixel_text(raw);
        if let Some(rest) = clean.strip_prefix("RIFTASTIC! ")
            && let Some((_, tail)) = rest.split_once(" has secured ")
            && let Some(name) = tail.split_once(" into their gallery").map(|(n, _)| n)
            && let Some(charm) = CHARMS.iter().find(|c| c.name == name)
        {
            self.done.insert(charm.item_id.to_owned());
            self.dirty = true;
            return;
        }
        if !in_rift {
            return;
        }
        for charm in CHARMS {
            if self.is_secured(charm) {
                continue;
            }
            for step in charm.steps {
                if let Some(trigger) = step.done_chat
                    && clean.contains(trigger)
                    && self.done.insert(step.id.to_owned())
                {
                    self.dirty = true;
                }
            }
        }
    }

    pub fn hud_lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let Some((charm, step)) = self.current() else {
            lines.push("Timecharms 8/8 — All secured!".to_owned());
            return lines;
        };
        lines.push(format!("Timecharms {}/8", self.secured_count()));
        lines.push(charm.name.to_owned());
        lines.push(step.title.to_owned());
        for need in step.needs {
            let have = self.inventory_counts.get(need.id).copied().unwrap_or(0);
            lines.push(format!(" {have}/{} {}", need.count, need.name));
        }
        lines.push(charm.gate.to_owned());
        lines
    }

    pub fn checklist_rows(&self) -> Vec<(String, String, bool, Option<[f64; 3]>)> {
        let Some((charm, _)) = self.current() else {
            return Vec::new();
        };
        charm
            .steps
            .iter()
            .map(|st| {
                (
                    st.id.to_owned(),
                    st.title.to_owned(),
                    self.is_step_done(charm, st),
                    st.pos,
                )
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_eight_charms_and_tracks_progress_from_inv_and_chat() {
        assert_eq!(CHARMS.len(), 8);
        let mut st = TimecharmGuideState::default();
        assert_eq!(st.current().map(|(c, _)| c.name), Some("Supreme Timecharm"));

        let mut inv = HashMap::new();
        inv.insert("WYLD_SWORD".into(), 1);
        st.on_inventory_counts(inv);
        assert!(st.done.contains("1.sword"));

        st.on_chat("RIFTASTIC! [MVP+] Player has secured Supreme Timecharm into their gallery!", true);
        assert_eq!(st.secured_count(), 1);
        assert_eq!(
            st.current().map(|(c, _)| c.name),
            Some("mrahcemiT esrevrorriM")
        );
    }

    #[test]
    fn solves_barry_answers_and_parses_standing_effigies() {
        let prompt = "Select an option: [Give 100 Motes] [Give 300 Motes] [Ignore]";
        assert_eq!(solve_barry_answer(prompt), Some("Give 300 Motes"));
        assert_eq!(solve_barry_answer("Random chat message"), None);

        let eff = standing_effigies("Effigies: §c⧯§7⧯§c⧯§7⧯§7⧯");
        assert_eq!(eff, vec![1, 3, 4]);
    }
}
