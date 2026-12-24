//! Translated from pi-web components/LockToggle.tsx.
//!
//! A padlock toggle button: open shackle and dim while off, closed and gold
//! while on (`aria-pressed`). The minimap's hover-preview lock and the Agents
//! strip's lock share it; `className` and `style` place and size it.
//!
//! TODO(untranslated): LockToggle the React button element itself (children,
//! spread `...button`, CSS module `styles.lock`) — the Rust tree has no React
//! nodes; the button props and SVG geometry below are the translated surface.

/// Default `iconSize` of the padlock, in px (source: `iconSize = 16`).
pub const LOCK_ICON_SIZE: f32 = 16.0;
/// `strokeWidth="2"` on the svg.
pub const LOCK_ICON_STROKE: f32 = 2.0;
/// `viewBox="0 0 24 24"`.
pub const LOCK_VIEWBOX: f32 = 24.0;
/// `strokeLinecap` / `strokeLinejoin` are both `round`.
pub const LOCK_LINE_CAP: &str = "round";
pub const LOCK_LINE_JOIN: &str = "round";
/// `fill="none" stroke="currentColor"`.
pub const LOCK_SVG_FILL: &str = "none";
pub const LOCK_SVG_STROKE: &str = "currentColor";
/// CSS module class the component always applies (`styles.lock`).
pub const LOCK_CLASS: &str = "lock";
/// `type="button"`; the props type omits `type`, so it is always this.
pub const LOCK_BUTTON_TYPE: &str = "button";

/// `d` of the closed shackle (`locked`).
pub const LOCK_SHACKLE_CLOSED: &str = "M8 11V7a4 4 0 0 1 8 0v4";
/// `d` of the open shackle (not `locked`).
pub const LOCK_SHACKLE_OPEN: &str = "M8 11V7a4 4 0 0 1 7.9-.9";

/// `<rect x="4" y="11" width="16" height="10" rx="2" />` as (x, y, w, h, rx).
pub const LOCK_BODY_RECT: (f32, f32, f32, f32, f32) = (4.0, 11.0, 16.0, 10.0, 2.0);

/// The resolved props of one rendered LockToggle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LockToggleSpec {
    pub locked: bool,
    pub icon_size: f32,
    /// `aria-pressed={locked}` — the pressed state is the lock itself.
    pub aria_pressed: bool,
    /// `d` of the shackle path, closed or open by `locked`.
    pub shackle_path: &'static str,
}

/// Resolve `{ locked, iconSize = 16, className, ...button }`.
pub fn lock_toggle_spec(locked: bool, icon_size: Option<f32>) -> LockToggleSpec {
    LockToggleSpec {
        locked,
        icon_size: icon_size.unwrap_or(LOCK_ICON_SIZE),
        aria_pressed: locked,
        shackle_path: lock_shackle_path(locked),
    }
}

/// `locked ? closed : open`.
pub fn lock_shackle_path(locked: bool) -> &'static str {
    if locked {
        LOCK_SHACKLE_CLOSED
    } else {
        LOCK_SHACKLE_OPEN
    }
}

/// `className={className ? `${styles.lock} ${className}` : styles.lock}`.
pub fn lock_toggle_class_name(extra: Option<&str>) -> String {
    match extra {
        Some(extra) if !extra.is_empty() => format!("{} {}", LOCK_CLASS, extra),
        _ => LOCK_CLASS.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lock_matches_source() {
        assert_eq!(LOCK_ICON_SIZE, 16.0);
        assert_eq!(LOCK_ICON_STROKE, 2.0);
        assert_eq!(LOCK_VIEWBOX, 24.0);
        assert_eq!(LOCK_BODY_RECT, (4.0, 11.0, 16.0, 10.0, 2.0));
    }

    #[test]
    fn shackle_opens_when_unlocked() {
        assert_eq!(lock_toggle_spec(true, None).shackle_path, "M8 11V7a4 4 0 0 1 8 0v4");
        assert_eq!(lock_toggle_spec(false, Some(14.0)).icon_size, 14.0);
        assert!(!lock_toggle_spec(false, None).aria_pressed);
    }

    #[test]
    fn default_icon_size_and_pressed_state_follow_locked() {
        let open = lock_toggle_spec(false, None);
        assert_eq!(open.icon_size, 16.0);
        assert_eq!(open.shackle_path, "M8 11V7a4 4 0 0 1 7.9-.9");
        let closed = lock_toggle_spec(true, None);
        assert!(closed.aria_pressed);
        assert_eq!(closed.shackle_path, LOCK_SHACKLE_CLOSED);
    }

    #[test]
    fn class_name_appends_extra() {
        assert_eq!(lock_toggle_class_name(None), "lock");
        assert_eq!(lock_toggle_class_name(Some("minimap-lock")), "lock minimap-lock");
    }
}
