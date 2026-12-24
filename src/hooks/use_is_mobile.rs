//! Translated from pi-web hooks/useIsMobile.ts, function by function:
//! the three media queries — `MOBILE_QUERY = "(max-width: 640px)"` (shared with
//! app/globals.css), `NARROW_MOBILE_QUERY = "(max-width: 480px)"` (narrow
//! phones keep secondary toolbar actions behind the More button) and
//! `TOUCH_ROWS_QUERY = "(max-width: 640px), (pointer: coarse)"` (the row-size
//! switch of app/globals.css: `--row-height` and the rest) — `subscribeToQuery`
//! (`window.matchMedia(query).addEventListener("change", cb)`; a missing
//! `window.matchMedia` returns a no-op remover), `queryMatches`
//! (`matchMedia(query).matches`, false without `matchMedia`), the three
//! subscribe/snapshot pairs, `getServerSnapshot` (always false), and the three
//! hooks — `useIsMobile`, `useIsNarrowMobile`, `useTouchRows` — all SSR-safe:
//! desktop (false) on the server and on the first client paint, then the real
//! viewport after hydration.
//!
//! TODO(untranslated): `useSyncExternalStore`, `window.matchMedia` and the
//! `"change"` listener — React/DOM; the query strings, the server snapshot and
//! the invalidation rule are below.

pub const MODULE: &str = "hooks/useIsMobile.ts";

/// Mobile breakpoint shared with app/globals.css.
pub const MOBILE_QUERY: &str = "(max-width: 640px)";
/// Narrow phones keep secondary toolbar actions behind the More button.
pub const NARROW_MOBILE_QUERY: &str = "(max-width: 480px)";
/// Touch-sized rows: a phone, or any screen whose pointer is a finger.
pub const TOUCH_ROWS_QUERY: &str = "(max-width: 640px), (pointer: coarse)";
/// The `"change"` event a media query list fires.
pub const MEDIA_QUERY_CHANGE_EVENT: &str = "change";
/// The `max-width` values the two phone queries name, in px.
pub const MOBILE_BREAKPOINT_PX: u32 = 640;
pub const NARROW_MOBILE_BREAKPOINT_PX: u32 = 480;
/// The coarse-pointer half of `TOUCH_ROWS_QUERY`.
pub const COARSE_POINTER_FEATURE: &str = "(pointer: coarse)";

/// `getServerSnapshot`: `() => false` — the server renders as desktop.
pub fn is_mobile_server_snapshot() -> bool {
    false
}

/// The mobile answer for a viewport width: `max-width: 640px` is inclusive.
pub fn is_mobile_width(width_px: u32) -> bool {
    width_px <= MOBILE_BREAKPOINT_PX
}

/// The narrow-mobile answer: `max-width: 480px`, inclusive.
pub fn is_narrow_mobile_width(width_px: u32) -> bool {
    width_px <= NARROW_MOBILE_BREAKPOINT_PX
}

/// `TOUCH_ROWS_QUERY`'s answer: either the phone breakpoint or a coarse
/// pointer (a tablet with a finger).
pub fn touch_rows(width_px: u32, coarse_pointer: bool) -> bool {
    is_mobile_width(width_px) || coarse_pointer
}

/// The three viewport answers one render needs, from one measurement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ViewportFlags {
    pub is_mobile: bool,
    pub is_narrow_mobile: bool,
    pub touch_rows: bool,
}

impl ViewportFlags {
    pub fn from_viewport(width_px: u32, coarse_pointer: bool) -> Self {
        Self {
            is_mobile: is_mobile_width(width_px),
            is_narrow_mobile: is_narrow_mobile_width(width_px),
            touch_rows: touch_rows(width_px, coarse_pointer),
        }
    }

    /// The server/first-paint snapshot: all false (desktop).
    pub fn server() -> Self {
        Self {
            is_mobile: is_mobile_server_snapshot(),
            is_narrow_mobile: is_mobile_server_snapshot(),
            touch_rows: is_mobile_server_snapshot(),
        }
    }
}

/// Narrow mobile implies mobile; touch rows always cover a mobile viewport.
/// These are the invariants a media-query change must keep.
pub fn viewport_flags_consistent(flags: ViewportFlags) -> bool {
    (!flags.is_narrow_mobile || flags.is_mobile) && (!flags.is_mobile || flags.touch_rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_match_source() {
        assert_eq!(MOBILE_QUERY, "(max-width: 640px)");
        assert_eq!(NARROW_MOBILE_QUERY, "(max-width: 480px)");
        assert_eq!(TOUCH_ROWS_QUERY, "(max-width: 640px), (pointer: coarse)");
        assert_eq!(MEDIA_QUERY_CHANGE_EVENT, "change");
        assert!(!is_mobile_server_snapshot());
    }
}

#[cfg(test)]
mod use_is_mobile_extra_tests {
    use super::*;

    #[test]
    fn the_breakpoints_are_inclusive() {
        assert!(is_mobile_width(640));
        assert!(is_mobile_width(390));
        assert!(!is_mobile_width(641));
        assert!(is_narrow_mobile_width(480));
        assert!(!is_narrow_mobile_width(481));
    }

    #[test]
    fn touch_rows_cover_a_finger_on_a_wide_screen() {
        assert!(touch_rows(640, false));
        assert!(touch_rows(1024, true));
        assert!(!touch_rows(1024, false));
    }

    #[test]
    fn the_server_snapshot_is_desktop() {
        assert_eq!(ViewportFlags::server(), ViewportFlags::default());
        assert!(!ViewportFlags::server().is_mobile);
        assert!(!ViewportFlags::server().touch_rows);
    }

    #[test]
    fn flags_are_consistent() {
        assert!(viewport_flags_consistent(ViewportFlags::from_viewport(390, true)));
        assert!(viewport_flags_consistent(ViewportFlags::from_viewport(1024, false)));
        assert!(viewport_flags_consistent(ViewportFlags::server()));
        // A narrow viewport that claims not to be mobile would be inconsistent.
        assert!(!viewport_flags_consistent(ViewportFlags {
            is_mobile: false,
            is_narrow_mobile: true,
            touch_rows: true,
        }));
        // A mobile viewport without touch rows likewise.
        assert!(!viewport_flags_consistent(ViewportFlags {
            is_mobile: true,
            is_narrow_mobile: false,
            touch_rows: false,
        }));
    }
}
