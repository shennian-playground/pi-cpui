//! Translated from pi-web components/SelectorRow.tsx (numeric layout).

pub const SELECTOR_ROW_GAP: f32 = 8.0;
pub const SELECTOR_ROW_PADDING_Y: f32 = 7.0;
pub const SELECTOR_ROW_PADDING_X: f32 = 12.0;
pub const SELECTOR_ROW_GUTTER_RIGHT: f32 = 36.0;
pub const SELECTOR_ROW_FONT_SIZE: f32 = 12.0;
pub const SELECTOR_ROW_CHECK_SIZE: f32 = 10.0;
pub const SELECTOR_ROW_ACTION_SIZE: f32 = 24.0;
pub const SELECTOR_ROW_ACTION_RADIUS: f32 = 6.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selector_matches_source() {
        assert_eq!(SELECTOR_ROW_FONT_SIZE, 12.0);
    }
}
