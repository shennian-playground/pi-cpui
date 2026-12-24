//! Translated from pi-web hooks/usePageHidden.ts, function by function:
//! `HIDDEN_PAGE_GRACE_MS = 30_000` (how long a page stays hidden before it
//! lets go of the long-lived streams it can reopen — the selected session's
//! idle event stream and the file watch — so a quick tab switch tears nothing
//! down), `subscribe` (`document.addEventListener("visibilitychange", cb)`,
//! and a no-op when `document` is undefined), `getSnapshot`
//! (`document.visibilityState === "hidden"`), `getServerSnapshot` (always
//! false) and `usePageHiddenFor(graceMs)`: `hidden` comes from the
//! external store, `graceOver` starts false, the effect clears `graceOver` as
//! soon as the page is visible again and otherwise sets a `graceMs` timer to
//! turn it true, and the hook returns `hidden && graceOver`.
//!
//! TODO(untranslated): `useSyncExternalStore`, `useState`, `useEffect`, the
//! `visibilitychange` listener and the `setTimeout` — DOM/React; the grace
//! state machine, the event name and the snapshot rule are below.

pub const MODULE: &str = "hooks/usePageHidden.ts";

pub const HIDDEN_PAGE_GRACE_MS: u64 = 30_000;
/// The event `subscribe` listens for.
pub const VISIBILITY_CHANGE_EVENT: &str = "visibilitychange";
/// The two `document.visibilityState` values the snapshot distinguishes;
/// anything else reads as visible.
pub const VISIBILITY_STATE_HIDDEN: &str = "hidden";

/// `page_hidden_for(hidden_ms, grace_ms)` — `hidden_ms >= grace_ms`.
pub fn page_hidden_for(hidden_ms: u64, grace_ms: u64) -> bool {
    hidden_ms >= grace_ms
}

/// `getSnapshot`: `document.visibilityState === "hidden"`.
pub fn page_is_hidden(visibility_state: &str) -> bool {
    visibility_state == VISIBILITY_STATE_HIDDEN
}

/// `getServerSnapshot`: `() => false` — a server render never claims hidden.
pub fn page_is_hidden_on_server() -> bool {
    false
}

/// The hook's state: the live `hidden` snapshot, the `graceOver` flag and the
/// timer the effect armed, in milliseconds since the page hid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PageHiddenState {
    pub hidden: bool,
    pub grace_over: bool,
    /// `None` when no timer is armed.
    pub timer_armed_for_ms: Option<u64>,
}

impl PageHiddenState {
    /// A `visibilitychange` event with the new `document.visibilityState`.
    /// Turning visible clears `graceOver` at once, so the next hide starts a
    /// fresh grace period.
    pub fn on_visibility(&mut self, visibility_state: &str, grace_ms: u64) {
        self.hidden = page_is_hidden(visibility_state);
        if !self.hidden {
            self.grace_over = false;
            self.timer_armed_for_ms = None;
            return;
        }
        // The effect: a hidden page arms the grace timer.
        self.timer_armed_for_ms = Some(grace_ms);
    }

    /// The `setTimeout(() => setGraceOver(true), graceMs)` callback. Only
    /// fires while the page is still hidden.
    pub fn on_grace_timer(&mut self) -> bool {
        let armed = self.timer_armed_for_ms.is_some();
        self.timer_armed_for_ms = None;
        if armed && self.hidden {
            self.grace_over = true;
            return true;
        }
        false
    }

    /// The value the hook returns: `hidden && graceOver`.
    pub fn released(&self) -> bool {
        self.hidden && self.grace_over
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_hidden_matches_source() {
        assert!(page_hidden_for(30_000, HIDDEN_PAGE_GRACE_MS));
        assert!(!page_hidden_for(29_999, HIDDEN_PAGE_GRACE_MS));
        assert!(!page_is_hidden_on_server());
        assert_eq!(VISIBILITY_CHANGE_EVENT, "visibilitychange");
    }
}

#[cfg(test)]
mod use_page_hidden_extra_tests {
    use super::*;

    #[test]
    fn hidden_rules_match_source() {
        assert!(page_is_hidden("hidden"));
        assert!(!page_is_hidden("visible"));
        assert!(!page_is_hidden("prerender"));
    }

    #[test]
    fn quick_switch_never_releases() {
        let mut state = PageHiddenState::default();
        state.on_visibility("hidden", HIDDEN_PAGE_GRACE_MS);
        assert!(!state.released());
        // Back within the grace period: the timer is dropped and the flag is
        // cleared.
        state.on_visibility("visible", HIDDEN_PAGE_GRACE_MS);
        assert!(!state.on_grace_timer());
        assert!(!state.released());
        assert_eq!(state.timer_armed_for_ms, None);
    }

    #[test]
    fn a_long_hide_releases_once_the_timer_fires() {
        let mut state = PageHiddenState::default();
        state.on_visibility("hidden", HIDDEN_PAGE_GRACE_MS);
        assert_eq!(state.timer_armed_for_ms, Some(HIDDEN_PAGE_GRACE_MS));
        assert!(state.on_grace_timer());
        assert!(state.released());
        // The second hide starts over with graceOver cleared.
        state.on_visibility("visible", HIDDEN_PAGE_GRACE_MS);
        assert!(!state.released());
        assert!(!state.grace_over);
        state.on_visibility("hidden", HIDDEN_PAGE_GRACE_MS);
        assert!(!state.released());
    }

    #[test]
    fn a_timer_for_a_visible_page_does_nothing() {
        let mut state = PageHiddenState::default();
        state.on_visibility("hidden", 100);
        state.hidden = false;
        assert!(!state.on_grace_timer());
        assert!(!state.grace_over);
    }
}
