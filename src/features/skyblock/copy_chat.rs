use std::collections::VecDeque;

pub const MAX_CHAT_HISTORY: usize = 500;
const BANNER_DURATION_MS: u64 = 1_500;
const BANNER_MAX_CHARS: usize = 48;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatLineRecord {
    pub plain: String,
    pub formatted: String,
    pub wrapped_lines: usize,
}

#[derive(Debug, Default)]
pub struct CopyChatState {
    pub messages: VecDeque<ChatLineRecord>,
    pub scroll_lines: usize,
    pub copied_banner_until_ms: u64,
    pub copied_preview: String,
    pub cancel_next_release: bool,
}

pub fn chat_width_px(width_opt: f32) -> i32 {
    (width_opt.clamp(0.0, 1.0) * 280.0 + 40.0).floor() as i32
}

pub fn chat_line_height(line_spacing: f32) -> f32 {
    (9.0 * (line_spacing.clamp(0.0, 1.0) + 1.0)).round().max(1.0)
}

pub fn chat_visible_lines(height_focused: f32, line_spacing: f32) -> usize {
    let height_px = (height_focused.clamp(0.0, 1.0) * 160.0 + 20.0).floor();
    (height_px / chat_line_height(line_spacing)).floor().max(1.0) as usize
}

fn truncate_preview(text: &str) -> String {
    let single_line: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
        .collect();
    let count = single_line.chars().count();
    if count <= BANNER_MAX_CHARS {
        return single_line;
    }
    let mut out: String = single_line.chars().take(BANNER_MAX_CHARS - 3).collect();
    out.push_str("...");
    out
}

impl CopyChatState {
    pub fn push_message(&mut self, plain: String, formatted: String, wrapped_lines: usize) {
        if self.messages.len() >= MAX_CHAT_HISTORY {
            self.messages.pop_front();
        }
        self.messages.push_back(ChatLineRecord {
            plain,
            formatted,
            wrapped_lines: wrapped_lines.max(1),
        });
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.scroll_lines = 0;
        self.cancel_next_release = false;
    }

    pub fn reset_scroll(&mut self) {
        self.scroll_lines = 0;
    }

    pub fn total_wrapped_lines(&self) -> usize {
        self.messages.iter().map(|m| m.wrapped_lines.max(1)).sum()
    }

    pub fn on_scroll(&mut self, delta_y: f64, visible_lines: usize) {
        if !delta_y.is_finite() || delta_y == 0.0 {
            return;
        }
        let max_scroll = self.total_wrapped_lines().saturating_sub(visible_lines.max(1));
        let steps = delta_y.round() as isize;
        let step = if steps == 0 {
            if delta_y > 0.0 { 1 } else { -1 }
        } else {
            steps
        };
        if step > 0 {
            self.scroll_lines = self.scroll_lines.saturating_add(step as usize).min(max_scroll);
        } else {
            self.scroll_lines = self
                .scroll_lines
                .saturating_sub(step.unsigned_abs())
                .min(max_scroll);
        }
    }

    pub fn hit_test(
        &self,
        mouse: [f32; 2],
        screen_h: f32,
        scale: f32,
        width_opt: f32,
        height_focused: f32,
        line_spacing: f32,
    ) -> Option<&ChatLineRecord> {
        let s = scale.clamp(0.01, 2.0);
        let chat_w = chat_width_px(width_opt) as f32;
        let line_h = chat_line_height(line_spacing);
        let visible = chat_visible_lines(height_focused, line_spacing);
        let chat_x = mouse[0] / s - 4.0;
        let chat_y = (screen_h - 40.0 - mouse[1]) / s;
        if chat_x < -4.0 || chat_x > chat_w + 4.0 || chat_y < 0.0 {
            return None;
        }
        let vis_row = (chat_y / line_h).floor() as usize;
        if vis_row >= visible {
            return None;
        }
        let target = vis_row.checked_add(self.scroll_lines)?;
        let mut cursor = 0usize;
        for record in self.messages.iter().rev() {
            let span = record.wrapped_lines.max(1);
            if target < cursor + span {
                return Some(record);
            }
            cursor += span;
        }
        None
    }

    pub fn record_copied(&mut self, text: &str, now_ms: u64) {
        self.copied_preview = truncate_preview(text);
        self.copied_banner_until_ms = now_ms.saturating_add(BANNER_DURATION_MS);
    }

    pub fn active_banner(&self, now_ms: u64) -> Option<&str> {
        if now_ms < self.copied_banner_until_ms && !self.copied_preview.is_empty() {
            Some(self.copied_preview.as_str())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geometry_matches_vanilla_formulas() {
        assert_eq!(chat_width_px(0.0), 40);
        assert_eq!(chat_width_px(1.0), 320);
        assert_eq!(chat_width_px(0.5), 180);
        assert!((chat_line_height(0.0) - 9.0).abs() < 1e-5);
        assert!((chat_line_height(1.0) - 18.0).abs() < 1e-5);
        assert_eq!(chat_visible_lines(1.0, 0.0), 20);
        assert_eq!(chat_visible_lines(0.0, 0.0), 2);
    }

    #[test]
    fn hit_test_handles_wrapped_lines_and_scroll() {
        let mut st = CopyChatState::default();
        st.push_message("first".into(), "§a first".into(), 1);
        st.push_message("wrapped".into(), "§b wrapped".into(), 2);
        st.push_message("latest".into(), "§c latest".into(), 1);

        let sh = 300.0;
        assert_eq!(
            st.hit_test([20.0, sh - 44.0], sh, 1.0, 1.0, 1.0, 0.0)
                .map(|m| m.plain.as_str()),
            Some("latest")
        );
        assert_eq!(
            st.hit_test([20.0, sh - 40.0 - 12.0], sh, 1.0, 1.0, 1.0, 0.0)
                .map(|m| m.plain.as_str()),
            Some("wrapped")
        );
        assert_eq!(
            st.hit_test([20.0, sh - 40.0 - 22.0], sh, 1.0, 1.0, 1.0, 0.0)
                .map(|m| m.plain.as_str()),
            Some("wrapped")
        );
        assert_eq!(
            st.hit_test([20.0, sh - 40.0 - 30.0], sh, 1.0, 1.0, 1.0, 0.0)
                .map(|m| m.plain.as_str()),
            Some("first")
        );
        assert!(
            st.hit_test([20.0, sh - 40.0 - 50.0], sh, 1.0, 1.0, 1.0, 0.0)
                .is_none()
        );
        assert!(
            st.hit_test([350.0, sh - 44.0], sh, 1.0, 1.0, 1.0, 0.0)
                .is_none()
        );

        st.on_scroll(5.0, 2);
        assert_eq!(st.scroll_lines, 2);
        assert_eq!(
            st.hit_test([20.0, sh - 44.0], sh, 1.0, 1.0, 1.0, 0.0)
                .map(|m| m.plain.as_str()),
            Some("wrapped")
        );
        st.on_scroll(-10.0, 2);
        assert_eq!(st.scroll_lines, 0);
    }

    #[test]
    fn clear_cap_and_banner_work() {
        let mut st = CopyChatState::default();
        for i in 0..520 {
            st.push_message(format!("m{i}"), format!("m{i}"), 1);
        }
        assert_eq!(st.messages.len(), MAX_CHAT_HISTORY);
        assert_eq!(st.messages.front().map(|m| m.plain.as_str()), Some("m20"));

        st.record_copied("a".repeat(80).as_str(), 100);
        assert_eq!(st.active_banner(1_599).map(str::len), Some(BANNER_MAX_CHARS));
        assert!(st.active_banner(1_600).is_none());

        st.scroll_lines = 5;
        st.clear();
        assert!(st.messages.is_empty());
        assert_eq!(st.scroll_lines, 0);
    }
}
