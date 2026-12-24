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

pub fn entry_label_justify(align:EntryLabelAlign)->&'static str{
    match align { EntryLabelAlign::End=>"flex-end", EntryLabelAlign::Start=>"flex-start" }
}
pub const ENTRY_LABEL_ICON_PATH: &str = "M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z";
pub const ENTRY_LABEL_BORDER: &str = "1px solid color-mix(in srgb, var(--accent) 45%, transparent)";
pub const ENTRY_LABEL_BACKGROUND: &str = "color-mix(in srgb, var(--accent) 10%, transparent)";
pub const ENTRY_LABEL_TITLE_KEY: &str = "chat.entryLabel";
#[cfg(test)]
mod entry_label_extra_tests {
    use super::*;
    #[test]
    fn justify_matches_align() {
        assert_eq!(entry_label_justify(EntryLabelAlign::End),"flex-end");
        assert_eq!(entry_label_justify(EntryLabelAlign::Start),"flex-start");
    }
}
