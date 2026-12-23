//! Translated from pi-web components/QuoteSelectionPopover.tsx (numeric layout).

pub const QUOTE_POPOVER_RADIUS: f32 = 6.0;
pub const QUOTE_POPOVER_PADDING: f32 = 3.0;
pub const QUOTE_POPOVER_OPEN_PADDING: f32 = 12.0;
pub const QUOTE_POPOVER_OPEN_WIDTH: f32 = 420.0;
pub const QUOTE_BUTTON_HEIGHT: f32 = 35.0;
pub const QUOTE_BUTTON_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quote_matches_source() {
        assert_eq!(QUOTE_BUTTON_HEIGHT, 35.0);
    }
}
