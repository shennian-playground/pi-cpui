//! Translated from pi-web components/ThinkingIcon.tsx (icon core).
//!
//! The lightbulb that marks a thinking block: dim when idle, gold and glowing
//! while the model is thinking.

/// The component's name.
pub const THINKING_ICON_COMPONENT: &str = "ThinkingIcon";

/// `size = 14`, and the svg's stroke width.
pub const THINKING_ICON_SIZE: f64 = 14.0;
pub const THINKING_ICON_STROKE_WIDTH: f64 = 2.0;
pub const THINKING_ICON_VIEW_BOX: &str = "0 0 24 24";

/// The bulb's outline.
pub const THINKING_ICON_BULB: &str = "M9.5 2A5.5 5.5 0 0 0 4 7.5c0 1.7.78 3.21 2 4.21V14a1 1 0 0 0 1 1h5a1 1 0 0 0 1-1v-2.29c1.22-1 2-2.51 2-4.21A5.5 5.5 0 0 0 9.5 2z";

/// The two filament lines.
pub const THINKING_ICON_LINES: [(f64, f64, f64, f64); 2] = [(7.0, 18.0, 12.0, 18.0), (8.0, 21.0, 11.0, 21.0)];

/// The active colours.
pub const THINKING_ICON_ACTIVE_STROKE: &str = "#d4a017";
pub const THINKING_ICON_ACTIVE_FILL: &str = "rgba(250, 204, 21, 0.18)";
pub const THINKING_ICON_ACTIVE_FILTER: &str = "drop-shadow(0 0 2px rgba(250, 204, 21, 0.35))";

/// The idle fill.
pub const THINKING_ICON_IDLE_FILL: &str = "none";

/// `stroke={active ? "#d4a017" : undefined}` — the svg's own stroke carries the
/// colour when idle.
pub fn thinking_icon_stroke(active: bool) -> Option<&'static str> {
    if active {
        Some(THINKING_ICON_ACTIVE_STROKE)
    } else {
        None
    }
}

/// `fill={active ? "rgba(250, 204, 21, 0.18)" : "none"}`.
pub fn thinking_icon_fill(active: bool) -> &'static str {
    if active {
        THINKING_ICON_ACTIVE_FILL
    } else {
        THINKING_ICON_IDLE_FILL
    }
}

/// `filter: active ? "drop-shadow(...)" : "none"`.
pub fn thinking_icon_filter(active: bool) -> &'static str {
    if active {
        THINKING_ICON_ACTIVE_FILTER
    } else {
        "none"
    }
}

// TODO(untranslated): the JSX tree — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thinking_icon_matches_source() {
        assert_eq!(THINKING_ICON_COMPONENT, "ThinkingIcon");
        assert_eq!(THINKING_ICON_SIZE, 14.0);
        assert_eq!(THINKING_ICON_STROKE_WIDTH, 2.0);
        assert_eq!(THINKING_ICON_VIEW_BOX, "0 0 24 24");
        assert_eq!(THINKING_ICON_LINES.len(), 2);
    }
    #[test]
    fn active_styles() {
        assert_eq!(thinking_icon_stroke(true), Some("#d4a017"));
        assert_eq!(thinking_icon_stroke(false), None);
        assert_eq!(thinking_icon_fill(true), "rgba(250, 204, 21, 0.18)");
        assert_eq!(thinking_icon_fill(false), "none");
        assert_eq!(
            thinking_icon_filter(true),
            "drop-shadow(0 0 2px rgba(250, 204, 21, 0.35))"
        );
        assert_eq!(thinking_icon_filter(false), "none");
    }
}
