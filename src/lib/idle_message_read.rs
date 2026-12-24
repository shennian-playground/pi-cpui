//! Translated from pi-web lib/idle-message-read.ts.
//!
//! Reads for messages an extension posts while no run goes. One read at a time;
//! a message arriving during a read asks for one more after it.
//!
//! TODO(untranslated): createIdleMessageReads' async loop — awaiting pending
//! reads and calling `read` are host promises. The one-at-a-time state machine
//! and `entriesAfter` are translated.

/// `createIdleMessageReads`'s mutable state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdleMessageReads {
    running: bool,
    next: Option<String>,
}

impl IdleMessageReads {
    pub fn new() -> Self {
        Self::default()
    }

    /// A message read request: remember the session. Returns true when the
    /// caller must start the worker loop (no read is running).
    pub fn request(&mut self, sid: &str) -> bool {
        self.next = Some(sid.to_string());
        if self.running {
            return false;
        }
        self.running = true;
        true
    }

    /// Take the next session to read, clearing the request. `None` ends the
    /// loop and clears `running`.
    pub fn take_next(&mut self) -> Option<String> {
        let current = self.next.take();
        if current.is_none() {
            self.running = false;
        }
        current
    }

    /// The worker's `finally { running = false }`.
    pub fn finish(&mut self) {
        self.running = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }
}

/// The `wanted(current)` check before waiting on other reads.
pub fn should_read(wanted: impl Fn(&str) -> bool, sid: &str) -> bool {
    wanted(sid)
}

/// A tail read's `{messages, entryIds}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TailRead<T> {
    pub messages: Vec<T>,
    pub entry_ids: Vec<String>,
}

/// `entriesAfter`: the messages after `anchor` — its **last**
/// occurrence (`lastIndexOf`), so a repeated anchor reads from
/// the newest one — or null when the read does not reach back
/// to it.
pub fn entries_after<T: Clone>(anchor: &str, tail: &TailRead<T>) -> Option<TailRead<T>> {
    let index = tail
        .entry_ids
        .iter()
        .rposition(|entry_id| entry_id == anchor)?;
    Some(TailRead {
        messages: tail.messages[index + 1..].to_vec(),
        entry_ids: tail.entry_ids[index + 1..].to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_read_at_a_time_and_one_follow_up() {
        let mut reads = IdleMessageReads::new();
        assert!(reads.request("a"));
        assert!(!reads.request("b"));
        assert!(!reads.request("c"));
        assert_eq!(reads.take_next().as_deref(), Some("c"));
        assert!(reads.is_running());
        assert_eq!(reads.take_next(), None);
        assert!(!reads.is_running());
    }

    #[test]
    fn a_message_during_a_read_asks_for_another() {
        let mut reads = IdleMessageReads::new();
        assert!(reads.request("a"));
        assert_eq!(reads.take_next().as_deref(), Some("a"));
        // The read is in flight; one more is requested.
        assert!(!reads.request("b"));
        assert_eq!(reads.take_next().as_deref(), Some("b"));
        assert_eq!(reads.take_next(), None);
        assert!(!reads.is_running());
    }

    #[test]
    fn wanted_gates_the_read() {
        assert!(should_read(|sid| sid == "a", "a"));
        assert!(!should_read(|_| false, "a"));
    }

    #[test]
    fn entries_after_slices_past_the_anchor() {
        let tail = TailRead {
            messages: vec!["m0", "m1", "m2"],
            entry_ids: vec!["e0".into(), "e1".into(), "e2".into()],
        };
        let after = entries_after("e1", &tail).unwrap();
        assert_eq!(after.messages, vec!["m2"]);
        assert_eq!(after.entry_ids, vec!["e2"]);
        assert!(entries_after::<&str>("missing", &tail).is_none());
        let empty = entries_after("e2", &tail).unwrap();
        assert!(empty.messages.is_empty());
    }

    #[test]
    fn the_last_anchor_occurrence_wins() {
        let tail = TailRead {
            messages: vec!["a", "b"],
            entry_ids: vec!["e".into(), "e".into()],
        };
        let after = entries_after("e", &tail).unwrap();
        assert_eq!(after.messages, vec!["b"]);
    }
}

#[cfg(test)]
mod idle_message_read_depth_tests {
    use super::*;

    #[test]
    fn the_last_occurrence_separates_repeated_anchors() {
        // `lastIndexOf`, not `indexOf`: the first "e" is
        // not the anchor the loaded window ended on.
        let tail = TailRead {
            messages: vec!["m0", "m1", "m2", "m3"],
            entry_ids: vec![
                "x".into(),
                "e".into(),
                "y".into(),
                "e".into(),
            ],
        };
        let after = entries_after("e", &tail).unwrap();
        assert_eq!(after.messages, Vec::<&str>::new());
        assert_eq!(after.entry_ids, Vec::<String>::new());
        let after = entries_after("x", &tail).unwrap();
        assert_eq!(after.messages, vec!["m1", "m2", "m3"]);
    }

    #[test]
    fn a_missing_anchor_reads_as_null() {
        let tail = TailRead {
            messages: vec!["m0"],
            entry_ids: vec!["x".into()],
        };
        assert_eq!(entries_after("e", &tail), None);
    }

    #[test]
    fn the_state_machine_keeps_one_read_in_flight() {
        // `createIdleMessageReads`: a request while a read
        // runs only remembers the session; the loop takes
        // it after the read settles.
        let mut reads = IdleMessageReads::new();
        assert!(reads.request("a"));
        assert_eq!(reads.take_next().as_deref(), Some("a"));
        // In flight: requests only update the remembered
        // session, never start a second read.
        assert!(!reads.request("b"));
        assert!(!reads.request("c"));
        assert_eq!(reads.take_next().as_deref(), Some("c"));
        // No pending session ends the loop and clears the
        // running flag.
        assert_eq!(reads.take_next(), None);
        assert!(!reads.is_running());
        // A fresh request after the loop starts it again.
        assert!(reads.request("d"));
        reads.finish();
        assert!(!reads.is_running());
    }

    #[test]
    fn wanted_gates_the_read_after_the_wait() {
        // The loop's `wanted(current)` check: a session no
        // longer wanted is skipped without reading it.
        assert!(should_read(|sid| sid == "shown", "shown"));
        assert!(!should_read(|sid| sid == "shown", "other"));
    }
}
