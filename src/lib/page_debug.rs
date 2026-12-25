//! Translated from pi-web lib/page-debug.ts, function by function:
//! `pageId` (the page's id kept on the **window**, not in a module — a Fast
//! Refresh re-evaluates the module while the open stream keeps the id it was
//! opened with, and a new id would make the page's own stream look like
//! another page's; the existing string wins, else one is made from
//! `Date.now().toString(36)` plus eight base-36 random characters and stored),
//! `peekPageId` (the same value without creating it: null before the first
//! event stream), `liveSource` (the entry's source while it is open or
//! reconnecting: absent, or `readyState === 2` = `EVENT_SOURCE_CLOSED`, is
//! `undefined`), `pruneClosed` (drop every entry with no live source),
//! `trackEventSource(kind, source, label = null)` (prune first; the entry
//! `{ id: next++ , kind, label, createdAt: Date.now(), opens: 0, errors: 0,
//! lastOpenAt: null, lastErrorAt: null }`; add `"open"` and `"error"`
//! listeners that only count — the source's own `onopen`/`onerror`/
//! `onmessage` stay untouched; returns the source unchanged so a call site
//! reads `const es = trackEventSource("terminal", new EventSource(url))`),
//! `listTrackedEventSources` (live entries only, oldest first, `state: "open"`
//! when `readyState === 1` and `"connecting"` otherwise — tracking only
//! listens, it never opens, closes or reconnects a source), and the rest of
//! the module's page-side records (visibility history, the reached HTTP
//! protocol, the running poll record).
//!
//! TODO(untranslated): `WeakRef`, `EventSource` and its `write`/`readyState`
//! values, `performance`/`Symbol.for` on `globalThis` and the `debug-types`
//! shapes — runtime/DOM; the id rule, the counters, the state names and the
//! pruning are below.

pub const MODULE: &str = "lib/page-debug.ts";

/// The key the page id lives under on the window (`Symbol.for("pi-web:page-id")`).
pub const PAGE_ID_KEY: &str = "pi-web:page-id";
/// `EventSource.CLOSED`.
pub const EVENT_SOURCE_CLOSED: u32 = 2;
/// `EventSource.OPEN`.
pub const EVENT_SOURCE_OPEN: u32 = 1;
/// The two states `listTrackedEventSources` reports.
pub const SOURCE_STATE_OPEN: &str = "open";
pub const SOURCE_STATE_CONNECTING: &str = "connecting";
/// The two events tracking listens to.
pub const TRACKED_EVENT_OPEN: &str = "open";
pub const TRACKED_EVENT_ERROR: &str = "error";
/// The page id's random half: `Math.random().toString(36).slice(2, 10)`.
pub const PAGE_ID_RANDOM_LEN: usize = 8;

/// The three source kinds the debug panel groups by, as the comment's call
/// sites name them.
pub const SOURCE_KIND_AGENT: &str = "agent";
pub const SOURCE_KIND_TERMINAL: &str = "terminal";
pub const SOURCE_KIND_FILE_WATCH: &str = "file-watch";

/// The id generator's shape: `${Date.now().toString(36)}-${random.slice(2,10)}`.
pub fn make_page_id(now_ms: u64, random_base36: &str) -> String {
    let random_part: String = random_base36
        .trim_start_matches("0.")
        .chars()
        .take(PAGE_ID_RANDOM_LEN)
        .collect();
    format!("{}-{}", to_base36(now_ms), random_part)
}

fn to_base36(mut value: u64) -> String {
    if value == 0 {
        return "0".to_string();
    }
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out: Vec<u8> = Vec::new();
    while value > 0 {
        out.push(DIGITS[(value % 36) as usize]);
        value /= 36;
    }
    out.reverse();
    String::from_utf8(out).expect("ascii digits")
}

/// `pageId()`'s rule: an existing string is returned as it is; otherwise the
/// new id is stored.
pub fn page_id_from(existing: Option<&str>, generator: impl Fn() -> String) -> String {
    match existing {
        Some(id) => id.to_string(),
        None => generator(),
    }
}

/// `peekPageId()`: the stored id, or `None`.
pub fn peek_page_id(existing: Option<&str>) -> Option<String> {
    existing.map(|id| id.to_string())
}

/// A tracked source's bookkeeping: the entry the module's `Set` holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedSource {
    pub id: u64,
    pub kind: String,
    pub label: Option<String>,
    pub created_at: u64,
    pub opens: u64,
    pub errors: u64,
    pub last_open_at: Option<u64>,
    pub last_error_at: Option<u64>,
    /// The source's current `readyState`.
    pub ready_state: u32,
}

/// `liveSource(entry)`: the source counts while it is not closed.
pub fn live_source(ready_state: u32) -> bool {
    ready_state != EVENT_SOURCE_CLOSED
}

/// `state: source.readyState === 1 ? "open" : "connecting"`.
pub fn source_state_name(ready_state: u32) -> &'static str {
    if ready_state == EVENT_SOURCE_OPEN {
        SOURCE_STATE_OPEN
    } else {
        SOURCE_STATE_CONNECTING
    }
}

/// The registry behind `tracked` and `nextTrackedId`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PageDebugRegistry {
    pub tracked: Vec<TrackedSource>,
    pub next_tracked_id: u64,
}

impl PageDebugRegistry {
    pub fn new() -> Self {
        Self {
            tracked: Vec::new(),
            next_tracked_id: 1,
        }
    }

    /// `pruneClosed()`: drops every entry whose source closed.
    pub fn prune_closed(&mut self) -> usize {
        let before = self.tracked.len();
        self.tracked.retain(|entry| live_source(entry.ready_state));
        before - self.tracked.len()
    }

    /// `trackEventSource(kind, source, label)`: prune, add the entry with its
    /// fresh id, count the two listeners it installs (the listeners are what
    /// later bumps the counters). Returns the new entry's id.
    pub fn track(&mut self, kind: &str, label: Option<&str>, ready_state: u32, now: u64) -> u64 {
        self.prune_closed();
        let id = self.next_tracked_id;
        self.next_tracked_id += 1;
        self.tracked.push(TrackedSource {
            id,
            kind: kind.to_string(),
            label: label.map(|label| label.to_string()),
            created_at: now,
            opens: 0,
            errors: 0,
            last_open_at: None,
            last_error_at: None,
            ready_state,
        });
        id
    }

    /// The `"open"` listener: `opens += 1; lastOpenAt = Date.now()`.
    pub fn on_open(&mut self, id: u64, now: u64) {
        if let Some(entry) = self.tracked.iter_mut().find(|entry| entry.id == id) {
            entry.opens += 1;
            entry.last_open_at = Some(now);
        }
    }

    /// The `"error"` listener: `errors += 1; lastErrorAt = Date.now()`.
    pub fn on_error(&mut self, id: u64, now: u64) {
        if let Some(entry) = self.tracked.iter_mut().find(|entry| entry.id == id) {
            entry.errors += 1;
            entry.last_error_at = Some(now);
        }
    }

    /// `listTrackedEventSources`: live entries, oldest first, pruning the dead
    /// ones as it walks ("oldest first" is insertion order, which is creation
    /// order).
    pub fn list(&mut self) -> Vec<TrackedSource> {
        let mut list: Vec<TrackedSource> = Vec::new();
        let mut kept: Vec<TrackedSource> = Vec::new();
        for entry in self.tracked.drain(..) {
            if live_source(entry.ready_state) {
                kept.push(entry.clone());
                list.push(entry);
            }
        }
        self.tracked = kept;
        list
    }
}

/// A running poll's record, as `noteRunningPoll` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningPoll {
    pub started_at: u64,
    pub outcome: &'static str,
    pub http_status: Option<u16>,
    pub answered_at: Option<u64>,
}

/// `noteRunningPoll`: the three outcomes and the assignment-only rule (it
/// records what happened and nothing that changes how polling goes on).
pub const RUNNING_POLL_OK: &str = "ok";
pub const RUNNING_POLL_ERROR: &str = "error";
pub const RUNNING_POLL_ABORTED: &str = "aborted";

pub fn running_poll_outcome(aborted: bool, ok: bool) -> &'static str {
    if ok {
        RUNNING_POLL_OK
    } else if aborted {
        RUNNING_POLL_ABORTED
    } else {
        RUNNING_POLL_ERROR
    }
}

/// The page's own connection record: the visibility history and the HTTP
/// protocol it reached the server with. Tracking only listens, so this is a
/// plain record the panel reads.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PageConnections {
    pub sources: Vec<TrackedSource>,
    pub running_polls: Vec<RunningPoll>,
    pub visibility_states: Vec<&'static str>,
    pub protocol: Option<String>,
}

impl PageConnections {
    /// A visibilitychange record: the new state appended, the two values
    /// being the page's own names for `document.visibilityState`.
    pub fn note_visibility(&mut self, state: &'static str) {
        self.visibility_states.push(state);
    }

    /// The protocol the page reached the server with (`performance` entry
    /// type, or the Resource Timing's `nextHopProtocol`).
    pub fn note_protocol(&mut self, protocol: &str) {
        self.protocol = Some(protocol.to_string());
    }
}


use crate::lib::debug_types::{
    DebugPageVisibility, DebugPollOutcome, DebugRunningPoll, DebugRunningPollLast,
    DebugVisibilityState,
};

/// The visibility history `startPageVisibilityTracking`/`readPageVisibility`
/// keep: when tracking began, the last hide/show, and how often it hid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageVisibilityTracker {
    pub tracking_since: Option<u64>,
    pub last_hidden_at: Option<u64>,
    pub last_visible_at: Option<u64>,
    pub hidden_count: u64,
}

impl PageVisibilityTracker {
    /// `startPageVisibilityTracking`: once per page, and only with a
    /// document. Returns whether this call started it (the caller then
    /// installs the passive listener).
    pub fn start_page_visibility_tracking(&mut self, now: u64, has_document: bool) -> bool {
        if self.tracking_since.is_some() || !has_document {
            return false;
        }
        self.tracking_since = Some(now);
        true
    }

    /// `recordVisibility`: a hide stamps and counts; anything else is a show.
    pub fn record_visibility(&mut self, hidden: bool, now: u64) {
        if hidden {
            self.last_hidden_at = Some(now);
            self.hidden_count += 1;
        } else {
            self.last_visible_at = Some(now);
        }
    }

    /// `readPageVisibility`: the current state beside the history.
    pub fn read_page_visibility(&self, currently_hidden: bool) -> DebugPageVisibility {
        DebugPageVisibility {
            state: if currently_hidden {
                DebugVisibilityState::Hidden
            } else {
                DebugVisibilityState::Visible
            },
            tracking_since: self.tracking_since,
            last_hidden_at: self.last_hidden_at,
            last_visible_at: self.last_visible_at,
            hidden_count: self.hidden_count,
        }
    }
}

/// The running-poll aggregate `noteRunningPoll`/`readRunningPoll` keep.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RunningPollTracker {
    pub count: u64,
    pub failures: u64,
    pub last: Option<DebugRunningPollLast>,
}

impl RunningPollTracker {
    /// `noteRunningPoll`: records one finished poll. `ended_at` is when its
    /// answer was read; without one the poll is measured up to `now`.
    /// Duration never goes below zero.
    pub fn note_running_poll(
        &mut self,
        started_at: u64,
        outcome: DebugPollOutcome,
        http_status: Option<u16>,
        ended_at: Option<u64>,
        now: u64,
    ) {
        self.count += 1;
        if outcome == DebugPollOutcome::Error {
            self.failures += 1;
        }
        self.last = Some(DebugRunningPollLast {
            at: now,
            duration_ms: ended_at.unwrap_or(now).saturating_sub(started_at),
            outcome,
            http_status,
        });
    }

    /// `readRunningPoll`: a copy, so callers cannot rewrite the record.
    pub fn read_running_poll(&self) -> DebugRunningPoll {
        DebugRunningPoll {
            count: self.count,
            failures: self.failures,
            last: self.last.clone(),
        }
    }
}

/// `readHttpProtocol`: the navigation entry's `nextHopProtocol` when the
/// browser says, else plain `http:` means HTTP/1.1, else unknown. No
/// performance API at all is unknown, whatever the location.
pub fn read_http_protocol(
    has_performance: bool,
    next_hop_protocol: Option<&str>,
    location_protocol: Option<&str>,
) -> Option<String> {
    if !has_performance {
        return None;
    }
    if let Some(protocol) = next_hop_protocol.filter(|protocol| !protocol.is_empty()) {
        return Some(protocol.to_string());
    }
    if location_protocol == Some("http:") {
        return Some("http/1.1".to_string());
    }
    None
}

#[cfg(test)]
mod page_debug_depth2_tests {
    use super::*;

    #[test]
    fn visibility_tracking_starts_once_and_counts_hides() {
        let mut tracker = PageVisibilityTracker::default();
        assert!(!tracker.start_page_visibility_tracking(100, false));
        assert!(tracker.start_page_visibility_tracking(100, true));
        assert!(!tracker.start_page_visibility_tracking(200, true));
        tracker.record_visibility(true, 300);
        tracker.record_visibility(false, 400);
        tracker.record_visibility(true, 500);
        let read = tracker.read_page_visibility(true);
        assert_eq!(read.state, DebugVisibilityState::Hidden);
        assert_eq!(read.tracking_since, Some(100));
        assert_eq!(read.last_hidden_at, Some(500));
        assert_eq!(read.last_visible_at, Some(400));
        assert_eq!(read.hidden_count, 2);
    }

    #[test]
    fn running_polls_count_failures_and_clamp_duration() {
        let mut tracker = RunningPollTracker::default();
        tracker.note_running_poll(1000, DebugPollOutcome::Ok, Some(200), Some(1250), 1300);
        tracker.note_running_poll(2000, DebugPollOutcome::Error, Some(500), None, 2100);
        tracker.note_running_poll(3000, DebugPollOutcome::Aborted, None, Some(2900), 3100);
        let read = tracker.read_running_poll();
        assert_eq!(read.count, 3);
        assert_eq!(read.failures, 1);
        let last = read.last.unwrap();
        assert_eq!(last.at, 3100);
        assert_eq!(last.duration_ms, 0);
        assert_eq!(last.http_status, None);
    }

    #[test]
    fn http_protocol_prefers_the_navigation_entry() {
        assert_eq!(read_http_protocol(true, Some("h2"), Some("http:")).as_deref(), Some("h2"));
        assert_eq!(read_http_protocol(true, Some(""), Some("http:")).as_deref(), Some("http/1.1"));
        assert_eq!(read_http_protocol(true, None, Some("https:")), None);
        assert_eq!(read_http_protocol(false, Some("h2"), Some("http:")), None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_constants_match_source() {
        assert_eq!(PAGE_ID_KEY, "pi-web:page-id");
        assert_eq!(EVENT_SOURCE_CLOSED, 2);
        assert_eq!(EVENT_SOURCE_OPEN, 1);
        assert_eq!(SOURCE_STATE_OPEN, "open");
        assert_eq!(SOURCE_STATE_CONNECTING, "connecting");
        assert_eq!(TRACKED_EVENT_OPEN, "open");
        assert_eq!(TRACKED_EVENT_ERROR, "error");
        assert_eq!(SOURCE_KIND_AGENT, "agent");
        assert_eq!(SOURCE_KIND_TERMINAL, "terminal");
        assert_eq!(SOURCE_KIND_FILE_WATCH, "file-watch");
    }

    #[test]
    fn the_page_id_is_kept_and_never_regenerated() {
        assert_eq!(page_id_from(Some("abc"), || "new".into()), "abc");
        assert_eq!(page_id_from(None, || "new".into()), "new");
        assert_eq!(peek_page_id(Some("abc")), Some("abc".to_string()));
        assert_eq!(peek_page_id(None), None);
        // `Date.now().toString(36)` and an 8-character random tail.
        let id = make_page_id(1_700_000_000_000, "0.abcdef1234");
        assert!(id.contains('-'));
        let (stamp, random) = id.split_once('-').unwrap();
        assert!(!stamp.is_empty());
        assert_eq!(random, "abcdef12");
        assert_eq!(to_base36(35), "z");
        assert_eq!(to_base36(36), "10");
        assert_eq!(to_base36(0), "0");
    }
}

#[cfg(test)]
mod page_debug_extra_tests {
    use super::*;

    #[test]
    fn only_a_live_source_is_listed() {
        assert!(live_source(0));
        assert!(live_source(1));
        assert!(!live_source(2));
        assert_eq!(source_state_name(0), "connecting");
        assert_eq!(source_state_name(1), "open");
        assert_eq!(source_state_name(2), "connecting");
    }

    #[test]
    fn tracking_counts_and_prunes() {
        let mut registry = PageDebugRegistry::new();
        let first = registry.track("agent", None, 0, 1000);
        let second = registry.track("terminal", Some("t1"), 1, 1001);
        assert_eq!((first, second), (1, 2));
        registry.on_open(first, 1100);
        registry.on_error(first, 1200);
        let listed = registry.list();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].opens, 1);
        assert_eq!(listed[0].last_open_at, Some(1100));
        assert_eq!(listed[0].errors, 1);
        assert_eq!(listed[0].last_error_at, Some(1200));
        assert_eq!(listed[1].label.as_deref(), Some("t1"));

        // The first source closes: the next track prunes it and the list drops it.
        registry.tracked[0].ready_state = EVENT_SOURCE_CLOSED;
        let third = registry.track("file-watch", None, 0, 1300);
        assert_eq!(third, 3);
        let listed = registry.list();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|entry| entry.id != first));
    }

    #[test]
    fn the_list_is_oldest_first_and_live_only() {
        let mut registry = PageDebugRegistry::new();
        registry.track("agent", None, 0, 10);
        registry.track("terminal", None, 0, 20);
        registry.tracked[1].ready_state = EVENT_SOURCE_CLOSED;
        let listed = registry.list();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, 1);
        // The closed entry was pruned from the registry too.
        assert_eq!(registry.tracked.len(), 1);
    }

    #[test]
    fn the_poll_outcome_names_match_source() {
        assert_eq!(running_poll_outcome(false, true), "ok");
        assert_eq!(running_poll_outcome(true, false), "aborted");
        assert_eq!(running_poll_outcome(false, false), "error");
        // An ok poll is ok even if the signal was aborted afterwards: the
        // source sets the outcome to "ok" right after the status check.
        assert_eq!(running_poll_outcome(true, true), "ok");
    }

    #[test]
    fn the_connection_record_keeps_its_history() {
        let mut connections = PageConnections::default();
        connections.note_visibility("visible");
        connections.note_visibility("hidden");
        connections.note_visibility("visible");
        assert_eq!(connections.visibility_states.len(), 3);
        connections.note_protocol("h2");
        assert_eq!(connections.protocol.as_deref(), Some("h2"));
    }
}

#[cfg(test)]
mod page_debug_depth_tests {
    use super::*;

    #[test]
    fn the_page_id_rule_matches_source() {
        // `${Date.now().toString(36)}-${random.slice(2,10)}`.
        let id = make_page_id(1_700_000_000_000, "0.abcdef1234");
        let (stamp, random) = id.split_once('-').unwrap();
        assert_eq!(stamp, to_base36(1_700_000_000_000));
        assert_eq!(random, "abcdef12");
        // An existing string wins; a new one is made
        // and stored.
        assert_eq!(page_id_from(Some("abc"), || "new".into()), "abc");
        assert_eq!(page_id_from(None, || "new".into()), "new");
        assert_eq!(peek_page_id(Some("abc")), Some("abc".to_string()));
        assert_eq!(peek_page_id(None), None);
    }

    #[test]
    fn the_source_states_match_the_event_source_constants() {
        assert_eq!(EVENT_SOURCE_OPEN, 1);
        assert_eq!(EVENT_SOURCE_CLOSED, 2);
        assert_eq!(source_state_name(1), "open");
        assert_eq!(source_state_name(2), "connecting");
        assert_eq!(source_state_name(0), "connecting");
        assert!(live_source(1));
        assert!(!live_source(2));
    }

    #[test]
    fn the_registry_prunes_closed_sources() {
        let mut registry = PageDebugRegistry::new();
        let first = registry.track("agent", None, 0, 1000);
        let second = registry.track("terminal", Some("t"), 1, 1001);
        assert_eq!((first, second), (1, 2));
        registry.on_open(first, 1100);
        registry.on_error(first, 1200);
        let listed = registry.list();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].opens, 1);
        assert_eq!(listed[0].last_open_at, Some(1100));
        assert_eq!(listed[0].errors, 1);
        assert_eq!(listed[0].last_error_at, Some(1200));
        assert_eq!(listed[1].label.as_deref(), Some("t"));
        // Closing the first prunes it from the
        // registry and the list.
        registry.tracked[0].ready_state = EVENT_SOURCE_CLOSED;
        let third = registry.track("file-watch", None, 0, 1300);
        assert_eq!(third, 3);
        let listed = registry.list();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().all(|entry| entry.id != first));
    }

    #[test]
    fn the_poll_outcome_names_match_source() {
        assert_eq!(running_poll_outcome(false, true), "ok");
        assert_eq!(running_poll_outcome(true, false), "aborted");
        assert_eq!(running_poll_outcome(false, false), "error");
        // An ok poll is ok even if the signal was
        // aborted afterwards.
        assert_eq!(running_poll_outcome(true, true), "ok");
    }
}
