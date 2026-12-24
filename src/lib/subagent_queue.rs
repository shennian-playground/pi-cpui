//! Translated from pi-web lib/subagent-queue.ts: the per-parent FIFO queue as a
//! state machine.
//!
//! FIFO per parent session; separate parents do not block one another. The source
//! wraps each run in a `Promise` with `resolve`/`reject` and announces state
//! changes through `onState`; here the queue hands a started run back to the host,
//! which owns the promise, and reports the announcements it would make (see the
//! TODOs).

use std::collections::VecDeque;

/// `SubagentQueueState`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentQueueState {
    Queued,
    Running,
}

/// One waiting item: the source's `QueueItem` without its promise callbacks.
#[derive(Clone, Debug, PartialEq)]
pub struct QueuedItem<T> {
    pub handle: u64,
    pub run: T,
    pub state: SubagentQueueState,
    pub cancelled: bool,
}

/// `ParentQueue`.
#[derive(Clone, Debug, PartialEq)]
pub struct ParentQueue<T> {
    pub limit: usize,
    pub active: usize,
    pub items: VecDeque<QueuedItem<T>>,
    /// The handles of the items this queue started and has not completed.
    pub running: Vec<u64>,
}

impl<T> ParentQueue<T> {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            active: 0,
            items: VecDeque::new(),
            running: Vec::new(),
        }
    }
}

/// `Math.max(1, Math.floor(limit) || 1)`: a limit of 0, NaN or a fraction still
/// allows one run at a time.
pub fn normalize_limit(limit: f64) -> usize {
    // `Math.floor(limit) || 1`: NaN and 0 become 1; +Infinity stays a huge cap.
    if limit.is_nan() {
        return 1;
    }
    let floored = limit.floor();
    if floored == 0.0 {
        return 1;
    }
    (floored as i64).max(1) as usize
}

/// The queue `SubagentQueue<T>` holds.
#[derive(Clone, Debug, PartialEq)]
pub struct SubagentQueue<T> {
    parents: Vec<(String, ParentQueue<T>)>,
    next_handle: u64,
}

/// What `pump()` did: the runs that started (with their handles), the handles whose
/// `onState("running")` threw, and whether the parent was dropped afterwards.
#[derive(Clone, Debug, PartialEq)]
pub struct PumpOutcome<T> {
    pub started: Vec<(u64, T)>,
    pub rejected: Vec<u64>,
}

impl<T> SubagentQueue<T> {
    pub fn new() -> Self {
        Self {
            parents: Vec::new(),
            next_handle: 0,
        }
    }

    fn parent_index(&self, parent_id: &str) -> Option<usize> {
        self.parents.iter().position(|(id, _)| id == parent_id)
    }

    pub fn has_parent(&self, parent_id: &str) -> bool {
        self.parent_index(parent_id).is_some()
    }

    pub fn active_of(&self, parent_id: &str) -> usize {
        self.parent_index(parent_id)
            .map(|index| self.parents[index].1.active)
            .unwrap_or(0)
    }

    pub fn waiting_of(&self, parent_id: &str) -> usize {
        self.parent_index(parent_id)
            .map(|index| self.parents[index].1.items.len())
            .unwrap_or(0)
    }

    pub fn limit_of(&self, parent_id: &str) -> Option<usize> {
        self.parent_index(parent_id)
            .map(|index| self.parents[index].1.limit)
    }

    /// `enqueue()`: the new item's handle. The caller announces `Queued` before
    /// this call (a throwing status write must not leave an item a later pump runs
    /// with nobody waiting for it), then pumps.
    pub fn enqueue(&mut self, parent_id: &str, limit: f64, run: T) -> u64 {
        let limit = normalize_limit(limit);
        let index = match self.parent_index(parent_id) {
            Some(index) => index,
            None => {
                self.parents
                    .push((parent_id.to_string(), ParentQueue::new(limit)));
                self.parents.len() - 1
            }
        };
        self.parents[index].1.limit = limit;
        let handle = self.next_handle;
        self.next_handle += 1;
        self.parents[index].1.items.push_back(QueuedItem {
            handle,
            run,
            state: SubagentQueueState::Queued,
            cancelled: false,
        });
        handle
    }

    /// `pump()`: start waiting items while the parent has room. `announce` is the
    /// item's `onState("running")`; a `false` answer stands for the source's throw
    /// — the item is rejected and not counted, and the loop goes on.
    pub fn pump_with(
        &mut self,
        parent_id: &str,
        mut announce: impl FnMut(u64, SubagentQueueState) -> bool,
    ) -> PumpOutcome<T> {
        let mut started = Vec::new();
        let mut rejected = Vec::new();
        let Some(index) = self.parent_index(parent_id) else {
            return PumpOutcome { started, rejected };
        };
        loop {
            let parent = &mut self.parents[index].1;
            if parent.active >= parent.limit || parent.items.is_empty() {
                break;
            }
            let mut item = parent.items.pop_front().expect("checked non-empty");
            if item.cancelled {
                continue;
            }
            item.state = SubagentQueueState::Running;
            if !announce(item.handle, SubagentQueueState::Running) {
                rejected.push(item.handle);
                continue;
            }
            parent.active += 1;
            parent.running.push(item.handle);
            started.push((item.handle, item.run));
        }
        PumpOutcome { started, rejected }
    }

    /// `pump()` with every announcement accepted.
    pub fn pump(&mut self, parent_id: &str) -> PumpOutcome<T> {
        self.pump_with(parent_id, |_, _| true)
    }

    /// The `cancel` closure's guard: only a queued, uncancelled item can be
    /// cancelled. On `Some(run)` the host resolves (or rejects) with the item's
    /// `onCancel()` result and then pumps.
    pub fn cancel(&mut self, parent_id: &str, handle: u64) -> Option<T>
    where
        T: Clone,
    {
        let index = self.parent_index(parent_id)?;
        let items = &mut self.parents[index].1.items;
        let position = items.iter().position(|item| item.handle == handle)?;
        if items[position].state != SubagentQueueState::Queued || items[position].cancelled {
            return None;
        }
        items[position].cancelled = true;
        // The source leaves the cancelled item in the list; the next pump shifts
        // it and skips it, so `waiting` still counts it until then.
        Some(items[position].run.clone())
    }

    /// The end of `item.run().finally(…)`: the parent loses one active slot, and is
    /// forgotten when nothing is left. Returns the pump outcome the caller must run
    /// (the source pumps again inside the same `finally`).
    pub fn complete(&mut self, parent_id: &str, handle: u64) -> Option<PumpOutcome<T>> {
        let index = self.parent_index(parent_id)?;
        let parent = &mut self.parents[index].1;
        let position = parent.running.iter().position(|item| *item == handle)?;
        parent.running.remove(position);
        parent.active = parent.active.saturating_sub(1);
        let outcome = self.pump(parent_id);
        if self.parents[index].1.active == 0 && self.parents[index].1.items.is_empty() {
            self.parents.remove(index);
        }
        Some(outcome)
    }

    /// The state a handle is in, for the queue's bookkeeping.
    pub fn state_of(&self, parent_id: &str, handle: u64) -> Option<SubagentQueueState> {
        let index = self.parent_index(parent_id)?;
        let parent = &self.parents[index].1;
        if parent.running.contains(&handle) {
            return Some(SubagentQueueState::Running);
        }
        parent
            .items
            .iter()
            .find(|item| item.handle == handle)
            .map(|item| item.state)
    }
}

impl<T> Default for SubagentQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

// TODO(untranslated): enqueue's promise — `new Promise`, `resolve`/`reject`,
// `Promise.resolve(onCancel?.()).then(...)` and `void item.run().then(...).finally(...)`
// are JavaScript's promise plumbing. `enqueue`/`pump_with`/`complete` are the same
// algorithm over handles, and the host settles the promise from their results.
// `onState("queued")` is the caller's, before `enqueue`.

#[cfg(test)]
mod tests {
    use super::*;

    fn runnable(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn a_parent_runs_up_to_its_limit_and_the_rest_wait_in_order() {
        let mut queue = SubagentQueue::new();
        let first = queue.enqueue("root", 2.0, "a".to_string());
        let second = queue.enqueue("root", 2.0, "b".to_string());
        let third = queue.enqueue("root", 2.0, "c".to_string());
        let started = queue.pump("root");
        assert_eq!(started.started, vec![(first, "a".to_string()), (second, "b".to_string())]);
        assert!(started.rejected.is_empty());
        assert_eq!(queue.active_of("root"), 2);
        assert_eq!(queue.waiting_of("root"), 1);

        // Completing one starts the next, in arrival order.
        let outcome = queue.complete("root", first).unwrap();
        assert_eq!(outcome.started, vec![(third, "c".to_string())]);
        assert_eq!(queue.active_of("root"), 2);
        assert_eq!(queue.waiting_of("root"), 0);
    }

    #[test]
    fn separate_parents_do_not_block_one_another() {
        let mut queue = SubagentQueue::new();
        let a = queue.enqueue("one", 1.0, "a".to_string());
        let b = queue.enqueue("two", 1.0, "b".to_string());
        assert_eq!(queue.pump("one").started.len(), 1);
        assert_eq!(queue.pump("two").started.len(), 1);
        assert_eq!(queue.active_of("one"), 1);
        assert_eq!(queue.active_of("two"), 1);
        queue.complete("one", a);
        queue.complete("two", b);
        // Nothing left: both parents are forgotten.
        assert!(!queue.has_parent("one"));
        assert!(!queue.has_parent("two"));
    }

    #[test]
    fn a_limit_below_one_still_allows_one_run() {
        assert_eq!(normalize_limit(0.0), 1);
        assert_eq!(normalize_limit(0.4), 1);
        assert_eq!(normalize_limit(2.7), 2);
        assert_eq!(normalize_limit(f64::NAN), 1);
        assert_eq!(normalize_limit(-3.0), 1);
    }

    #[test]
    fn cancelling_only_works_while_queued() {
        let mut queue = SubagentQueue::new();
        let first = queue.enqueue("root", 1.0, "a".to_string());
        let second = queue.enqueue("root", 1.0, "b".to_string());
        queue.pump("root");
        // The running item cannot be cancelled.
        assert_eq!(queue.cancel("root", first), None);
        // The waiting one can, once.
        assert_eq!(queue.cancel("root", second), Some("b".to_string()));
        assert_eq!(queue.cancel("root", second), None);
        // The cancelled item stays in the list until a pump shifts it.
        assert_eq!(queue.waiting_of("root"), 1);
        let outcome = queue.complete("root", first).unwrap();
        assert!(outcome.started.is_empty());
    }

    #[test]
    fn a_state_announcement_that_throws_rejects_the_item() {
        let mut queue = SubagentQueue::new();
        let first = queue.enqueue("root", 2.0, "a".to_string());
        let second = queue.enqueue("root", 2.0, "b".to_string());
        let outcome = queue.pump_with("root", |handle, _| handle != first);
        assert_eq!(outcome.rejected, vec![first]);
        assert_eq!(outcome.started, vec![(second, "b".to_string())]);
        assert_eq!(queue.active_of("root"), 1);
        assert_eq!(queue.state_of("root", first), None);
        assert_eq!(queue.state_of("root", second), Some(SubagentQueueState::Running));
    }

    #[test]
    fn the_queue_is_kept_until_its_last_run_ends() {
        let mut queue = SubagentQueue::new();
        let handle = queue.enqueue("root", 1.0, runnable(&["a"]));
        queue.pump("root");
        assert!(queue.has_parent("root"));
        assert_eq!(queue.limit_of("root"), Some(1));
        let outcome = queue.complete("root", handle).unwrap();
        assert!(outcome.started.is_empty());
        assert!(!queue.has_parent("root"));
        assert!(queue.complete("root", handle).is_none());
    }
}

#[cfg(test)]
mod subagent_queue_depth_tests {
    use super::*;

    #[test]
    fn the_limit_normalizes_like_the_source_expression() {
        assert_eq!(normalize_limit(0.0), 1);
        assert_eq!(normalize_limit(f64::NAN), 1);
        assert_eq!(normalize_limit(-0.0), 1);
        assert_eq!(normalize_limit(-2.9), 1);
        assert_eq!(normalize_limit(2.9), 2);
        assert_eq!(normalize_limit(1.0), 1);
        // `Math.floor(Infinity) || 1` stays Infinity.
        assert_eq!(normalize_limit(f64::INFINITY), i64::MAX as usize);
    }

    #[test]
    fn a_new_enqueue_updates_an_existing_parents_limit() {
        let mut queue = SubagentQueue::new();
        let first = queue.enqueue("p", 1.0, "a".to_string());
        assert_eq!(queue.pump("p").started.len(), 1);
        // Limit 2 lets another run start at once.
        let second = queue.enqueue("p", 2.0, "b".to_string());
        assert_eq!(queue.limit_of("p"), Some(2));
        assert_eq!(queue.pump("p").started, vec![(second, "b".to_string())]);
        assert_eq!(queue.active_of("p"), 2);
        queue.complete("p", first);
    }

    #[test]
    fn cancel_is_refused_for_unknown_parents_handles_and_running_items() {
        let mut queue = SubagentQueue::new();
        assert_eq!(queue.cancel("missing", 0), None);
        let handle = queue.enqueue("p", 1.0, "a".to_string());
        assert_eq!(queue.cancel("p", handle + 99), None);
        queue.pump("p");
        assert_eq!(queue.cancel("p", handle), None);
    }

    #[test]
    fn an_announcement_failure_does_not_take_a_slot_and_the_next_runs() {
        let mut queue = SubagentQueue::new();
        let first = queue.enqueue("p", 1.0, "a".to_string());
        let second = queue.enqueue("p", 1.0, "b".to_string());
        let outcome = queue.pump_with("p", |handle, _| handle != first);
        assert_eq!(outcome.rejected, vec![first]);
        assert_eq!(outcome.started, vec![(second, "b".to_string())]);
        assert_eq!(queue.active_of("p"), 1);
        // The rejected item is gone from the queue entirely.
        assert_eq!(queue.state_of("p", first), None);
        assert_eq!(queue.state_of("p", second), Some(SubagentQueueState::Running));
    }

    #[test]
    fn completing_an_unknown_handle_changes_nothing() {
        let mut queue = SubagentQueue::new();
        let handle = queue.enqueue("p", 1.0, "a".to_string());
        queue.pump("p");
        assert_eq!(queue.complete("p", handle + 1), None);
        assert_eq!(queue.active_of("p"), 1);
        assert!(queue.has_parent("p"));
    }

    #[test]
    fn a_running_item_reports_running_and_a_waiting_one_queued() {
        let mut queue = SubagentQueue::new();
        let first = queue.enqueue("p", 1.0, "a".to_string());
        let second = queue.enqueue("p", 1.0, "b".to_string());
        assert_eq!(queue.state_of("p", first), Some(SubagentQueueState::Queued));
        queue.pump("p");
        assert_eq!(queue.state_of("p", first), Some(SubagentQueueState::Running));
        assert_eq!(queue.state_of("p", second), Some(SubagentQueueState::Queued));
        assert_eq!(queue.state_of("nope", first), None);
    }
}
