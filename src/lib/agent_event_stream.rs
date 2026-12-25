//! Translated from pi-web lib/agent-event-stream.ts, function by function, as far as it is
//! not the transport.
//!
//! The decisions a live SSE stream makes per event: what may be dropped under backpressure,
//! when the backlog is too deep to keep, how `tool_execution_update` events are coalesced,
//! and what the session's own events do before and after the snapshot went out. The stream
//! itself (`ReadableStream`, the encoder, timers, `globalThis` registries) is the host's.

use crate::lib::agent_event_wire::is_event_included_in_snapshot;
#[cfg(test)]
use crate::lib::agent_event_wire::AGENT_EVENT_HEARTBEAT_MS;
use crate::lib::tool_fields::JsonValue;

/// Backpressure for one SSE connection. The client is often a phone: when it stops reading
/// (screen off, backgrounded tab, flaky network) every event kept enqueued stays in this
/// process.
///
/// - above `STREAM_HIGH_WATER_MARK_BYTES` events a later event repairs (streaming deltas,
///   partial tool output) are dropped;
/// - above the backlog limit the stream is terminated instead, so the client reconnects and
///   re-snapshots.
///
/// Measured before this: a single 24 MB command with a client that stopped reading left 22.7
/// MB queued, and that memory only comes back with a GC this app never triggers (#923).
///
/// The limit also has to absorb what a healthy client on a slow link has in flight: one
/// `read` of an image emits its base64 in the tool result's `message_end` (its
/// `message_start` goes as the role only), and that queues up while earlier events are still
/// being written to the socket.
pub const STREAM_HIGH_WATER_MARK_BYTES: usize = 512 * 1024;

pub const DEFAULT_BACKLOG_LIMIT_BYTES: usize = 16 * 1024 * 1024;
pub const BACKPRESSURE_LOG_INTERVAL_MS: u64 = 60_000;

/// The smallest `PI_WEB_SSE_BACKLOG_LIMIT_BYTES` that is taken.
pub const MIN_BACKLOG_LIMIT_BYTES: usize = 64 * 1024;

/// How long `tool_execution_update` events wait to be coalesced. Each update carries the
/// tool's whole partial result, so only the latest one per tool call matters: a codemode
/// script publishes a snapshot of every call it made each time one starts or ends, and bash
/// streams its output tail per chunk. A burst inside the window reaches the client as one
/// event per tool call.
pub const TOOL_UPDATE_COALESCE_MS: u64 = 150;

/// Whether a later event repairs this one if it is dropped. A `*_delta` only extends a block
/// that its `*_end` replaces with the authoritative content, and `tool_execution_update`
/// carries the whole partial result, which the next update or `tool_execution_end` supersedes,
/// as the next `bash_output` (a command's output tail) or the command's result supersedes one.
/// `*_start` / `*_end` are never dropped: the client's stream reducer creates and finalizes
/// blocks from them.
pub fn is_droppable_event(event: &JsonValue) -> bool {
    let event_type = json_text(event, "type").unwrap_or("");
    if event_type == "tool_execution_update" || event_type == "bash_output" {
        return true;
    }
    if event_type != "message_update" {
        return false;
    }
    match json_field(event, "assistantMessageEvent") {
        Some(JsonValue::Object(_)) => json_text(json_field(event, "assistantMessageEvent").unwrap(), "type")
            .is_some_and(|update_type| update_type.ends_with("_delta")),
        _ => false,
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

/// `resolveBacklogLimitBytes()`: the environment's limit, when it is a number of at least 64
/// KiB; otherwise the default.
pub fn resolve_backlog_limit_bytes(raw: Option<&str>) -> usize {
    let Some(raw) = raw else {
        return DEFAULT_BACKLOG_LIMIT_BYTES;
    };
    let text = raw.trim();
    // `Number("…")` also accepts 0x/0o/0b literals.
    let literal = |prefix: &str, radix: u32| {
        text.strip_prefix(prefix)
            .or_else(|| text.strip_prefix(&prefix.to_ascii_uppercase()))
            .and_then(|digits| u128::from_str_radix(digits, radix).ok())
            .map(|value| value as f64)
    };
    let parsed = literal("0x", 16)
        .or_else(|| literal("0o", 8))
        .or_else(|| literal("0b", 2))
        .or_else(|| text.parse::<f64>().ok());
    match parsed {
        Some(value) if value.is_finite() && value >= MIN_BACKLOG_LIMIT_BYTES as f64 => value as usize,
        _ => DEFAULT_BACKLOG_LIMIT_BYTES,
    }
}

/// `queuedBytes()`: what is waiting in the stream, from the controller's `desiredSize`.
pub fn queued_bytes(desired_size: Option<f64>) -> usize {
    let desired = desired_size.unwrap_or(STREAM_HIGH_WATER_MARK_BYTES as f64);
    (STREAM_HIGH_WATER_MARK_BYTES as f64 - desired).max(0.0) as usize
}

/// What one `enqueueText()` does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnqueueDecision {
    /// The text goes on the wire.
    Write { queued_bytes: usize },
    /// A rebuildable event is dropped; the backlog stays.
    Drop { queued_bytes: usize },
    /// The backlog is too deep: the stream ends with an error, so the client reconnects and
    /// re-snapshots.
    Terminate {
        queued_bytes: usize,
        limit_bytes: usize,
    },
    /// The stream is already closed, or the controller has no room at all (`desiredSize`
    /// null): nothing is written.
    Closed,
}

/// The state one enqueue sees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnqueueState {
    pub closed: bool,
    /// The controller's `desiredSize`; `None` for `null`.
    pub desired_size: Option<f64>,
    /// `options.droppable`: whether a later event repairs this one.
    pub droppable: bool,
    pub backlog_limit_bytes: usize,
}

/// `enqueueText()`'s decision: whether the text is on its way.
pub fn enqueue_decision(state: EnqueueState) -> EnqueueDecision {
    if state.closed {
        return EnqueueDecision::Closed;
    }
    let Some(desired_size) = state.desired_size else {
        return EnqueueDecision::Closed;
    };
    let queued = queued_bytes(Some(desired_size));
    if state.droppable && queued > STREAM_HIGH_WATER_MARK_BYTES {
        return EnqueueDecision::Drop { queued_bytes: queued };
    }
    if queued > state.backlog_limit_bytes {
        return EnqueueDecision::Terminate {
            queued_bytes: queued,
            limit_bytes: state.backlog_limit_bytes,
        };
    }
    EnqueueDecision::Write { queued_bytes: queued }
}

fn kb(bytes: usize) -> usize {
    (bytes as f64 / 1024.0).round() as usize
}

/// `logBackpressure()`'s closing warning.
pub fn backpressure_closed_text(session_id: &str, queued_bytes: usize, limit_bytes: usize) -> String {
    format!(
        "[pi-web] Agent event stream for {} closed: client backlog {} KB exceeds {} KB; it reconnects and re-snapshots.",
        session_id,
        kb(queued_bytes),
        kb(limit_bytes)
    )
}

/// `logBackpressure()`'s dropping warning.
pub fn backpressure_dropping_text(
    session_id: &str,
    queued_bytes: usize,
    dropped_events: usize,
) -> String {
    format!(
        "[pi-web] Agent event stream for {} is behind ({} KB queued): dropping rebuildable deltas ({} so far).",
        session_id,
        kb(queued_bytes),
        dropped_events
    )
}

/// Whether the log line is due: at most one per `BACKPRESSURE_LOG_INTERVAL_MS`. The caller
/// keeps `last_at`.
pub fn should_log_backpressure(now: u64, last_at: u64) -> bool {
    now.saturating_sub(last_at) >= BACKPRESSURE_LOG_INTERVAL_MS
}

/// The `tool_execution_update` events waiting for the flush, one per tool call id, in the
/// order their calls first updated.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PendingToolUpdates {
    updates: Vec<(String, JsonValue)>,
}

impl PendingToolUpdates {
    /// `pendingToolUpdates.set()`: the newest update of a call replaces the waiting one.
    /// Returns whether the flush timer has to be started (nothing was waiting yet).
    pub fn set(&mut self, update: JsonValue) -> bool {
        let Some(tool_call_id) = json_text(&update, "toolCallId").map(|id| id.to_string()) else {
            return self.updates.is_empty();
        };
        let started = self.updates.is_empty();
        match self
            .updates
            .iter_mut()
            .find(|(id, _)| *id == tool_call_id)
        {
            Some((_, waiting)) => *waiting = update,
            None => self.updates.push((tool_call_id, update)),
        }
        started
    }

    /// `pendingToolUpdates.delete()`: the call ended, so its waiting update is stale.
    pub fn delete(&mut self, tool_call_id: &str) {
        self.updates.retain(|(id, _)| id != tool_call_id);
    }

    pub fn clear(&mut self) {
        self.updates.clear();
    }

    pub fn is_empty(&self) -> bool {
        self.updates.is_empty()
    }

    pub fn len(&self) -> usize {
        self.updates.len()
    }

    /// `flushToolUpdates()`: the waiting updates, in order, and the timer stopped.
    pub fn take(&mut self) -> Vec<JsonValue> {
        let taken: Vec<JsonValue> = self.updates.drain(..).map(|(_, update)| update).collect();
        taken
    }
}

/// What one session event does to the stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventAction {
    /// The session ended: relay it, then close the stream.
    RelayAndClose,
    /// The session shut down: close the stream without a last event.
    Close,
    /// The snapshot is not out yet: hold the event until it is.
    Buffer,
    /// The snapshot is out: relay the event through `to_client_agent_event()`.
    Forward,
}

/// `handleEvent()`: what a session event does before and after the snapshot was published.
pub fn event_action(event: &JsonValue, snapshot_published: bool) -> EventAction {
    match json_text(event, "type") {
        Some("session_ended") => EventAction::RelayAndClose,
        Some("session_shutdown") => EventAction::Close,
        _ if !snapshot_published => EventAction::Buffer,
        _ => EventAction::Forward,
    }
}

/// `forwardEvent()`: whether the event is skipped because the replay's snapshot already holds
/// its message.
pub fn forward_event_is_skipped(
    event: &JsonValue,
    snapshot_present: bool,
    message_is_snapshot: bool,
) -> bool {
    is_event_included_in_snapshot(event, snapshot_present, message_is_snapshot)
}

/// The `connected` event's `pendingExtensionUiIds`: every request the session still holds,
/// replayed by `onEvent()`, so a reconnecting client drops the ones closed while it was away.
pub fn pending_extension_ui_ids(events: &[JsonValue]) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for event in events {
        if json_text(event, "type") != Some("extension_ui_request") {
            continue;
        }
        if let Some(id) = json_text(event, "id") {
            ids.push(id.to_string());
        }
    }
    ids
}

/// `startup_error`'s message.
pub fn startup_error_text(error_message: &str) -> String {
    format!("Failed to start agent: {}", error_message)
}

/// The text that terminates a stream whose backlog outgrew its limit.
pub fn backlog_exceeded_text(limit_bytes: usize) -> String {
    format!(
        "pi-web agent event stream closed: client backlog exceeded {} KB",
        kb(limit_bytes)
    )
}

/// The SSE frame one event is written as.
pub fn sse_frame(data: &JsonValue) -> String {
    format!("data: {}\n\n", crate::lib::tool_fields::json_stringify(data))
}

/// The comment that forces the response headers through without claiming the agent is ready.
pub const HEADER_FLUSH_FRAME: &str = ":\n\n";

/// The heartbeat frame the stream writes every `AGENT_EVENT_HEARTBEAT_MS`.
pub fn heartbeat_frame() -> String {
    sse_frame(&JsonValue::Object(vec![(
        "type".to_string(),
        JsonValue::Text("heartbeat".to_string()),
    )]))
}

/// What the debug panel lists of one live stream (`AgentEventStreamInfo`).
#[derive(Clone, Debug, PartialEq)]
pub struct AgentEventStreamInfo {
    pub session_id: String,
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub opened_at: u64,
    pub connected_at: Option<u64>,
    pub last_write_at: Option<u64>,
    pub dropped_events: usize,
    pub queued_bytes: usize,
}

// TODO(untranslated): the transport — `ReadableStream`/`TextEncoder`, the heartbeat and
// coalescing timers, `globalThis`'s closer and info registries (`closeAllAgentEventStreams()`,
// `listAgentEventStreams()`, `countAgentEventStreams()`), the request's abort signal, and the
// `ToolOutputEncoder` the updates go through when the page asked for deltas.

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

    #[test]
    fn only_rebuildable_events_may_be_dropped() {
        assert!(is_droppable_event(&object(vec![(
            "type",
            text("tool_execution_update")
        )])));
        assert!(is_droppable_event(&object(vec![("type", text("bash_output"))])));
        let delta = object(vec![
            ("type", text("message_update")),
            (
                "assistantMessageEvent",
                object(vec![("type", text("text_delta"))]),
            ),
        ]);
        assert!(is_droppable_event(&delta));
        // A start and an end create and finalize the block: never dropped.
        for update_type in ["text_start", "text_end", "start"] {
            let event = object(vec![
                ("type", text("message_update")),
                (
                    "assistantMessageEvent",
                    object(vec![("type", text(update_type))]),
                ),
            ]);
            assert!(!is_droppable_event(&event));
        }
        assert!(!is_droppable_event(&object(vec![("type", text("message_start"))])));
        assert!(!is_droppable_event(&object(vec![(
            "type",
            text("message_update")
        )])));
    }

    #[test]
    fn the_backlog_limit_comes_from_the_environment() {
        assert_eq!(resolve_backlog_limit_bytes(None), DEFAULT_BACKLOG_LIMIT_BYTES);
        assert_eq!(resolve_backlog_limit_bytes(Some("1048576")), 1_048_576);
        // Below the floor, or not a number: the default.
        assert_eq!(resolve_backlog_limit_bytes(Some("1024")), DEFAULT_BACKLOG_LIMIT_BYTES);
        assert_eq!(resolve_backlog_limit_bytes(Some("big")), DEFAULT_BACKLOG_LIMIT_BYTES);
        assert_eq!(resolve_backlog_limit_bytes(Some("")), DEFAULT_BACKLOG_LIMIT_BYTES);
        assert_eq!(resolve_backlog_limit_bytes(Some("65536")), 65_536);
        assert_eq!(STREAM_HIGH_WATER_MARK_BYTES, 512 * 1024);
    }

    #[test]
    fn an_enqueue_writes_drops_or_ends_the_stream() {
        let high = STREAM_HIGH_WATER_MARK_BYTES as f64;
        let limit = DEFAULT_BACKLOG_LIMIT_BYTES;
        let state = |closed: bool, desired: Option<f64>, droppable: bool| EnqueueState {
            closed,
            desired_size: desired,
            droppable,
            backlog_limit_bytes: limit,
        };
        // A stream with room writes.
        assert_eq!(
            enqueue_decision(state(false, Some(high), false)),
            EnqueueDecision::Write { queued_bytes: 0 }
        );
        // A closed stream, or one whose controller has no room, writes nothing.
        assert_eq!(enqueue_decision(state(true, Some(high), false)), EnqueueDecision::Closed);
        assert_eq!(enqueue_decision(state(false, None, false)), EnqueueDecision::Closed);
        // Past the high-water mark a delta is dropped, and a frame that cannot be rebuilt is
        // not.
        assert_eq!(
            enqueue_decision(state(false, Some(-1.0), true)),
            EnqueueDecision::Drop {
                queued_bytes: STREAM_HIGH_WATER_MARK_BYTES + 1
            }
        );
        assert_eq!(
            enqueue_decision(state(false, Some(-1.0), false)),
            EnqueueDecision::Write {
                queued_bytes: STREAM_HIGH_WATER_MARK_BYTES + 1
            }
        );
        // Past the backlog limit the stream ends, droppable or not.
        let deep = -(limit as f64) - 1.0;
        assert_eq!(
            enqueue_decision(state(false, Some(deep), false)),
            EnqueueDecision::Terminate {
                queued_bytes: limit + STREAM_HIGH_WATER_MARK_BYTES + 1,
                limit_bytes: limit,
            }
        );
        assert_eq!(queued_bytes(None), 0);
        assert_eq!(queued_bytes(Some(high / 2.0)), STREAM_HIGH_WATER_MARK_BYTES / 2);
        assert_eq!(queued_bytes(Some(high * 2.0)), 0);
    }

    #[test]
    fn the_backpressure_warnings_name_the_stream() {
        assert_eq!(
            backpressure_closed_text("s1", 40 * 1024 * 1024, 16 * 1024 * 1024),
            "[pi-web] Agent event stream for s1 closed: client backlog 40960 KB exceeds 16384 KB; it reconnects and re-snapshots."
        );
        assert_eq!(
            backpressure_dropping_text("s1", 1024 * 1024, 3),
            "[pi-web] Agent event stream for s1 is behind (1024 KB queued): dropping rebuildable deltas (3 so far)."
        );
        assert_eq!(backlog_exceeded_text(16 * 1024 * 1024), "pi-web agent event stream closed: client backlog exceeded 16384 KB");
        // One line a minute.
        assert!(!should_log_backpressure(59_999, 0));
        assert!(should_log_backpressure(60_000, 0));
    }

    #[test]
    fn a_tool_update_waits_for_its_call() {
        let update = |id: &str, output: &str| {
            object(vec![
                ("type", text("tool_execution_update")),
                ("toolCallId", text(id)),
                ("toolName", text("bash")),
                ("partialResult", text(output)),
            ])
        };
        let mut pending = PendingToolUpdates::default();
        // The first update starts the timer.
        assert!(pending.set(update("c1", "a")));
        assert!(!pending.set(update("c2", "b")));
        // The newest update of a call replaces the waiting one.
        assert!(!pending.set(update("c1", "c")));
        assert_eq!(pending.len(), 2);
        let flushed = pending.take();
        assert_eq!(flushed.len(), 2);
        assert_eq!(json_text(&flushed[0], "partialResult"), Some("c"));
        assert_eq!(json_text(&flushed[1], "toolCallId"), Some("c2"));
        assert!(pending.is_empty());
        // The end supersedes a waiting update, and a fresh flush starts the timer again.
        assert!(pending.set(update("c1", "a")));
        pending.delete("c1");
        assert!(pending.is_empty());
        assert!(pending.set(update("c2", "b")));
        pending.clear();
        assert!(pending.is_empty());
    }

    #[test]
    fn a_session_event_is_buffered_until_the_snapshot_is_out() {
        let ended = object(vec![("type", text("session_ended"))]);
        assert_eq!(event_action(&ended, true), EventAction::RelayAndClose);
        let shutdown = object(vec![("type", text("session_shutdown"))]);
        assert_eq!(event_action(&shutdown, true), EventAction::Close);
        let message = object(vec![("type", text("message_end"))]);
        assert_eq!(event_action(&message, false), EventAction::Buffer);
        assert_eq!(event_action(&message, true), EventAction::Forward);
        // The snapshot already holds the event's message.
        let start = object(vec![("type", text("message_start"))]);
        assert!(forward_event_is_skipped(&start, true, true));
        assert!(!forward_event_is_skipped(&start, true, false));
    }

    #[test]
    fn the_connected_event_names_the_open_requests() {
        let events = vec![
            object(vec![("type", text("extension_ui_request")), ("id", text("r1"))]),
            object(vec![("type", text("message_end"))]),
            object(vec![("type", text("extension_ui_request")), ("id", text("r2"))]),
        ];
        assert_eq!(pending_extension_ui_ids(&events), vec!["r1".to_string(), "r2".to_string()]);
        assert_eq!(
            startup_error_text("boom"),
            "Failed to start agent: boom"
        );
    }

    #[test]
    fn a_frame_is_one_data_line() {
        let event = object(vec![("type", text("heartbeat"))]);
        assert_eq!(sse_frame(&event), "data: {\"type\":\"heartbeat\"}\n\n");
        assert_eq!(heartbeat_frame(), "data: {\"type\":\"heartbeat\"}\n\n");
        assert_eq!(HEADER_FLUSH_FRAME, ":\n\n");
        assert_eq!(AGENT_EVENT_HEARTBEAT_MS, 30_000);
        assert_eq!(TOOL_UPDATE_COALESCE_MS, 150);
    }
}

#[cfg(test)]
mod agent_event_stream_depth_tests {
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

    fn state(desired_size: Option<f64>, droppable: bool, limit: usize) -> EnqueueState {
        EnqueueState {
            closed: false,
            desired_size,
            droppable,
            backlog_limit_bytes: limit,
        }
    }

    #[test]
    fn only_a_message_update_delta_is_droppable() {
        let delta = object(vec![
            ("type", text("message_update")),
            (
                "assistantMessageEvent",
                object(vec![("type", text("text_delta"))]),
            ),
        ]);
        assert!(is_droppable_event(&delta));
        for not_delta in [
            object(vec![
                ("type", text("message_update")),
                (
                    "assistantMessageEvent",
                    object(vec![("type", text("text_end"))]),
                ),
            ]),
            object(vec![
                ("type", text("message_update")),
                ("assistantMessageEvent", JsonValue::Null),
            ]),
            object(vec![
                ("type", text("message_update")),
                ("assistantMessageEvent", text("text_delta")),
            ]),
            object(vec![("type", text("message_start"))]),
            object(vec![
                ("type", text("tool_execution_start")),
                ("toolCallId", text("t")),
            ]),
        ] {
            assert!(!is_droppable_event(&not_delta));
        }
        assert!(is_droppable_event(&object(vec![("type", text("bash_output"))])));
        assert!(is_droppable_event(&object(vec![(
            "type",
            text("tool_execution_update")
        )])));
    }

    #[test]
    fn the_backpressure_boundaries_are_strict() {
        let high = STREAM_HIGH_WATER_MARK_BYTES as f64;
        // Exactly at the mark: not dropped, written.
        assert_eq!(
            enqueue_decision(state(Some(0.0), true, DEFAULT_BACKLOG_LIMIT_BYTES)),
            EnqueueDecision::Write {
                queued_bytes: STREAM_HIGH_WATER_MARK_BYTES
            }
        );
        // One byte past it: a droppable event goes.
        assert_eq!(
            enqueue_decision(state(Some(-1.0), true, DEFAULT_BACKLOG_LIMIT_BYTES)),
            EnqueueDecision::Drop {
                queued_bytes: STREAM_HIGH_WATER_MARK_BYTES + 1
            }
        );
        // A non-droppable event is only terminated past the backlog limit.
        let limit = MIN_BACKLOG_LIMIT_BYTES;
        assert_eq!(
            enqueue_decision(state(Some(high - limit as f64), false, limit)),
            EnqueueDecision::Write { queued_bytes: limit }
        );
        assert_eq!(
            enqueue_decision(state(Some(high - limit as f64 - 1.0), false, limit)),
            EnqueueDecision::Terminate {
                queued_bytes: limit + 1,
                limit_bytes: limit
            }
        );
        assert_eq!(
            enqueue_decision(EnqueueState {
                closed: true,
                ..state(Some(100.0), false, limit)
            }),
            EnqueueDecision::Closed
        );
        assert_eq!(
            enqueue_decision(state(None, false, limit)),
            EnqueueDecision::Closed
        );
    }

    #[test]
    fn the_backlog_environment_parses_like_number() {
        assert_eq!(
            resolve_backlog_limit_bytes(Some("65536")),
            MIN_BACKLOG_LIMIT_BYTES
        );
        assert_eq!(
            resolve_backlog_limit_bytes(Some("  65536  ")),
            MIN_BACKLOG_LIMIT_BYTES
        );
        // `Number("0x10000") === 65536`.
        assert_eq!(
            resolve_backlog_limit_bytes(Some("0x10000")),
            MIN_BACKLOG_LIMIT_BYTES
        );
        assert_eq!(
            resolve_backlog_limit_bytes(Some("0o200000")),
            MIN_BACKLOG_LIMIT_BYTES
        );
        assert_eq!(
            resolve_backlog_limit_bytes(Some("0b10000000000000000")),
            MIN_BACKLOG_LIMIT_BYTES
        );
        for bad in ["", " ", "65535", "-1", "NaN", "Infinity", "abc", "0x"] {
            assert_eq!(
                resolve_backlog_limit_bytes(Some(bad)),
                DEFAULT_BACKLOG_LIMIT_BYTES,
                "input {bad:?}"
            );
        }
        assert_eq!(resolve_backlog_limit_bytes(None), DEFAULT_BACKLOG_LIMIT_BYTES);
        assert_eq!(DEFAULT_BACKLOG_LIMIT_BYTES, 16 * 1024 * 1024);
        assert_eq!(MIN_BACKLOG_LIMIT_BYTES, 64 * 1024);
    }

    #[test]
    fn pending_updates_keep_one_per_call_in_first_update_order() {
        let update = |id: &str, n: i32| {
            object(vec![
                ("type", text("tool_execution_update")),
                ("toolCallId", text(id)),
                ("n", JsonValue::Number(n as f64)),
            ])
        };
        let mut pending = PendingToolUpdates::default();
        assert!(pending.set(update("a", 1)));
        assert!(!pending.set(update("b", 1)));
        assert!(!pending.set(update("a", 2)));
        assert_eq!(pending.len(), 2);
        pending.delete("b");
        let flushed = pending.take();
        assert_eq!(flushed.len(), 1);
        assert_eq!(json_field(&flushed[0], "n"), Some(&JsonValue::Number(2.0)));
        assert!(pending.is_empty());
        // An update without a call id starts nothing and is not queued.
        assert!(pending.set(object(vec![("type", text("tool_execution_update"))])));
        assert!(pending.is_empty());
    }

    #[test]
    fn event_actions_follow_the_snapshot_and_shutdown_types() {
        let ended = object(vec![("type", text("session_ended"))]);
        let shutdown = object(vec![("type", text("session_shutdown"))]);
        let message = object(vec![("type", text("message_end"))]);
        assert_eq!(event_action(&ended, false), EventAction::RelayAndClose);
        assert_eq!(event_action(&shutdown, false), EventAction::Close);
        assert_eq!(event_action(&message, false), EventAction::Buffer);
        assert_eq!(event_action(&message, true), EventAction::Forward);
        assert_eq!(event_action(&object(vec![]), true), EventAction::Forward);
    }

    #[test]
    fn pending_extension_ids_keep_only_requests_with_a_string_id() {
        let events = vec![
            object(vec![("type", text("extension_ui_request")), ("id", text("a"))]),
            object(vec![("type", text("extension_ui_request"))]),
            object(vec![("type", text("extension_ui_request")), ("id", JsonValue::Null)]),
            object(vec![("type", text("message_end")), ("id", text("b"))]),
            object(vec![("type", text("extension_ui_request")), ("id", text("c"))]),
        ];
        assert_eq!(pending_extension_ui_ids(&events), vec!["a", "c"]);
        assert_eq!(backlog_exceeded_text(64 * 1024), "pi-web agent event stream closed: client backlog exceeded 64 KB");
        assert_eq!(startup_error_text("no model"), "Failed to start agent: no model");
    }
}

/// `createAgentEventStream`'s opening state: the transport opens at once,
/// the snapshot publishes only after the agent is ready and its listener
/// installed; meta only labels the stream for the debug panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentEventStreamOpen {
    pub session_id: String,
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub output_deltas: bool,
    pub backlog_limit_bytes: usize,
    pub snapshot_published: bool,
    pub closed: bool,
}

/// `createAgentEventStream`: open the stream state.
pub fn create_agent_event_stream(
    session_id: &str,
    holder: Option<&str>,
    address: Option<&str>,
    client: Option<&str>,
    output_deltas: bool,
    backlog_raw: Option<&str>,
) -> AgentEventStreamOpen {
    AgentEventStreamOpen {
        session_id: session_id.to_string(),
        holder: holder.map(|value| value.to_string()),
        address: address.map(|value| value.to_string()),
        client: client.map(|value| value.to_string()),
        output_deltas,
        backlog_limit_bytes: resolve_backlog_limit_bytes(backlog_raw),
        snapshot_published: false,
        closed: false,
    }
}

#[cfg(test)]
mod agent_event_stream_depth2_tests {
    use super::*;

    #[test]
    fn stream_opens_before_snapshot() {
        let open = create_agent_event_stream("s1", Some("page"), None, None, true, None);
        assert_eq!(open.session_id, "s1");
        assert!(open.output_deltas);
        assert!(!open.snapshot_published);
        assert!(!open.closed);
    }
}

