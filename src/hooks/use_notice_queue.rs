//! Translated from pi-web hooks/useNoticeQueue.ts, function by function:
//! `addNotice` (trim the message and drop it when only whitespace is left,
//! then dispatch `{ type: "add", notice: { id: id ?? createNoticeId(),
//! message, type: type ?? "info" } }`), the pause state (`pausedNoticeId`),
//! the three refs that implement a true pause-and-resume instead of resetting
//! the timer (`noticeRemainingMsRef` starting at `NOTICE_VISIBLE_MS`,
//! `noticeTimerStartedAtRef` starting null, `noticeOldestIdRef` starting
//! null), and the one effect keyed on `[visible, pausedNoticeId]`:
//! an empty list clears `noticeOldestIdRef` and returns; a notice with
//! `exiting` schedules `{ type: "remove", id }` after
//! `NOTICE_EXIT_ANIMATION_MS` and returns; the oldest is `visible[0]`; when
//! the oldest id changed the remaining time restarts at `NOTICE_VISIBLE_MS`;
//! when the paused notice is still among the visible ones nothing is armed;
//! otherwise the timer is armed for the remaining time and its cleanup
//! accrues the elapsed time into `remaining = max(0, remaining - (now -
//! startedAt))` and clears `startedAt`. `setNoticePaused` is the setter for
//! `pausedNoticeId`.
//!
//! TODO(untranslated): `useReducer`'s `noticeReducer`, the `setTimeout`s and
//! `Date.now()` — React/timers; the countdown accounting and the ordering
//! rules are below.
//! Integration: `createNoticeId`, `NOTICE_EXIT_ANIMATION_MS`,
//! `NOTICE_VISIBLE_MS`, `noticeReducer`, `NoticeItem`, `NoticeType` live in
//! lib/notice-queue.ts (another line); the countdown uses the two time
//! constants as parameters.

pub const MODULE: &str = "hooks/useNoticeQueue.ts";

/// `type: type ?? "info"`.
pub const NOTICE_TYPE_DEFAULT: &str = "info";
/// The three actions the effect dispatches.
pub const NOTICE_ACTION_ADD: &str = "add";
pub const NOTICE_ACTION_REMOVE: &str = "remove";
pub const NOTICE_ACTION_MARK_OLDEST_EXITING: &str = "mark_oldest_exiting";

/// The notice `addNotice` builds after trimming: a blank message means no
/// notice at all.
pub fn notice_to_add(
    id: Option<&str>,
    message: &str,
    kind: Option<&str>,
    create_id: impl Fn() -> String,
) -> Option<(String, String, String)> {
    let message = message.trim();
    if message.is_empty() {
        return None;
    }
    Some((
        id.map(|id| id.to_string()).unwrap_or_else(create_id),
        message.to_string(),
        kind.unwrap_or(NOTICE_TYPE_DEFAULT).to_string(),
    ))
}

/// One notice as the effect reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeItem {
    pub id: String,
    pub message: String,
    pub kind: String,
    pub exiting: bool,
}

/// What the effect decided to do, and for how long the timer runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoticeEffect {
    /// `visible` is empty: clear the oldest id and arm nothing.
    Empty,
    /// A notice is exiting: remove it after `NOTICE_EXIT_ANIMATION_MS`.
    RemoveAfter { id: String, delay_ms: u64 },
    /// The paused notice is still visible: arm nothing.
    Paused,
    /// Arm `mark_oldest_exiting` after the remaining time.
    MarkOldestExitingAfter { delay_ms: u64 },
}

/// The countdown state behind `noticeRemainingMsRef`/`noticeTimerStartedAtRef`/
/// `noticeOldestIdRef`, plus the `pausedNoticeId` state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeQueueState {
    pub visible_ms: u64,
    pub exit_ms: u64,
    pub remaining_ms: u64,
    pub timer_started_at: Option<u64>,
    pub oldest_id: Option<String>,
    pub paused_id: Option<String>,
}

impl NoticeQueueState {
    pub fn new(visible_ms: u64, exit_ms: u64) -> Self {
        Self {
            visible_ms,
            exit_ms,
            remaining_ms: visible_ms,
            timer_started_at: None,
            oldest_id: None,
            paused_id: None,
        }
    }

    /// The effect's body for a given visible list at `now`. Returns the action
    /// and delay the caller should schedule; the cleanup accounting happens
    /// when the armed timer is cleared (`on_cleanup`).
    pub fn run_effect(&mut self, visible: &[NoticeItem], now: u64) -> NoticeEffect {
        if visible.is_empty() {
            self.oldest_id = None;
            return NoticeEffect::Empty;
        }
        if let Some(exiting) = visible.iter().find(|notice| notice.exiting) {
            return NoticeEffect::RemoveAfter {
                id: exiting.id.clone(),
                delay_ms: self.exit_ms,
            };
        }
        let Some(oldest) = visible.first() else {
            return NoticeEffect::Empty;
        };
        // Oldest visible notice changed; restart the countdown.
        if self.oldest_id.as_deref() != Some(oldest.id.as_str()) {
            self.oldest_id = Some(oldest.id.clone());
            self.remaining_ms = self.visible_ms;
        }
        if let Some(paused) = &self.paused_id {
            if visible.iter().any(|notice| &notice.id == paused) {
                return NoticeEffect::Paused;
            }
        }
        self.timer_started_at = Some(now);
        NoticeEffect::MarkOldestExitingAfter {
            delay_ms: self.remaining_ms,
        }
    }

    /// The cleanup of the armed timer: `remaining = max(0, remaining - (now -
    /// startedAt))`, then `startedAt = null`. A cleanup with no started timer
    /// leaves the remaining time alone.
    pub fn on_cleanup(&mut self, now: u64) {
        if let Some(started) = self.timer_started_at {
            self.remaining_ms = self
                .remaining_ms
                .saturating_sub(now.saturating_sub(started));
            self.timer_started_at = None;
        }
    }

    /// `setNoticePaused(id)`.
    pub fn set_paused(&mut self, id: Option<&str>) {
        self.paused_id = id.map(|id| id.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_match_source() {
        assert_eq!(NOTICE_TYPE_DEFAULT, "info");
        assert_eq!(NOTICE_ACTION_ADD, "add");
        assert_eq!(NOTICE_ACTION_REMOVE, "remove");
        assert_eq!(NOTICE_ACTION_MARK_OLDEST_EXITING, "mark_oldest_exiting");
    }
}

#[cfg(test)]
mod use_notice_queue_extra_tests {
    use super::*;

    fn notice(id: &str) -> NoticeItem {
        NoticeItem {
            id: id.to_string(),
            message: "m".to_string(),
            kind: "info".to_string(),
            exiting: false,
        }
    }

    #[test]
    fn a_blank_message_is_dropped() {
        let made = notice_to_add(None, "   \n ", None, || "gen".to_string());
        assert_eq!(made, None);
        let made = notice_to_add(Some("n1"), "  hi  ", None, || "gen".to_string());
        assert_eq!(made, Some(("n1".into(), "hi".into(), "info".into())));
        let made = notice_to_add(None, "hi", Some("warning"), || "gen".to_string());
        assert_eq!(made, Some(("gen".into(), "hi".into(), "warning".into())));
    }

    #[test]
    fn an_empty_shelf_clears_the_oldest_id() {
        let mut state = NoticeQueueState::new(5000, 200);
        state.oldest_id = Some("n1".into());
        assert_eq!(state.run_effect(&[], 1000), NoticeEffect::Empty);
        assert_eq!(state.oldest_id, None);
    }

    #[test]
    fn an_exiting_notice_is_removed_after_the_animation() {
        let mut state = NoticeQueueState::new(5000, 200);
        let mut leaving = notice("n1");
        leaving.exiting = true;
        assert_eq!(
            state.run_effect(&[leaving], 1000),
            NoticeEffect::RemoveAfter {
                id: "n1".into(),
                delay_ms: 200
            }
        );
    }

    #[test]
    fn the_countdown_restarts_for_a_new_oldest() {
        let mut state = NoticeQueueState::new(5000, 200);
        assert_eq!(
            state.run_effect(&[notice("n1")], 1000),
            NoticeEffect::MarkOldestExitingAfter { delay_ms: 5000 }
        );
        assert_eq!(state.oldest_id.as_deref(), Some("n1"));
        assert_eq!(state.timer_started_at, Some(1000));
        // Two seconds later the oldest is replaced: the countdown restarts.
        state.on_cleanup(3000);
        assert_eq!(state.remaining_ms, 3000);
        assert_eq!(
            state.run_effect(&[notice("n2")], 3000),
            NoticeEffect::MarkOldestExitingAfter { delay_ms: 5000 }
        );
        assert_eq!(state.remaining_ms, 5000);
    }

    #[test]
    fn pause_holds_the_countdown_and_keeps_the_remaining_time() {
        let mut state = NoticeQueueState::new(5000, 200);
        state.run_effect(&[notice("n1")], 1000);
        state.set_paused(Some("n1"));
        state.on_cleanup(3000);
        assert_eq!(state.remaining_ms, 3000);
        assert_eq!(state.run_effect(&[notice("n1")], 3000), NoticeEffect::Paused);
        // Unpaused: resumes from the remaining 3000, not from 5000.
        state.set_paused(None);
        assert_eq!(
            state.run_effect(&[notice("n1")], 3000),
            NoticeEffect::MarkOldestExitingAfter { delay_ms: 3000 }
        );
        assert_eq!(state.timer_started_at, Some(3000));
    }

    #[test]
    fn a_cleanup_never_goes_negative_or_runs_without_a_timer() {
        let mut state = NoticeQueueState::new(1000, 200);
        state.on_cleanup(5000);
        assert_eq!(state.remaining_ms, 1000);
        state.timer_started_at = Some(1000);
        state.remaining_ms = 500;
        state.on_cleanup(9000);
        assert_eq!(state.remaining_ms, 0);
        assert_eq!(state.timer_started_at, None);
    }

    #[test]
    fn pausing_a_notice_that_is_gone_does_not_pause() {
        let mut state = NoticeQueueState::new(5000, 200);
        state.set_paused(Some("gone"));
        assert_eq!(
            state.run_effect(&[notice("n1")], 1000),
            NoticeEffect::MarkOldestExitingAfter { delay_ms: 5000 }
        );
    }
}
