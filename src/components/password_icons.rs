//! Translated from pi-web components/PasswordIcons.tsx.
//!
//! The eye and struck-through eye of a password reveal toggle. One 24 grid,
//! stroked with `currentColor`, so the button's color decides how they look.
//! Decorative: the reveal button owns the accessible name.
//!
//! TODO(untranslated): PasswordIcon/EyeIcon/EyeOffIcon React components — the
//! Rust tree has no svg nodes. The geometry (paths, circles, view box, stroke)
//! and the size default are translated; drawing is left to the view layer.

/// `size = 16` default of both icons.
pub const PASSWORD_ICON_SIZE: f32 = 16.0;
/// `viewBox="0 0 24 24"`.
pub const PASSWORD_ICON_VIEWBOX: f32 = 24.0;
/// `strokeWidth="2"`.
pub const PASSWORD_ICON_STROKE: f32 = 2.0;
pub const PASSWORD_ICON_FILL: &str = "none";
pub const PASSWORD_ICON_STROKE_COLOR: &str = "currentColor";
pub const PASSWORD_ICON_LINE_CAP: &str = "round";
pub const PASSWORD_ICON_LINE_JOIN: &str = "round";

/// Open eye: `M1 12s4-8 11-8 11 8 11 8-4 8-11 8S1 12 1 12Z`.
pub const EYE_PATH: &str = "M1 12s4-8 11-8 11 8 11 8-4 8-11 8S1 12 1 12Z";
/// `<circle cx="12" cy="12" r="3" />`.
pub const EYE_CIRCLE: (f32, f32, f32) = (12.0, 12.0, 3.0);

/// Struck-through eye paths, in source order.
pub const EYE_OFF_PATHS: [&str; 4] = [
    "M17.94 17.94A10.94 10.94 0 0 1 12 20C7 20 2.73 16.89 1 12a18.45 18.45 0 0 1 5.06-6.94",
    "M9.9 4.24A10.94 10.94 0 0 1 12 4c5 0 9.27 3.11 11 8a18.5 18.5 0 0 1-2.16 3.19",
    "M14.12 14.12A3 3 0 0 1 9.88 9.88",
    "M1 1l22 22",
];

/// One icon's resolved geometry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PasswordIconSpec {
    pub size: f32,
    /// `<path d="…">` in source order.
    pub paths: &'static [&'static str],
    /// `<circle cx cy r>` when the icon draws one.
    pub circle: Option<(f32, f32, f32)>,
    /// Both icons are `aria-hidden="true"`: the button names them.
    pub aria_hidden: bool,
}

/// `EyeIcon`: the secret is hidden, activate to show it.
pub fn eye_icon(size: Option<f32>) -> PasswordIconSpec {
    PasswordIconSpec {
        size: size.unwrap_or(PASSWORD_ICON_SIZE),
        paths: &[EYE_PATH],
        circle: Some(EYE_CIRCLE),
        aria_hidden: true,
    }
}

/// `EyeOffIcon`: the secret is shown, activate to hide it.
pub fn eye_off_icon(size: Option<f32>) -> PasswordIconSpec {
    PasswordIconSpec {
        size: size.unwrap_or(PASSWORD_ICON_SIZE),
        paths: &EYE_OFF_PATHS,
        circle: None,
        aria_hidden: true,
    }
}

/// Which icon a reveal button shows: `revealed` -> struck-through eye.
pub fn password_reveal_icon(revealed: bool, size: Option<f32>) -> PasswordIconSpec {
    if revealed {
        eye_off_icon(size)
    } else {
        eye_icon(size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_icons_matches_source() {
        assert_eq!(PASSWORD_ICON_SIZE, 16.0);
        assert_eq!(PASSWORD_ICON_VIEWBOX, 24.0);
        assert_eq!(PASSWORD_ICON_STROKE, 2.0);
    }

    #[test]
    fn eye_geometry_matches_source() {
        let eye = eye_icon(None);
        assert_eq!(eye.size, 16.0);
        assert_eq!(eye.paths, &[EYE_PATH]);
        assert_eq!(eye.circle, Some((12.0, 12.0, 3.0)));
        assert!(eye.aria_hidden);
    }

    #[test]
    fn eye_off_has_four_paths_and_no_circle() {
        let off = eye_off_icon(Some(20.0));
        assert_eq!(off.size, 20.0);
        assert_eq!(off.paths.len(), 4);
        assert_eq!(off.paths[3], "M1 1l22 22");
        assert_eq!(off.circle, None);
    }

    #[test]
    fn reveal_toggle_picks_icon() {
        assert_eq!(password_reveal_icon(false, None).paths, &[EYE_PATH]);
        assert_eq!(password_reveal_icon(true, None).paths.len(), 4);
    }
}
