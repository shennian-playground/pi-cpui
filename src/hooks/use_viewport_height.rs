//! Translated from pi-web hooks/useViewportHeight.ts, function by function:
//! `KEYBOARD_MIN_HEIGHT_PX = 60` (the smallest visual-viewport shrink that
//! can only come from the on-screen keyboard — Safari's toolbar and safe-area
//! changes stay well below it), `shouldUseVisualViewportHeight` (false
//! without a focused editable; `scale = viewportScale > 0 ? viewportScale :
//! 1`; `innerHeight / scale - viewportHeight > 60`, so a zoomed page is not
//! mistaken for a keyboard), `hasFocusedEditableElement`
//! (`isContentEditable`, or `INPUT`, `SELECT`, `TEXTAREA`), `SETTLE_DELAYS_MS =
//! [48, 120, 240, 420, 720]` (WebKit reports the shrunken viewport only once
//! the keyboard animation finishes, and an IME candidate bar can resize it
//! with no `visualViewport` event at all), and `useViewportHeight`'s effect:
//! `update` (the keyboard decision; sets `--app-viewport-height` to
//! `${viewport.height}px` and `dataset.keyboardOpen = "true"` when open, else
//! removes both; `isUnscaled = |scale - 1| < 0.01`, `isZoomedIn = !isUnscaled
//! && scale > 1` → `dataset.zoomed = "true"` else removed; a shifted page
//! that is unscaled is scrolled back to `(0, 0)`),
//! `scheduleFrame` (one animation frame, cancelling the previous),
//! `runSettleChain` (one chain at a time — a keystroke mid-chain must not
//! restart it), `scheduleUpdate`, `onEditableActivity` (only with a focused
//! editable), the eleven listeners (`resize`/`scroll` on the viewport,
//! `resize`/`focusin`/`focusout`/`pageshow` on the window, and
//! `compositionstart`/`compositionupdate`/`compositionend`/`input`/`keyup` on
//! the document) and the cleanup that removes them, cancels the frame and the
//! timers and clears all three values.
//!
//! TODO(untranslated): `window.visualViewport`, `document.activeElement`,
//! `requestAnimationFrame`, `setTimeout`, `window.scrollTo` and
//! `document.documentElement.style`/`dataset` — DOM; the thresholds, the three
//! CSS names, the settle delays and every guard are below.

pub const MODULE: &str = "hooks/useViewportHeight.ts";

/// The smallest visual-viewport shrink that can only come from the keyboard.
pub const KEYBOARD_MIN_HEIGHT_PX: f64 = 60.0;
/// Re-read the geometry for a short while after every trigger so the layout
/// lands on the value WebKit settles on, not the mid-animation one.
pub const SETTLE_DELAYS_MS: [u64; 5] = [48, 120, 240, 420, 720];
/// The three root values the effect writes and clears.
pub const APP_VIEWPORT_HEIGHT_VAR: &str = "--app-viewport-height";
pub const KEYBOARD_OPEN_DATASET: &str = "keyboardOpen";
pub const ZOOMED_DATASET: &str = "zoomed";
/// The `"true"` the two dataset flags hold.
pub const DATASET_TRUE: &str = "true";
/// The four editable tags (`isContentEditable` covers the rest).
pub const EDITABLE_TAGS: [&str; 3] = ["INPUT", "SELECT", "TEXTAREA"];
/// The zoom comparison's tolerance: `Math.abs(scale - 1) < 0.01`.
pub const ZOOM_EPSILON: f64 = 0.01;
/// The eleven events the effect listens to.
pub const VIEWPORT_EVENTS: [&str; 2] = ["resize", "scroll"];
pub const WINDOW_EVENTS: [&str; 4] = ["resize", "focusin", "focusout", "pageshow"];
pub const EDITABLE_ACTIVITY_EVENTS: [&str; 5] = [
    "compositionstart",
    "compositionupdate",
    "compositionend",
    "input",
    "keyup",
];

/// The geometry the decision reads.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewportHeightState {
    pub has_focused_editable: bool,
    pub inner_height: f64,
    pub viewport_height: f64,
    pub viewport_scale: f64,
}

/// `shouldUseVisualViewportHeight`: the zoomed height is compared, not the raw
/// `innerHeight`.
pub fn should_use_visual_viewport_height(state: &ViewportHeightState) -> bool {
    if !state.has_focused_editable {
        return false;
    }
    let scale = if state.viewport_scale > 0.0 {
        state.viewport_scale
    } else {
        1.0
    };
    state.inner_height / scale - state.viewport_height > KEYBOARD_MIN_HEIGHT_PX
}

/// `hasFocusedEditableElement`: a content-editable element or one of the
/// three tags.
pub fn is_editable_target(tag_name: Option<&str>, is_content_editable: bool) -> bool {
    is_content_editable || tag_name.map(|tag| EDITABLE_TAGS.contains(&tag)).unwrap_or(false)
}

/// `isUnscaled`: `Math.abs(scale - 1) < 0.01`.
pub fn is_unscaled(scale: f64) -> bool {
    (scale - 1.0).abs() < ZOOM_EPSILON
}

/// `isZoomedIn`: `!isUnscaled && scale > 1`.
pub fn is_zoomed_in(scale: f64) -> bool {
    !is_unscaled(scale) && scale > 1.0
}

/// Whether the page must be put back: `pageWasShifted && isUnscaled`.
pub fn should_reset_scroll(scroll_x: f64, scroll_y: f64, scale: f64) -> bool {
    (scroll_x != 0.0 || scroll_y != 0.0) && is_unscaled(scale)
}

/// What `update` writes to the root: the keyboard height, the keyboard flag
/// and the zoomed flag.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewportWrites {
    pub app_viewport_height: Option<String>,
    pub keyboard_open: bool,
    pub zoomed: bool,
    pub reset_scroll: bool,
}

pub fn viewport_writes(state: &ViewportHeightState, scroll_x: f64, scroll_y: f64) -> ViewportWrites {
    let keyboard_open = should_use_visual_viewport_height(state);
    ViewportWrites {
        app_viewport_height: if keyboard_open {
            Some(format!("{}px", state.viewport_height))
        } else {
            None
        },
        keyboard_open,
        zoomed: is_zoomed_in(state.viewport_scale),
        reset_scroll: should_reset_scroll(scroll_x, scroll_y, state.viewport_scale),
    }
}

/// The settle chain: it runs once per trigger, and a trigger arriving while it
/// runs is ignored, not queued.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct SettleChain {
    pub running: bool,
    /// The index of the next delay to run.
    pub next_index: usize,
    /// The delays already run in this chain.
    pub ran: Vec<u64>,
}

impl SettleChain {
    /// `runSettleChain`: returns whether a chain was started (false when one
    /// is already running).
    pub fn start(&mut self) -> bool {
        if self.running {
            return false;
        }
        self.running = true;
        self.next_index = 0;
        self.ran.clear();
        true
    }

    /// One `step()`: yields the delay to wait, or `None` when the chain is
    /// done (clearing the running flag).
    pub fn next_delay(&mut self) -> Option<u64> {
        if !self.running {
            return None;
        }
        let delay = SETTLE_DELAYS_MS.get(self.next_index).copied();
        match delay {
            Some(delay) => {
                self.next_index += 1;
                self.ran.push(delay);
                Some(delay)
            }
            None => {
                self.running = false;
                None
            }
        }
    }
}

/// The viewport state: the last writes, whether a frame is pending and the
/// settle chain.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ViewportHeightEffectState {
    pub frame_pending: bool,
    pub chain: SettleChain,
    pub writes: Vec<ViewportWrites>,
    pub cleaned_up: bool,
}

impl ViewportHeightEffectState {
    /// `scheduleFrame`: one pending frame only — a new request cancels the old.
    pub fn schedule_frame(&mut self) {
        self.frame_pending = true;
    }

    /// The frame running `update`.
    pub fn run_frame(&mut self, state: &ViewportHeightState, scroll_x: f64, scroll_y: f64) -> Option<ViewportWrites> {
        if !self.frame_pending {
            return None;
        }
        self.frame_pending = false;
        let writes = viewport_writes(state, scroll_x, scroll_y);
        self.writes.push(writes.clone());
        Some(writes)
    }

    /// `scheduleUpdate`: a frame and a settle chain.
    pub fn schedule_update(&mut self) -> bool {
        self.schedule_frame();
        self.chain.start()
    }

    /// `onEditableActivity`: only while an editable is focused.
    pub fn on_editable_activity(&mut self, has_focused_editable: bool) -> bool {
        if !has_focused_editable {
            return false;
        }
        self.schedule_update();
        true
    }

    /// The cleanup: the frame and the chain stop, and all three root values
    /// clear.
    pub fn cleanup(&mut self) {
        self.cleaned_up = true;
        self.frame_pending = false;
        self.chain.running = false;
        self.writes.push(ViewportWrites {
            app_viewport_height: None,
            keyboard_open: false,
            zoomed: false,
            reset_scroll: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_thresholds_match_source() {
        assert_eq!(KEYBOARD_MIN_HEIGHT_PX, 60.0);
        assert_eq!(SETTLE_DELAYS_MS, [48, 120, 240, 420, 720]);
        assert_eq!(APP_VIEWPORT_HEIGHT_VAR, "--app-viewport-height");
        assert_eq!(KEYBOARD_OPEN_DATASET, "keyboardOpen");
        assert_eq!(ZOOMED_DATASET, "zoomed");
        assert_eq!(EDITABLE_TAGS, ["INPUT", "SELECT", "TEXTAREA"]);
        assert_eq!(ZOOM_EPSILON, 0.01);
        assert_eq!(VIEWPORT_EVENTS, ["resize", "scroll"]);
        assert_eq!(
            WINDOW_EVENTS,
            ["resize", "focusin", "focusout", "pageshow"]
        );
        assert_eq!(EDITABLE_ACTIVITY_EVENTS.len(), 5);
    }

    #[test]
    fn the_keyboard_rule_matches_source() {
        // A 300 px shrink with a focused textarea is the keyboard.
        let state = ViewportHeightState {
            has_focused_editable: true,
            inner_height: 800.0,
            viewport_height: 500.0,
            viewport_scale: 1.0,
        };
        assert!(should_use_visual_viewport_height(&state));
        // 60 px exactly is not more than 60.
        let state = ViewportHeightState {
            viewport_height: 740.0,
            ..state
        };
        assert!(!should_use_visual_viewport_height(&state));
        // No editable focused: never.
        let state = ViewportHeightState {
            has_focused_editable: false,
            ..state
        };
        assert!(!should_use_visual_viewport_height(&state));
    }

    #[test]
    fn a_zoomed_page_is_not_a_keyboard() {
        // The page is pinched to 2x: innerHeight/scale is 400, matching the viewport.
        let state = ViewportHeightState {
            has_focused_editable: true,
            inner_height: 800.0,
            viewport_height: 400.0,
            viewport_scale: 2.0,
        };
        assert!(!should_use_visual_viewport_height(&state));
        // A zero scale reads as 1.
        let state = ViewportHeightState {
            viewport_scale: 0.0,
            viewport_height: 400.0,
            ..state
        };
        assert!(should_use_visual_viewport_height(&state));
    }

    #[test]
    fn zoom_and_scroll_rules_match_source() {
        assert!(is_unscaled(1.0));
        assert!(is_unscaled(1.005));
        assert!(!is_unscaled(1.02));
        assert!(is_zoomed_in(1.5));
        assert!(!is_zoomed_in(1.0));
        assert!(!is_zoomed_in(0.8));
        assert!(should_reset_scroll(0.0, 12.0, 1.0));
        assert!(!should_reset_scroll(0.0, 0.0, 1.0));
        // A zoomed page pans its own viewport and is left alone.
        assert!(!should_reset_scroll(0.0, 12.0, 2.0));
        assert!(is_editable_target(Some("TEXTAREA"), false));
        assert!(is_editable_target(Some("DIV"), true));
        assert!(!is_editable_target(Some("DIV"), false));
        assert!(!is_editable_target(None, false));
    }
}

#[cfg(test)]
mod use_viewport_height_extra_tests {
    use super::*;

    fn keyboard_state() -> ViewportHeightState {
        ViewportHeightState {
            has_focused_editable: true,
            inner_height: 800.0,
            viewport_height: 500.0,
            viewport_scale: 1.0,
        }
    }

    #[test]
    fn with_the_keyboard_open_the_height_and_flag_are_written() {
        let state = keyboard_state();
        assert_eq!(
            viewport_writes(&state, 0.0, 0.0),
            ViewportWrites {
                app_viewport_height: Some("500px".to_string()),
                keyboard_open: true,
                zoomed: false,
                reset_scroll: false
            }
        );
    }

    #[test]
    fn without_the_keyboard_both_values_are_cleared() {
        let state = ViewportHeightState {
            has_focused_editable: false,
            ..keyboard_state()
        };
        assert_eq!(
            viewport_writes(&state, 0.0, 0.0),
            ViewportWrites {
                app_viewport_height: None,
                keyboard_open: false,
                zoomed: false,
                reset_scroll: false
            }
        );
    }

    #[test]
    fn a_zoomed_in_page_sets_the_zoomed_flag_and_keeps_its_scroll() {
        let state = ViewportHeightState {
            viewport_scale: 1.5,
            ..keyboard_state()
        };
        let writes = viewport_writes(&state, 10.0, 100.0);
        assert!(writes.zoomed);
        assert!(!writes.reset_scroll);
    }

    #[test]
    fn the_settle_chain_runs_once_per_trigger() {
        let mut chain = SettleChain::default();
        assert!(chain.start());
        // A keystroke mid-chain does not restart it.
        assert!(!chain.start());
        let mut delays = Vec::new();
        while let Some(delay) = chain.next_delay() {
            delays.push(delay);
        }
        assert_eq!(delays, vec![48, 120, 240, 420, 720]);
        assert!(!chain.running);
        // A new trigger after it finished starts a fresh chain.
        assert!(chain.start());
        assert_eq!(chain.next_delay(), Some(48));
    }

    #[test]
    fn the_frame_rule_matches_source() {
        let mut state = ViewportHeightEffectState::default();
        // Nothing scheduled: the frame does nothing.
        assert!(state
            .run_frame(&keyboard_state(), 0.0, 0.0)
            .is_none());
        assert!(state.schedule_update());
        // A second schedule while one is pending still runs the single frame
        // and does not restart the settle chain.
        assert!(!state.schedule_update());
        let writes = state.run_frame(&keyboard_state(), 0.0, 0.0).unwrap();
        assert!(writes.keyboard_open);
        // A second frame run without a schedule does nothing.
        assert!(state
            .run_frame(&keyboard_state(), 0.0, 0.0)
            .is_none());
    }

    #[test]
    fn editable_activity_needs_a_focused_editable() {
        let mut state = ViewportHeightEffectState::default();
        assert!(!state.on_editable_activity(false));
        assert!(!state.frame_pending);
        assert!(state.on_editable_activity(true));
        assert!(state.frame_pending);
    }

    #[test]
    fn the_cleanup_clears_all_three_values() {
        let mut state = ViewportHeightEffectState::default();
        state.schedule_update();
        state.run_frame(&keyboard_state(), 0.0, 0.0);
        state.cleanup();
        assert!(state.cleaned_up);
        assert!(!state.frame_pending);
        assert!(!state.chain.running);
        let last = state.writes.last().unwrap();
        assert_eq!(last.app_viewport_height, None);
        assert!(!last.keyboard_open);
        assert!(!last.zoomed);
    }
}
