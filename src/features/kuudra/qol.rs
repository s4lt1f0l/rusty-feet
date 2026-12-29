use crate::core::json::{JsonValue, parse_json, to_json_string};
use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::state::{KuudraPhase, KuudraTier};
use mod_api::{ConfigFiles, ConfigPath};
use std::collections::BTreeMap;

pub const SHITTER_LIST_PATH: &str = "feet/kuudra-shitter-list.json";

pub const USELESS_PERKS: &[&str] = &[
    "Steady Hands",
    "Bomberman",
    "Auto Revive",
    "Elle's Lava Rod",
    "Elle's Pickaxe",
];

pub fn is_useless_perk_slot(name: &str) -> bool {
    let clean = clean_hypixel_text(name).to_ascii_lowercase();
    USELESS_PERKS
        .iter()
        .any(|p| clean.contains(&p.to_ascii_lowercase()))
}

pub fn should_block_pickobulus(in_kuudra: bool, phase: KuudraPhase, held_id: Option<&str>) -> bool {
    if !in_kuudra || phase == KuudraPhase::Stun {
        return false;
    }
    held_id.is_some_and(|id| {
        id.contains("PICKAXE") || id.contains("DRILL") || id == "PICKONIMBUS" || id == "DIVAN_DRILL"
    })
}

pub fn should_block_atomsplit(in_kuudra: bool, phase: KuudraPhase, held_id: Option<&str>) -> bool {
    if !in_kuudra || !matches!(phase, KuudraPhase::BossP4 | KuudraPhase::BossP5) {
        return false;
    }
    held_id == Some("ATOMSPLIT_KATANA")
}

pub fn should_block_boss_jump(in_kuudra: bool, phase: KuudraPhase, in_danger_zone: bool) -> bool {
    if !in_kuudra || in_danger_zone {
        return false;
    }
    matches!(phase, KuudraPhase::BossP4 | KuudraPhase::BossP5)
}

pub fn should_block_lava_teleport(in_kuudra: bool, in_lava: bool, held_id: Option<&str>) -> bool {
    if !in_kuudra || !in_lava {
        return false;
    }
    held_id.is_some_and(|id| {
        matches!(
            id,
            "ASPECT_OF_THE_END" | "ASPECT_OF_THE_VOID" | "HYPERION" | "SCYLLA" | "ASTRAEA" | "VALKYRIE"
        )
    })
}

pub fn should_block_menu_slot(in_kuudra: bool, phase: KuudraPhase, slot_idx: usize) -> bool {
    in_kuudra && !matches!(phase, KuudraPhase::Idle | KuudraPhase::Finished) && slot_idx == 8
}

pub fn should_auto_close_cannon(in_kuudra: bool, screen_title: &str) -> bool {
    in_kuudra && clean_hypixel_text(screen_title).to_ascii_lowercase().contains("cannon")
}

pub fn should_hide_gui_layer(
    in_kuudra: bool,
    layer_id: &str,
    hide_boss_bar: bool,
    hide_title: bool,
) -> bool {
    if !in_kuudra {
        return false;
    }
    let stripped = layer_id.strip_prefix("minecraft:").unwrap_or(layer_id);
    (hide_boss_bar && stripped == "boss_overlay") || (hide_title && stripped == "title")
}

pub fn should_hide_armor_stand(in_kuudra: bool, custom_name: Option<&str>) -> bool {
    if !in_kuudra {
        return false;
    }
    let Some(raw) = custom_name else {
        return false;
    };
    let lower = clean_hypixel_text(raw).trim().to_ascii_lowercase();
    if lower.contains("cannon") {
        return false;
    }
    lower.is_empty()
        || lower == "supplies"
        || lower == "build"
        || lower.contains("click to pick")
        || lower.contains("right click")
        || lower.contains("right-click")
        || lower.contains("left click")
        || lower.contains("left-click")
        || lower.contains("drop off")
        || lower.contains("hook closer")
        || lower.contains("bring supply")
        || lower.contains("bring supplies")
        || lower.contains("place supply")
        || lower.contains("place supplies")
        || lower.contains("click to place")
        || lower.contains("supplies received")
        || lower.contains("supplies needed")
        || lower.contains("to build")
        || lower.contains("build progress")
        || lower.contains("build pile")
        || lower.contains("supply pile")
        || lower.contains("progress:")
        || lower.contains("unfinished")
        || lower.contains("hold shift")
        || lower.contains("hold sneak")
        || ((lower.contains("shift") || lower.contains("sneak"))
            && (lower.contains("click") || lower.contains("punch") || lower.contains("build")))
}

#[allow(dead_code)]
pub fn should_cancel_explosion_particle(in_kuudra: bool, particle_id: &str) -> bool {
    in_kuudra
        && (particle_id.contains("explosion") || particle_id == "minecraft:explode")
}

#[derive(Debug, Default)]
pub struct ShitterList {
    pub entries: BTreeMap<String, String>,
    pub loaded: bool,
    pub dirty: bool,
}

impl ShitterList {
    pub fn add(&mut self, name: &str, reason: String) -> bool {
        let key = name.trim().to_ascii_lowercase();
        if key.is_empty() {
            return false;
        }
        let reason = if reason.trim().is_empty() {
            "Listed".to_owned()
        } else {
            reason.trim().to_owned()
        };
        self.entries.insert(key, reason);
        self.dirty = true;
        true
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let key = name.trim().to_ascii_lowercase();
        let removed = self.entries.remove(&key).is_some();
        if removed {
            self.dirty = true;
        }
        removed
    }

    pub fn find(&self, name: &str) -> Option<&str> {
        let key = name.trim().to_ascii_lowercase();
        self.entries.get(&key).map(String::as_str)
    }

    pub fn check_pf_lore(&self, lore: &[String]) -> Option<(String, String)> {
        for raw in lore {
            let clean = clean_hypixel_text(raw);
            let lower = clean.to_ascii_lowercase();
            for (name, reason) in &self.entries {
                if lower
                    .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                    .any(|tok| tok == name.as_str())
                {
                    return Some((name.clone(), reason.clone()));
                }
            }
        }
        None
    }

    pub fn load(&mut self, files: &dyn ConfigFiles) {
        if self.loaded {
            return;
        }
        self.loaded = true;
        if let Ok(path) = ConfigPath::new(SHITTER_LIST_PATH)
            && let Ok(bytes) = files.read(&path)
            && let Ok(text) = std::str::from_utf8(&bytes)
            && let Ok(JsonValue::Object(obj)) = parse_json(text)
        {
            for (k, v) in obj {
                if let Some(reason) = v.as_str() {
                    self.entries.insert(k.to_ascii_lowercase(), reason.to_owned());
                }
            }
        }
    }

    pub fn save_if_dirty(&mut self, files: &dyn ConfigFiles) {
        if !self.loaded || !self.dirty {
            return;
        }
        if let Ok(path) = ConfigPath::new(SHITTER_LIST_PATH) {
            let obj = self
                .entries
                .iter()
                .map(|(k, v)| (k.clone(), JsonValue::String(v.clone())))
                .collect();
            let _ = files.write(&path, to_json_string(&JsonValue::Object(obj)).as_bytes());
        }
        self.dirty = false;
    }
}

#[derive(Debug, Default)]
pub struct RequeueState {
    pending_cmd: Option<String>,
    due_at_ms: u64,
}

impl RequeueState {
    pub fn on_run_end(&mut self, tier: KuudraTier, now_ms: u64, delay_secs: u64, enabled: bool) {
        if !enabled {
            return;
        }
        self.pending_cmd = Some(tier.join_command().to_owned());
        self.due_at_ms = now_ms.saturating_add(delay_secs.clamp(1, 30) * 1_000);
    }

    pub fn on_party_leave(&mut self) {
        self.pending_cmd = None;
        self.due_at_ms = 0;
    }

    pub fn poll_command(&mut self, now_ms: u64) -> Option<String> {
        if self.pending_cmd.is_some() && now_ms >= self.due_at_ms {
            self.due_at_ms = 0;
            return self.pending_cmd.take();
        }
        None
    }
}

pub fn parse_pf_join_player(plain: &str) -> Option<String> {
    let clean = clean_hypixel_text(plain);
    let rest = clean.strip_prefix("Party Finder > ")?;
    let (name, _) = rest.split_once(" joined the group!")?;
    let tok = name.trim();
    (!tok.is_empty() && tok.len() <= 16).then(|| tok.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn useless_perk_filter_matches_useless_perks_and_keeps_human_cannonball() {
        for perk in USELESS_PERKS {
            assert!(is_useless_perk_slot(&format!("§c{perk} I")), "missed {perk}");
        }
        assert!(!is_useless_perk_slot("§aHuman Cannonball I"));
        assert!(!is_useless_perk_slot("§aFresh Tools I"));
        assert!(!is_useless_perk_slot("§aAccelerated Shot I"));
    }

    #[test]
    fn input_blockers_strictly_gate_on_kuudra_and_phase() {
        assert!(!should_block_pickobulus(false, KuudraPhase::Build, Some("DIVAN_DRILL")));
        assert!(!should_block_pickobulus(true, KuudraPhase::Stun, Some("DIVAN_DRILL")));
        assert!(should_block_pickobulus(true, KuudraPhase::Build, Some("DIVAN_DRILL")));

        assert!(!should_block_atomsplit(false, KuudraPhase::BossP5, Some("ATOMSPLIT_KATANA")));
        assert!(!should_block_atomsplit(true, KuudraPhase::Supplies, Some("ATOMSPLIT_KATANA")));
        assert!(should_block_atomsplit(true, KuudraPhase::BossP5, Some("ATOMSPLIT_KATANA")));

        assert!(!should_block_boss_jump(false, KuudraPhase::BossP5, false));
        assert!(!should_block_boss_jump(true, KuudraPhase::Supplies, false));
        assert!(should_block_boss_jump(true, KuudraPhase::BossP5, false));
        assert!(!should_block_boss_jump(true, KuudraPhase::BossP5, true));

        assert!(!should_block_lava_teleport(false, true, Some("HYPERION")));
        assert!(!should_block_lava_teleport(true, false, Some("HYPERION")));
        assert!(should_block_lava_teleport(true, true, Some("HYPERION")));

        assert!(!should_block_menu_slot(false, KuudraPhase::Supplies, 8));
        assert!(!should_block_menu_slot(true, KuudraPhase::Finished, 8));
        assert!(should_block_menu_slot(true, KuudraPhase::Supplies, 8));

        assert!(should_auto_close_cannon(true, "§6Cannon Shop"));
        assert!(!should_auto_close_cannon(false, "Cannon Shop"));
    }

    #[test]
    fn visual_hider_predicates_filter_only_in_kuudra() {
        assert!(!should_hide_gui_layer(false, "boss_overlay", true, true));
        assert!(should_hide_gui_layer(true, "boss_overlay", true, false));
        assert!(should_hide_gui_layer(true, "minecraft:boss_overlay", true, false));
        assert!(!should_hide_gui_layer(true, "boss_overlay", false, true));
        assert!(!should_hide_gui_layer(true, "minecraft:boss_overlay", false, true));
        assert!(should_hide_gui_layer(true, "title", false, true));
        assert!(should_hide_gui_layer(true, "minecraft:title", false, true));
        assert!(!should_hide_gui_layer(false, "minecraft:title", true, true));

        assert!(!should_hide_armor_stand(false, Some("Click to pick up")));
        assert!(should_hide_armor_stand(true, Some("§eClick to pick up!")));
        assert!(should_hide_armor_stand(true, Some("§e§lSHIFT + CLICK TO BUILD")));
        assert!(should_hide_armor_stand(true, Some("§e§lSHIFT+CLICK BUILD")));
        assert!(should_hide_armor_stand(true, Some("§e§lSNEAK + CLICK TO BUILD")));
        assert!(should_hide_armor_stand(true, Some("§e§lPUNCH TO BUILD")));
        assert!(should_hide_armor_stand(true, Some("§c§lPROGRESS: §e§l47%")));
        assert!(should_hide_armor_stand(true, Some("§a§lPROGRESS: §a§lCOMPLETE")));
        assert!(should_hide_armor_stand(true, Some("§e§lUNFINISHED")));
        assert!(should_hide_armor_stand(true, Some("§cBRING SUPPLIES HERE")));
        assert!(should_hide_armor_stand(true, Some("§ePLACE SUPPLIES")));
        assert!(!should_hide_armor_stand(false, Some("§e§lSHIFT + CLICK TO BUILD")));
        assert!(!should_hide_armor_stand(true, Some("Elle")));
        assert!(!should_hide_armor_stand(true, Some("[NPC] Elle")));
        assert!(!should_hide_armor_stand(true, Some("CANNON")));
        assert!(!should_hide_armor_stand(true, Some("§eRight-Click Cannon")));
        assert!(!should_hide_armor_stand(true, Some("[Lv100] Kuudra Knocker")));

        assert!(!should_cancel_explosion_particle(false, "minecraft:explosion"));
        assert!(should_cancel_explosion_particle(true, "minecraft:explosion_emitter"));
        assert!(!should_cancel_explosion_particle(true, "minecraft:cherry_leaves"));
    }

    #[test]
    fn shitter_list_roundtrip_case_insensitive_and_pf_lore_match() {
        let mut sl = ShitterList::default();
        assert!(sl.add("BadPlayer", "Threw T5".into()));
        assert_eq!(sl.find("badplayer"), Some("Threw T5"));
        assert_eq!(
            sl.check_pf_lore(&["Members:".into(), "§7BadPlayer (Mage 42)".into()]),
            Some(("badplayer".into(), "Threw T5".into()))
        );
        assert_eq!(
            parse_pf_join_player("Party Finder > BadPlayer joined the group! (Berserk 35)"),
            Some("BadPlayer".into())
        );
        assert!(sl.remove("BADPLAYER"));
        assert!(sl.find("badplayer").is_none());
    }

    #[test]
    fn auto_requeue_waits_delay_and_cancels_on_leave() {
        let mut rq = RequeueState::default();
        rq.on_run_end(KuudraTier::Infernal, 1_000, 3, true);
        assert_eq!(rq.poll_command(3_999), None);
        assert_eq!(
            rq.poll_command(4_000),
            Some("/joininstance kuudra_infernal".into())
        );
        rq.on_run_end(KuudraTier::Fiery, 5_000, 5, true);
        rq.on_party_leave();
        assert_eq!(rq.poll_command(20_000), None);
    }
}
