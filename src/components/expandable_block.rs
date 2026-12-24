//! Translated from pi-web components/ExpandableBlock.tsx: the click that
//! toggles (except on a link or button the title brings), the toggle itself,
//! the arrow's rotation and its two keys, the two style objects, and the
//! collapsed/expanded layout.
//!
//! TODO(untranslated): the `<div>`/`<button>`/`<svg>` bodies and `useState` —
//! the decisions and numbers they render are below; the elements need a
//! renderer.
//!
//! A block a user message carries that the user did not type out: a quoted
//! session (`SessionReferenceBlock`) or an invoked skill's text. One line by
//! default — a label, a title, details after it — expanding to the body, which
//! scrolls inside its own cap. pi's TUI shows a skill the same way: a
//! `[skill] name` line that expands to the skill.

pub const MODULE: &str = "components/ExpandableBlock.tsx";
pub const EXPANDABLE_BLOCK_COMPONENT: &str = "ExpandableBlock";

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
pub const EXPANDABLE_BODY_LINE_HEIGHT: f32 = 1.55;
pub const EXPANDABLE_LABEL_ICON_GAP: f32 = 5.0;

/// The block's frame and the body's top rule, both a blue tint.
pub const EXPANDABLE_BORDER: &str = "1px solid rgba(59,130,246,0.22)";
pub const EXPANDABLE_BODY_BORDER_TOP: &str = "1px solid rgba(59,130,246,0.18)";
pub const EXPANDABLE_BACKGROUND: &str = "color-mix(in srgb, var(--bg) 45%, var(--user-bg))";

/// The arrow: a `polyline` in a 24-box, rotating a quarter turn when expanded.
pub const EXPANDABLE_ARROW_POINTS: &str = "9 6 15 12 9 18";
pub const EXPANDABLE_ARROW_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const EXPANDABLE_ARROW_STROKE: f32 = 2.0;
/// `transition: transform 0.15s`.
pub const EXPANDABLE_ARROW_TRANSITION_MS: u64 = 150;

/// A click on the header toggles, unless it landed on a link or a button the
/// title brings.
pub fn expandable_click_toggles(clicked_link_or_button: bool) -> bool {
    !clicked_link_or_button
}

pub fn expandable_toggle(expanded: bool) -> bool {
    !expanded
}

pub fn expandable_title_key(expanded: bool) -> &'static str {
    if expanded {
        "i18n.collapse"
    } else {
        "i18n.expand"
    }
}

pub fn expandable_icon_rotation_degrees(expanded: bool) -> f32 {
    if expanded {
        90.0
    } else {
        0.0
    }
}

/// `transform: expanded ? "rotate(90deg)" : "none"`.
pub fn expandable_icon_transform(expanded: bool) -> String {
    if expanded {
        "rotate(90deg)".to_string()
    } else {
        "none".to_string()
    }
}

/// The title's text on one line, cut with an ellipsis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpandableTitleStyle {
    pub min_width: f32,
    pub overflow: &'static str,
    pub text_overflow: &'static str,
    pub white_space: &'static str,
    pub font_size: f32,
}

pub const EXPANDABLE_TITLE_STYLE: ExpandableTitleStyle = ExpandableTitleStyle {
    min_width: 0.0,
    overflow: "hidden",
    text_overflow: "ellipsis",
    white_space: "nowrap",
    font_size: EXPANDABLE_FONT_SIZE,
};

/// Counts and notes after the title.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpandableDetailsStyle {
    pub flex_shrink: f32,
    pub color: &'static str,
    pub font_size: f32,
}

pub const EXPANDABLE_DETAILS_STYLE: ExpandableDetailsStyle = ExpandableDetailsStyle {
    flex_shrink: 0.0,
    color: "var(--text-dim)",
    font_size: EXPANDABLE_DETAILS_FONT_SIZE,
};

/// What the block draws at one expanded state.
#[derive(Clone, Debug, PartialEq)]
pub struct ExpandableBlockView {
    pub expanded: bool,
    /// The button's title: `i18n.collapse` / `i18n.expand`.
    pub title_key: &'static str,
    pub aria_expanded: bool,
    pub arrow_transform: String,
    /// The body is rendered only while expanded.
    pub body_visible: bool,
}

pub fn expandable_block_view(expanded: bool) -> ExpandableBlockView {
    ExpandableBlockView {
        expanded,
        title_key: expandable_title_key(expanded),
        aria_expanded: expanded,
        arrow_transform: expandable_icon_transform(expanded),
        body_visible: expanded,
    }
}

/// The block's own state: a plain toggle.
pub fn expandable_block_toggle(expanded: bool, clicked_link_or_button: bool) -> bool {
    if expandable_click_toggles(clicked_link_or_button) {
        expandable_toggle(expanded)
    } else {
        expanded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_numbers_match_source() {
        assert_eq!(EXPANDABLE_BLOCK_COMPONENT, "ExpandableBlock");
        assert_eq!(EXPANDABLE_RADIUS, 8.0);
        assert_eq!(EXPANDABLE_HEADER_GAP, 4.0);
        assert_eq!(EXPANDABLE_HEADER_PADDING_Y, 5.0);
        assert_eq!(EXPANDABLE_HEADER_PADDING_X, 9.0);
        assert_eq!(EXPANDABLE_FONT_SIZE, 13.0);
        assert_eq!(EXPANDABLE_ICON_SIZE, 11.0);
        assert_eq!(EXPANDABLE_BODY_MAX_HEIGHT, 320.0);
        assert_eq!(EXPANDABLE_BODY_PADDING_Y, 7.0);
        assert_eq!(EXPANDABLE_BODY_PADDING_X, 10.0);
        assert_eq!(EXPANDABLE_DETAILS_FONT_SIZE, 12.0);
        assert_eq!(EXPANDABLE_BODY_LINE_HEIGHT, 1.55);
        assert_eq!(EXPANDABLE_LABEL_ICON_GAP, 5.0);
        assert_eq!(EXPANDABLE_ARROW_TRANSITION_MS, 150);
    }

    #[test]
    fn a_click_on_a_link_or_button_does_not_toggle() {
        assert!(expandable_click_toggles(false));
        assert!(!expandable_click_toggles(true));
        assert!(expandable_block_toggle(false, false));
        assert!(!expandable_block_toggle(true, false));
        // A link click leaves the state alone, expanded or not.
        assert!(!expandable_block_toggle(false, true));
        assert!(expandable_block_toggle(true, true));
    }

    #[test]
    fn the_arrow_turns_a_quarter() {
        assert_eq!(expandable_icon_rotation_degrees(true), 90.0);
        assert_eq!(expandable_icon_rotation_degrees(false), 0.0);
        assert_eq!(expandable_icon_transform(true), "rotate(90deg)");
        assert_eq!(expandable_icon_transform(false), "none");
    }

    #[test]
    fn the_titles_are_the_i18n_pair() {
        assert_eq!(expandable_title_key(true), "i18n.collapse");
        assert_eq!(expandable_title_key(false), "i18n.expand");
        assert!(crate::lib::lib_i18n_messages_en::message(expandable_title_key(true)).is_some());
        assert!(crate::lib::lib_i18n_messages_en::message(expandable_title_key(false)).is_some());
    }

    #[test]
    fn the_view_follows_the_state() {
        let collapsed = expandable_block_view(false);
        assert!(!collapsed.expanded);
        assert!(!collapsed.aria_expanded);
        assert!(!collapsed.body_visible);
        assert_eq!(collapsed.title_key, "i18n.expand");
        let expanded = expandable_block_view(true);
        assert!(expanded.body_visible);
        assert_eq!(expanded.title_key, "i18n.collapse");
        assert_eq!(expanded.arrow_transform, "rotate(90deg)");
    }

    #[test]
    fn the_styles_match_source() {
        assert_eq!(EXPANDABLE_TITLE_STYLE.min_width, 0.0);
        assert_eq!(EXPANDABLE_TITLE_STYLE.overflow, "hidden");
        assert_eq!(EXPANDABLE_TITLE_STYLE.text_overflow, "ellipsis");
        assert_eq!(EXPANDABLE_TITLE_STYLE.white_space, "nowrap");
        assert_eq!(EXPANDABLE_TITLE_STYLE.font_size, 13.0);
        assert_eq!(EXPANDABLE_DETAILS_STYLE.flex_shrink, 0.0);
        assert_eq!(EXPANDABLE_DETAILS_STYLE.color, "var(--text-dim)");
        assert_eq!(EXPANDABLE_DETAILS_STYLE.font_size, 12.0);
    }

    #[test]
    fn the_frame_and_rule_are_blue_tints() {
        assert_eq!(EXPANDABLE_BORDER, "1px solid rgba(59,130,246,0.22)");
        assert_eq!(
            EXPANDABLE_BODY_BORDER_TOP,
            "1px solid rgba(59,130,246,0.18)"
        );
        assert_eq!(EXPANDABLE_ARROW_POINTS, "9 6 15 12 9 18");
    }
}
