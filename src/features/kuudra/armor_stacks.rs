//! #9 Armor Stacks — Hydra Strike (Terror) and Spirit (Hollow) fast stack tracking.

use crate::core::text::clean_hypixel_text;

pub const HYDRA_SYMBOL: char = '\u{2051}'; // ⁑
pub const SPIRIT_SYMBOL: char = '\u{26B6}'; // ⚶
const HYDRA_COOLDOWN: u64 = 4;
const LOSS_TICKS: u64 = 80;
const BAR_GRACE: u64 = 20;
const DEFAULT_HYDRA_MAX: u32 = 10;
const DEFAULT_SPIRIT_MAX: u32 = 40;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ArmorPieceSummary {
    pub terror_count: usize,
    pub terror_max: u32,
    pub hollow_count: usize,
    pub hollow_max: u32,
}

pub fn parse_max_stacks_from_lore(lore: &[String]) -> Option<u32> {
    for raw in lore {
        let cleaned = clean_hypixel_text(raw);
        let Some(rest) = cleaned.split("Max ").nth(1) else {
            continue;
        };
        let Some((num_str, tail)) = rest.split_once(' ') else {
            continue;
        };
        if tail.starts_with("Stacks")
            && let Ok(n) = num_str.parse::<u32>()
            && n > 0
        {
            return Some(n);
        }
    }
    None
}

pub fn parse_stack_from_bar(clean_bar: &str, symbol: char) -> u32 {
    let mut digits = String::new();
    for ch in clean_bar.chars() {
        if ch == symbol {
            if !digits.is_empty()
                && let Ok(n) = digits.parse::<u32>()
            {
                return n;
            }
            digits.clear();
        } else if ch.is_ascii_digit() {
            digits.push(ch);
        } else {
            digits.clear();
        }
    }
    0
}

#[derive(Debug, Clone)]
struct StackTracker {
    symbol: char,
    default_max: u32,
    is_spirit: bool,
    count: u32,
    last_gain: i64,
    last_predicted: i64,
    timer_start: i64,
    last_bar: u32,
}

impl StackTracker {
    fn new(symbol: char, default_max: u32, is_spirit: bool) -> Self {
        Self {
            symbol,
            default_max,
            is_spirit,
            count: 0,
            last_gain: -(LOSS_TICKS as i64),
            last_predicted: -(BAR_GRACE as i64),
            timer_start: 0,
            last_bar: 0,
        }
    }

    fn reset(&mut self) {
        self.count = 0;
        self.last_bar = 0;
        self.last_gain = -(LOSS_TICKS as i64);
        self.last_predicted = -(BAR_GRACE as i64);
        self.timer_start = 0;
    }

    fn hit(&mut self, tick: i64, active: bool) {
        if !active || tick - self.last_gain < HYDRA_COOLDOWN as i64 {
            return;
        }
        self.last_gain = tick;
        self.timer_start = tick;
        if self.count >= self.default_max {
            return;
        }
        self.count += 1;
        self.last_predicted = tick;
    }

    fn decay_tick(&mut self, tick: i64, max_stacks: u32) {
        if self.count == 0 || tick - self.timer_start < LOSS_TICKS as i64 {
            return;
        }
        if self.is_spirit && self.count >= max_stacks {
            return;
        }
        self.count -= 1;
        self.timer_start = tick;
        self.last_predicted = tick;
    }

    fn sync_bar(&mut self, tick: i64, clean_bar: &str) {
        let shown = parse_stack_from_bar(clean_bar, self.symbol);
        let rose = shown > self.last_bar;
        self.last_bar = shown;
        if tick - self.last_predicted < BAR_GRACE as i64 && !(rose && shown > self.count) {
            return;
        }
        if shown == self.count {
            return;
        }
        self.count = shown;
        self.timer_start = tick;
    }
}

#[derive(Debug, Clone)]
pub struct ArmorStacksState {
    tick: i64,
    hydra: StackTracker,
    spirit: StackTracker,
}

impl Default for ArmorStacksState {
    fn default() -> Self {
        Self {
            tick: 0,
            hydra: StackTracker::new(HYDRA_SYMBOL, DEFAULT_HYDRA_MAX, false),
            spirit: StackTracker::new(SPIRIT_SYMBOL, DEFAULT_SPIRIT_MAX, true),
        }
    }
}

impl ArmorStacksState {
    pub fn reset(&mut self) {
        self.hydra.reset();
        self.spirit.reset();
    }

    pub fn on_tick(&mut self, armor: &ArmorPieceSummary) {
        self.tick = self.tick.saturating_add(1);
        let t_max = if armor.terror_max > 0 {
            armor.terror_max
        } else {
            DEFAULT_HYDRA_MAX
        };
        let h_max = if armor.hollow_max > 0 {
            armor.hollow_max
        } else {
            DEFAULT_SPIRIT_MAX
        };
        self.hydra.decay_tick(self.tick, t_max);
        self.spirit.decay_tick(self.tick, h_max);
    }

    pub fn on_arrow_hit(&mut self, armor: &ArmorPieceSummary) {
        self.hydra.hit(self.tick, armor.terror_count >= 2);
    }

    pub fn on_action_bar(&mut self, raw_bar: &str) {
        let clean = clean_hypixel_text(raw_bar);
        if !clean.contains('❤') && !clean.contains(HYDRA_SYMBOL) && !clean.contains(SPIRIT_SYMBOL) {
            return;
        }
        self.hydra.sync_bar(self.tick, &clean);
        self.spirit.sync_bar(self.tick, &clean);
    }

    pub fn hud_lines(&self, armor: &ArmorPieceSummary) -> Vec<(String, bool)> {
        let mut out = Vec::new();
        if self.hydra.count > 0 && armor.terror_count >= 2 {
            let max = if armor.terror_max > 0 {
                armor.terror_max
            } else {
                DEFAULT_HYDRA_MAX
            };
            out.push((format!("{}{HYDRA_SYMBOL}", self.hydra.count), self.hydra.count >= max));
        }
        if self.spirit.count > 0 && armor.hollow_count >= 2 {
            let max = if armor.hollow_max > 0 {
                armor.hollow_max
            } else {
                DEFAULT_SPIRIT_MAX
            };
            out.push((format!("{}{SPIRIT_SYMBOL}", self.spirit.count), self.spirit.count >= max));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lore_max_and_action_bar_stacks() {
        assert_eq!(
            parse_max_stacks_from_lore(&["§7Bonus: §aMax 40 Stacks".into()]),
            Some(40)
        );
        assert_eq!(
            parse_stack_from_bar("1000/1000❤   §6§l10⁑   35⚶", HYDRA_SYMBOL),
            10
        );
        assert_eq!(
            parse_stack_from_bar("1000/1000❤   10⁑   35⚶", SPIRIT_SYMBOL),
            35
        );
        assert_eq!(parse_stack_from_bar("no stacks here", HYDRA_SYMBOL), 0);
    }

    #[test]
    fn hydra_cooldown_decay_bar_grace_and_spirit_max_hold() {
        let mut st = ArmorStacksState::default();
        let armor = ArmorPieceSummary {
            terror_count: 2,
            terror_max: 10,
            hollow_count: 2,
            hollow_max: 20,
        };

        st.on_arrow_hit(&armor);
        assert_eq!(st.hud_lines(&armor), vec![(format!("1{HYDRA_SYMBOL}"), false)]);
        // Cooldown blocks immediate second hit.
        st.on_arrow_hit(&armor);
        assert_eq!(st.hud_lines(&armor), vec![(format!("1{HYDRA_SYMBOL}"), false)]);

        // Bar lag of 0 ignored within 20-tick grace.
        st.on_action_bar("1000/1000❤");
        assert_eq!(st.hud_lines(&armor), vec![(format!("1{HYDRA_SYMBOL}"), false)]);

        // Bar rise above predicted accepted immediately.
        st.on_action_bar("1000/1000❤ 5⁑ 20⚶");
        assert_eq!(
            st.hud_lines(&armor),
            vec![
                (format!("5{HYDRA_SYMBOL}"), false),
                (format!("20{SPIRIT_SYMBOL}"), true),
            ]
        );

        // After 80 ticks Hydra decays by 1; Spirit holds at max (20).
        for _ in 0..80 {
            st.on_tick(&armor);
        }
        assert_eq!(
            st.hud_lines(&armor),
            vec![
                (format!("4{HYDRA_SYMBOL}"), false),
                (format!("20{SPIRIT_SYMBOL}"), true),
            ]
        );
    }
}
