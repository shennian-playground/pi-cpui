//! Translated from pi-web hooks/useTranscriptScroll.ts, function by function:
//! the states and refs (`promptAnchorActive`, `showScrollToBottom`,
//! `initialScrollDoneRef` starting at `deferInitialScroll`, `lastUserMsgRef`,
//! `pendingScrollToUserRef`, `isNearBottomRef` starting true,
//! `previousScrollTopRef`, `liveFollowFrameRef`, `scrollContainerRef`),
//! `cancelLiveFollow`, `scrollToBottom(behavior = "smooth")` (scrolls the
//! container itself, never a sentinel — that would propagate to every
//! scrollable ancestor and on mobile jump the whole app — then records
//! `previousScrollTop`), `scrollToLatest` (`isNearBottom = true` before the
//! smooth scroll, so the live follow attaches now: "a smooth scroll ends where
//! the bottom was when it started"), `followLiveOutput` (only when nothing is
//! pending, the reader is near the bottom and no frame is queued; the frame
//! re-checks `isNearBottom` before `scrollToBottom("auto")`), `anchorPrompt`,
//! `scrollToMessage(element, viewportOffset = 16)` (cancel the follow, mark the
//! initial scroll done, clear the pending flag and the anchor, set
//! `isNearBottom = false`, scroll to `elementTop - containerTop + scrollTop -
//! viewportOffset` with `behavior: "instant"`), `scrollUserMsgToTop` (the
//! absolute top of the last user message, clamped to `[0, maxScrollTop]` after
//! subtracting 16, `maxScrollTop = max(0, scrollHeight - clientHeight)`),
//! `handleScrollPositionChange` (`getLiveFollowAttached(wasAttached,
//! previousScrollTop, scrollTop, clientHeight, scrollHeight, running ?
//! CHAT_SCROLL_REATTACH_TOLERANCE : CHAT_SCROLL_TAIL_TOLERANCE)`;
//! `shouldShowScrollToLatest`; re-attaching during a run scrolls to the bottom
//! at once, losing the attachment cancels the follow), the scroll listener
//! effect, the anchor-clearing effect on `!agentRunning`, and the layout
//! effect on `messageCount` (a pending prompt scrolls the user message to the
//! top and marks the initial scroll done; otherwise the first jump is
//! `scrollToBottom("instant")`; otherwise an idle, near-bottom reader follows
//! with `scrollToBottom("auto")`).
//!
//! TODO(untranslated): `scrollTo`, `getBoundingClientRect`, `scrollHeight`/
//! `clientHeight`/`scrollTop`, `requestAnimationFrame` and the scroll listener
//! — DOM; the arithmetic, the tolerances and every guard are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect`/`useLayoutEffect` —
//! React; the state machine is `TranscriptScrollState`.
//! Integration: `CHAT_SCROLL_REATTACH_TOLERANCE`, `CHAT_SCROLL_TAIL_TOLERANCE`,
//! `getLiveFollowAttached` and `shouldShowScrollToLatest` live in
//! lib/chat-lazy-load.ts (another line); the two tolerance values are
//! parameters here.

pub const MODULE: &str = "hooks/useTranscriptScroll.ts";

/// The behaviour strings the scroll calls use.
pub const SCROLL_BEHAVIOR_SMOOTH: &str = "smooth";
pub const SCROLL_BEHAVIOR_AUTO: &str = "auto";
pub const SCROLL_BEHAVIOR_INSTANT: &str = "instant";
/// The margin `scrollToMessage` leaves above the message.
pub const SCROLL_MESSAGE_VIEWPORT_OFFSET: f64 = 16.0;
/// The margin `scrollUserMsgToTop` leaves above the prompt.
pub const SCROLL_USER_MSG_TOP_OFFSET: f64 = 16.0;

/// `scrollUserMsgToTop`'s target: `Math.min(Math.max(0, elAbsTop - 16),
/// maxScrollTop)` where `maxScrollTop = Math.max(0, scrollHeight - clientHeight)`.
pub fn user_msg_scroll_target(element_abs_top: f64, scroll_height: f64, client_height: f64) -> f64 {
    let max_scroll_top = (scroll_height - client_height).max(0.0);
    (element_abs_top - SCROLL_USER_MSG_TOP_OFFSET)
        .max(0.0)
        .min(max_scroll_top)
}

/// `scrollToMessage`'s target: `elementTop - containerTop + scrollTop -
/// viewportOffset`.
pub fn message_scroll_target(
    element_top: f64,
    container_top: f64,
    scroll_top: f64,
    viewport_offset: f64,
) -> f64 {
    element_top - container_top + scroll_top - viewport_offset
}

/// `followLiveOutput`'s guard, all three conditions.
pub fn follow_live_output_allowed(
    pending_scroll_to_user: bool,
    is_near_bottom: bool,
    frame_queued: bool,
) -> bool {
    !pending_scroll_to_user && is_near_bottom && !frame_queued
}

/// The frame's own re-check before scrolling.
pub fn follow_frame_scrolls(is_near_bottom: bool) -> bool {
    is_near_bottom
}

/// The tolerance `handleScrollPositionChange` passes: reattach while running,
/// tail otherwise.
pub fn live_follow_tolerance(agent_running: bool, reattach: f64, tail: f64) -> f64 {
    if agent_running {
        reattach
    } else {
        tail
    }
}

/// What `handleScrollPositionChange` does after the attached check: follow at
/// once on a re-attach during a run, cancel the follow when it is lost, or
/// neither.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollAction {
    None,
    ScrollToBottomAuto,
    CancelFollow,
}

pub fn scroll_position_action(was_attached: bool, is_attached: bool, agent_running: bool) -> ScrollAction {
    if !was_attached && is_attached && agent_running {
        ScrollAction::ScrollToBottomAuto
    } else if !is_attached {
        ScrollAction::CancelFollow
    } else {
        ScrollAction::None
    }
}

/// The layout effect's decision on `messageCount` > 0, in the source's order:
/// a pending prompt, then the first jump, then an idle near-bottom follow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutScroll {
    /// Nothing happens (`messageCount === 0`, or no branch matched).
    None,
    ScrollUserMsgToTop,
    FirstJumpInstant,
    FollowAuto,
}

pub fn layout_scroll_decision(
    message_count: usize,
    pending_scroll_to_user: bool,
    initial_scroll_done: bool,
    agent_running: bool,
    is_near_bottom: bool,
) -> LayoutScroll {
    if message_count == 0 {
        return LayoutScroll::None;
    }
    if pending_scroll_to_user {
        return LayoutScroll::ScrollUserMsgToTop;
    }
    if !initial_scroll_done {
        return LayoutScroll::FirstJumpInstant;
    }
    if !agent_running && is_near_bottom {
        return LayoutScroll::FollowAuto;
    }
    LayoutScroll::None
}

/// The hook's state.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TranscriptScrollState {
    pub prompt_anchor_active: bool,
    pub show_scroll_to_bottom: bool,
    pub initial_scroll_done: bool,
    pub pending_scroll_to_user: bool,
    pub is_near_bottom: bool,
    pub previous_scroll_top: f64,
    pub live_follow_frame: bool,
    /// Where the container's `scrollTop` sits after the last scroll call.
    pub scroll_top: f64,
    pub scroll_height: f64,
    pub client_height: f64,
}

impl TranscriptScrollState {
    /// The hook's initial refs for `deferInitialScroll`.
    pub fn new(defer_initial_scroll: bool) -> Self {
        Self {
            initial_scroll_done: defer_initial_scroll,
            is_near_bottom: true,
            ..Default::default()
        }
    }

    /// `cancelLiveFollow`.
    pub fn cancel_live_follow(&mut self) {
        self.live_follow_frame = false;
    }

    /// `scrollToBottom(behavior)`: the container scrolls to its own
    /// `scrollHeight`, and `previousScrollTop` records where it landed.
    pub fn scroll_to_bottom(&mut self, behavior: &'static str) -> &'static str {
        // The browser clamps `scrollTo({ top: scrollHeight })` to the maximum
        // scroll position (`scrollHeight - clientHeight`, never below 0).
        let max_scroll_top = (self.scroll_height - self.client_height).max(0.0);
        self.scroll_top = self.scroll_height.min(max_scroll_top).max(0.0);
        self.previous_scroll_top = self.scroll_top;
        behavior
    }

    /// `scrollToLatest`: attach first, then a smooth scroll.
    pub fn scroll_to_latest(&mut self) -> &'static str {
        self.is_near_bottom = true;
        self.scroll_to_bottom(SCROLL_BEHAVIOR_SMOOTH)
    }

    /// `followLiveOutput`: queue one frame when allowed.
    pub fn follow_live_output(&mut self) -> bool {
        if !follow_live_output_allowed(
            self.pending_scroll_to_user,
            self.is_near_bottom,
            self.live_follow_frame,
        ) {
            return false;
        }
        self.live_follow_frame = true;
        true
    }

    /// The queued frame running: scrolls only if still near the bottom.
    pub fn follow_frame(&mut self) -> bool {
        self.live_follow_frame = false;
        if follow_frame_scrolls(self.is_near_bottom) {
            self.scroll_to_bottom(SCROLL_BEHAVIOR_AUTO);
            true
        } else {
            false
        }
    }

    /// `anchorPrompt`.
    pub fn anchor_prompt(&mut self) {
        self.pending_scroll_to_user = true;
        self.prompt_anchor_active = true;
    }

    /// `scrollToMessage(elementTop, containerTop, viewportOffset)`.
    pub fn scroll_to_message(&mut self, element_top: f64, container_top: f64, viewport_offset: f64) {
        self.cancel_live_follow();
        self.initial_scroll_done = true;
        self.pending_scroll_to_user = false;
        self.is_near_bottom = false;
        self.prompt_anchor_active = false;
        self.scroll_top =
            message_scroll_target(element_top, container_top, self.scroll_top, viewport_offset);
        self.previous_scroll_top = self.scroll_top;
    }

    /// `scrollUserMsgToTop(elementAbsTop)`.
    pub fn scroll_user_msg_to_top(&mut self, element_abs_top: f64) {
        let target = user_msg_scroll_target(element_abs_top, self.scroll_height, self.client_height);
        self.cancel_live_follow();
        self.is_near_bottom = true;
        self.previous_scroll_top = target;
        self.scroll_top = target;
    }

    /// `handleScrollPositionChange`: the attach decision, the button's state
    /// and the follow action. `attached` is the caller's
    /// `getLiveFollowAttached(...)` answer for the new position;
    /// `should_show` is `shouldShowScrollToLatest(...)`'s.
    pub fn on_scroll(&mut self, scroll_top: f64, attached: bool, should_show: bool, agent_running: bool) -> ScrollAction {
        let was_attached = self.is_near_bottom;
        self.is_near_bottom = attached;
        self.previous_scroll_top = scroll_top;
        self.scroll_top = scroll_top;
        // `setShowScrollToBottom((previous) => previous === shouldShow ? previous : shouldShow)`:
        // only a change writes.
        if self.show_scroll_to_bottom != should_show {
            self.show_scroll_to_bottom = should_show;
        }
        let action = scroll_position_action(was_attached, attached, agent_running);
        match action {
            ScrollAction::ScrollToBottomAuto => {
                self.scroll_to_bottom(SCROLL_BEHAVIOR_AUTO);
            }
            ScrollAction::CancelFollow => self.cancel_live_follow(),
            ScrollAction::None => {}
        }
        action
    }

    /// The `!agentRunning` effect: the anchor clears.
    pub fn running_settled(&mut self, agent_running: bool) {
        if !agent_running {
            self.prompt_anchor_active = false;
        }
    }

    /// The layout effect on `messageCount`; returns what it decided and
    /// applies it.
    pub fn layout(&mut self, message_count: usize, agent_running: bool, element_abs_top: f64) -> LayoutScroll {
        let decision = layout_scroll_decision(
            message_count,
            self.pending_scroll_to_user,
            self.initial_scroll_done,
            agent_running,
            self.is_near_bottom,
        );
        match decision {
            LayoutScroll::None => {}
            LayoutScroll::ScrollUserMsgToTop => {
                self.pending_scroll_to_user = false;
                self.initial_scroll_done = true;
                self.scroll_user_msg_to_top(element_abs_top);
            }
            LayoutScroll::FirstJumpInstant => {
                self.initial_scroll_done = true;
                self.scroll_to_bottom(SCROLL_BEHAVIOR_INSTANT);
            }
            LayoutScroll::FollowAuto => {
                self.scroll_to_bottom(SCROLL_BEHAVIOR_AUTO);
            }
        }
        decision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(SCROLL_BEHAVIOR_SMOOTH, "smooth");
        assert_eq!(SCROLL_BEHAVIOR_AUTO, "auto");
        assert_eq!(SCROLL_BEHAVIOR_INSTANT, "instant");
        assert_eq!(SCROLL_MESSAGE_VIEWPORT_OFFSET, 16.0);
        assert_eq!(SCROLL_USER_MSG_TOP_OFFSET, 16.0);
    }

    #[test]
    fn the_scroll_targets_match_source() {
        // A prompt 100 px above the top lands 16 px below the top edge.
        assert_eq!(user_msg_scroll_target(100.0, 2000.0, 400.0), 84.0);
        // Near the very top it clamps at 0.
        assert_eq!(user_msg_scroll_target(5.0, 2000.0, 400.0), 0.0);
        // Near the very bottom it clamps at the maximum scroll.
        assert_eq!(user_msg_scroll_target(1990.0, 2000.0, 400.0), 1600.0);
        // Content shorter than the box never scrolls.
        assert_eq!(user_msg_scroll_target(100.0, 200.0, 400.0), 0.0);

        assert_eq!(message_scroll_target(500.0, 100.0, 200.0, 16.0), 584.0);
    }
}

#[cfg(test)]
mod use_transcript_scroll_extra_tests {
    use super::*;

    #[test]
    fn the_first_jump_runs_once() {
        let mut state = TranscriptScrollState::new(false);
        assert!(!state.initial_scroll_done);
        state.scroll_height = 1500.0;
        state.client_height = 500.0;
        assert_eq!(state.layout(3, false, 0.0), LayoutScroll::FirstJumpInstant);
        assert_eq!(state.scroll_top, 1000.0);
        assert!(state.initial_scroll_done);
        // Later message counts follow only when idle and near the bottom.
        assert_eq!(state.layout(4, true, 0.0), LayoutScroll::None);
        assert_eq!(state.layout(4, false, 0.0), LayoutScroll::FollowAuto);
    }

    #[test]
    fn a_deferred_start_skips_the_jump() {
        let mut state = TranscriptScrollState::new(true);
        assert!(state.initial_scroll_done);
        // A saved position will be restored: no jump, and a running agent
        // means no follow either.
        assert_eq!(state.layout(3, true, 0.0), LayoutScroll::None);
        assert_eq!(state.scroll_top, 0.0);
    }

    #[test]
    fn a_sent_prompt_is_anchored_at_the_top() {
        let mut state = TranscriptScrollState::new(false);
        state.scroll_height = 2000.0;
        state.client_height = 400.0;
        state.anchor_prompt();
        assert!(state.prompt_anchor_active);
        assert!(state.pending_scroll_to_user);
        let decision = state.layout(5, true, 1000.0);
        assert_eq!(decision, LayoutScroll::ScrollUserMsgToTop);
        assert_eq!(state.scroll_top, 984.0);
        assert!(state.initial_scroll_done);
        assert!(!state.pending_scroll_to_user);
        // The anchor lasts while the agent runs, and clears when it settles.
        assert!(state.prompt_anchor_active);
        state.running_settled(true);
        assert!(state.prompt_anchor_active);
        state.running_settled(false);
        assert!(!state.prompt_anchor_active);
    }

    #[test]
    fn live_output_follows_only_a_near_bottom_reader() {
        let mut state = TranscriptScrollState::new(true);
        state.scroll_height = 1000.0;
        assert!(state.follow_live_output());
        assert!(state.live_follow_frame);
        // A second call while the frame is queued does nothing.
        assert!(!state.follow_live_output());
        assert!(state.follow_frame());
        assert_eq!(state.scroll_top, 1000.0);

        // Scrolled away: no follow.
        state.is_near_bottom = false;
        assert!(!state.follow_live_output());
        // A pending prompt scroll wins over the follow.
        state.is_near_bottom = true;
        state.anchor_prompt();
        assert!(!state.follow_live_output());
    }

    #[test]
    fn the_follow_frame_rechecks_the_bottom() {
        let mut state = TranscriptScrollState::new(true);
        state.follow_live_output();
        state.is_near_bottom = false;
        assert!(!state.follow_frame());
        assert!(!state.live_follow_frame);
    }

    #[test]
    fn scroll_to_latest_attaches_before_the_smooth_scroll() {
        let mut state = TranscriptScrollState::new(true);
        state.scroll_height = 1000.0;
        state.is_near_bottom = false;
        let behavior = state.scroll_to_latest();
        assert_eq!(behavior, "smooth");
        assert!(state.is_near_bottom);
        assert_eq!(state.previous_scroll_top, 1000.0);
    }

    #[test]
    fn scroll_to_message_detaches_and_cancels_the_follow() {
        let mut state = TranscriptScrollState::new(true);
        state.anchor_prompt();
        state.follow_live_output();
        state.scroll_top = 200.0;
        state.scroll_to_message(500.0, 100.0, 16.0);
        assert!(!state.live_follow_frame);
        assert!(!state.is_near_bottom);
        assert!(!state.prompt_anchor_active);
        assert!(!state.pending_scroll_to_user);
        assert_eq!(state.scroll_top, 584.0);
        assert_eq!(state.previous_scroll_top, 584.0);
    }

    #[test]
    fn reattaching_during_a_run_scrolls_to_the_bottom() {
        let mut state = TranscriptScrollState::new(true);
        state.scroll_height = 1000.0;
        state.is_near_bottom = false;
        let action = state.on_scroll(600.0, true, true, true);
        assert_eq!(action, ScrollAction::ScrollToBottomAuto);
        assert_eq!(state.scroll_top, 1000.0);
        assert!(state.show_scroll_to_bottom);
        // Not running: reattaching does not force a scroll.
        let mut idle = TranscriptScrollState::new(true);
        idle.is_near_bottom = false;
        assert_eq!(idle.on_scroll(600.0, true, false, false), ScrollAction::None);
        // Losing the attachment cancels the follow.
        let mut lost = TranscriptScrollState::new(true);
        lost.live_follow_frame = true;
        assert_eq!(lost.on_scroll(100.0, false, true, true), ScrollAction::CancelFollow);
        assert!(!lost.live_follow_frame);
    }

    #[test]
    fn the_tolerance_switches_with_the_run() {
        assert_eq!(live_follow_tolerance(true, 120.0, 40.0), 120.0);
        assert_eq!(live_follow_tolerance(false, 120.0, 40.0), 40.0);
    }

    #[test]
    fn an_empty_transcript_scrolls_nothing() {
        let mut state = TranscriptScrollState::new(false);
        assert_eq!(state.layout(0, false, 0.0), LayoutScroll::None);
        assert!(!state.initial_scroll_done);
    }
}

#[cfg(test)]
mod use_transcript_scroll_depth_tests {
    use super::*;

    #[test]
    fn message_scroll_target_uses_element_minus_container_plus_scroll() {
        // 500 - 100 + 200 - 16 = 584; a different containerTop/scrollTop pair
        // with the same sum still distinguishes the signs.
        assert_eq!(message_scroll_target(500.0, 100.0, 200.0, 16.0), 584.0);
        assert_eq!(message_scroll_target(500.0, 100.0, 0.0, 16.0), 384.0);
        assert_eq!(message_scroll_target(100.0, 300.0, 400.0, 16.0), 184.0);
        assert_eq!(message_scroll_target(0.0, 0.0, 0.0, 16.0), -16.0);
    }

    #[test]
    fn scroll_to_bottom_clamps_to_the_containers_max_scroll() {
        let mut state = TranscriptScrollState::new(true);
        state.scroll_height = 1500.0;
        state.client_height = 500.0;
        state.scroll_to_bottom(SCROLL_BEHAVIOR_AUTO);
        assert_eq!(state.scroll_top, 1000.0);
        assert_eq!(state.previous_scroll_top, 1000.0);
        // Content shorter than the box cannot scroll below zero.
        state.scroll_height = 200.0;
        state.scroll_to_bottom(SCROLL_BEHAVIOR_AUTO);
        assert_eq!(state.scroll_top, 0.0);
    }

    #[test]
    fn layout_decisions_prefer_prompt_then_first_jump_then_idle_follow() {
        assert_eq!(layout_scroll_decision(0, true, false, false, true), LayoutScroll::None);
        assert_eq!(layout_scroll_decision(1, true, false, true, false), LayoutScroll::ScrollUserMsgToTop);
        assert_eq!(layout_scroll_decision(1, false, false, true, false), LayoutScroll::FirstJumpInstant);
        assert_eq!(layout_scroll_decision(1, false, true, true, true), LayoutScroll::None);
        assert_eq!(layout_scroll_decision(1, false, true, false, true), LayoutScroll::FollowAuto);
        assert_eq!(layout_scroll_decision(1, false, true, false, false), LayoutScroll::None);
    }

    #[test]
    fn on_scroll_restarts_from_the_new_position() {
        let mut state = TranscriptScrollState::new(true);
        state.scroll_height = 1000.0;
        state.client_height = 200.0;
        state.is_near_bottom = false;
        assert_eq!(state.on_scroll(700.0, true, false, true), ScrollAction::ScrollToBottomAuto);
        // The scroll-to-bottom clamped to 800 and recorded it.
        assert_eq!(state.scroll_top, 800.0);
        assert_eq!(state.previous_scroll_top, 800.0);
        // The button hides only on a change; its state follows should_show.
        assert!(!state.show_scroll_to_bottom);
    }
}
