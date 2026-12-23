//! Translated from pi-web components/ChatMinimap.tsx (numeric layout).

pub const MINIMAP_WIDTH: f32 = 36.0;
pub const MAX_NODE_GAP: f32 = 50.0;
pub const MINIMAP_PADDING: f32 = 12.0;
pub const MINIMAP_BOTTOM_PADDING: f32 = 36.0 + MINIMAP_PADDING;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chat_minimap_matches_source() {
        assert_eq!(MINIMAP_WIDTH, 36.0);
    }
}
