//! Translated from pi-web lib/agent-event-connection.ts, function by function, as far as it
//! is not the browser.
//!
//! Owns the EventSource, agent-readiness handshake, and passive reconnect. The transport
//! (`EventSource`, timers, `ToolOutputDecoder`) is the page's; the bookkeeping that decides
//! what happens is here, with the clock passed in.

use crate::lib::tool_fields::JsonValue;

/// `EventSource.OPEN`.
pub const EVENT_SOURCE_OPEN: u16 = 1;

/// How long a page waits for a lease reply. Over HTTP/1.1 a request queued behind six open
/// streams never leaves the browser, so no answer in time reads as a starved pool.
pub const SESSION_LEASE_TIMEOUT_MS: u64 = 5_000;

/// `AgentEventConnectionStatus`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AgentEventConnectionStatus {
    ReadyTimeout,
    StartupError,
    Closed,
}

/// `AgentEventConnectionError`: a status and the message the page shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentEventConnectionError {
    pub status: AgentEventConnectionStatus,
    pub message: String,
}

impl AgentEventConnectionError {
    /// The error's message: `message` when given, else the status's default.
    pub fn new(status: AgentEventConnectionStatus, message: Option<&str>) -> Self {
        let message = match message {
            Some(message) => message.to_string(),
            None => match status {
                AgentEventConnectionStatus::ReadyTimeout => {
                    "Timed out starting the agent session. Please try again.".to_string()
                }
                _ => "Failed to connect to the agent event stream. Please try again.".to_string(),
            },
        };
        Self { status, message }
    }
}

/// `DebugStreamCloseReason` (the ones this module stamps).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseReason {
    Stuck,
    Replaced,
}

/// `DebugEventConnectionSnapshot["lastError"]["reason"]`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailReason {
    ReadyTimeout,
    StartupError,
    Error,
    Stale,
}

/// `fail_reason_of()`: the reason an error's failure is listed under.
pub fn fail_reason_of(status: AgentEventConnectionStatus) -> FailReason {
    match status {
        AgentEventConnectionStatus::ReadyTimeout => FailReason::ReadyTimeout,
        AgentEventConnectionStatus::StartupError => FailReason::StartupError,
        AgentEventConnectionStatus::Closed => FailReason::Error,
    }
}

/// Whether the failure's message is kept in the snapshot: only a startup error's.
pub fn fail_keeps_message(reason: FailReason) -> bool {
    reason == FailReason::StartupError
}

/// The failure to record, and what it does to the retry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailOutcome {
    pub reason: FailReason,
    pub message: Option<String>,
    /// A startup error stops the retries; every other failure schedules one.
    pub stop_retrying: bool,
}

/// `fail()`'s bookkeeping: what the snapshot records and whether the retry stops.
pub fn fail_outcome(reason: FailReason, error: &AgentEventConnectionError) -> FailOutcome {
    FailOutcome {
        reason,
        message: if fail_keeps_message(reason) {
            Some(error.message.clone())
        } else {
            None
        },
        stop_retrying: error.status == AgentEventConnectionStatus::StartupError,
    }
}

/// The snapshot's `state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConnectionState {
    Idle,
    Connecting,
    Connected,
    Retrying,
}

/// `DebugEventConnectionSnapshot`.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DebugEventConnectionSnapshot {
    pub session_id: Option<String>,
    pub state: Option<ConnectionState>,
    pub ready_state: Option<u16>,
    pub opened_at: Option<u64>,
    pub connected_at: Option<u64>,
    pub last_seen_at: Option<u64>,
    pub last_heartbeat_at: Option<u64>,
    pub events: usize,
    pub opens: usize,
    pub retries: usize,
    pub retry_due_at: Option<u64>,
    pub watchdog_armed: bool,
    pub stale_after_ms: Option<u64>,
    pub last_error: Option<LastError>,
    pub last_close: Option<LastClose>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastError {
    pub reason: FailReason,
    pub message: Option<String>,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastClose {
    pub reason: Option<CloseReason>,
    pub at: u64,
}

/// One live stream as the connection holds it (`Connection`).
#[derive(Clone, Debug, PartialEq)]
pub struct LiveConnection {
    pub session_id: String,
    pub ready: bool,
    pub ready_state: u16,
    pub watchdog_armed: bool,
    pub opened_at: u64,
    pub connected_at: Option<u64>,
    /// Last data of any kind, heartbeats included; `None` before the first.
    pub last_seen_at: Option<u64>,
    pub last_heartbeat_at: Option<u64>,
    pub events: usize,
}

/// A scheduled reconnect (`retry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScheduledRetry {
    pub session_id: String,
    pub due_at: u64,
}

/// What one message from the stream means.
#[derive(Clone, Debug, PartialEq)]
pub enum ConnectionEvent {
    /// `session_ended` for this session: the page goes no further with it.
    EndSession,
    Heartbeat,
    /// The handshake's answer; the event is delivered as well.
    Connected {
        /// `staleAfterMs` is set and no watchdog was armed yet.
        arm_watchdog: bool,
        event: JsonValue,
    },
    StartupError {
        message: Option<String>,
    },
    Deliver(JsonValue),
}

/// `source.onmessage`'s handling: the connection's counters are updated as the message says.
pub fn connection_event(
    event: &JsonValue,
    session_id: &str,
    now: u64,
    stale_after_ms: Option<u64>,
    connection: &mut LiveConnection,
) -> ConnectionEvent {
    connection.last_seen_at = Some(now);
    let event_type = json_text(event, "type").unwrap_or("").to_string();
    if event_type == "session_ended" && json_text(event, "sessionId") == Some(session_id) {
        return ConnectionEvent::EndSession;
    }
    if event_type == "heartbeat" {
        connection.last_heartbeat_at = connection.last_seen_at;
        return ConnectionEvent::Heartbeat;
    }
    let connected = if event_type == "connected" {
        if connection.connected_at.is_none() {
            connection.connected_at = connection.last_seen_at;
        }
        connection.ready = true;
        let arm_watchdog = stale_after_ms.is_some() && !connection.watchdog_armed;
        if arm_watchdog {
            connection.watchdog_armed = true;
        }
        Some(arm_watchdog)
    } else {
        None
    };
    if event_type == "startup_error" {
        return ConnectionEvent::StartupError {
            message: json_text(event, "errorMessage").map(|message| message.to_string()),
        };
    }
    connection.events += 1;
    match connected {
        Some(arm_watchdog) => ConnectionEvent::Connected {
            arm_watchdog,
            event: event.clone(),
        },
        None => ConnectionEvent::Deliver(event.clone()),
    }
}

/// `setInterval(…, Math.max(1_000, Math.floor(staleAfterMs / 3)))`: how often the watchdog
/// looks.
pub fn watchdog_interval_ms(stale_after_ms: u64) -> u64 {
    (stale_after_ms / 3).max(1_000)
}

/// The watchdog's check: a ready stream that delivered nothing for `stale_after_ms`
/// (heartbeats included) is dead. Checked against the clock, so a background tab's throttled
/// timer only reconnects later, never wrongly.
pub fn is_stale(now: u64, last_seen_at: Option<u64>, opened_at: u64, stale_after_ms: u64) -> bool {
    now.saturating_sub(last_seen_at.unwrap_or(opened_at)) > stale_after_ms
}

/// `close()`: whether the close is stamped in `snapshot()`. An idle connection left by an
/// error no close has ended yet (a startup error, a retry nobody wanted) is stamped too: the
/// close ends that outage.
pub fn close_is_stamped(
    last_error_at: Option<u64>,
    last_close_at: Option<u64>,
    has_current: bool,
    has_retry: bool,
) -> bool {
    let open_error = match last_error_at {
        Some(error_at) => !last_close_at.is_some_and(|close_at| close_at >= error_at),
        None => false,
    };
    has_current || has_retry || open_error
}

/// Whether `ensure_connected()` has to wait for the open stream: it is this session's, ready,
/// and its source is open.
pub fn is_usable_connection(connection: Option<&LiveConnection>, session_id: &str) -> bool {
    match connection {
        Some(connection) => {
            connection.session_id == session_id
                && connection.ready
                && connection.ready_state == EVENT_SOURCE_OPEN
        }
        None => false,
    }
}

/// `scheduleRetry()`'s guard: a retry is scheduled only for a session the page still
/// maintains, and only one per session.
pub fn should_schedule_retry(should_maintain: bool, retry_session_id: Option<&str>, session_id: &str) -> bool {
    should_maintain && retry_session_id != Some(session_id)
}

/// `maintain()`'s handling of an `ensureConnected()` rejection: a startup error stops the
/// retries, any other connection error schedules one, and an unexpected error goes to
/// `onUnexpectedError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RejectionHandling {
    Ignore,
    StopRetrying,
    ScheduleRetry,
    Unexpected,
}

pub fn rejection_handling(
    generation_matches: bool,
    error: Option<AgentEventConnectionStatus>,
) -> RejectionHandling {
    if !generation_matches {
        return RejectionHandling::Ignore;
    }
    match error {
        Some(AgentEventConnectionStatus::StartupError) => RejectionHandling::StopRetrying,
        Some(_) => RejectionHandling::ScheduleRetry,
        None => RejectionHandling::Unexpected,
    }
}

/// What `POST /api/agent/[id]/lease` answers besides keeping the session alive.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SessionLeaseReply {
    pub running: bool,
    pub awaiting_input: bool,
    pub subagents_active: bool,
}

/// The lease answer the page has: a reply, `"unanswered"` (no reply in time, or no network),
/// or `null` (the server answered with an error).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeaseAnswer {
    Reply(SessionLeaseReply),
    Unanswered,
    Failed,
}

/// `sessionLeaseShowsActivity()`: whether the server reports anything under way in the session
/// — a run, a queued prompt, a `!` command, a compaction, an extension dialog waiting for an
/// answer, or a subagent left to finish (its end starts a turn there). A hidden page keeps or
/// reopens the session's stream while it does.
pub fn session_lease_shows_activity(answer: Option<LeaseAnswer>) -> bool {
    match answer {
        Some(LeaseAnswer::Reply(reply)) => {
            reply.running || reply.awaiting_input || reply.subagents_active
        }
        _ => false,
    }
}

/// `canReleaseHiddenEventStream()`: whether a page hidden past its grace may close the selected
/// session's stream — only when the lease reply shows nothing under way. `"unanswered"` releases:
/// the pool is starved, which is what the release is for, or the stream is down anyway. `null`
/// (the server answered with an error) keeps the stream until the next check.
pub fn can_release_hidden_event_stream(answer: Option<LeaseAnswer>) -> bool {
    match answer {
        Some(LeaseAnswer::Unanswered) => true,
        Some(LeaseAnswer::Failed) | None => false,
        Some(LeaseAnswer::Reply(_)) => !session_lease_shows_activity(answer),
    }
}

fn json_field<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    match value {
        JsonValue::Object(entries) => entries
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value),
        _ => None,
    }
}

fn json_text<'a>(value: &'a JsonValue, key: &str) -> Option<&'a str> {
    match json_field(value, key) {
        Some(JsonValue::Text(text)) => Some(text.as_str()),
        _ => None,
    }
}

// TODO(untranslated): the transport and the state machine's own storage — the `EventSource`
// and its handlers, the readiness timeout and watchdog/reconnect timers, `ToolOutputDecoder`,
// and the promise `ensureConnected()` awaits. The decisions each of them takes are above.

#[cfg(test)]
mod tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    fn connection(session_id: &str, opened_at: u64) -> LiveConnection {
        LiveConnection {
            session_id: session_id.to_string(),
            ready: false,
            ready_state: 0,
            watchdog_armed: false,
            opened_at,
            connected_at: None,
            last_seen_at: None,
            last_heartbeat_at: None,
            events: 0,
        }
    }

    #[test]
    fn an_error_carries_its_status_and_default_text() {
        let timeout = AgentEventConnectionError::new(AgentEventConnectionStatus::ReadyTimeout, None);
        assert_eq!(
            timeout.message,
            "Timed out starting the agent session. Please try again."
        );
        let closed = AgentEventConnectionError::new(AgentEventConnectionStatus::Closed, None);
        assert_eq!(
            closed.message,
            "Failed to connect to the agent event stream. Please try again."
        );
        // A given message wins.
        let startup = AgentEventConnectionError::new(
            AgentEventConnectionStatus::StartupError,
            Some("no model"),
        );
        assert_eq!(startup.message, "no model");
        assert_eq!(fail_reason_of(startup.status), FailReason::StartupError);
        assert!(fail_keeps_message(FailReason::StartupError));
        assert!(!fail_keeps_message(FailReason::Error));
    }

    #[test]
    fn a_failure_stops_the_retries_only_for_a_startup_error() {
        let startup = fail_outcome(
            FailReason::StartupError,
            &AgentEventConnectionError::new(
                AgentEventConnectionStatus::StartupError,
                Some("no model"),
            ),
        );
        assert!(startup.stop_retrying);
        assert_eq!(startup.message, Some("no model".to_string()));
        let timeout = fail_outcome(
            FailReason::ReadyTimeout,
            &AgentEventConnectionError::new(AgentEventConnectionStatus::ReadyTimeout, None),
        );
        assert!(!timeout.stop_retrying);
        assert_eq!(timeout.message, None);
        assert_eq!(
            rejection_handling(true, Some(AgentEventConnectionStatus::StartupError)),
            RejectionHandling::StopRetrying
        );
        assert_eq!(
            rejection_handling(true, Some(AgentEventConnectionStatus::Closed)),
            RejectionHandling::ScheduleRetry
        );
        assert_eq!(rejection_handling(true, None), RejectionHandling::Unexpected);
        assert_eq!(
            rejection_handling(false, Some(AgentEventConnectionStatus::Closed)),
            RejectionHandling::Ignore
        );
    }

    #[test]
    fn a_message_updates_the_connection_and_says_what_it_is() {
        let mut live = connection("s1", 1_000);
        // The handshake: ready, connected, and the watchdog armed once.
        let connected = object(vec![("type", text("connected"))]);
        let action = connection_event(&connected, "s1", 1_100, Some(90_000), &mut live);
        assert_eq!(
            action,
            ConnectionEvent::Connected {
                arm_watchdog: true,
                event: connected.clone()
            }
        );
        assert!(live.ready);
        assert_eq!(live.connected_at, Some(1_100));
        assert_eq!(live.events, 1);
        // A second handshake arms nothing more.
        let action = connection_event(&connected, "s1", 1_200, Some(90_000), &mut live);
        assert_eq!(
            action,
            ConnectionEvent::Connected {
                arm_watchdog: false,
                event: connected.clone()
            }
        );
        assert_eq!(live.connected_at, Some(1_100));
        // Without a stale window nothing is armed.
        let mut fresh = connection("s1", 1_000);
        let action = connection_event(&connected, "s1", 1_100, None, &mut fresh);
        assert_eq!(
            action,
            ConnectionEvent::Connected {
                arm_watchdog: false,
                event: connected.clone()
            }
        );
        // A heartbeat is recorded, not delivered.
        let heartbeat = object(vec![("type", text("heartbeat"))]);
        assert_eq!(
            connection_event(&heartbeat, "s1", 1_300, None, &mut live),
            ConnectionEvent::Heartbeat
        );
        assert_eq!(live.last_heartbeat_at, Some(1_300));
        assert_eq!(live.events, 2);
        // Another event is delivered.
        let message = object(vec![("type", text("message_end"))]);
        assert_eq!(
            connection_event(&message, "s1", 1_400, None, &mut live),
            ConnectionEvent::Deliver(message.clone())
        );
        assert_eq!(live.events, 3);
        // The session ended for this session, or for another one.
        let ended = object(vec![
            ("type", text("session_ended")),
            ("sessionId", text("s1")),
        ]);
        assert_eq!(
            connection_event(&ended, "s1", 1_500, None, &mut live),
            ConnectionEvent::EndSession
        );
        let other = object(vec![
            ("type", text("session_ended")),
            ("sessionId", text("s2")),
        ]);
        assert_eq!(
            connection_event(&other, "s1", 1_500, None, &mut live),
            ConnectionEvent::Deliver(other.clone())
        );
        // A startup error names its message.
        let failed = object(vec![
            ("type", text("startup_error")),
            ("errorMessage", text("no model")),
        ]);
        assert_eq!(
            connection_event(&failed, "s1", 1_600, None, &mut live),
            ConnectionEvent::StartupError {
                message: Some("no model".to_string())
            }
        );
    }

    #[test]
    fn the_watchdog_reconnects_a_silent_stream() {
        assert_eq!(watchdog_interval_ms(90_000), 30_000);
        assert_eq!(watchdog_interval_ms(1_500), 1_000);
        assert_eq!(watchdog_interval_ms(2_999), 1_000);
        // Seen recently enough: alive.
        assert!(!is_stale(10_000, Some(9_500), 0, 1_000));
        // Silent past the window: dead.
        assert!(is_stale(10_000, Some(8_000), 0, 1_000));
        // Never seen: the open time counts.
        assert!(!is_stale(500, None, 0, 1_000));
        assert!(is_stale(2_000, None, 0, 1_000));
    }

    #[test]
    fn a_close_is_stamped_only_when_something_is_open() {
        // A live stream.
        assert!(close_is_stamped(None, None, true, false));
        // A scheduled retry.
        assert!(close_is_stamped(None, None, false, true));
        // Nothing open, no error: nothing to end.
        assert!(!close_is_stamped(None, None, false, false));
        // An error no close has ended yet.
        assert!(close_is_stamped(Some(100), None, false, false));
        assert!(close_is_stamped(Some(100), Some(50), false, false));
        // A close after it already ended the outage.
        assert!(!close_is_stamped(Some(100), Some(100), false, false));
    }

    #[test]
    fn a_connection_is_usable_when_it_is_this_sessions_and_open() {
        let mut live = connection("s1", 0);
        assert!(!is_usable_connection(Some(&live), "s1"));
        live.ready = true;
        live.ready_state = EVENT_SOURCE_OPEN;
        assert!(is_usable_connection(Some(&live), "s1"));
        // Another session's stream is no use.
        assert!(!is_usable_connection(Some(&live), "s2"));
        // A stuck EventSource is dropped, not waited on.
        live.ready_state = 0;
        assert!(!is_usable_connection(Some(&live), "s1"));
        assert!(!is_usable_connection(None, "s1"));
    }

    #[test]
    fn a_retry_is_armed_once_per_maintained_session() {
        assert!(should_schedule_retry(true, None, "s1"));
        assert!(should_schedule_retry(true, Some("s2"), "s1"));
        // One retry per session, and none for a session the page no longer maintains.
        assert!(!should_schedule_retry(true, Some("s1"), "s1"));
        assert!(!should_schedule_retry(false, None, "s1"));
    }

    #[test]
    fn the_lease_decides_whether_a_hidden_page_may_go() {
        let idle = LeaseAnswer::Reply(SessionLeaseReply::default());
        assert!(!session_lease_shows_activity(Some(idle)));
        assert!(can_release_hidden_event_stream(Some(idle)));
        // Anything under way keeps the stream.
        for reply in [
            SessionLeaseReply {
                running: true,
                ..Default::default()
            },
            SessionLeaseReply {
                awaiting_input: true,
                ..Default::default()
            },
            SessionLeaseReply {
                subagents_active: true,
                ..Default::default()
            },
        ] {
            let answer = LeaseAnswer::Reply(reply);
            assert!(session_lease_shows_activity(Some(answer)));
            assert!(!can_release_hidden_event_stream(Some(answer)));
        }
        // No answer releases; an error keeps the stream until the next check.
        assert!(can_release_hidden_event_stream(Some(LeaseAnswer::Unanswered)));
        assert!(!session_lease_shows_activity(Some(LeaseAnswer::Unanswered)));
        assert!(!can_release_hidden_event_stream(Some(LeaseAnswer::Failed)));
        assert!(!can_release_hidden_event_stream(None));
        assert_eq!(SESSION_LEASE_TIMEOUT_MS, 5_000);
        assert_eq!(EVENT_SOURCE_OPEN, 1);
    }
}

#[cfg(test)]
mod agent_event_connection_depth_tests {
    use super::*;

    fn object(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        JsonValue::Object(
            pairs
                .into_iter()
                .map(|(key, value)| (key.to_string(), value))
                .collect(),
        )
    }

    fn text(value: &str) -> JsonValue {
        JsonValue::Text(value.to_string())
    }

    fn live(session_id: &str) -> LiveConnection {
        LiveConnection {
            session_id: session_id.into(),
            ready: false,
            ready_state: 0,
            watchdog_armed: false,
            opened_at: 1_000,
            connected_at: None,
            last_seen_at: None,
            last_heartbeat_at: None,
            events: 0,
        }
    }

    #[test]
    fn a_closed_status_with_a_stale_reason_keeps_no_message_and_retries() {
        let error = AgentEventConnectionError::new(AgentEventConnectionStatus::Closed, None);
        let outcome = fail_outcome(FailReason::Stale, &error);
        assert_eq!(outcome.reason, FailReason::Stale);
        assert_eq!(outcome.message, None);
        assert!(!outcome.stop_retrying);
        assert_eq!(fail_reason_of(AgentEventConnectionStatus::Closed), FailReason::Error);
        assert_eq!(
            fail_reason_of(AgentEventConnectionStatus::ReadyTimeout),
            FailReason::ReadyTimeout
        );
    }

    #[test]
    fn a_close_at_the_same_millisecond_already_ended_the_outage() {
        assert!(!close_is_stamped(Some(100), Some(100), false, false));
        assert!(close_is_stamped(Some(100), Some(99), false, false));
        assert!(!close_is_stamped(Some(100), Some(101), false, false));
        // A retry still makes the close worth stamping, even after an outage.
        assert!(close_is_stamped(Some(100), Some(100), false, true));
    }

    #[test]
    fn only_a_real_lease_reply_can_show_activity() {
        assert!(!session_lease_shows_activity(None));
        assert!(!session_lease_shows_activity(Some(LeaseAnswer::Failed)));
        assert!(!session_lease_shows_activity(Some(LeaseAnswer::Unanswered)));
        // `Boolean(reply.running || ...)`: any one flag is enough.
        assert!(session_lease_shows_activity(Some(LeaseAnswer::Reply(SessionLeaseReply {
            subagents_active: true,
            ..Default::default()
        }))));
    }

    #[test]
    fn a_startup_error_counts_itself_but_a_heartbeat_does_not() {
        let mut connection = live("s");
        let startup = object(vec![("type", text("startup_error"))]);
        assert_eq!(
            connection_event(&startup, "s", 5, None, &mut connection),
            ConnectionEvent::StartupError { message: None }
        );
        assert_eq!(connection.events, 0);
        let heartbeat = object(vec![("type", text("heartbeat"))]);
        assert_eq!(
            connection_event(&heartbeat, "s", 6, None, &mut connection),
            ConnectionEvent::Heartbeat
        );
        assert_eq!(connection.events, 0);
        assert_eq!(connection.last_seen_at, Some(6));
        assert_eq!(connection.last_heartbeat_at, Some(6));
    }

    #[test]
    fn a_session_end_is_only_for_the_same_session_and_does_not_count() {
        let mut connection = live("s");
        let ended = object(vec![
            ("type", text("session_ended")),
            ("sessionId", text("s")),
        ]);
        assert_eq!(
            connection_event(&ended, "s", 5, None, &mut connection),
            ConnectionEvent::EndSession
        );
        assert_eq!(connection.events, 0);
        assert_eq!(connection.last_seen_at, Some(5));
        let other = object(vec![
            ("type", text("session_ended")),
            ("sessionId", text("t")),
        ]);
        assert!(matches!(
            connection_event(&other, "s", 6, None, &mut connection),
            ConnectionEvent::Deliver(_)
        ));
        assert_eq!(connection.events, 1);
    }

    #[test]
    fn the_watchdog_boundary_is_strictly_greater_than_the_window() {
        assert!(!is_stale(1_000, Some(0), 0, 1_000));
        assert!(is_stale(1_001, Some(0), 0, 1_000));
        // A clock that moved backwards is not stale.
        assert!(!is_stale(500, Some(1_000), 0, 1_000));
        assert_eq!(watchdog_interval_ms(0), 1_000);
        assert_eq!(watchdog_interval_ms(3_000), 1_000);
        assert_eq!(watchdog_interval_ms(3_004), 1_001);
    }
}
