//! Translated from pi-web lib/debug-types.ts.
//!
//! Client-safe shapes of the debug panel: states, counts and times only; never
//! a prompt, a message, a path inside a session or a config value.

// ── Server: GET /api/agent/debug?session=<id> ────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub struct DebugWrapperRun {
    pub running: bool,
    pub streaming: bool,
    pub prompt_running: bool,
    pub pending_prompts: u32,
    pub bash_running: bool,
    pub compacting: bool,
    pub retrying: bool,
    pub queued_messages: u32,
    pub waiting_for_mcp: bool,
    pub running_tools: u32,
    pub mutating_commands: u32,
    pub replacement: Option<ReplacementKind>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReplacementKind {
    Fork,
    Clone,
    New,
}

impl ReplacementKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Fork => "fork",
            Self::Clone => "clone",
            Self::New => "new",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugWrapperIdle {
    pub timeout_ms: u64,
    pub next_check_at: Option<u64>,
    pub last_reset_at: Option<u64>,
    pub forced_by_stop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapperState {
    Alive,
    Closing,
}

impl WrapperState {
    pub fn id(self) -> &'static str {
        match self {
            Self::Alive => "alive",
            Self::Closing => "closing",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionsState {
    Binding,
    Bound,
    Failed,
    None,
}

impl ExtensionsState {
    pub fn id(self) -> &'static str {
        match self {
            Self::Binding => "binding",
            Self::Bound => "bound",
            Self::Failed => "failed",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugEventRef {
    pub type_name: String,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugWrapperSnapshot {
    pub session_id: String,
    pub state: WrapperState,
    pub stale: bool,
    pub subagent: bool,
    pub chat_only: bool,
    pub created_at: Option<u64>,
    pub started_at: Option<u64>,
    pub closing_at: Option<u64>,
    pub extensions: ExtensionsState,
    pub run: DebugWrapperRun,
    pub idle: DebugWrapperIdle,
    pub awaiting_input: bool,
    pub pending_ui_requests: u32,
    pub custom_uis: u32,
    pub event_listeners: u32,
    pub last_event: Option<DebugEventRef>,
    pub last_command: Option<DebugEventRef>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugSessionLifecycle {
    pub starts: u32,
    pub first_started_at: u64,
    pub last_started_at: u64,
    pub last_closed_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LivenessActive {
    Active(bool),
    /// `isActive()` threw or returned a non-boolean.
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugLivenessProvider {
    pub name: String,
    pub active: LivenessActive,
    pub by_file: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugEventStream {
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub opened_at: u64,
    pub connected_at: Option<u64>,
    pub last_write_at: Option<u64>,
    pub dropped_events: u64,
    pub queued_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugServerPage {
    pub holder: Option<String>,
    pub address: Option<String>,
    pub client: Option<String>,
    pub agent: u32,
    pub terminal: u32,
    pub file_watch: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugSubagentRun {
    pub session_id: String,
    pub parent_session_id: String,
    pub status: String,
    pub profile: Option<String>,
    pub background: bool,
    pub resumed: bool,
    pub dispatched_at: Option<u64>,
    pub abort_requested: bool,
    pub mcp_waiting: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugParentNotification {
    pub session_id: String,
    pub parent_session_id: String,
    pub since: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugMcpServer {
    pub name: String,
    pub scope: String,
    pub state: String,
    pub has_error: bool,
    pub released: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugMcpHost {
    pub active: bool,
    pub disposed: bool,
    pub run_active: bool,
    pub idle_ms: u64,
    pub idle_release_at: Option<u64>,
    pub servers: Vec<DebugMcpServer>,
    pub problems: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugSessionDetail {
    pub session_id: String,
    pub wrapper: Option<DebugWrapperSnapshot>,
    pub lifecycle: Option<DebugSessionLifecycle>,
    pub starting: bool,
    /// Null: the registry predates this server code and cannot list.
    pub providers: Option<Vec<DebugLivenessProvider>>,
    pub event_streams: Vec<DebugEventStream>,
    pub subagents: DebugSubagentsDetail,
    pub mcp: Option<DebugMcpHost>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugSubagentsDetail {
    pub active: bool,
    pub runs: Vec<DebugSubagentRun>,
    pub notifications: Vec<DebugParentNotification>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugSessionState {
    Alive,
    Closing,
    None,
}

impl DebugSessionState {
    pub fn id(self) -> &'static str {
        match self {
            Self::Alive => "alive",
            Self::Closing => "closing",
            Self::None => "none",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugSessionSummary {
    pub session_id: String,
    pub state: DebugSessionState,
    pub running: bool,
    pub awaiting_input: bool,
    pub subagent: bool,
    pub event_streams: u32,
    pub providers: u32,
    pub next_idle_check_at: Option<u64>,
    pub forced_by_stop: bool,
    pub starts: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugWrapperCounts {
    pub alive: u32,
    pub closing: u32,
    pub starting: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugEventStreamTotals {
    pub total: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct DebugTerminalStats {
    pub count: u32,
    pub listeners: u32,
    pub detached: u32,
    pub exited: u32,
    pub next_cleanup_at: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugServerGlobal {
    pub started_at: u64,
    pub idle_timeout_ms: u64,
    pub heartbeat_ms: u64,
    pub wrappers: DebugWrapperCounts,
    pub event_streams: DebugEventStreamTotals,
    pub sse_total: u32,
    pub pages: Vec<DebugServerPage>,
    pub file_watches: u32,
    pub terminals: DebugTerminalStats,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugSnapshotResponse {
    pub now: u64,
    pub server: DebugServerGlobal,
    pub sessions: Vec<DebugSessionSummary>,
    pub session: Option<DebugSessionDetail>,
}

// ── Browser: the page and its selected session ───────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugEventStreamState {
    Idle,
    Connecting,
    Connected,
    Retrying,
}

impl DebugEventStreamState {
    pub fn id(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Connecting => "connecting",
            Self::Connected => "connected",
            Self::Retrying => "retrying",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugStreamCloseReason {
    Released,
    GraceEnd,
    SendFailed,
    SetTools,
    Rebuilt,
    Deselected,
    Stuck,
    Replaced,
}

impl DebugStreamCloseReason {
    pub fn id(self) -> &'static str {
        match self {
            Self::Released => "released",
            Self::GraceEnd => "grace_end",
            Self::SendFailed => "send_failed",
            Self::SetTools => "set_tools",
            Self::Rebuilt => "rebuilt",
            Self::Deselected => "deselected",
            Self::Stuck => "stuck",
            Self::Replaced => "replaced",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugErrorReason {
    ReadyTimeout,
    StartupError,
    Error,
    Stale,
}

impl DebugErrorReason {
    pub fn id(self) -> &'static str {
        match self {
            Self::ReadyTimeout => "ready_timeout",
            Self::StartupError => "startup_error",
            Self::Error => "error",
            Self::Stale => "stale",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugLastError {
    pub reason: DebugErrorReason,
    pub message: Option<String>,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugLastClose {
    pub reason: Option<DebugStreamCloseReason>,
    pub at: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugEventConnectionSnapshot {
    pub session_id: Option<String>,
    pub state: DebugEventStreamState,
    pub ready_state: Option<u8>,
    pub opened_at: Option<u64>,
    pub connected_at: Option<u64>,
    pub last_seen_at: Option<u64>,
    pub last_heartbeat_at: Option<u64>,
    pub events: u64,
    pub opens: u64,
    pub retries: u64,
    pub retry_due_at: Option<u64>,
    pub watchdog_armed: bool,
    pub stale_after_ms: Option<u64>,
    pub last_error: Option<DebugLastError>,
    pub last_close: Option<DebugLastClose>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugLeaseReplySummary {
    pub running: bool,
    pub awaiting_input: bool,
    pub subagents_active: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugLeaseOutcome {
    Reply,
    Unanswered,
    Error,
}

impl DebugLeaseOutcome {
    pub fn id(self) -> &'static str {
        match self {
            Self::Reply => "reply",
            Self::Unanswered => "unanswered",
            Self::Error => "error",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugLeaseLast {
    pub at: u64,
    pub duration_ms: u64,
    pub outcome: DebugLeaseOutcome,
    pub http_status: Option<u16>,
    pub reply: Option<DebugLeaseReplySummary>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugClientLease {
    pub renew_interval_ms: u64,
    pub renew_started_at: Option<u64>,
    pub in_flight_since: Option<u64>,
    pub requests: u64,
    pub unanswered: u64,
    pub errors: u64,
    pub last: Option<DebugLeaseLast>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugReleasedState {
    pub active: bool,
    pub count: u64,
    pub last_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugReattachReason {
    Visible,
    Activity,
}

impl DebugReattachReason {
    pub fn id(self) -> &'static str {
        match self {
            Self::Visible => "visible",
            Self::Activity => "activity",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugReattachedState {
    pub count: u64,
    pub last_at: Option<u64>,
    pub last_reason: Option<DebugReattachReason>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugClientRun {
    pub agent_running: bool,
    pub bash_running: bool,
    pub compacting: bool,
    pub dialogs: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DebugClientSession {
    pub page_id: Option<String>,
    pub session_id: Option<String>,
    pub selected_session_id: Option<String>,
    pub mounted: bool,
    pub wants_stream: bool,
    pub connection: Option<DebugEventConnectionSnapshot>,
    pub released: DebugReleasedState,
    pub reattached: DebugReattachedState,
    pub hidden_release_due_at: Option<u64>,
    pub hidden_grace_ms: u64,
    pub grace_due_at: Option<u64>,
    pub run: DebugClientRun,
    pub lease: DebugClientLease,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugTrackedEventSourceKind {
    Agent,
    FileWatch,
    Terminal,
}

impl DebugTrackedEventSourceKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::FileWatch => "file-watch",
            Self::Terminal => "terminal",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugTrackedSourceState {
    Connecting,
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugTrackedEventSource {
    pub id: u64,
    pub kind: DebugTrackedEventSourceKind,
    pub label: Option<String>,
    pub state: DebugTrackedSourceState,
    pub created_at: u64,
    pub opens: u64,
    pub errors: u64,
    pub last_open_at: Option<u64>,
    pub last_error_at: Option<u64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugVisibilityState {
    Visible,
    Hidden,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugPageVisibility {
    pub state: DebugVisibilityState,
    pub tracking_since: Option<u64>,
    pub last_hidden_at: Option<u64>,
    pub last_visible_at: Option<u64>,
    pub hidden_count: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugPollOutcome {
    Ok,
    Error,
    Aborted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugRunningPollLast {
    pub at: u64,
    pub duration_ms: u64,
    pub outcome: DebugPollOutcome,
    pub http_status: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugRunningPoll {
    pub count: u64,
    pub failures: u64,
    pub last: Option<DebugRunningPollLast>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn string_ids_match_the_source_unions() {
        assert_eq!(ReplacementKind::Fork.id(), "fork");
        assert_eq!(WrapperState::Closing.id(), "closing");
        assert_eq!(ExtensionsState::Binding.id(), "binding");
        assert_eq!(DebugSessionState::None.id(), "none");
        assert_eq!(DebugEventStreamState::Retrying.id(), "retrying");
        assert_eq!(DebugStreamCloseReason::GraceEnd.id(), "grace_end");
        assert_eq!(DebugStreamCloseReason::SetTools.id(), "set_tools");
        assert_eq!(DebugErrorReason::ReadyTimeout.id(), "ready_timeout");
        assert_eq!(DebugLeaseOutcome::Unanswered.id(), "unanswered");
        assert_eq!(DebugReattachReason::Activity.id(), "activity");
        assert_eq!(DebugTrackedEventSourceKind::FileWatch.id(), "file-watch");
    }

    #[test]
    fn wrapper_snapshot_carries_only_named_fields() {
        let snapshot = DebugWrapperSnapshot {
            session_id: "s".into(),
            state: WrapperState::Alive,
            stale: false,
            subagent: false,
            chat_only: true,
            created_at: Some(1),
            started_at: Some(2),
            closing_at: None,
            extensions: ExtensionsState::Bound,
            run: DebugWrapperRun {
                running: true,
                streaming: false,
                prompt_running: true,
                pending_prompts: 0,
                bash_running: false,
                compacting: false,
                retrying: false,
                queued_messages: 0,
                waiting_for_mcp: false,
                running_tools: 1,
                mutating_commands: 0,
                replacement: None,
            },
            idle: DebugWrapperIdle { timeout_ms: 0, next_check_at: None, last_reset_at: None, forced_by_stop: false },
            awaiting_input: false,
            pending_ui_requests: 0,
            custom_uis: 0,
            event_listeners: 1,
            last_event: Some(DebugEventRef { type_name: "message".into(), at: 3 }),
            last_command: None,
        };
        assert_eq!(snapshot.state.id(), "alive");
        assert_eq!(snapshot.run.running_tools, 1);
        assert!(snapshot.last_event.is_some());
    }

    #[test]
    fn liveness_error_is_distinct_from_false() {
        assert_ne!(LivenessActive::Error, LivenessActive::Active(false));
        assert_eq!(LivenessActive::Active(true), LivenessActive::Active(true));
    }

    #[test]
    fn terminal_stats_can_report_no_cleanup() {
        let stats = DebugTerminalStats {
            count: 0,
            listeners: 0,
            detached: 0,
            exited: 0,
            next_cleanup_at: None,
        };
        assert!(stats.next_cleanup_at.is_none());
    }
}
