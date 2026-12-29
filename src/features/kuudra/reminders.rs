use crate::core::text::clean_hypixel_text;
use crate::features::kuudra::state::KuudraPhase;

const SUPPLY_START: &str = "Head over to the main platform";
const BUILD_START: &str = "Great work collecting my supplies";
const BALLISTA_READY: &str = "The Ballista is finally ready";
const POD_DESTROYED: &str = "destroyed one of Kuudra's pods!";
const PRE_BUILD_MS: u64 = 6_200;
const HOLLOW_CALLOUT_MS: u64 = 3_000;
const EATEN_TICKS: i32 = 9;
const EATEN_IDLE: i32 = -10;
const KUUDRA_MAX_HP: f32 = 100_000.0;
const STOMACH_X: f64 = -161.0;
const STOMACH_Z: f64 = -186.0;
const STOMACH_Y_MAX: f64 = 55.0;
const STOMACH_RADIUS_SQ: f64 = 1_600.0;
const PILE_Y: f64 = 78.4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pre {
    Triangle,
    X,
    Equals,
    Slash,
}

impl Pre {
    pub const ALL: &'static [Self] = &[Self::Triangle, Self::X, Self::Equals, Self::Slash];

    pub const fn center_radius(self) -> ([f64; 3], f64) {
        match self {
            Self::Triangle => ([-67.5, 77.0, -122.5], 15.0),
            Self::X => ([-142.5, 77.0, -151.0], 30.0),
            Self::Equals => ([-65.5, 76.0, -87.5], 15.0),
            Self::Slash => ([-113.5, 77.0, -68.5], 15.0),
        }
    }

    pub const fn own_pile(self) -> Pile {
        match self {
            Self::Triangle => Pile::Triangle,
            Self::X => Pile::X,
            Self::Equals => Pile::Equals,
            Self::Slash => Pile::Slash,
        }
    }

    pub const fn start_build_spot(self) -> BuildSpot {
        match self {
            Self::Equals => BuildSpot::Slash,
            Self::Triangle => BuildSpot::Shop,
            Self::Slash => BuildSpot::Equals,
            Self::X => BuildSpot::X,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pile {
    X,
    XCannon,
    Square,
    Slash,
    Equals,
    Triangle,
    Shop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum BuildSpot {
    Shop,
    Triangle,
    Equals,
    Slash,
    XCannon,
    X,
}

impl BuildSpot {
    pub const fn pos(self) -> [f64; 3] {
        match self {
            Self::Shop => [-98.0, PILE_Y, -112.928],
            Self::Triangle => [-94.0, PILE_Y, -106.0],
            Self::Equals => [-106.0, PILE_Y, -99.072],
            Self::Slash => [-98.0, PILE_Y, -99.072],
            Self::XCannon => [-110.0, PILE_Y, -106.0],
            Self::X => [-106.0, PILE_Y, -112.928],
        }
    }
}

const NO_PRE_ALIASES: &[(&str, Pile)] = &[
    ("x cannon", Pile::XCannon),
    ("xcannon", Pile::XCannon),
    ("triangle", Pile::Triangle),
    ("equals", Pile::Equals),
    ("square", Pile::Square),
    ("slash", Pile::Slash),
    ("shop", Pile::Shop),
    ("tri", Pile::Triangle),
    ("eq", Pile::Equals),
    ("xc", Pile::XCannon),
    ("x", Pile::X),
];

pub fn parse_missing_pile(text: &str) -> Option<Pile> {
    let mut normalized = String::with_capacity(text.len());
    let mut prev_space = true;
    for ch in clean_hypixel_text(text).chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            normalized.push(lower);
            prev_space = false;
        } else if !prev_space {
            normalized.push(' ');
            prev_space = true;
        }
    }
    let norm = normalized.trim();
    for prefix in ["no ", "missing "] {
        let mut search = norm;
        while let Some(idx) = search.find(prefix) {
            let before_ok = idx == 0 || search.as_bytes()[idx - 1] == b' ';
            let after = &search[idx + prefix.len()..];
            if before_ok {
                for &(alias, pile) in NO_PRE_ALIASES {
                    if let Some(tail) = after.strip_prefix(alias)
                        && (tail.is_empty() || tail.starts_with(' '))
                    {
                        return Some(pile);
                    }
                }
            }
            search = after;
        }
    }
    None
}

pub const fn second_supply_destination(pre: Pre, missing: Pile) -> &'static str {
    match pre {
        Pre::X => match missing {
            Pile::X => "SHOP",
            Pile::XCannon => "SQUARE",
            _ => "X CANNON",
        },
        Pre::Slash => match missing {
            Pile::Slash => "SHOP",
            Pile::Square => "X CANNON",
            _ => "SQUARE",
        },
        Pre::Equals => match missing {
            Pile::Equals | Pile::Square | Pile::XCannon => "SHOP",
            _ => "SQUARE",
        },
        Pre::Triangle => match missing {
            Pile::Triangle | Pile::Square | Pile::XCannon => "SHOP",
            Pile::X | Pile::Shop => "X CANNON",
            _ => "SQUARE",
        },
    }
}

pub const fn safespot_coords(dest: &str) -> Option<(&'static str, [f64; 3])> {
    if dest.len() == 4 && dest.as_bytes()[0] == b'S' {
        Some(("Shop Safe", [-87.5, 78.0, -127.5]))
    } else if dest.len() == 8 && dest.as_bytes()[0] == b'X' {
        Some(("X Cannon", [-129.5, 78.0, -114.5]))
    } else if dest.len() == 6 && dest.as_bytes()[0] == b'S' {
        Some(("Square", [-139.5, 78.0, -90.5]))
    } else {
        None
    }
}

pub fn is_in_stomach(pos: [f64; 3]) -> bool {
    if pos[1] >= STOMACH_Y_MAX {
        return false;
    }
    let dx = pos[0] - STOMACH_X;
    let dz = pos[2] - STOMACH_Z;
    dx * dx + dz * dz <= STOMACH_RADIUS_SQ
}

pub fn format_stomach_hp(hp: f32) -> String {
    let clamped = hp.clamp(0.0, KUUDRA_MAX_HP);
    let pct = clamped / KUUDRA_MAX_HP * 100.0;
    let whole = clamped.round() as u32;
    let formatted = format_with_commas(whole);
    format!("❤ {formatted} ({pct:.1}%)")
}

fn format_with_commas(n: u32) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + 2);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

fn is_supplies_done(clean: &str) -> bool {
    clean.contains("recovered") && clean.contains("(6/6)")
}

#[derive(Debug, Default)]
pub struct KuudraRemindersState {
    reminded_this_run: bool,
    callout_until_ms: u64,
    in_supplies: bool,
    pre: Option<Pre>,
    missing: Option<Pile>,
    called_piles: Vec<Pile>,
    dispatched: Option<Pile>,
    target: Option<(&'static str, [f64; 3])>,
    target_since_ms: u64,
    mount_until_ms: u64,
    build_pre: Option<Pre>,
    pre_build_until_ms: u64,
    can_be_eaten: bool,
    eaten_ticks: i32,
    had_blindness: bool,
}

impl KuudraRemindersState {
    pub fn reset_level(&mut self) {
        self.reminded_this_run = false;
        self.callout_until_ms = 0;
        self.reset_supplies();
        self.build_pre = None;
        self.pre_build_until_ms = 0;
        self.can_be_eaten = false;
        self.eaten_ticks = EATEN_IDLE;
        self.had_blindness = false;
    }

    fn reset_supplies(&mut self) {
        self.in_supplies = false;
        self.pre = None;
        self.missing = None;
        self.dispatched = None;
        self.target = None;
        self.called_piles.clear();
    }

    #[allow(clippy::too_many_arguments)]
    pub fn on_chat(
        &mut self,
        raw_msg: &str,
        self_name: Option<&str>,
        in_kuudra: bool,
        now_ms: u64,
        hollow_pieces: usize,
        hollow_enabled: bool,
        second_supply_enabled: bool,
    ) -> bool {
        let msg = clean_hypixel_text(raw_msg);
        if msg.starts_with("[NPC] Elle") && msg.contains(BALLISTA_READY) {
            self.can_be_eaten = in_kuudra;
        } else if !msg.starts_with("Party >") && msg.ends_with(POD_DESTROYED) {
            self.can_be_eaten = false;
        }

        if !in_kuudra {
            return false;
        }

        if let Some(rest) = msg.strip_prefix("Party > ")
            && let Some((sender_raw, body)) = rest.split_once(": ")
        {
            if !self.in_supplies {
                return false;
            }
            let sender = sender_raw.split_whitespace().last().unwrap_or(sender_raw);
            if let Some(after_iq) = body.strip_prefix("[IQ] ")
                && let Some((spot, _)) = after_iq.split_once(" x: ")
                && self.called_piles.is_empty()
                && self_name.is_some_and(|me| sender.eq_ignore_ascii_case(me))
            {
                let upper = spot.to_ascii_uppercase();
                self.set_target(&upper, now_ms, second_supply_enabled);
            } else if let Some(pile) = parse_missing_pile(body) {
                self.missing = Some(pile);
                if !self.called_piles.contains(&pile) {
                    self.called_piles.push(pile);
                }
            }
            return false;
        }

        if is_supplies_done(&msg) {
            self.build_pre = self.pre;
            self.pre_build_until_ms = now_ms.saturating_add(PRE_BUILD_MS);
            return self.remind_hollow(now_ms, hollow_pieces, hollow_enabled);
        }

        if !msg.starts_with("[NPC] Elle") {
            return false;
        }
        if msg.contains(SUPPLY_START) {
            self.reset_supplies();
            self.in_supplies = true;
            return false;
        }
        if msg.contains(BUILD_START) {
            self.reset_supplies();
            return self.remind_hollow(now_ms, hollow_pieces, hollow_enabled);
        }
        false
    }

    fn remind_hollow(&mut self, now_ms: u64, hollow_pieces: usize, enabled: bool) -> bool {
        if !enabled || self.reminded_this_run {
            return false;
        }
        self.reminded_this_run = true;
        if hollow_pieces >= 4 {
            return false;
        }
        self.callout_until_ms = now_ms.saturating_add(HOLLOW_CALLOUT_MS);
        true
    }

    fn set_target(&mut self, dest: &str, now_ms: u64, enabled: bool) {
        if !enabled {
            return;
        }
        if let Some(spot) = safespot_coords(dest) {
            self.target = Some(spot);
            self.target_since_ms = now_ms;
        }
    }

    pub fn sync_external_missing_pile(
        &mut self,
        pre: Option<Pre>,
        pile: Pile,
        now_ms: u64,
        second_supply_enabled: bool,
    ) {
        if self.pre.is_none() {
            self.pre = pre;
        }
        if !self.called_piles.contains(&pile) {
            self.called_piles.push(pile);
        }
        self.missing = Some(pile);
        if let Some(p) = self.pre {
            let own = p.own_pile();
            let miss = if self.called_piles.contains(&own) {
                own
            } else {
                pile
            };
            if Some(miss) != self.dispatched {
                self.dispatched = Some(miss);
                let dest = second_supply_destination(p, miss);
                self.set_target(dest, now_ms, second_supply_enabled);
            }
        }
    }

    pub fn on_tick(
        &mut self,
        player_pos: [f64; 3],
        has_blindness: bool,
        now_ms: u64,
        arrive_dist: f64,
        line_duration_s: f64,
        second_supply_enabled: bool,
    ) {
        if self.eaten_ticks > EATEN_IDLE {
            self.eaten_ticks -= 1;
        }
        if self.can_be_eaten && self.eaten_ticks <= EATEN_IDLE && has_blindness && !self.had_blindness {
            self.eaten_ticks = EATEN_TICKS;
        }
        self.had_blindness = has_blindness;

        if self.in_supplies {
            if self.pre.is_none() {
                self.pre = Pre::ALL.iter().copied().find(|p| {
                    let (c, r) = p.center_radius();
                    let dx = player_pos[0] - c[0];
                    let dy = player_pos[1] - c[1];
                    let dz = player_pos[2] - c[2];
                    dx * dx + dy * dy + dz * dz < r * r
                });
            }
            if let Some(p) = self.pre {
                let own = p.own_pile();
                let miss = if self.called_piles.contains(&own) {
                    Some(own)
                } else {
                    self.missing
                };
                if let Some(m) = miss
                    && Some(m) != self.dispatched
                {
                    self.dispatched = Some(m);
                    let dest = second_supply_destination(p, m);
                    self.set_target(dest, now_ms, second_supply_enabled);
                }
            }
        }

        if let Some((_, pos)) = self.target {
            let dist = ((player_pos[0] - pos[0]).powi(2) + (player_pos[2] - pos[2]).powi(2)).sqrt();
            if dist <= arrive_dist
                || now_ms.saturating_sub(self.target_since_ms) > (line_duration_s * 1_000.0) as u64
            {
                self.target = None;
            }
        }
    }

    pub fn active_callout(&self, now_ms: u64) -> Option<(&'static str, &'static str, u32)> {
        (now_ms < self.callout_until_ms).then_some(("SWAP TO HOLLOW!", "", 0xFFAA00))
    }

    pub fn eaten_hud_text(&self) -> Option<String> {
        if self.eaten_ticks <= EATEN_IDLE {
            return None;
        }
        let val = if self.eaten_ticks <= 0 {
            "NOW".to_owned()
        } else {
            self.eaten_ticks.to_string()
        };
        Some(format!("Eaten In ✈ {val}"))
    }

    pub fn active_build_spot(&self, now_ms: u64) -> Option<[f64; 3]> {
        if now_ms >= self.pre_build_until_ms {
            return None;
        }
        Some(self.build_pre?.start_build_spot().pos())
    }

    pub fn active_supply_target(&self) -> Option<(&'static str, [f64; 3])> {
        self.target
    }

    #[allow(dead_code)]
    pub fn arm_mount_timer(&mut self, now_ms: u64, duration_ms: u64) {
        self.mount_until_ms = now_ms.saturating_add(duration_ms);
    }

    pub fn mount_timer_remaining(&self, now_ms: u64) -> Option<f32> {
        (now_ms < self.mount_until_ms).then(|| (self.mount_until_ms - now_ms) as f32 / 1000.0)
    }

    #[allow(dead_code)]
    pub fn stun_reminder_active(&self, phase: KuudraPhase, build_pct: f32) -> bool {
        phase == KuudraPhase::Stun || (phase == KuudraPhase::Build && build_pct >= 90.0)
    }

    pub fn fast_dps_warning(&self, phase: KuudraPhase, kuudra_hp_pct: f32) -> bool {
        matches!(phase, KuudraPhase::Dps | KuudraPhase::BossP4)
            && kuudra_hp_pct.is_finite()
            && (25.0..=45.0).contains(&kuudra_hp_pct)
    }
}

pub fn is_tuxedo_chestplate(item_id: &str) -> bool {
    matches!(
        item_id,
        "CHEAP_TUXEDO_CHESTPLATE" | "FANCY_TUXEDO_CHESTPLATE" | "ELEGANT_TUXEDO_CHESTPLATE"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_missing_piles_and_maps_destinations() {
        assert_eq!(parse_missing_pile("No Equals!"), Some(Pile::Equals));
        assert_eq!(parse_missing_pile("missing xc"), Some(Pile::XCannon));
        assert_eq!(parse_missing_pile("no tri"), Some(Pile::Triangle));
        assert_eq!(parse_missing_pile("hello world"), None);

        assert_eq!(second_supply_destination(Pre::X, Pile::X), "SHOP");
        assert_eq!(second_supply_destination(Pre::X, Pile::XCannon), "SQUARE");
        assert_eq!(second_supply_destination(Pre::Equals, Pile::Square), "SHOP");
        assert_eq!(second_supply_destination(Pre::Triangle, Pile::Shop), "X CANNON");
    }

    #[test]
    fn hollow_swap_eaten_timer_and_stomach_hp() {
        let mut st = KuudraRemindersState::default();
        assert!(!st.on_chat("Player recovered a supply! (6/6)", Some("Me"), true, 1_000, 4, true, true));
        assert!(st.active_callout(1_100).is_none());

        st.reset_level();
        assert!(st.on_chat("Player recovered a supply! (6/6)", Some("Me"), true, 1_000, 2, true, true));
        assert!(st.active_callout(1_100).is_some());

        st.on_chat("[NPC] Elle: The Ballista is finally ready!", Some("Me"), true, 2_000, 4, true, true);
        st.on_tick([0.0, 75.0, 0.0], true, 2_050, 3.0, 60.0, true);
        assert_eq!(st.eaten_hud_text(), Some("Eaten In ✈ 9".into()));

        assert!(is_in_stomach([-161.0, 49.0, -186.0]));
        assert!(!is_in_stomach([-100.0, 78.0, -100.0]));
        assert_eq!(format_stomach_hp(75_000.0), "❤ 75,000 (75.0%)");
    }

    #[test]
    fn stun_reminder_mount_timer_fast_dps_and_tux_warning() {
        let mut st = KuudraRemindersState::default();
        assert!(!st.stun_reminder_active(KuudraPhase::Build, 50.0));
        assert!(st.stun_reminder_active(KuudraPhase::Build, 95.0));
        assert!(st.stun_reminder_active(KuudraPhase::Stun, 100.0));

        st.arm_mount_timer(1_000, 5_000);
        assert!(st.mount_timer_remaining(3_000).is_some_and(|r| (r - 3.0).abs() < 0.05));
        assert!(st.mount_timer_remaining(6_001).is_none());

        assert!(st.fast_dps_warning(KuudraPhase::Dps, 35.0));
        assert!(!st.fast_dps_warning(KuudraPhase::Idle, 35.0));
        assert!(!st.fast_dps_warning(KuudraPhase::Dps, 80.0));

        assert!(is_tuxedo_chestplate("ELEGANT_TUXEDO_CHESTPLATE"));
        assert!(!is_tuxedo_chestplate("TERROR_CHESTPLATE"));
    }
}
