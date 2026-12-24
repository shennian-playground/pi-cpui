//! Translated from pi-web lib/highlight-queue.ts: the per-task highlight budget
//! and the waiting-fence queue, as state machines.
//!
//! Prism tokenizes a code fence in the render that shows it: about 5-10 ms per
//! 1,000 characters of TypeScript on a desktop (a 32 KB file takes 180 ms). A
//! reply that finishes streaming, or a session opened on a long history,
//! highlighted every fence in that one task. Within a task the first
//! `HIGHLIGHT_TASK_BUDGET` characters are still highlighted at once; the other
//! fences render without colors first and get them one per idle slice, newest
//! first (the end of a chat is what is on screen).
//!
//! The browser scheduling primitives (`setTimeout`, `requestIdleCallback`) are
//! host work; the decisions they drive live here, and the host runs one
//! [`HighlightQueue::release_newest`] per idle slice while
//! [`HighlightQueue::is_release_queued`] says a slice is owed.

/// `const HIGHLIGHT_TASK_BUDGET = 2_000;`
pub const HIGHLIGHT_TASK_BUDGET: usize = 2_000;

/// `const FALLBACK_IDLE_DELAY_MS = 50;` — Safari has no `requestIdleCallback`.
pub const FALLBACK_IDLE_DELAY_MS: u64 = 50;

/// The `{ timeout: 500 }` `requestIdleCallback` gets.
pub const IDLE_CALLBACK_TIMEOUT_MS: u64 = 500;

/// `taskBudget` + `budgetResetQueued`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighlightBudget {
    task_budget: usize,
    budget_reset_queued: bool,
}

/// What one `takeHighlightBudget()` call decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HighlightTake {
    /// True when a fence of that many characters may be highlighted now.
    pub allowed: bool,
    /// True when the caller must schedule the task-end reset (the source's
    /// `setTimeout(…, 0)`), which runs [`HighlightBudget::reset_task`].
    pub schedule_reset: bool,
}

impl Default for HighlightBudget {
    fn default() -> Self {
        Self::new()
    }
}

impl HighlightBudget {
    pub fn new() -> Self {
        Self {
            task_budget: HIGHLIGHT_TASK_BUDGET,
            budget_reset_queued: false,
        }
    }

    /// `takeHighlightBudget()`: true when a fence of `chars` characters may be
    /// highlighted in this task.
    pub fn take(&mut self, chars: usize) -> HighlightTake {
        let schedule_reset = !self.budget_reset_queued;
        if schedule_reset {
            self.budget_reset_queued = true;
        }
        if chars > self.task_budget {
            return HighlightTake {
                allowed: false,
                schedule_reset,
            };
        }
        self.task_budget -= chars;
        HighlightTake {
            allowed: true,
            schedule_reset,
        }
    }

    /// The deferred reset `take()` scheduled: a new task starts afresh.
    pub fn reset_task(&mut self) {
        self.task_budget = HIGHLIGHT_TASK_BUDGET;
        self.budget_reset_queued = false;
    }

    pub fn remaining(&self) -> usize {
        self.task_budget
    }

    pub fn reset_queued(&self) -> bool {
        self.budget_reset_queued
    }
}

/// The idle slice delay a host should wait for: `requestIdleCallback`'s timeout
/// when the browser has it, else the `setTimeout` fallback.
pub fn idle_slice_delay_ms(has_idle_callback: bool) -> u64 {
    if has_idle_callback {
        IDLE_CALLBACK_TIMEOUT_MS
    } else {
        FALLBACK_IDLE_DELAY_MS
    }
}

/// `waiting`, `releaseQueued` and the queue's own bookkeeping.
///
/// `waiting` holds handles; the source holds closures. `waitForHighlight(show)`
/// returns a cancel for unmount, which is [`HighlightQueue::cancel`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HighlightQueue {
    waiting: Vec<u64>,
    release_queued: bool,
    next_handle: u64,
}

impl HighlightQueue {
    pub fn new() -> Self {
        Self::default()
    }

    /// `waitForHighlight()`: enqueue `show`, then `queueRelease()`.
    pub fn wait(&mut self) -> u64 {
        let handle = self.next_handle;
        self.next_handle += 1;
        self.waiting.push(handle);
        self.queue_release();
        handle
    }

    /// The cancel `waitForHighlight()` returns: drops this fence from the queue,
    /// once.
    pub fn cancel(&mut self, handle: u64) -> bool {
        match self.waiting.iter().position(|waiting| *waiting == handle) {
            Some(index) => {
                self.waiting.remove(index);
                true
            }
            None => false,
        }
    }

    /// `queueRelease()`: true when the caller must schedule an idle slice (it was
    /// not already scheduled).
    pub fn queue_release(&mut self) -> bool {
        if self.release_queued {
            return false;
        }
        self.release_queued = true;
        true
    }

    /// `releaseNewest()`, the idle-slice callback: shows the newest waiting fence,
    /// and asks for another slice while any wait behind it. `None` when nothing
    /// was waiting.
    pub fn release_newest(&mut self) -> Option<u64> {
        self.release_queued = false;
        let handle = self.waiting.pop()?;
        if !self.waiting.is_empty() {
            self.queue_release();
        }
        Some(handle)
    }

    pub fn is_release_queued(&self) -> bool {
        self.release_queued
    }

    pub fn waiting(&self) -> &[u64] {
        &self.waiting
    }

    pub fn len(&self) -> usize {
        self.waiting.len()
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }
}

// TODO(untranslated): whenIdle — `window.requestIdleCallback(run, { timeout: 500 })`
// with a `setTimeout(run, 50)` fallback is browser scheduling. The host picks the
// delay with `idle_slice_delay_ms()` and calls `release_newest()` once per slice.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_highlights_its_first_fences_up_to_the_budget_the_next_task_starts_afresh() {
        let mut budget = HighlightBudget::new();
        assert_eq!(
            budget.take(1_500),
            HighlightTake {
                allowed: true,
                schedule_reset: true
            }
        );
        assert_eq!(
            budget.take(1_000),
            HighlightTake {
                allowed: false,
                schedule_reset: false
            }
        );
        assert_eq!(
            budget.take(400),
            HighlightTake {
                allowed: true,
                schedule_reset: false
            }
        );
        assert_eq!(budget.remaining(), 100);

        budget.reset_task();
        assert_eq!(
            budget.take(1_900),
            HighlightTake {
                allowed: true,
                schedule_reset: true
            }
        );
        assert_eq!(budget.remaining(), 100);
        assert!(budget.reset_queued());
    }

    #[test]
    fn an_exact_fit_is_allowed_and_an_empty_fence_costs_nothing() {
        let mut budget = HighlightBudget::new();
        assert!(budget.take(HIGHLIGHT_TASK_BUDGET).allowed);
        assert_eq!(budget.remaining(), 0);
        assert!(budget.take(0).allowed);
        assert_eq!(budget.remaining(), 0);
    }

    #[test]
    fn waiting_fences_get_their_colors_one_per_slice_newest_first_and_a_cancel_drops_one() {
        let mut queue = HighlightQueue::new();
        let top = queue.wait();
        let middle = queue.wait();
        let bottom = queue.wait();
        assert!(queue.is_release_queued());
        assert!(queue.cancel(middle));
        assert!(!queue.cancel(middle));
        assert_eq!(queue.len(), 2);

        assert_eq!(queue.release_newest(), Some(bottom));
        assert!(queue.is_release_queued(), "a wait behind it owes another slice");
        assert_eq!(queue.release_newest(), Some(top));
        assert!(!queue.is_release_queued());
        assert_eq!(queue.release_newest(), None);
    }

    #[test]
    fn queueing_a_release_twice_schedules_one_slice() {
        let mut queue = HighlightQueue::new();
        queue.wait();
        assert!(!queue.queue_release());
        queue.release_newest();
        assert!(queue.is_empty());
        assert!(!queue.is_release_queued());
    }

    #[test]
    fn the_idle_delay_is_the_timeout_or_the_safari_fallback() {
        assert_eq!(idle_slice_delay_ms(true), IDLE_CALLBACK_TIMEOUT_MS);
        assert_eq!(idle_slice_delay_ms(false), FALLBACK_IDLE_DELAY_MS);
        assert_eq!(idle_slice_delay_ms(false), 50);
        assert_eq!(HIGHLIGHT_TASK_BUDGET, 2_000);
    }
}
