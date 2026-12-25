//! Translated from pi-web hooks/useScrollbarVisibility.ts, function by
//! function: `HIDE_DELAY_MS = 500`, and `useScrollbarVisibility(ref, enabled =
//! true)`'s one effect: an early return when `!enabled`; the element and the
//! `attachFrame`/`disposed`/`hideTimer` slots; `clearHideTimer` (clears and
//! nulls the timer), `show` (`classList.add("scrollbar-visible")`),
//! `hideSoon` (clear the timer and re-arm it for `HIDE_DELAY_MS`, then remove
//! the class and null the timer), `onScroll` (`show(); hideSoon()`), and
//! `attach` — when `ref.current` is still null it re-arms itself with
//! `requestAnimationFrame` until the element exists, then adds
//! `pointerenter → show`, `pointerleave → hideSoon`, `scroll → onScroll`.
//! The cleanup sets `disposed`, cancels a pending attach frame, removes the
//! three listeners, clears the timer and removes the class.
//!
//! TODO(untranslated): `classList`, `addEventListener`/`removeEventListener`,
//! `requestAnimationFrame`/`cancelAnimationFrame` and the `setTimeout` — DOM/
//! timers; the timer/dispose rules, the class name and the delay are below.
//! TODO(untranslated): `useEffect` and `RefObject` — React; the state is
//! `ScrollbarVisibilityState`.

pub const MODULE: &str = "hooks/useScrollbarVisibility.ts";

/// `HIDE_DELAY_MS`.
pub const HIDE_DELAY_MS: u64 = 500;
/// The class the effect adds and removes.
pub const SCROLLBAR_VISIBLE_CLASS: &str = "scrollbar-visible";
/// The three listeners `attach` registers.
pub const SCROLLBAR_SHOW_EVENT: &str = "pointerenter";
pub const SCROLLBAR_HIDE_EVENT: &str = "pointerleave";
pub const SCROLLBAR_SCROLL_EVENT: &str = "scroll";

/// One timer slot as the effect manages it: `Some(ms)` while armed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct HideTimer {
    pub armed_for_ms: Option<u64>,
}

impl HideTimer {
    /// `clearHideTimer`: clears only an armed timer.
    pub fn clear(&mut self) -> bool {
        let was = self.armed_for_ms.is_some();
        self.armed_for_ms = None;
        was
    }

    /// `hideSoon`: clear the old timer and arm one for `HIDE_DELAY_MS`.
    pub fn arm(&mut self) {
        self.armed_for_ms = Some(HIDE_DELAY_MS);
    }

    /// The callback firing: nulls the slot before removing the class. Returns
    /// whether it should remove the class (only when a timer was armed).
    pub fn fired(&mut self) -> bool {
        let was = self.armed_for_ms.is_some();
        self.armed_for_ms = None;
        was
    }
}

/// The class list as the effect touches it: the last operation wins, and the
/// cleanup's remove is what leaves the element clean.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ScrollbarVisibilityState {
    pub visible_class: bool,
    pub timer: HideTimer,
    pub attached: bool,
    pub disposed: bool,
    pub attach_frame_pending: bool,
}

impl ScrollbarVisibilityState {
    /// `attach()`: a missing element keeps a frame pending; a present one
    /// attaches the three listeners once.
    pub fn attach(&mut self, element_present: bool) {
        if self.disposed {
            return;
        }
        if !element_present {
            self.attach_frame_pending = true;
            return;
        }
        self.attach_frame_pending = false;
        self.attached = true;
    }

    /// `show()`: no element, no class change.
    pub fn show(&mut self, element_present: bool) {
        if !element_present {
            return;
        }
        self.timer.clear();
        self.visible_class = true;
    }

    /// `hideSoon()`: no element, no timer.
    pub fn hide_soon(&mut self, element_present: bool) {
        if !element_present {
            return;
        }
        self.timer.arm();
    }

    /// `onScroll()`: `show(); hideSoon()` — a scroll shows the bar at once and
    /// starts a fresh hide countdown, so a burst of scroll events keeps it up.
    pub fn on_scroll(&mut self, element_present: bool) {
        self.show(element_present);
        self.hide_soon(element_present);
    }

    /// Dispatch one of the three registered listeners by name. Returns whether
    /// the event was one of the registered ones.
    pub fn dispatch(&mut self, event_name: &str, element_present: bool) -> bool {
        match event_name {
            SCROLLBAR_SHOW_EVENT => {
                self.show(element_present);
                true
            }
            SCROLLBAR_HIDE_EVENT => {
                self.hide_soon(element_present);
                true
            }
            SCROLLBAR_SCROLL_EVENT => {
                self.on_scroll(element_present);
                true
            }
            _ => false,
        }
    }

    /// The pending `attach` animation frame running: it retries while the
    /// element is absent and attaches once it appears.
    pub fn attach_frame_step(&mut self, element_present: bool) -> bool {
        if !self.attach_frame_pending {
            return false;
        }
        self.attach(element_present);
        true
    }

    /// The hide timer callback.
    pub fn hide_timer_fired(&mut self) {
        if self.timer.fired() {
            self.visible_class = false;
        }
    }

    /// The cleanup: dispose, cancel the pending frame, and clear the class
    /// even if the timer was armed.
    pub fn cleanup(&mut self) {
        self.disposed = true;
        self.attach_frame_pending = false;
        self.timer.clear();
        self.attached = false;
        self.visible_class = false;
    }
}

/// The effect's guard: `if (!enabled) return;`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScrollbarEffectPlan {
    pub runs: bool,
}

pub fn scrollbar_effect_plan(enabled: bool) -> ScrollbarEffectPlan {
    ScrollbarEffectPlan { runs: enabled }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(HIDE_DELAY_MS, 500);
        assert_eq!(SCROLLBAR_VISIBLE_CLASS, "scrollbar-visible");
        assert_eq!(SCROLLBAR_SHOW_EVENT, "pointerenter");
        assert_eq!(SCROLLBAR_HIDE_EVENT, "pointerleave");
        assert_eq!(SCROLLBAR_SCROLL_EVENT, "scroll");
        assert!(!scrollbar_effect_plan(false).runs);
        assert!(scrollbar_effect_plan(true).runs);
    }
}

#[cfg(test)]
mod use_scrollbar_visibility_extra_tests {
    use super::*;

    #[test]
    fn hovering_shows_and_leaving_hides() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(true);
        assert!(state.attached);
        state.show(true);
        assert!(state.visible_class);
        state.hide_soon(true);
        assert_eq!(state.timer.armed_for_ms, Some(500));
        state.hide_timer_fired();
        assert!(!state.visible_class);
        assert_eq!(state.timer.armed_for_ms, None);
    }

    #[test]
    fn a_scroll_shows_at_once_and_rearms_the_hide() {
        let mut state = ScrollbarVisibilityState::default();
        state.on_scroll(true);
        assert!(state.visible_class);
        assert_eq!(state.timer.armed_for_ms, Some(500));
        // A second scroll while the timer is armed keeps it visible and
        // re-arms (clear then set, never two timers).
        state.on_scroll(true);
        assert!(state.visible_class);
        assert_eq!(state.timer.armed_for_ms, Some(500));
    }

    #[test]
    fn a_missing_element_defers_the_attach() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(false);
        assert!(!state.attached);
        assert!(state.attach_frame_pending);
        state.attach(true);
        assert!(state.attached);
        assert!(!state.attach_frame_pending);
        // Without an element show and hideSoon do nothing.
        let mut missing = ScrollbarVisibilityState::default();
        missing.show(false);
        missing.hide_soon(false);
        assert!(!missing.visible_class);
        assert_eq!(missing.timer.armed_for_ms, None);
    }

    #[test]
    fn the_cleanup_clears_the_class_and_timer() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(true);
        state.on_scroll(true);
        state.cleanup();
        assert!(state.disposed);
        assert!(!state.visible_class);
        assert_eq!(state.timer.armed_for_ms, None);
        assert!(!state.attached);
        // A disposed effect does not attach again.
        state.attach(true);
        assert!(!state.attached);
    }

    #[test]
    fn the_timer_slot_reports_whether_it_was_armed() {
        let mut timer = HideTimer::default();
        assert!(!timer.clear());
        timer.arm();
        assert_eq!(timer.armed_for_ms, Some(500));
        assert!(timer.clear());
        timer.arm();
        assert!(timer.fired());
        assert!(!timer.fired());
    }
}

#[cfg(test)]
mod use_scrollbar_visibility_depth_tests {
    use super::*;

    #[test]
    fn dispatch_routes_the_three_listeners_only() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(true);
        assert!(state.dispatch("pointerenter", true));
        assert!(state.visible_class);
        assert!(state.dispatch("pointerleave", true));
        assert_eq!(state.timer.armed_for_ms, Some(500));
        // Leaving does not remove the class until the timer fires.
        assert!(state.visible_class);
        state.hide_timer_fired();
        assert!(!state.visible_class);
        assert!(state.dispatch("scroll", true));
        assert!(state.visible_class);
        assert_eq!(state.timer.armed_for_ms, Some(500));
        assert!(!state.dispatch("click", true));
    }

    #[test]
    fn attach_frame_retries_until_the_element_appears_and_respects_disposal() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(false);
        assert!(state.attach_frame_pending);
        assert!(state.attach_frame_step(false));
        assert!(state.attach_frame_pending);
        assert!(state.attach_frame_step(true));
        assert!(state.attached);
        assert!(!state.attach_frame_pending);
        assert!(!state.attach_frame_step(false));

        let mut disposed = ScrollbarVisibilityState::default();
        disposed.attach(false);
        disposed.cleanup();
        assert!(!disposed.attach_frame_step(true));
        assert!(!disposed.attached);
    }

    #[test]
    fn show_clears_an_armed_hide_timer() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(true);
        state.hide_soon(true);
        state.show(true);
        assert_eq!(state.timer.armed_for_ms, None);
        // A hide timer callback after show does nothing.
        state.hide_timer_fired();
        assert!(state.visible_class);
    }

    #[test]
    fn cleanup_removes_the_class_even_with_a_pending_timer() {
        let mut state = ScrollbarVisibilityState::default();
        state.attach(true);
        state.hide_soon(true);
        assert!(state.visible_class == false);
        state.show(true);
        state.cleanup();
        assert!(!state.visible_class);
        assert_eq!(state.timer.armed_for_ms, None);
        assert!(state.disposed);
    }
}
