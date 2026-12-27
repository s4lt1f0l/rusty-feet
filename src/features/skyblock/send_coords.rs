//! #4 Send Coords — explicit keybind sending looked-at block coordinates.

const COOLDOWN_MS: u64 = 1_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendChatChannel {
    Party,
    All,
    Guild,
}

impl SendChatChannel {
    pub fn from_choice(choice: usize) -> Self {
        match choice {
            1 => Self::All,
            2 => Self::Guild,
            _ => Self::Party,
        }
    }

    pub const fn command(self) -> &'static str {
        match self {
            Self::Party => "pc",
            Self::All => "ac",
            Self::Guild => "gc",
        }
    }
}

#[derive(Debug, Default)]
pub struct SendCoordsState {
    last_sent_ms: u64,
}

impl SendCoordsState {
    pub fn on_cooldown(&self, now_ms: u64) -> bool {
        self.last_sent_ms != 0 && now_ms.saturating_sub(self.last_sent_ms) < COOLDOWN_MS
    }

    pub fn try_build_command(
        &mut self,
        channel: SendChatChannel,
        block_pos: [i32; 3],
        now_ms: u64,
    ) -> Option<String> {
        if self.on_cooldown(now_ms) {
            return None;
        }
        self.last_sent_ms = now_ms;
        Some(format!(
            "/{} x: {}, y: {}, z: {}",
            channel.command(),
            block_pos[0],
            block_pos[1],
            block_pos[2]
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_commands_for_all_channels_and_enforces_cooldown() {
        let mut st = SendCoordsState::default();
        assert_eq!(
            st.try_build_command(SendChatChannel::Party, [10, 64, -20], 1_000),
            Some("/pc x: 10, y: 64, z: -20".into())
        );
        assert_eq!(
            st.try_build_command(SendChatChannel::All, [1, 2, 3], 1_500),
            None
        );
        assert_eq!(
            st.try_build_command(SendChatChannel::All, [1, 2, 3], 2_000),
            Some("/ac x: 1, y: 2, z: 3".into())
        );
        assert_eq!(
            st.try_build_command(SendChatChannel::Guild, [0, 0, 0], 3_500),
            Some("/gc x: 0, y: 0, z: 0".into())
        );
    }
}
