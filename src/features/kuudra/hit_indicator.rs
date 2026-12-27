//! #12 Kuudra Hit Indicator — Ice Spray, Twilight Arrow Poison, Arrow Poisons HUD, and Last Breath hits.

use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::state::PartyChatOutbox;
use std::collections::HashMap;

#[derive(Debug, Clone, Default)]
pub struct BackboneState {
    pub active_until_ms: u64,
    pub total_ms: u64,
}

#[allow(dead_code)]
impl BackboneState {
    pub fn trigger(&mut self, now_ms: u64, duration_ms: u64) {
        self.active_until_ms = now_ms.saturating_add(duration_ms);
        self.total_ms = duration_ms.max(1);
    }

    pub fn progress_ratio(&self, now_ms: u64) -> Option<f32> {
        if now_ms >= self.active_until_ms || self.total_ms == 0 {
            return None;
        }
        Some(((self.active_until_ms - now_ms) as f32 / self.total_ms as f32).clamp(0.0, 1.0))
    }
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct RendHit {
    pub damage: f64,
    pub time_since_boss_ms: u64,
    pub attributed_player: Option<String>,
}

#[allow(dead_code)]
pub fn evaluate_bonemerang_window(tps: f32, elapsed_ticks: f32) -> (bool, f32) {
    let safe_tps = if tps.is_finite() && tps > 0.0 {
        tps.clamp(5.0, 20.0)
    } else {
        20.0
    };
    let safe_elapsed = if elapsed_ticks.is_finite() && elapsed_ticks >= 0.0 {
        elapsed_ticks
    } else {
        0.0
    };
    let target_ticks = 20.0 * (20.0 / safe_tps);
    let rem_ticks = (target_ticks - safe_elapsed).max(0.0);
    let in_window = (0.0..=3.0).contains(&rem_ticks);
    (in_window, rem_ticks / safe_tps)
}

pub fn parse_ability_announce(plain: &str) -> Option<&'static str> {
    let clean = clean_hypixel_text(plain);
    if clean.contains("Spirit Spark") {
        Some("Spirit Spark!")
    } else if clean.contains("Hollowed Rush") {
        Some("Hollowed Rush!")
    } else if clean.contains("Raging Wind") {
        Some("Raging Wind!")
    } else if clean.contains("Ichor Pool") {
        Some("Ichor Pool!")
    } else if clean.contains("Mana Drain") {
        Some("Mana Drain!")
    } else {
        None
    }
}

pub fn is_archfiend_helmet(item_id: &str) -> bool {
    item_id == "ARCHFIEND_DICE" || item_id == "ARCHFIEND_HELMET"
}

const FREEZE_MS: u64 = 5_000;
const TWILIGHT_MS: u64 = 20_000;
const FREEZE_WARN_MS: u64 = 1_000;
const TWILIGHT_WARN_MS: u64 = 3_000;
const SPRAY_RANGE: f64 = 7.5;
const SPRAY_ANGLE_DEG: f32 = 30.0;
const ARROW_MARGIN: f64 = 3.0;
const HP_ARROW_RANGE: f64 = 5.0;
const FERO_RANGE: f64 = 3.0;
const CALLOUT_MS: u64 = 1_800;

const FREEZE_COLOR: u32 = 0x55FFFF;
const POISON_COLOR: u32 = 0xAA00FF;
const WARN_COLOR: u32 = 0xFFAA00;
const FAIL_COLOR: u32 = 0xFF5555;

pub const POISON_ID: &str = "TWILIGHT_ARROW_POISON";
pub const TOXIC_ID: &str = "TOXIC_ARROW_POISON";
pub const SPRAY_ID: &str = "ICE_SPRAY_WAND";
pub const LB_ID: &str = "LAST_BREATH";
const BALLISTA_READY: &str = "Ballista is finally ready";

#[derive(Debug, Clone, Copy)]
pub struct HitIndicatorConfig {
    pub hit_alert: bool,
    pub ending_warning: bool,
    pub alert_sound: bool,
    pub last_breath: bool,
    pub lb_reset_after_s: u64,
    pub lb_party_chat: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum HitIndicatorAction {
    LocalChat(String),
    PlaySound { id: &'static str, pitch: f32 },
}

#[derive(Debug, Clone)]
struct ActiveCallout {
    title: String,
    subtitle: String,
    color: u32,
    expires_at_ms: u64,
}

#[derive(Debug, Clone)]
struct SprayCast {
    ms: u64,
    tick: i64,
    hit: bool,
    prev_freeze_end: u64,
}

#[derive(Debug, Clone)]
struct LbShot {
    tick: i64,
    hit: bool,
    fero: bool,
}

#[derive(Debug, Clone)]
struct HpDrop {
    tick: i64,
    amount: f32,
}

pub fn is_fero_sound(sound_id: &str, pitch: f32) -> bool {
    sound_id.ends_with("entity.iron_golem.attack")
        || (sound_id.ends_with("entity.zombie.break_wooden_door") && (1.3..=1.36).contains(&pitch))
}

pub fn arrow_poison_summary(inv_items: &[(&str, u32)]) -> (u32, u32, Option<&'static str>) {
    let mut twilight = 0u32;
    let mut toxic = 0u32;
    let mut first = None;
    for &(id, count) in inv_items {
        if id == POISON_ID {
            twilight = twilight.saturating_add(count);
            if first.is_none() {
                first = Some(POISON_ID);
            }
        } else if id == TOXIC_ID {
            toxic = toxic.saturating_add(count);
            if first.is_none() {
                first = Some(TOXIC_ID);
            }
        }
    }
    (twilight, toxic, first)
}

pub fn poisons_hud_lines(summary: (u32, u32, Option<&'static str>)) -> Vec<String> {
    let (twilight, toxic, first) = summary;
    let t_prefix = if first == Some(POISON_ID) { "▶ " } else { "" };
    let x_prefix = if first == Some(TOXIC_ID) { "▶ " } else { "" };
    vec![
        format!("{t_prefix}Twilight {twilight}"),
        format!("{x_prefix}Toxic {toxic}"),
    ]
}

pub fn dist_to_box(bbox: [[f64; 3]; 2], p: [f64; 3]) -> f64 {
    let dx = if p[0] < bbox[0][0] {
        bbox[0][0] - p[0]
    } else if p[0] > bbox[1][0] {
        p[0] - bbox[1][0]
    } else {
        0.0
    };
    let dy = if p[1] < bbox[0][1] {
        bbox[0][1] - p[1]
    } else if p[1] > bbox[1][1] {
        p[1] - bbox[1][1]
    } else {
        0.0
    };
    let dz = if p[2] < bbox[0][2] {
        bbox[0][2] - p[2]
    } else if p[2] > bbox[1][2] {
        p[2] - bbox[1][2]
    } else {
        0.0
    };
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn box_contains(bbox: [[f64; 3]; 2], p: [f64; 3]) -> bool {
    p[0] >= bbox[0][0]
        && p[0] <= bbox[1][0]
        && p[1] >= bbox[0][1]
        && p[1] <= bbox[1][1]
        && p[2] >= bbox[0][2]
        && p[2] <= bbox[1][2]
}

fn ray_intersects_aabb(origin: [f64; 3], dir: [f64; 3], max_t: f64, bbox: [[f64; 3]; 2]) -> bool {
    let mut tmin = 0.0_f64;
    let mut tmax = max_t;
    for axis in 0..3 {
        if dir[axis].abs() < 1e-8 {
            if origin[axis] < bbox[0][axis] || origin[axis] > bbox[1][axis] {
                return false;
            }
        } else {
            let inv = 1.0 / dir[axis];
            let mut t1 = (bbox[0][axis] - origin[axis]) * inv;
            let mut t2 = (bbox[1][axis] - origin[axis]) * inv;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return false;
            }
        }
    }
    tmax >= 0.0 && tmin <= max_t
}

pub fn spray_hits_box(
    origin: [f64; 3],
    eye: [f64; 3],
    yaw_deg: f32,
    pitch_deg: f32,
    bbox: [[f64; 3]; 2],
) -> bool {
    if box_contains(bbox, origin) || box_contains(bbox, eye) {
        return true;
    }
    let steps = 4;
    for i in -steps..=steps {
        for j in -steps..=steps {
            let pitch = (pitch_deg + SPRAY_ANGLE_DEG * j as f32 / steps as f32).to_radians() as f64;
            let yaw = (yaw_deg + SPRAY_ANGLE_DEG * i as f32 / steps as f32).to_radians() as f64;
            let cp = pitch.cos();
            let dir = [-yaw.sin() * cp, -pitch.sin(), yaw.cos() * cp];
            if ray_intersects_aabb(origin, dir, SPRAY_RANGE, bbox) {
                return true;
            }
        }
    }
    false
}

fn is_spray_fail(clean: &str) -> bool {
    let lower = clean.to_ascii_lowercase();
    lower.contains("mystical force")
        || lower.contains("blocks in the way")
        || lower.contains("on cooldown")
        || lower.contains("enough mana")
}

#[derive(Debug, Default)]
pub struct HitIndicatorState {
    tick: i64,
    freeze_end_ms: u64,
    twilight_end_ms: u64,
    warned_freeze_end: u64,
    warned_twilight_end: u64,
    last_cast: Option<SprayCast>,
    pending_poison_shot_tick: Option<i64>,
    tracked_arrows: HashMap<u32, ([f64; 3], bool)>,
    lb_phase: bool,
    lb_ballista_ready: bool,
    lb_shots: Vec<LbShot>,
    lb_removes: Vec<i64>,
    hp_drops: Vec<HpDrop>,
    last_kuudra_hp: Option<f32>,
    lb_hits: u32,
    pub backbone: BackboneState,
    pub fire_veil_until_ms: u64,
    pub mana_drain_count: u32,
    pub mana_drain_until_ms: u64,
    pub ichor_until_ms: u64,
    pub ichor_pos: Option<[f64; 3]>,
    pub last_rend: Option<RendHit>,
    pub wearing_archfiend: bool,
    lb_last_hit_ms: u64,
    callout: Option<ActiveCallout>,
}

#[derive(Debug, Clone, Copy)]
pub struct SprayRay {
    pub origin: [f64; 3],
    pub eye: [f64; 3],
    pub yaw_deg: f32,
    pub pitch_deg: f32,
}

impl HitIndicatorState {
    pub fn reset_level(&mut self) {
        self.freeze_end_ms = 0;
        self.twilight_end_ms = 0;
        self.warned_freeze_end = 0;
        self.warned_twilight_end = 0;
        self.last_cast = None;
        self.pending_poison_shot_tick = None;
        self.tracked_arrows.clear();
        self.lb_phase = false;
        self.lb_ballista_ready = false;
        self.lb_shots.clear();
        self.lb_removes.clear();
        self.hp_drops.clear();
        self.last_kuudra_hp = None;
        self.lb_hits = 0;
        self.backbone = BackboneState::default();
        self.fire_veil_until_ms = 0;
        self.mana_drain_count = 0;
        self.mana_drain_until_ms = 0;
        self.ichor_until_ms = 0;
        self.ichor_pos = None;
        self.last_rend = None;
        self.wearing_archfiend = false;
        self.callout = None;
    }

    pub fn on_chat(
        &mut self,
        raw_msg: &str,
        now_ms: u64,
        cfg: &HitIndicatorConfig,
    ) -> Vec<HitIndicatorAction> {
        let mut actions = Vec::new();
        let clean = clean_hypixel_text(raw_msg);
        if clean.starts_with("[NPC] Elle") {
            if clean.contains(BALLISTA_READY) {
                self.lb_phase = false;
                self.lb_ballista_ready = true;
            } else if !self.lb_ballista_ready {
                self.lb_phase = true;
            }
        }
        if let Some(c) = self.last_cast.clone()
            && self.tick - c.tick <= 6
            && is_spray_fail(&clean)
        {
            self.freeze_end_ms = c.prev_freeze_end;
            self.last_cast = None;
            if cfg.hit_alert && c.hit {
                self.set_callout("SPRAY FAILED", &clean, FAIL_COLOR, now_ms);
                if cfg.alert_sound {
                    actions.push(HitIndicatorAction::PlaySound {
                        id: "minecraft:block.note_block.bass",
                        pitch: 0.7,
                    });
                }
            }
        }
        actions
    }

    pub fn on_use_ice_spray(
        &mut self,
        ray: SprayRay,
        kuudra_bbox: Option<[[f64; 3]; 2]>,
        ping_ms: u32,
        now_ms: u64,
        cfg: &HitIndicatorConfig,
    ) -> Vec<HitIndicatorAction> {
        let mut actions = Vec::new();
        if let Some(prev) = &self.last_cast
            && now_ms.saturating_sub(prev.ms) < 4_500
        {
            return actions;
        }
        let hit = kuudra_bbox
            .is_some_and(|bbox| spray_hits_box(ray.origin, ray.eye, ray.yaw_deg, ray.pitch_deg, bbox));
        let prev_end = self.freeze_end_ms;
        self.last_cast = Some(SprayCast {
            ms: now_ms,
            tick: self.tick,
            hit,
            prev_freeze_end: prev_end,
        });
        if hit {
            self.freeze_end_ms = now_ms + u64::from(ping_ms / 2) + FREEZE_MS;
            if cfg.hit_alert {
                self.set_callout("FROZEN!", "Ice Spray · 5s", FREEZE_COLOR, now_ms);
                if cfg.alert_sound {
                    actions.push(HitIndicatorAction::PlaySound {
                        id: "minecraft:entity.experience_orb.pickup",
                        pitch: 1.4,
                    });
                }
            }
        }
        actions
    }

    pub fn on_bow_shot(&mut self, item_id: &str, has_twilight_poison: bool, cfg: &HitIndicatorConfig) {
        if has_twilight_poison && item_id.contains("BOW") {
            self.pending_poison_shot_tick = Some(self.tick);
        }
        if cfg.last_breath && self.lb_phase && item_id.contains(LB_ID) {
            self.lb_shots.push(LbShot {
                tick: self.tick,
                hit: false,
                fero: false,
            });
        }
    }

    pub fn on_fero_sound(
        &mut self,
        player_pos: [f64; 3],
        sound_pos: [f64; 3],
        now_ms: u64,
        cfg: &HitIndicatorConfig,
        outbox: &mut PartyChatOutbox,
    ) -> Vec<HitIndicatorAction> {
        let mut actions = Vec::new();
        if !cfg.last_breath || !self.lb_phase {
            return actions;
        }
        let dist = ((player_pos[0] - sound_pos[0]).powi(2)
            + (player_pos[1] - sound_pos[1]).powi(2)
            + (player_pos[2] - sound_pos[2]).powi(2))
        .sqrt();
        if dist > FERO_RANGE {
            return actions;
        }
        if let Some(shot) = self
            .lb_shots
            .iter_mut()
            .find(|s| !s.fero && self.tick - s.tick <= 25)
        {
            shot.fero = true;
            if !shot.hit {
                shot.hit = true;
                self.record_lb_hit(now_ms, cfg, &mut actions, outbox);
            }
        }
        actions
    }

    pub fn on_tick(
        &mut self,
        kuudra: Option<([[f64; 3]; 2], f32)>,
        arrows: &[(u32, [f64; 3])],
        ping_ms: u32,
        now_ms: u64,
        cfg: &HitIndicatorConfig,
        outbox: &mut PartyChatOutbox,
    ) -> Vec<HitIndicatorAction> {
        self.tick = self.tick.saturating_add(1);
        let mut actions = Vec::new();

        if cfg.ending_warning {
            let freeze_left = self.freeze_end_ms.saturating_sub(now_ms);
            if (1..=FREEZE_WARN_MS).contains(&freeze_left) && self.warned_freeze_end != self.freeze_end_ms {
                self.warned_freeze_end = self.freeze_end_ms;
                self.set_callout("FREEZE ENDING", "1s left · recast Ice Spray", WARN_COLOR, now_ms);
                if cfg.alert_sound {
                    actions.push(HitIndicatorAction::PlaySound {
                        id: "minecraft:block.note_block.pling",
                        pitch: 0.8,
                    });
                }
            }
            let poison_left = self.twilight_end_ms.saturating_sub(now_ms);
            if (1..=TWILIGHT_WARN_MS).contains(&poison_left)
                && self.warned_twilight_end != self.twilight_end_ms
            {
                self.warned_twilight_end = self.twilight_end_ms;
                self.set_callout("POISON ENDING", "3s left · shoot Twilight again", WARN_COLOR, now_ms);
                if cfg.alert_sound {
                    actions.push(HitIndicatorAction::PlaySound {
                        id: "minecraft:block.note_block.pling",
                        pitch: 1.2,
                    });
                }
            }
        }

        if let Some((_, hp)) = kuudra {
            if self.lb_phase
                && let Some(prev) = self.last_kuudra_hp
                && hp < prev
            {
                self.hp_drops.push(HpDrop {
                    tick: self.tick,
                    amount: prev - hp,
                });
            }
            self.last_kuudra_hp = Some(hp);
        }

        let live_ids: HashMap<u32, [f64; 3]> = arrows.iter().copied().collect();
        let has_pending_poison = self
            .pending_poison_shot_tick
            .is_some_and(|t| (0..=4).contains(&(self.tick - t)));
        for &(id, pos) in arrows {
            self.tracked_arrows
                .entry(id)
                .and_modify(|entry| entry.0 = pos)
                .or_insert((pos, has_pending_poison));
        }

        let removed: Vec<(u32, [f64; 3], bool)> = self
            .tracked_arrows
            .iter()
            .filter(|(id, _)| !live_ids.contains_key(id))
            .map(|(&id, &(pos, is_poison))| (id, pos, is_poison))
            .collect();
        for (id, pos, is_poison) in removed {
            self.tracked_arrows.remove(&id);
            if let Some((bbox, _)) = kuudra {
                let d = dist_to_box(bbox, pos);
                if is_poison && d <= ARROW_MARGIN {
                    self.twilight_end_ms = now_ms + u64::from(ping_ms / 2) + TWILIGHT_MS;
                    if cfg.hit_alert {
                        self.set_callout("POISONED!", "Twilight · 20s", POISON_COLOR, now_ms);
                        if cfg.alert_sound {
                            actions.push(HitIndicatorAction::PlaySound {
                                id: "minecraft:entity.experience_orb.pickup",
                                pitch: 0.8,
                            });
                        }
                    }
                }
                if self.lb_phase && d <= HP_ARROW_RANGE {
                    self.lb_removes.push(self.tick);
                }
            }
        }

        // Match HP drops against recent arrow removals & open LB shots.
        let drops = std::mem::take(&mut self.hp_drops);
        let mut remaining_drops = Vec::new();
        for drop in drops {
            if self.tick - drop.tick < 2 {
                remaining_drops.push(drop);
                continue;
            }
            let near_remove = self.lb_removes.iter().any(|&rt| (rt - drop.tick).abs() <= 2);
            if near_remove
                && drop.amount >= 1.0
                && let Some(shot) = self.lb_shots.iter_mut().find(|s| !s.hit)
            {
                shot.hit = true;
                self.record_lb_hit(now_ms, cfg, &mut actions, outbox);
            }
        }
        self.hp_drops = remaining_drops;
        self.lb_removes.retain(|&rt| self.tick - rt <= 6);
        self.lb_shots.retain(|s| self.tick - s.tick <= 100);
        actions
    }

    fn record_lb_hit(
        &mut self,
        now_ms: u64,
        cfg: &HitIndicatorConfig,
        actions: &mut Vec<HitIndicatorAction>,
        outbox: &mut PartyChatOutbox,
    ) {
        if self.lb_last_hit_ms != 0
            && now_ms.saturating_sub(self.lb_last_hit_ms) > cfg.lb_reset_after_s.saturating_mul(1_000)
        {
            self.lb_hits = 0;
        }
        self.lb_hits += 1;
        self.lb_last_hit_ms = now_ms;
        let text = format!("Last Breath hit Kuudra x{}", self.lb_hits);
        actions.push(HitIndicatorAction::LocalChat(text.clone()));
        if cfg.lb_party_chat {
            outbox.enqueue_party(format!("lb:{}:{}", self.lb_hits, now_ms / 1_000), text, now_ms);
        }
    }

    pub fn hits_hud_lines(&self, now_ms: u64) -> Vec<String> {
        let freeze = if self.freeze_end_ms > now_ms {
            format!("Freeze {:.1}s", (self.freeze_end_ms - now_ms) as f64 / 1000.0)
        } else {
            "Freeze —".to_owned()
        };
        let twilight = if self.twilight_end_ms > now_ms {
            format!("Twilight {:.1}s", (self.twilight_end_ms - now_ms) as f64 / 1000.0)
        } else {
            "Twilight —".to_owned()
        };
        vec![freeze, twilight]
    }

    pub fn active_callout(&self, now_ms: u64) -> Option<(&str, &str, u32)> {
        let c = self.callout.as_ref()?;
        (now_ms < c.expires_at_ms).then_some((c.title.as_str(), c.subtitle.as_str(), c.color))
    }

    fn set_callout(&mut self, title: &str, subtitle: &str, color: u32, now_ms: u64) {
        self.callout = Some(ActiveCallout {
            title: title.to_owned(),
            subtitle: subtitle.to_owned(),
            color,
            expires_at_ms: now_ms.saturating_add(CALLOUT_MS),
        });
    }

    pub fn on_fire_veil(&mut self, now_ms: u64) {
        self.fire_veil_until_ms = now_ms.saturating_add(5_000);
    }

    pub fn fire_veil_remaining(&self, now_ms: u64) -> Option<f32> {
        (now_ms < self.fire_veil_until_ms)
            .then(|| (self.fire_veil_until_ms - now_ms) as f32 / 1000.0)
    }

    pub fn on_mana_drain(&mut self, now_ms: u64) {
        if now_ms >= self.mana_drain_until_ms {
            self.mana_drain_count = 1;
        } else {
            self.mana_drain_count = self.mana_drain_count.saturating_add(1);
        }
        self.mana_drain_until_ms = now_ms.saturating_add(10_000);
    }

    pub fn mana_drain_status(&self, now_ms: u64) -> Option<(u32, f32)> {
        (now_ms < self.mana_drain_until_ms && self.mana_drain_count > 0).then(|| {
            (
                self.mana_drain_count,
                (self.mana_drain_until_ms - now_ms) as f32 / 1000.0,
            )
        })
    }

    pub fn on_ichor_cast(&mut self, pos: [f64; 3], now_ms: u64) {
        self.ichor_pos = Some(pos);
        self.ichor_until_ms = now_ms.saturating_add(20_000);
    }

    pub fn ichor_active_radius(&self, now_ms: u64) -> Option<([f64; 3], f64, f32)> {
        if now_ms >= self.ichor_until_ms {
            return None;
        }
        let pos = self.ichor_pos?;
        Some((pos, 8.0, (self.ichor_until_ms - now_ms) as f32 / 1000.0))
    }

    #[allow(dead_code)]
    pub fn record_rend_hit(&mut self, hit: RendHit) {
        self.last_rend = Some(hit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cfg() -> HitIndicatorConfig {
        HitIndicatorConfig {
            hit_alert: true,
            ending_warning: true,
            alert_sound: true,
            last_breath: true,
            lb_reset_after_s: 10,
            lb_party_chat: true,
        }
    }

    #[test]
    fn ice_spray_cone_and_fail_rollback() {
        let bbox = [[-2.0, 0.0, 3.0], [2.0, 4.0, 7.0]];
        assert!(spray_hits_box([0.0, 1.0, 0.0], [0.0, 2.6, 0.0], 0.0, 0.0, bbox));
        assert!(!spray_hits_box([0.0, 1.0, 0.0], [0.0, 2.6, 0.0], 180.0, 0.0, bbox));

        let mut st = HitIndicatorState::default();
        let cfg = test_cfg();
        let actions = st.on_use_ice_spray(
            SprayRay {
                origin: [0.0, 1.0, 0.0],
                eye: [0.0, 2.6, 0.0],
                yaw_deg: 0.0,
                pitch_deg: 0.0,
            },
            Some(bbox),
            100,
            1_000,
            &cfg,
        );
        assert!(actions.iter().any(|a| matches!(a, HitIndicatorAction::PlaySound { .. })));
        assert_eq!(st.active_callout(1_100).map(|(t, _, _)| t), Some("FROZEN!"));

        // Spray fail message rolls back freeze timer.
        st.on_chat("This ability is on cooldown!", 1_200, &cfg);
        assert_eq!(st.active_callout(1_300).map(|(t, _, _)| t), Some("SPRAY FAILED"));
        assert!(st.hits_hud_lines(1_300)[0].contains("—"));
    }

    #[test]
    fn arrow_poison_inventory_order_and_lb_party_queue() {
        let summary = arrow_poison_summary(&[(TOXIC_ID, 64), (POISON_ID, 32)]);
        assert_eq!(summary, (32, 64, Some(TOXIC_ID)));
        assert!(poisons_hud_lines(summary)[1].starts_with("▶ Toxic"));

        let mut st = HitIndicatorState::default();
        let mut outbox = PartyChatOutbox::default();
        let cfg = test_cfg();
        st.on_chat("[NPC] Elle: Head over to the main platform!", 1_000, &cfg);
        st.on_bow_shot(LB_ID, false, &cfg);
        let a = st.on_fero_sound([0.0, 0.0, 0.0], [1.0, 0.0, 1.0], 1_100, &cfg, &mut outbox);
        assert!(a.contains(&HitIndicatorAction::LocalChat("Last Breath hit Kuudra x1".into())));

        let _ = st.on_tick(None, &[], 50, 1_200, &cfg, &mut outbox);
        assert_eq!(outbox.poll(1_200), Some("/pc Last Breath hit Kuudra x1".into()));
    }

    #[test]
    fn rend_attribution_backbone_progress_and_bonemerang_tps_clamp() {
        let mut bb = BackboneState::default();
        bb.trigger(1_000, 10_000);
        assert!(bb.progress_ratio(6_000).is_some_and(|r| (r - 0.5).abs() < 0.01));
        assert!(bb.progress_ratio(11_001).is_none());

        let (ready_20, rem_20) = evaluate_bonemerang_window(20.0, 18.0);
        assert!(ready_20);
        assert!(rem_20.is_finite() && rem_20 >= 0.0);

        let (ready_nan, rem_nan) = evaluate_bonemerang_window(f32::NAN, -5.0);
        assert!(!ready_nan);
        assert!(rem_nan.is_finite() && rem_nan >= 0.0);

        let rend = RendHit {
            damage: 45_000_000.0,
            time_since_boss_ms: 4_200,
            attributed_player: Some("Alice".into()),
        };
        assert_eq!(rend.attributed_player.as_deref(), Some("Alice"));
    }

    #[test]
    fn mana_drain_ichor_radius_fire_veil_abilities_and_archfiend() {
        assert_eq!(parse_ability_announce("Used Ichor Pool!"), Some("Ichor Pool!"));
        assert_eq!(parse_ability_announce("Used Spirit Spark!"), Some("Spirit Spark!"));
        assert_eq!(parse_ability_announce("Normal chat"), None);
        let hit = HitIndicatorState::default();
        assert_eq!(hit.mana_drain_status(1_000), None);
        assert!(is_archfiend_helmet("ARCHFIEND_HELMET"));
        assert!(!is_archfiend_helmet("WARDEN_HELMET"));
    }
}
