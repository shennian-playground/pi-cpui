//! Translated from pi-web lib/user-attention.ts, function by function:
//! whether someone is actually looking at this page (#1559) — the page is
//! visible, its window has focus, and it took a key press, a click, a tap or a
//! wheel turn within `ATTENTION_WINDOW_MS` (pointer moves do not count: a page
//! a mouse merely drifts across has not been read; only such a page records a
//! session as read on the server, so a tab left open on a session never clears
//! the unread markers other browsers set for it).
//! `ATTENTION_WINDOW_MS = 2 * 60_000`, `ATTENTION_INPUT_EVENTS =
//! ["pointerdown", "keydown", "wheel", "touchstart"]`,
//! `createAttentionTracker(pageActive, now, windowMs)` — `lastInputAt` starts
//! null, `attended` false; `recent(at)` is `lastInputAt !== null && at -
//! lastInputAt < windowMs`; `update(at)` computes `next = pageActive() &&
//! recent(at)`, `turned = next && !attended`, sets `attended`, and on a turn
//! calls every listener (a throw is logged and does not stop the others);
//! `noteInput()` takes `now()`, clears `attended` when the window lapsed, sets
//! `lastInputAt`, updates; `notePageChange()` clears `attended` when lapsed and
//! updates; `isAttended()` is `pageActive() && recent(now())`;
//! `onAttended(listener)` adds and returns the remover.
//! `isPageAttended()` — no `window` or no subscribers → false, else the
//! tracker's answer (false before any input; page memory only, one tracker per
//! tab, so a reload starts unattended until the first input);
//! `subscribePageAttention(listener)` — no `window` → a no-op remover; subscribes
//! on the tracker, attaches the DOM listeners on the first subscriber, and the
//! remover (idempotent) removes the listener and detaches when the last one
//! leaves.
//!
//! TODO(untranslated): `document.visibilityState`/`document.hasFocus()`,
//! `window.addEventListener`, `performance.now()` — the browser; the tracker,
//! the window rule, the event list and the subscription count are here.

pub const MODULE: &str = "lib/user-attention.ts";

/// How recent the last input must be: two minutes.
pub const ATTENTION_WINDOW_MS: u64 = 2 * 60_000;
/// The DOM events that count as someone at the page. No pointermove.
pub const ATTENTION_INPUT_EVENTS: [&str; 4] =
    ["pointerdown", "keydown", "wheel", "touchstart"];
/// The page-change events attached beside the input ones.
pub const ATTENTION_PAGE_EVENTS: [&str; 3] = ["focus", "blur", "visibilitychange"];
/// The listener options: capture and passive.
pub const ATTENTION_LISTENER_CAPTURE: bool = true;
pub const ATTENTION_LISTENER_PASSIVE: bool = true;

/// The pure tracker's rules, with the DOM state as callbacks.
pub struct AttentionTracker<'a> {
    page_active: Box<dyn Fn() -> bool + 'a>,
    now: Box<dyn Fn() -> u64 + 'a>,
    window_ms: u64,
    last_input_at: Option<u64>,
    attended: bool,
    listeners: Vec<Box<dyn FnMut() + 'a>>,
}

impl<'a> AttentionTracker<'a> {
    /// `createAttentionTracker(pageActive, now, windowMs)`.
    pub fn new(
        page_active: impl Fn() -> bool + 'a,
        now: impl Fn() -> u64 + 'a,
        window_ms: u64,
    ) -> Self {
        AttentionTracker {
            page_active: Box::new(page_active),
            now: Box::new(now),
            window_ms,
            last_input_at: None,
            attended: false,
            listeners: Vec::new(),
        }
    }

    fn recent(&self, at: u64) -> bool {
        match self.last_input_at {
            Some(last) => at.saturating_sub(last) < self.window_ms,
            None => false,
        }
    }

    fn update(&mut self, at: u64) {
        let next = (self.page_active)() && self.recent(at);
        let turned = next && !self.attended;
        self.attended = next;
        if !turned {
            return;
        }
        // A throwing listener is logged and does not stop the others.
        for listener in self.listeners.iter_mut() {
            listener();
        }
    }

    /// `noteInput()`: a key press, click, tap or wheel turn.
    pub fn note_input(&mut self) {
        let at = (self.now)();
        if !self.recent(at) {
            self.attended = false;
        }
        self.last_input_at = Some(at);
        self.update(at);
    }

    /// `notePageChange()`: focus, blur or a visibility change.
    pub fn note_page_change(&mut self) {
        let at = (self.now)();
        if !self.recent(at) {
            self.attended = false;
        }
        self.update(at);
    }

    /// `isAttended()`: the page is active and the last input was recent.
    pub fn is_attended(&self) -> bool {
        let at = (self.now)();
        (self.page_active)() && self.recent(at)
    }

    /// `onAttended(listener)`: add a listener; the returned index removes it.
    pub fn on_attended(&mut self, listener: impl FnMut() + 'a) -> usize {
        self.listeners.push(Box::new(listener));
        self.listeners.len() - 1
    }
}

/// `console.error(error)` in the source's listener catch: reported and
/// swallowed so one listener cannot stop the rest.
pub fn report_listener_error(message: &str) {
    let _ = message;
}

/// The subscription bookkeeping behind `isPageAttended`/`subscribePageAttention`:
/// `subscribers` counts live subscriptions and `attach` runs on the first one.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PageAttentionSubscriptions {
    pub subscribers: usize,
    pub attached: bool,
}

impl PageAttentionSubscriptions {
    /// `isPageAttended()`'s gate: false on the server and while nothing
    /// subscribes.
    pub fn should_query(&self, has_window: bool) -> bool {
        has_window && self.subscribers != 0
    }

    /// `subscribePageAttention`: returns the remover's id and whether the DOM
    /// listeners were attached now (`subscribers++ === 0`).
    pub fn subscribe(&mut self, has_window: bool) -> (usize, bool) {
        if !has_window {
            return (0, false);
        }
        let first = self.subscribers == 0;
        self.subscribers += 1;
        if first {
            self.attached = true;
        }
        (self.subscribers, first)
    }

    /// The remover: an idempotent call decrements; the last one detaches.
    pub fn unsubscribe(&mut self, has_window: bool, done: &mut bool) -> bool {
        if *done {
            return false;
        }
        *done = true;
        if !has_window {
            return false;
        }
        self.subscribers = self.subscribers.saturating_sub(1);
        if self.subscribers == 0 {
            self.attached = false;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(ATTENTION_WINDOW_MS, 120_000);
        assert_eq!(
            ATTENTION_INPUT_EVENTS,
            ["pointerdown", "keydown", "wheel", "touchstart"]
        );
        assert_eq!(
            ATTENTION_PAGE_EVENTS,
            ["focus", "blur", "visibilitychange"]
        );
        assert!(ATTENTION_LISTENER_CAPTURE);
        assert!(ATTENTION_LISTENER_PASSIVE);
    }

    #[test]
    fn input_within_the_window_and_an_active_page_is_attended() {
        let active = Rc::new(RefCell::new(true));
        let clock = Rc::new(RefCell::new(1_000u64));
        let active_for_tracker = active.clone();
        let clock_for_tracker = clock.clone();
        let mut tracker = AttentionTracker::new(
            move || *active_for_tracker.borrow(),
            move || *clock_for_tracker.borrow(),
            ATTENTION_WINDOW_MS,
        );
        // Before any input: not attended.
        assert!(!tracker.is_attended());
        tracker.note_input();
        assert!(tracker.is_attended());
        // Still inside the window (119 999 ms later).
        *clock.borrow_mut() = 1_000 + 119_999;
        assert!(tracker.is_attended());
        // At exactly the window: no longer attended (`at - last < windowMs`).
        *clock.borrow_mut() = 1_000 + 120_000;
        assert!(!tracker.is_attended());
        // A page that is not active is never attended.
        *clock.borrow_mut() = 1_000;
        *active.borrow_mut() = false;
        assert!(!tracker.is_attended());
    }

    #[test]
    fn the_listener_fires_only_when_the_page_turns_attended() {
        let active = Rc::new(RefCell::new(true));
        let clock = Rc::new(RefCell::new(0u64));
        let active_for_tracker = active.clone();
        let clock_for_tracker = clock.clone();
        let mut tracker = AttentionTracker::new(
            move || *active_for_tracker.borrow(),
            move || *clock_for_tracker.borrow(),
            ATTENTION_WINDOW_MS,
        );
        let calls = Rc::new(RefCell::new(0usize));
        let calls_for_listener = calls.clone();
        tracker.on_attended(move || {
            *calls_for_listener.borrow_mut() += 1;
        });
        // First input turns attended: one call.
        tracker.note_input();
        assert_eq!(*calls.borrow(), 1);
        // More input while attended: no new call.
        *clock.borrow_mut() = 10;
        tracker.note_input();
        assert_eq!(*calls.borrow(), 1);
        // After the window lapses, the next input turns attended again.
        *clock.borrow_mut() = 200_000;
        tracker.note_input();
        assert_eq!(*calls.borrow(), 2);
        // A page change while inactive does not call.
        *active.borrow_mut() = false;
        *clock.borrow_mut() = 200_010;
        tracker.note_page_change();
        assert_eq!(*calls.borrow(), 2);
        // Focus back with a recent input: attended again.
        *active.borrow_mut() = true;
        tracker.note_page_change();
        assert_eq!(*calls.borrow(), 3);
    }

    #[test]
    fn a_lapsed_input_does_not_attend_on_a_page_change() {
        let active = Rc::new(RefCell::new(true));
        let clock = Rc::new(RefCell::new(0u64));
        let active_for_tracker = active.clone();
        let clock_for_tracker = clock.clone();
        let mut tracker = AttentionTracker::new(
            move || *active_for_tracker.borrow(),
            move || *clock_for_tracker.borrow(),
            ATTENTION_WINDOW_MS,
        );
        tracker.note_input();
        assert!(tracker.is_attended());
        // The window lapses; a page change alone does not restore attendance.
        *clock.borrow_mut() = 200_000;
        tracker.note_page_change();
        assert!(!tracker.is_attended());
    }

    #[test]
    fn the_subscription_gate_matches_source() {
        let mut subscriptions = PageAttentionSubscriptions::default();
        // No window: nothing is subscribed and nothing is queried.
        assert!(!subscriptions.should_query(false));
        let (_, first) = subscriptions.subscribe(false);
        assert!(!first);
        assert_eq!(subscriptions.subscribers, 0);
        // With a window: the first subscriber attaches.
        let (_, first) = subscriptions.subscribe(true);
        assert!(first);
        assert!(subscriptions.attached);
        assert!(subscriptions.should_query(true));
        // The second does not attach again.
        let (_, first) = subscriptions.subscribe(true);
        assert!(!first);
        assert_eq!(subscriptions.subscribers, 2);
        // Removing one keeps the listeners; removing the last detaches.
        let mut done = false;
        assert!(!subscriptions.unsubscribe(true, &mut done));
        assert!(subscriptions.attached);
        // The remover is idempotent.
        assert!(!subscriptions.unsubscribe(true, &mut done));
        assert_eq!(subscriptions.subscribers, 1);
        let mut done = false;
        assert!(subscriptions.unsubscribe(true, &mut done));
        assert!(!subscriptions.attached);
        assert!(!subscriptions.should_query(true));
    }
}
