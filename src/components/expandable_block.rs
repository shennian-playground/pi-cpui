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

pub fn expandable_click_toggles(clicked_link_or_button:bool)->bool{ !clicked_link_or_button }
pub fn expandable_toggle(expanded:bool)->bool{ !expanded }
pub fn expandable_title_key(expanded:bool)->&'static str{
    if expanded {"i18n.collapse"} else {"i18n.expand"}
}
pub fn expandable_icon_rotation_degrees(expanded:bool)->f32{
    if expanded {90.0} else {0.0}
}
#[cfg(test)]
mod expandable_block_extra_tests {
    use super::*;
    #[test]
    fn expandable_rules_match_source() {
        assert!(expandable_click_toggles(false));
        assert!(!expandable_click_toggles(true));
        assert_eq!(expandable_title_key(true),"i18n.collapse");
        assert_eq!(expandable_icon_rotation_degrees(true),90.0);
    }
}
