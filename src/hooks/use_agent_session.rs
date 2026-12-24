//! Translated from pi-web hooks/useAgentSession.ts, the parts that decide
//! rather than render, function by function:
//! `delay`, `withoutMessage` (by identity, its **last** occurrence; absent is
//! the same list), `countUserMessages` (only `role === "user"` whose
//! `userMessageKey` matches), `normalizeQueuedMessages` (`steering ?? []`,
//! `followUp ?? []`), `readCompactResult` (an object carrying **both**
//! `tokensBefore` and `estimatedTokensAfter` as numbers, else null, and then
//! `{ reason, tokensBefore, estimatedTokensAfter }`), the `AgentPhase` union
//! (`waiting_model`, `running_command`, `running_tools` with `{ id, name,
//! progress? }` per tool, or null), the two settlement waits —
//! `waitForPromptSettlement` (`delay(PROMPT_SETTLE_INITIAL_DELAY_MS)`, then
//! while the agent runs and `Date.now() - startedAt < PROMPT_SETTLE_MAX_MS`:
//! bail when the run id moved, poll `agentStatusUrl(sid)`, and when the answer
//! is ok and `!down.running || !state || (!state.isStreaming &&
//! !state.isPromptRunning)` finish without a stream; otherwise
//! `delay(PROMPT_SETTLE_POLL_MS)`; a fetch throw keeps polling because "SSE
//! remains the primary completion path") and `waitForBashSettlement` (bump
//! `bashRecoveryIdRef` first, then while bash runs, the id is unchanged and
//! the session is still the current one: `delay(BASH_STATE_RECONCILE_MS)`,
//! `agentStatusUrl`, continue while `state.isBashRunning`, then
//! `loadSession(sid)`, re-check both guards, clear `bashRunning` and
//! `pendingBash`) — plus the state the prompts, bash runs, reads, unconfirmed
//! sends, bash-before-prompt holding and the phase kinds carry.
//!
//! TODO(untranslated): `handleAgentEvent` (about 390 lines of stream-event
//! handling: `agent_start`, `message_start`/`message_update`/`message_end`,
//! `bash_start`/`bash_output`/`bash_end`, `extension_ui_request`/`_closed`,
//! `agent_end`/`agent_settled`, `queue_update`, `model_change`, …) — the event
//! shapes and the reducers it drives are `streaming-message.ts`,
//! `agent-events.ts` and the React state this hook owns; only the phase union,
//! the settlement rules and the queue helpers are restated here.
//! TODO(untranslated): `handleSend`, `executeBash`, `handleAbort`, `loadSession`,
//! `loadContext`, `loadTools`, `promoteNewSession`, `ensureNewSession`,
//! `reconcileAgentState`, `readIdleMessages`, `requestSlashCommands` and the
//! notice callbacks — `fetch`, `AbortController`, `setTimeout`, React state
//! and the streaming store; their request shapes and guards belong with the
//! integration of `useSessionEventStream`, `useSessionModels` and
//! `useTranscriptScroll`.
//! TODO(untranslated): `ChatInputHandle`, `AttachedImage`, `useState`/`useRef`/
//! `useCallback`/`useEffect` and the `translate` callbacks — React/DOM; the
//! state machine and every timing constant are below.
//! Integration: `agentStatusUrl`/`sendAgentCommand` (lib/agent-client.ts),
//! `userMessageKey` (lib/message-display.ts), `QueuedMessages`/`AgentPhase`/
//! `CompactResultInfo` types and the `AgentWireEvent` union
//! (lib/agent-events.ts) are other lines' files; the wire events are reduced to
//! the names and fields this module's decisions read.

pub const MODULE: &str = "hooks/useAgentSession.ts";

/// The prompt settlement wait's first delay.
pub const PROMPT_SETTLE_INITIAL_DELAY_MS: u64 = 800;
/// Between settlement polls.
pub const PROMPT_SETTLE_POLL_MS: u64 = 600;
/// The settlement wait's ceiling.
pub const PROMPT_SETTLE_MAX_MS: u64 = 20_000;
/// The agent-state reconcile's cadence.
pub const AGENT_STATE_RECONCILE_MS: u64 = 15_000;
/// The bash-state reconcile's cadence.
pub const BASH_STATE_RECONCILE_MS: u64 = 1_000;

/// The three `AgentPhase` kinds, as the union's discriminate tags.
pub const AGENT_PHASE_WAITING_MODEL: &str = "waiting_model";
pub const AGENT_PHASE_RUNNING_COMMAND: &str = "running_command";
pub const AGENT_PHASE_RUNNING_TOOLS: &str = "running_tools";

/// One tool a `running_tools` phase names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningTool {
    pub id: String,
    pub name: String,
    pub progress: Option<String>,
}

/// `AgentPhase`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentPhase {
    WaitingModel,
    RunningCommand,
    RunningTools(Vec<RunningTool>),
}

/// The queued texts a session state carries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueuedMessages {
    pub steering: Vec<String>,
    pub follow_up: Vec<String>,
}

/// `normalizeQueuedMessages(q)`: both lists default to empty.
pub fn normalize_queued_messages(
    steering: Option<Vec<String>>,
    follow_up: Option<Vec<String>>,
) -> (Vec<String>, Vec<String>) {
    (
        steering.unwrap_or_default(),
        follow_up.unwrap_or_default(),
    )
}

/// `normalizeQueuedMessages` on a wire object.
pub fn normalize_queued_messages_wire(
    wire: Option<(Option<Vec<String>>, Option<Vec<String>>)>,
) -> QueuedMessages {
    match wire {
        None => QueuedMessages::default(),
        Some((steering, follow_up)) => QueuedMessages {
            steering: steering.unwrap_or_default(),
            follow_up: follow_up.unwrap_or_default(),
        },
    }
}

/// `withoutMessage(messages, message)`: remove the **last** occurrence equal to
/// `message`; when nothing matches, the original slice is returned unchanged.
/// Returns the indices kept, so the caller's identity comparison works on
/// index lists the same way it works on arrays.
pub fn without_last_message<T: PartialEq>(messages: &[T], message: &T) -> Vec<usize> {
    let last = messages.iter().rposition(|item| item == message);
    (0..messages.len())
        .filter(|index| Some(*index) != last)
        .collect()
}

/// `withoutMessage` as a value: the kept items.
pub fn without_message<T: Clone + PartialEq>(messages: &[T], message: &T) -> Vec<T> {
    without_last_message(messages, message)
        .into_iter()
        .map(|index| messages[index].clone())
        .collect()
}

/// `countUserMessages(messages, key)`: only `role === "user"` messages whose
/// key matches, counted.
pub fn count_user_messages(messages: &[(String, String)], key: &str) -> usize {
    messages
        .iter()
        .filter(|(role, message_key)| role == "user" && message_key == key)
        .count()
}

/// `readCompactResult`: an object with both numbers; either missing or not a
/// number means null.
#[derive(Debug, Clone, PartialEq)]
pub struct CompactResultInfo {
    pub reason: String,
    pub tokens_before: f64,
    pub estimated_tokens_after: f64,
}

pub fn read_compact_result(
    reason: &str,
    tokens_before: Option<f64>,
    estimated_tokens_after: Option<f64>,
) -> Option<CompactResultInfo> {
    let tokens_before = tokens_before?;
    let estimated_tokens_after = estimated_tokens_after?;
    if !tokens_before.is_finite() || !estimated_tokens_after.is_finite() {
        return None;
    }
    Some(CompactResultInfo {
        reason: reason.to_string(),
        tokens_before,
        estimated_tokens_after,
    })
}

/// `delay(ms)`'s contract: the wait the settlement loops name.
pub fn delay_ms(ms: u64) -> u64 {
    ms
}

/// The settlement answer the prompt wait reads from `agentStatusUrl`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AgentStatusAnswer {
    pub running: bool,
    /// Whether `state` was present.
    pub has_state: bool,
    pub is_streaming: bool,
    pub is_prompt_running: bool,
}

/// The prompt wait's decision on one poll answer: finish (the server says the
/// run is over) or keep polling. A missing `running` field counts as false and
/// a missing state as ending, which is why the source writes `!data.running ||
/// !state || (!state.isStreaming && !state.isPromptRunning)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptSettleDecision {
    Finish,
    Poll,
}

pub fn prompt_settle_decision(answer: &AgentStatusAnswer) -> PromptSettleDecision {
    if !answer.running || !answer.has_state || (!answer.is_streaming && !answer.is_prompt_running) {
        PromptSettleDecision::Finish
    } else {
        PromptSettleDecision::Poll
    }
}

/// `waitForPromptSettlement`'s loop guards: the run id moved (a new prompt
/// took over) ends the wait without finishing, and the max duration ends it.
pub fn prompt_settle_should_continue(
    agent_running: bool,
    elapsed_ms: u64,
    run_id: Option<u64>,
    current_run_id: Option<u64>,
) -> bool {
    if run_id.is_some() && run_id != current_run_id {
        return false;
    }
    agent_running && elapsed_ms < PROMPT_SETTLE_MAX_MS
}

/// The wait's first step: `delay(PROMPT_SETTLE_INITIAL_DELAY_MS)` before the
/// loop starts.
pub fn prompt_settle_initial_delay() -> u64 {
    delay_ms(PROMPT_SETTLE_INITIAL_DELAY_MS)
}

/// The wait's between-poll delay.
pub fn prompt_settle_poll_delay() -> u64 {
    delay_ms(PROMPT_SETTLE_POLL_MS)
}

/// The bash recovery's loop guard: still running, the same recovery id and the
/// same session.
pub fn bash_recovery_should_continue(
    bash_running: bool,
    recovery_id: u64,
    current_recovery_id: u64,
    session_matches: bool,
) -> bool {
    bash_running && recovery_id == current_recovery_id && session_matches
}

/// The bash recovery's decision on one status answer: keep polling while
/// `state.isBashRunning`, else reload the session and clear the flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BashRecoveryDecision {
    Continue,
    ReloadAndClear,
}

pub fn bash_recovery_decision(is_bash_running: bool) -> BashRecoveryDecision {
    if is_bash_running {
        BashRecoveryDecision::Continue
    } else {
        BashRecoveryDecision::ReloadAndClear
    }
}

/// The bash recovery's post-reload guard: the id must still be the same and
/// the session must still be current, otherwise the flags stay untouched.
pub fn bash_recovery_may_clear(
    recovery_id: u64,
    current_recovery_id: u64,
    session_matches: bool,
) -> bool {
    recovery_id == current_recovery_id && session_matches
}

/// A `!` command's pending result held for the run's end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingBash {
    pub command: String,
    pub session_id: Option<String>,
    pub output: String,
    pub exit_code: Option<i32>,
    pub was_aborted: bool,
}

impl PendingBash {
    /// The card's identity: the session it belongs to plus the command.
    pub fn card_key(&self) -> String {
        format!("{}:{}", self.session_id.clone().unwrap_or_default(), self.command)
    }
}

/// The bash-recovery state: the run's id and the flags the source keeps in
/// refs and state together.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct BashRecoveryState {
    pub bash_running: bool,
    pub recovery_id: u64,
    pub pending_bash: Option<PendingBash>,
}

impl BashRecoveryState {
    /// Starting a recovery: `recoveryIdRef.current + 1`.
    pub fn begin(&mut self) -> u64 {
        self.recovery_id += 1;
        self.recovery_id
    }

    /// The loop guard for the current state.
    pub fn should_continue(&self, session_matches: bool) -> bool {
        bash_recovery_should_continue(
            self.bash_running,
            self.recovery_id,
            self.recovery_id,
            session_matches,
        )
    }

    /// The clearing after a reload: only when the id and the session held.
    /// Returns whether the flags were cleared.
    pub fn clear_after_reload(
        &mut self,
        recovery_id: u64,
        session_matches: bool,
    ) -> bool {
        if !bash_recovery_may_clear(recovery_id, self.recovery_id, session_matches) {
            return false;
        }
        self.bash_running = false;
        self.pending_bash = None;
        true
    }
}

/// The prompt-settlement state: the running flag, the run id and the phase.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PromptSettlementState {
    pub agent_running: bool,
    pub prompt_run_id: Option<u64>,
    pub phase: Option<AgentPhase>,
    pub finish_without_stream_called: bool,
}

impl PromptSettlementState {
    /// One poll answer: the decision plus whether the wait may continue at all.
    /// `Finish` records that the finish path ran.
    pub fn poll(
        &mut self,
        elapsed_ms: u64,
        run_id: Option<u64>,
        answer: &AgentStatusAnswer,
    ) -> PromptSettleDecision {
        if !self.agent_running || elapsed_ms >= PROMPT_SETTLE_MAX_MS {
            return PromptSettleDecision::Poll;
        }
        if run_id.is_some() && run_id != self.prompt_run_id {
            return PromptSettleDecision::Poll;
        }
        let decision = prompt_settle_decision(answer);
        if decision == PromptSettleDecision::Finish {
            self.finish_without_stream_called = true;
        }
        decision
    }

    /// Whether the loop continues after `elapsed_ms`.
    pub fn continues(&self, elapsed_ms: u64, run_id: Option<u64>) -> bool {
        prompt_settle_should_continue(self.agent_running, elapsed_ms, run_id, self.prompt_run_id)
    }

    /// A new prompt: the run id is set and the agent is running.
    pub fn start_run(&mut self, run_id: u64) {
        self.prompt_run_id = Some(run_id);
        self.agent_running = true;
        self.phase = Some(AgentPhase::WaitingModel);
    }

    /// A run ends (the stream reported it, or the settlement finished it).
    pub fn end_run(&mut self) {
        self.agent_running = false;
        self.phase = None;
    }
}

/// The `AgentPhase` a stream event puts the run in: `waiting_model` until a
/// command or a tool set is reported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PhaseEvent {
    WaitingModel,
    RunningCommand,
    RunningTools(Vec<RunningTool>),
    Cleared,
}

pub fn phase_after(event: PhaseEvent) -> Option<AgentPhase> {
    match event {
        PhaseEvent::WaitingModel => Some(AgentPhase::WaitingModel),
        PhaseEvent::RunningCommand => Some(AgentPhase::RunningCommand),
        PhaseEvent::RunningTools(tools) => Some(AgentPhase::RunningTools(tools)),
        PhaseEvent::Cleared => None,
    }
}

/// Whether the phase blocks the composer's "running" affordances: any phase
/// does while the run is under way.
pub fn phase_is_running(phase: Option<&AgentPhase>) -> bool {
    phase.is_some()
}

/// What `setPendingHistoryEdit(sessionId, entryId)` does to the stored draft
/// hold: a new target starts holding the draft (`holdStoredDraft`) only when
/// that session does not already hold one; clearing releases it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingHistoryEditAction {
    HoldDraft,
    ReleaseDraft,
    None,
}

/// One session's pending history edit pointer plus whether its draft is held.
/// The source keeps two module-level Maps keyed by session id; this is one
/// session's entry.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PendingHistoryEditState {
    pub entry_id: Option<String>,
    pub draft_held: bool,
}

impl PendingHistoryEditState {
    /// `if (entryId) { pendingHistoryEdits.set(...); if (!holds.has(sid)) hold... }
    /// else { delete; holds.get(sid)?.(); delete; }`. The empty string is
    /// falsy in JavaScript, so it clears the edit like `null`.
    pub fn set(&mut self, entry_id: Option<&str>) -> PendingHistoryEditAction {
        match entry_id {
            Some(id) if !id.is_empty() => {
                self.entry_id = Some(id.to_string());
                if self.draft_held {
                    PendingHistoryEditAction::None
                } else {
                    self.draft_held = true;
                    PendingHistoryEditAction::HoldDraft
                }
            }
            _ => {
                self.entry_id = None;
                if self.draft_held {
                    self.draft_held = false;
                    PendingHistoryEditAction::ReleaseDraft
                } else {
                    PendingHistoryEditAction::None
                }
            }
        }
    }
}

/// `EventStreamGraceCheck` for `checkGraceEnd`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraceEndDecision {
    Keep,
    Poll,
    Close,
}

/// The fields of `{ running?: boolean; state?: AgentStateResponse }` the grace
/// check reads, plus whether the checked session is still current.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct GraceEndStatus {
    pub is_current: bool,
    pub running: bool,
    pub has_state: bool,
    pub is_streaming: bool,
    pub is_prompt_running: bool,
    pub is_compacting: bool,
}

/// `checkGraceEnd`: a non-current session keeps its stream untouched
/// (`"keep"`); a running streaming/prompting state keeps it and is marked
/// active; a running compaction polls; everything else closes.
pub fn grace_end_decision(status: &GraceEndStatus) -> GraceEndDecision {
    if !status.is_current {
        return GraceEndDecision::Keep;
    }
    if status.running
        && status.has_state
        && (status.is_streaming || status.is_prompt_running)
    {
        return GraceEndDecision::Keep;
    }
    if status.running && status.has_state && status.is_compacting {
        return GraceEndDecision::Poll;
    }
    GraceEndDecision::Close
}

/// Whether `checkGraceEnd` sets `sdkAgentActiveRef`/`rpcPromptPendingRef` and
/// marks the agent running: exactly the streaming/prompting branch.
pub fn grace_end_marks_agent_active(status: &GraceEndStatus) -> bool {
    status.is_current
        && status.running
        && status.has_state
        && (status.is_streaming || status.is_prompt_running)
}

/// `agent_settled`: ignored unless this stream had marked the SDK agent active
/// and no RPC prompt is still pending. Returns whether the settle runs.
pub fn agent_settled_should_settle(agent_was_active: bool, rpc_prompt_pending: bool) -> bool {
    agent_was_active && !rpc_prompt_pending
}

/// Streaming `message_start`/`message_update` events are dropped once the run
/// is over (late buffered SSE) and dropped for transcript system messages.
pub fn message_stream_event_applies(agent_running: bool, is_system_message: bool) -> bool {
    agent_running && !is_system_message
}

/// `message_end` in the running branch drops system messages and blank user
/// messages (the `/context` run has its own optimistic bubble, #2222).
pub fn message_end_applies(agent_running: bool, is_system_message: bool, is_blank_user: bool) -> bool {
    agent_running && !is_system_message && !is_blank_user
}

/// `tool_execution_start`: a top-level call is appended to the running-tools
/// phase unless that id is already listed; a non-running-tools phase starts a
/// fresh list. Nested calls are filtered by the caller before this.
pub fn phase_with_tool_started(phase: Option<AgentPhase>, id: &str, name: &str) -> Option<AgentPhase> {
    let mut tools = match phase {
        Some(AgentPhase::RunningTools(tools)) => tools,
        _ => Vec::new(),
    };
    if !tools.iter().any(|tool| tool.id == id) {
        tools.push(RunningTool {
            id: id.to_string(),
            name: name.to_string(),
            progress: None,
        });
    }
    Some(AgentPhase::RunningTools(tools))
}

/// `tool_execution_update`: the existing entry is replaced by `{ id, name:
/// name || existing?.name || "tool", progress: progress ?? existing?.progress }`
/// and moved to the end (`[...filter(id !== id), updated]`).
pub fn phase_with_tool_updated(
    phase: Option<AgentPhase>,
    id: &str,
    name: &str,
    progress: Option<String>,
) -> Option<AgentPhase> {
    let mut tools = match phase {
        Some(AgentPhase::RunningTools(tools)) => tools,
        _ => Vec::new(),
    };
    let existing = tools.iter().find(|tool| tool.id == id).cloned();
    let resolved_name = if !name.is_empty() {
        name.to_string()
    } else {
        existing
            .as_ref()
            .map(|tool| tool.name.clone())
            .unwrap_or_else(|| "tool".to_string())
    };
    let resolved_progress = progress.or_else(|| existing.and_then(|tool| tool.progress));
    tools.retain(|tool| tool.id != id);
    tools.push(RunningTool {
        id: id.to_string(),
        name: resolved_name,
        progress: resolved_progress,
    });
    Some(AgentPhase::RunningTools(tools))
}

/// `tool_execution_end`: only a running-tools phase changes; the ended id is
/// removed and an empty list returns to `waiting_model`.
pub fn phase_with_tool_ended(phase: Option<AgentPhase>, id: &str) -> Option<AgentPhase> {
    match phase {
        Some(AgentPhase::RunningTools(tools)) => {
            let remaining: Vec<RunningTool> =
                tools.into_iter().filter(|tool| tool.id != id).collect();
            if remaining.is_empty() {
                Some(AgentPhase::WaitingModel)
            } else {
                Some(AgentPhase::RunningTools(remaining))
            }
        }
        other => other,
    }
}

/// What `compaction_end` writes to the three compaction/retry states.
#[derive(Debug, Clone, PartialEq)]
pub struct CompactionEndUpdate {
    pub compact_error: Option<String>,
    pub compact_result: Option<CompactResultInfo>,
    pub reload_session: bool,
}

/// `compaction_end`: an error message sets `compactError` and clears the
/// result; otherwise when not aborted, `readCompactResult(event.result,
/// event.reason ?? "auto")` becomes the result and the session reloads.
pub fn compaction_end_update(
    error_message: Option<&str>,
    aborted: bool,
    result_reason: Option<&str>,
    result: Option<CompactResultInfo>,
) -> CompactionEndUpdate {
    if let Some(message) = error_message {
        if !message.is_empty() {
            return CompactionEndUpdate {
                compact_error: Some(message.to_string()),
                compact_result: None,
                reload_session: false,
            };
        }
    }
    if aborted {
        return CompactionEndUpdate {
            compact_error: None,
            compact_result: None,
            reload_session: false,
        };
    }
    let mut result = result;
    if let Some(result) = result.as_mut() {
        if let Some(reason) = result_reason {
            result.reason = reason.to_string();
        } else {
            result.reason = "auto".to_string();
        }
    }
    CompactionEndUpdate {
        compact_error: None,
        compact_result: result,
        reload_session: true,
    }
}

/// `bash_output`: only while a bash run is active and the event carries a
/// string output; the snapshot updates the pending bash only when it has no
/// result yet and names the same command.
pub fn bash_output_applies(
    bash_running: bool,
    has_string_output: bool,
    pending_command: Option<&str>,
    pending_has_result: bool,
    event_command: &str,
) -> bool {
    bash_running
        && has_string_output
        && !pending_has_result
        && pending_command == Some(event_command)
}

/// `session_ended`/`session_replaced`: the event is for this view only when
/// the current session id exists and equals the event's session id (and a
/// replacement also carries a non-empty new session id).
pub fn session_event_matches(
    current_session_id: Option<&str>,
    event_session_id: Option<&str>,
) -> bool {
    matches!((current_session_id, event_session_id), (Some(sid), Some(event)) if !sid.is_empty() && sid == event)
}

/// `prompt_error`: `event.errorMessage || "Command failed"`.
pub fn prompt_error_message(error_message: Option<&str>) -> String {
    match error_message {
        Some(message) if !message.is_empty() => message.to_string(),
        _ => "Command failed".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timing_constants_match_source() {
        assert_eq!(PROMPT_SETTLE_INITIAL_DELAY_MS, 800);
        assert_eq!(PROMPT_SETTLE_POLL_MS, 600);
        assert_eq!(PROMPT_SETTLE_MAX_MS, 20_000);
        assert_eq!(AGENT_STATE_RECONCILE_MS, 15_000);
        assert_eq!(BASH_STATE_RECONCILE_MS, 1_000);
        assert_eq!(prompt_settle_initial_delay(), 800);
        assert_eq!(prompt_settle_poll_delay(), 600);
    }

    #[test]
    fn the_phase_names_match_source() {
        assert_eq!(AGENT_PHASE_WAITING_MODEL, "waiting_model");
        assert_eq!(AGENT_PHASE_RUNNING_COMMAND, "running_command");
        assert_eq!(AGENT_PHASE_RUNNING_TOOLS, "running_tools");
    }

    #[test]
    fn the_helpers_match_source() {
        let tokens = read_compact_result("manual", Some(1000.0), Some(120.0)).unwrap();
        assert_eq!(
            tokens,
            CompactResultInfo {
                reason: "manual".into(),
                tokens_before: 1000.0,
                estimated_tokens_after: 120.0
            }
        );
        assert!(read_compact_result("manual", Some(1000.0), None).is_none());
        assert!(read_compact_result("manual", None, Some(120.0)).is_none());
        assert!(read_compact_result("manual", Some(f64::NAN), Some(1.0)).is_none());
    }
}

#[cfg(test)]
mod use_agent_session_extra_tests {
    use super::*;

    #[test]
    fn queue_rules_match_source() {
        assert_eq!(
            normalize_queued_messages(None, Some(vec!["x".into()])),
            (Vec::<String>::new(), vec!["x".to_string()])
        );
        let wire = normalize_queued_messages_wire(Some((
            Some(vec!["a".into()]),
            Some(vec!["b".into()]),
        )));
        assert_eq!(wire.steering, vec!["a".to_string()]);
        assert_eq!(wire.follow_up, vec!["b".to_string()]);
        assert_eq!(
            normalize_queued_messages_wire(None),
            QueuedMessages::default()
        );
    }

    #[test]
    fn removing_the_last_occurrence_matches_source() {
        let messages = vec!["a", "b", "a", "c"];
        let kept = without_message(&messages, &"a");
        assert_eq!(kept, vec!["a", "b", "c"]);
        // Absent: everything stays.
        assert_eq!(without_message(&messages, &"z"), messages);
        // Only the last index is dropped.
        assert_eq!(
            without_last_message(&messages, &"a"),
            vec![0, 1, 3]
        );
    }

    #[test]
    fn user_messages_are_counted_by_key() {
        let messages = vec![
            ("user".to_string(), "hi".to_string()),
            ("assistant".to_string(), "hi".to_string()),
            ("user".to_string(), "hi".to_string()),
            ("user".to_string(), "other".to_string()),
        ];
        assert_eq!(count_user_messages(&messages, "hi"), 2);
        assert_eq!(count_user_messages(&messages, "none"), 0);
    }

    #[test]
    fn the_settlement_decision_matches_source() {
        // Still streaming and prompt running: keep polling.
        assert_eq!(
            prompt_settle_decision(&AgentStatusAnswer {
                running: true,
                has_state: true,
                is_streaming: true,
                is_prompt_running: true,
            }),
            PromptSettleDecision::Poll
        );
        // Only the prompt running: still polling.
        assert_eq!(
            prompt_settle_decision(&AgentStatusAnswer {
                running: true,
                has_state: true,
                is_streaming: false,
                is_prompt_running: true,
            }),
            PromptSettleDecision::Poll
        );
        // `running` false: finished.
        assert_eq!(
            prompt_settle_decision(&AgentStatusAnswer {
                running: false,
                has_state: true,
                is_streaming: true,
                is_prompt_running: true,
            }),
            PromptSettleDecision::Finish
        );
        // No state at all: finished.
        assert_eq!(
            prompt_settle_decision(&AgentStatusAnswer::default()),
            PromptSettleDecision::Finish
        );
        // Running, state present, neither streaming nor prompting: finished.
        assert_eq!(
            prompt_settle_decision(&AgentStatusAnswer {
                running: true,
                has_state: true,
                is_streaming: false,
                is_prompt_running: false,
            }),
            PromptSettleDecision::Finish
        );
    }

    #[test]
    fn a_new_run_id_ends_the_wait_without_finishing() {
        assert!(!prompt_settle_should_continue(true, 1000, Some(1), Some(2)));
        assert!(prompt_settle_should_continue(true, 1000, Some(2), Some(2)));
        assert!(prompt_settle_should_continue(true, 1000, None, None));
        // Past the ceiling.
        assert!(!prompt_settle_should_continue(
            true,
            PROMPT_SETTLE_MAX_MS,
            None,
            None
        ));
        // Not running at all.
        assert!(!prompt_settle_should_continue(false, 1000, None, None));
    }

    #[test]
    fn a_prompt_run_starts_and_finishes_through_the_state() {
        let mut state = PromptSettlementState::default();
        state.start_run(7);
        assert!(state.agent_running);
        assert_eq!(state.phase, Some(AgentPhase::WaitingModel));
        // An answer that finishes records the finish path.
        let answer = AgentStatusAnswer::default();
        assert_eq!(
            state.poll(1000, Some(7), &answer),
            PromptSettleDecision::Finish
        );
        assert!(state.finish_without_stream_called);
        // A stale run id does not finish this run.
        let mut other = PromptSettlementState::default();
        other.start_run(7);
        let running = AgentStatusAnswer {
            running: true,
            has_state: true,
            is_streaming: true,
            is_prompt_running: true,
        };
        assert_eq!(
            other.poll(1000, Some(8), &running),
            PromptSettleDecision::Poll
        );
        assert!(!other.finish_without_stream_called);
        assert!(other.continues(1000, Some(7)));
        other.end_run();
        assert!(!other.agent_running);
        assert_eq!(other.phase, None);
    }

    #[test]
    fn the_bash_recovery_guards_match_source() {
        assert!(bash_recovery_should_continue(true, 1, 1, true));
        assert!(!bash_recovery_should_continue(false, 1, 1, true));
        assert!(!bash_recovery_should_continue(true, 2, 1, true));
        assert!(!bash_recovery_should_continue(true, 1, 1, false));
        assert_eq!(
            bash_recovery_decision(true),
            BashRecoveryDecision::Continue
        );
        assert_eq!(
            bash_recovery_decision(false),
            BashRecoveryDecision::ReloadAndClear
        );
        assert!(bash_recovery_may_clear(1, 1, true));
        assert!(!bash_recovery_may_clear(1, 2, true));
        assert!(!bash_recovery_may_clear(1, 1, false));
    }

    #[test]
    fn a_recovery_clears_only_when_the_guards_hold() {
        let mut state = BashRecoveryState {
            bash_running: true,
            pending_bash: Some(PendingBash {
                command: "ls".into(),
                session_id: Some("s1".into()),
                output: String::new(),
                exit_code: None,
                was_aborted: false,
            }),
            ..Default::default()
        };
        let id = state.begin();
        assert_eq!(id, 1);
        assert!(state.should_continue(true));
        // The session changed while reloading: no clearing.
        assert!(!state.clear_after_reload(id, false));
        assert!(state.bash_running);
        assert!(state.pending_bash.is_some());
        // A newer recovery started: no clearing either.
        let newer = state.begin();
        assert!(!state.clear_after_reload(id, true));
        assert!(state.clear_after_reload(newer, true));
        assert!(!state.bash_running);
        assert!(state.pending_bash.is_none());
    }

    #[test]
    fn the_pending_bash_card_key_matches_source() {
        let pending = PendingBash {
            command: "ls -la".into(),
            session_id: Some("s1".into()),
            output: String::new(),
            exit_code: None,
            was_aborted: false,
        };
        assert_eq!(pending.card_key(), "s1:ls -la");
        let unsaved = PendingBash {
            session_id: None,
            ..pending
        };
        assert_eq!(unsaved.card_key(), ":ls -la");
    }

    #[test]
    fn phases_map_to_the_union() {
        assert_eq!(phase_after(PhaseEvent::Cleared), None);
        assert_eq!(
            phase_after(PhaseEvent::RunningTools(vec![RunningTool {
                id: "t1".into(),
                name: "bash".into(),
                progress: Some("50%".into())
            }])),
            Some(AgentPhase::RunningTools(vec![RunningTool {
                id: "t1".into(),
                name: "bash".into(),
                progress: Some("50%".into())
            }]))
        );
        assert!(phase_is_running(Some(&AgentPhase::RunningCommand)));
        assert!(!phase_is_running(None));
    }
}

#[cfg(test)]
mod use_agent_session_depth_tests {
    use super::*;

    #[test]
    fn pending_history_edit_holds_and_releases_once() {
        let mut state = PendingHistoryEditState::default();
        assert_eq!(state.set(Some("entry-1")), PendingHistoryEditAction::HoldDraft);
        assert_eq!(state.entry_id.as_deref(), Some("entry-1"));
        assert!(state.draft_held);
        // Replacing the target keeps the existing hold.
        assert_eq!(state.set(Some("entry-2")), PendingHistoryEditAction::None);
        assert_eq!(state.entry_id.as_deref(), Some("entry-2"));
        assert_eq!(state.set(None), PendingHistoryEditAction::ReleaseDraft);
        assert!(!state.draft_held);
        assert_eq!(state.entry_id, None);
        // Already clear: nothing to release.
        assert_eq!(state.set(None), PendingHistoryEditAction::None);
        // Empty string is falsy in the source condition.
        assert_eq!(state.set(Some("entry-3")), PendingHistoryEditAction::HoldDraft);
        assert_eq!(state.set(Some("")), PendingHistoryEditAction::ReleaseDraft);
    }

    #[test]
    fn grace_end_follows_running_stream_compaction_and_currentness() {
        let streaming = GraceEndStatus {
            is_current: true,
            running: true,
            has_state: true,
            is_streaming: true,
            is_prompt_running: false,
            is_compacting: false,
        };
        assert_eq!(grace_end_decision(&streaming), GraceEndDecision::Keep);
        assert!(grace_end_marks_agent_active(&streaming));
        let prompting = GraceEndStatus {
            is_streaming: false,
            is_prompt_running: true,
            ..streaming
        };
        assert_eq!(grace_end_decision(&prompting), GraceEndDecision::Keep);
        let compacting = GraceEndStatus {
            is_streaming: false,
            is_prompt_running: false,
            is_compacting: true,
            ..streaming
        };
        assert_eq!(grace_end_decision(&compacting), GraceEndDecision::Poll);
        assert!(!grace_end_marks_agent_active(&compacting));
        let idle = GraceEndStatus {
            running: false,
            ..streaming
        };
        assert_eq!(grace_end_decision(&idle), GraceEndDecision::Close);
        // A stale session keeps the stream untouched even when idle.
        let stale = GraceEndStatus {
            is_current: false,
            ..idle
        };
        assert_eq!(grace_end_decision(&stale), GraceEndDecision::Keep);
        // Running without state closes (the `state &&` guard).
        let no_state = GraceEndStatus {
            has_state: false,
            ..streaming
        };
        assert_eq!(grace_end_decision(&no_state), GraceEndDecision::Close);
        // Running with state but neither streaming, prompting nor compacting closes.
        let quiet = GraceEndStatus {
            is_streaming: false,
            is_prompt_running: false,
            ..streaming
        };
        assert_eq!(grace_end_decision(&quiet), GraceEndDecision::Close);
    }

    #[test]
    fn event_guards_match_source() {
        assert!(session_event_matches(Some("s1"), Some("s1")));
        assert!(!session_event_matches(Some("s1"), Some("s2")));
        assert!(!session_event_matches(None, Some("s1")));
        assert!(!session_event_matches(Some(""), Some("")));
        assert!(agent_settled_should_settle(true, false));
        assert!(!agent_settled_should_settle(false, false));
        assert!(!agent_settled_should_settle(true, true));
        assert!(message_stream_event_applies(true, false));
        assert!(!message_stream_event_applies(false, false));
        assert!(!message_stream_event_applies(true, true));
        assert!(message_end_applies(true, false, false));
        assert!(!message_end_applies(true, true, false));
        assert!(!message_end_applies(true, false, true));
        assert_eq!(prompt_error_message(None), "Command failed");
        assert_eq!(prompt_error_message(Some("")), "Command failed");
        assert_eq!(prompt_error_message(Some("boom")), "boom");
    }

    #[test]
    fn tool_phase_updates_match_source() {
        let phase = phase_with_tool_started(None, "t1", "bash");
        assert_eq!(
            phase,
            Some(AgentPhase::RunningTools(vec![RunningTool {
                id: "t1".into(),
                name: "bash".into(),
                progress: None
            }]))
        );
        // Duplicate start does not add another entry.
        let phase = phase_with_tool_started(phase, "t1", "bash");
        assert_eq!(phase.as_ref().unwrap(), &AgentPhase::RunningTools(vec![RunningTool {
            id: "t1".into(),
            name: "bash".into(),
            progress: None
        }]));
        // Update without a name keeps the existing name; progress fills in.
        let phase = phase_with_tool_updated(phase, "t1", "", Some("50%".into()));
        assert_eq!(phase.as_ref().unwrap(), &AgentPhase::RunningTools(vec![RunningTool {
            id: "t1".into(),
            name: "bash".into(),
            progress: Some("50%".into())
        }]));
        // Unknown id uses "tool".
        let phase = phase_with_tool_updated(phase, "t2", "", None);
        assert_eq!(phase.as_ref().unwrap(), &AgentPhase::RunningTools(vec![
            RunningTool { id: "t1".into(), name: "bash".into(), progress: Some("50%".into()) },
            RunningTool { id: "t2".into(), name: "tool".into(), progress: None },
        ]));
        // Ending one leaves the other, ending the last returns waiting_model.
        let phase = phase_with_tool_ended(phase, "t1");
        assert_eq!(phase.as_ref().unwrap(), &AgentPhase::RunningTools(vec![RunningTool {
            id: "t2".into(),
            name: "tool".into(),
            progress: None
        }]));
        let phase = phase_with_tool_ended(phase, "t2");
        assert_eq!(phase, Some(AgentPhase::WaitingModel));
        // Non-running phase is left untouched.
        assert_eq!(phase_with_tool_ended(None, "t2"), None);
    }

    #[test]
    fn compaction_end_and_bash_output_match_source() {
        let ok = compaction_end_update(None, false, None, Some(CompactResultInfo {
            reason: "manual".into(),
            tokens_before: 10.0,
            estimated_tokens_after: 2.0,
        }));
        assert_eq!(ok.compact_error, None);
        assert_eq!(ok.compact_result.unwrap().reason, "auto");
        assert!(ok.reload_session);
        let failed = compaction_end_update(Some("boom"), false, None, None);
        assert_eq!(failed.compact_error.as_deref(), Some("boom"));
        assert!(failed.compact_result.is_none());
        assert!(!failed.reload_session);
        let aborted = compaction_end_update(None, true, None, Some(CompactResultInfo {
            reason: "manual".into(),
            tokens_before: 1.0,
            estimated_tokens_after: 1.0,
        }));
        assert!(aborted.compact_result.is_none());
        assert!(!aborted.reload_session);
        assert!(bash_output_applies(true, true, Some("ls"), false, "ls"));
        assert!(!bash_output_applies(false, true, Some("ls"), false, "ls"));
        assert!(!bash_output_applies(true, false, Some("ls"), false, "ls"));
        assert!(!bash_output_applies(true, true, Some("ls"), true, "ls"));
        assert!(!bash_output_applies(true, true, Some("ls"), false, "pwd"));
    }
}
