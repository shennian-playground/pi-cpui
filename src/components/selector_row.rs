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

pub fn selector_show_save(has_star:bool,is_default:bool,hovered:bool,focused:bool,is_mobile:bool)->bool{
    has_star && !is_default && (hovered || focused || is_mobile)
}
pub fn selector_row_background(active:bool,hovered:bool)->&'static str{
    if active { "var(--bg-selected)" } else if hovered { "var(--bg-hover)" } else { "transparent" }
}
#[cfg(test)]
mod selector_row_extra_tests {
    use super::*;
    #[test]
    fn selector_rules_match_source() {
        assert!(selector_show_save(true,false,false,false,true));
        assert!(!selector_show_save(true,true,true,false,false));
        assert_eq!(selector_row_background(false,true),"var(--bg-hover)");
    }
}
