//! Translated from pi-web hooks/useBackToClose.ts, function by function:
//! `useBackToClose(active, onClose)` — `onCloseRef.current = onClose` on every
//! render (so a changing callback never renews the watcher), the `spent`
//! counter state, and the effect keyed on `[active, spent]` that returns
//! early when `!active` or `window.matchMedia("(pointer: coarse)").matches` is
//! false (touch only — on a desktop the close request is Escape), returns
//! early when `window.CloseWatcher` is absent (a browser without it keeps its
//! own Back), and otherwise makes one `new CloseWatcher()`, listens for
//! `"close"` (which both `setSpent(count + 1)` — spending the watcher so the
//! next effect run makes a fresh one — and calls `onCloseRef.current()`), and
//! `watcher.destroy()`s it in the cleanup.
//!
//! TODO(untranslated): the `CloseWatcher` DOM object itself
//! (`EventTarget`, `addEventListener("close")`, `destroy()`) —
//! `window.CloseWatcher` has no Rust counterpart; the arm/spend lifecycle it
//! drives is `BackToCloseState` below.
//! TODO(untranslated): `window.matchMedia`, `useRef`, `useState`, `useEffect` —
//! DOM/React; the `(pointer: coarse)` query string and the state transition
//! are below.

pub const MODULE: &str = "hooks/useBackToClose.ts";

pub const BACK_TO_CLOSE_HOOK: &str = "useBackToClose";
/// `window.matchMedia?.("(pointer: coarse)").matches` — touch only.
pub const COARSE_POINTER_QUERY: &str = "(pointer: coarse)";
/// The one event a `CloseWatcher` is listened for.
pub const CLOSE_EVENT: &str = "close";

/// The effect's guard: `!active || !coarse || !CloseWatcher` returns early.
pub fn back_to_close_armed(active: bool, coarse_pointer: bool, has_close_watcher: bool) -> bool {
    active && coarse_pointer && has_close_watcher
}

/// One `CloseWatcher` as the effect sees it: live until destroyed, spent once
/// its `"close"` listener has run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WatcherStatus {
    Live,
    Spent,
    #[default]
    Destroyed,
}

/// The `spent` state the effect is keyed on. `on_close_event` bumps it, which
/// is what makes the next effect run construct a new watcher: "A watcher is
/// spent by one Back: while `active` stays on after it (Settings went up a
/// level, or kept its unsaved edits), the next one takes its place."
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BackToCloseState {
    /// `useState(0)`.
    pub spent: usize,
    /// The watcher the last effect run made, if any.
    pub watcher: WatcherStatus,
    /// Whether the last effect run produced a live watcher.
    pub armed: bool,
}

impl BackToCloseState {
    /// The effect body: destroys the previous watcher (cleanup) and, if the
    /// guard passes, makes a new live one.
    pub fn run_effect(
        &mut self,
        active: bool,
        coarse_pointer: bool,
        has_close_watcher: bool,
    ) {
        // Cleanup of the previous run.
        if self.watcher != WatcherStatus::Destroyed {
            self.watcher = WatcherStatus::Destroyed;
        }
        self.armed = false;
        if !back_to_close_armed(active, coarse_pointer, has_close_watcher) {
            return;
        }
        self.watcher = WatcherStatus::Live;
        self.armed = true;
    }

    /// The `"close"` listener: `setSpent(count + 1)` then `onCloseRef.current()`.
    /// Returns true when the callback should be invoked (a live watcher only).
    pub fn on_close_event(&mut self) -> bool {
        if self.watcher != WatcherStatus::Live {
            return false;
        }
        self.watcher = WatcherStatus::Spent;
        self.spent += 1;
        true
    }
}

/// Several watchers behave as a stack: "Of several, the one that opened last
/// closes first". Each entry is a live watcher; `close` pops the top one.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct WatcherStack {
    pub open: Vec<&'static str>,
}

impl WatcherStack {
    pub fn push(&mut self, name: &'static str) {
        self.open.push(name);
    }

    /// The Back request goes to the most recent watcher; an empty stack leaves
    /// the browser's own Back alone.
    pub fn close_top(&mut self) -> Option<&'static str> {
        self.open.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_to_close_matches_source() {
        assert_eq!(BACK_TO_CLOSE_HOOK, "useBackToClose");
        assert_eq!(COARSE_POINTER_QUERY, "(pointer: coarse)");
        assert_eq!(CLOSE_EVENT, "close");
    }
}

#[cfg(test)]
mod use_back_to_close_extra_tests {
    use super::*;

    #[test]
    fn armed_only_touch_with_watcher() {
        assert!(back_to_close_armed(true, true, true));
        assert!(!back_to_close_armed(true, false, true));
        assert!(!back_to_close_armed(false, true, true));
        assert!(!back_to_close_armed(true, true, false));
    }

    #[test]
    fn one_watcher_per_back() {
        let mut state = BackToCloseState::default();
        state.run_effect(true, true, true);
        assert!(state.armed);
        assert_eq!(state.watcher, WatcherStatus::Live);

        // One Back spends it and bumps `spent`.
        assert!(state.on_close_event());
        assert_eq!(state.spent, 1);
        assert_eq!(state.watcher, WatcherStatus::Spent);
        // A spent watcher answers no second Back.
        assert!(!state.on_close_event());
        assert_eq!(state.spent, 1);

        // `active` still on: the new effect run replaces it with a live one.
        state.run_effect(true, true, true);
        assert!(state.armed);
        assert_eq!(state.watcher, WatcherStatus::Live);
        assert!(state.on_close_event());
        assert_eq!(state.spent, 2);
    }

    #[test]
    fn no_watcher_when_inactive_or_desktop() {
        let mut state = BackToCloseState::default();
        state.run_effect(false, true, true);
        assert!(!state.armed);
        assert!(!state.on_close_event());

        state.run_effect(true, false, true);
        assert!(!state.armed);

        state.run_effect(true, true, false);
        assert!(!state.armed);
        assert_eq!(state.spent, 0);
    }

    #[test]
    fn last_opened_closes_first() {
        let mut stack = WatcherStack::default();
        stack.push("settings");
        stack.push("dialog");
        assert_eq!(stack.close_top(), Some("dialog"));
        assert_eq!(stack.close_top(), Some("settings"));
        assert_eq!(stack.close_top(), None);
    }
}
