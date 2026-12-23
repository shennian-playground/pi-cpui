//! Translated from pi-web components/EntryLabel.tsx (numeric layout).

pub const ENTRY_LABEL_GAP: f32 = 4.0;
pub const ENTRY_LABEL_MARGIN_BOTTOM: f32 = 4.0;
pub const ENTRY_LABEL_ICON_GAP: f32 = 5.0;
pub const ENTRY_LABEL_PADDING_X: f32 = 8.0;
pub const ENTRY_LABEL_PADDING_Y: f32 = 1.0;
pub const ENTRY_LABEL_RADIUS: f32 = 999.0;
pub const ENTRY_LABEL_FONT_SIZE: f32 = 11.0;
pub const ENTRY_LABEL_LINE_HEIGHT: f32 = 1.6;
pub const ENTRY_LABEL_ICON_SIZE: f32 = 11.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryLabelAlign {
    Start,
    End,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn entry_label_matches_source() {
        assert_eq!(ENTRY_LABEL_RADIUS, 999.0);
        assert_eq!(ENTRY_LABEL_ICON_SIZE, 11.0);
    }
}
