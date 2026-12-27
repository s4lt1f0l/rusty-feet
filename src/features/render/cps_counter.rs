//! #3 CPS Counter — pure-Rust rolling 1 s left/right click tracker.

use std::collections::VecDeque;

const WINDOW_MS: u64 = 1_000;

#[derive(Debug, Default)]
pub struct ClickTracker {
    clicks: VecDeque<u64>,
    max: usize,
    bucket_start: u64,
    bucket_count: u64,
    active_seconds: u64,
    active_clicks: u64,
}

impl ClickTracker {
    pub fn record(&mut self, now_ms: u64) {
        self.clicks.push_back(now_ms);
        self.prune(now_ms);
        if self.clicks.len() > self.max {
            self.max = self.clicks.len();
        }
        if now_ms.saturating_sub(self.bucket_start) >= WINDOW_MS {
            self.flush_bucket();
            self.bucket_start = now_ms;
        }
        self.bucket_count += 1;
    }

    fn prune(&mut self, now_ms: u64) {
        while let Some(&front) = self.clicks.front() {
            if now_ms.saturating_sub(front) >= WINDOW_MS {
                self.clicks.pop_front();
            } else {
                break;
            }
        }
    }

    fn flush_bucket(&mut self) {
        if self.bucket_count > 0 {
            self.active_seconds += 1;
            self.active_clicks += self.bucket_count;
        }
        self.bucket_count = 0;
    }

    pub fn current(&mut self, now_ms: u64) -> usize {
        self.prune(now_ms);
        self.clicks.len()
    }

    pub fn max(&self) -> usize {
        self.max
    }

    pub fn average(&mut self, now_ms: u64) -> f64 {
        if self.bucket_count > 0 && now_ms.saturating_sub(self.bucket_start) >= WINDOW_MS {
            self.flush_bucket();
        }
        if self.active_seconds == 0 {
            0.0
        } else {
            self.active_clicks as f64 / self.active_seconds as f64
        }
    }

    pub fn reset(&mut self) {
        self.clicks.clear();
        self.max = 0;
        self.bucket_start = 0;
        self.bucket_count = 0;
        self.active_seconds = 0;
        self.active_clicks = 0;
    }
}

#[derive(Debug, Default)]
pub struct CpsState {
    pub left: ClickTracker,
    pub right: ClickTracker,
}

impl CpsState {
    pub fn on_mouse_click(&mut self, button: i32, now_ms: u64) {
        match button {
            0 => self.left.record(now_ms),
            1 => self.right.record(now_ms),
            _ => {}
        }
    }

    pub fn hud_lines(&mut self, now_ms: u64, show_max: bool, show_average: bool) -> Vec<String> {
        let mut lines = Vec::with_capacity(3);
        lines.push(format!(
            "CPS: {} | {}",
            self.left.current(now_ms),
            self.right.current(now_ms)
        ));
        if show_max {
            lines.push(format!("Max: {} | {}", self.left.max(), self.right.max()));
        }
        if show_average {
            lines.push(format!(
                "Avg: {:.1} | {:.1}",
                self.left.average(now_ms),
                self.right.average(now_ms)
            ));
        }
        lines
    }

    pub fn reset(&mut self) {
        self.left.reset();
        self.right.reset();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_rolling_cps_max_average_and_reset() {
        let mut cps = CpsState::default();
        cps.on_mouse_click(0, 1_000);
        cps.on_mouse_click(0, 1_200);
        cps.on_mouse_click(0, 1_400);
        cps.on_mouse_click(1, 1_100);
        assert_eq!(cps.left.current(1_500), 3);
        assert_eq!(cps.right.current(1_500), 1);
        assert_eq!(cps.left.max(), 3);

        // Next active second: 1 click.
        cps.on_mouse_click(0, 2_500);
        assert_eq!(cps.left.current(2_500), 1);
        assert!((cps.left.average(3_600) - 2.0).abs() < 1e-6);

        cps.reset();
        assert_eq!(cps.left.current(4_000), 0);
        assert_eq!(cps.left.max(), 0);
        assert_eq!(cps.left.average(4_000), 0.0);
    }
}
