//! Translated from pi-web components/DismissButton.tsx: the button's size,
//! the icon's size and stroke, and the hover colours its two mouse handlers
//! swap in.
//!
//! TODO(untranslated): the `<button>`/`<svg>` body itself (a renderer's job).

pub const MODULE: &str = "components/DismissButton.tsx";
pub const DISMISS_BUTTON_COMPONENT: &str = "DismissButton";

pub const DISMISS_BUTTON_SIZE: f32 = 24.0;
pub const DISMISS_BUTTON_RADIUS: f32 = 4.0;
pub const DISMISS_ICON_SIZE: f32 = 13.0;
pub const DISMISS_ICON_STROKE: f32 = 2.2;

/// The button's style object, as the source writes it: 24 × 24, no padding, a
/// centred flex box, `flexShrink: 0`, no border, radius 4, no background and
/// the dim text colour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DismissButtonSpec {
    pub size: f32,
    pub radius: f32,
    pub icon_size: f32,
    pub icon_stroke: f32,
    pub hovered: bool,
}

pub fn dismiss_button_spec(hovered: bool) -> DismissButtonSpec {
    DismissButtonSpec {
        size: DISMISS_BUTTON_SIZE,
        radius: DISMISS_BUTTON_RADIUS,
        icon_size: DISMISS_ICON_SIZE,
        icon_stroke: DISMISS_ICON_STROKE,
        hovered,
    }
}

/// `onMouseEnter` / `onMouseLeave`: the text colour and background each writes.
pub fn dismiss_button_colors(hovered: bool) -> (&'static str, &'static str) {
    if hovered {
        ("var(--text-muted)", "var(--bg-hover)")
    } else {
        ("var(--text-dim)", "none")
    }
}

/// The two strokes of the cross, in the source's order.
pub const DISMISS_ICON_PATHS: [&str; 2] = ["m6 6 12 12", "m18 6-12 12"];

/// The icon's viewBox and its round caps.
pub const DISMISS_ICON_VIEW_BOX: [f32; 4] = [0.0, 0.0, 24.0, 24.0];
pub const DISMISS_ICON_LINE_CAP: &str = "round";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_and_sizes_match_source() {
        assert_eq!(DISMISS_BUTTON_COMPONENT, "DismissButton");
        assert_eq!(DISMISS_BUTTON_SIZE, 24.0);
        assert_eq!(DISMISS_BUTTON_RADIUS, 4.0);
        assert_eq!(DISMISS_ICON_SIZE, 13.0);
        assert_eq!(DISMISS_ICON_STROKE, 2.2);
        assert_eq!(DISMISS_ICON_VIEW_BOX, [0.0, 0.0, 24.0, 24.0]);
    }

    #[test]
    fn the_spec_carries_the_hover_state() {
        let spec = dismiss_button_spec(true);
        assert!(spec.hovered);
        assert_eq!(spec.size, 24.0);
        assert_eq!(spec.radius, 4.0);
        assert_eq!(spec.icon_size, 13.0);
        assert_eq!(spec.icon_stroke, 2.2);
        assert!(!dismiss_button_spec(false).hovered);
    }

    #[test]
    fn hover_colours_match_source() {
        assert_eq!(
            dismiss_button_colors(true),
            ("var(--text-muted)", "var(--bg-hover)")
        );
        assert_eq!(dismiss_button_colors(false), ("var(--text-dim)", "none"));
    }

    #[test]
    fn the_icon_is_a_cross() {
        assert_eq!(DISMISS_ICON_PATHS, ["m6 6 12 12", "m18 6-12 12"]);
        assert_eq!(DISMISS_ICON_LINE_CAP, "round");
    }
}
