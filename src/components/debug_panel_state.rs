//! Translated from pi-web components/debug-panel-state.ts, function by function.
//!
//! The panel's pure parts: what it reads of the page each second, its poll of
//! `GET /api/agent/debug`, the shape check of the answer, durations and
//! countdowns, the issues it lists, its poll samples and the server's sessions
//! grouped like the sidebar. Nothing here opens, renews or reconnects anything.
//!
//! The `Debug*` shapes come from pi-web `lib/debug-types.ts`, whose Rust file
//! `lib/debug_types.rs` belongs to another line: the shapes this file needs are
//! declared here (identical field for field) and integration should move them
//! to `lib/debug_types.rs` when both lines land.

use crate::lib::tool_fields::JsonValue;

pub const MODULE: &str = "components/debug-panel-state.ts";

/// The page's own state is read this often while the panel is open.
pub const DEBUG_TICK_MS: u64 = 1000;
/// The server is asked this often while the panel is open and the page visible.
pub const DEBUG_POLL_MS: u64 = 2000;
/// A poll with no answer by then is given up: with HTTP/1.1 that is a sign every
/// connection is taken.
pub const DEBUG_POLL_TIMEOUT_MS: u64 = 5000;

/// `Translate` from lib/i18n/types.ts: the key, its parameters, the sentence.
pub type Translate<'a> = &'a dyn Fn(&str, &[(&str, &str)]) -> String;

// ── Keys chosen at run time ──

pub const DEBUG_STREAM_STATE_KEYS: [(&str, &str); 4] = [
    ("idle", "debug.stream.state.idle"),
    ("connecting", "debug.stream.state.connecting"),
    ("connected", "debug.stream.state.connected"),
    ("retrying", "debug.stream.state.retrying"),
];

pub const DEBUG_STREAM_ERROR_KEYS: [(&str, &str); 4] = [
    ("ready_timeout", "debug.stream.error.readyTimeout"),
    ("startup_error", "debug.stream.error.startup"),
    ("error", "debug.stream.error.error"),
    ("stale", "debug.stream.error.stale"),
];

pub const DEBUG_REATTACH_REASON_KEYS: [(&str, &str); 2] = [
    ("visible", "debug.stream.reattach.visible"),
    ("activity", "debug.stream.reattach.activity"),
];

pub const DEBUG_SOURCE_KIND_KEYS: [(&str, &str); 3] = [
    ("agent", "debug.page.source.agent"),
    ("file-watch", "debug.page.source.fileWatch"),
    ("terminal", "debug.page.source.terminal"),
];

pub const DEBUG_SOURCE_STATE_KEYS: [(&str, &str); 2] = [
    ("connecting", "debug.page.source.connecting"),
    ("open", "debug.page.source.open"),
];

pub const DEBUG_LEASE_OUTCOME_KEYS: [(&str, &str); 3] = [
    ("reply", "debug.lease.outcome.reply"),
    ("unanswered", "debug.lease.outcome.unanswered"),
    ("error", "debug.lease.outcome.error"),
];

pub const DEBUG_SESSION_STATE_KEYS: [(&str, &str); 3] = [
    ("alive", "debug.state.alive"),
    ("closing", "debug.state.closing"),
    ("none", "debug.state.none"),
];

pub const DEBUG_EXTENSIONS_KEYS: [(&str, &str); 4] = [
    ("binding", "debug.server.extensions.binding"),
    ("bound", "debug.server.extensions.bound"),
    ("failed", "debug.server.extensions.failed"),
    ("none", "debug.server.extensions.none"),
];

pub const DEBUG_POLL_FAILURE_KEYS: [(&str, &str); 4] = [
    ("timeout", "debug.poll.timeout"),
    ("http", "debug.poll.http"),
    ("network", "debug.poll.network"),
    ("invalid", "debug.poll.invalid"),
];

/// A subagent run's status: the agent switcher's words, and "unknown" for one
/// the server could not read.
pub const DEBUG_RUN_STATUS_KEYS: [(&str, &str); 8] = [
    ("starting", "agentSwitcher.status.starting"),
    ("queued", "agentSwitcher.status.queued"),
    ("running", "agentSwitcher.status.running"),
    ("completed", "agentSwitcher.status.completed"),
    ("failed", "agentSwitcher.status.failed"),
    ("aborted", "agentSwitcher.status.aborted"),
    ("interrupted", "agentSwitcher.status.interrupted"),
    ("unknown", "debug.unknown"),
];

pub const DEBUG_CLOSE_REASON_KEYS: [(&str, &str); 8] = [
    ("released", "debug.stream.close.released"),
    ("grace_end", "debug.stream.close.graceEnd"),
    ("send_failed", "debug.stream.close.sendFailed"),
    ("set_tools", "debug.stream.close.setTools"),
    ("rebuilt", "debug.stream.close.rebuilt"),
    ("deselected", "debug.stream.close.deselected"),
    ("stuck", "debug.stream.close.stuck"),
    ("replaced", "debug.stream.close.replaced"),
];

/// `MCP_SESSION_STATE_KEYS` from components/mcp-config-helpers.ts (another
/// line's file): the states the panel translates MCP servers with.
pub const MCP_SESSION_STATE_KEYS: [(&str, &str); 7] = [
    ("connecting", "mcp.session.state.connecting"),
    ("connected", "mcp.session.state.connected"),
    ("needs-auth", "mcp.session.state.needs-auth"),
    ("failed", "mcp.session.state.failed"),
    ("disconnected", "mcp.session.state.disconnected"),
    ("conflict", "mcp.session.state.conflict"),
    ("not-trusted", "mcp.session.state.not-trusted"),
];

/// `Object.prototype.hasOwnProperty.call(keys, code) ? t(keys[code]) : code`: a
/// code newer than its map still reads as itself.
pub fn translate_debug_code(
    code: &str,
    keys: &[(&'static str, &'static str)],
    t: Translate,
) -> String {
    match keys.iter().find(|(key, _)| *key == code) {
        Some((_, message)) => t(message, &[]),
        None => code.to_string(),
    }
}

/// A key of one of the maps above, or `None` for a value newer than the map.
pub fn key_of(keys: &[(&'static str, &'static str)], code: &str) -> Option<&'static str> {
    keys.iter()
        .find(|(key, _)| *key == code)
        .map(|(_, message)| *message)
}

// ── Durations ──

const SECOND: f64 = 1000.0;
const MINUTE: f64 = 60.0 * SECOND;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

fn clamp_ms(ms: f64) -> f64 {
    if ms.is_finite() {
        ms.max(0.0)
    } else {
        0.0
    }
}

fn pad2(value: f64) -> String {
    format!("{:02}", value as i64)
}

fn count(value: f64) -> String {
    format!("{}", value as i64)
}

/// A duration in the panel: "350 ms", "42s", "8m 05s", "2h 03m", "3d 4h".
pub fn format_debug_duration(ms: f64, t: Translate) -> String {
    let value = clamp_ms(ms);
    if value < SECOND {
        return t("debug.duration.ms", &[("count", &count(value.floor()))]);
    }
    if value < MINUTE {
        return t(
            "debug.duration.seconds",
            &[("count", &count((value / SECOND).floor()))],
        );
    }
    if value < HOUR {
        return t(
            "debug.duration.minutesSeconds",
            &[
                ("minutes", &count((value / MINUTE).floor())),
                ("seconds", &pad2(((value % MINUTE) / SECOND).floor())),
            ],
        );
    }
    if value < DAY {
        return t(
            "debug.duration.hoursMinutes",
            &[
                ("hours", &count((value / HOUR).floor())),
                ("minutes", &pad2(((value % HOUR) / MINUTE).floor())),
            ],
        );
    }
    t(
        "debug.duration.daysHours",
        &[
            ("days", &count((value / DAY).floor())),
            ("hours", &count(((value % DAY) / HOUR).floor())),
        ],
    )
}

/// A duration in a session row: one unit, "42s", "8m", "2h", "3d".
pub fn format_short_debug_duration(ms: f64, t: Translate) -> String {
    let value = clamp_ms(ms);
    if value < MINUTE {
        return t(
            "debug.duration.seconds",
            &[("count", &count((value / SECOND).floor()))],
        );
    }
    if value < HOUR {
        return t(
            "debug.duration.minutes",
            &[("count", &count((value / MINUTE).floor()))],
        );
    }
    if value < DAY {
        return t(
            "debug.duration.hours",
            &[("count", &count((value / HOUR).floor()))],
        );
    }
    t(
        "debug.duration.days",
        &[("count", &count((value / DAY).floor()))],
    )
}

pub fn format_ago(ms: f64, t: Translate) -> String {
    t("debug.time.ago", &[("time", &format_debug_duration(ms, t))])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Round {
    Floor,
    Ceil,
}

/// The page table's stream and lease times: whole seconds, never ms, which
/// flickered by each second. An age rounds down ("0s" just after a byte), a
/// countdown up ("in 1s" until it is due).
pub fn format_debug_seconds(ms: f64, t: Translate, round: Round) -> String {
    let seconds = match round {
        Round::Floor => (clamp_ms(ms) / SECOND).floor(),
        Round::Ceil => (clamp_ms(ms) / SECOND).ceil(),
    };
    if seconds < 60.0 {
        t("debug.duration.seconds", &[("count", &count(seconds))])
    } else {
        format_debug_duration(seconds * SECOND, t)
    }
}

/// `formatCountdown()` in whole seconds.
pub fn format_seconds_countdown(ms: f64, t: Translate) -> String {
    if ms > 0.0 {
        t(
            "debug.time.in",
            &[("time", &format_debug_seconds(ms, t, Round::Ceil))],
        )
    } else {
        t("debug.time.due", &[])
    }
}

/// "in 8m 05s", or "due" once the time has come (the next answer says what
/// happened).
pub fn format_countdown(ms: f64, t: Translate) -> String {
    if ms > 0.0 {
        t("debug.time.in", &[("time", &format_debug_duration(ms, t))])
    } else {
        t("debug.time.due", &[])
    }
}

pub fn format_bytes(bytes: f64) -> String {
    let value = clamp_ms(bytes);
    if value < 1024.0 {
        return format!("{} B", value.floor() as i64);
    }
    if value < 1024.0 * 1024.0 {
        return format!("{:.1} KB", value / 1024.0);
    }
    format!("{:.1} MB", value / (1024.0 * 1024.0))
}

/// The first eight characters, or the id as it came.
pub fn short_debug_id(id: &str) -> String {
    if id.chars().count() > 8 {
        id.chars().take(8).collect()
    } else {
        id.to_string()
    }
}

// ── Clocks ──

/// Server times read on the server's clock: the answer's own `now` plus the
/// time the browser counted since it arrived. The browser's clock is never
/// compared with a server time.
#[derive(Clone, Copy, Debug)]
pub struct DebugServerClock {
    server_now: f64,
    since: f64,
}

impl DebugServerClock {
    /// Milliseconds until a server time (negative once past).
    pub fn remaining(&self, at: f64) -> f64 {
        at - self.server_now - self.since
    }

    /// Milliseconds since a server time.
    pub fn age(&self, at: f64) -> f64 {
        self.server_now - at + self.since
    }
}

pub fn debug_server_clock(server_now: f64, received_at: f64, local_now: f64) -> DebugServerClock {
    // The browser's clock can step back: the reply never gets younger than it arrived.
    let since = (local_now - received_at).max(0.0);
    DebugServerClock { server_now, since }
}

/// The lease's next renewal: a whole number of intervals after the renewal
/// timer started.
pub fn next_lease_renewal_at(
    renew_started_at: Option<f64>,
    interval_ms: f64,
    now: f64,
) -> Option<f64> {
    let renew_started_at = renew_started_at?;
    if !(interval_ms > 0.0) {
        return None;
    }
    let elapsed = (now - renew_started_at).max(0.0);
    Some(renew_started_at + ((elapsed / interval_ms).floor() + 1.0) * interval_ms)
}

// ── The server's answer (lib/debug-types.ts, declared here until that file lands) ──

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugSessionState {
    Alive,
    Closing,
    None,
}

impl DebugSessionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Alive => "alive",
            Self::Closing => "closing",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugExtensions {
    Binding,
    Bound,
    Failed,
    None,
}

impl DebugExtensions {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Binding => "binding",
            Self::Bound => "bound",
            Self::Failed => "failed",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugStreamState {
    Idle,
    Connecting,
    Connected,
    Retrying,
}

impl DebugStreamState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Connecting => "connecting",
            Self::Connected => "connected",
            Self::Retrying => "retrying",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DebugWrapperRun {
    pub running: bool,
    pub streaming: bool,
    pub prompt_running: bool,
    pub pending_prompts: usize,
    pub bash_running: bool,
    pub compacting: bool,
    pub retrying: bool,
    pub queued_messages: usize,
    pub waiting_for_mcp: bool,
    pub running_tools: usize,
    pub mutating_commands: usize,
    pub replacement: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DebugWrapperIdle {
    pub timeout_ms: f64,
    pub next_check_at: Option<f64>,
    pub last_reset_at: Option<f64>,
    pub forced_by_stop: bool,
}

#[derive(Clone, Debug)]
pub struct DebugStamp {
    pub r#type: String,
    pub at: f64,
}

#[derive(Clone, Debug)]
pub struct DebugWrapperSnapshot {
    pub session_id: String,
    pub state: DebugSessionState,
    pub stale: bool,
    pub subagent: bool,
    pub chat_only: bool,
    pub created_at: Option<f64>,
    pub started_at: Option<f64>,
    pub closing_at: Option<f64>,
    pub extensions: DebugExtensions,
    pub run: DebugWrapperRun,
    pub idle: DebugWrapperIdle,
    pub awaiting_input: bool,
    pub pending_ui_requests: usize,
    pub custom_uis: usize,
    pub event_listeners: usize,
    pub last_event: Option<DebugStamp>,
    pub last_command: Option<DebugStamp>,
}

#[derive(Clone, Debug)]
pub struct DebugSessionLifecycle {
    pub starts: usize,
    pub first_started_at: f64,
    pub last_started_at: f64,
    pub last_closed_at: Option<f64>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LivenessActive {
    Bool(bool),
    Error,
}

#[derive(Clone, Debug)]
pub struct DebugLivenessProvider {
    pub name: String,
    pub active: LivenessActive,
    pub by_file: bool,
}

#[derive(Clone, Debug)]
pub struct DebugEventStream {
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub opened_at: f64,
    pub connected_at: Option<f64>,
    pub last_write_at: Option<f64>,
    pub dropped_events: u64,
    pub queued_bytes: u64,
}

#[derive(Clone, Debug)]
pub struct DebugServerPage {
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub agent: usize,
    pub terminal: usize,
    pub file_watch: usize,
}

#[derive(Clone, Debug)]
pub struct DebugSubagentRun {
    pub session_id: String,
    pub parent_session_id: String,
    pub status: String,
    pub profile: Option<String>,
    pub background: bool,
    pub resumed: bool,
    pub dispatched_at: Option<f64>,
    pub abort_requested: bool,
    pub mcp_waiting: bool,
}

#[derive(Clone, Debug)]
pub struct DebugParentNotification {
    pub session_id: String,
    pub parent_session_id: String,
    pub since: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct DebugMcpServer {
    pub name: String,
    pub scope: String,
    pub state: String,
    pub has_error: bool,
    pub released: bool,
}

#[derive(Clone, Debug)]
pub struct DebugMcpHost {
    pub active: bool,
    pub disposed: bool,
    pub run_active: bool,
    pub idle_ms: f64,
    pub idle_release_at: Option<f64>,
    pub servers: Vec<DebugMcpServer>,
    pub problems: usize,
}

#[derive(Clone, Debug)]
pub struct DebugSubagents {
    pub active: bool,
    pub runs: Vec<DebugSubagentRun>,
    pub notifications: Vec<DebugParentNotification>,
}

#[derive(Clone, Debug)]
pub struct DebugSessionDetail {
    pub session_id: String,
    pub wrapper: Option<DebugWrapperSnapshot>,
    pub lifecycle: Option<DebugSessionLifecycle>,
    pub starting: bool,
    pub providers: Option<Vec<DebugLivenessProvider>>,
    pub event_streams: Vec<DebugEventStream>,
    pub subagents: DebugSubagents,
    pub mcp: Option<DebugMcpHost>,
}

#[derive(Clone, Debug)]
pub struct DebugSessionSummary {
    pub session_id: String,
    pub state: DebugSessionState,
    pub running: bool,
    pub awaiting_input: bool,
    pub subagent: bool,
    pub event_streams: usize,
    pub providers: usize,
    pub next_idle_check_at: Option<f64>,
    pub forced_by_stop: bool,
    pub starts: usize,
}

#[derive(Clone, Debug)]
pub struct DebugWrapperCounts {
    pub alive: usize,
    pub closing: usize,
    pub starting: usize,
}

#[derive(Clone, Debug)]
pub struct DebugServerEventStreams {
    pub total: usize,
}

#[derive(Clone, Debug)]
pub struct DebugServerTerminals {
    pub count: usize,
    pub listeners: usize,
    pub detached: usize,
    pub exited: usize,
    pub next_cleanup_at: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct DebugServerGlobal {
    pub started_at: f64,
    pub idle_timeout_ms: f64,
    pub heartbeat_ms: f64,
    pub wrappers: DebugWrapperCounts,
    pub event_streams: DebugServerEventStreams,
    pub sse_total: usize,
    pub pages: Vec<DebugServerPage>,
    pub file_watches: usize,
    pub terminals: DebugServerTerminals,
}

#[derive(Clone, Debug)]
pub struct DebugSnapshotResponse {
    /// Server clock when the snapshot was taken: subtract it, never the browser's clock.
    pub now: f64,
    pub server: DebugServerGlobal,
    pub sessions: Vec<DebugSessionSummary>,
    /// Detail of `?session=`; null without one.
    pub session: Option<DebugSessionDetail>,
}

#[derive(Clone, Debug)]
pub struct DebugStreamError {
    /// "ready_timeout" | "startup_error" | "error" | "stale"
    pub reason: String,
    pub message: Option<String>,
    pub at: f64,
}

#[derive(Clone, Debug)]
pub struct DebugStreamClose {
    /// A DebugStreamCloseReason, or null for a close the page did not name.
    pub reason: Option<String>,
    pub at: f64,
}

#[derive(Clone, Debug)]
pub struct DebugEventConnectionSnapshot {
    pub session_id: Option<String>,
    pub state: DebugStreamState,
    pub ready_state: Option<i32>,
    pub opened_at: Option<f64>,
    pub connected_at: Option<f64>,
    pub last_seen_at: Option<f64>,
    pub last_heartbeat_at: Option<f64>,
    pub events: usize,
    pub opens: usize,
    pub retries: usize,
    pub retry_due_at: Option<f64>,
    pub watchdog_armed: bool,
    pub stale_after_ms: Option<f64>,
    pub last_error: Option<DebugStreamError>,
    pub last_close: Option<DebugStreamClose>,
}

#[derive(Clone, Debug)]
pub struct DebugLeaseReplySummary {
    pub running: bool,
    pub awaiting_input: bool,
    pub subagents_active: bool,
}

/// "reply" | "unanswered" | "error"
pub type DebugLeaseOutcome = &'static str;

#[derive(Clone, Debug)]
pub struct DebugLeaseLast {
    pub at: f64,
    pub duration_ms: f64,
    pub outcome: DebugLeaseOutcome,
    pub http_status: Option<u16>,
    pub reply: Option<DebugLeaseReplySummary>,
}

#[derive(Clone, Debug)]
pub struct DebugClientLease {
    pub renew_interval_ms: f64,
    pub renew_started_at: Option<f64>,
    pub in_flight_since: Option<f64>,
    pub requests: usize,
    pub unanswered: usize,
    pub errors: usize,
    pub last: Option<DebugLeaseLast>,
}

#[derive(Clone, Debug)]
pub struct DebugClientRelease {
    pub active: bool,
    pub count: usize,
    pub last_at: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct DebugClientReattach {
    pub count: usize,
    pub last_at: Option<f64>,
    /// "visible" | "activity"
    pub last_reason: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DebugClientRun {
    pub agent_running: bool,
    pub bash_running: bool,
    pub compacting: bool,
    pub dialogs: usize,
}

#[derive(Clone, Debug)]
pub struct DebugClientSession {
    pub page_id: Option<String>,
    pub session_id: Option<String>,
    pub selected_session_id: Option<String>,
    pub mounted: bool,
    pub wants_stream: bool,
    pub connection: Option<DebugEventConnectionSnapshot>,
    pub released: DebugClientRelease,
    pub reattached: DebugClientReattach,
    pub hidden_release_due_at: Option<f64>,
    pub hidden_grace_ms: f64,
    pub grace_due_at: Option<f64>,
    pub run: DebugClientRun,
    pub lease: DebugClientLease,
}

/// "agent" | "file-watch" | "terminal"
pub type DebugTrackedEventSourceKind = &'static str;

#[derive(Clone, Debug)]
pub struct DebugTrackedEventSource {
    pub id: usize,
    pub kind: DebugTrackedEventSourceKind,
    pub label: Option<String>,
    /// "connecting" | "open"
    pub state: &'static str,
    pub created_at: f64,
    pub opens: usize,
    pub errors: usize,
    pub last_open_at: Option<f64>,
    pub last_error_at: Option<f64>,
}

#[derive(Clone, Debug)]
pub struct DebugPageVisibility {
    /// "visible" | "hidden"
    pub state: &'static str,
    pub tracking_since: Option<f64>,
    pub last_hidden_at: Option<f64>,
    pub last_visible_at: Option<f64>,
    pub hidden_count: usize,
}

#[derive(Clone, Debug)]
pub struct DebugRunningPollLast {
    pub at: f64,
    pub duration_ms: f64,
    /// "ok" | "error" | "aborted"
    pub outcome: &'static str,
    pub http_status: Option<u16>,
}

#[derive(Clone, Debug)]
pub struct DebugRunningPoll {
    pub count: usize,
    pub failures: usize,
    pub last: Option<DebugRunningPollLast>,
}

// ── The shape check ──

fn is_number(value: Option<&JsonValue>) -> bool {
    matches!(value, Some(JsonValue::Number(n)) if n.is_finite())
}

fn is_number_or_null(value: Option<&JsonValue>) -> bool {
    matches!(value, None | Some(JsonValue::Null)) || is_number(value)
}

fn is_string(value: Option<&JsonValue>) -> bool {
    matches!(value, Some(JsonValue::Text(_)))
}

fn field<'a>(value: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    match value {
        JsonValue::Object(entries) => entries
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value),
        _ => None,
    }
}

fn is_record(value: Option<&JsonValue>) -> bool {
    matches!(value, Some(JsonValue::Object(_)))
}

fn is_array(value: Option<&JsonValue>) -> bool {
    matches!(value, Some(JsonValue::Array(_)))
}

fn is_array_or_null(value: Option<&JsonValue>) -> bool {
    matches!(value, None | Some(JsonValue::Null)) || is_array(value)
}

fn is_record_or_null(value: Option<&JsonValue>) -> bool {
    matches!(value, None | Some(JsonValue::Null)) || is_record(value)
}

fn every(value: Option<&JsonValue>, test: impl Fn(Option<&JsonValue>) -> bool) -> bool {
    match value {
        Some(JsonValue::Array(items)) => items.iter().map(Some).all(test),
        _ => false,
    }
}

fn is_summary(value: Option<&JsonValue>) -> bool {
    let Some(value @ JsonValue::Object(_)) = value else {
        return false;
    };
    is_string(field(value, "sessionId"))
        && is_string(field(value, "state"))
        && is_number(field(value, "eventStreams"))
        && is_number_or_null(field(value, "nextIdleCheckAt"))
}

fn is_detail(value: Option<&JsonValue>) -> bool {
    let Some(value @ JsonValue::Object(_)) = value else {
        return false;
    };
    if !is_string(field(value, "sessionId")) {
        return false;
    }
    let wrapper = field(value, "wrapper");
    let subagents = field(value, "subagents");
    let mcp = field(value, "mcp");
    let wrapper_ok = match wrapper {
        Some(JsonValue::Null) => true,
        Some(wrapper @ JsonValue::Object(_)) => {
            is_string(field(wrapper, "state"))
                && is_record(field(wrapper, "run"))
                && is_record(field(wrapper, "idle"))
        }
        _ => false,
    };
    wrapper_ok
        && is_record_or_null(field(value, "lifecycle"))
        && is_array_or_null(field(value, "providers"))
        && is_array(field(value, "eventStreams"))
        && subagents.is_some_and(|subagents| {
            is_record(Some(subagents))
                && is_array(field(subagents, "runs"))
                && is_array(field(subagents, "notifications"))
        })
        && match mcp {
            Some(JsonValue::Null) => true,
            Some(mcp @ JsonValue::Object(_)) => is_array(field(mcp, "servers")),
            _ => false,
        }
}

fn is_server_global(value: Option<&JsonValue>) -> bool {
    let Some(value @ JsonValue::Object(_)) = value else {
        return false;
    };
    is_number(field(value, "startedAt"))
        && is_record(field(value, "wrappers"))
        && is_record(field(value, "eventStreams"))
        && is_number(field(value, "sseTotal"))
        && is_array(field(value, "pages"))
        && is_record(field(value, "terminals"))
}

/// Whether an answer has the shape the panel renders; anything else is
/// reported, never rendered.
pub fn is_debug_snapshot_response(value: &JsonValue) -> bool {
    is_number(field(value, "now"))
        && is_server_global(field(value, "server"))
        && every(field(value, "sessions"), is_summary)
        && match field(value, "session") {
            Some(JsonValue::Null) => true,
            other => is_detail(other),
        }
}

// ── The page ──

/// What the page knows about itself at one tick of the panel.
#[derive(Clone, Debug)]
pub struct DebugPageReading {
    /// The browser's clock when it was read: the panel's "now" for the page's own times.
    pub at: f64,
    pub client: Option<DebugClientSession>,
    /// The chat's reader threw (a chat from before a hot reload): nothing is known of its stream.
    pub client_failed: bool,
    pub sources: Vec<DebugTrackedEventSource>,
    pub visibility: Option<DebugPageVisibility>,
    pub protocol: Option<String>,
    pub running_poll: Option<DebugRunningPoll>,
    /// The panel's own request waiting for an answer since then.
    pub poll_in_flight_since: Option<f64>,
}

/// The chat's snapshot, or null when it has none or its reader throws.
/// `attempt(read, fallback)` per source: a reader that throws costs only its
/// own rows, which is why every read below has a fallback.
pub fn read_client_session(
    reader: Option<&dyn Fn() -> Result<Option<DebugClientSession>, String>>,
) -> (Option<DebugClientSession>, bool) {
    match reader {
        None => (None, false),
        Some(reader) => match reader() {
            Ok(client) => (client, false),
            Err(_) => (None, true),
        },
    }
}

/// Reads the page: each source on its own, so one that throws costs only its
/// own rows. The four page reads (`listTrackedEventSources`,
/// `readPageVisibility`, `readHttpProtocol`, `readRunningPoll` — lib/page-debug
/// and another line's file) arrive as `Option`s: `None` is the source's
/// `attempt(..., fallback)` returning its fallback.
pub fn read_debug_page(
    client: Option<DebugClientSession>,
    client_failed: bool,
    poll_in_flight_since: Option<f64>,
    sources: Option<Vec<DebugTrackedEventSource>>,
    visibility: Option<DebugPageVisibility>,
    protocol: Option<String>,
    running_poll: Option<DebugRunningPoll>,
    now: f64,
) -> DebugPageReading {
    DebugPageReading {
        at: now,
        client,
        client_failed,
        sources: sources.unwrap_or_default(),
        visibility,
        protocol,
        running_poll,
        poll_in_flight_since,
    }
}

/// The session the panel asks about: the chat's own id (a fresh composer's),
/// else the selection.
pub fn debug_target_session_id(
    client: Option<&DebugClientSession>,
    selected_session_id: Option<&str>,
) -> Option<String> {
    match client.and_then(|client| client.session_id.as_deref()) {
        Some(session_id) => Some(session_id.to_string()),
        None => selected_session_id.map(|id| id.to_string()),
    }
}

// ── The poll ──

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugPollFailureKind {
    Timeout,
    Http,
    Network,
    Invalid,
}

impl DebugPollFailureKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Timeout => "timeout",
            Self::Http => "http",
            Self::Network => "network",
            Self::Invalid => "invalid",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DebugPollFailure {
    pub kind: DebugPollFailureKind,
    pub status: Option<u16>,
    pub at: f64,
}

#[derive(Clone, Debug)]
pub struct DebugServerReading {
    /// The session the last answered request asked about.
    pub session_id: Option<String>,
    /// The last good answer about that session (kept through a failed poll).
    pub reply: Option<DebugSnapshotResponse>,
    /// The browser's clock when `reply` arrived.
    pub received_at: Option<f64>,
    pub round_trip_ms: Option<f64>,
    /// The last poll's failure; null once one is answered again.
    pub failure: Option<DebugPollFailure>,
    pub requests: usize,
    pub failures: usize,
    /// Polls failed in a row, whatever session they asked about; 0 once one is answered.
    pub consecutive_failures: usize,
}

pub const EMPTY_DEBUG_SERVER_READING: DebugServerReading = DebugServerReading {
    session_id: None,
    reply: None,
    received_at: None,
    round_trip_ms: None,
    failure: None,
    requests: 0,
    failures: 0,
    consecutive_failures: 0,
};

pub fn debug_snapshot_url(session_id: Option<&str>) -> String {
    match session_id {
        Some(session_id) => format!(
            "/api/agent/debug?session={}",
            encode_uri_component(session_id)
        ),
        None => "/api/agent/debug".to_string(),
    }
}

/// `encodeURIComponent`: everything but `A-Z a-z 0-9 - _ . ! ~ * ' ( )`.
fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')'
            );
        if keep {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// How a finished request reached the panel.
#[derive(Clone, Debug)]
pub enum PollCompletion {
    /// Aborted for another session or by `dispose()`: nothing reaches the panel.
    Discarded,
    Answered {
        reply: DebugSnapshotResponse,
    },
    Failed {
        kind: DebugPollFailureKind,
        status: Option<u16>,
    },
}

/// A request the poller would start.
#[derive(Clone, Debug, PartialEq)]
pub struct DebugPollRequest {
    pub session_id: Option<String>,
    pub started_at: f64,
}

/// The poller's state machine: one request at a time, a request for another
/// session aborted in favour of the new one, and a reading kept across a failed
/// poll of the same session.
///
/// TODO(untranslated): `createDebugPoller` `fetch`/`AbortController`/timer
/// wiring (the request itself, the 5 s timeout abort and the panel's
/// `dispose()` abort are browser I/O; the decisions they drive are below).
#[derive(Clone, Debug)]
pub struct DebugPollerState {
    disposed: bool,
    in_flight: Option<DebugPollRequest>,
    /// The session the last request asked about; `None` before the first one.
    asked_for: Option<Option<String>>,
    reading: DebugServerReading,
}

impl Default for DebugPollerState {
    fn default() -> Self {
        Self::new()
    }
}

impl DebugPollerState {
    pub fn new() -> Self {
        Self {
            disposed: false,
            in_flight: None,
            asked_for: None,
            reading: EMPTY_DEBUG_SERVER_READING,
        }
    }

    pub fn reading(&self) -> &DebugServerReading {
        &self.reading
    }

    pub fn in_flight_since(&self) -> Option<f64> {
        self.in_flight.as_ref().map(|request| request.started_at)
    }

    /// `poll()`: asks the server, unless the page is hidden or a request about
    /// the same session is under way.
    pub fn poll(
        &mut self,
        is_visible: bool,
        session_id: Option<&str>,
        now: f64,
    ) -> Option<DebugPollRequest> {
        if self.disposed || !is_visible {
            return None;
        }
        let session_id = session_id.map(|id| id.to_string());
        if let Some(in_flight) = &self.in_flight {
            if in_flight.session_id == session_id {
                return None;
            }
            // Its answer would be about a session the panel no longer shows.
        }
        let request = DebugPollRequest {
            session_id,
            started_at: now,
        };
        self.in_flight = Some(request.clone());
        self.asked_for = Some(request.session_id.clone());
        Some(request)
    }

    /// `sync()`: asks again at once when the session changed since the last request.
    pub fn sync(
        &mut self,
        is_visible: bool,
        session_id: Option<&str>,
        now: f64,
    ) -> Option<DebugPollRequest> {
        if self.disposed {
            return None;
        }
        let asked = match &self.in_flight {
            Some(in_flight) => Some(in_flight.session_id.clone()),
            None => self.asked_for.clone(),
        };
        if asked != Some(session_id.map(|id| id.to_string())) {
            return self.poll(is_visible, session_id, now);
        }
        None
    }

    /// `dispose()`: aborts the request under way; nothing is reported afterwards.
    pub fn dispose(&mut self) {
        self.disposed = true;
        self.in_flight = None;
    }

    /// A finished request, applied to the reading. Returns the new reading when
    /// the panel is to be told about it, else `None`.
    pub fn finish(
        &mut self,
        request: &DebugPollRequest,
        current_session: Option<&str>,
        completion: PollCompletion,
        at: f64,
    ) -> Option<DebugServerReading> {
        if self.in_flight.as_ref() == Some(request) {
            self.in_flight = None;
        }
        // Aborted for another session or by the panel closing; an answer about a
        // session the panel has left since. Either way nothing reaches it.
        if self.disposed || current_session != request.session_id.as_deref() {
            return None;
        }
        let completion = match completion {
            PollCompletion::Discarded => return None,
            other => other,
        };
        let same_session = self.reading.session_id == request.session_id;
        self.reading = match completion {
            PollCompletion::Answered { reply } => DebugServerReading {
                session_id: request.session_id.clone(),
                reply: Some(reply),
                received_at: Some(at),
                round_trip_ms: Some((at - request.started_at).max(0.0)),
                failure: None,
                requests: self.reading.requests + 1,
                failures: self.reading.failures,
                consecutive_failures: 0,
            },
            PollCompletion::Failed { kind, status } => DebugServerReading {
                session_id: request.session_id.clone(),
                reply: if same_session {
                    self.reading.reply.clone()
                } else {
                    None
                },
                received_at: if same_session {
                    self.reading.received_at
                } else {
                    None
                },
                round_trip_ms: if same_session {
                    self.reading.round_trip_ms
                } else {
                    None
                },
                failure: Some(DebugPollFailure { kind, status, at }),
                requests: self.reading.requests + 1,
                failures: self.reading.failures + 1,
                consecutive_failures: self.reading.consecutive_failures + 1,
            },
            PollCompletion::Discarded => unreachable!("discarded completions returned above"),
        };
        Some(self.reading.clone())
    }
}


// ── Tones and labels ──

/// How a mark is drawn: the theme's text, dim and accent colors, or the
/// panel's three state colors.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugTone {
    Ok,
    Accent,
    Muted,
    Dim,
    Warning,
    Error,
}

/// A session's name for the panel, from the session list; None when the list
/// does not have it.
pub type DebugTitleOf<'a> = &'a dyn Fn(&str) -> Option<String>;

/// The panel's parts of one line, the empty ones left out.
pub fn join_parts(parts: &[Option<String>]) -> String {
    parts
        .iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" · ")
}

/// A stream's tone by the page holding it: this page accent, another page
/// muted, none dim.
pub fn debug_holder_tone(holder: Option<&str>, my_holder: Option<&str>) -> DebugTone {
    match holder {
        None => DebugTone::Dim,
        Some(holder) if Some(holder) == my_holder => DebugTone::Accent,
        Some(_) => DebugTone::Muted,
    }
}

/// "this page 3fa2c1d9", "other page 9e8d7c6b", or "no page id" for a stream
/// opened without one.
pub fn debug_holder_label(holder: Option<&str>, my_holder: Option<&str>, t: Translate) -> String {
    match holder {
        None => t("debug.holder.none", &[]),
        Some(holder) => {
            let key = if Some(holder) == my_holder {
                "debug.holder.thisPage"
            } else {
                "debug.holder.otherPage"
            };
            format!("{} {}", t(key, &[]), short_debug_id(holder))
        }
    }
}

/// This page's entries first, the rest in the order given.
pub fn this_page_first<T: Clone>(
    items: &[T],
    holder_of: &dyn Fn(&T) -> Option<String>,
    my_holder: Option<&str>,
) -> Vec<T> {
    let is_mine =
        |item: &T| holder_of(item).is_some_and(|holder| Some(holder.as_str()) == my_holder);
    let mut next: Vec<T> = items.iter().filter(|item| is_mine(item)).cloned().collect();
    next.extend(items.iter().filter(|item| !is_mine(item)).cloned());
    next
}

/// "SSE: 2 (this page 1, other page 1)": a badge run's name, counting this
/// page's apart.
pub fn holder_group_label(
    name: &str,
    holders: &[Option<&str>],
    my_holder: Option<&str>,
    t: Translate,
) -> String {
    let mine = holders
        .iter()
        .filter(|holder| holder.is_some() && **holder == my_holder)
        .count();
    format!(
        "{}: {} ({} {}, {} {})",
        name,
        holders.len(),
        t("debug.holder.thisPage", &[]),
        mine,
        t("debug.holder.otherPage", &[]),
        holders.len() - mine
    )
}

/// What a session's status slot shows: awaiting input wins over running, as in
/// the sidebar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugStatusState {
    Running,
    Awaiting,
    Alive,
    Closing,
    None,
    Starting,
}

pub const DEBUG_STATUS_KEYS: [(&str, &str); 6] = [
    ("running", "debug.overlay.running"),
    ("awaiting", "debug.overlay.awaiting"),
    ("alive", "debug.state.alive"),
    ("closing", "debug.state.closing"),
    ("none", "debug.state.none"),
    ("starting", "debug.server.starting"),
];

pub fn debug_status_state(
    awaiting_input: bool,
    running: bool,
    state: DebugSessionState,
) -> DebugStatusState {
    if awaiting_input {
        return DebugStatusState::Awaiting;
    }
    if running {
        return DebugStatusState::Running;
    }
    match state {
        DebugSessionState::Alive => DebugStatusState::Alive,
        DebugSessionState::Closing => DebugStatusState::Closing,
        DebugSessionState::None => DebugStatusState::None,
    }
}

pub fn debug_status_state_key(state: DebugStatusState) -> &'static str {
    match state {
        DebugStatusState::Running => "debug.overlay.running",
        DebugStatusState::Awaiting => "debug.overlay.awaiting",
        DebugStatusState::Alive => "debug.state.alive",
        DebugStatusState::Closing => "debug.state.closing",
        DebugStatusState::None => "debug.state.none",
        DebugStatusState::Starting => "debug.server.starting",
    }
}

/// `projectNameOf` from lib/session-tree.ts: the last path segment, "/" for a
/// filesystem root.
///
/// lib/session_tree.rs belongs to another line and has no `project_name_of`
/// yet; integration should replace this with its export.
pub fn project_name_of(root: &str) -> String {
    let trimmed = root.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return root.chars().next().map(String::from).unwrap_or_default();
    }
    let separator = trimmed.rfind(['/', '\\']).map(|at| at + 1).unwrap_or(0);
    trimmed[separator..].to_string()
}

/// A page source's name: a chat stream's session title (else its short id), a
/// watched file's or a terminal's folder name.
pub fn source_display_label(
    kind: DebugTrackedEventSourceKind,
    label: Option<&str>,
    title_of: Option<DebugTitleOf>,
) -> String {
    let Some(label) = label else {
        return "—".to_string();
    };
    if kind == "agent" {
        return title_of
            .and_then(|title_of| title_of(label))
            .unwrap_or_else(|| short_debug_id(label));
    }
    project_name_of(label)
}

// ── Scales ──

/// A value's share of the scale it is drawn against, 0..1; None when there is
/// no scale.
pub fn bar_fraction(value: f64, scale: f64) -> Option<f64> {
    if !(scale > 0.0) {
        return None;
    }
    let fraction = value / scale;
    if !fraction.is_finite() {
        return Some(0.0);
    }
    Some(fraction.min(1.0).max(0.0))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StreamFreshness {
    pub age_ms: f64,
    pub stale_after_ms: f64,
}

/// The time since the chat's stream last sent anything, while its watchdog
/// judges it; else None.
pub fn stream_freshness(
    connection: Option<&DebugEventConnectionSnapshot>,
    now: f64,
) -> Option<StreamFreshness> {
    let connection = connection?;
    if connection.state != DebugStreamState::Connected || !connection.watchdog_armed {
        return None;
    }
    let stale_after_ms = connection.stale_after_ms?;
    if !(stale_after_ms > 0.0) {
        return None;
    }
    let last_seen_at = connection.last_seen_at?;
    Some(StreamFreshness {
        age_ms: (now - last_seen_at).max(0.0),
        stale_after_ms,
    })
}

/// Silence on the chat's stream: amber from half the watchdog's limit, red once
/// it is reached.
pub fn freshness_tone(age_ms: f64, stale_after_ms: f64) -> DebugTone {
    if !(stale_after_ms > 0.0) {
        return DebugTone::Dim;
    }
    if age_ms >= stale_after_ms {
        return DebugTone::Error;
    }
    if age_ms >= stale_after_ms / 2.0 {
        return DebugTone::Warning;
    }
    DebugTone::Dim
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct McpServerMark {
    pub tone: DebugTone,
    pub filled: bool,
}

/// An MCP server's dot: filled for a settled state, a ring while it connects or
/// after it was let go.
pub fn mcp_server_tone(server: &DebugMcpServer) -> McpServerMark {
    let error = McpServerMark {
        tone: DebugTone::Error,
        filled: true,
    };
    if server.has_error || server.state == "failed" || server.state == "conflict" {
        return error;
    }
    if server.released {
        return McpServerMark {
            tone: DebugTone::Dim,
            filled: false,
        };
    }
    match server.state.as_str() {
        "connected" => McpServerMark {
            tone: DebugTone::Ok,
            filled: true,
        },
        "connecting" => McpServerMark {
            tone: DebugTone::Warning,
            filled: false,
        },
        "needs-auth" | "not-trusted" | "disconnected" => McpServerMark {
            tone: DebugTone::Warning,
            filled: true,
        },
        _ => McpServerMark {
            tone: DebugTone::Muted,
            filled: false,
        },
    }
}

// ── This page's sources ──

/// HTTP/1.1's connections per origin, for all of a browser's tabs (#1283).
pub const HTTP1_CONNECTIONS: usize = 6;

/// One of this page's sources as the meter draws it.
#[derive(Clone, Debug)]
pub struct DebugPoolSlot {
    pub id: usize,
    pub kind: DebugTrackedEventSourceKind,
    pub label: Option<String>,
    /// The chat's own stream (an agent source for the session the chat works on).
    pub chat: bool,
    pub connecting: bool,
    pub opens: usize,
    pub errors: usize,
    pub created_at: f64,
}

#[derive(Clone, Debug)]
pub struct DebugPool {
    pub protocol: Option<String>,
    /// Six slots on HTTP/1.1; no slots (None) on h2/h3 or an unknown protocol.
    pub cap: Option<usize>,
    /// The sources drawn, oldest first: at most the cap.
    pub slots: Vec<DebugPoolSlot>,
    /// Every source this page holds.
    pub mine: usize,
    /// Sources past the cap.
    pub overflow: usize,
    /// Every source this page holds, by kind.
    pub kinds: Vec<(&'static str, usize)>,
    /// The count's tone: amber at five of six open, red at six or more.
    pub tone: DebugTone,
}

/// This page's sources against HTTP/1.1's six connections; other pages' streams
/// are never counted here.
pub fn pool_slots(
    sources: &[DebugTrackedEventSource],
    protocol: Option<&str>,
    chat_session_id: Option<&str>,
) -> DebugPool {
    let mut ordered: Vec<&DebugTrackedEventSource> = sources.iter().collect();
    // Array.prototype.sort is stable.
    ordered.sort_by(|a, b| {
        a.created_at
            .partial_cmp(&b.created_at)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let all: Vec<DebugPoolSlot> = ordered
        .into_iter()
        .map(|source| DebugPoolSlot {
            id: source.id,
            kind: source.kind,
            label: source.label.clone(),
            chat: source.kind == "agent"
                && chat_session_id.is_some()
                && source.label.as_deref() == chat_session_id,
            connecting: source.state == "connecting",
            opens: source.opens,
            errors: source.errors,
            created_at: source.created_at,
        })
        .collect();
    let cap = if protocol == Some("http/1.1") {
        Some(HTTP1_CONNECTIONS)
    } else {
        None
    };
    let mine = all.len();
    // Between an EventSource's retries nothing is connected: only open sources
    // take a connection.
    let held = all.iter().filter(|slot| !slot.connecting).count();
    // All of them, those past the cap too.
    let kinds: Vec<(&'static str, usize)> = ["agent", "file-watch", "terminal"]
        .into_iter()
        .map(|kind| (kind, all.iter().filter(|slot| slot.kind == kind).count()))
        .collect();
    let tone = match cap {
        None => DebugTone::Dim,
        Some(cap) if held >= cap => DebugTone::Error,
        Some(cap) if held >= cap - 1 => DebugTone::Warning,
        Some(_) => DebugTone::Dim,
    };
    DebugPool {
        protocol: protocol.map(|protocol| protocol.to_string()),
        cap,
        slots: match cap {
            None => all,
            Some(cap) => all.into_iter().take(cap).collect(),
        },
        mine,
        overflow: match cap {
            None => 0,
            Some(cap) => mine.saturating_sub(cap),
        },
        kinds,
        tone,
    }
}

pub fn debug_pool_kind_count(pool: &DebugPool, kind: &str) -> usize {
    pool.kinds
        .iter()
        .find(|(held, _)| *held == kind)
        .map(|(_, count)| *count)
        .unwrap_or(0)
}

/// "Agent 1", "File watch 2": the kinds this page holds, for the meter's name.
pub fn debug_pool_kind_counts(pool: &DebugPool, t: Translate) -> Vec<String> {
    DEBUG_SOURCE_KIND_KEYS
        .iter()
        .filter(|(kind, _)| debug_pool_kind_count(pool, kind) > 0)
        .map(|(kind, key)| format!("{} {}", t(key, &[]), debug_pool_kind_count(pool, kind)))
        .collect()
}

/// "File watch · app.tsx · open · opened 1× · 0 errors · 4m 12s ago".
pub fn debug_slot_title(
    slot: &DebugPoolSlot,
    now: f64,
    t: Translate,
    title_of: Option<DebugTitleOf>,
) -> String {
    let kind_key = key_of(&DEBUG_SOURCE_KIND_KEYS, slot.kind).unwrap_or("debug.page.source.agent");
    let state_key = if slot.connecting {
        "debug.page.source.connecting"
    } else {
        "debug.page.source.open"
    };
    join_parts(&[
        Some(t(kind_key, &[])),
        Some(source_display_label(
            slot.kind,
            slot.label.as_deref(),
            title_of,
        )),
        Some(t(state_key, &[])),
        Some(t(
            "debug.page.sourceCounts",
            &[
                ("opens", &slot.opens.to_string()),
                ("errors", &slot.errors.to_string()),
            ],
        )),
        Some(format_ago(now - slot.created_at, t)),
    ])
}

/// This page's agent streams for a session: the share of the server's count
/// that is ours.
pub fn page_agent_stream_count(sources: &[DebugTrackedEventSource], session_id: &str) -> usize {
    sources
        .iter()
        .filter(|source| source.kind == "agent" && source.label.as_deref() == Some(session_id))
        .count()
}

// ── Poll samples ──

/// Round trips kept per sparkline.
pub const DEBUG_SAMPLE_COUNT: usize = 30;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebugSample {
    pub ms: f64,
    pub tone: DebugTone,
    /// No answer: drawn at full height.
    pub failed: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugSamples {
    pub poll: Vec<DebugSample>,
    pub running: Vec<DebugSample>,
}

pub const EMPTY_DEBUG_SAMPLES: DebugSamples = DebugSamples {
    poll: Vec::new(),
    running: Vec::new(),
};

fn answered_sample(ms: f64) -> DebugSample {
    let value = clamp_ms(ms);
    DebugSample {
        ms: value,
        tone: if value >= DEBUG_POLL_MS as f64 {
            DebugTone::Warning
        } else {
            DebugTone::Dim
        },
        failed: false,
    }
}

/// The panel's own poll: its round trip, or a failure (a timeout amber,
/// anything else red).
pub fn debug_poll_sample(reading: &DebugServerReading) -> Option<DebugSample> {
    if let Some(failure) = &reading.failure {
        let timeout = failure.kind == DebugPollFailureKind::Timeout;
        return Some(DebugSample {
            ms: if timeout {
                DEBUG_POLL_TIMEOUT_MS as f64
            } else {
                0.0
            },
            tone: if timeout {
                DebugTone::Warning
            } else {
                DebugTone::Error
            },
            failed: true,
        });
    }
    reading.round_trip_ms.map(answered_sample)
}

/// The sidebar's running poll; an aborted one (the page hid, a newer poll
/// replaced it) is no sample.
pub fn running_poll_sample(last: Option<&DebugRunningPollLast>) -> Option<DebugSample> {
    let last = last?;
    if last.outcome == "aborted" {
        return None;
    }
    if last.outcome == "error" {
        return Some(DebugSample {
            ms: clamp_ms(last.duration_ms),
            tone: DebugTone::Error,
            failed: true,
        });
    }
    Some(answered_sample(last.duration_ms))
}

pub fn push_debug_sample(
    list: &[DebugSample],
    sample: DebugSample,
    max: usize,
) -> Vec<DebugSample> {
    let mut next: Vec<DebugSample> = list.to_vec();
    next.push(sample);
    if next.len() > max {
        next.split_off(next.len() - max)
    } else {
        next
    }
}

/// A bar's height, 0..1: the poll's 5 s timeout is full height, on a
/// square-root scale (20 ms a stub, 2 s most of it).
pub fn spark_height(ms: f64) -> f64 {
    (clamp_ms(ms) / DEBUG_POLL_TIMEOUT_MS as f64)
        .sqrt()
        .min(1.0)
        .max(0.08)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparkStats {
    pub count: usize,
    pub median: f64,
    pub max: f64,
}

/// Answered samples only: how many, their median and their longest.
pub fn spark_stats(samples: &[DebugSample]) -> SparkStats {
    let mut answered: Vec<f64> = samples
        .iter()
        .filter(|sample| !sample.failed)
        .map(|sample| sample.ms)
        .collect();
    answered.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if answered.is_empty() {
        return SparkStats {
            count: 0,
            median: 0.0,
            max: 0.0,
        };
    }
    let middle = answered.len() / 2;
    let median = if answered.len() % 2 == 1 {
        answered[middle]
    } else {
        (answered[middle - 1] + answered[middle]) / 2.0
    };
    SparkStats {
        count: answered.len(),
        median,
        max: answered[answered.len() - 1],
    }
}

// ── Issues ──

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugIssueId {
    Poll,
    Reader,
    RunningPoll,
    Pool,
    Source,
    Stream,
    StreamSilent,
    NoServerStream,
    Dropped,
    Lease,
    Extensions,
    Provider,
    Mcp,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugIssue {
    pub id: DebugIssueId,
    pub tone: DebugTone,
    pub text: String,
}

pub struct DebugIssueInput<'a> {
    pub page: &'a DebugPageReading,
    pub server: &'a DebugServerReading,
    /// The answer's session, only when it is the one the panel shows.
    pub detail: Option<&'a DebugSessionDetail>,
    pub t: Translate<'a>,
    pub title_of: Option<DebugTitleOf<'a>>,
}

/// Every fault the panel sees, one sentence each, errors first and then
/// warnings, each tone in the order below. Notable states (awaiting input,
/// running, closing, a stream let go while hidden) are not faults: they show in
/// place. The page's own times are on the browser's clock throughout.
pub fn debug_issues(input: DebugIssueInput) -> Vec<DebugIssue> {
    let DebugIssueInput {
        page,
        server,
        detail,
        t,
        title_of,
    } = input;
    let now = page.at;
    let mut issues: Vec<DebugIssue> = Vec::new();
    let mut add = |id: DebugIssueId, tone: DebugTone, parts: &[Option<String>]| {
        issues.push(DebugIssue {
            id,
            tone,
            text: join_parts(parts),
        });
    };

    if let Some(failure) = &server.failure {
        let key =
            key_of(&DEBUG_POLL_FAILURE_KEYS, failure.kind.as_str()).unwrap_or("debug.poll.invalid");
        add(
            DebugIssueId::Poll,
            if failure.kind == DebugPollFailureKind::Timeout {
                DebugTone::Warning
            } else {
                DebugTone::Error
            },
            &[
                Some(t(
                    key,
                    &[(
                        "status",
                        &failure
                            .status
                            .map(|status| status.to_string())
                            .unwrap_or_else(|| "?".to_string()),
                    )],
                )),
                Some(format_ago(now - failure.at, t)),
            ],
        );
    } else if let Some(since) = page.poll_in_flight_since {
        if now - since >= DEBUG_POLL_MS as f64 {
            // A slow answer is the first sign of a starved connection pool;
            // said before it times out.
            add(
                DebugIssueId::Poll,
                DebugTone::Warning,
                &[Some(t(
                    "debug.poll.inFlight",
                    &[("time", &format_debug_duration(now - since, t))],
                ))],
            );
        }
    }

    if page.client_failed {
        add(
            DebugIssueId::Reader,
            DebugTone::Error,
            &[Some(t("debug.stream.readerFailed", &[]))],
        );
    }

    let running = page
        .running_poll
        .as_ref()
        .and_then(|poll| poll.last.as_ref());
    if let Some(running) = running {
        if running.outcome == "error" {
            add(
                DebugIssueId::RunningPoll,
                DebugTone::Warning,
                &[
                    Some(t("debug.page.runningPoll", &[])),
                    Some(t("debug.page.poll.error", &[])),
                    running.http_status.map(|status| format!("HTTP {status}")),
                    Some(format_ago(now - running.at, t)),
                ],
            );
        }
    }

    // Only open sources: one retrying (the server down, say) holds no
    // connection between attempts.
    let count = page
        .sources
        .iter()
        .filter(|source| source.state == "open")
        .count();
    if page.protocol.as_deref() == Some("http/1.1") && count >= HTTP1_CONNECTIONS - 1 {
        add(
            DebugIssueId::Pool,
            if count >= HTTP1_CONNECTIONS {
                DebugTone::Error
            } else {
                DebugTone::Warning
            },
            &[Some(t(
                "debug.issue.pool",
                &[("count", &count.to_string())],
            ))],
        );
    }

    let connection = page
        .client
        .as_ref()
        .and_then(|client| client.connection.as_ref());
    let chat_id = connection.and_then(|connection| connection.session_id.as_deref());
    for source in &page.sources {
        if source.state != "connecting" || source.errors == 0 {
            continue;
        }
        // The chat's own stream has its own lines below.
        if source.kind == "agent" && chat_id.is_some() && source.label.as_deref() == chat_id {
            continue;
        }
        let kind_key =
            key_of(&DEBUG_SOURCE_KIND_KEYS, source.kind).unwrap_or("debug.page.source.agent");
        add(
            DebugIssueId::Source,
            DebugTone::Warning,
            &[
                Some(t(kind_key, &[])),
                Some(source_display_label(
                    source.kind,
                    source.label.as_deref(),
                    title_of,
                )),
                Some(t("debug.page.source.connecting", &[])),
                Some(t(
                    "debug.page.sourceCounts",
                    &[
                        ("opens", &source.opens.to_string()),
                        ("errors", &source.errors.to_string()),
                    ],
                )),
            ],
        );
    }

    if let Some(connection) = connection {
        let retry_due = connection.retry_due_at.map(|due| {
            t(
                "debug.stream.retryDue",
                &[("time", &format_countdown(due - now, t))],
            )
        });
        // Only while it still matters: a stream that connected again is fine,
        // and so is one closed on purpose after the error (released while
        // hidden, deselected). A retry never stamps a close.
        let last_error = connection.last_error.as_ref();
        let closed_after_error = connection
            .last_close
            .as_ref()
            .zip(last_error)
            .is_some_and(|(close, error)| close.at >= error.at);
        let live_error = last_error
            .filter(|_| connection.state != DebugStreamState::Connected && !closed_after_error);
        if let Some(last_error) = live_error {
            add(
                DebugIssueId::Stream,
                DebugTone::Error,
                &[
                    Some(translate_debug_code(
                        &last_error.reason,
                        &DEBUG_STREAM_ERROR_KEYS,
                        t,
                    )),
                    last_error.message.clone(),
                    Some(format_ago(now - last_error.at, t)),
                    retry_due,
                ],
            );
        } else if connection.state == DebugStreamState::Retrying {
            add(
                DebugIssueId::Stream,
                DebugTone::Warning,
                &[Some(t("debug.stream.state.retrying", &[])), retry_due],
            );
        }
        if let Some(freshness) = stream_freshness(Some(connection), now) {
            let tone = freshness_tone(freshness.age_ms, freshness.stale_after_ms);
            if tone != DebugTone::Dim {
                add(
                    DebugIssueId::StreamSilent,
                    tone,
                    &[Some(format!(
                        "{} {}",
                        t("debug.stream.lastData", &[]),
                        format_ago(freshness.age_ms, t)
                    ))],
                );
            }
        }
    }

    // Cross-checks with the server: only about what the page had before the
    // answer's request left.
    let my_holder = page
        .client
        .as_ref()
        .and_then(|client| client.page_id.as_deref());
    let request_started_at = server
        .received_at
        .map(|received_at| received_at - server.round_trip_ms.unwrap_or(0.0));
    if let (Some(detail), Some(my_holder), Some(connection), Some(request_started_at)) =
        (detail, my_holder, connection, request_started_at)
    {
        let connected_before = connection
            .connected_at
            .is_some_and(|connected_at| connected_at < request_started_at);
        if connection.state == DebugStreamState::Connected
            && connection.session_id.as_deref() == Some(detail.session_id.as_str())
            && connected_before
            && !detail
                .event_streams
                .iter()
                .any(|stream| stream.holder.as_deref() == Some(my_holder))
        {
            add(
                DebugIssueId::NoServerStream,
                DebugTone::Warning,
                &[Some(t("debug.issue.noServerStream", &[]))],
            );
        }
    }
    for stream in detail
        .map(|detail| detail.event_streams.as_slice())
        .unwrap_or(&[])
    {
        if stream.dropped_events > 0 {
            add(
                DebugIssueId::Dropped,
                DebugTone::Warning,
                &[
                    Some(debug_holder_label(stream.holder.as_deref(), my_holder, t)),
                    Some(t(
                        "debug.server.dropped",
                        &[("count", &stream.dropped_events.to_string())],
                    )),
                ],
            );
        }
    }

    if let Some(lease) = page.client.as_ref().map(|client| &client.lease) {
        let last = lease.last.as_ref();
        let in_flight_long = lease
            .in_flight_since
            .filter(|since| now - since >= DEBUG_POLL_MS as f64);
        if let Some(since) = in_flight_long {
            add(
                DebugIssueId::Lease,
                DebugTone::Warning,
                &[
                    Some(t("debug.section.lease", &[])),
                    Some(t(
                        "debug.lease.inFlight",
                        &[("time", &format_debug_duration(now - since, t))],
                    )),
                ],
            );
        } else if let Some(last) = last.filter(|last| last.outcome == "error") {
            add(
                DebugIssueId::Lease,
                DebugTone::Error,
                &[
                    Some(t("debug.section.lease", &[])),
                    Some(t("debug.lease.outcome.error", &[])),
                    last.http_status.map(|status| format!("HTTP {status}")),
                    Some(format_ago(now - last.at, t)),
                ],
            );
        } else if let Some(last) = last.filter(|last| last.outcome == "unanswered") {
            add(
                DebugIssueId::Lease,
                DebugTone::Warning,
                &[
                    Some(t("debug.section.lease", &[])),
                    Some(t("debug.lease.outcome.unanswered", &[])),
                    Some(format_ago(now - last.at, t)),
                ],
            );
        }
    }

    if let Some(wrapper) = detail.and_then(|detail| detail.wrapper.as_ref()) {
        if !wrapper.stale && wrapper.extensions == DebugExtensions::Failed {
            add(
                DebugIssueId::Extensions,
                DebugTone::Error,
                &[
                    Some(t("debug.server.extensions", &[])),
                    Some(t("debug.server.extensions.failed", &[])),
                ],
            );
        }
    }
    for provider in detail
        .and_then(|detail| detail.providers.as_ref())
        .unwrap_or(&Vec::new())
    {
        if provider.active == LivenessActive::Error {
            add(
                DebugIssueId::Provider,
                DebugTone::Error,
                &[
                    Some(provider.name.clone()),
                    Some(t("debug.server.providerError", &[])),
                ],
            );
        }
    }
    for mcp_server in detail
        .and_then(|detail| detail.mcp.as_ref())
        .map(|mcp| mcp.servers.as_slice())
        .unwrap_or(&[])
    {
        if mcp_server.has_error || mcp_server.state == "failed" || mcp_server.state == "conflict" {
            add(
                DebugIssueId::Mcp,
                DebugTone::Error,
                &[
                    Some(format!("MCP {}", mcp_server.name)),
                    Some(translate_debug_code(
                        &mcp_server.state,
                        &MCP_SESSION_STATE_KEYS,
                        t,
                    )),
                ],
            );
        }
    }

    // Array.prototype.sort is stable: each tone keeps the order above.
    issues.sort_by_key(|issue| issue.tone != DebugTone::Error);
    issues
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DebugVerdictKind {
    Reading,
    Hidden,
    Issues,
    Waiting,
    Ok,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DebugVerdict {
    pub kind: DebugVerdictKind,
    pub tone: DebugTone,
    pub count: usize,
}

/// The header's one word: OK, the number of issues, or why there is nothing to
/// judge yet.
pub fn debug_verdict(
    page: Option<&DebugPageReading>,
    server: &DebugServerReading,
    issues: &[DebugIssue],
) -> DebugVerdict {
    let Some(page) = page else {
        return DebugVerdict {
            kind: DebugVerdictKind::Reading,
            tone: DebugTone::Dim,
            count: 0,
        };
    };
    if page
        .visibility
        .as_ref()
        .is_some_and(|visibility| visibility.state == "hidden")
    {
        return DebugVerdict {
            kind: DebugVerdictKind::Hidden,
            tone: DebugTone::Dim,
            count: 0,
        };
    }
    if !issues.is_empty() {
        return DebugVerdict {
            kind: DebugVerdictKind::Issues,
            tone: if issues.iter().any(|issue| issue.tone == DebugTone::Error) {
                DebugTone::Error
            } else {
                DebugTone::Warning
            },
            count: issues.len(),
        };
    }
    if server.received_at.is_none() {
        return DebugVerdict {
            kind: DebugVerdictKind::Waiting,
            tone: DebugTone::Dim,
            count: 0,
        };
    }
    DebugVerdict {
        kind: DebugVerdictKind::Ok,
        tone: DebugTone::Ok,
        count: 0,
    }
}

// ── Sessions on the server ──

/// The part of pi-web `SessionInfo` (lib/types.ts) this file groups by.
#[derive(Clone, Debug)]
pub struct DebugSessionInfo {
    pub id: String,
    /// The session's own name, when it has one (`sessionRowTitle` reads it first).
    pub name: Option<String>,
    pub first_message: String,
    /// Last activity; an unparsable time sorts as the oldest.
    pub modified: String,
    pub cwd: String,
    pub project_root: Option<String>,
    pub project_key: Option<String>,
    /// Only a subagent relation makes a family; forks stay top-level.
    pub parent_session_id: Option<String>,
}

impl DebugSessionInfo {
    fn is_subagent(&self) -> bool {
        self.parent_session_id.is_some()
    }
}

#[derive(Clone, Debug)]
pub struct DebugSessionRow {
    pub id: String,
    /// 1: a subagent under its family's root.
    pub depth: u8,
    pub info: Option<DebugSessionInfo>,
    /// None for a placeholder: a root the server holds nothing for, shown for
    /// its subagents.
    pub summary: Option<DebugSessionSummary>,
    /// The session the panel shows (its card has the details).
    pub current: bool,
    pub placeholder: bool,
}

#[derive(Clone, Debug)]
pub struct DebugSessionGroup {
    pub key: String,
    /// The project's folder name; None for the sessions the session list does
    /// not have.
    pub name: Option<String>,
    pub rows: Vec<DebugSessionRow>,
}

pub const MAX_FAMILY_DEPTH: usize = 32;
pub const UNLISTED_GROUP_KEY: &str = "\u{0}unlisted";

/// Last activity; an unparsable time sorts as the oldest.
fn modified_at(info: &DebugSessionInfo) -> f64 {
    parse_iso_ms(&info.modified).unwrap_or(f64::NEG_INFINITY)
}

/// `Date.parse` of an ISO 8601 time, as epoch milliseconds.
fn parse_iso_ms(text: &str) -> Option<f64> {
    let text = text.trim();
    let bytes = text.as_bytes();
    if bytes.len() < 19 {
        return None;
    }
    let number = |range: std::ops::Range<usize>| -> Option<i64> { text.get(range)?.parse().ok() };
    let year = number(0..4)?;
    let month = number(5..7)?;
    let day = number(8..10)?;
    if bytes[4] != b'-' || bytes[7] != b'-' {
        return None;
    }
    let (hour, minute, second) = if bytes.len() > 10 {
        if !matches!(bytes[10], b'T' | b' ') {
            return None;
        }
        (number(11..13)?, number(14..16)?, number(17..19)?)
    } else {
        (0, 0, 0)
    };
    let millis = if bytes.len() > 20 && bytes[19] == b'.' {
        let digits = bytes[20..]
            .iter()
            .take_while(|byte| byte.is_ascii_digit())
            .count();
        let raw: String = text[20..20 + digits].to_string();
        let padded = format!("{:0<3}", raw);
        padded[..3].parse().unwrap_or(0)
    } else {
        0
    };
    Some(
        days_from_civil(year, month, day) as f64 * 86_400_000.0
            + (hour * 3600 + minute * 60 + second) as f64 * 1000.0
            + millis as f64,
    )
}

/// Howard Hinnant's `days_from_civil`: days since 1970-01-01.
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_index = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_index + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// Newest first, without subtracting infinities (NaN).
fn newest_first(a: f64, b: f64) -> std::cmp::Ordering {
    if a == b {
        std::cmp::Ordering::Equal
    } else if b > a {
        std::cmp::Ordering::Greater
    } else {
        std::cmp::Ordering::Less
    }
}

/// The sessions the server holds something for, grouped like the sidebar: by
/// project, each family under its root (subagents one level in, newest first),
/// the chat's family and its project first, then by the roots' last activity.
/// Sessions the list does not have go last, by short id, unless the chat's own
/// session is one of them. The chat's session gets a row only when the server
/// holds something for it or its family.
pub fn group_debug_sessions(
    summaries: &[DebugSessionSummary],
    by_id: &dyn Fn(&str) -> Option<DebugSessionInfo>,
    current_id: Option<&str>,
) -> Vec<DebugSessionGroup> {
    // Up the subagent parents while the list has them. Parents that loop make
    // no family: each member stands as its own root, so no session gets two
    // rows.
    let root_of = |info: &DebugSessionInfo| -> DebugSessionInfo {
        let mut node = info.clone();
        let mut seen: Vec<String> = vec![info.id.clone()];
        for _ in 0..MAX_FAMILY_DEPTH {
            if !node.is_subagent() {
                break;
            }
            let Some(parent_id) = node.parent_session_id.clone() else {
                break;
            };
            let Some(parent) = by_id(&parent_id) else {
                break;
            };
            if seen.iter().any(|id| id == &parent.id) {
                return info.clone();
            }
            seen.push(parent.id.clone());
            node = parent;
        }
        node
    };

    #[derive(Clone)]
    struct Family {
        root: DebugSessionInfo,
        summary: Option<DebugSessionSummary>,
        subagents: Vec<(DebugSessionInfo, DebugSessionSummary)>,
    }

    let mut families: Vec<Family> = Vec::new();
    let mut unlisted: Vec<DebugSessionSummary> = Vec::new();
    for summary in summaries {
        let Some(info) = by_id(&summary.session_id) else {
            unlisted.push(summary.clone());
            continue;
        };
        let root = root_of(&info);
        let index = match families.iter().position(|family| family.root.id == root.id) {
            Some(index) => index,
            None => {
                families.push(Family {
                    root,
                    summary: None,
                    subagents: Vec::new(),
                });
                families.len() - 1
            }
        };
        if families[index].root.id == info.id {
            families[index].summary = Some(summary.clone());
        } else {
            families[index].subagents.push((info, summary.clone()));
        }
    }

    let current_info = current_id.and_then(by_id);
    let current_root_id = current_info.as_ref().map(|info| root_of(info).id);

    struct Project {
        key: String,
        name: String,
        families: Vec<Family>,
    }
    let mut projects: Vec<Project> = Vec::new();
    for family in &families {
        let key = crate::lib::workspace_memory::workspace_key_of(
            &family.root.cwd,
            family.root.project_root.as_deref(),
            family.root.project_key.as_deref(),
        );
        let index = match projects.iter().position(|project| project.key == key) {
            Some(index) => index,
            None => {
                let name = project_name_of(
                    family
                        .root
                        .project_root
                        .as_deref()
                        .unwrap_or(&family.root.cwd),
                );
                projects.push(Project {
                    key,
                    name,
                    families: Vec::new(),
                });
                projects.len() - 1
            }
        };
        projects[index].families.push(family.clone());
    }
    let newest_in = |project: &Project| -> f64 {
        project
            .families
            .iter()
            .map(|family| modified_at(&family.root))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    let holds_current = |project: &Project| -> bool {
        project
            .families
            .iter()
            .any(|family| Some(family.root.id.clone()) == current_root_id)
    };
    // Stable sort: current project first, then newest.
    projects.sort_by(|a, b| {
        let current = holds_current(b).cmp(&holds_current(a));
        if current != std::cmp::Ordering::Equal {
            return current;
        }
        newest_first(newest_in(a), newest_in(b))
    });

    let mut groups: Vec<DebugSessionGroup> = projects
        .into_iter()
        .map(|project| {
            let mut rows: Vec<DebugSessionRow> = Vec::new();
            // Two stable passes, as the source sorts twice: newest, then the
            // current family first.
            let mut ordered = project.families.clone();
            ordered.sort_by(|a, b| newest_first(modified_at(&a.root), modified_at(&b.root)));
            ordered.sort_by_key(|family| Some(family.root.id.clone()) != current_root_id);
            for family in ordered {
                rows.push(DebugSessionRow {
                    id: family.root.id.clone(),
                    depth: 0,
                    info: Some(family.root.clone()),
                    summary: family.summary.clone(),
                    current: Some(family.root.id.as_str()) == current_id,
                    placeholder: family.summary.is_none(),
                });
                let mut subagents = family.subagents.clone();
                subagents.sort_by(|a, b| newest_first(modified_at(&a.0), modified_at(&b.0)));
                for (info, summary) in subagents {
                    rows.push(DebugSessionRow {
                        id: info.id.clone(),
                        depth: 1,
                        current: Some(info.id.as_str()) == current_id,
                        info: Some(info),
                        summary: Some(summary),
                        placeholder: false,
                    });
                }
            }
            DebugSessionGroup {
                key: project.key,
                name: Some(project.name),
                rows,
            }
        })
        .collect();

    if !unlisted.is_empty() {
        let current_unlisted = current_id.is_some()
            && current_info.is_none()
            && unlisted
                .iter()
                .any(|summary| Some(summary.session_id.as_str()) == current_id);
        // By short id, then the full id: never the server's registry order,
        // which moves a session to the end each time its stream reconnects.
        let mut rows_source = unlisted.clone();
        rows_source.sort_by(|a, b| {
            let current = (Some(b.session_id.as_str()) == current_id)
                .cmp(&(Some(a.session_id.as_str()) == current_id));
            if current != std::cmp::Ordering::Equal {
                return current;
            }
            let short = short_debug_id(&a.session_id).cmp(&short_debug_id(&b.session_id));
            if short != std::cmp::Ordering::Equal {
                return short;
            }
            a.session_id.cmp(&b.session_id)
        });
        let rows: Vec<DebugSessionRow> = rows_source
            .into_iter()
            .map(|summary| DebugSessionRow {
                id: summary.session_id.clone(),
                depth: 0,
                info: None,
                current: Some(summary.session_id.as_str()) == current_id,
                summary: Some(summary),
                placeholder: false,
            })
            .collect();
        let group = DebugSessionGroup {
            key: UNLISTED_GROUP_KEY.to_string(),
            name: None,
            rows,
        };
        if current_unlisted {
            groups.insert(0, group);
        } else {
            groups.push(group);
        }
    }
    groups
}

/// A session row's tooltip: "a1b2c3d4 · alive · running · 2 event streams ·
/// idle check in 8m · started 2×".
pub fn debug_session_title(
    summary: &DebugSessionSummary,
    idle_in_ms: Option<f64>,
    t: Translate,
) -> String {
    let mut parts: Vec<String> = vec![
        if summary.subagent {
            t(
                "debug.overlay.subagentId",
                &[("id", &short_debug_id(&summary.session_id))],
            )
        } else {
            short_debug_id(&summary.session_id)
        },
        t(
            key_of(&DEBUG_SESSION_STATE_KEYS, summary.state.as_str()).unwrap_or("debug.state.none"),
            &[],
        ),
    ];
    if summary.running {
        parts.push(t("debug.overlay.running", &[]));
    }
    if summary.awaiting_input {
        parts.push(t("debug.overlay.awaiting", &[]));
    }
    if summary.event_streams > 0 {
        parts.push(t(
            "debug.overlay.streams",
            &[("count", &summary.event_streams.to_string())],
        ));
    }
    if summary.providers > 0 {
        parts.push(t(
            "debug.overlay.providers",
            &[("count", &summary.providers.to_string())],
        ));
    }
    if let Some(idle_in_ms) = idle_in_ms {
        let key = if summary.forced_by_stop {
            "debug.overlay.closesIn"
        } else {
            "debug.overlay.idle"
        };
        parts.push(t(
            key,
            &[("time", &format_short_debug_duration(idle_in_ms, t))],
        ));
    }
    if summary.starts > 1 {
        parts.push(t(
            "debug.overlay.starts",
            &[("count", &summary.starts.to_string())],
        ));
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The English table, as the panel's `t` would read it.
    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    fn t() -> Translate<'static> {
        &|key, params| en(key, params)
    }

    #[test]
    fn module_matches_source() {
        assert_eq!(MODULE, "components/debug-panel-state.ts");
    }

    #[test]
    fn timings_match_source() {
        assert_eq!(DEBUG_TICK_MS, 1000);
        assert_eq!(DEBUG_POLL_MS, 2000);
        assert_eq!(DEBUG_POLL_TIMEOUT_MS, 5000);
        assert_eq!(HTTP1_CONNECTIONS, 6);
        assert_eq!(DEBUG_SAMPLE_COUNT, 30);
        assert_eq!(MAX_FAMILY_DEPTH, 32);
    }

    #[test]
    fn every_key_map_value_is_a_real_message() {
        let maps: [&[(&str, &str)]; 11] = [
            &DEBUG_STREAM_STATE_KEYS,
            &DEBUG_STREAM_ERROR_KEYS,
            &DEBUG_REATTACH_REASON_KEYS,
            &DEBUG_SOURCE_KIND_KEYS,
            &DEBUG_SOURCE_STATE_KEYS,
            &DEBUG_LEASE_OUTCOME_KEYS,
            &DEBUG_SESSION_STATE_KEYS,
            &DEBUG_EXTENSIONS_KEYS,
            &DEBUG_POLL_FAILURE_KEYS,
            &DEBUG_RUN_STATUS_KEYS,
            &DEBUG_CLOSE_REASON_KEYS,
        ];
        for map in maps {
            for (_, key) in map {
                assert!(
                    crate::lib::lib_i18n_messages_en::message(key).is_some(),
                    "missing message {key}"
                );
            }
        }
        for (_, key) in MCP_SESSION_STATE_KEYS {
            assert!(
                crate::lib::lib_i18n_messages_en::message(key).is_some(),
                "missing {key}"
            );
        }
    }

    #[test]
    fn translate_code_falls_back_to_the_code() {
        assert_eq!(
            translate_debug_code("connected", &DEBUG_STREAM_STATE_KEYS, t()),
            "connected"
        );
        assert_eq!(
            translate_debug_code("brand_new", &DEBUG_STREAM_STATE_KEYS, t()),
            "brand_new"
        );
        assert_eq!(
            translate_debug_code("released", &DEBUG_CLOSE_REASON_KEYS, t()),
            "released while hidden"
        );
    }

    #[test]
    fn durations_match_source() {
        assert_eq!(format_debug_duration(350.0, t()), "350 ms");
        assert_eq!(format_debug_duration(42_000.0, t()), "42s");
        assert_eq!(format_debug_duration(485_000.0, t()), "8m 05s");
        assert_eq!(format_debug_duration(7_380_000.0, t()), "2h 03m");
        assert_eq!(format_debug_duration(273_600_000.0, t()), "3d 4h");
        // A negative or non-finite duration is 0.
        assert_eq!(format_debug_duration(-5.0, t()), "0 ms");
        assert_eq!(format_debug_duration(f64::NAN, t()), "0 ms");
    }

    #[test]
    fn short_durations_match_source() {
        assert_eq!(format_short_debug_duration(42_000.0, t()), "42s");
        assert_eq!(format_short_debug_duration(485_000.0, t()), "8m");
        assert_eq!(format_short_debug_duration(7_380_000.0, t()), "2h");
        assert_eq!(format_short_debug_duration(273_600_000.0, t()), "3d");
        assert_eq!(format_ago(485_000.0, t()), "8m 05s ago");
    }

    #[test]
    fn seconds_round_down_and_countdowns_up() {
        assert_eq!(format_debug_seconds(0.0, t(), Round::Floor), "0s");
        assert_eq!(format_debug_seconds(0.0, t(), Round::Ceil), "0s");
        assert_eq!(format_debug_seconds(1.0, t(), Round::Ceil), "1s");
        assert_eq!(format_debug_seconds(1_999.0, t(), Round::Floor), "1s");
        // Past a minute it reads as a duration.
        assert_eq!(format_debug_seconds(485_000.0, t(), Round::Floor), "8m 05s");
        assert_eq!(format_seconds_countdown(500.0, t()), "in 1s");
        assert_eq!(format_seconds_countdown(0.0, t()), "due");
        assert_eq!(format_countdown(485_000.0, t()), "in 8m 05s");
        assert_eq!(format_countdown(-1.0, t()), "due");
    }

    #[test]
    fn bytes_and_ids_match_source() {
        assert_eq!(format_bytes(512.0), "512 B");
        assert_eq!(format_bytes(1536.0), "1.5 KB");
        assert_eq!(format_bytes(3.5 * 1024.0 * 1024.0), "3.5 MB");
        assert_eq!(short_debug_id("3fa2c1d9a1"), "3fa2c1d9");
        assert_eq!(short_debug_id("short"), "short");
    }

    #[test]
    fn server_clock_counts_from_arrival() {
        let clock = debug_server_clock(1_000_000.0, 5_000.0, 8_000.0);
        assert_eq!(
            clock.remaining(1_001_000.0),
            1_001_000.0 - 1_000_000.0 - 3_000.0
        );
        assert_eq!(clock.age(999_000.0), 1_000_000.0 - 999_000.0 + 3_000.0);
        // A clock that stepped back never makes the reply younger.
        let clock = debug_server_clock(0.0, 5_000.0, 4_000.0);
        assert_eq!(clock.age(0.0), 0.0);
    }

    #[test]
    fn lease_renewal_rounds_up_to_an_interval() {
        assert_eq!(next_lease_renewal_at(None, 15_000.0, 0.0), None);
        assert_eq!(next_lease_renewal_at(Some(0.0), 0.0, 5.0), None);
        assert_eq!(
            next_lease_renewal_at(Some(0.0), 15_000.0, 0.0),
            Some(15_000.0)
        );
        assert_eq!(
            next_lease_renewal_at(Some(0.0), 15_000.0, 15_000.0),
            Some(30_000.0)
        );
        assert_eq!(
            next_lease_renewal_at(Some(1_000.0), 15_000.0, 16_000.0),
            Some(31_000.0)
        );
    }

    #[test]
    fn shape_check_accepts_the_real_answer() {
        let answer = r#"{"now":1,"server":{"startedAt":1,"wrappers":{},"eventStreams":{},"sseTotal":0,"pages":[],"terminals":{}},"sessions":[{"sessionId":"a","state":"alive","eventStreams":0,"nextIdleCheckAt":null}],"session":null}"#;
        assert!(is_debug_snapshot_response(&parse(answer)));
        // A missing `now`, a summary without a state, a bad detail: all refused.
        assert!(!is_debug_snapshot_response(&parse(
            r#"{"server":{"startedAt":1,"wrappers":{},"eventStreams":{},"sseTotal":0,"pages":[],"terminals":{}},"sessions":[],"session":null}"#
        )));
        assert!(!is_debug_snapshot_response(&parse(
            r#"{"now":1,"server":{"startedAt":1,"wrappers":{},"eventStreams":{},"sseTotal":0,"pages":[],"terminals":{}},"sessions":[{"sessionId":"a"}],"session":null}"#
        )));
        assert!(!is_debug_snapshot_response(&parse(
            r#"{"now":1,"server":{"startedAt":1,"wrappers":{},"eventStreams":{},"sseTotal":0,"pages":[],"terminals":{}},"sessions":[],"session":{"sessionId":"a"}}"#
        )));
        assert!(!is_debug_snapshot_response(&JsonValue::Text("no".into())));
    }

    #[test]
    fn snapshot_url_encodes_the_session() {
        assert_eq!(debug_snapshot_url(None), "/api/agent/debug");
        assert_eq!(
            debug_snapshot_url(Some("abc")),
            "/api/agent/debug?session=abc"
        );
        assert_eq!(
            debug_snapshot_url(Some("a/b c")),
            "/api/agent/debug?session=a%2Fb%20c"
        );
    }

    #[test]
    fn poller_keeps_one_request_per_session() {
        let mut poller = DebugPollerState::new();
        // Hidden: nothing asked.
        assert!(poller.poll(false, Some("a"), 0.0).is_none());
        let first = poller.poll(true, Some("a"), 100.0).expect("asked");
        assert_eq!(first.session_id.as_deref(), Some("a"));
        // The same session while in flight: no second request.
        assert!(poller.poll(true, Some("a"), 200.0).is_none());
        assert_eq!(poller.in_flight_since(), Some(100.0));
        // Another session: a new request replaces it.
        let second = poller.poll(true, Some("b"), 300.0).expect("asked");
        assert_eq!(second.session_id.as_deref(), Some("b"));
        assert_eq!(poller.in_flight_since(), Some(300.0));
    }

    #[test]
    fn poller_sync_asks_again_only_on_a_new_session() {
        let mut poller = DebugPollerState::new();
        assert!(poller.sync(true, Some("a"), 0.0).is_some());
        assert!(poller.sync(true, Some("a"), 10.0).is_none());
        assert!(poller.sync(true, Some("b"), 20.0).is_some());
        assert!(poller.sync(true, Some("b"), 30.0).is_none());
        poller.dispose();
        assert!(poller.sync(true, Some("c"), 40.0).is_none());
        assert!(poller.poll(true, Some("c"), 40.0).is_none());
    }

    #[test]
    fn finished_failures_keep_the_same_sessions_reply() {
        let mut poller = DebugPollerState::new();
        let request = poller.poll(true, Some("a"), 0.0).unwrap();
        let reply = DebugSnapshotResponse {
            now: 0.0,
            server: server_global(),
            sessions: Vec::new(),
            session: None,
        };
        let reading = poller
            .finish(
                &request,
                Some("a"),
                PollCompletion::Answered { reply },
                40.0,
            )
            .expect("reported");
        assert_eq!(reading.requests, 1);
        assert_eq!(reading.failures, 0);
        assert_eq!(reading.round_trip_ms, Some(40.0));

        let request = poller.poll(true, Some("a"), 100.0).unwrap();
        let reading = poller
            .finish(
                &request,
                Some("a"),
                PollCompletion::Failed {
                    kind: DebugPollFailureKind::Timeout,
                    status: None,
                },
                5_000.0,
            )
            .expect("reported");
        // Same session: the reply stays, the failure is new.
        assert!(reading.reply.is_some());
        assert_eq!(reading.failures, 1);
        assert_eq!(reading.consecutive_failures, 1);
        assert_eq!(
            reading.failure.as_ref().unwrap().kind,
            DebugPollFailureKind::Timeout
        );

        // Another session: nothing of the old reply survives.
        let request = poller.poll(true, Some("b"), 6_000.0).unwrap();
        let reading = poller
            .finish(
                &request,
                Some("b"),
                PollCompletion::Failed {
                    kind: DebugPollFailureKind::Http,
                    status: Some(500),
                },
                6_100.0,
            )
            .expect("reported");
        assert!(reading.reply.is_none());
        assert_eq!(reading.failure.as_ref().unwrap().status, Some(500));
        assert_eq!(reading.failures, 2);
    }

    #[test]
    fn a_left_session_or_a_dispose_reports_nothing() {
        let mut poller = DebugPollerState::new();
        let request = poller.poll(true, Some("a"), 0.0).unwrap();
        assert!(poller
            .finish(&request, Some("b"), PollCompletion::Discarded, 10.0)
            .is_none());
        let request = poller.poll(true, Some("a"), 20.0).unwrap();
        poller.dispose();
        assert!(poller
            .finish(&request, Some("a"), PollCompletion::Discarded, 30.0)
            .is_none());
        assert_eq!(poller.reading().requests, 0);
    }

    #[test]
    fn holder_labels_and_tones() {
        assert_eq!(debug_holder_tone(None, Some("me")), DebugTone::Dim);
        assert_eq!(debug_holder_tone(Some("me"), Some("me")), DebugTone::Accent);
        assert_eq!(
            debug_holder_tone(Some("them"), Some("me")),
            DebugTone::Muted
        );
        assert_eq!(debug_holder_label(None, Some("me"), t()), "no page id");
        assert_eq!(
            debug_holder_label(Some("3fa2c1d9aa"), Some("3fa2c1d9aa"), t()),
            "this page 3fa2c1d9"
        );
        assert_eq!(
            debug_holder_label(Some("9e8d7c6b00"), Some("3fa2c1d9aa"), t()),
            "other page 9e8d7c6b"
        );
        assert_eq!(
            holder_group_label("SSE", &[Some("me"), Some("them")], Some("me"), t()),
            "SSE: 2 (this page 1, other page 1)"
        );
    }

    #[test]
    fn this_page_first_keeps_the_rest_in_order() {
        let items = vec![
            (Some("them".to_string()), "a"),
            (Some("me".to_string()), "b"),
            (None, "c"),
        ];
        let ordered = this_page_first(
            &items,
            &|item: &(Option<String>, &str)| item.0.clone(),
            Some("me"),
        );
        assert_eq!(
            ordered.iter().map(|item| item.1).collect::<Vec<_>>(),
            vec!["b", "a", "c"]
        );
    }

    #[test]
    fn status_state_prefers_awaiting_then_running() {
        assert_eq!(
            debug_status_state(true, true, DebugSessionState::Alive),
            DebugStatusState::Awaiting
        );
        assert_eq!(
            debug_status_state(false, true, DebugSessionState::Closing),
            DebugStatusState::Running
        );
        assert_eq!(
            debug_status_state(false, false, DebugSessionState::Closing),
            DebugStatusState::Closing
        );
        assert_eq!(
            debug_status_state(false, false, DebugSessionState::None),
            DebugStatusState::None
        );
    }

    #[test]
    fn source_labels_use_titles_short_ids_and_folder_names() {
        let title_of = |id: &str| (id == "known").then(|| "A session".to_string());
        assert_eq!(source_display_label("agent", None, Some(&title_of)), "—");
        assert_eq!(
            source_display_label("agent", Some("known"), Some(&title_of)),
            "A session"
        );
        assert_eq!(
            source_display_label("agent", Some("abcdefghij"), Some(&title_of)),
            "abcdefgh"
        );
        assert_eq!(
            source_display_label("file-watch", Some("/work/app.tsx"), None),
            "app.tsx"
        );
        assert_eq!(
            source_display_label("terminal", Some("/work/"), None),
            "work"
        );
    }

    #[test]
    fn project_name_of_matches_source() {
        assert_eq!(project_name_of("/home/me/project"), "project");
        assert_eq!(project_name_of("/home/me/project/"), "project");
        assert_eq!(project_name_of("C:\\work\\project"), "project");
        // A filesystem root shows as it is.
        assert_eq!(project_name_of("/"), "/");
        assert_eq!(project_name_of("//"), "/");
    }

    #[test]
    fn bar_fraction_clamps() {
        assert_eq!(bar_fraction(1.0, 0.0), None);
        assert_eq!(bar_fraction(1.0, -1.0), None);
        assert_eq!(bar_fraction(3.0, 6.0), Some(0.5));
        assert_eq!(bar_fraction(9.0, 6.0), Some(1.0));
        assert_eq!(bar_fraction(-1.0, 6.0), Some(0.0));
        assert_eq!(bar_fraction(f64::NAN, 6.0), Some(0.0));
    }

    fn connection(state: DebugStreamState) -> DebugEventConnectionSnapshot {
        DebugEventConnectionSnapshot {
            session_id: Some("a".into()),
            state,
            ready_state: None,
            opened_at: None,
            connected_at: None,
            last_seen_at: Some(1_000.0),
            last_heartbeat_at: None,
            events: 0,
            opens: 1,
            retries: 0,
            retry_due_at: None,
            watchdog_armed: true,
            stale_after_ms: Some(30_000.0),
            last_error: None,
            last_close: None,
        }
    }

    #[test]
    fn freshness_only_while_connected_and_armed() {
        assert!(stream_freshness(None, 5_000.0).is_none());
        assert!(stream_freshness(Some(&connection(DebugStreamState::Retrying)), 5_000.0).is_none());
        let mut unarmed = connection(DebugStreamState::Connected);
        unarmed.watchdog_armed = false;
        assert!(stream_freshness(Some(&unarmed), 5_000.0).is_none());
        let mut no_limit = connection(DebugStreamState::Connected);
        no_limit.stale_after_ms = None;
        assert!(stream_freshness(Some(&no_limit), 5_000.0).is_none());
        let freshness =
            stream_freshness(Some(&connection(DebugStreamState::Connected)), 5_000.0).unwrap();
        assert_eq!(freshness.age_ms, 4_000.0);
        assert_eq!(freshness.stale_after_ms, 30_000.0);
        // A clock before the last byte never gives a negative age.
        let freshness =
            stream_freshness(Some(&connection(DebugStreamState::Connected)), 500.0).unwrap();
        assert_eq!(freshness.age_ms, 0.0);
    }

    #[test]
    fn freshness_tone_goes_amber_at_half() {
        assert_eq!(freshness_tone(0.0, 30_000.0), DebugTone::Dim);
        assert_eq!(freshness_tone(14_999.0, 30_000.0), DebugTone::Dim);
        assert_eq!(freshness_tone(15_000.0, 30_000.0), DebugTone::Warning);
        assert_eq!(freshness_tone(30_000.0, 30_000.0), DebugTone::Error);
        assert_eq!(freshness_tone(1.0, 0.0), DebugTone::Dim);
    }

    fn mcp_server(state: &str, has_error: bool, released: bool) -> DebugMcpServer {
        DebugMcpServer {
            name: "server".into(),
            scope: "project".into(),
            state: state.into(),
            has_error,
            released,
        }
    }

    #[test]
    fn mcp_marks_match_source() {
        assert_eq!(
            mcp_server_tone(&mcp_server("failed", false, false)),
            McpServerMark {
                tone: DebugTone::Error,
                filled: true
            }
        );
        assert_eq!(
            mcp_server_tone(&mcp_server("connected", true, false)),
            McpServerMark {
                tone: DebugTone::Error,
                filled: true
            }
        );
        assert_eq!(
            mcp_server_tone(&mcp_server("connected", false, true)),
            McpServerMark {
                tone: DebugTone::Dim,
                filled: false
            }
        );
        assert_eq!(
            mcp_server_tone(&mcp_server("connected", false, false)),
            McpServerMark {
                tone: DebugTone::Ok,
                filled: true
            }
        );
        assert_eq!(
            mcp_server_tone(&mcp_server("connecting", false, false)),
            McpServerMark {
                tone: DebugTone::Warning,
                filled: false
            }
        );
        assert_eq!(
            mcp_server_tone(&mcp_server("needs-auth", false, false)),
            McpServerMark {
                tone: DebugTone::Warning,
                filled: true
            }
        );
        assert_eq!(
            mcp_server_tone(&mcp_server("something-new", false, false)),
            McpServerMark {
                tone: DebugTone::Muted,
                filled: false
            }
        );
    }

    fn source(
        id: usize,
        kind: DebugTrackedEventSourceKind,
        label: Option<&str>,
        state: &'static str,
        created_at: f64,
    ) -> DebugTrackedEventSource {
        DebugTrackedEventSource {
            id,
            kind,
            label: label.map(|label| label.to_string()),
            state,
            created_at,
            opens: 1,
            errors: 0,
            last_open_at: None,
            last_error_at: None,
        }
    }

    #[test]
    fn pool_counts_only_open_sources_against_the_cap() {
        let sources = vec![
            source(1, "agent", Some("a"), "open", 30.0),
            source(2, "file-watch", Some("/w/f.tsx"), "connecting", 10.0),
            source(3, "terminal", None, "open", 20.0),
        ];
        let pool = pool_slots(&sources, Some("http/1.1"), Some("a"));
        assert_eq!(pool.cap, Some(6));
        // Oldest first.
        assert_eq!(
            pool.slots.iter().map(|slot| slot.id).collect::<Vec<_>>(),
            vec![2, 3, 1]
        );
        assert_eq!(pool.mine, 3);
        assert_eq!(pool.overflow, 0);
        assert!(pool.slots[2].chat);
        assert!(!pool.slots[0].chat);
        assert_eq!(debug_pool_kind_count(&pool, "agent"), 1);
        assert_eq!(
            debug_pool_kind_counts(&pool, t()),
            vec!["Agent 1", "File watch 1", "Terminal 1"]
        );
        // Two held of six: dim.
        assert_eq!(pool.tone, DebugTone::Dim);
    }

    #[test]
    fn pool_tone_and_overflow() {
        let many: Vec<DebugTrackedEventSource> = (0..7)
            .map(|id| source(id, "terminal", None, "open", id as f64))
            .collect();
        let pool = pool_slots(&many, Some("http/1.1"), None);
        assert_eq!(pool.slots.len(), 6);
        assert_eq!(pool.overflow, 1);
        assert_eq!(pool.tone, DebugTone::Error);
        let five: Vec<DebugTrackedEventSource> = (0..5)
            .map(|id| source(id, "terminal", None, "open", id as f64))
            .collect();
        assert_eq!(
            pool_slots(&five, Some("http/1.1"), None).tone,
            DebugTone::Warning
        );
        // Another protocol: no cap, no slots limit, dim.
        let pool = pool_slots(&many, Some("h2"), None);
        assert_eq!(pool.cap, None);
        assert_eq!(pool.slots.len(), 7);
        assert_eq!(pool.overflow, 0);
        assert_eq!(pool.tone, DebugTone::Dim);
    }

    #[test]
    fn slot_title_matches_source() {
        let slot = DebugPoolSlot {
            id: 1,
            kind: "file-watch",
            label: Some("/w/app.tsx".into()),
            chat: false,
            connecting: false,
            opens: 1,
            errors: 0,
            created_at: 0.0,
        };
        assert_eq!(
            debug_slot_title(&slot, 252_000.0, t(), None),
            "File watch · app.tsx · open · opened 1× · 0 errors · 4m 12s ago"
        );
    }

    #[test]
    fn agent_stream_count_matches_label() {
        let sources = vec![
            source(1, "agent", Some("a"), "open", 0.0),
            source(2, "agent", Some("a"), "open", 0.0),
            source(3, "terminal", Some("a"), "open", 0.0),
        ];
        assert_eq!(page_agent_stream_count(&sources, "a"), 2);
        assert_eq!(page_agent_stream_count(&sources, "b"), 0);
    }

    #[test]
    fn samples_match_source() {
        let answered = DebugSample {
            ms: 100.0,
            tone: DebugTone::Dim,
            failed: false,
        };
        assert_eq!(answered.ms, 100.0);
        let slow = answered_sample(2_500.0);
        assert_eq!(slow.tone, DebugTone::Warning);
        assert_eq!(answered_sample(2_000.0).tone, DebugTone::Warning);
        assert_eq!(answered_sample(1_999.0).tone, DebugTone::Dim);

        let reading = DebugServerReading {
            failure: Some(DebugPollFailure {
                kind: DebugPollFailureKind::Timeout,
                status: None,
                at: 0.0,
            }),
            ..EMPTY_DEBUG_SERVER_READING
        };
        let sample = debug_poll_sample(&reading).unwrap();
        assert_eq!(sample.ms, 5_000.0);
        assert_eq!(sample.tone, DebugTone::Warning);
        assert!(sample.failed);
        let reading = DebugServerReading {
            failure: Some(DebugPollFailure {
                kind: DebugPollFailureKind::Network,
                status: None,
                at: 0.0,
            }),
            ..EMPTY_DEBUG_SERVER_READING
        };
        assert_eq!(debug_poll_sample(&reading).unwrap().tone, DebugTone::Error);
        assert!(debug_poll_sample(&EMPTY_DEBUG_SERVER_READING).is_none());

        assert!(running_poll_sample(None).is_none());
        let aborted = DebugRunningPollLast {
            at: 0.0,
            duration_ms: 5.0,
            outcome: "aborted",
            http_status: None,
        };
        assert!(running_poll_sample(Some(&aborted)).is_none());
        let error = DebugRunningPollLast {
            outcome: "error",
            duration_ms: 5_000.0,
            ..aborted.clone()
        };
        let sample = running_poll_sample(Some(&error)).unwrap();
        assert_eq!(sample.tone, DebugTone::Error);
        assert!(sample.failed);
        let ok = DebugRunningPollLast {
            outcome: "ok",
            duration_ms: 5.0,
            ..aborted
        };
        assert_eq!(running_poll_sample(Some(&ok)).unwrap().tone, DebugTone::Dim);
    }

    #[test]
    fn samples_are_capped() {
        let sample = DebugSample {
            ms: 1.0,
            tone: DebugTone::Dim,
            failed: false,
        };
        let mut list: Vec<DebugSample> = Vec::new();
        for _ in 0..35 {
            list = push_debug_sample(&list, sample, DEBUG_SAMPLE_COUNT);
        }
        assert_eq!(list.len(), 30);
        // `max` 0: `next.slice(next.length - 0)` is empty, not the last sample.
        assert!(push_debug_sample(&list, sample, 0).is_empty());
    }

    #[test]
    fn spark_heights_and_stats() {
        assert_eq!(spark_height(0.0), 0.08);
        assert_eq!(spark_height(20.0), 0.08);
        assert_eq!(spark_height(5_000.0), 1.0);
        assert_eq!(spark_height(50_000.0), 1.0);
        let answered = |ms: f64| DebugSample {
            ms,
            tone: DebugTone::Dim,
            failed: false,
        };
        let failed = |ms: f64| DebugSample {
            ms,
            tone: DebugTone::Error,
            failed: true,
        };
        assert_eq!(
            spark_stats(&[]),
            SparkStats {
                count: 0,
                median: 0.0,
                max: 0.0
            }
        );
        assert_eq!(
            spark_stats(&[
                answered(10.0),
                failed(5_000.0),
                answered(30.0),
                answered(20.0)
            ]),
            SparkStats {
                count: 3,
                median: 20.0,
                max: 30.0
            }
        );
        assert_eq!(
            spark_stats(&[answered(10.0), answered(40.0)]),
            SparkStats {
                count: 2,
                median: 25.0,
                max: 40.0
            }
        );
    }

    fn server_global() -> DebugServerGlobal {
        DebugServerGlobal {
            started_at: 0.0,
            idle_timeout_ms: 0.0,
            heartbeat_ms: 0.0,
            wrappers: DebugWrapperCounts {
                alive: 0,
                closing: 0,
                starting: 0,
            },
            event_streams: DebugServerEventStreams { total: 0 },
            sse_total: 0,
            pages: Vec::new(),
            file_watches: 0,
            terminals: DebugServerTerminals {
                count: 0,
                listeners: 0,
                detached: 0,
                exited: 0,
                next_cleanup_at: None,
            },
        }
    }

    fn page(at: f64) -> DebugPageReading {
        DebugPageReading {
            at,
            client: None,
            client_failed: false,
            sources: Vec::new(),
            visibility: None,
            protocol: None,
            running_poll: None,
            poll_in_flight_since: None,
        }
    }

    #[test]
    fn issues_put_errors_first_and_keep_the_order_within_a_tone() {
        let mut page = page(10_000.0);
        page.client_failed = true;
        page.sources = (0..6)
            .map(|id| source(id, "terminal", None, "open", id as f64))
            .collect();
        page.protocol = Some("http/1.1".into());
        let server = DebugServerReading {
            failure: Some(DebugPollFailure {
                kind: DebugPollFailureKind::Timeout,
                status: None,
                at: 9_000.0,
            }),
            ..EMPTY_DEBUG_SERVER_READING
        };
        let issues = debug_issues(DebugIssueInput {
            page: &page,
            server: &server,
            detail: None,
            t: t(),
            title_of: None,
        });
        let ids: Vec<DebugIssueId> = issues.iter().map(|issue| issue.id).collect();
        // Errors sort first, each tone keeping the order it was added in: the
        // reader, then the pool; the poll's warning follows them.
        assert_eq!(ids[0], DebugIssueId::Reader);
        assert_eq!(issues[0].tone, DebugTone::Error);
        assert_eq!(issues[1].id, DebugIssueId::Pool);
        assert_eq!(issues[1].tone, DebugTone::Error);
        assert_eq!(issues[2].id, DebugIssueId::Poll);
        assert_eq!(issues[2].tone, DebugTone::Warning);
        // Every error sorts before every warning.
        let first_warning = issues
            .iter()
            .position(|issue| issue.tone != DebugTone::Error)
            .unwrap();
        assert!(issues[first_warning..]
            .iter()
            .all(|issue| issue.tone != DebugTone::Error));
    }

    #[test]
    fn a_slow_poll_is_reported_before_it_times_out() {
        let mut page = page(3_000.0);
        page.poll_in_flight_since = Some(1_000.0);
        let issues = debug_issues(DebugIssueInput {
            page: &page,
            server: &EMPTY_DEBUG_SERVER_READING,
            detail: None,
            t: t(),
            title_of: None,
        });
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].id, DebugIssueId::Poll);
        assert_eq!(issues[0].text, "No answer yet after 2s");
        // Under the poll interval it is not an issue yet.
        page.at = 2_999.0;
        assert!(debug_issues(DebugIssueInput {
            page: &page,
            server: &EMPTY_DEBUG_SERVER_READING,
            detail: None,
            t: t(),
            title_of: None,
        })
        .is_empty());
    }

    #[test]
    fn an_error_after_a_close_is_not_an_issue() {
        let mut page = page(10_000.0);
        let mut connection = connection(DebugStreamState::Retrying);
        connection.last_error = Some(DebugStreamError {
            reason: "error".into(),
            message: Some("socket".into()),
            at: 1_000.0,
        });
        page.client = Some(DebugClientSession {
            page_id: None,
            session_id: Some("a".into()),
            selected_session_id: None,
            mounted: true,
            wants_stream: true,
            connection: Some(connection.clone()),
            released: DebugClientRelease {
                active: false,
                count: 0,
                last_at: None,
            },
            reattached: DebugClientReattach {
                count: 0,
                last_at: None,
                last_reason: None,
            },
            hidden_release_due_at: None,
            hidden_grace_ms: 0.0,
            grace_due_at: None,
            run: DebugClientRun {
                agent_running: false,
                bash_running: false,
                compacting: false,
                dialogs: 0,
            },
            lease: DebugClientLease {
                renew_interval_ms: 0.0,
                renew_started_at: None,
                in_flight_since: None,
                requests: 0,
                unanswered: 0,
                errors: 0,
                last: None,
            },
        });
        let issues = debug_issues(DebugIssueInput {
            page: &page,
            server: &EMPTY_DEBUG_SERVER_READING,
            detail: None,
            t: t(),
            title_of: None,
        });
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].id, DebugIssueId::Stream);
        assert_eq!(issues[0].tone, DebugTone::Error);
        assert_eq!(issues[0].text, "connection error · socket · 9s ago");

        // A close after the error: the error no longer matters, a retry remains.
        let mut closed = page.clone();
        closed
            .client
            .as_mut()
            .unwrap()
            .connection
            .as_mut()
            .unwrap()
            .last_close = Some(DebugStreamClose {
            reason: Some("released".into()),
            at: 2_000.0,
        });
        let issues = debug_issues(DebugIssueInput {
            page: &closed,
            server: &EMPTY_DEBUG_SERVER_READING,
            detail: None,
            t: t(),
            title_of: None,
        });
        assert_eq!(issues.len(), 1);
        assert_eq!(issues[0].id, DebugIssueId::Stream);
        assert_eq!(issues[0].tone, DebugTone::Warning);
        assert_eq!(issues[0].text, "retrying");
    }

    #[test]
    fn verdict_reads_the_page_then_the_answer() {
        let server = DebugServerReading {
            received_at: Some(1.0),
            ..EMPTY_DEBUG_SERVER_READING
        };
        assert_eq!(
            debug_verdict(None, &server, &[]),
            DebugVerdict {
                kind: DebugVerdictKind::Reading,
                tone: DebugTone::Dim,
                count: 0
            }
        );
        let mut hidden = page(0.0);
        hidden.visibility = Some(DebugPageVisibility {
            state: "hidden",
            tracking_since: None,
            last_hidden_at: None,
            last_visible_at: None,
            hidden_count: 1,
        });
        assert_eq!(
            debug_verdict(Some(&hidden), &server, &[]),
            DebugVerdict {
                kind: DebugVerdictKind::Hidden,
                tone: DebugTone::Dim,
                count: 0
            }
        );
        let issue = DebugIssue {
            id: DebugIssueId::Poll,
            tone: DebugTone::Warning,
            text: "x".into(),
        };
        assert_eq!(
            debug_verdict(Some(&page(0.0)), &server, &[issue.clone()]),
            DebugVerdict {
                kind: DebugVerdictKind::Issues,
                tone: DebugTone::Warning,
                count: 1
            }
        );
        let issue = DebugIssue {
            tone: DebugTone::Error,
            ..issue
        };
        assert_eq!(
            debug_verdict(Some(&page(0.0)), &server, &[issue]).tone,
            DebugTone::Error
        );
        assert_eq!(
            debug_verdict(Some(&page(0.0)), &EMPTY_DEBUG_SERVER_READING, &[]),
            DebugVerdict {
                kind: DebugVerdictKind::Waiting,
                tone: DebugTone::Dim,
                count: 0
            }
        );
        assert_eq!(
            debug_verdict(Some(&page(0.0)), &server, &[]),
            DebugVerdict {
                kind: DebugVerdictKind::Ok,
                tone: DebugTone::Ok,
                count: 0
            }
        );
    }

    fn info(id: &str, modified: &str, parent: Option<&str>) -> DebugSessionInfo {
        DebugSessionInfo {
            id: id.into(),
            name: None,
            first_message: String::new(),
            modified: modified.into(),
            cwd: "/work/project".into(),
            project_root: Some("/work/project".into()),
            project_key: Some("project".into()),
            parent_session_id: parent.map(|parent| parent.to_string()),
        }
    }

    fn summary(id: &str) -> DebugSessionSummary {
        DebugSessionSummary {
            session_id: id.into(),
            state: DebugSessionState::Alive,
            running: false,
            awaiting_input: false,
            subagent: false,
            event_streams: 1,
            providers: 0,
            next_idle_check_at: None,
            forced_by_stop: false,
            starts: 1,
        }
    }

    #[test]
    fn sessions_group_by_project_and_family() {
        let sessions = vec![
            info("root", "2024-01-02T00:00:00.000Z", None),
            info("sub-a", "2024-01-02T00:00:05.000Z", Some("root")),
            info("sub-b", "2024-01-02T00:00:09.000Z", Some("root")),
            info("other", "2024-01-01T00:00:00.000Z", None),
        ];
        let by_id = |id: &str| sessions.iter().find(|info| info.id == id).cloned();
        let summaries = vec![
            summary("root"),
            summary("sub-a"),
            summary("sub-b"),
            summary("other"),
        ];
        let groups = group_debug_sessions(&summaries, &by_id, Some("sub-a"));
        assert_eq!(groups.len(), 1);
        let rows: Vec<(&str, u8, bool, bool)> = groups[0]
            .rows
            .iter()
            .map(|row| (row.id.as_str(), row.depth, row.current, row.placeholder))
            .collect();
        // The chat's family first, its subagents newest first.
        assert_eq!(
            rows,
            vec![
                ("root", 0, false, false),
                ("sub-b", 1, false, false),
                ("sub-a", 1, true, false),
                ("other", 0, false, false),
            ]
        );
        assert_eq!(groups[0].name.as_deref(), Some("project"));
    }

    #[test]
    fn a_root_the_server_has_nothing_for_is_a_placeholder() {
        let sessions = vec![info("root", "2024-01-02T00:00:00.000Z", None)];
        let by_id = |id: &str| sessions.iter().find(|info| info.id == id).cloned();
        let groups = group_debug_sessions(&[summary("root")], &by_id, None);
        assert_eq!(groups.len(), 1);
        // No subagent summary: the root itself has one, so no placeholder.
        assert!(!groups[0].rows[0].placeholder);
    }

    #[test]
    fn looping_parents_stand_as_their_own_roots() {
        let sessions = vec![
            info("a", "2024-01-02T00:00:00.000Z", Some("b")),
            info("b", "2024-01-02T00:00:01.000Z", Some("a")),
        ];
        let by_id = |id: &str| sessions.iter().find(|info| info.id == id).cloned();
        let groups = group_debug_sessions(&[summary("a"), summary("b")], &by_id, None);
        let ids: Vec<&str> = groups
            .iter()
            .flat_map(|group| group.rows.iter().map(|row| row.id.as_str()))
            .collect();
        // Neither is a subagent row of the other: both are roots.
        assert_eq!(ids.len(), 2);
        assert!(groups
            .iter()
            .flat_map(|group| group.rows.iter())
            .all(|row| row.depth == 0));
    }

    #[test]
    fn unlisted_sessions_go_last_by_short_id() {
        let sessions = vec![info("known", "2024-01-02T00:00:00.000Z", None)];
        let by_id = |id: &str| sessions.iter().find(|info| info.id == id).cloned();
        let summaries = vec![summary("zzzzzzzz9"), summary("known"), summary("aaaaaaaa1")];
        let groups = group_debug_sessions(&summaries, &by_id, None);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[1].key, UNLISTED_GROUP_KEY);
        assert_eq!(groups[1].name, None);
        assert_eq!(
            groups[1]
                .rows
                .iter()
                .map(|row| row.id.as_str())
                .collect::<Vec<_>>(),
            vec!["aaaaaaaa1", "zzzzzzzz9"]
        );
        // The chat's own unlisted session comes first, group and all.
        let groups = group_debug_sessions(&summaries, &by_id, Some("zzzzzzzz9"));
        assert_eq!(groups[0].key, UNLISTED_GROUP_KEY);
        assert_eq!(groups[0].rows[0].id, "zzzzzzzz9");
        assert!(groups[0].rows[0].current);
    }

    #[test]
    fn session_title_reads_the_summary() {
        let mut summary = summary("a1b2c3d4e5");
        // The helper starts with one event stream, so that line is already there.
        assert_eq!(
            debug_session_title(&summary, None, t()),
            "a1b2c3d4 · alive · 1 event streams"
        );
        summary.running = true;
        summary.awaiting_input = true;
        summary.event_streams = 2;
        summary.providers = 1;
        summary.starts = 2;
        assert_eq!(
            debug_session_title(&summary, Some(485_000.0), t()),
            "a1b2c3d4 · alive · running · awaiting input · 2 event streams · 1 liveness providers · reap countdown 8m · started 2×"
        );
        summary.forced_by_stop = true;
        assert_eq!(
            debug_session_title(&summary, Some(485_000.0), t()),
            "a1b2c3d4 · alive · running · awaiting input · 2 event streams · 1 liveness providers · closes in 8m (after Stop) · started 2×"
        );
        summary.subagent = true;
        // `{id} (subagent)`: the id first, the word after it.
        assert!(debug_session_title(&summary, None, t()).starts_with("a1b2c3d4 (subagent)"));
    }

    // ── Helpers for the tests above ──

    fn parse(json: &str) -> JsonValue {
        parse_json(json).expect("valid test json")
    }

    fn parse_json(json: &str) -> Option<JsonValue> {
        let mut chars = json.chars().peekable();
        let value = parse_value(&mut chars)?;
        skip_ws(&mut chars);
        if chars.peek().is_some() {
            return None;
        }
        Some(value)
    }

    fn skip_ws(chars: &mut std::iter::Peekable<std::str::Chars>) {
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
    }

    fn parse_value(chars: &mut std::iter::Peekable<std::str::Chars>) -> Option<JsonValue> {
        skip_ws(chars);
        match chars.peek()? {
            '{' => {
                chars.next();
                let mut entries = Vec::new();
                loop {
                    skip_ws(chars);
                    if chars.peek() == Some(&'}') {
                        chars.next();
                        return Some(JsonValue::Object(entries));
                    }
                    let JsonValue::Text(key) = parse_value(chars)? else {
                        return None;
                    };
                    skip_ws(chars);
                    if chars.next() != Some(':') {
                        return None;
                    }
                    entries.push((key, parse_value(chars)?));
                    skip_ws(chars);
                    match chars.peek()? {
                        ',' => {
                            chars.next();
                        }
                        '}' => {}
                        _ => return None,
                    }
                }
            }
            '[' => {
                chars.next();
                let mut items = Vec::new();
                loop {
                    skip_ws(chars);
                    if chars.peek() == Some(&']') {
                        chars.next();
                        return Some(JsonValue::Array(items));
                    }
                    items.push(parse_value(chars)?);
                    skip_ws(chars);
                    match chars.peek()? {
                        ',' => {
                            chars.next();
                        }
                        ']' => {}
                        _ => return None,
                    }
                }
            }
            '"' => {
                chars.next();
                let mut text = String::new();
                loop {
                    match chars.next()? {
                        '"' => return Some(JsonValue::Text(text)),
                        '\\' => text.push(chars.next()?),
                        other => text.push(other),
                    }
                }
            }
            't' => {
                for expected in "true".chars() {
                    if chars.next()? != expected {
                        return None;
                    }
                }
                Some(JsonValue::Bool(true))
            }
            'f' => {
                for expected in "false".chars() {
                    if chars.next()? != expected {
                        return None;
                    }
                }
                Some(JsonValue::Bool(false))
            }
            'n' => {
                for expected in "null".chars() {
                    if chars.next()? != expected {
                        return None;
                    }
                }
                Some(JsonValue::Null)
            }
            _ => {
                let mut number = String::new();
                while let Some(c) = chars.peek() {
                    if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
                        number.push(*c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                number.parse().ok().map(JsonValue::Number)
            }
        }
    }
}

#[cfg(test)]
mod debug_panel_state_depth_tests {
    use super::*;

    fn en(key: &str, params: &[(&str, &str)]) -> String {
        let message = crate::lib::lib_i18n_messages_en::message(key).unwrap_or(key);
        crate::lib::lib_i18n_format::interpolate_message(message, params)
    }

    fn t() -> Translate<'static> {
        &|key, params| en(key, params)
    }

    #[test]
    fn line_parts_and_holder_labels() {
        assert_eq!(
            join_parts(&[
                Some("a".into()),
                None,
                Some(String::new()),
                Some("b".into()),
            ]),
            "a · b"
        );
        assert_eq!(join_parts(&[]), "");
        assert_eq!(debug_holder_tone(None, Some("p")), DebugTone::Dim);
        assert_eq!(debug_holder_tone(Some("p"), Some("p")), DebugTone::Accent);
        assert_eq!(debug_holder_tone(Some("q"), Some("p")), DebugTone::Muted);
        assert_eq!(debug_holder_label(None, None, t()), "no page id");
        assert_eq!(debug_holder_label(Some("3fa2c1d9ab"), Some("3fa2c1d9ab"), t()), "this page 3fa2c1d9");
        assert_eq!(debug_holder_label(Some("9e8d7c6b00"), Some("3fa2c1d9ab"), t()), "other page 9e8d7c6b");
        assert_eq!(
            holder_group_label("SSE", &[Some("p"), None, Some("q"), Some("p")], Some("p"), t()),
            "SSE: 4 (this page 2, other page 2)"
        );
    }

    #[test]
    fn this_page_entries_keep_their_relative_order() {
        let items = [
            (1, None),
            (2, Some("q")),
            (3, Some("p")),
            (4, Some("p")),
            (5, Some("r")),
        ];
        let ordered = this_page_first(&items, &|item| item.1.map(str::to_string), Some("p"));
        assert_eq!(
            ordered.iter().map(|item| item.0).collect::<Vec<_>>(),
            vec![3, 4, 1, 2, 5]
        );
        let ordered = this_page_first(&items, &|item| item.1.map(str::to_string), None);
        assert_eq!(ordered.iter().map(|item| item.0).collect::<Vec<_>>(), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn status_keys_and_project_names_follow_the_source() {
        assert_eq!(
            debug_status_state(true, true, DebugSessionState::Alive),
            DebugStatusState::Awaiting
        );
        assert_eq!(
            debug_status_state(false, true, DebugSessionState::Closing),
            DebugStatusState::Running
        );
        assert_eq!(
            debug_status_state(false, false, DebugSessionState::None),
            DebugStatusState::None
        );
        for (state_name, key) in DEBUG_STATUS_KEYS {
            let state = match state_name {
                "running" => DebugStatusState::Running,
                "awaiting" => DebugStatusState::Awaiting,
                "alive" => DebugStatusState::Alive,
                "closing" => DebugStatusState::Closing,
                "none" => DebugStatusState::None,
                _ => DebugStatusState::Starting,
            };
            assert_eq!(debug_status_state_key(state), key);
        }
        assert_eq!(project_name_of("/home/me/project/"), "project");
        assert_eq!(project_name_of("C:\\work\\tree\\"), "tree");
        assert_eq!(project_name_of("/"), "/");
        assert_eq!(project_name_of("solo"), "solo");
    }

    #[test]
    fn source_labels_and_title_lookup() {
        let title = |id: &str| (id == "known").then(|| "My Session".to_string());
        assert_eq!(
            source_display_label("agent", Some("known"), Some(&title)),
            "My Session"
        );
        assert_eq!(
            source_display_label("agent", Some("1234567890abcdef"), Some(&title)),
            "12345678"
        );
        assert_eq!(
            source_display_label("terminal", Some("/tmp/folder"), Some(&title)),
            "folder"
        );
        assert_eq!(source_display_label("agent", None, Some(&title)), "—");
    }

    #[test]
    fn scales_tone_thresholds_and_freshness() {
        assert_eq!(bar_fraction(5.0, 10.0), Some(0.5));
        assert_eq!(bar_fraction(20.0, 10.0), Some(1.0));
        assert_eq!(bar_fraction(-20.0, 10.0), Some(0.0));
        assert_eq!(bar_fraction(1.0, 0.0), None);
        assert_eq!(bar_fraction(1.0, -5.0), None);
        let nan = f64::NAN;
        assert_eq!(bar_fraction(nan, 10.0), Some(0.0));
        assert_eq!(freshness_tone(0.0, 0.0), DebugTone::Dim);
        assert_eq!(freshness_tone(9.0, 20.0), DebugTone::Dim);
        assert_eq!(freshness_tone(10.0, 20.0), DebugTone::Warning);
        assert_eq!(freshness_tone(20.0, 20.0), DebugTone::Error);
        let connection = DebugEventConnectionSnapshot {
            session_id: None,
            state: DebugStreamState::Connected,
            ready_state: None,
            opened_at: None,
            connected_at: None,
            last_seen_at: Some(1_000.0),
            last_heartbeat_at: None,
            events: 0,
            opens: 0,
            retries: 0,
            retry_due_at: None,
            watchdog_armed: true,
            stale_after_ms: Some(30_000.0),
            last_error: None,
            last_close: None,
        };
        let fresh = stream_freshness(Some(&connection), 5_000.0).expect("fresh");
        assert_eq!(fresh.age_ms, 4_000.0);
        assert_eq!(fresh.stale_after_ms, 30_000.0);
        // A clock that stepped back never makes the age negative.
        assert_eq!(stream_freshness(Some(&connection), 500.0).unwrap().age_ms, 0.0);
        let mut disarmed = connection.clone();
        disarmed.watchdog_armed = false;
        assert_eq!(stream_freshness(Some(&disarmed), 5_000.0), None);
        assert_eq!(stream_freshness(None, 5_000.0), None);
    }

    #[test]
    fn session_title_joins_every_flag_in_source_order() {
        let summary = DebugSessionSummary {
            session_id: "1234567890abcdef".into(),
            state: DebugSessionState::Alive,
            running: true,
            awaiting_input: true,
            subagent: true,
            event_streams: 2,
            providers: 3,
            next_idle_check_at: None,
            forced_by_stop: true,
            starts: 2,
        };
        let title = debug_session_title(&summary, Some(65_000.0), t());
        assert_eq!(
            title,
            "12345678 (subagent) · alive · running · awaiting input · 2 event streams · 3 liveness providers · closes in 1m (after Stop) · started 2×"
        );
        let quiet = DebugSessionSummary {
            session_id: "abcdef1234567890".into(),
            state: DebugSessionState::None,
            running: false,
            awaiting_input: false,
            subagent: false,
            event_streams: 0,
            providers: 0,
            next_idle_check_at: None,
            forced_by_stop: false,
            starts: 1,
        };
        assert_eq!(debug_session_title(&quiet, None, t()), "abcdef12 · no wrapper");
    }
}
