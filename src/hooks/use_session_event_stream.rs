//! Translated from pi-web hooks/useSessionEventStream.ts, function by function:
//! the six timing constants (`EVENT_STREAM_IDLE_GRACE_MS = 30_000`,
//! `EVENT_STREAM_GRACE_POLL_MS = 600`, `EVENT_STREAM_READY_TIMEOUT_MS =
//! 60_000`, `EVENT_STREAM_RECONNECT_DELAY_MS = 1_000`,
//! `SESSION_LEASE_RENEW_INTERVAL_MS = 30_000`, `EVENT_STREAM_STALE_MS =
//! AGENT_EVENT_HEARTBEAT_MS * 2.5`), `sessionLeaseUrl` (`/api/agent/${sid}/lease`
//! with the id URI-encoded), `EventStreamGraceCheck` (`"keep" | "poll" |
//! "close"`), `wantsEventStream(sid)` (mounted, not the ended session, the
//! current session, and either a run, a live grace, or the selected session
//! not released), `scheduleEventStreamClose`'s grace (cancel any previous
//! grace, return when the session is the selected one, mark the grace active
//! with a generation, then `checkAfter(EVENT_STREAM_IDLE_GRACE_MS)`: `check`
//! bails unless still current, calls `checkGraceEnd(sid, isCurrent)` — a throw
//! counts as `"poll"` — `"poll"` re-arms after `EVENT_STREAM_GRACE_POLL_MS`,
//! anything else clears the grace and closes with `"grace_end"` on `"close"`),
//! `withSessionStartStream` (a fresh composer holds a stream while the request
//! is out and closes it with `"grace_end"` after unless the page still needs
//! it: an extension UI, a run or a bash command), `requestLease` (one request
//! per session — a pending one is shared; `POST` with `no-store` and an abort
//! after `SESSION_LEASE_TIMEOUT_MS`; an aborted or `TypeError` answer is
//! `"unanswered"`, a non-ok or non-JSON one is `null`; the debug record's
//! `requests`/`unanswered`/`errors`/`last`), the hidden-page release effect
//! (releasable when not disposed, the page is hidden, not yet released, the
//! same session, nothing running, no bash; a lease reply that
//! `canReleaseHiddenEventStream` refuses re-arms; a release sets
//! `releasedRef`, counts it and closes with `"released"`; a visible page
//! disarms), `reattachEventStream` (only while released and not ended; clears
//! the flag, counts it with the reason, bumps `reattachCount`, then maintains
//! the connection and calls `onReattached`), the lease-renewal effect (renew
//! at once and every `SESSION_LEASE_RENEW_INTERVAL_MS`; while hidden, a reply
//! that `sessionLeaseShowsActivity` accepts reattaches with `"activity"`; on
//! becoming visible reattach with `"visible"` and renew at once) and
//! `readDebugSnapshot` (page id, both session ids, mounted, wants-stream, the
//! connection snapshot, released/reattached counters, the two due times, the
//! run flags and the lease record — refs and copies only).
//!
//! TODO(untranslated): `EventSource`, `fetch`, `AbortController`, `setTimeout`/
//! `setInterval`, `document.visibilityState`/`visibilitychange` and the
//! `AgentEventConnection` object — network, timers and DOM; the guards, the
//! grace machine, the lease sharing and every constant are below.
//! TODO(untranslated): `useState`/`useRef`/`useEffect`/`useCallback` — React;
//! the state is `EventStreamState`.
//! Integration: `AgentEventConnection`, `canReleaseHiddenEventStream`,
//! `SESSION_LEASE_TIMEOUT_MS`, `sessionLeaseShowsActivity`, `SessionLeaseReply`
//! (lib/agent-event-connection.ts), `AGENT_EVENT_HEARTBEAT_MS`
//! (lib/agent-event-wire.ts), the `DebugClient*` types (lib/debug-types.ts),
//! `pageId`/`peekPageId`/`trackEventSource` (lib/page-debug.ts) and
//! `HIDDEN_PAGE_GRACE_MS` (hooks/usePageHidden.ts — this same line's file) are
//! other files; the two heartbeat-derived numbers are parameters here.

pub const MODULE: &str = "hooks/useSessionEventStream.ts";

/// A session left mid-run keeps its stream this long after the run.
pub const EVENT_STREAM_IDLE_GRACE_MS: u64 = 30_000;
/// How often a grace that found a compaction under way checks again.
pub const EVENT_STREAM_GRACE_POLL_MS: u64 = 600;
pub const EVENT_STREAM_READY_TIMEOUT_MS: u64 = 60_000;
pub const EVENT_STREAM_RECONNECT_DELAY_MS: u64 = 1_000;
pub const SESSION_LEASE_RENEW_INTERVAL_MS: u64 = 30_000;
/// The stale multiplier: `AGENT_EVENT_HEARTBEAT_MS * 2.5`.
pub const EVENT_STREAM_STALE_MULTIPLIER: f64 = 2.5;
/// The three close reasons this hook passes.
pub const CLOSE_REASON_DESELECTED: &str = "deselected";
pub const CLOSE_REASON_GRACE_END: &str = "grace_end";
pub const CLOSE_REASON_RELEASED: &str = "released";
/// The two reattach reasons.
pub const REATTACH_REASON_VISIBLE: &str = "visible";
pub const REATTACH_REASON_ACTIVITY: &str = "activity";
/// The debug label for an agent source.
pub const AGENT_DEBUG_LABEL: &str = "agent";
/// The `console.error` string when maintenance fails.
pub const ERR_MAINTAIN_EVENT_STREAM: &str = "Failed to maintain the agent event stream:";
/// The two `visibilityState` values the effects distinguish.
pub const VISIBILITY_HIDDEN: &str = "hidden";
pub const VISIBILITY_VISIBLE: &str = "visible";

/// `sessionLeaseUrl(sid)`: `` `/api/agent/${encodeURIComponent(sid)}/lease` ``.
pub fn session_lease_url(sid: &str) -> String {
    format!("/api/agent/{}/lease", encode_uri_component(sid))
}

/// The event stream's URL: `` `/api/agent/${encodeURIComponent(sid)}/events?holder=${encodeURIComponent(pageId())}&outputDeltas=1` ``.
pub fn session_events_url(sid: &str, page_id: &str) -> String {
    format!(
        "/api/agent/{}/events?holder={}&outputDeltas=1",
        encode_uri_component(sid),
        encode_uri_component(page_id)
    )
}

/// `encodeURIComponent` for the ids and page ids these URLs carry.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'!' | b'~'
            | b'*' | b'\'' | b'(' | b')' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// `EVENT_STREAM_STALE_MS = AGENT_EVENT_HEARTBEAT_MS * 2.5` — "a ready stream
/// silent for two and a half heartbeats is dead".
pub fn event_stream_stale_ms(heartbeat_ms: u64) -> u64 {
    (heartbeat_ms as f64 * EVENT_STREAM_STALE_MULTIPLIER) as u64
}

/// What the end of a left session's grace found on the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventStreamGraceCheck {
    Keep,
    Poll,
    Close,
}

/// The lease's answer, as far as this hook's decisions go: the reply's three
/// flags, `"unanswered"`, an error (`null`), or — in the kill path — the
/// branch's `"poll"` outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaseOutcome {
    Reply {
        running: bool,
        awaiting_input: bool,
        subagents_active: bool,
    },
    Unanswered,
    Error,
}

/// The three outcomes the debug record counts.
pub fn lease_outcome_label(outcome: LeaseOutcome) -> &'static str {
    match outcome {
        LeaseOutcome::Reply { .. } => "reply",
        LeaseOutcome::Unanswered => "unanswered",
        LeaseOutcome::Error => "error",
    }
}

/// A `Request`'s throw: a timeout (the signal aborted) or a `TypeError` is
/// `"unanswered"`; anything else (a non-JSON body) is an error reply.
pub fn lease_outcome_from_throw(aborted: bool, type_error: bool) -> LeaseOutcome {
    if aborted || type_error {
        LeaseOutcome::Unanswered
    } else {
        LeaseOutcome::Error
    }
}

/// `checkGraceEnd`'s throw: the grace keeps the stream alive while state
/// cannot be verified (`outcome = "poll"`).
pub fn grace_check_from_error() -> EventStreamGraceCheck {
    EventStreamGraceCheck::Poll
}

/// The grace's `isCurrent()` guard: the generation matches, the session is
/// still the current one and the grace is still active.
pub fn grace_is_current(
    generation: u64,
    current_generation: u64,
    session_matches: bool,
    grace_active: bool,
) -> bool {
    generation == current_generation && session_matches && grace_active
}

/// `scheduleEventStreamClose`'s early return: the selected session keeps its
/// own.
pub fn grace_may_start(session_is_selected: bool) -> bool {
    !session_is_selected
}

/// `withSessionStartStream`'s release guard, all five conditions.
pub fn session_start_stream_may_close(
    fresh: bool,
    still_fresh: bool,
    session_matches: bool,
    extension_ui_count: usize,
    agent_running: bool,
    bash_running: bool,
) -> bool {
    fresh
        && still_fresh
        && session_matches
        && extension_ui_count == 0
        && !agent_running
        && !bash_running
}

/// The hidden-page release's `releasable()`, all seven conditions.
pub fn hidden_release_releasable(
    disposed: bool,
    hidden: bool,
    released: bool,
    session_matches: bool,
    session_prop_matches: bool,
    agent_running: bool,
    bash_running: bool,
) -> bool {
    !disposed
        && hidden
        && !released
        && session_matches
        && session_prop_matches
        && !agent_running
        && !bash_running
}

/// The hidden release's reply check is `canReleaseHiddenEventStream(reply)`:
/// the caller passes it in; the hook's own guard is the `releasable()` call
/// before and after the await.
pub fn hidden_release_decision(
    releasable_before: bool,
    releasable_after: bool,
    can_release: bool,
) -> HiddenReleaseStep {
    if !releasable_before {
        return HiddenReleaseStep::Abandon;
    }
    if !releasable_after {
        return HiddenReleaseStep::Abandon;
    }
    if !can_release {
        return HiddenReleaseStep::ArmAgain;
    }
    HiddenReleaseStep::Release
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HiddenReleaseStep {
    Abandon,
    ArmAgain,
    Release,
}

/// `reattachEventStream`'s guard: only a released stream, and never the
/// ended session.
pub fn may_reattach(released: bool, session_ended: bool) -> bool {
    released && !session_ended
}

/// The renewal tick's activity check: only while hidden, and the reply must
/// show something under way (`sessionLeaseShowsActivity`).
pub fn renew_may_reattach(disposed: bool, hidden: bool, lease_shows_activity: bool) -> bool {
    !disposed && hidden && lease_shows_activity
}

/// `requestLease`'s sharing slot: `(sid, promise)` — one request per session;
/// a renewal or hidden-release check for the same session reuses it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LeaseRequestSlot {
    pub sid: Option<String>,
    pub in_flight: bool,
}

impl LeaseRequestSlot {
    /// A request for `sid`: reuse the pending one only when it is the same
    /// session; otherwise start a new one.
    pub fn begin(&mut self, sid: &str) -> bool {
        if self.in_flight && self.sid.as_deref() == Some(sid) {
            return false;
        }
        self.sid = Some(sid.to_string());
        self.in_flight = true;
        true
    }

    /// `finally`: clear only if this request is still the slot's.
    pub fn finish(&mut self, sid: &str) -> bool {
        if self.in_flight && self.sid.as_deref() == Some(sid) {
            self.in_flight = false;
            self.sid = None;
            true
        } else {
            false
        }
    }
}

/// The normalized `last.reply` the lease debug record keeps (`=== true`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaseReplySnapshot {
    pub running: bool,
    pub awaiting_input: bool,
    pub subagents_active: bool,
}

/// One finished lease request's debug record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaseLast {
    pub at: u64,
    pub duration_ms: u64,
    pub outcome: &'static str,
    pub http_status: Option<u16>,
    pub reply: Option<LeaseReplySnapshot>,
}

/// The debug record of the lease requests (`leaseDebugRef`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LeaseDebug {
    pub renew_started_at: Option<u64>,
    pub in_flight_since: Option<u64>,
    pub requests: u64,
    pub unanswered: u64,
    pub errors: u64,
    pub last_outcome: Option<&'static str>,
    pub last: Option<LeaseLast>,
}

impl LeaseDebug {
    /// A request starting: `inFlightSince = startedAt; requests += 1`.
    pub fn begin(&mut self, started_at: u64) {
        self.in_flight_since = Some(started_at);
        self.requests += 1;
    }

    /// The `finally`: `inFlightSince = null`, the counters and the label.
    pub fn finish(&mut self, outcome: LeaseOutcome) {
        self.in_flight_since = None;
        match outcome {
            LeaseOutcome::Unanswered => self.unanswered += 1,
            LeaseOutcome::Error => self.errors += 1,
            LeaseOutcome::Reply { .. } => {}
        }
        self.last_outcome = Some(lease_outcome_label(outcome));
    }

    /// `requestLease`'s `finally` record: `durationMs = max(0, at - startedAt)`,
    /// the label, http status, and the reply normalized with `=== true`.
    pub fn finish_at(
        &mut self,
        started_at: u64,
        at: u64,
        http_status: Option<u16>,
        outcome: LeaseOutcome,
    ) {
        self.finish(outcome);
        let reply = match outcome {
            LeaseOutcome::Reply {
                running,
                awaiting_input,
                subagents_active,
            } => Some(LeaseReplySnapshot {
                running,
                awaiting_input,
                subagents_active,
            }),
            _ => None,
        };
        self.last = Some(LeaseLast {
            at,
            duration_ms: at.saturating_sub(started_at),
            outcome: lease_outcome_label(outcome),
            http_status,
            reply,
        });
    }
}

/// `wantsEventStream(sid)`.
pub fn wants_event_stream(
    mounted: bool,
    ended_session_matches: bool,
    session_matches: bool,
    agent_running: bool,
    grace_active: bool,
    selected_matches: bool,
    released: bool,
) -> bool {
    mounted
        && !ended_session_matches
        && session_matches
        && (agent_running || grace_active || (selected_matches && !released))
}

/// The hook's state: the grace, the release, the reattach counter, the lease
/// sharing and the three debug records.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EventStreamState {
    /// `graceGenerationRef`.
    pub grace_generation: u64,
    pub grace_active: bool,
    pub grace_due_at: Option<u64>,
    pub grace_timer_armed: bool,
    /// `releasedRef`.
    pub released: bool,
    /// `reattachCount`.
    pub reattach_count: u64,
    /// Whether a lease request for this session is already in flight.
    pub lease_in_flight: bool,
    pub lease_debug: LeaseDebug,
    pub release_count: u64,
    pub reattach_debug_count: u64,
    pub reattach_last_reason: Option<&'static str>,
    pub hidden_release_due_at: Option<u64>,
    pub hidden_timer_armed: bool,
}

impl EventStreamState {
    /// `cancelEventStreamGrace`: bump the generation (which makes every
    /// in-flight check stale), clear the active flag, the due time and the
    /// timer.
    pub fn cancel_grace(&mut self) {
        self.grace_generation += 1;
        self.grace_active = false;
        self.grace_due_at = None;
        self.grace_timer_armed = false;
    }

    /// `scheduleEventStreamClose(sid)`: cancel first, then the selected
    /// session keeps its own.
    pub fn schedule_close(&mut self, session_is_selected: bool, now: u64) -> bool {
        // The source calls cancelEventStreamGrace() first, so a selected
        // session's call still bumps the generation and clears any old grace.
        self.cancel_grace();
        if !grace_may_start(session_is_selected) {
            return false;
        }
        self.grace_active = true;
        self.grace_timer_armed = true;
        self.grace_due_at = Some(now + EVENT_STREAM_IDLE_GRACE_MS);
        true
    }

    /// The grace's `checkAfter(ms)` re-arm.
    pub fn arm_grace_check(&mut self, ms: u64, now: u64) {
        self.grace_timer_armed = true;
        self.grace_due_at = Some(now + ms);
    }

    /// A grace check's outcome: `"poll"` re-arms after
    /// `EVENT_STREAM_GRACE_POLL_MS`; `"keep"` clears the timer without closing;
    /// `"close"` clears the grace and reports the close. The caller must have
    /// already checked `isCurrent()`.
    pub fn grace_outcome(&mut self, outcome: EventStreamGraceCheck, now: u64) -> GraceOutcome {
        match outcome {
            EventStreamGraceCheck::Poll => {
                self.arm_grace_check(EVENT_STREAM_GRACE_POLL_MS, now);
                GraceOutcome::Poll
            }
            EventStreamGraceCheck::Keep => {
                // The source clears graceActiveRef/timer/due for any non-poll
                // outcome; only "close" closes the stream.
                self.grace_active = false;
                self.grace_timer_armed = false;
                self.grace_due_at = None;
                GraceOutcome::Keep
            }
            EventStreamGraceCheck::Close => {
                self.grace_active = false;
                self.grace_timer_armed = false;
                self.grace_due_at = None;
                GraceOutcome::Close
            }
        }
    }

    /// The page hidden release: mark released, count it, close with
    /// `"released"`.
    pub fn release_hidden(&mut self, now: u64) -> String {
        self.released = true;
        self.release_count += 1;
        self.grace_timer_armed = false;
        self.hidden_timer_armed = false;
        self.hidden_release_due_at = None;
        let _ = now;
        CLOSE_REASON_RELEASED.to_string()
    }

    /// `reattachEventStream`: clear the release, count it with its reason,
    /// bump the reattach counter. The caller then maintains the connection and
    /// calls `onReattached`.
    pub fn reattach(&mut self, reason: &'static str) -> bool {
        self.released = false;
        self.reattach_count += 1;
        self.reattach_debug_count += 1;
        self.reattach_last_reason = Some(reason);
        true
    }

    /// The hidden page's grace timer being armed: one timer only.
    pub fn arm_hidden_release(&mut self, now: u64) -> bool {
        if self.hidden_timer_armed {
            return false;
        }
        self.hidden_timer_armed = true;
        self.hidden_release_due_at = Some(now + HIDDEN_PAGE_GRACE_MS);
        true
    }

    /// A visible page disarms the hidden release timer.
    pub fn disarm_hidden_release(&mut self) {
        self.hidden_timer_armed = false;
        self.hidden_release_due_at = None;
    }
}

/// `HIDDEN_PAGE_GRACE_MS` from hooks/usePageHidden.ts (this same line).
pub const HIDDEN_PAGE_GRACE_MS: u64 = 30_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraceOutcome {
    Poll,
    Keep,
    Close,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_and_urls_match_source() {
        assert_eq!(EVENT_STREAM_IDLE_GRACE_MS, 30_000);
        assert_eq!(EVENT_STREAM_GRACE_POLL_MS, 600);
        assert_eq!(EVENT_STREAM_READY_TIMEOUT_MS, 60_000);
        assert_eq!(EVENT_STREAM_RECONNECT_DELAY_MS, 1_000);
        assert_eq!(SESSION_LEASE_RENEW_INTERVAL_MS, 30_000);
        assert_eq!(EVENT_STREAM_STALE_MULTIPLIER, 2.5);
        assert_eq!(event_stream_stale_ms(4_000), 10_000);
        assert_eq!(session_lease_url("s 1"), "/api/agent/s%201/lease");
        assert_eq!(
            session_events_url("s1", "p 1"),
            "/api/agent/s1/events?holder=p%201&outputDeltas=1"
        );
        assert_eq!(HIDDEN_PAGE_GRACE_MS, 30_000);
    }
}

#[cfg(test)]
mod use_session_event_stream_extra_tests {
    use super::*;

    #[test]
    fn wants_the_stream_only_for_the_active_one() {
        assert!(wants_event_stream(true, false, true, false, false, true, false));
        // Not mounted or ended: never.
        assert!(!wants_event_stream(false, false, true, true, false, true, false));
        assert!(!wants_event_stream(true, true, true, true, false, true, false));
        // Another session.
        assert!(!wants_event_stream(true, false, false, true, false, true, false));
        // A run keeps it even when released.
        assert!(wants_event_stream(true, false, true, true, false, true, true));
        // A live grace keeps it too.
        assert!(wants_event_stream(true, false, true, false, true, true, true));
        // The selected, released and idle session lets it go.
        assert!(!wants_event_stream(true, false, true, false, false, true, true));
    }

    #[test]
    fn a_grace_starts_only_for_a_left_session() {
        let mut state = EventStreamState::default();
        // Cancel runs before the selected check, so the generation bumps even
        // when no grace starts.
        assert!(!state.schedule_close(true, 1000));
        assert!(!state.grace_active);
        assert_eq!(state.grace_generation, 1);

        assert!(state.schedule_close(false, 1000));
        assert!(state.grace_active);
        assert_eq!(state.grace_due_at, Some(31_000));
        assert_eq!(state.grace_generation, 2);
    }

    #[test]
    fn polling_keeps_checking_and_close_ends_it() {
        let mut state = EventStreamState::default();
        state.schedule_close(false, 0);
        let generation = state.grace_generation;
        assert!(grace_is_current(generation, state.grace_generation, true, state.grace_active));

        // A compaction under way: poll again in 600 ms.
        assert_eq!(
            state.grace_outcome(EventStreamGraceCheck::Poll, 30_000),
            GraceOutcome::Poll
        );
        assert_eq!(state.grace_due_at, Some(30_600));
        assert!(state.grace_active);

        // Still under way on the next check.
        assert_eq!(
            state.grace_outcome(EventStreamGraceCheck::Poll, 30_600),
            GraceOutcome::Poll
        );

        // Nothing under way: close.
        assert_eq!(
            state.grace_outcome(EventStreamGraceCheck::Close, 31_200),
            GraceOutcome::Close
        );
        assert!(!state.grace_active);
        assert_eq!(state.grace_due_at, None);
        // A cancel bumps the generation, which makes the check stale.
        state.schedule_close(false, 0);
        let generation = state.grace_generation;
        state.cancel_grace();
        assert!(!grace_is_current(
            generation,
            state.grace_generation,
            true,
            state.grace_active
        ));
    }

    #[test]
    fn a_grace_check_throw_polls() {
        assert_eq!(grace_check_from_error(), EventStreamGraceCheck::Poll);
    }

    #[test]
    fn a_fresh_composer_lets_go_only_when_nothing_needs_it() {
        assert!(session_start_stream_may_close(
            true, true, true, 0, false, false
        ));
        assert!(!session_start_stream_may_close(
            false, true, true, 0, false, false
        ));
        assert!(!session_start_stream_may_close(
            true, false, true, 0, false, false
        ));
        assert!(!session_start_stream_may_close(
            true, true, true, 1, false, false
        ));
        assert!(!session_start_stream_may_close(
            true, true, true, 0, true, false
        ));
        assert!(!session_start_stream_may_close(
            true, true, true, 0, false, true
        ));
    }

    #[test]
    fn the_hidden_release_guards_match_source() {
        assert!(hidden_release_releasable(
            false, true, false, true, true, false, false
        ));
        assert!(!hidden_release_releasable(
            true, true, false, true, true, false, false
        ));
        assert!(!hidden_release_releasable(
            false, false, false, true, true, false, false
        ));
        assert!(!hidden_release_releasable(
            false, true, true, true, true, false, false
        ));
        assert!(!hidden_release_releasable(
            false, true, false, true, true, true, false
        ));
        assert_eq!(
            hidden_release_decision(true, true, false),
            HiddenReleaseStep::ArmAgain
        );
        assert_eq!(
            hidden_release_decision(true, true, true),
            HiddenReleaseStep::Release
        );
        assert_eq!(
            hidden_release_decision(false, true, true),
            HiddenReleaseStep::Abandon
        );
        assert_eq!(
            hidden_release_decision(true, false, true),
            HiddenReleaseStep::Abandon
        );
    }

    #[test]
    fn a_release_and_a_reattach_move_the_counters() {
        let mut state = EventStreamState::default();
        assert!(state.arm_hidden_release(1000));
        assert_eq!(state.hidden_release_due_at, Some(31_000));
        // A second arm while one is pending does nothing.
        assert!(!state.arm_hidden_release(1000));
        assert_eq!(state.release_hidden(31_000), "released");
        assert!(state.released);
        assert_eq!(state.release_count, 1);
        assert!(!state.hidden_timer_armed);

        assert!(state.reattach(REATTACH_REASON_VISIBLE));
        assert!(!state.released);
        assert_eq!(state.reattach_count, 1);
        assert_eq!(state.reattach_last_reason, Some("visible"));

        // The renewal tick's activity check.
        assert!(renew_may_reattach(false, true, true));
        assert!(!renew_may_reattach(true, true, true));
        assert!(!renew_may_reattach(false, false, true));
        assert!(!renew_may_reattach(false, true, false));
        assert!(!may_reattach(false, false));
        assert!(!may_reattach(true, true));
        assert!(may_reattach(true, false));
    }

    #[test]
    fn the_lease_debug_record_counts_outcomes() {
        let mut debug = LeaseDebug::default();
        debug.begin(1000);
        assert_eq!(debug.in_flight_since, Some(1000));
        assert_eq!(debug.requests, 1);
        debug.finish(LeaseOutcome::Unanswered);
        assert_eq!(debug.in_flight_since, None);
        assert_eq!(debug.unanswered, 1);
        assert_eq!(debug.last_outcome, Some("unanswered"));

        debug.begin(2000);
        debug.finish(LeaseOutcome::Error);
        assert_eq!(debug.errors, 1);
        assert_eq!(debug.last_outcome, Some("error"));

        debug.begin(3000);
        debug.finish(LeaseOutcome::Reply {
            running: true,
            awaiting_input: false,
            subagents_active: false,
        });
        assert_eq!(debug.requests, 3);
        assert_eq!(debug.unanswered, 1);
        assert_eq!(debug.errors, 1);
        assert_eq!(debug.last_outcome, Some("reply"));
    }

    #[test]
    fn a_timeout_or_a_type_error_is_unanswered() {
        assert_eq!(lease_outcome_from_throw(true, false), LeaseOutcome::Unanswered);
        assert_eq!(lease_outcome_from_throw(false, true), LeaseOutcome::Unanswered);
        assert_eq!(lease_outcome_from_throw(false, false), LeaseOutcome::Error);
    }
}

#[cfg(test)]
mod use_session_event_stream_depth_tests {
    use super::*;

    #[test]
    fn keep_clears_the_grace_without_closing() {
        let mut state = EventStreamState::default();
        state.schedule_close(false, 1000);
        assert!(state.grace_active);
        assert_eq!(
            state.grace_outcome(EventStreamGraceCheck::Keep, 2000),
            GraceOutcome::Keep
        );
        assert!(!state.grace_active);
        assert!(!state.grace_timer_armed);
        assert_eq!(state.grace_due_at, None);
    }

    #[test]
    fn lease_slot_shares_one_request_per_session_only() {
        let mut slot = LeaseRequestSlot::default();
        assert!(slot.begin("s1"));
        // Same session shares the pending request.
        assert!(!slot.begin("s1"));
        // Another session starts its own.
        assert!(slot.begin("s2"));
        // Finishing with the old sid does not clear s2's request.
        assert!(!slot.finish("s1"));
        assert!(slot.in_flight);
        assert!(slot.finish("s2"));
        assert!(!slot.in_flight);
        assert_eq!(slot.sid, None);
        // A new request after finish starts fresh.
        assert!(slot.begin("s2"));
    }

    #[test]
    fn lease_debug_records_duration_status_and_normalized_reply() {
        let mut debug = LeaseDebug::default();
        debug.begin(1000);
        debug.finish_at(
            1000,
            1250,
            Some(200),
            LeaseOutcome::Reply {
                running: true,
                awaiting_input: false,
                subagents_active: true,
            },
        );
        assert_eq!(debug.in_flight_since, None);
        assert_eq!(debug.last_outcome, Some("reply"));
        let last = debug.last.as_ref().unwrap();
        assert_eq!(last.duration_ms, 250);
        assert_eq!(last.http_status, Some(200));
        assert_eq!(
            last.reply,
            Some(LeaseReplySnapshot {
                running: true,
                awaiting_input: false,
                subagents_active: true
            })
        );
        // A clock that went backwards clamps duration to 0.
        debug.finish_at(2000, 1500, None, LeaseOutcome::Unanswered);
        assert_eq!(debug.last.as_ref().unwrap().duration_ms, 0);
        assert_eq!(debug.last.as_ref().unwrap().reply, None);
    }

    #[test]
    fn cancellation_invalidates_old_generations() {
        let mut state = EventStreamState::default();
        state.schedule_close(false, 0);
        let generation = state.grace_generation;
        state.cancel_grace();
        assert_eq!(state.grace_generation, generation + 1);
        assert!(!state.grace_active);
        assert!(!grace_is_current(
            generation,
            state.grace_generation,
            true,
            true
        ));
        assert!(!grace_is_current(
            state.grace_generation,
            state.grace_generation,
            false,
            true
        ));
    }
}
