//! Translated from pi-web components/ExpandableBlock.tsx (numeric layout).

pub const EXPANDABLE_RADIUS: f32 = 8.0;
pub const EXPANDABLE_HEADER_GAP: f32 = 4.0;
pub const EXPANDABLE_HEADER_PADDING_Y: f32 = 5.0;
pub const EXPANDABLE_HEADER_PADDING_X: f32 = 9.0;
pub const EXPANDABLE_FONT_SIZE: f32 = 13.0;
pub const EXPANDABLE_ICON_SIZE: f32 = 11.0;
pub const EXPANDABLE_BODY_MAX_HEIGHT: f32 = 320.0;
pub const EXPANDABLE_BODY_PADDING_Y: f32 = 7.0;
pub const EXPANDABLE_BODY_PADDING_X: f32 = 10.0;
pub const EXPANDABLE_DETAILS_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expandable_matches_source() {
        assert_eq!(EXPANDABLE_BODY_MAX_HEIGHT, 320.0);
    }
}
