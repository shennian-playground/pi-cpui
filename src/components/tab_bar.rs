//! Translated from pi-web components/TabBar.tsx (numeric layout).

pub const TAB_GAP: f32 = 6.0;
pub const TAB_PADDING_LEFT: f32 = 12.0;
pub const TAB_PADDING_RIGHT: f32 = 6.0;
pub const TAB_FONT_SIZE: f32 = 12.0;
pub const TAB_ICON_SIZE: f32 = 13.0;
pub const TAB_CLOSE_SIZE: f32 = 24.0;
pub const TAB_CLOSE_RADIUS: f32 = 4.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabbar_matches_source() {
        assert_eq!(TAB_FONT_SIZE, 12.0);
    }
}
