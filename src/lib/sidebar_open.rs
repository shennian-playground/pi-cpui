//! Translated from pi-web lib/sidebar-open.ts.
//!
//! Whether the session sidebar is open, across the mobile breakpoint.
//! On mobile the sidebar is an overlay drawer, closed by default so
//! the chat is visible on load; the desktop sidebar keeps the user's
//! own choice, which mobile drawer actions never change.

/// The sidebar shown, and the desktop preference it returns to
/// after a phone width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidebarOpenState {
    pub open: bool,
    pub desktop_open: bool,
}

/// How long a closing sidebar keeps rendering: its width transition
/// is 200 ms on a desktop and 250 ms on a phone (app/globals.css).
pub const SIDEBAR_SETTLE_MS: u64 = 280;

/// The breakpoint resolved or changed: a phone's drawer starts
/// closed, a desktop gets its preference back.
pub fn sidebar_open_at_breakpoint(is_mobile: bool, desktop_open: bool) -> bool {
    if is_mobile {
        false
    } else {
        desktop_open
    }
}

/// The sidebar button: a desktop toggle is remembered, a mobile
/// drawer's is not.
pub fn toggle_sidebar_open(state: SidebarOpenState, is_mobile: bool) -> SidebarOpenState {
    let next = !state.open;
    SidebarOpenState {
        open: next,
        desktop_open: if is_mobile {
            state.desktop_open
        } else {
            next
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoint_defaults() {
        assert!(!sidebar_open_at_breakpoint(true, true));
        assert!(sidebar_open_at_breakpoint(false, true));
        assert!(!sidebar_open_at_breakpoint(false, false));
    }

    #[test]
    fn mobile_toggle_keeps_desktop_preference() {
        let state = SidebarOpenState {
            open: false,
            desktop_open: true,
        };
        let next = toggle_sidebar_open(state, true);
        assert!(next.open);
        assert!(next.desktop_open);
    }

    #[test]
    fn desktop_toggle_is_remembered() {
        let state = SidebarOpenState {
            open: true,
            desktop_open: true,
        };
        let next = toggle_sidebar_open(state, false);
        assert!(!next.open);
        assert!(!next.desktop_open);
    }
}
