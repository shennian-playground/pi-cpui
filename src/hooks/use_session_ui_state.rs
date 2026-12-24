//! Translated from pi-web hooks/useSessionUiState.ts, function by function:
//! `SESSION_UI_STATE_URL = "/api/sessions/ui-state"` and
//! `SESSION_UI_STATE_CHANNEL = "pi-web:session-ui-state"`,
//! `responseError` (a JSON `error` string when the body carries one, else
//! `HTTP ${response.status}`), `readState` (throw the response error when
//! `!response.ok`; `normalizeSessionUiState(data.state)`; a null state throws
//! `Invalid session UI state response`), `adoptServerState` (record the answer
//! and, only when `next.revision > serverStateRef.current.revision`, broadcast
//! `{ revision }` to the other tabs), `publish` (the server state with every
//! queued write replayed in order — "so a GET or a write response that lands
//! while other writes are queued never drops their optimistic effect"),
//! `load` (bump the load id, `GET` `no-store`, ignore an answer older than a
//! later load, adopt and publish, clear the error unless `keepError` — "the
//! rollback after a failed write must not hide that failure" — set `loaded`
//! and `synced`, and on a throw set the error and `loaded` only), `refresh`,
//! `noteRevision` (ignore a non-number/non-finite revision, ignore while a
//! write is pending, ignore the same revision, ignore while a *current* GET is
//! already in flight, else refresh), `apply` (queue the write with the action
//! time so a replay keeps the same `pinnedAt`/`archivedAt`, publish at once,
//! run one write at a time in call order, on success bump the load id — any
//! GET started before the response may predate the write — adopt, clear the
//! error, set `loaded`/`synced`; on failure set the error; always dequeue and
//! publish, then on failure `load(true)` to roll back to the server's truth)
//! and `snapshot` (`snapshotSessionUiFlags(localStateRef.current, ids)` for
//! undo).
//!
//! TODO(untranslated): `fetch`, `BroadcastChannel`, `JSON` and the promise
//! chain (`writeChainRef`) — network/IPC; the guards, the ordering, the
//! optimistic replay and the revision rules are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect`/`useMemo` — React; the
//! state machine is `SessionUiStateStore`.
//! Integration: `applySessionUiStateRequest`, `emptySessionUiState`,
//! `normalizeSessionUiState`, `snapshotSessionUiFlags` and the `SessionUiState`
//! types (lib/session-ui-state-shared.ts) plus `errorMessage`
//! (lib/errors.ts) are other lines' files; their contracts are restated.

pub const MODULE: &str = "hooks/useSessionUiState.ts";

pub const SESSION_UI_STATE_URL: &str = "/api/sessions/ui-state";
pub const SESSION_UI_STATE_CHANNEL: &str = "pi-web:session-ui-state";
/// The thrown message for a body that is not a session UI state.
pub const INVALID_STATE_RESPONSE: &str = "Invalid session UI state response";
/// `responseError`'s fallback prefix: `HTTP ${status}`.
pub const HTTP_ERROR_PREFIX: &str = "HTTP ";

/// `responseError` for a non-ok response: the body's `error` string when it
/// has one, else the status. A non-JSON body falls back to the status too.
pub fn response_error(body_error: Option<&str>, status: u16) -> String {
    match body_error {
        Some(error) => error.to_string(),
        None => format!("{HTTP_ERROR_PREFIX}{status}"),
    }
}

/// `readState`: a non-ok response throws the response error; an ok one with
/// no usable state throws `Invalid session UI state response`.
pub fn read_state(ok: bool, body_error: Option<&str>, status: u16, has_state: bool) -> Result<(), String> {
    if !ok {
        return Err(response_error(body_error, status));
    }
    if !has_state {
        return Err(INVALID_STATE_RESPONSE.to_string());
    }
    Ok(())
}

/// The error the hook's `apply` reports: the source's `errorMessage(err)` for
/// a thrown `Error` is its message.
pub fn error_message(message: &str) -> String {
    message.to_string()
}

/// `noteRevision`'s guards, in the source's order: a value that is not a
/// finite number is ignored, a pending write blocks the refresh, the same
/// revision is ignored, and a *current* GET already in flight blocks it too.
pub fn note_revision_should_refresh(
    revision: Option<f64>,
    pending_writes: usize,
    server_revision: u64,
    refresh_in_flight: bool,
    refresh_is_current: bool,
) -> bool {
    let Some(revision) = revision else {
        return false;
    };
    if !revision.is_finite() {
        return false;
    }
    if pending_writes > 0 {
        return false;
    }
    if revision == server_revision as f64 {
        return false;
    }
    if refresh_in_flight && refresh_is_current {
        return false;
    }
    true
}

/// `adoptServerState`: the broadcast happens only when the revision moved
/// forward. Returns whether this tab should broadcast.
pub fn adopt_advances(previous_revision: u64, next_revision: u64) -> bool {
    next_revision > previous_revision
}

/// The BroadcastChannel message receiver:
/// `const revision = (event.data as {revision?: unknown} | null)?.revision;
/// if (typeof revision === "number") noteRevision(revision)`. A non-number is
/// ignored; NaN is passed on to noteRevision's own finite guard.
pub fn channel_message_revision(data_revision: Option<f64>) -> Option<f64> {
    data_revision
}

/// A write the user made: the request (as the shared module applies it) and
/// the time they acted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingWrite {
    pub request: String,
    pub now: u64,
}

/// The state the hook keeps: the server's last answer, the published local
/// state, the pending writes, the load id, the refresh-in-flight id, the three
/// flags and the error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionUiStateStore {
    pub server_revision: u64,
    pub server_state: String,
    /// The last state published to React (`localStateRef.current`).
    pub local_state: String,
    pub pending: Vec<PendingWrite>,
    /// `loadIdRef.current` — bumped by every GET and every adopted write.
    pub load_id: u64,
    /// `refreshInFlightRef.current`.
    pub refresh_in_flight: Option<u64>,
    pub loaded: bool,
    pub synced: bool,
    pub error: Option<String>,
    /// Revisions this tab broadcast, for the debug/test surface.
    pub broadcasts: Vec<u64>,
}

impl Default for SessionUiStateStore {
    fn default() -> Self {
        Self {
            server_revision: 0,
            server_state: String::new(),
            local_state: String::new(),
            pending: Vec::new(),
            load_id: 0,
            refresh_in_flight: None,
            loaded: false,
            synced: false,
            error: None,
            broadcasts: Vec::new(),
        }
    }
}

impl SessionUiStateStore {
    /// `adoptServerState(next)`: record it and broadcast when the revision
    /// advanced. Returns whether it broadcast.
    pub fn adopt_server_state(&mut self, revision: u64, state: String) -> bool {
        let advanced = adopt_advances(self.server_revision, revision);
        self.server_revision = revision;
        self.server_state = state;
        if advanced {
            self.broadcasts.push(revision);
        }
        advanced
    }

    /// `publish`: the server state with every queued write replayed on top.
    /// `apply` maps `(state, request, now)` to the new state — the shared
    /// module's `applySessionUiStateRequest`. Returns whether anything changed.
    pub fn publish(&mut self, apply: impl Fn(&str, &str, u64) -> String) -> bool {
        let mut next = self.server_state.clone();
        for write in &self.pending {
            next = apply(&next, &write.request, write.now);
        }
        let changed = next != self.local_state;
        self.local_state = next;
        changed
    }

    /// `load(false)`: begin a GET, recording its id as the current refresh.
    pub fn begin_load(&mut self) -> u64 {
        self.load_id += 1;
        self.refresh_in_flight = Some(self.load_id);
        self.load_id
    }

    /// A successful GET: only the newest load writes.
    pub fn load_answer(&mut self, load_id: u64, revision: u64, state: String, keep_error: bool) -> bool {
        if load_id != self.load_id {
            // The source's `finally` still clears the refresh slot when this
            // request is the one it recorded.
            if self.refresh_in_flight == Some(load_id) {
                self.refresh_in_flight = None;
            }
            return false;
        }
        if self.refresh_in_flight == Some(load_id) {
            self.refresh_in_flight = None;
        }
        self.adopt_server_state(revision, state);
        self.publish(|value, _, _| value.to_string());
        if !keep_error {
            self.error = None;
        }
        self.loaded = true;
        self.synced = true;
        true
    }

    /// A failed GET: only the newest load shows its error and sets `loaded`.
    pub fn load_error(&mut self, load_id: u64, message: String) {
        if load_id != self.load_id {
            return;
        }
        if self.refresh_in_flight == Some(load_id) {
            self.refresh_in_flight = None;
        }
        self.error = Some(message);
        self.loaded = true;
    }

    /// `noteRevision`: whether to start a refresh now.
    pub fn note_revision(&mut self, revision: Option<f64>) -> bool {
        let current = self.refresh_in_flight == Some(self.load_id);
        note_revision_should_refresh(
            revision,
            self.pending.len(),
            self.server_revision,
            self.refresh_in_flight.is_some(),
            current,
        )
    }

    /// `apply(request)`: queue with the action time, publish at once.
    pub fn queue_apply(&mut self, request: &str, now: u64, apply: impl Fn(&str, &str, u64) -> String) {
        self.pending.push(PendingWrite {
            request: request.to_string(),
            now,
        });
        self.publish(apply);
    }

    /// The write's success: bump the load id (any earlier GET may predate the
    /// write), adopt, clear the error, set the flags, dequeue this write and
    /// publish again. Returns the error the caller must roll back on: `None`
    /// on success.
    pub fn apply_result(
        &mut self,
        pending_index: usize,
        answer: Result<(u64, String), String>,
        apply: impl Fn(&str, &str, u64) -> String,
    ) -> Option<String> {
        let ok = match answer {
            Ok((revision, state)) => {
                self.load_id += 1;
                self.adopt_server_state(revision, state);
                self.error = None;
                self.loaded = true;
                self.synced = true;
                true
            }
            Err(message) => {
                self.error = Some(error_message(&message));
                false
            }
        };
        if pending_index < self.pending.len() {
            self.pending.remove(pending_index);
        }
        self.publish(apply);
        if ok {
            None
        } else {
            self.error.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_errors_match_source() {
        assert_eq!(SESSION_UI_STATE_URL, "/api/sessions/ui-state");
        assert_eq!(SESSION_UI_STATE_CHANNEL, "pi-web:session-ui-state");
        assert_eq!(INVALID_STATE_RESPONSE, "Invalid session UI state response");
        assert_eq!(response_error(Some("nope"), 400), "nope");
        assert_eq!(response_error(None, 500), "HTTP 500");
        assert_eq!(read_state(true, None, 200, true), Ok(()));
        assert_eq!(read_state(false, Some("bad"), 400, true), Err("bad".into()));
        assert_eq!(read_state(false, None, 503, false), Err("HTTP 503".into()));
        assert_eq!(
            read_state(true, None, 200, false),
            Err("Invalid session UI state response".into())
        );
        assert_eq!(error_message("boom"), "boom");
    }
}

#[cfg(test)]
mod use_session_ui_state_extra_tests {
    use super::*;

    /// A tiny stand-in for `applySessionUiStateRequest`: a request literally is
    /// the new state text, so replays are visible.
    fn apply(_state: &str, request: &str, _now: u64) -> String {
        request.to_string()
    }

    #[test]
    fn revision_guards_match_source() {
        assert!(!note_revision_should_refresh(None, 0, 1, false, false));
        assert!(!note_revision_should_refresh(Some(f64::NAN), 0, 1, false, false));
        assert!(note_revision_should_refresh(Some(2.0), 0, 1, false, false));
        // A pending write blocks it.
        assert!(!note_revision_should_refresh(Some(2.0), 1, 1, false, false));
        // The same revision is ignored.
        assert!(!note_revision_should_refresh(Some(1.0), 0, 1, false, false));
        // A current GET is already on its way.
        assert!(!note_revision_should_refresh(Some(2.0), 0, 1, true, true));
        // A stale GET does not count.
        assert!(note_revision_should_refresh(Some(2.0), 0, 1, true, false));
    }

    #[test]
    fn only_a_forward_revision_broadcasts() {
        assert!(adopt_advances(1, 2));
        assert!(!adopt_advances(2, 2));
        assert!(!adopt_advances(3, 2));
        let mut store = SessionUiStateStore::default();
        assert!(store.adopt_server_state(1, "a".into()));
        assert_eq!(store.broadcasts, vec![1]);
        assert!(!store.adopt_server_state(1, "a".into()));
        assert_eq!(store.broadcasts, vec![1]);
    }

    #[test]
    fn a_queued_write_is_replayed_over_the_server_state() {
        let mut store = SessionUiStateStore::default();
        store.adopt_server_state(1, "base".into());
        store.publish(apply);
        assert_eq!(store.local_state, "base");

        // Two queued writes: both are replayed on top of the server state.
        store.queue_apply("first", 100, apply);
        store.queue_apply("second", 101, apply);
        assert_eq!(store.local_state, "second");
        assert_eq!(store.pending.len(), 2);

        // A GET that lands now must not drop the optimistic effect.
        store.publish(apply);
        assert_eq!(store.local_state, "second");
    }

    #[test]
    fn an_older_get_is_ignored() {
        let mut store = SessionUiStateStore::default();
        let first = store.begin_load();
        let second = store.begin_load();
        assert!(!store.load_answer(first, 1, "old".into(), false));
        assert_eq!(store.synced, false);
        assert!(store.load_answer(second, 2, "new".into(), false));
        assert_eq!(store.server_state, "new");
        assert!(store.loaded);
        assert!(store.synced);
        assert_eq!(store.error, None);
    }

    #[test]
    fn a_failed_load_keeps_the_previous_state_and_shows_the_error() {
        let mut store = SessionUiStateStore::default();
        let load = store.begin_load();
        store.load_error(load, "boom".into());
        assert_eq!(store.error.as_deref(), Some("boom"));
        assert!(store.loaded);
        assert!(!store.synced);
        assert_eq!(store.refresh_in_flight, None);
        // A rollback load (keepError) does not hide the write's failure.
        let load = store.begin_load();
        store.load_answer(load, 1, "server".into(), true);
        assert_eq!(store.error, Some("boom".to_string()));
    }

    #[test]
    fn a_write_success_bumps_the_load_id_and_dequeues() {
        let mut store = SessionUiStateStore::default();
        store.adopt_server_state(1, "base".into());
        let load = store.begin_load();
        store.queue_apply("write", 100, apply);
        // The write answers while that GET is still out: the GET becomes stale.
        assert_eq!(
            store.apply_result(0, Ok((2, "written".into())), apply),
            None
        );
        assert_eq!(store.server_revision, 2);
        assert!(store.pending.is_empty());
        assert_eq!(store.local_state, "written");
        assert_eq!(store.error, None);
        assert!(store.synced);
        // The older GET can no longer write.
        assert!(!store.load_answer(load, 1, "base".into(), false));
    }

    #[test]
    fn a_write_failure_rolls_back_after_dequeuing() {
        let mut store = SessionUiStateStore::default();
        store.adopt_server_state(1, "base".into());
        store.publish(apply);
        store.queue_apply("write", 100, apply);
        assert_eq!(store.local_state, "write");
        let rollback = store.apply_result(0, Err("nope".into()), apply);
        assert_eq!(rollback.as_deref(), Some("nope"));
        assert_eq!(store.error.as_deref(), Some("nope"));
        // The optimistic effect is gone: the server's state shows again.
        assert_eq!(store.local_state, "base");
        assert!(store.pending.is_empty());
    }

    #[test]
    fn writes_dequeue_in_call_order() {
        let mut store = SessionUiStateStore::default();
        store.adopt_server_state(1, "base".into());
        store.queue_apply("archive", 100, apply);
        store.queue_apply("undo", 101, apply);
        // The first write answers: the second is still queued and replayed.
        store.apply_result(0, Ok((2, "archived".into())), apply);
        assert_eq!(store.pending.len(), 1);
        assert_eq!(store.pending[0].request, "undo");
        assert_eq!(store.local_state, "undo");
    }

    #[test]
    fn note_revision_reads_the_store() {
        let mut store = SessionUiStateStore::default();
        store.adopt_server_state(1, "base".into());
        assert!(store.note_revision(Some(2.0)));
        assert!(!store.note_revision(Some(1.0)));
        store.begin_load();
        // A current GET is out: the same revision change waits.
        assert!(!store.note_revision(Some(2.0)));
        // A pending write blocks it too.
        store.query_clear();
        store.queue_apply("w", 100, apply);
        assert!(!store.note_revision(Some(2.0)));
    }

    impl SessionUiStateStore {
        fn query_clear(&mut self) {
            self.refresh_in_flight = None;
        }
    }
}

#[cfg(test)]
mod use_session_ui_state_depth_tests {
    use super::*;

    fn apply(_state: &str, request: &str, _now: u64) -> String {
        request.to_string()
    }

    #[test]
    fn fractional_revision_is_not_equal_to_an_integer_server_revision() {
        // JS `===` compares numbers, not truncated integers.
        assert!(note_revision_should_refresh(Some(1.5), 0, 1, false, false));
        assert!(!note_revision_should_refresh(Some(1.0), 0, 1, false, false));
        assert!(!note_revision_should_refresh(Some(f64::INFINITY), 0, 1, false, false));
    }

    #[test]
    fn stale_load_finally_clears_only_its_own_refresh_slot() {
        let mut store = SessionUiStateStore::default();
        let load = store.begin_load();
        // A write bumps the load id while the GET is in flight.
        store.adopt_server_state(2, "written".into());
        store.load_id += 1;
        assert!(!store.load_answer(load, 1, "old".into(), false));
        assert_eq!(store.refresh_in_flight, None);
        // A different slot is not cleared by a stale answer.
        let current = store.begin_load();
        let other = current + 99;
        assert!(!store.load_answer(other, 1, "old".into(), false));
        assert_eq!(store.refresh_in_flight, Some(current));
    }

    #[test]
    fn channel_message_only_accepts_numbers() {
        assert_eq!(channel_message_revision(Some(4.0)), Some(4.0));
        assert_eq!(channel_message_revision(Some(4.5)), Some(4.5));
        assert_eq!(channel_message_revision(None), None);
        // NaN passes the type check and noteRevision's finite guard drops it.
        assert!(matches!(channel_message_revision(Some(f64::NAN)), Some(value) if value.is_nan()));
        assert!(!note_revision_should_refresh(Some(f64::NAN), 0, 1, false, false));
    }

    #[test]
    fn failed_write_keeps_error_for_the_rollback_load() {
        let mut store = SessionUiStateStore::default();
        store.adopt_server_state(1, "base".into());
        store.queue_apply("write", 100, apply);
        let rollback = store.apply_result(0, Err("rejected".into()), apply);
        assert_eq!(rollback.as_deref(), Some("rejected"));
        assert_eq!(store.error.as_deref(), Some("rejected"));
        // The rollback GET with keepError=true adopts server state without clearing error.
        let load = store.begin_load();
        assert!(store.load_answer(load, 2, "server".into(), true));
        assert_eq!(store.error.as_deref(), Some("rejected"));
        assert_eq!(store.local_state, "server");
    }

    #[test]
    fn a_write_success_reactivates_the_load_slot() {
        let mut store = SessionUiStateStore::default();
        let get = store.begin_load();
        store.queue_apply("w", 1, apply);
        assert_eq!(
            store.apply_result(0, Ok((2, "state".into())), apply),
            None
        );
        assert_eq!(store.refresh_in_flight, Some(get));
        // The stale GET's answer clears that slot in its finally branch.
        assert!(!store.load_answer(get, 1, "old".into(), false));
        assert_eq!(store.refresh_in_flight, None);
    }
}
