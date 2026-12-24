//! Translated from pi-web components/SelectorRow.tsx (row core).
//!
//! A selector menu row styled like a session-list row: the whole row selects and
//! highlights on hover. With `star`, the right gutter holds the default marker:
//! a small static star on the default row, and on every other row a "save as
//! default" button that floats in on hover or keyboard focus. Touch screens have
//! no hover, so there the button stays visible.

/// The component's name.
pub const SELECTOR_ROW_COMPONENT: &str = "SelectorRow";

/// The star's filled and outlined sizes.
pub const SELECTOR_STAR_FILLED_SIZE: f64 = 10.0;
pub const SELECTOR_STAR_OUTLINE_SIZE: f64 = 12.0;
pub const SELECTOR_STAR_STROKE_WIDTH: f64 = 2.0;

/// The star's points, as the polygon's attribute.
pub const SELECTOR_STAR_POINTS: &str =
    "12 2.5 14.9 8.6 21.5 9.4 16.6 13.9 17.9 20.5 12 17.2 6.1 20.5 7.4 13.9 2.5 9.4 9.1 8.6";

/// The check mark drawn in the gutter of the active row.
pub const SELECTOR_CHECK_POINTS: &str = "1.5 5 4 7.5 8.5 2.5";
pub const SELECTOR_CHECK_SIZE: f64 = 10.0;

/// `canSave = Boolean(star && !star.isDefault)`.
pub fn selector_row_can_save(has_star: bool, is_default: bool) -> bool {
    has_star && !is_default
}

/// `showSave = canSave && (hovered || focused || isMobile)`.
pub fn selector_row_show_save(can_save: bool, hovered: bool, focused: bool, is_mobile: bool) -> bool {
    can_save && (hovered || focused || is_mobile)
}

/// `tabIndex={showSave ? 0 : -1}`.
pub fn selector_row_tab_index(show_save: bool) -> i32 {
    if show_save {
        0
    } else {
        -1
    }
}

/// `opacity: showSave ? 1 : 0`, `pointerEvents: showSave ? "auto" : "none"`.
pub fn selector_row_save_opacity(show_save: bool) -> f64 {
    if show_save {
        1.0
    } else {
        0.0
    }
}

pub fn selector_row_save_pointer_events(show_save: bool) -> &'static str {
    if show_save {
        "auto"
    } else {
        "none"
    }
}

/// The row's background: the selected colour on the active row, the hover
/// colour while hovered, transparent otherwise.
pub fn selector_row_background(active: bool, hovered: bool) -> &'static str {
    if active {
        "var(--bg-selected)"
    } else if hovered {
        "var(--bg-hover)"
    } else {
        "transparent"
    }
}

/// The button's padding: `gutter ? "7px 36px 7px 12px" : "7px 12px"` — room for
/// the star so it never covers the row's text.
pub fn selector_row_padding(gutter: bool) -> &'static str {
    if gutter {
        "7px 36px 7px 12px"
    } else {
        "7px 12px"
    }
}

/// `color: active ? "var(--text)" : "var(--text-muted)"`,
/// `fontWeight: active ? 600 : 400`.
pub fn selector_row_color(active: bool) -> &'static str {
    if active {
        "var(--text)"
    } else {
        "var(--text-muted)"
    }
}

pub fn selector_row_weight(active: bool) -> u32 {
    if active {
        600
    } else {
        400
    }
}

/// The gutter `Boolean(star)` — a menu with stars passes the gutter to every
/// row so they line up.
pub fn selector_row_default_gutter(has_star: bool) -> bool {
    has_star
}

/// `onBlur`: focus leaves only when the new target is outside the row.
pub fn selector_row_blur_clears_focus(target_inside: bool) -> bool {
    !target_inside
}

/// The save button's resting and hover style values.
pub const SELECTOR_SAVE_BACKGROUND: &str = "var(--bg-hover)";
pub const SELECTOR_SAVE_BORDER: &str = "1px solid var(--border)";
pub const SELECTOR_SAVE_RADIUS: u32 = 6;
pub const SELECTOR_SAVE_COLOR: &str = "var(--text-muted)";
pub const SELECTOR_SAVE_HOVER_BACKGROUND: &str = "var(--bg-selected)";
pub const SELECTOR_SAVE_HOVER_COLOR: &str = "var(--accent)";
pub const SELECTOR_SAVE_HOVER_BORDER: &str = "rgba(37,99,235,0.35)";

/// The save button's box.
pub const SELECTOR_SAVE_SIZE: f64 = 24.0;
pub const SELECTOR_SAVE_OFFSET: f64 = 6.0;

/// The button's font size and gap.
pub const SELECTOR_ROW_FONT_SIZE: u32 = 12;
pub const SELECTOR_ROW_GAP: u32 = 8;

/// The wrapper's class.
pub const SELECTOR_ROW_CLASS: &str = "hover-fade";

// TODO(untranslated): the JSX tree, `useState`, `useIsMobile` and the SVG
// elements — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn selector_row_matches_source() {
        assert_eq!(SELECTOR_ROW_COMPONENT, "SelectorRow");
    }
    #[test]
    fn save_button_visibility() {
        assert!(!selector_row_can_save(false, false));
        assert!(!selector_row_can_save(true, true));
        assert!(selector_row_can_save(true, false));
        assert!(selector_row_show_save(true, true, false, false));
        assert!(selector_row_show_save(true, false, true, false));
        // A touch screen has no hover, so the button stays visible.
        assert!(selector_row_show_save(true, false, false, true));
        assert!(!selector_row_show_save(false, true, true, true));
        assert_eq!(selector_row_tab_index(true), 0);
        assert_eq!(selector_row_tab_index(false), -1);
        assert_eq!(selector_row_save_opacity(true), 1.0);
        assert_eq!(selector_row_save_opacity(false), 0.0);
        assert_eq!(selector_row_save_pointer_events(true), "auto");
        assert_eq!(selector_row_save_pointer_events(false), "none");
    }
    #[test]
    fn row_styling() {
        assert_eq!(selector_row_background(true, true), "var(--bg-selected)");
        assert_eq!(selector_row_background(false, true), "var(--bg-hover)");
        assert_eq!(selector_row_background(false, false), "transparent");
        assert_eq!(selector_row_padding(true), "7px 36px 7px 12px");
        assert_eq!(selector_row_padding(false), "7px 12px");
        assert_eq!(selector_row_color(true), "var(--text)");
        assert_eq!(selector_row_color(false), "var(--text-muted)");
        assert_eq!(selector_row_weight(true), 600);
        assert_eq!(selector_row_weight(false), 400);
        assert!(selector_row_default_gutter(true));
        assert!(!selector_row_default_gutter(false));
        assert!(selector_row_blur_clears_focus(true));
        assert!(!selector_row_blur_clears_focus(false));
    }
    #[test]
    fn geometry_and_styles() {
        assert_eq!(SELECTOR_STAR_FILLED_SIZE, 10.0);
        assert_eq!(SELECTOR_STAR_OUTLINE_SIZE, 12.0);
        assert_eq!(SELECTOR_CHECK_SIZE, 10.0);
        assert_eq!(SELECTOR_SAVE_SIZE, 24.0);
        assert_eq!(SELECTOR_SAVE_OFFSET, 6.0);
        assert_eq!(SELECTOR_SAVE_RADIUS, 6);
        assert_eq!(SELECTOR_ROW_FONT_SIZE, 12);
        assert_eq!(SELECTOR_ROW_GAP, 8);
        assert_eq!(SELECTOR_ROW_CLASS, "hover-fade");
        assert_eq!(SELECTOR_SAVE_HOVER_BORDER, "rgba(37,99,235,0.35)");
        assert!(SELECTOR_STAR_POINTS.starts_with("12 2.5"));
    }
}
