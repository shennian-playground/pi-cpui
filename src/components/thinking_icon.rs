//! Translated from pi-web components/ThinkingIcon.tsx (numeric layout).

pub const THINKING_ICON_SIZE: f32 = 14.0;
pub const THINKING_ICON_STROKE: f32 = 2.0;
pub const THINKING_ACTIVE_STROKE: u32 = 0xd4a017;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thinking_matches_source() {
        assert_eq!(THINKING_ICON_SIZE, 14.0);
    }
}

pub const THINKING_ICON_DEFAULT_SIZE: i32 = 14;
pub const THINKING_ICON_ACTIVE_STROKE: &str = "#d4a017";

pub fn thinking_icon_active_stroke()->&'static str{
    "#d4a017"
}

/// The active fill and glow.
pub const THINKING_ICON_ACTIVE_FILL: &str = "rgba(250, 204, 21, 0.18)";
pub const THINKING_ICON_INACTIVE_FILL: &str = "none";
pub const THINKING_ICON_ACTIVE_FILTER: &str =
    "drop-shadow(0 0 2px rgba(250, 204, 21, 0.35))";
pub const THINKING_ICON_INACTIVE_FILTER: &str = "none";

/// The active state selects the stroke, fill, and glow together.
pub fn thinking_icon_fill(active: bool) -> &'static str {
    if active {
        THINKING_ICON_ACTIVE_FILL
    } else {
        THINKING_ICON_INACTIVE_FILL
    }
}

pub fn thinking_icon_filter(active: bool) -> &'static str {
    if active {
        THINKING_ICON_ACTIVE_FILTER
    } else {
        THINKING_ICON_INACTIVE_FILTER
    }
}

pub fn thinking_icon_stroke(active: bool) -> Option<&'static str> {
    if active {
        Some(THINKING_ICON_ACTIVE_STROKE)
    } else {
        None
    }
}

/// The base line's endpoints, then the two short lines below it.
pub const THINKING_ICON_BASE_LINE: (f32, f32, f32, f32) = (7.0, 18.0, 12.0, 18.0);
pub const THINKING_ICON_LOWER_LINE: (f32, f32, f32, f32) = (8.0, 21.0, 11.0, 21.0);
#[cfg(test)]
mod thinking_icon_extra_tests {
    use super::*;
    #[test]
    fn stroke_rules_match_source() {
        assert_eq!(thinking_icon_active_stroke(),"#d4a017");
        assert_eq!(thinking_icon_stroke(true), Some("#d4a017"));
        assert_eq!(thinking_icon_stroke(false), None);
        assert_eq!(thinking_icon_fill(true), "rgba(250, 204, 21, 0.18)");
        assert_eq!(thinking_icon_fill(false), "none");
        assert_eq!(thinking_icon_filter(true), "drop-shadow(0 0 2px rgba(250, 204, 21, 0.35))");
        assert_eq!(thinking_icon_filter(false), "none");
        assert_eq!(THINKING_ICON_BASE_LINE, (7.0, 18.0, 12.0, 18.0));
        assert_eq!(THINKING_ICON_LOWER_LINE, (8.0, 21.0, 11.0, 21.0));
    }
}
