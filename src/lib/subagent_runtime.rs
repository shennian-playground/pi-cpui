//! Translated from pi-web lib/subagent-runtime.ts, function by function, as far as it is
//! not the SDK.
//!
//! The runs a session's `Agent` tool starts: which run is still unsettled (its end can start
//! a turn in its parent), the report a finished run gives back, and the texts and refusals
//! the tool answers with. The runs live in the process's maps; the session manager, the
//! queue's promises and the SDK session are the host's.

use crate::lib::mcp_read_only_policy::{is_read_only_selection, is_write_capable_tool};
use crate::lib::subagent_extension::{
    subagent_notification_text, subagent_tool_details, SubagentRun, SubagentStatus,
};
use crate::lib::thinking_levels::is_thinking_level;
use crate::lib::tool_fields::JsonValue;

pub const SUBAGENT_CONTEXT_LIMIT: usize = 50_000;
pub const PARENT_IDLE_POLL_MS: u64 = 200;

/// A run prompts the SDK session its wrapper held at dispatch. The wrapper is idle while the
/// run waits in the queue, and one closed meanwhile has disposed it: pi then persists none
/// of the run's messages and `last_assistant_stop()` reads no error, so a failed request
/// read as completed with no output (#1590).
pub const CLOSED_BEFORE_RUN: &str =
    "Subagent session was closed before its run started. Start a new subagent instead.";

pub const TURN_LIMIT_INSTRUCTION: &str =
    "You have reached your turn limit. Wrap up immediately and provide your final answer now.";

/// `PARENT_NOTIFICATION_TYPE`.
pub const PARENT_NOTIFICATION_TYPE: &str = "pi-web:subagent-notification";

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

fn json_array<'a>(value: &'a JsonValue, key: &str) -> Option<&'a [JsonValue]> {
    match json_field(value, key) {
        Some(JsonValue::Array(items)) => Some(items),
        _ => None,
    }
}

/// How the last model request ended when `prompt()` resolved anyway.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssistantStop {
    pub aborted: bool,
    pub error: Option<String>,
}

/// `lastAssistantStop()`: pi records a provider failure, or a request stopped from the
/// child's own chat, on the assistant message.
pub fn last_assistant_stop(entries: Option<&[JsonValue]>) -> Option<AssistantStop> {
    let entries = entries?;
    for entry in entries.iter().rev() {
        if json_text(entry, "type") != Some("message") {
            continue;
        }
        let Some(message) = json_field(entry, "message") else {
            continue;
        };
        if json_text(message, "role") != Some("assistant") {
            continue;
        }
        match json_text(message, "stopReason") {
            Some("aborted") => {
                return Some(AssistantStop {
                    aborted: true,
                    error: None,
                })
            }
            Some("error") => {
                let error = match json_text(message, "errorMessage") {
                    Some(error) if !error.is_empty() => error.to_string(),
                    _ => "Provider returned an error".to_string(),
                };
                return Some(AssistantStop {
                    aborted: false,
                    error: Some(error),
                });
            }
            _ => return None,
        }
    }
    None
}

/// `messageText()`: a message's content string, or its text blocks joined with no separator.
pub fn message_text(message: &JsonValue) -> String {
    match json_field(message, "content") {
        Some(JsonValue::Text(text)) => text.trim().to_string(),
        Some(JsonValue::Array(blocks)) => blocks
            .iter()
            .map(|block| {
                if json_text(block, "type") == Some("text") {
                    json_text(block, "text").unwrap_or("")
                } else {
                    ""
                }
            })
            .collect::<Vec<&str>>()
            .join("")
            .trim()
            .to_string(),
        _ => String::new(),
    }
}

fn content_has_tool_call(message: &JsonValue) -> bool {
    match json_array(message, "content") {
        Some(blocks) => blocks
            .iter()
            .any(|block| json_text(block, "type") == Some("toolCall")),
        None => false,
    }
}

/// `runResultText()`: a run's report — the text of every assistant message the run appended
/// (entries from `from` on) that ended its turn without tool calls, in order. A steer that
/// reaches the child while it writes its answer starts another turn after it, and that
/// turn's reply alone would replace the report (#1726). A `context_edit` with no replacement
/// drops a message, one with a replacement rewrites its content, the latest edit winning.
/// The run's last message counts however it ended, so a stopped or limited run keeps its
/// partial output.
pub fn run_result_text(entries: Option<&[JsonValue]>, from: usize) -> Option<String> {
    let entries = entries?;
    let run_entries: &[JsonValue] = if from >= entries.len() {
        &[]
    } else {
        &entries[from..]
    };
    // An edit always follows its target, so the run's own range holds every edit of its
    // messages.
    let mut edits: Vec<(&str, Option<&JsonValue>)> = Vec::new();
    for entry in run_entries {
        if json_text(entry, "type") != Some("context_edit") {
            continue;
        }
        let Some(target) = json_text(entry, "targetId") else {
            continue;
        };
        let replacement = match json_field(entry, "replacement") {
            None | Some(JsonValue::Null) => None,
            Some(replacement) => Some(replacement),
        };
        match edits.iter_mut().find(|(id, _)| *id == target) {
            Some((_, existing)) => *existing = replacement,
            None => edits.push((target, replacement)),
        }
    }
    let mut messages: Vec<JsonValue> = Vec::new();
    for entry in run_entries {
        if json_text(entry, "type") != Some("message") {
            continue;
        }
        let Some(message) = json_field(entry, "message") else {
            continue;
        };
        if json_text(message, "role") != Some("assistant") {
            continue;
        }
        let id = json_text(entry, "id").unwrap_or("");
        match edits.iter().find(|(target, _)| *target == id) {
            None => messages.push(message.clone()),
            Some((_, None)) => {}
            Some((_, Some(replacement))) => {
                let content = match json_field(replacement, "content") {
                    Some(JsonValue::Text(text)) => JsonValue::Array(vec![JsonValue::Object(vec![
                        ("type".to_string(), JsonValue::Text("text".to_string())),
                        ("text".to_string(), JsonValue::Text(text.clone())),
                    ])]),
                    Some(content) => content.clone(),
                    None => JsonValue::Null,
                };
                let mut rewritten = match message {
                    JsonValue::Object(fields) => fields.clone(),
                    _ => Vec::new(),
                };
                match rewritten.iter_mut().find(|(key, _)| key == "content") {
                    Some((_, existing)) => *existing = content,
                    None => rewritten.push(("content".to_string(), content)),
                }
                messages.push(JsonValue::Object(rewritten));
            }
        }
    }
    let mut last = messages.len() as i64 - 1;
    // `getLastAssistantText()` passes over a request stopped before any output.
    while last >= 0 {
        let message = &messages[last as usize];
        let stopped_without_output = json_text(message, "stopReason") == Some("aborted")
            && json_array(message, "content").is_some_and(|blocks| blocks.is_empty());
        if !stopped_without_output {
            break;
        }
        last -= 1;
    }
    let mut texts: Vec<String> = Vec::new();
    for (index, message) in messages.iter().enumerate() {
        let stop_reason = json_text(message, "stopReason");
        let answer = index as i64 == last
            || (stop_reason != Some("error")
                && stop_reason != Some("aborted")
                && !content_has_tool_call(message));
        if !answer {
            continue;
        }
        let text = message_text(message);
        if !text.is_empty() {
            texts.push(text);
        }
    }
    if texts.is_empty() {
        None
    } else {
        Some(texts.join("\n\n"))
    }
}

/// `turnLimitError()`: the error a run that used up its turns gives.
pub fn turn_limit_error(turn_limit: u64, undelivered: &[String]) -> String {
    let error = format!(
        "Subagent reached its turn limit ({}) without completing the task.",
        turn_limit
    );
    if undelivered.is_empty() {
        return error;
    }
    let lines: Vec<String> = undelivered
        .iter()
        .map(|text| format!("- {}", text))
        .collect();
    format!(
        "{} These queued messages were not delivered:\n{}",
        error,
        lines.join("\n")
    )
}

/// `settleOrphanedSubagentStatus()`: a run left `running` or `queued` by a process that
/// stopped mid-run was interrupted.
pub fn settle_orphaned_subagent_status(status: SubagentStatus) -> SubagentStatus {
    match status {
        SubagentStatus::Running | SubagentStatus::Queued => SubagentStatus::Interrupted,
        other => other,
    }
}

/// `settleOrphanedRun()`: a persisted `running`/`queued` status reaching `get()` without a
/// run in the map was left by a process that stopped mid-run and will never be finished.
pub fn settle_orphaned_run(run: &SubagentRun) -> SubagentRun {
    SubagentRun {
        status: run.status.map(settle_orphaned_subagent_status),
        ..run.clone()
    }
}

/// `StoredSubagentExecution`: a run in the process's map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StoredRun {
    pub run: SubagentRun,
    pub abort_requested: bool,
    /// Set once the turn limit ends the run; later steering is refused instead of starting
    /// another turn.
    pub turn_limit_reached: bool,
    /// Set once the run has used its turns (`turn_count >= max_turns`).
    pub turns_used: bool,
    /// Set while the run waits for the child's MCP servers.
    pub mcp_waiting: bool,
    /// When this run (or resume) entered the run map, for the debug panel.
    pub dispatched_at: Option<f64>,
}

/// A run's completion `notifyParent()` is delivering; `since` is absent on one added before
/// a hot reload.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParentNotification {
    pub session_id: String,
    pub parent_session_id: String,
    pub completed_at: Option<String>,
    pub since: Option<f64>,
}

/// `dropSubagentRun()`: take a run out of the map unless a newer run of that session took
/// its place. `identity` is the stored run the caller holds; the answer is whether it was
/// still the session's.
pub fn drop_subagent_run(
    runs: &mut Vec<(String, StoredRun)>,
    session_id: &str,
    identity: &StoredRun,
) -> bool {
    match runs.iter().position(|(id, _)| id == session_id) {
        Some(index) if runs[index].1 == *identity => {
            runs.remove(index);
            true
        }
        _ => false,
    }
}

/// `getSubagentRuns()` lookups the runtime asks for.
pub fn stored_run<'a>(runs: &'a [(String, StoredRun)], session_id: &str) -> Option<&'a StoredRun> {
    runs.iter()
        .find(|(id, _)| id == session_id)
        .map(|(_, stored)| stored)
}

/// `getLiveSubagentStatus()`: the status of a run this process still holds.
pub fn get_live_subagent_status(
    runs: &[(String, StoredRun)],
    session_id: &str,
) -> Option<SubagentStatus> {
    stored_run(runs, session_id).and_then(|stored| stored.run.status)
}

/// `unsettledSubagentRuns()`: runs that can still start a turn in their parent — those in
/// the run map, and notifications not yet delivered whose result the parent has not
/// collected with `get_subagent_result`.
pub fn unsettled_subagent_runs(
    runs: &[(String, StoredRun)],
    notifications: &[ParentNotification],
    consumed: &[(String, String)],
) -> Vec<ParentNotification> {
    let mut unsettled: Vec<ParentNotification> = Vec::new();
    for (_, stored) in runs {
        let run = &stored.run;
        unsettled.push(ParentNotification {
            session_id: run.session_id.clone(),
            parent_session_id: run.parent_session_id.clone(),
            completed_at: run.completed_at.clone(),
            since: None,
        });
    }
    for notification in notifications {
        let collected = match &notification.completed_at {
            None => false,
            Some(completed_at) => consumed
                .iter()
                .any(|(id, at)| id == &notification.session_id && at == completed_at),
        };
        if collected {
            continue;
        }
        unsettled.push(notification.clone());
    }
    unsettled
}

/// `subagentFamily()`: `session_id` and every session under it, at any depth, by the rows'
/// direct parents. `runs` are `(sessionId, parentSessionId)` pairs.
pub fn subagent_family(session_id: &str, runs: &[(String, String)]) -> Vec<String> {
    let mut family: Vec<String> = vec![session_id.to_string()];
    loop {
        let mut grew = false;
        for (child, parent) in runs {
            if !family.iter().any(|id| id == parent) || family.iter().any(|id| id == child) {
                continue;
            }
            family.push(child.clone());
            grew = true;
        }
        if !grew {
            return family;
        }
    }
}


/// `hasUnsettledSubagentRun()`: whether a subagent run under this session, at any depth, is
/// still unsettled — its end can start a turn there.
pub fn has_unsettled_subagent_run(
    session_id: &str,
    runs: &[(String, StoredRun)],
    notifications: &[ParentNotification],
    consumed: &[(String, String)],
) -> bool {
    let unsettled = unsettled_subagent_runs(runs, notifications, consumed);
    let pairs: Vec<(String, String)> = unsettled
        .iter()
        .map(|run| (run.session_id.clone(), run.parent_session_id.clone()))
        .collect();
    subagent_family(session_id, &pairs).len() > 1
}

/// `DebugSubagentRun`: a run row of the debug panel — states, flags and times only, never a
/// task, a result, an error or a path.
#[derive(Clone, Debug, PartialEq)]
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

/// `DebugParentNotification`.
#[derive(Clone, Debug, PartialEq)]
pub struct DebugParentNotification {
    pub session_id: String,
    pub parent_session_id: String,
    pub since: Option<f64>,
}

/// `subagentDebugSnapshot()`'s answer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DebugSnapshot {
    pub runs: Vec<DebugSubagentRun>,
    pub notifications: Vec<DebugParentNotification>,
}

/// `subagentDebugSnapshot()`: the run map and the parent notifications for the debug panel —
/// every row, or with a session id the rows under it at any depth. It reads the tables as
/// they are: nothing is created, cancelled or aborted.
pub fn subagent_debug_snapshot(
    session_id: Option<&str>,
    stored: &[(String, StoredRun)],
    pending: &[ParentNotification],
) -> DebugSnapshot {
    let mut pairs: Vec<(String, String)> = stored
        .iter()
        .map(|(_, entry)| (entry.run.session_id.clone(), entry.run.parent_session_id.clone()))
        .collect();
    pairs.extend(
        pending
            .iter()
            .map(|row| (row.session_id.clone(), row.parent_session_id.clone())),
    );
    let family = session_id.map(|session_id| subagent_family(session_id, &pairs));
    let under = |parent: &str| match &family {
        None => true,
        Some(family) => family.iter().any(|id| id == parent),
    };
    DebugSnapshot {
        runs: stored
            .iter()
            .filter(|(_, entry)| under(&entry.run.parent_session_id))
            .map(|(_, entry)| DebugSubagentRun {
                session_id: entry.run.session_id.clone(),
                parent_session_id: entry.run.parent_session_id.clone(),
                status: entry
                    .run
                    .status
                    .map(|status| status.as_str().to_string())
                    .unwrap_or_else(|| "unknown".to_string()),
                profile: Some(entry.run.profile.clone()).filter(|profile| !profile.is_empty()),
                background: entry.run.run_in_background,
                resumed: entry.run.resumed,
                dispatched_at: entry.dispatched_at,
                abort_requested: entry.abort_requested,
                mcp_waiting: entry.mcp_waiting,
            })
            .collect(),
        notifications: pending
            .iter()
            .filter(|row| under(&row.parent_session_id))
            .map(|row| DebugParentNotification {
                session_id: row.session_id.clone(),
                parent_session_id: row.parent_session_id.clone(),
                since: row.since,
            })
            .collect(),
    }
}

/// `getSessionIdsWithUnsettledSubagentRuns()`: every session `has_unsettled_subagent_run()`
/// holds for — the parents of the unsettled runs.
pub fn session_ids_with_unsettled_subagent_runs(
    runs: &[(String, StoredRun)],
    notifications: &[ParentNotification],
    consumed: &[(String, String)],
) -> Vec<String> {
    let mut ids: Vec<String> = Vec::new();
    for run in unsettled_subagent_runs(runs, notifications, consumed) {
        if !ids.contains(&run.parent_session_id) {
            ids.push(run.parent_session_id);
        }
    }
    ids
}

/// `markResultConsumed()`: a run's terminal result was collected. A terminal run without
/// `completedAt` (interrupted) never notifies, so there is nothing to drop.
pub fn mark_result_consumed(consumed: &mut Vec<(String, String)>, run: &SubagentRun) {
    let Some(completed_at) = &run.completed_at else {
        return;
    };
    match consumed
        .iter_mut()
        .find(|(id, _)| id == &run.session_id)
    {
        Some((_, existing)) => *existing = completed_at.clone(),
        None => consumed.push((run.session_id.clone(), completed_at.clone())),
    }
}

/// `takeResultConsumed()`: take the mark only when it names this very run; a mark left by
/// an earlier run is ignored.
pub fn take_result_consumed(consumed: &mut Vec<(String, String)>, run: &SubagentRun) -> bool {
    let Some(completed_at) = &run.completed_at else {
        return false;
    };
    let Some(index) = consumed
        .iter()
        .position(|(id, at)| id == &run.session_id && at == completed_at)
    else {
        return false;
    };
    consumed.remove(index);
    true
}

/// `parentNotificationMessage()`: the parent's copy of a run's completion. pi delivers it
/// as a `custom` message, adding the `role: "custom"` the transcript then carries.
pub fn parent_notification_message(run: &SubagentRun) -> JsonValue {
    JsonValue::Object(vec![
        (
            "customType".to_string(),
            JsonValue::Text(PARENT_NOTIFICATION_TYPE.to_string()),
        ),
        (
            "content".to_string(),
            JsonValue::Text(subagent_notification_text(run)),
        ),
        ("display".to_string(), JsonValue::Bool(true)),
        ("details".to_string(), subagent_tool_details(run)),
    ])
}

/// `isParentNotificationFor()`: whether a message is this run's notification — the details
/// name the run, as the consumed mark does.
pub fn is_parent_notification_for(message: &JsonValue, run: &SubagentRun) -> bool {
    if json_text(message, "role") != Some("custom") {
        return false;
    }
    if json_text(message, "customType") != Some(PARENT_NOTIFICATION_TYPE) {
        return false;
    }
    let Some(details) = json_field(message, "details") else {
        return false;
    };
    let completed_at = match json_field(details, "completedAt") {
        Some(JsonValue::Text(at)) => Some(at.as_str()),
        _ => None,
    };
    json_text(details, "sessionId") == Some(run.session_id.as_str())
        && completed_at == run.completed_at.as_deref()
}

/// `canSteerAfterTurn()`: whether pi takes a steer queued at this `turn_end` before the
/// parent's next model call. It does not after an error or aborted response, nor once Stop
/// aborted the parent, nor into a parent that is itself a subagent and has used its turns
/// (`max_turns`): a steer there would start a turn past the limit.
pub fn can_steer_after_turn(
    stop_reason: Option<&str>,
    parent_aborted: bool,
    parent_has_queued_messages: bool,
    stored: Option<&StoredRun>,
) -> bool {
    if stop_reason == Some("error") || stop_reason == Some("aborted") {
        return false;
    }
    if parent_aborted {
        return false;
    }
    if parent_has_queued_messages {
        return false;
    }
    !stored.is_some_and(|stored| stored.turn_limit_reached || stored.turns_used)
}

/// A model as the runtime knows it: `provider/id`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelRef {
    pub provider: String,
    pub id: String,
}

/// `ModelRuntime` (the parts these rules read).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelRuntimeView {
    pub models: Vec<ModelRef>,
}

impl ModelRuntimeView {
    pub fn new(models: Vec<ModelRef>) -> Self {
        Self { models }
    }

    pub fn get_model(&self, provider: &str, id: &str) -> Option<ModelRef> {
        self.models
            .iter()
            .find(|model| model.provider == provider && model.id == id)
            .cloned()
    }

    pub fn get_models(&self) -> Vec<ModelRef> {
        self.models.clone()
    }
}

/// `findSubagentModel()`: `provider/modelId` is a hint, as in pi's `--model`: the whole text
/// may also be one provider's own id that contains a slash.
pub fn find_subagent_model(
    runtime: &ModelRuntimeView,
    reference: &str,
) -> Result<Option<ModelRef>, String> {
    let named = match reference.find('/') {
        Some(slash) if slash > 0 => {
            runtime.get_model(&reference[..slash], &reference[slash + 1..])
        }
        _ => None,
    };
    if named.is_some() {
        return Ok(named);
    }
    let matches: Vec<ModelRef> = runtime
        .get_models()
        .into_iter()
        .filter(|model| model.id == reference)
        .collect();
    if matches.len() > 1 {
        return Err(format!(
            "Subagent model is ambiguous; use provider/modelId: {}",
            reference
        ));
    }
    Ok(matches.into_iter().next())
}

/// `parseSubagentModel()`: a model reference as pi's `--model` reads it — `provider/modelId`
/// or a bare id, optionally followed by `:<thinking level>`. The whole reference is tried
/// first, so an id that itself contains a colon still matches.
pub fn parse_subagent_model(
    runtime: &ModelRuntimeView,
    value: Option<&str>,
) -> Result<Option<(ModelRef, Option<String>)>, String> {
    let Some(requested) = value.map(|value| value.trim()).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };
    if let Some(exact) = find_subagent_model(runtime, requested)? {
        return Ok(Some((exact, None)));
    }
    if let Some(colon) = requested.rfind(':') {
        if colon > 0 {
            let level = &requested[colon + 1..];
            if is_thinking_level(level) {
                if let Some(model) = find_subagent_model(runtime, &requested[..colon])? {
                    return Ok(Some((model, Some(level.to_string()))));
                }
            }
        }
    }
    Err(format!("Subagent model not found: {}", requested))
}

/// `expectedSubagentModel()`: the model the child is expected to run (the call's, else the
/// profile's, else the parent's), looked up early to size `input_files`. It never throws.
pub fn expected_subagent_model(
    runtime: &ModelRuntimeView,
    call_model: Option<&str>,
    profile_model: Option<&str>,
    parent_model: Option<&ModelRef>,
) -> Option<ModelRef> {
    let reference = match call_model.map(|value| value.trim()).filter(|value| !value.is_empty()) {
        Some(reference) => Some(reference),
        None => profile_model
            .map(|value| value.trim())
            .filter(|value| !value.is_empty()),
    };
    match reference {
        Some(reference) => match parse_subagent_model(runtime, Some(reference)) {
            Ok(Some((model, _))) => Some(model),
            _ => None,
        },
        None => parent_model.cloned(),
    }
}

/// `refuseWriteCapableChild()`: a session pinned to a read-only tool selection (the
/// Read-only preset) keeps `Agent`, so it refuses a child whose tools can write files or run
/// commands: the child would do what the pin keeps the parent from doing.
pub fn refuse_write_capable_child(
    selection: Option<&[String]>,
    name: &str,
    child_tools: &[String],
) -> Result<(), String> {
    let names: Vec<String> = selection.map(|tools| tools.to_vec()).unwrap_or_default();
    if !is_read_only_selection(Some(&names)) {
        return Ok(());
    }
    let writing: Vec<&str> = child_tools
        .iter()
        .map(String::as_str)
        .filter(|name| is_write_capable_tool(name))
        .collect();
    if writing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "This session uses a read-only tool selection, so it cannot run the \"{}\" subagent, whose tools can change files or run commands ({}). Use a read-only profile such as \"explore\" or \"plan\", or switch the session to a preset that allows changes.",
        name,
        writing.join(", ")
    ))
}

/// `refuseReadOnlyWorktreeIsolation()`: worktree isolation creates a new git branch and
/// checkout on disk, mutating the repository even when the child profile itself only has
/// read-only tools.
pub fn refuse_read_only_worktree_isolation(selection: Option<&[String]>) -> Result<(), String> {
    let names: Vec<String> = selection.map(|tools| tools.to_vec()).unwrap_or_default();
    if !is_read_only_selection(Some(&names)) {
        return Ok(());
    }
    Err("This session uses a read-only tool selection, so it cannot create a git worktree for an isolated subagent. Omit isolation: \"worktree\", or switch the session to a preset that allows changes.".to_string())
}

// TODO(untranslated): the SDK — `createSubagentController()`'s dispatch (`registerSession`,
// `reopenSession`, the queue's promises, `prepareMcpForRun`), `installTurnLimiter()`'s
// `end`/steering hooks, `persistChildSession()`/`recordResult()`/`childModelRuntime()`,
// `parentContextText()`'s `buildSessionContext()` call (the clipping itself is
// `subagent_prompt.rs`), and the global maps (`__piSubagentRuns`, `__piSubagentQueue`,
// `__piSubagentConsumedResults`, `__piSubagentParentNotifications`) — the host owns them and
// calls the rules above.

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

    fn message(id: &str, role: &str, stop: &str, content: JsonValue) -> JsonValue {
        object(vec![
            ("type", text("message")),
            ("id", text(id)),
            (
                "message",
                object(vec![
                    ("role", text(role)),
                    ("stopReason", text(stop)),
                    ("content", content),
                ]),
            ),
        ])
    }

    fn texts(parts: &[&str]) -> JsonValue {
        JsonValue::Array(
            parts
                .iter()
                .map(|part| object(vec![("type", text("text")), ("text", text(part))]))
                .collect(),
        )
    }

    fn run(status: SubagentStatus) -> SubagentRun {
        SubagentRun {
            session_id: "child".to_string(),
            parent_session_id: "parent".to_string(),
            profile: "general-purpose".to_string(),
            status: Some(status),
            ..Default::default()
        }
    }

    #[test]
    fn the_last_assistant_message_says_how_the_request_ended() {
        let entries = vec![
            message("a", "user", "stop", texts(&["hi"])),
            message("b", "assistant", "stop", texts(&["answer"])),
        ];
        assert_eq!(last_assistant_stop(Some(&entries)), None);
        // Aborted: the run was stopped from the child's own chat.
        let aborted = vec![message("b", "assistant", "aborted", texts(&[]))];
        assert_eq!(
            last_assistant_stop(Some(&aborted)),
            Some(AssistantStop {
                aborted: true,
                error: None
            })
        );
        // An error carries pi's message, or a plain one.
        let failed = vec![object(vec![
            ("type", text("message")),
            (
                "message",
                object(vec![
                    ("role", text("assistant")),
                    ("stopReason", text("error")),
                    ("errorMessage", text("provider said no")),
                ]),
            ),
        ])];
        assert_eq!(
            last_assistant_stop(Some(&failed)),
            Some(AssistantStop {
                aborted: false,
                error: Some("provider said no".to_string())
            })
        );
        let plain = vec![object(vec![
            ("type", text("message")),
            (
                "message",
                object(vec![
                    ("role", text("assistant")),
                    ("stopReason", text("error")),
                    ("errorMessage", text("")),
                ]),
            ),
        ])];
        assert_eq!(
            last_assistant_stop(Some(&plain)).unwrap().error.as_deref(),
            Some("Provider returned an error")
        );
        assert_eq!(last_assistant_stop(None), None);
        // Only the newest assistant message counts.
        let mixed = vec![
            object(vec![
                ("type", text("message")),
                (
                    "message",
                    object(vec![
                        ("role", text("assistant")),
                        ("stopReason", text("error")),
                    ]),
                ),
            ]),
            message("c", "assistant", "stop", texts(&["fine"])),
        ];
        assert_eq!(last_assistant_stop(Some(&mixed)), None);
    }

    #[test]
    fn a_messages_text_is_its_string_or_its_text_blocks() {
        assert_eq!(
            message_text(&object(vec![("content", text("  hi  "))])),
            "hi"
        );
        assert_eq!(
            message_text(&object(vec![(
                "content",
                JsonValue::Array(vec![
                    object(vec![("type", text("text")), ("text", text("a"))]),
                    object(vec![("type", text("image"))]),
                    object(vec![("type", text("text")), ("text", text("b"))]),
                ])
            )])),
            "ab"
        );
        assert_eq!(message_text(&object(vec![("content", text("   "))])), "");
        assert_eq!(message_text(&object(Vec::new())), "");
    }

    #[test]
    fn the_report_is_the_answering_turns_text() {
        let entries = vec![
            message("a", "user", "stop", texts(&["question"])),
            // A turn that called a tool is no answer.
            message(
                "b",
                "assistant",
                "stop",
                JsonValue::Array(vec![object(vec![("type", text("toolCall"))])]),
            ),
            message("c", "assistant", "stop", texts(&["first answer"])),
            message("d", "assistant", "stop", texts(&["second answer"])),
        ];
        assert_eq!(
            run_result_text(Some(&entries), 1).as_deref(),
            Some("first answer\n\nsecond answer")
        );
        // From the start, the user message is no assistant message.
        assert_eq!(
            run_result_text(Some(&entries), 0).as_deref(),
            Some("first answer\n\nsecond answer")
        );
        // Nothing appended: no report.
        assert_eq!(run_result_text(Some(&entries), 4), None);
        assert_eq!(run_result_text(None, 0), None);
        // The last message counts however it ended.
        let stopped = vec![message("a", "assistant", "error", texts(&["partial"]))];
        assert_eq!(run_result_text(Some(&stopped), 0).as_deref(), Some("partial"));
        // A request stopped before any output is passed over.
        let passed_over = vec![
            message("a", "assistant", "stop", texts(&["answer"])),
            message("b", "assistant", "aborted", JsonValue::Array(Vec::new())),
        ];
        assert_eq!(
            run_result_text(Some(&passed_over), 0).as_deref(),
            Some("answer")
        );
    }

    #[test]
    fn a_context_edit_drops_or_rewrites_a_message() {
        let entries = vec![
            message("a", "assistant", "stop", texts(&["draft"])),
            object(vec![
                ("type", text("context_edit")),
                ("targetId", text("a")),
                ("replacement", object(vec![("content", text("final"))])),
            ]),
        ];
        assert_eq!(run_result_text(Some(&entries), 0).as_deref(), Some("final"));
        // A null replacement drops the message.
        let dropped = vec![
            message("a", "assistant", "stop", texts(&["draft"])),
            object(vec![
                ("type", text("context_edit")),
                ("targetId", text("a")),
                ("replacement", JsonValue::Null),
            ]),
        ];
        assert_eq!(run_result_text(Some(&dropped), 0), None);
        // The latest edit wins.
        let twice = vec![
            message("a", "assistant", "stop", texts(&["draft"])),
            object(vec![
                ("type", text("context_edit")),
                ("targetId", text("a")),
                ("replacement", object(vec![("content", text("one"))])),
            ]),
            object(vec![
                ("type", text("context_edit")),
                ("targetId", text("a")),
                ("replacement", object(vec![("content", text("two"))])),
            ]),
        ];
        assert_eq!(run_result_text(Some(&twice), 0).as_deref(), Some("two"));
    }

    #[test]
    fn the_turn_limit_error_lists_what_was_not_delivered() {
        assert_eq!(
            turn_limit_error(3, &[]),
            "Subagent reached its turn limit (3) without completing the task."
        );
        assert_eq!(
            turn_limit_error(3, &["do this".to_string(), "and that".to_string()]),
            "Subagent reached its turn limit (3) without completing the task. These queued messages were not delivered:\n- do this\n- and that"
        );
    }

    #[test]
    fn an_orphaned_run_reads_as_interrupted() {
        assert_eq!(
            settle_orphaned_subagent_status(SubagentStatus::Running),
            SubagentStatus::Interrupted
        );
        assert_eq!(
            settle_orphaned_subagent_status(SubagentStatus::Queued),
            SubagentStatus::Interrupted
        );
        assert_eq!(
            settle_orphaned_subagent_status(SubagentStatus::Completed),
            SubagentStatus::Completed
        );
        let settled = settle_orphaned_run(&run(SubagentStatus::Running));
        assert_eq!(settled.status, Some(SubagentStatus::Interrupted));
        // The rest of the row is kept.
        assert_eq!(settled.session_id, "child");
    }

    fn stored(session_id: &str, parent: &str, completed_at: Option<&str>) -> StoredRun {
        StoredRun {
            run: SubagentRun {
                session_id: session_id.to_string(),
                parent_session_id: parent.to_string(),
                completed_at: completed_at.map(|at| at.to_string()),
                profile: "general-purpose".to_string(),
                status: Some(SubagentStatus::Completed),
                ..Default::default()
            },
            ..Default::default()
        }
    }

    #[test]
    fn a_run_leaves_the_map_only_as_the_same_run() {
        let first = stored("child", "parent", None);
        let mut runs = vec![("child".to_string(), first.clone())];
        // A newer run of the same session took its place: nothing is dropped.
        let newer = stored("child", "parent", Some("2026-01-02"));
        runs = vec![("child".to_string(), newer.clone())];
        assert!(!drop_subagent_run(&mut runs, "child", &first));
        assert_eq!(runs.len(), 1);
        // The stored run itself goes.
        assert!(drop_subagent_run(&mut runs, "child", &newer));
        assert!(runs.is_empty());
        assert!(!drop_subagent_run(&mut runs, "child", &newer));
        assert_eq!(get_live_subagent_status(&[], "child"), None);
    }

    #[test]
    fn a_family_is_found_at_any_depth() {
        let pairs = vec![
            ("a".to_string(), "root".to_string()),
            ("b".to_string(), "a".to_string()),
            ("c".to_string(), "b".to_string()),
            ("other".to_string(), "elsewhere".to_string()),
        ];
        assert_eq!(
            subagent_family("root", &pairs),
            vec!["root".to_string(), "a".to_string(), "b".to_string(), "c".to_string()]
        );
        assert_eq!(subagent_family("c", &pairs), vec!["c".to_string()]);
        assert_eq!(subagent_family("nope", &pairs), vec!["nope".to_string()]);
    }

    #[test]
    fn an_unsettled_run_holds_its_parents_event_stream() {
        // A run in the map is unsettled, whatever its state.
        let runs = vec![("child".to_string(), stored("child", "parent", None))];
        assert!(has_unsettled_subagent_run("parent", &runs, &[], &[]));
        // "root" is nobody's parent here, so nothing is unsettled under it.
        assert!(!has_unsettled_subagent_run("root", &runs, &[], &[]));
        assert!(!has_unsettled_subagent_run("other", &runs, &[], &[]));
        // A delivered notification is settled once its result was collected.
        let notifications = vec![ParentNotification {
            session_id: "child".to_string(),
            parent_session_id: "parent".to_string(),
            completed_at: Some("2026-01-02".to_string()),
            since: Some(1.0),
        }];
        assert!(has_unsettled_subagent_run("parent", &[], &notifications, &[]));
        let consumed = vec![("child".to_string(), "2026-01-02".to_string())];
        assert!(!has_unsettled_subagent_run("parent", &[], &notifications, &consumed));
        // A mark naming another run leaves the notification unsettled.
        let stale = vec![("child".to_string(), "2026-01-01".to_string())];
        assert!(has_unsettled_subagent_run("parent", &[], &notifications, &stale));
        // A notification without a completion never matches a mark.
        let running = vec![ParentNotification {
            session_id: "child".to_string(),
            parent_session_id: "parent".to_string(),
            completed_at: None,
            since: None,
        }];
        assert!(has_unsettled_subagent_run("parent", &[], &running, &consumed));
        // The ids that hold a stream.
        let runs = vec![("child".to_string(), stored("child", "parent", None))];
        assert_eq!(
            session_ids_with_unsettled_subagent_runs(&runs, &notifications, &consumed),
            vec!["parent".to_string()]
        );
    }

    #[test]
    fn a_consumed_mark_names_the_run() {
        let mut consumed: Vec<(String, String)> = Vec::new();
        let mut completed = run(SubagentStatus::Completed);
        // A run without a completion never notifies: nothing is marked.
        mark_result_consumed(&mut consumed, &completed);
        assert!(consumed.is_empty());
        completed.completed_at = Some("2026-01-02".to_string());
        mark_result_consumed(&mut consumed, &completed);
        assert_eq!(consumed, vec![("child".to_string(), "2026-01-02".to_string())]);
        // A resumed run of the same session replaces the mark.
        completed.completed_at = Some("2026-01-03".to_string());
        mark_result_consumed(&mut consumed, &completed);
        assert_eq!(consumed, vec![("child".to_string(), "2026-01-03".to_string())]);
        // Taking it needs this very run.
        let mut earlier = completed.clone();
        earlier.completed_at = Some("2026-01-02".to_string());
        assert!(!take_result_consumed(&mut consumed, &earlier));
        assert!(take_result_consumed(&mut consumed, &completed));
        assert!(consumed.is_empty());
        assert!(!take_result_consumed(&mut consumed, &completed));
    }

    #[test]
    fn the_notification_message_names_its_run() {
        let mut completed = run(SubagentStatus::Completed);
        completed.result = Some("report".to_string());
        completed.completed_at = Some("2026-01-02".to_string());
        // pi adds the role when it delivers the message.
        let delivered = parent_notification_message(&completed);
        let mut fields = match &delivered {
            JsonValue::Object(fields) => fields.clone(),
            _ => unreachable!(),
        };
        fields.insert(0, ("role".to_string(), text("custom")));
        let message = JsonValue::Object(fields);
        assert_eq!(
            json_text(&message, "customType"),
            Some(PARENT_NOTIFICATION_TYPE)
        );
        assert_eq!(json_field(&message, "display"), Some(&JsonValue::Bool(true)));
        assert!(is_parent_notification_for(&message, &completed));
        // Another run, or an earlier run of the same session, is not this notification.
        let mut other = completed.clone();
        other.session_id = "other".to_string();
        assert!(!is_parent_notification_for(&message, &other));
        let mut earlier = completed.clone();
        earlier.completed_at = Some("2026-01-01".to_string());
        assert!(!is_parent_notification_for(&message, &earlier));
        // Anything that is not a custom message is not it.
        let user_message = object(vec![("role", text("user"))]);
        assert!(!is_parent_notification_for(&user_message, &completed));
    }

    #[test]
    fn a_steer_is_taken_only_after_a_finished_turn() {
        assert!(can_steer_after_turn(Some("stop"), false, false, None));
        assert!(can_steer_after_turn(Some("length"), false, false, None));
        // An error or aborted response ends the run.
        assert!(!can_steer_after_turn(Some("error"), false, false, None));
        assert!(!can_steer_after_turn(Some("aborted"), false, false, None));
        // Stop aborted the parent.
        assert!(!can_steer_after_turn(Some("stop"), true, false, None));
        // An earlier queued message goes first.
        assert!(!can_steer_after_turn(Some("stop"), false, true, None));
        // A subagent parent past its turn limit takes no steer.
        let mut limited = stored("parent", "root", None);
        limited.turn_limit_reached = true;
        assert!(!can_steer_after_turn(Some("stop"), false, false, Some(&limited)));
        let mut used = stored("parent", "root", None);
        used.turns_used = true;
        assert!(!can_steer_after_turn(Some("stop"), false, false, Some(&used)));
        let free = stored("parent", "root", None);
        assert!(can_steer_after_turn(Some("stop"), false, false, Some(&free)));
    }

    fn runtime() -> ModelRuntimeView {
        ModelRuntimeView::new(vec![
            ModelRef {
                provider: "anthropic".to_string(),
                id: "sonnet".to_string(),
            },
            ModelRef {
                provider: "zai".to_string(),
                id: "glm-5".to_string(),
            },
            ModelRef {
                provider: "openrouter".to_string(),
                id: "anthropic/sonnet".to_string(),
            },
        ])
    }

    #[test]
    fn a_model_reference_is_provider_id_or_a_bare_id() {
        let runtime = runtime();
        assert_eq!(
            find_subagent_model(&runtime, "anthropic/sonnet").unwrap(),
            Some(ModelRef {
                provider: "anthropic".to_string(),
                id: "sonnet".to_string()
            })
        );
        // A bare id matches by id.
        assert_eq!(
            find_subagent_model(&runtime, "glm-5").unwrap().unwrap().provider,
            "zai"
        );
        // A provider's own id that contains a slash is found whole.
        assert_eq!(
            find_subagent_model(&runtime, "anthropic/sonnet").unwrap(),
            Some(ModelRef {
                provider: "anthropic".to_string(),
                id: "sonnet".to_string()
            })
        );
        assert_eq!(find_subagent_model(&runtime, "nope").unwrap(), None);
        // A reference is parsed with its thinking level.
        assert_eq!(
            parse_subagent_model(&runtime, Some(" anthropic/sonnet:high "))
                .unwrap()
                .unwrap()
                .1
                .as_deref(),
            Some("high")
        );
        assert_eq!(
            parse_subagent_model(&runtime, Some("glm-5")).unwrap().unwrap().1,
            None
        );
        assert_eq!(parse_subagent_model(&runtime, None).unwrap(), None);
        assert_eq!(parse_subagent_model(&runtime, Some("   ")).unwrap(), None);
        assert_eq!(
            parse_subagent_model(&runtime, Some("missing")).unwrap_err(),
            "Subagent model not found: missing"
        );
        // A colon suffix that is no thinking level never matches.
        assert_eq!(
            parse_subagent_model(&runtime, Some("glm-5:extreme")).unwrap_err(),
            "Subagent model not found: glm-5:extreme"
        );
        // Two providers offering the same id is ambiguous.
        let ambiguous = ModelRuntimeView::new(vec![
            ModelRef {
                provider: "a".to_string(),
                id: "same".to_string(),
            },
            ModelRef {
                provider: "b".to_string(),
                id: "same".to_string(),
            },
        ]);
        assert_eq!(
            find_subagent_model(&ambiguous, "same").unwrap_err(),
            "Subagent model is ambiguous; use provider/modelId: same"
        );
        assert_eq!(
            find_subagent_model(&ambiguous, "a/same").unwrap().unwrap().provider,
            "a"
        );
    }

    #[test]
    fn the_expected_model_falls_back_and_never_throws() {
        let runtime = runtime();
        let parent = ModelRef {
            provider: "parent".to_string(),
            id: "model".to_string(),
        };
        // The call's model wins.
        assert_eq!(
            expected_subagent_model(&runtime, Some("glm-5"), Some("anthropic/sonnet"), Some(&parent))
                .unwrap()
                .provider,
            "zai"
        );
        // Then the profile's.
        assert_eq!(
            expected_subagent_model(&runtime, None, Some("anthropic/sonnet"), Some(&parent))
                .unwrap()
                .provider,
            "anthropic"
        );
        // Then the parent's.
        assert_eq!(
            expected_subagent_model(&runtime, None, None, Some(&parent))
                .unwrap()
                .provider,
            "parent"
        );
        // A reference this lookup misses leaves no model.
        assert_eq!(
            expected_subagent_model(&runtime, Some("missing"), None, Some(&parent)),
            None
        );
        assert_eq!(expected_subagent_model(&runtime, None, None, None), None);
    }

    #[test]
    fn a_read_only_pin_refuses_a_child_that_could_change_files() {
        let read_only = vec!["read".to_string(), "grep".to_string()];
        assert_eq!(refuse_write_capable_child(Some(&read_only), "worker", &["read".to_string()]), Ok(()));
        assert_eq!(
            refuse_write_capable_child(
                Some(&read_only),
                "worker",
                &["read".to_string(), "bash".to_string(), "edit".to_string()]
            )
            .unwrap_err(),
            "This session uses a read-only tool selection, so it cannot run the \"worker\" subagent, whose tools can change files or run commands (bash, edit). Use a read-only profile such as \"explore\" or \"plan\", or switch the session to a preset that allows changes."
        );
        // No pin, or a pin that allows changes: nothing is refused.
        assert_eq!(
            refuse_write_capable_child(None, "worker", &["bash".to_string()]),
            Ok(())
        );
        let full = vec!["read".to_string(), "bash".to_string()];
        assert_eq!(
            refuse_write_capable_child(Some(&full), "worker", &["bash".to_string()]),
            Ok(())
        );
        // Worktree isolation is refused under a read-only pin, whatever the child's tools.
        assert_eq!(refuse_read_only_worktree_isolation(Some(&read_only)).unwrap_err(),
            "This session uses a read-only tool selection, so it cannot create a git worktree for an isolated subagent. Omit isolation: \"worktree\", or switch the session to a preset that allows changes.");
        assert_eq!(refuse_read_only_worktree_isolation(Some(&full)), Ok(()));
        assert_eq!(refuse_read_only_worktree_isolation(None), Ok(()));
    }

    #[test]
    fn the_debug_snapshot_shows_states_not_tasks() {
        let mut stored_run = stored("child", "parent", None);
        stored_run.dispatched_at = Some(1_000.0);
        stored_run.abort_requested = true;
        stored_run.mcp_waiting = true;
        let rows = vec![
            ("child".to_string(), stored_run),
            ("other".to_string(), stored("other", "elsewhere", None)),
        ];
        let pending = vec![ParentNotification {
            session_id: "gone".to_string(),
            parent_session_id: "parent".to_string(),
            completed_at: Some("2026-01-02".to_string()),
            since: Some(2_000.0),
        }];
        let snapshot = subagent_debug_snapshot(None, &rows, &pending);
        assert_eq!(snapshot.runs.len(), 2);
        assert_eq!(snapshot.notifications.len(), 1);
        assert_eq!(
            snapshot.runs[0],
            DebugSubagentRun {
                session_id: "child".to_string(),
                parent_session_id: "parent".to_string(),
                status: "completed".to_string(),
                profile: Some("general-purpose".to_string()),
                background: false,
                resumed: false,
                dispatched_at: Some(1_000.0),
                abort_requested: true,
                mcp_waiting: true,
            }
        );
        // A session id keeps only its own family.
        let snapshot = subagent_debug_snapshot(Some("parent"), &rows, &pending);
        assert_eq!(snapshot.runs.len(), 1);
        assert_eq!(snapshot.notifications.len(), 1);
        let snapshot = subagent_debug_snapshot(Some("elsewhere"), &rows, &pending);
        assert_eq!(snapshot.runs.len(), 1);
        assert_eq!(snapshot.runs[0].session_id, "other");
        assert!(snapshot.notifications.is_empty());
    }

    #[test]
    fn the_constants_match_the_source() {
        assert_eq!(SUBAGENT_CONTEXT_LIMIT, 50_000);
        assert_eq!(PARENT_IDLE_POLL_MS, 200);
        assert_eq!(PARENT_NOTIFICATION_TYPE, "pi-web:subagent-notification");
        assert!(CLOSED_BEFORE_RUN.starts_with("Subagent session was closed before its run started."));
        assert!(TURN_LIMIT_INSTRUCTION.starts_with("You have reached your turn limit."));
    }
}

#[cfg(test)]
mod subagent_runtime_depth_tests {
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
    fn a_turn_limit_error_lists_undelivered_messages_in_order() {
        assert_eq!(
            turn_limit_error(5, &[]),
            "Subagent reached its turn limit (5) without completing the task."
        );
        assert_eq!(
            turn_limit_error(2, &["one".into(), "two".into()]),
            "Subagent reached its turn limit (2) without completing the task. These queued messages were not delivered:\n- one\n- two"
        );
    }

    #[test]
    fn only_running_and_queued_become_interrupted() {
        for status in [
            SubagentStatus::Running,
            SubagentStatus::Queued,
        ] {
            assert_eq!(
                settle_orphaned_subagent_status(status),
                SubagentStatus::Interrupted
            );
        }
        for status in [
            SubagentStatus::Starting,
            SubagentStatus::Completed,
            SubagentStatus::Failed,
            SubagentStatus::Aborted,
            SubagentStatus::Interrupted,
        ] {
            assert_eq!(settle_orphaned_subagent_status(status), status);
        }
    }

    #[test]
    fn steering_is_refused_after_an_error_an_abort_or_a_used_turn_limit() {
        let clean = StoredRun::default();
        assert!(can_steer_after_turn(None, false, false, None));
        assert!(can_steer_after_turn(Some("endTurn"), false, false, Some(&clean)));
        assert!(!can_steer_after_turn(Some("error"), false, false, None));
        assert!(!can_steer_after_turn(Some("aborted"), false, false, None));
        assert!(!can_steer_after_turn(None, true, false, None));
        assert!(!can_steer_after_turn(None, false, true, None));
        let reached = StoredRun {
            turn_limit_reached: true,
            ..Default::default()
        };
        assert!(!can_steer_after_turn(None, false, false, Some(&reached)));
        let used = StoredRun {
            turns_used: true,
            ..Default::default()
        };
        assert!(!can_steer_after_turn(None, false, false, Some(&used)));
    }

    #[test]
    fn a_model_reference_prefers_the_whole_text_then_a_thinking_suffix() {
        let runtime = ModelRuntimeView::new(vec![
            ModelRef {
                provider: "p".into(),
                id: "m".into(),
            },
            ModelRef {
                provider: "q".into(),
                id: "qwen3:8b".into(),
            },
        ]);
        assert_eq!(parse_subagent_model(&runtime, None), Ok(None));
        assert_eq!(parse_subagent_model(&runtime, Some("  ")), Ok(None));
        assert_eq!(
            parse_subagent_model(&runtime, Some("p/m")).unwrap().unwrap().0.id,
            "m"
        );
        assert_eq!(
            parse_subagent_model(&runtime, Some("qwen3:8b")).unwrap().unwrap().0.id,
            "qwen3:8b"
        );
        let parsed = parse_subagent_model(&runtime, Some("p/m:high")).unwrap().unwrap();
        assert_eq!(parsed.0.id, "m");
        assert_eq!(parsed.1.as_deref(), Some("high"));
        assert_eq!(
            parse_subagent_model(&runtime, Some("p/m:nope")),
            Err("Subagent model not found: p/m:nope".to_string())
        );
        assert_eq!(
            parse_subagent_model(&runtime, Some("missing")),
            Err("Subagent model not found: missing".to_string())
        );
    }

    #[test]
    fn an_ambiguous_bare_id_is_refused() {
        let runtime = ModelRuntimeView::new(vec![
            ModelRef { provider: "a".into(), id: "same".into() },
            ModelRef { provider: "b".into(), id: "same".into() },
        ]);
        assert_eq!(
            find_subagent_model(&runtime, "same"),
            Err("Subagent model is ambiguous; use provider/modelId: same".to_string())
        );
        assert_eq!(
            find_subagent_model(&runtime, "a/same").unwrap().unwrap().provider,
            "a"
        );
    }

    #[test]
    fn the_expected_model_falls_back_to_the_parent_and_never_throws() {
        let runtime = ModelRuntimeView::new(vec![ModelRef {
            provider: "p".into(),
            id: "m".into(),
        }]);
        let parent = ModelRef {
            provider: "parent".into(),
            id: "pm".into(),
        };
        assert_eq!(
            expected_subagent_model(&runtime, Some("p/m"), None, Some(&parent)),
            Some(ModelRef { provider: "p".into(), id: "m".into() })
        );
        assert_eq!(
            expected_subagent_model(&runtime, Some("  "), Some("p/m"), Some(&parent)),
            Some(ModelRef { provider: "p".into(), id: "m".into() })
        );
        assert_eq!(
            expected_subagent_model(&runtime, None, None, Some(&parent)),
            Some(parent.clone())
        );
        // A bad reference is silently no model at all.
        assert_eq!(
            expected_subagent_model(&runtime, Some("nope"), None, Some(&parent)),
            None
        );
    }

    #[test]
    fn a_read_only_pin_refuses_a_write_capable_child() {
        let read_only = vec!["read".to_string(), "grep".to_string()];
        let error = refuse_write_capable_child(
            Some(&read_only),
            "writer",
            &["read".to_string(), "bash".to_string()],
        )
        .unwrap_err();
        assert!(error.contains("\"writer\" subagent"));
        assert!(error.contains("(bash)"));
        // Read-only child tools run.
        assert!(refuse_write_capable_child(
            Some(&read_only),
            "explore",
            &["read".to_string(), "grep".to_string()]
        )
        .is_ok());
        // No pin means no refusal.
        assert!(refuse_write_capable_child(None, "writer", &["bash".to_string()]).is_ok());
        assert!(refuse_read_only_worktree_isolation(Some(&read_only)).is_err());
        assert!(refuse_read_only_worktree_isolation(None).is_ok());
    }

    #[test]
    fn a_report_reads_every_answer_the_run_appended() {
        let entries = vec![
            object(vec![
                ("type", text("message")),
                ("id", text("e0")),
                (
                    "message",
                    object(vec![
                        ("role", text("assistant")),
                        ("stopReason", text("endTurn")),
                        ("content", text("before")),
                    ]),
                ),
            ]),
            object(vec![
                ("type", text("message")),
                ("id", text("e1")),
                (
                    "message",
                    object(vec![
                        ("role", text("assistant")),
                        ("stopReason", text("endTurn")),
                        ("content", text("answer")),
                    ]),
                ),
            ]),
        ];
        assert_eq!(run_result_text(Some(&entries), 1), Some("answer".into()));
        // An edit with no replacement drops its message.
        let dropped = vec![
            entries[1].clone(),
            object(vec![
                ("type", text("context_edit")),
                ("targetId", text("e1")),
                ("replacement", JsonValue::Null),
            ]),
        ];
        assert_eq!(run_result_text(Some(&dropped), 0), None);
        assert_eq!(run_result_text(None, 0), None);
    }
}
