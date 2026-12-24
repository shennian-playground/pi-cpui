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

/// `entriesAfter`: the messages after `anchor`, or null when the read does not
/// reach back to it.
pub fn entries_after<T: Clone>(anchor: &str, tail: &TailRead<T>) -> Option<TailRead<T>> {
    let index = tail.entry_ids.iter().rposition(|entry_id| entry_id == anchor)?;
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
