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

/// `padding: gutter ? "7px 36px 7px 12px" : "7px 12px"`.
pub fn selector_row_padding(gutter: bool) -> (f32, f32, f32, f32) {
    if gutter {
        (SELECTOR_ROW_PADDING_Y, SELECTOR_ROW_GUTTER_RIGHT, SELECTOR_ROW_PADDING_Y, SELECTOR_ROW_PADDING_X)
    } else {
        (SELECTOR_ROW_PADDING_Y, SELECTOR_ROW_PADDING_X, SELECTOR_ROW_PADDING_Y, SELECTOR_ROW_PADDING_X)
    }
}

/// `fontWeight: active ? 600 : 400`.
pub fn selector_row_weight(active: bool) -> u32 {
    if active { 600 } else { 400 }
}

/// `color: active ? "var(--text)" : "var(--text-muted)"`.
pub fn selector_row_color(active: bool) -> &'static str {
    if active { "var(--text)" } else { "var(--text-muted)" }
}

/// The default marker's icon is 10 px; the save button's star is 12 px.
pub const SELECTOR_ROW_DEFAULT_STAR_SIZE: f32 = 10.0;
pub const SELECTOR_ROW_SAVE_STAR_SIZE: f32 = 12.0;
/// The action sits 6 px from the row's right edge.
pub const SELECTOR_ROW_ACTION_RIGHT: f32 = 6.0;
#[cfg(test)]
mod selector_row_extra_tests {
    use super::*;
    #[test]
    fn selector_rules_match_source() {
        assert!(selector_show_save(true,false,false,false,true));
        assert!(!selector_show_save(true,true,true,false,false));
        assert_eq!(selector_row_background(false,true),"var(--bg-hover)");
        assert_eq!(selector_row_padding(true), (7.0, 36.0, 7.0, 12.0));
        assert_eq!(selector_row_padding(false), (7.0, 12.0, 7.0, 12.0));
        assert_eq!(selector_row_weight(true), 600);
        assert_eq!(selector_row_weight(false), 400);
        assert_eq!(selector_row_color(true), "var(--text)");
        assert_eq!(SELECTOR_ROW_DEFAULT_STAR_SIZE, 10.0);
        assert_eq!(SELECTOR_ROW_SAVE_STAR_SIZE, 12.0);
    }
}
