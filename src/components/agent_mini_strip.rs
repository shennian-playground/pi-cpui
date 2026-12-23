//! Translated from pi-web components/AgentMiniStrip.tsx (numeric layout).

pub const AGENT_MINI_STRIP_HEIGHT: f32 = 34.0;
pub const AGENT_MINI_STRIP_GAP: f32 = 6.0;
pub const AGENT_MINI_STRIP_PADDING_X: f32 = 8.0;
pub const AGENT_MINI_CHIP_HEIGHT: f32 = 24.0;
pub const AGENT_MINI_CHIP_RADIUS: f32 = 12.0;
pub const AGENT_MINI_CHIP_FONT_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_mini_matches_source() {
        assert_eq!(AGENT_MINI_STRIP_HEIGHT, 34.0);
    }
}
