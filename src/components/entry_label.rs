//! Translated from pi-web components/EntryLabel.tsx: `EntryLabelIcon` and
//! `EntryLabelMark`'s layout, the pill's border and background, and the title
//! the mark gives each label.
//!
//! TODO(untranslated): the `<svg>` and `<span>` bodies (a renderer's job).

pub const MODULE: &str = "components/EntryLabel.tsx";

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

pub fn entry_label_justify(align: EntryLabelAlign) -> &'static str {
    match align {
        EntryLabelAlign::End => "flex-end",
        EntryLabelAlign::Start => "flex-start",
    }
}

/// The icon's bookmark outline.
pub const ENTRY_LABEL_ICON_PATH: &str = "M19 21l-7-5-7 5V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2z";
pub const ENTRY_LABEL_ICON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const ENTRY_LABEL_ICON_STROKE: f32 = 2.0;
/// The icon svg's props: currentColor in both, round joins and caps, hidden
/// from assistive tech, and it never shrinks in the pill's flex row.
pub const ENTRY_LABEL_ICON_FILL: &str = "currentColor";
pub const ENTRY_LABEL_ICON_STROKE_COLOR: &str = "currentColor";
pub const ENTRY_LABEL_ICON_LINE_CAP: &str = "round";
pub const ENTRY_LABEL_ICON_LINE_JOIN: &str = "round";
pub const ENTRY_LABEL_ICON_ARIA_HIDDEN: bool = true;
pub const ENTRY_LABEL_ICON_FLEX_SHRINK: f32 = 0.0;
/// The mark's container and pill layout values.
pub const ENTRY_LABEL_DATA_ATTRIBUTE: &str = "data-entry-label";
pub const ENTRY_LABEL_DISPLAY: &str = "flex";
pub const ENTRY_LABEL_FLEX_WRAP: &str = "wrap";
pub const ENTRY_LABEL_MIN_WIDTH: f32 = 0.0;
pub const ENTRY_LABEL_PILL_DISPLAY: &str = "inline-flex";
pub const ENTRY_LABEL_PILL_ALIGN_ITEMS: &str = "center";
pub const ENTRY_LABEL_PILL_MAX_WIDTH: &str = "100%";
pub const ENTRY_LABEL_PILL_PADDING: &str = "1px 8px";
pub const ENTRY_LABEL_BORDER: &str = "1px solid color-mix(in srgb, var(--accent) 45%, transparent)";
pub const ENTRY_LABEL_BACKGROUND: &str = "color-mix(in srgb, var(--accent) 10%, transparent)";
pub const ENTRY_LABEL_COLOR: &str = "var(--accent)";
pub const ENTRY_LABEL_TITLE_KEY: &str = "chat.entryLabel";
/// The mark's container: a wrapping flex row with a 4px gap.
pub const ENTRY_LABEL_WRAP: bool = true;
pub const ENTRY_LABEL_ALIGN_BY_END: bool = true;

/// The mark's container style: `display: flex`, `flexWrap: wrap`, `gap: 4`,
/// the justify from `align`, `margin: 0 0 4px`, `minWidth: 0`.
pub fn entry_label_container_justify(align: EntryLabelAlign) -> &'static str {
    entry_label_justify(align)
}

/// One pill: its title (`chat.entryLabel` with the label) and its font size,
/// which grows with the chat's own offset.
pub fn entry_label_title(t: &dyn Fn(&str, &[(&str, &str)]) -> String, label: &str) -> String {
    t(ENTRY_LABEL_TITLE_KEY, &[("label", label)])
}

/// `calc(11px + var(--chat-font-size-offset, 0px))`: the pill's font size.
pub fn entry_label_font_size_css() -> String {
    format!(
        "calc({}px + var(--chat-font-size-offset, 0px))",
        ENTRY_LABEL_FONT_SIZE
    )
}

/// The label's inner span: clipped, one line, with an ellipsis.
pub const ENTRY_LABEL_LABEL_OVERFLOW: &str = "hidden";
pub const ENTRY_LABEL_LABEL_TEXT_OVERFLOW: &str = "ellipsis";
pub const ENTRY_LABEL_LABEL_WHITE_SPACE: &str = "nowrap";
pub const ENTRY_LABEL_LABEL_DIR: &str = "auto";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_numbers_match_source() {
        assert_eq!(ENTRY_LABEL_GAP, 4.0);
        assert_eq!(ENTRY_LABEL_MARGIN_BOTTOM, 4.0);
        assert_eq!(ENTRY_LABEL_ICON_GAP, 5.0);
        assert_eq!(ENTRY_LABEL_PADDING_X, 8.0);
        assert_eq!(ENTRY_LABEL_PADDING_Y, 1.0);
        assert_eq!(ENTRY_LABEL_RADIUS, 999.0);
        assert_eq!(ENTRY_LABEL_FONT_SIZE, 11.0);
        assert_eq!(ENTRY_LABEL_LINE_HEIGHT, 1.6);
        assert_eq!(ENTRY_LABEL_ICON_SIZE, 11.0);
        assert_eq!(ENTRY_LABEL_ICON_STROKE, 2.0);
    }

    #[test]
    fn the_side_decides_the_justify() {
        assert_eq!(entry_label_justify(EntryLabelAlign::End), "flex-end");
        assert_eq!(entry_label_justify(EntryLabelAlign::Start), "flex-start");
        assert_eq!(
            entry_label_container_justify(EntryLabelAlign::End),
            entry_label_justify(EntryLabelAlign::End)
        );
    }

    #[test]
    fn the_pill_is_accent_tinted() {
        assert_eq!(
            ENTRY_LABEL_BORDER,
            "1px solid color-mix(in srgb, var(--accent) 45%, transparent)"
        );
        assert_eq!(
            ENTRY_LABEL_BACKGROUND,
            "color-mix(in srgb, var(--accent) 10%, transparent)"
        );
        assert_eq!(ENTRY_LABEL_COLOR, "var(--accent)");
        assert_eq!(ENTRY_LABEL_RADIUS, 999.0);
    }

    #[test]
    fn the_title_interpolates_the_label() {
        let t = |key: &str, params: &[(&str, &str)]| {
            let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
            crate::lib::lib_i18n_format::interpolate_message(message, params)
        };
        assert_eq!(
            entry_label_title(&t, "plan"),
            t("chat.entryLabel", &[("label", "plan")])
        );
        assert!(entry_label_title(&t, "plan").contains("plan"));
    }

    #[test]
    fn the_font_follows_the_chat_offset() {
        assert_eq!(
            entry_label_font_size_css(),
            "calc(11px + var(--chat-font-size-offset, 0px))"
        );
        assert_eq!(ENTRY_LABEL_LABEL_OVERFLOW, "hidden");
        assert_eq!(ENTRY_LABEL_LABEL_TEXT_OVERFLOW, "ellipsis");
        assert_eq!(ENTRY_LABEL_LABEL_WHITE_SPACE, "nowrap");
    }

    #[test]
    fn the_icon_is_a_bookmark() {
        assert!(ENTRY_LABEL_ICON_PATH.starts_with("M19 21l-7-5-7 5V5"));
        assert_eq!(ENTRY_LABEL_ICON_VIEW_BOX, [0.0, 0.0, 24.0, 24.0]);
    }
}

#[cfg(test)]
mod entry_label_depth_tests {
    use super::*;

    #[test]
    fn container_layout_matches_the_source_div() {
        assert_eq!(ENTRY_LABEL_DATA_ATTRIBUTE, "data-entry-label");
        assert_eq!(ENTRY_LABEL_DISPLAY, "flex");
        assert_eq!(ENTRY_LABEL_FLEX_WRAP, "wrap");
        assert_eq!(ENTRY_LABEL_GAP, 4.0);
        assert_eq!(ENTRY_LABEL_MARGIN_BOTTOM, 4.0);
        assert_eq!(ENTRY_LABEL_MIN_WIDTH, 0.0);
        assert!(ENTRY_LABEL_WRAP);
    }

    #[test]
    fn pill_layout_matches_the_source_span() {
        assert_eq!(ENTRY_LABEL_PILL_DISPLAY, "inline-flex");
        assert_eq!(ENTRY_LABEL_PILL_ALIGN_ITEMS, "center");
        assert_eq!(ENTRY_LABEL_ICON_GAP, 5.0);
        assert_eq!(ENTRY_LABEL_PILL_MAX_WIDTH, "100%");
        assert_eq!(ENTRY_LABEL_PILL_PADDING, "1px 8px");
        assert_eq!(ENTRY_LABEL_PADDING_Y, 1.0);
        assert_eq!(ENTRY_LABEL_PADDING_X, 8.0);
        assert_eq!(ENTRY_LABEL_RADIUS, 999.0);
        assert_eq!(ENTRY_LABEL_LINE_HEIGHT, 1.6);
        assert_eq!(ENTRY_LABEL_LABEL_DIR, "auto");
    }

    #[test]
    fn icon_svg_props_match_the_source() {
        assert_eq!(ENTRY_LABEL_ICON_FILL, "currentColor");
        assert_eq!(ENTRY_LABEL_ICON_STROKE_COLOR, "currentColor");
        assert_eq!(ENTRY_LABEL_ICON_STROKE, 2.0);
        assert_eq!(ENTRY_LABEL_ICON_LINE_CAP, "round");
        assert_eq!(ENTRY_LABEL_ICON_LINE_JOIN, "round");
        assert!(ENTRY_LABEL_ICON_ARIA_HIDDEN);
        assert_eq!(ENTRY_LABEL_ICON_FLEX_SHRINK, 0.0);
        assert_eq!(ENTRY_LABEL_ICON_SIZE, 11.0);
    }

    #[test]
    fn the_label_clips_with_an_ellipsis_on_one_line() {
        assert_eq!(ENTRY_LABEL_LABEL_OVERFLOW, "hidden");
        assert_eq!(ENTRY_LABEL_LABEL_TEXT_OVERFLOW, "ellipsis");
        assert_eq!(ENTRY_LABEL_LABEL_WHITE_SPACE, "nowrap");
    }
}
