//! Translated from pi-web lib/rpc-manager.ts, function by function — the
//! session registry and the request-level decisions; `startRpcSession`'s SDK
//! construction is marked TODO below.
//! Re-exports: the source re-exports `AgentSessionWrapper`,
//! `MCP_WAIT_STOPPED_MESSAGE`, `SESSION_IDLE_TIMEOUT_MS`,
//! `resolveActiveToolNames`, `resolveSessionIdleTimeoutMs`,
//! `resolveSessionShutdownDeadlineMs` (lib/agent-session-wrapper.ts) and the
//! types `AgentEvent`/`RpcSessionStartOptions`.
//! `getRegistry` — the global map; its exit handler destroys every wrapper,
//! its SIGINT/SIGTERM handler shuts them all down (Node cannot await work from
//! an exit handler, so direct destruction is the last best effort);
//! `registerRpcWrapper(wrapper)` — cache the session file path and invalidate
//! the manager cache when there is one; `onDestroy` removes the wrapper only
//! when the registry still holds it (a closing wrapper reports itself dead
//! while extensions shut down, so a replacement may already be registered
//! under the same id); a previous wrapper's `onDestroy` is neutralized;
//! `recordSessionStart`, then `start()`, then `beginExtensionBinding()` unless
//! chat-only; `recordStartRegisteredId`/`forgetStartRegisteredId` (bookkeeping
//! for `getRpcStartingSessionIds()` only: a failure must never fail a start);
//! `CLOSING_SESSION_WAIT_MARGIN_MS = 1_000`; `closingRpcSessionWait(sessionId)`
//! — null when no wrapper, it is alive, or it lacks `waitUntilDisposed`;
//! otherwise one wait per closing wrapper bounded by
//! `2 * SESSION_SHUTDOWN_DEADLINE_MS + CLOSING_SESSION_WAIT_MARGIN_MS`, warning
//! when it did not dispose in time ("still shutting down; starting it again
//! anyway"), and null once its bound has run (its `done` flag), so a shutdown
//! begun before the first caller asked can be overtaken; `trackStartingSession
//! (cwd)` — a count per real path; `getRpcSession`; `getLiveRpcSession` — the
//! wrapper only while alive (a closing wrapper's replacement may already be
//! reading the file); `evictStaleRpcSession(sessionId, commandType)` — false
//! for a read-only command, else the live wrapper's `evictIfDiskAhead() ===
//! true` (the pi CLI and the page can hold the same file: a command through a
//! wrapper behind the file would hang off a stale leaf, #2075);
//! `applyQueueModesToLiveSessions` — each alive wrapper reloads its settings
//! and sets `agent.steeringMode`/`followUpMode`, a throw leaving that
//! session's mode; `renameRpcSession(sessionId, name, writeToDisk)` — loop: an
//! alive wrapper calls `setSessionName(name)`, invalidates the session list
//! cache and answers true; else the pending lock or closing wait is awaited
//! (a failure ignored) and the loop retries; with neither, `writeToDisk()`'s
//! answer; `setRpcSessionTools(sessionId, sessionFile,
//! requestedToolNames)` — an undefined request means "back to pi's configured
//! defaults" (validated otherwise); with no alive wrapper: no session file →
//! `refusal("Session not found", 404)`; a closing wrapper or a start in flight
//! is awaited and the call retried; a missing file invalidates the path and
//! list caches and throws the same 404; subagent resources →
//! `refusal("Subagent tool selection is fixed by its profile", 409)`, side
//! metadata → `refusal("Side chat tools are fixed when it is forked", 409)`;
//! then clear/append the selection, invalidate the list cache, and start the
//! session (recreated false); for an alive wrapper: running →
//! `refusal("Cannot change tools while the session is running", 409)`, the
//! same two resource guards, the selection is appended, and when the chat-only
//! boundary is not crossed the active selection is set on the same wrapper
//! (recreated false); else the wrapper is shut down (keeping its file, cwd and
//! startup model/thinking level) and a replacement started (recreated true,
//! with `initialModel`, `allowInitialModelFallback` and the thinking level
//! when it is one); `runtimeMessageText(entry)` — a message without `content`
//! is empty, a string is itself, a content list joins the text blocks with
//! `" "` (empty strings filtered); `runtimeMessageActivityMs(entry)` — only
//! user and assistant messages; the message timestamp when numeric, else the
//! parsed entry timestamp (NaN → undefined); `subagentDisplayStatus(sessionId,
//! persisted)` — a running wrapper answers "running", else the live subagent
//! status or the settled orphan status (a persisted `running`/`queued` with
//! neither reads as `interrupted`); `withSubagentDisplayStatus(sessions)` —
//! each subagent relation's status replaced by its display status;
//! `getRpcSessionInfos({ includeTransient })` — alive wrappers with a manager;
//! header, entries, messages; the first non-blank user message; the session
//! file (persisted when it exists); the subagent run or side relation;
//! without a persisted file and without `includeTransient`, a session is
//! skipped unless it is running and has a first user message (an
//! `ensure_session` runtime is not leaked into history); `created` is the
//! header timestamp, else the first entry's, else now; last activity is the
//! newest message activity; the row's fields (`firstMessage` catalogued or
//! `"(no messages)"`, `transient: !persisted`);
//! `hasBusyRpcSessionForCwd(cwd)` — a starting session for the real path, or a
//! running wrapper at it; `destroyRpcSessionsForCwd(cwd)` — shuts down the
//! wrappers at the path and answers their count; `getRunningRpcSessionIds` /
//! `getAwaitingInputRpcSessionIds` — the ids of running / awaiting wrappers;
//! `subagentDisplayStatus` and `staleWrapperSnapshot(sessionId, wrapper)` —
//! the debug snapshot of a wrapper from before a hot reload (`state: "alive" |
//! "closing"`, `stale: true`, idle timeout `SESSION_IDLE_TIMEOUT_MS`);
//! `getRpcSessionDebugSnapshots` — every registered wrapper, a failing
//! snapshot described as stale, `sessionFile` kept only when it is a non-empty
//! string; `getRpcSessionLifecycle(sessionId)` — null when no numeric start
//! count; `getRpcStartingSessionIds()` — locks whose registered wrapper is not
//! alive; `getCompletionNotificationSuppressedRpcSessionIds()` — running
//! wrappers that suppress completion notifications; `openParentModelRuntime
//! (entries)` — the parent session's runtime while alive.
//!
//! TODO(untranslated): `startRpcSession`'s SDK construction (the rest of the
//! source: `DefaultResourceLoader`, `createAgentSessionServices`,
//! `SettingsManager`, `SessionManager`, `AgentSessionWrapper` creation,
//! extension wiring, deferred models and subagent controller) — the pi SDK
//! and the runtime; the wrapper's constructor, extensions and start path are
//! left there. Also TODO: the `globalThis` registries, `WeakMap` waits and
//! `process.once` handlers — modelled here as state passed in.
//! Integration: `AgentSessionWrapper` (lib/agent-session-wrapper.ts),
//! `realPathOrResolved` (lib/paths.ts), `refusal` (lib/errors.ts),
//! `isThinkingLevel` (lib/thinking-levels.ts), `isReadOnlyCommand`
//! (lib/agent-session-wrapper.ts), `validateSessionToolSelection` /
//! `appendSessionToolSelection` / `appendClearedSessionToolSelection`
//! (lib/session-tool-selection.ts), `cacheSessionPath` /
//! `invalidateSessionManagerCache` / `invalidateSessionListCache` /
//! `invalidateSessionPathCache` / `catalogFirstMessage` (lib/session-reader.ts)
//! and `getLiveSubagentStatus` / `settleOrphanedSubagentStatus` (lib/subagents.ts)
//! are this line's files or others; they are callbacks here.

pub const MODULE: &str = "lib/rpc-manager.ts";

/// The margin added to the shutdown wait: 1 s.
pub const CLOSING_SESSION_WAIT_MARGIN_MS: u64 = 1_000;
/// The default idle timeout the debug snapshot reports.
pub const SESSION_IDLE_TIMEOUT_MS: u64 = 15 * 60_000;
/// The default shutdown deadline (two deadlines in the closing wait).
pub const SESSION_SHUTDOWN_DEADLINE_MS: u64 = 5_000;

/// The refusal messages the tool-selection path throws.
pub const SESSION_NOT_FOUND_MESSAGE: &str = "Session not found";
pub const SUBAGENT_TOOLS_FIXED_MESSAGE: &str = "Subagent tool selection is fixed by its profile";
pub const SIDE_TOOLS_FIXED_MESSAGE: &str = "Side chat tools are fixed when it is forked";
pub const RUNNING_TOOLS_MESSAGE: &str = "Cannot change tools while the session is running";
/// The empty first message placeholder.
pub const NO_MESSAGES_PLACEHOLDER: &str = "(no messages)";
/// The warning when a closing session outlives its bound.
pub const STILL_SHUTTING_DOWN_WARNING: &str =
    "is still shutting down; starting it again anyway";

/// `refusal(message, status)` (lib/errors.ts).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    pub message: String,
    pub status: u16,
}

impl Refusal {
    pub fn new(message: &str, status: u16) -> Self {
        Refusal {
            message: message.to_string(),
            status,
        }
    }
}

/// The closed wait bound `closingRpcSessionWait` uses:
/// `2 * SESSION_SHUTDOWN_DEADLINE_MS + CLOSING_SESSION_WAIT_MARGIN_MS`.
pub fn closing_wait_bound_ms() -> u64 {
    2 * SESSION_SHUTDOWN_DEADLINE_MS + CLOSING_SESSION_WAIT_MARGIN_MS
}

/// The wrapper state the registry reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrapperState {
    pub session_id: String,
    pub session_file: Option<String>,
    pub cwd: String,
    pub alive: bool,
    pub running: bool,
    pub awaiting_input: bool,
    pub chat_only: bool,
    pub suppressed_completion_notifications: bool,
    pub has_wait_until_disposed: bool,
    pub has_debug_snapshot: bool,
    /// Whether `evictIfDiskAhead()` answered true (the wrapper was behind).
    pub disk_ahead: bool,
}

/// `registerRpcWrapper`'s bookkeeping: the registry key, the previous
/// wrapper's destroy handler neutralized, the session start recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryUpdate {
    pub registered_under: String,
    pub replaced_previous: bool,
    pub cached_session_file: Option<String>,
    pub invalidated_manager_cache: bool,
    pub recorded_session_start: bool,
    pub started: bool,
    pub began_extension_binding: bool,
}

/// `registerRpcWrapper(wrapper)`: the decisions over a registry map. `start`
/// and `begin_extension_binding` are the runtime's calls; the returned update
/// names what the source did.
pub fn register_rpc_wrapper(
    registry: &mut std::collections::HashMap<String, WrapperState>,
    wrapper: WrapperState,
) -> RegistryUpdate {
    let session_id = wrapper.session_id.clone();
    let cached_session_file = wrapper.session_file.clone();
    let invalidated_manager_cache = wrapper.session_file.is_some();
    let replaced_previous = registry
        .get(&session_id)
        .map(|previous| previous.session_id == session_id)
        .unwrap_or(false);
    let chat_only = wrapper.chat_only;
    registry.insert(session_id.clone(), wrapper);
    RegistryUpdate {
        registered_under: session_id,
        replaced_previous,
        cached_session_file,
        invalidated_manager_cache,
        recorded_session_start: true,
        started: true,
        began_extension_binding: !chat_only,
    }
}

/// The destroy handler: removes the wrapper only when the registry still holds
/// it (a replacement under the same id stays).
pub fn destroy_wrapper(
    registry: &mut std::collections::HashMap<String, WrapperState>,
    wrapper: &WrapperState,
) -> bool {
    if registry
        .get(&wrapper.session_id)
        .map(|current| current == wrapper)
        .unwrap_or(false)
    {
        registry.remove(&wrapper.session_id);
        true
    } else {
        false
    }
}

/// `getLiveRpcSession`: the wrapper only while alive.
pub fn get_live_rpc_session<'a>(
    registry: &'a std::collections::HashMap<String, WrapperState>,
    session_id: &str,
) -> Option<&'a WrapperState> {
    registry
        .get(session_id)
        .filter(|wrapper| wrapper.alive)
}

/// `evictStaleRpcSession(sessionId, commandType)`: false for a read-only
/// command, else whether the live wrapper was behind the disk.
pub fn evict_stale_rpc_session(
    registry: &std::collections::HashMap<String, WrapperState>,
    session_id: &str,
    command_type: &str,
    is_read_only_command: impl Fn(&str) -> bool,
) -> bool {
    if is_read_only_command(command_type) {
        return false;
    }
    get_live_rpc_session(registry, session_id)
        .map(|wrapper| wrapper.disk_ahead)
        .unwrap_or(false)
}

/// `trackStartingSession(cwd)`: the counting map, keyed by real path; the
/// returned count after incrementing and the key.
pub fn track_starting_session(
    starting_cwds: &mut std::collections::HashMap<String, u32>,
    cwd: &str,
    real_path_or_resolved: impl Fn(&str) -> String,
) -> String {
    let key = real_path_or_resolved(cwd);
    *starting_cwds.entry(key.clone()).or_insert(0) += 1;
    key
}

/// The untrack step: decrements and removes at zero.
pub fn untrack_starting_session(
    starting_cwds: &mut std::collections::HashMap<String, u32>,
    key: &str,
) {
    let remaining = starting_cwds.get(key).copied().unwrap_or(1).saturating_sub(1);
    if remaining > 0 {
        starting_cwds.insert(key.to_string(), remaining);
    } else {
        starting_cwds.remove(key);
    }
}

/// The `renameRpcSession` decision after inspecting the registry: an alive
/// wrapper is renamed in place; otherwise the caller waits (lock or closing
/// wait) or writes to disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenameDecision {
    RenameLive { session_id: String },
    WaitPending,
    WriteToDisk,
}

pub fn rename_decision(
    registry: &std::collections::HashMap<String, WrapperState>,
    session_id: &str,
    has_lock: bool,
    has_closing_wait: bool,
) -> RenameDecision {
    if registry
        .get(session_id)
        .map(|wrapper| wrapper.alive)
        .unwrap_or(false)
    {
        return RenameDecision::RenameLive {
            session_id: session_id.to_string(),
        };
    }
    if has_lock || has_closing_wait {
        RenameDecision::WaitPending
    } else {
        RenameDecision::WriteToDisk
    }
}

/// The `setRpcSessionTools` guards and the action they leave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolsDecision {
    /// No alive wrapper and no session file: 404.
    NotFound,
    /// A closing wrapper or a start in flight owns the file: wait, then retry.
    WaitAndRetry,
    /// A subagent session: 409 with its profile message.
    SubagentFixed,
    /// A side chat: 409 with its fork message.
    SideFixed,
    /// An alive wrapper, but the session is running: 409.
    Running,
    /// Apply the selection to the alive wrapper without rebuilding.
    ApplyInPlace,
    /// Shut the wrapper down and start a replacement (persisted file present).
    RestartFromFile,
    /// Shut the wrapper down and recreate it from the cwd and options.
    RecreateFromScratch,
}

/// The inputs `setRpcSessionTools` reads for its decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolsGuardInput {
    pub wrapper_alive: bool,
    pub running: bool,
    pub session_file_present: bool,
    pub session_file_exists: bool,
    pub pending_lock_or_wait: bool,
    pub subagent_resources: bool,
    pub side_metadata: bool,
    /// Whether the session is chat-only and whether the wrapper supports the
    /// active selection (both needed for the chat-only boundary check).
    pub chat_only: Option<bool>,
    pub has_resource_policy: bool,
    pub tool_names_undefined: bool,
    pub tool_names_empty: bool,
    /// Whether the wrapper has a persisted file to restart from.
    pub persists_to_file: bool,
}

/// `setRpcSessionTools`' guard chain.
pub fn set_rpc_session_tools_decision(input: &ToolsGuardInput) -> ToolsDecision {
    if !input.wrapper_alive {
        if !input.session_file_present {
            return ToolsDecision::NotFound;
        }
        // A wrapper still closing, or a start already under way, owns the
        // file: wait for it and apply the selection to whatever it left.
        if input.pending_lock_or_wait {
            return ToolsDecision::WaitAndRetry;
        }
        if !input.session_file_exists {
            return ToolsDecision::NotFound;
        }
        if input.subagent_resources {
            return ToolsDecision::SubagentFixed;
        }
        if input.side_metadata {
            return ToolsDecision::SideFixed;
        }
        return ToolsDecision::RestartFromFile;
    }
    // The alive branch checks `isRunning()` before reading session entries:
    // a running session cannot change tools even when it is a subagent/side chat.
    if input.running {
        return ToolsDecision::Running;
    }
    if input.subagent_resources {
        return ToolsDecision::SubagentFixed;
    }
    if input.side_metadata {
        return ToolsDecision::SideFixed;
    }
    let crosses_chat_only_boundary = input.tool_names_undefined
        || !input.has_resource_policy
        || input.chat_only.unwrap_or(false) != input.tool_names_empty;
    if !input.tool_names_undefined && !crosses_chat_only_boundary {
        return ToolsDecision::ApplyInPlace;
    }
    if input.persists_to_file {
        ToolsDecision::RestartFromFile
    } else {
        ToolsDecision::RecreateFromScratch
    }
}

/// `startRpcSession`'s entry guards before the SDK construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartRpcDecision {
    /// An alive wrapper already holds the id: return it.
    ReturnExisting,
    /// A start lock already exists: share its promise.
    UseInflight,
    /// A closing wrapper still owns the session: wait for its bound, then retry.
    WaitClosingThenRetry,
    /// A session file was given but no longer exists: 404.
    NotFound,
    /// A new session without a cwd: `Error("cwd is required for a new session")`.
    CwdRequired,
    /// Proceed to open/create the SessionManager.
    Proceed,
}

/// The guard order at the top of `startRpcSession`: alive existing, in-flight
/// lock, closing wait, then the session-file/cwd checks.
pub fn start_rpc_session_decision(
    existing_alive: bool,
    has_inflight_lock: bool,
    has_closing_wait: bool,
    session_file_present: bool,
    session_file_exists: bool,
    has_cwd: bool,
) -> StartRpcDecision {
    if existing_alive {
        return StartRpcDecision::ReturnExisting;
    }
    if has_inflight_lock {
        return StartRpcDecision::UseInflight;
    }
    if has_closing_wait {
        return StartRpcDecision::WaitClosingThenRetry;
    }
    if session_file_present {
        if !session_file_exists {
            return StartRpcDecision::NotFound;
        }
    } else if !has_cwd {
        return StartRpcDecision::CwdRequired;
    }
    StartRpcDecision::Proceed
}

/// `closingRpcSessionWait`'s guard: a wrapper exists, is not alive and has a
/// `waitUntilDisposed` method.
pub fn closing_wait_needed(wrapper: Option<&WrapperState>) -> bool {
    match wrapper {
        Some(wrapper) => !wrapper.alive && wrapper.has_wait_until_disposed,
        None => false,
    }
}

/// The warning when a closing wrapper outlives its wait bound:
/// `[pi-web] session ${sessionId} is still shutting down; starting it again anyway`.
pub fn closing_wait_warning(session_id: &str) -> String {
    format!("[pi-web] session {session_id} {STILL_SHUTTING_DOWN_WARNING}")
}

/// `hasExistingMessages`: any non-system message in the branch.
pub fn has_existing_non_system_messages(roles: &[&str]) -> bool {
    roles.iter().any(|role| *role != "system")
}

/// `getRunningRpcSessionIds` / `getAwaitingInputRpcSessionIds`' filter over
/// the registry, deduped by the effective session id (Set preserves first
/// insertion order).
pub fn rpc_session_ids_for<'a>(
    registry: &'a std::collections::HashMap<String, WrapperState>,
    include: impl Fn(&WrapperState) -> bool,
) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for (key, session) in registry {
        if !include(session) {
            continue;
        }
        let id = session_id_of(key, &session.session_id);
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// `getCompletionNotificationSuppressedRpcSessionIds`: running AND suppressed.
pub fn suppressed_completion_ids(
    registry: &std::collections::HashMap<String, WrapperState>,
) -> Vec<String> {
    rpc_session_ids_for(registry, |session| {
        session.running && session.suppressed_completion_notifications
    })
}

/// A message entry's content, as `runtimeMessageText` reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageContentLike {
    /// No `content` field (`!` commands, summaries).
    None,
    Text(String),
    Blocks(Vec<BlockLike>),
}

/// A content block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BlockLike {
    Text(String),
    Other,
}

/// `runtimeMessageText(entry)`: the user text, blocks joined with one space.
pub fn runtime_message_text(content: &MessageContentLike) -> String {
    match content {
        MessageContentLike::None => String::new(),
        MessageContentLike::Text(text) => text.clone(),
        MessageContentLike::Blocks(blocks) => blocks
            .iter()
            .filter_map(|block| match block {
                BlockLike::Text(text) if !text.is_empty() => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" "),
    }
}

/// `runtimeMessageActivityMs`: only user and assistant messages count; a
/// numeric message timestamp wins, else the parsed entry timestamp.
pub fn runtime_message_activity_ms(
    role: &str,
    message_timestamp: Option<f64>,
    entry_timestamp: Option<f64>,
) -> Option<f64> {
    if role != "user" && role != "assistant" {
        return None;
    }
    if let Some(timestamp) = message_timestamp {
        return Some(timestamp);
    }
    entry_timestamp.filter(|timestamp| !timestamp.is_nan())
}

/// `subagentDisplayStatus(sessionId, persisted)`: a running wrapper answers
/// "running", else the live status or the settled orphan status.
pub fn subagent_display_status(
    wrapper_running: bool,
    live_status: Option<&str>,
    persisted: &str,
    settle_orphan: impl Fn(&str) -> String,
) -> String {
    if wrapper_running {
        return "running".to_string();
    }
    match live_status {
        Some(status) => status.to_string(),
        None => settle_orphan(persisted),
    }
}

/// `getRpcSessionInfos`' visibility rule: a live session without a persisted
/// file is listed only when `includeTransient` is set, or when it is running
/// and has a first user message.
pub fn should_list_live_session(
    persisted: bool,
    include_transient: bool,
    running: bool,
    has_first_user_message: bool,
) -> bool {
    if persisted || include_transient {
        return true;
    }
    running && has_first_user_message
}

/// `hasBusyRpcSessionForCwd(cwd)`.
pub fn has_busy_rpc_session_for_cwd(
    starting_cwds: &std::collections::HashMap<String, u32>,
    registry: &std::collections::HashMap<String, WrapperState>,
    cwd: &str,
    real_path_or_resolved: impl Fn(&str) -> String,
) -> bool {
    let target = real_path_or_resolved(cwd);
    if starting_cwds.contains_key(&target) {
        return true;
    }
    registry.values().any(|session| {
        real_path_or_resolved(&session.cwd) == target && session.running
    })
}

/// `getRunningRpcSessionIds` / `getAwaitingInputRpcSessionIds`' id rule: the
/// wrapper's own session id when set, else its registry key.
pub fn session_id_of(registry_key: &str, wrapper_session_id: &str) -> String {
    if wrapper_session_id.is_empty() {
        registry_key.to_string()
    } else {
        wrapper_session_id.to_string()
    }
}

/// `getRpcStartingSessionIds`: locks whose registered wrapper is not alive.
pub fn starting_session_ids(
    lock_keys: &[String],
    registered_ids: &std::collections::HashMap<String, String>,
    registry: &std::collections::HashMap<String, WrapperState>,
) -> Vec<String> {
    let mut ids = Vec::new();
    for key in lock_keys {
        let id = registered_ids
            .get(key)
            .filter(|registered| !registered.is_empty())
            .cloned()
            .unwrap_or_else(|| key.clone());
        let alive = registry
            .get(&id)
            .map(|wrapper| wrapper.alive)
            .unwrap_or(false);
        if !alive {
            ids.push(key.clone());
        }
    }
    ids
}

/// `getRpcSessionLifecycle(sessionId)`: null when there is no numeric start
/// count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionLifecycle {
    pub starts: u32,
    pub first_started_at: Option<u64>,
    pub last_started_at: Option<u64>,
    pub last_closed_at: Option<u64>,
}

pub fn session_lifecycle(lifecycle: Option<&SessionLifecycle>) -> Option<SessionLifecycle> {
    lifecycle.cloned()
}

/// `staleWrapperSnapshot`'s shape for a wrapper from before a hot reload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleWrapperSnapshot {
    pub session_id: String,
    /// `"alive"` or `"closing"`.
    pub state: &'static str,
    pub stale: bool,
    pub subagent: bool,
    pub chat_only: bool,
    pub running: bool,
    pub idle_timeout_ms: u64,
}

/// `staleWrapperSnapshot(sessionId, wrapper)`.
pub fn stale_wrapper_snapshot(session_id: &str, alive: bool, running: bool) -> StaleWrapperSnapshot {
    StaleWrapperSnapshot {
        session_id: session_id.to_string(),
        state: if alive { "alive" } else { "closing" },
        stale: true,
        subagent: false,
        chat_only: false,
        running,
        idle_timeout_ms: SESSION_IDLE_TIMEOUT_MS,
    }
}

/// `getRpcSessionDebugSnapshots`' per-wrapper rule: a wrapper's own snapshot
/// when it has one; a failure or a missing snapshot becomes the stale one; an
/// empty `sessionId` is filled with the registry key; the session file is kept
/// only when it is a non-empty string.
pub fn debug_snapshot_for(
    key: &str,
    wrapper: &WrapperState,
    own_snapshot: Option<Result<StaleWrapperSnapshot, ()>>,
) -> (StaleWrapperSnapshot, Option<String>) {
    let mut snapshot = match own_snapshot {
        Some(Ok(snapshot)) if wrapper.has_debug_snapshot => snapshot,
        _ => stale_wrapper_snapshot(key, wrapper.alive, wrapper.running),
    };
    if snapshot.session_id.is_empty() {
        snapshot.session_id = key.to_string();
    }
    let session_file = wrapper
        .session_file
        .clone()
        .filter(|file| !file.is_empty());
    (snapshot, session_file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn wrapper(session_id: &str, cwd: &str) -> WrapperState {
        WrapperState {
            session_id: session_id.to_string(),
            session_file: None,
            cwd: cwd.to_string(),
            alive: true,
            running: false,
            awaiting_input: false,
            chat_only: false,
            suppressed_completion_notifications: false,
            has_wait_until_disposed: true,
            has_debug_snapshot: true,
            disk_ahead: false,
        }
    }

    #[test]
    fn the_constants_match_source() {
        assert_eq!(CLOSING_SESSION_WAIT_MARGIN_MS, 1_000);
        assert_eq!(SESSION_IDLE_TIMEOUT_MS, 900_000);
        assert_eq!(SESSION_SHUTDOWN_DEADLINE_MS, 5_000);
        assert_eq!(closing_wait_bound_ms(), 11_000);
        assert_eq!(SESSION_NOT_FOUND_MESSAGE, "Session not found");
        assert_eq!(
            SUBAGENT_TOOLS_FIXED_MESSAGE,
            "Subagent tool selection is fixed by its profile"
        );
        assert_eq!(
            SIDE_TOOLS_FIXED_MESSAGE,
            "Side chat tools are fixed when it is forked"
        );
        assert_eq!(
            RUNNING_TOOLS_MESSAGE,
            "Cannot change tools while the session is running"
        );
        assert_eq!(NO_MESSAGES_PLACEHOLDER, "(no messages)");
    }

    #[test]
    fn registering_and_destroying_matches_source() {
        let mut registry: HashMap<String, WrapperState> = HashMap::new();
        let mut created = wrapper("s1", "/repo");
        created.session_file = Some("/sessions/s1.jsonl".into());
        let update = register_rpc_wrapper(&mut registry, created.clone());
        assert_eq!(update.registered_under, "s1");
        assert!(!update.replaced_previous);
        assert_eq!(update.cached_session_file.as_deref(), Some("/sessions/s1.jsonl"));
        assert!(update.invalidated_manager_cache);
        assert!(update.started);
        assert!(update.began_extension_binding);
        // A chat-only wrapper does not begin the extension binding.
        let mut chat_only = wrapper("s2", "/repo");
        chat_only.chat_only = true;
        let update = register_rpc_wrapper(&mut registry, chat_only);
        assert!(!update.began_extension_binding);
        // Destroying the current wrapper removes it…
        assert!(destroy_wrapper(&mut registry, &created));
        assert!(registry.get("s1").is_none());
        // …and a stale destroy of an older wrapper leaves the replacement.
        let replacement = wrapper("s1", "/repo");
        register_rpc_wrapper(&mut registry, replacement.clone());
        let mut older = wrapper("s1", "/other");
        older.cwd = "/other".into();
        assert!(!destroy_wrapper(&mut registry, &older));
        assert!(registry.contains_key("s1"));
    }

    #[test]
    fn the_live_session_lookup_matches_source() {
        let mut registry = HashMap::new();
        let mut closing = wrapper("s1", "/repo");
        closing.alive = false;
        closing.disk_ahead = true;
        registry.insert("s1".to_string(), closing);
        assert!(get_live_rpc_session(&registry, "s1").is_none());
        // Eviction only for a live wrapper and a non-read-only command.
        let is_read_only = |command: &str| command == "get_state";
        assert!(!evict_stale_rpc_session(&registry, "s1", "prompt", is_read_only));
        let mut live = wrapper("s2", "/repo");
        live.disk_ahead = true;
        registry.insert("s2".to_string(), live);
        assert!(evict_stale_rpc_session(&registry, "s2", "prompt", is_read_only));
        assert!(!evict_stale_rpc_session(&registry, "s2", "get_state", is_read_only));
        assert!(!evict_stale_rpc_session(&registry, "missing", "prompt", is_read_only));
    }

    #[test]
    fn tracking_starting_sessions_matches_source() {
        let mut starting: HashMap<String, u32> = HashMap::new();
        let key = track_starting_session(&mut starting, "/repo", |cwd| cwd.to_string());
        assert_eq!(key, "/repo");
        assert_eq!(starting.get("/repo"), Some(&1));
        // A second start at the same cwd counts up.
        track_starting_session(&mut starting, "/repo", |cwd| cwd.to_string());
        assert_eq!(starting.get("/repo"), Some(&2));
        // Each untrack decrements; the last one removes the entry.
        untrack_starting_session(&mut starting, &key);
        assert_eq!(starting.get("/repo"), Some(&1));
        untrack_starting_session(&mut starting, &key);
        assert!(!starting.contains_key("/repo"));
    }

    #[test]
    fn the_rename_decision_matches_source() {
        let mut registry = HashMap::new();
        registry.insert("s1".to_string(), wrapper("s1", "/repo"));
        assert_eq!(
            rename_decision(&registry, "s1", false, false),
            RenameDecision::RenameLive {
                session_id: "s1".into()
            }
        );
        // A missing wrapper with a lock or a closing wait: wait.
        assert_eq!(
            rename_decision(&registry, "missing", true, false),
            RenameDecision::WaitPending
        );
        assert_eq!(
            rename_decision(&registry, "missing", false, true),
            RenameDecision::WaitPending
        );
        // With neither: write to disk.
        assert_eq!(
            rename_decision(&registry, "missing", false, false),
            RenameDecision::WriteToDisk
        );
    }

    fn guard_input() -> ToolsGuardInput {
        ToolsGuardInput {
            wrapper_alive: true,
            running: false,
            session_file_present: true,
            session_file_exists: true,
            pending_lock_or_wait: false,
            subagent_resources: false,
            side_metadata: false,
            chat_only: Some(false),
            has_resource_policy: true,
            tool_names_undefined: false,
            tool_names_empty: false,
            persists_to_file: true,
        }
    }

    #[test]
    fn the_tools_guard_chain_matches_source() {
        // Alive, idle, selection applied in place.
        assert_eq!(
            set_rpc_session_tools_decision(&guard_input()),
            ToolsDecision::ApplyInPlace
        );
        // Running: 409.
        let mut input = guard_input();
        input.running = true;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::Running);
        // Running is checked before session entries are read.
        let mut input = guard_input();
        input.running = true;
        input.subagent_resources = true;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::Running);
        // Subagent and side metadata guards still fire when idle.
        let mut input = guard_input();
        input.subagent_resources = true;
        assert_eq!(
            set_rpc_session_tools_decision(&input),
            ToolsDecision::SubagentFixed
        );
        let mut input = guard_input();
        input.side_metadata = true;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::SideFixed);

        // Crossing the chat-only boundary rebuilds.
        let mut input = guard_input();
        input.chat_only = Some(true);
        input.tool_names_empty = false;
        input.persists_to_file = true;
        assert_eq!(
            set_rpc_session_tools_decision(&input),
            ToolsDecision::RestartFromFile
        );
        let mut input = guard_input();
        input.tool_names_undefined = true;
        input.persists_to_file = false;
        assert_eq!(
            set_rpc_session_tools_decision(&input),
            ToolsDecision::RecreateFromScratch
        );
        // No wrapper: no session file → 404.
        let mut input = guard_input();
        input.wrapper_alive = false;
        input.session_file_present = false;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::NotFound);
        // A pending lock or closing wait retries.
        let mut input = guard_input();
        input.wrapper_alive = false;
        input.pending_lock_or_wait = true;
        assert_eq!(
            set_rpc_session_tools_decision(&input),
            ToolsDecision::WaitAndRetry
        );
        // A missing file on disk: 404.
        let mut input = guard_input();
        input.wrapper_alive = false;
        input.session_file_exists = false;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::NotFound);
        // A fresh start from the file.
        let mut input = guard_input();
        input.wrapper_alive = false;
        assert_eq!(
            set_rpc_session_tools_decision(&input),
            ToolsDecision::RestartFromFile
        );
    }

    #[test]
    fn the_runtime_message_helpers_match_source() {
        // No content at all.
        assert_eq!(runtime_message_text(&MessageContentLike::None), "");
        // A string content.
        assert_eq!(
            runtime_message_text(&MessageContentLike::Text("hi".into())),
            "hi"
        );
        // Blocks: text blocks joined with a space, others skipped.
        assert_eq!(
            runtime_message_text(&MessageContentLike::Blocks(vec![
                BlockLike::Text("a".into()),
                BlockLike::Other,
                BlockLike::Text(String::new()),
                BlockLike::Text("b".into()),
            ])),
            "a b"
        );
        // Activity: only user and assistant messages count.
        assert_eq!(runtime_message_activity_ms("user", Some(5.0), None), Some(5.0));
        assert_eq!(runtime_message_activity_ms("assistant", None, Some(7.0)), Some(7.0));
        assert_eq!(runtime_message_activity_ms("toolResult", Some(5.0), Some(7.0)), None);
        assert_eq!(runtime_message_activity_ms("system", Some(5.0), None), None);
        assert_eq!(
            runtime_message_activity_ms("user", None, Some(f64::NAN)),
            None
        );
    }

    #[test]
    fn the_subagent_status_matches_source() {
        let orphan = |persisted: &str| match persisted {
            "running" | "queued" => "interrupted".to_string(),
            other => other.to_string(),
        };
        // A running wrapper wins.
        assert_eq!(subagent_display_status(true, Some("completed"), "running", orphan), "running");
        // The live status wins over the persisted one.
        assert_eq!(subagent_display_status(false, Some("completed"), "running", orphan), "completed");
        // Without either, the orphan settles as interrupted.
        assert_eq!(subagent_display_status(false, None, "running", orphan), "interrupted");
        assert_eq!(subagent_display_status(false, None, "failed", orphan), "failed");
    }

    #[test]
    fn the_live_session_visibility_matches_source() {
        // A persisted session is always listed.
        assert!(should_list_live_session(true, false, false, false));
        // An unpersisted one needs includeTransient, or a run with a prompt.
        assert!(!should_list_live_session(false, false, false, true));
        assert!(!should_list_live_session(false, false, true, false));
        assert!(should_list_live_session(false, false, true, true));
        assert!(should_list_live_session(false, true, false, false));
    }

    #[test]
    fn the_busy_cwd_check_matches_source() {
        let mut starting: HashMap<String, u32> = HashMap::new();
        let registry: HashMap<String, WrapperState> = HashMap::new();
        assert!(!has_busy_rpc_session_for_cwd(&starting, &registry, "/repo", |cwd| cwd.to_string()));
        starting.insert("/repo".to_string(), 1);
        assert!(has_busy_rpc_session_for_cwd(&starting, &registry, "/repo", |cwd| cwd.to_string()));
        // A running wrapper at the cwd also counts.
        let mut starting: HashMap<String, u32> = HashMap::new();
        let mut registry = HashMap::new();
        let mut session = wrapper("s1", "/repo");
        session.running = true;
        registry.insert("s1".to_string(), session);
        assert!(has_busy_rpc_session_for_cwd(&starting, &registry, "/repo", |cwd| cwd.to_string()));
        // An idle wrapper does not.
        registry.clear();
        registry.insert("s1".to_string(), wrapper("s1", "/repo"));
        assert!(!has_busy_rpc_session_for_cwd(&starting, &registry, "/repo", |cwd| cwd.to_string()));
        // Another cwd does not.
        let mut running = wrapper("s2", "/other");
        running.running = true;
        registry.insert("s2".to_string(), running);
        assert!(!has_busy_rpc_session_for_cwd(&starting, &registry, "/repo", |cwd| cwd.to_string()));
        // Starting sessions are tracked and untracked.
        let key = track_starting_session(&mut starting, "/repo", |cwd| cwd.to_string());
        assert_eq!(starting.get("/repo"), Some(&1));
        untrack_starting_session(&mut starting, &key);
        assert!(!starting.contains_key("/repo"));
    }

    #[test]
    fn the_session_ids_and_starting_ids_match_source() {
        // The registry key stands in when the wrapper's own id is empty.
        assert_eq!(session_id_of("key", "own"), "own");
        assert_eq!(session_id_of("key", ""), "key");

        let mut registry = HashMap::new();
        let mut closing = wrapper("s1", "/repo");
        closing.alive = false;
        registry.insert("s1".to_string(), closing);
        let mut registered = HashMap::new();
        // __new__ starts look up their registered id.
        registered.insert("__new__1".to_string(), "s1".to_string());
        let locks = vec!["__new__1".to_string(), "real".to_string()];
        registry.insert("real".to_string(), wrapper("real", "/repo"));
        assert_eq!(starting_session_ids(&locks, &registered, &registry), vec!["__new__1"]);
    }

    #[test]
    fn the_debug_snapshot_rules_match_source() {
        // A wrapper without a snapshot function reports the stale one.
        let mut session = wrapper("s1", "/repo");
        session.has_debug_snapshot = false;
        let (snapshot, session_file) = debug_snapshot_for("s1", &session, None);
        assert!(snapshot.stale);
        assert_eq!(snapshot.state, "alive");
        assert_eq!(snapshot.session_id, "s1");
        assert_eq!(session_file, None);
        // A throwing snapshot also falls back to the stale one.
        let (snapshot, _) = debug_snapshot_for("s2", &session, Some(Err(())));
        assert!(snapshot.stale);
        // A wrapper's own snapshot is kept, its empty sessionId filled.
        let own = StaleWrapperSnapshot {
            session_id: String::new(),
            state: "alive",
            stale: false,
            subagent: true,
            chat_only: false,
            running: false,
            idle_timeout_ms: SESSION_IDLE_TIMEOUT_MS,
        };
        let mut with_file = wrapper("s3", "/repo");
        with_file.session_file = Some("/s.jsonl".into());
        let (snapshot, session_file) = debug_snapshot_for("key", &with_file, Some(Ok(own)));
        assert!(!snapshot.stale);
        assert_eq!(snapshot.session_id, "key");
        assert_eq!(session_file.as_deref(), Some("/s.jsonl"));
        // An empty stored path is no session file.
        let mut empty_file = wrapper("s4", "/repo");
        empty_file.session_file = Some(String::new());
        let (_, session_file) = debug_snapshot_for("s4", &empty_file, None);
        assert_eq!(session_file, None);
    }

    #[test]
    fn the_lifecycle_lookup_matches_source() {
        assert_eq!(session_lifecycle(None), None);
        let lifecycle = SessionLifecycle {
            starts: 2,
            first_started_at: Some(100),
            last_started_at: Some(200),
            last_closed_at: None,
        };
        assert_eq!(session_lifecycle(Some(&lifecycle)), Some(lifecycle));
    }
}

#[cfg(test)]
mod rpc_manager_depth_tests {
    use super::*;
    use std::collections::HashMap;

    fn wrapper(session_id: &str, cwd: &str) -> WrapperState {
        WrapperState {
            session_id: session_id.to_string(),
            session_file: None,
            cwd: cwd.to_string(),
            alive: true,
            running: false,
            awaiting_input: false,
            chat_only: false,
            suppressed_completion_notifications: false,
            has_wait_until_disposed: true,
            has_debug_snapshot: true,
            disk_ahead: false,
        }
    }

    #[test]
    fn start_session_entry_guards_match_source_order() {
        assert_eq!(
            start_rpc_session_decision(true, true, true, true, false, false),
            StartRpcDecision::ReturnExisting
        );
        assert_eq!(
            start_rpc_session_decision(false, true, true, true, false, false),
            StartRpcDecision::UseInflight
        );
        assert_eq!(
            start_rpc_session_decision(false, false, true, true, false, false),
            StartRpcDecision::WaitClosingThenRetry
        );
        assert_eq!(
            start_rpc_session_decision(false, false, false, true, false, true),
            StartRpcDecision::NotFound
        );
        assert_eq!(
            start_rpc_session_decision(false, false, false, true, true, false),
            StartRpcDecision::Proceed
        );
        // New session needs a cwd.
        assert_eq!(
            start_rpc_session_decision(false, false, false, false, false, false),
            StartRpcDecision::CwdRequired
        );
        assert_eq!(
            start_rpc_session_decision(false, false, false, false, false, true),
            StartRpcDecision::Proceed
        );
    }

    #[test]
    fn closing_wait_guard_and_warning_match_source() {
        let mut closing = wrapper("s1", "/repo");
        closing.alive = false;
        assert!(closing_wait_needed(Some(&closing)));
        let mut no_method = closing.clone();
        no_method.has_wait_until_disposed = false;
        assert!(!closing_wait_needed(Some(&no_method)));
        let alive = wrapper("s1", "/repo");
        assert!(!closing_wait_needed(Some(&alive)));
        assert!(!closing_wait_needed(None));
        assert_eq!(
            closing_wait_warning("s1"),
            "[pi-web] session s1 is still shutting down; starting it again anyway"
        );
    }

    #[test]
    fn running_and_awaiting_ids_dedupe_and_filter() {
        let mut registry = HashMap::new();
        let mut running = wrapper("own1", "/repo");
        running.running = true;
        running.suppressed_completion_notifications = true;
        registry.insert("k1".to_string(), running);
        let mut waiting = wrapper("", "/repo");
        waiting.awaiting_input = true;
        registry.insert("k2".to_string(), waiting);
        let mut idle = wrapper("own3", "/repo");
        idle.running = false;
        registry.insert("k3".to_string(), idle);
        let mut running_ids = rpc_session_ids_for(&registry, |s| s.running);
        running_ids.sort();
        assert_eq!(running_ids, vec!["own1"]);
        let awaiting = rpc_session_ids_for(&registry, |s| s.awaiting_input);
        assert_eq!(awaiting, vec!["k2"]);
        let suppressed = suppressed_completion_ids(&registry);
        assert_eq!(suppressed, vec!["own1"]);
    }

    #[test]
    fn existing_messages_check_ignores_system_roles() {
        assert!(!has_existing_non_system_messages(&[]));
        assert!(!has_existing_non_system_messages(&["system", "system"]));
        assert!(has_existing_non_system_messages(&["system", "user"]));
        assert!(has_existing_non_system_messages(&["assistant"]));
    }

    #[test]
    fn tools_guard_order_and_retry_paths() {
        let mut input = ToolsGuardInput {
            wrapper_alive: true,
            running: false,
            session_file_present: false,
            session_file_exists: false,
            pending_lock_or_wait: false,
            subagent_resources: false,
            side_metadata: false,
            chat_only: Some(false),
            has_resource_policy: true,
            tool_names_undefined: false,
            tool_names_empty: false,
            persists_to_file: false,
        };
        // Alive wrapper does not need session_file_present.
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::ApplyInPlace);
        input.wrapper_alive = false;
        input.session_file_present = true;
        input.pending_lock_or_wait = true;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::WaitAndRetry);
        input.pending_lock_or_wait = false;
        input.session_file_exists = true;
        input.subagent_resources = true;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::SubagentFixed);
        input.subagent_resources = false;
        input.side_metadata = true;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::SideFixed);
        input.side_metadata = false;
        assert_eq!(set_rpc_session_tools_decision(&input), ToolsDecision::RestartFromFile);
    }
}

/// `getSubagentRun`'s route: the run in the map; else a live wrapper's run
/// (running while it runs, settled otherwise); else the file's, settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentRunSource {
    Stored,
    LiveWrapper,
    File,
    None,
}

pub fn get_subagent_run_source(
    stored: bool,
    wrapper_alive: bool,
    wrapper_has_run: bool,
    file_has_run: bool,
) -> SubagentRunSource {
    if stored {
        SubagentRunSource::Stored
    } else if wrapper_alive && wrapper_has_run {
        SubagentRunSource::LiveWrapper
    } else if file_has_run {
        SubagentRunSource::File
    } else {
        SubagentRunSource::None
    }
}

/// `steerSubagent`'s checks, in the controller's order; the answer is the
/// trimmed message to steer with.
pub fn steer_subagent(
    wrapper_alive: bool,
    wrapper_running: bool,
    turn_limit_reached: bool,
    message: &str,
) -> Result<String, Refusal> {
    if !wrapper_alive || !wrapper_running {
        return Err(Refusal::new("Subagent is not running", 409));
    }
    if turn_limit_reached {
        return Err(Refusal::new(
            "Subagent reached its turn limit and is stopping; resume it to continue",
            409,
        ));
    }
    if message.trim().is_empty() {
        return Err(Refusal::new("Steering message is required", 400));
    }
    Ok(message.trim().to_string())
}

/// `abortSubagent`'s route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubagentAbortRoute {
    /// Queued: mark abort-requested and cancel the queue slot.
    CancelQueued,
    /// Still connecting its MCP servers: end the wait.
    EndMcpWait,
    /// Running: mark abort-requested (when stored) and abort the wrapper.
    AbortWrapper,
}

pub fn abort_subagent(
    stored_status_queued: bool,
    cancel_queued_ok: Option<bool>,
    mcp_waiting: bool,
    wrapper_alive: bool,
    wrapper_running: bool,
) -> Result<SubagentAbortRoute, Refusal> {
    if stored_status_queued {
        return match cancel_queued_ok {
            Some(true) => Ok(SubagentAbortRoute::CancelQueued),
            _ => Err(Refusal::new("Subagent is no longer queued", 409)),
        };
    }
    if mcp_waiting {
        return Ok(SubagentAbortRoute::EndMcpWait);
    }
    if !wrapper_alive || !wrapper_running {
        return Err(Refusal::new("Subagent is not running", 409));
    }
    Ok(SubagentAbortRoute::AbortWrapper)
}

#[cfg(test)]
mod rpc_manager_depth2_tests {
    use super::*;

    #[test]
    fn subagent_run_steer_and_abort_decisions() {
        assert_eq!(get_subagent_run_source(true, false, false, false), SubagentRunSource::Stored);
        assert_eq!(get_subagent_run_source(false, true, true, true), SubagentRunSource::LiveWrapper);
        assert_eq!(get_subagent_run_source(false, true, false, true), SubagentRunSource::File);
        assert_eq!(get_subagent_run_source(false, false, false, false), SubagentRunSource::None);

        assert_eq!(steer_subagent(true, true, false, "  go  ").unwrap(), "go");
        assert_eq!(steer_subagent(false, true, false, "go").unwrap_err().status, 409);
        assert_eq!(
            steer_subagent(true, true, true, "go").unwrap_err().message,
            "Subagent reached its turn limit and is stopping; resume it to continue"
        );
        assert_eq!(steer_subagent(true, true, false, "  ").unwrap_err().status, 400);

        assert_eq!(
            abort_subagent(true, Some(true), false, false, false).unwrap(),
            SubagentAbortRoute::CancelQueued
        );
        assert_eq!(abort_subagent(true, Some(false), false, true, true).unwrap_err().status, 409);
        assert_eq!(
            abort_subagent(false, None, true, false, false).unwrap(),
            SubagentAbortRoute::EndMcpWait
        );
        assert_eq!(
            abort_subagent(false, None, false, true, true).unwrap(),
            SubagentAbortRoute::AbortWrapper
        );
        assert_eq!(abort_subagent(false, None, false, true, false).unwrap_err().status, 409);
    }
}
