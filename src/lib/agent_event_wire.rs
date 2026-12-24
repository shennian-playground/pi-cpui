//! Translated from pi-web lib/agent-event-wire.ts, function by function.
//!
//! The filters between a session's events and the browser's stream: which pi events never go
//! out, how a tool call's streaming step loses its cumulative snapshot, and what a codemode
//! script's nested calls may carry. Events are JSON here, as they are on the wire.

use crate::lib::agent_events::is_omitted_sdk_event_type;
use crate::lib::session_reader::{
    without_content_signatures, without_message_signatures, without_repeated_tool_details,
};
use crate::lib::tool_fields::JsonValue;
use crate::lib::tool_result_display::without_repeated_details;

/// How often an agent event stream sends `{ type: "heartbeat" }`. It is a data event, not an
/// SSE comment, so the browser's EventSource sees it: a stream silent for a few of these is
/// dead (a half-open connection, a proxy that dropped it), and `AgentEventConnection`
/// reconnects.
pub const AGENT_EVENT_HEARTBEAT_MS: u64 = 30_000;

/// How many nested calls a codemode progress snapshot keeps. The script publishes every call
/// made so far each time one starts or finishes, so the bytes on the wire grow with the square
/// of the call count.
pub const CODEMODE_SNAPSHOT_CALL_LIMIT: usize = 200;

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

fn has_field(value: &JsonValue, key: &str) -> bool {
    json_field(value, key).is_some()
}

fn is_object(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Object(_))
}

fn text(value: &str) -> JsonValue {
    JsonValue::Text(value.to_string())
}

/// `value` with one field set (a missing field is added at the end).
fn object_with(value: &JsonValue, key: &str, replacement: JsonValue) -> JsonValue {
    let mut fields = match value {
        JsonValue::Object(fields) => fields.clone(),
        other => return other.clone(),
    };
    match fields.iter_mut().find(|(name, _)| name == key) {
        Some((_, existing)) => *existing = replacement,
        None => fields.push((key.to_string(), replacement)),
    }
    JsonValue::Object(fields)
}

/// `value` without one field.
fn without_field(value: &JsonValue, key: &str) -> JsonValue {
    match value {
        JsonValue::Object(fields) => JsonValue::Object(
            fields
                .iter()
                .filter(|(name, _)| name != key)
                .cloned()
                .collect(),
        ),
        other => other.clone(),
    }
}

/// `isNestedToolExecutionEvent()`: a `tool_execution_*` event for a call that another tool made
/// while it ran (`ctx.executeTool()`, which codemode scripts use). The SDK gives those
/// `parentToolCallId` and ids of the form `<parent>/<n>`; the model never sees them as tool
/// calls, and the parent's own updates already report them.
pub fn is_nested_tool_execution_event(event: &JsonValue) -> bool {
    matches!(
        json_text(event, "type"),
        Some("tool_execution_start") | Some("tool_execution_update") | Some("tool_execution_end")
    ) && json_text(event, "parentToolCallId").is_some_and(|parent| !parent.is_empty())
}

/// `withoutRepeatedPartialDetails()`: a running tool's partial result without the output its
/// `details` repeat.
pub fn without_repeated_partial_details(tool_name: &str, partial_result: &JsonValue) -> JsonValue {
    if !is_object(partial_result) {
        return partial_result.clone();
    }
    let content = json_field(partial_result, "content").cloned().unwrap_or(JsonValue::Null);
    let details = json_field(partial_result, "details").cloned().unwrap_or(JsonValue::Null);
    let projected = without_repeated_details(tool_name, &content, details);
    if json_field(partial_result, "details") == Some(&projected) {
        return partial_result.clone();
    }
    object_with(partial_result, "details", projected)
}

/// `truncateCodemodeSnapshot()`: keep the newest calls of a codemode snapshot
/// (`details.calls`) and count the rest.
pub fn truncate_codemode_snapshot(partial_result: &JsonValue) -> JsonValue {
    if !is_object(partial_result) {
        return partial_result.clone();
    }
    let Some(details) = json_field(partial_result, "details") else {
        return partial_result.clone();
    };
    if !is_object(details) {
        return partial_result.clone();
    }
    let Some(JsonValue::Array(calls)) = json_field(details, "calls") else {
        return partial_result.clone();
    };
    if calls.len() <= CODEMODE_SNAPSHOT_CALL_LIMIT {
        return partial_result.clone();
    }
    let kept: Vec<JsonValue> = calls[calls.len() - CODEMODE_SNAPSHOT_CALL_LIMIT..].to_vec();
    let truncated = object_with(
        &object_with(details, "calls", JsonValue::Array(kept)),
        "omittedCalls",
        JsonValue::Number((calls.len() - CODEMODE_SNAPSHOT_CALL_LIMIT) as f64),
    );
    object_with(partial_result, "details", truncated)
}

/// `parallelToolCallIds()`: the calls a parallel batch runs at once. `tools` is the agent's
/// tool list as `(name, executionMode)`; pi executes the whole batch sequentially if any
/// called tool requires it.
pub fn parallel_tool_call_ids(
    tool_execution: &str,
    content: &JsonValue,
    tools: &[(String, Option<String>)],
    stop_reason: Option<&str>,
) -> Vec<String> {
    if tool_execution != "parallel"
        || !matches!(content, JsonValue::Array(_))
        || matches!(stop_reason, Some("length") | Some("error") | Some("aborted"))
    {
        return Vec::new();
    }
    let JsonValue::Array(blocks) = content else {
        return Vec::new();
    };
    let mut calls: Vec<(String, String)> = Vec::new();
    for block in blocks {
        let (Some(id), Some(name)) = (json_text(block, "id"), json_text(block, "name")) else {
            continue;
        };
        if json_text(block, "type") != Some("toolCall") {
            continue;
        }
        calls.push((id.to_string(), name.to_string()));
    }
    if calls.iter().any(|(_, name)| {
        tools
            .iter()
            .any(|(tool, mode)| tool == name && mode.as_deref() == Some("sequential"))
    }) {
        return Vec::new();
    }
    let mut ids: Vec<String> = Vec::new();
    for (id, _) in calls {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// `liveToolExecutionEvent()`: a `tool_execution_end` without its result, for the callers that
/// take an early completion (a parallel batch sends the result message only once its last call
/// ends). Nested calls and calls without a result are left as they are.
pub fn live_tool_execution_event(event: &JsonValue, needs_early_result: bool) -> JsonValue {
    if json_text(event, "type") != Some("tool_execution_end")
        || needs_early_result
        || is_nested_tool_execution_event(event)
    {
        return event.clone();
    }
    let Some(result) = json_field(event, "result") else {
        return event.clone();
    };
    if !is_object(result) {
        return event.clone();
    }
    without_field(event, "result")
}

/// `toolResultFromExecutionEnd()`: a top-level call's result as the tool result message the
/// chat renders until the result message arrives.
pub fn tool_result_from_execution_end(event: &JsonValue) -> Option<JsonValue> {
    if json_text(event, "type") != Some("tool_execution_end")
        || is_nested_tool_execution_event(event)
    {
        return None;
    }
    let tool_call_id = json_text(event, "toolCallId")?;
    let result = json_field(event, "result")?;
    if !is_object(result) {
        return None;
    }
    if !matches!(json_field(result, "content"), Some(JsonValue::Array(_))) {
        return None;
    }
    let mut fields: Vec<(String, JsonValue)> = vec![
        ("role".to_string(), text("toolResult")),
        ("toolCallId".to_string(), text(tool_call_id)),
    ];
    if let Some(tool_name) = json_text(event, "toolName") {
        fields.push(("toolName".to_string(), text(tool_name)));
    }
    fields.push((
        "content".to_string(),
        json_field(result, "content").cloned().unwrap_or(JsonValue::Null),
    ));
    if let Some(details) = json_field(result, "details") {
        fields.push(("details".to_string(), details.clone()));
    }
    if let Some(usage) = json_field(result, "usage") {
        fields.push(("usage".to_string(), usage.clone()));
    }
    fields.push((
        "isError".to_string(),
        JsonValue::Bool(matches!(json_field(event, "isError"), Some(JsonValue::Bool(true)))),
    ));
    if let Some(JsonValue::Number(duration)) = json_field(event, "durationMs") {
        fields.push(("durationMs".to_string(), JsonValue::Number(*duration)));
    }
    Some(JsonValue::Object(fields))
}

/// `toClientToolExecutionEvent()`: early completions and replays carry display fields, never
/// raw `structuredContent`. Nested calls stay slim.
fn to_client_tool_execution_event(event: &JsonValue) -> Option<JsonValue> {
    let nested = is_nested_tool_execution_event(event);
    let tool_call_id = json_text(event, "toolCallId").unwrap_or("");
    let tool_name = json_text(event, "toolName").unwrap_or("");
    match json_text(event, "type")? {
        "tool_execution_start" => {
            if !nested {
                return Some(event.clone());
            }
            Some(JsonValue::Object(vec![
                ("type".to_string(), text("tool_execution_start")),
                ("toolCallId".to_string(), text(tool_call_id)),
                ("toolName".to_string(), text(tool_name)),
                (
                    "parentToolCallId".to_string(),
                    text(json_text(event, "parentToolCallId").unwrap_or("")),
                ),
            ]))
        }
        "tool_execution_update" => {
            if nested {
                return None;
            }
            let partial = json_field(event, "partialResult").cloned().unwrap_or(JsonValue::Null);
            let partial = if tool_name == "codemode" {
                truncate_codemode_snapshot(&partial)
            } else {
                without_repeated_partial_details(tool_name, &partial)
            };
            Some(JsonValue::Object(vec![
                ("type".to_string(), text("tool_execution_update")),
                ("toolCallId".to_string(), text(tool_call_id)),
                ("toolName".to_string(), text(tool_name)),
                ("partialResult".to_string(), partial),
            ]))
        }
        _ => {
            let mut fields: Vec<(String, JsonValue)> = vec![
                ("type".to_string(), text("tool_execution_end")),
                ("toolCallId".to_string(), text(tool_call_id)),
                ("toolName".to_string(), text(tool_name)),
            ];
            if let Some(is_error) = json_field(event, "isError") {
                fields.push(("isError".to_string(), is_error.clone()));
            }
            if !nested {
                if let Some(result) = json_field(event, "result") {
                    if is_object(result) {
                        let content = json_field(result, "content").cloned().unwrap_or(JsonValue::Null);
                        let details = json_field(result, "details").cloned().unwrap_or(JsonValue::Null);
                        let mut wire: Vec<(String, JsonValue)> =
                            vec![("content".to_string(), content.clone())];
                        wire.push((
                            "details".to_string(),
                            without_repeated_details(tool_name, &content, details),
                        ));
                        if let Some(usage) = json_field(result, "usage") {
                            wire.push(("usage".to_string(), usage.clone()));
                        }
                        fields.push(("result".to_string(), JsonValue::Object(wire)));
                    }
                }
                // pi's measured run time: a card shows it before the result message, which a
                // parallel batch sends only once its last call ends.
                if let Some(JsonValue::Number(duration)) = json_field(event, "durationMs") {
                    fields.push(("durationMs".to_string(), JsonValue::Number(*duration)));
                }
            } else {
                fields.push((
                    "parentToolCallId".to_string(),
                    text(json_text(event, "parentToolCallId").unwrap_or("")),
                ));
            }
            Some(JsonValue::Object(fields))
        }
    }
}

/// `toolCallMetadata()`: a streaming tool call's id and name, read from the partial's block
/// (a provider may name the fields either way).
fn tool_call_metadata(assistant_message_event: &JsonValue) -> Option<(String, String)> {
    if !matches!(
        json_text(assistant_message_event, "type"),
        Some("toolcall_start") | Some("toolcall_delta")
    ) {
        return None;
    }
    let partial = json_field(assistant_message_event, "partial")?;
    if !is_object(partial) {
        return None;
    }
    let content = json_field(partial, "content")?;
    let Some(JsonValue::Number(index)) = json_field(assistant_message_event, "contentIndex") else {
        return None;
    };
    let JsonValue::Array(blocks) = content else {
        return None;
    };
    if index.fract() != 0.0 || *index < 0.0 {
        return None;
    }
    let block = blocks.get(*index as usize)?;
    if json_text(block, "type") != Some("toolCall") {
        return None;
    }
    let id = json_text(block, "id").or_else(|| json_text(block, "toolCallId"))?;
    let tool_name = json_text(block, "name").or_else(|| json_text(block, "toolName"))?;
    Some((id.to_string(), tool_name.to_string()))
}

/// `isSystemMessageEvent()`: a `message_start`/`message_end` for a transcript system message
/// (prompt and tool loadout). pi's message types name no `system` role, so the role is read as
/// data.
pub fn is_system_message_event(event: &JsonValue) -> bool {
    if !matches!(
        json_text(event, "type"),
        Some("message_start") | Some("message_end")
    ) {
        return false;
    }
    let Some(message) = json_field(event, "message") else {
        return false;
    };
    is_object(message) && json_text(message, "role") == Some("system")
}

/// `toClientAgentEvent()`: apply pi-web's event filters plus Pi 0.84's `message_update`
/// projection.
pub fn to_client_agent_event(event: &JsonValue) -> Option<JsonValue> {
    let event_type = json_text(event, "type").unwrap_or("");
    if is_omitted_sdk_event_type(event_type) {
        return None;
    }
    // Pi >= 0.86 appends the prompt and tool loadout to the transcript as system messages,
    // which the agent loop announces like any message. They carry the whole prompt plus every
    // tool schema and are never rendered, so drop them before they cost the browser bandwidth.
    if is_system_message_event(event) {
        return None;
    }
    if event_type == "message_start" || event_type == "message_end" {
        // The agent loop announces a finished message (a tool result, a delivered user
        // message) with `message_start` and `message_end` back to back. The browser builds only
        // an assistant reply from its start and reads nothing but the role of the others, so
        // their body (an image read's base64) went out twice.
        let message = json_field(event, "message").cloned().unwrap_or(JsonValue::Null);
        if event_type == "message_start" && is_object(&message) {
            let role = json_text(&message, "role").unwrap_or("");
            if role != "assistant" {
                return Some(JsonValue::Object(vec![
                    ("type".to_string(), text("message_start")),
                    (
                        "message".to_string(),
                        JsonValue::Object(vec![("role".to_string(), text(role))]),
                    ),
                ]));
            }
        }
        let stripped = without_repeated_tool_details(&without_message_signatures(&message));
        if stripped == message {
            return Some(event.clone());
        }
        return Some(object_with(event, "message", stripped));
    }

    if event_type == "message_update" {
        let assistant_message_event = json_field(event, "assistantMessageEvent")?;
        if !is_object(assistant_message_event) {
            return None;
        }
        let mut assistant_message_event = assistant_message_event.clone();
        if has_field(&assistant_message_event, "toolCall") {
            let tool_call = json_field(&assistant_message_event, "toolCall")
                .map(without_content_signatures)
                .unwrap_or(JsonValue::Null);
            if json_field(&assistant_message_event, "toolCall") != Some(&tool_call) {
                assistant_message_event = object_with(&assistant_message_event, "toolCall", tool_call);
            }
        }
        if !has_field(&assistant_message_event, "partial") {
            return Some(JsonValue::Object(vec![
                ("type".to_string(), text("message_update")),
                ("assistantMessageEvent".to_string(), assistant_message_event),
            ]));
        }
        let metadata = tool_call_metadata(&assistant_message_event);
        let mut client_event = without_field(&assistant_message_event, "partial");
        if let Some((id, tool_name)) = metadata {
            client_event = object_with(&client_event, "toolName", text(&tool_name));
            client_event = object_with(&client_event, "id", text(&id));
        }
        return Some(JsonValue::Object(vec![
            ("type".to_string(), text("message_update")),
            ("assistantMessageEvent".to_string(), client_event),
        ]));
    }

    if matches!(
        event_type,
        "tool_execution_start" | "tool_execution_update" | "tool_execution_end"
    ) {
        return to_client_tool_execution_event(event);
    }

    if event_type == "agent_end" {
        return Some(JsonValue::Object(vec![(
            "type".to_string(),
            text("agent_end"),
        )]));
    }
    Some(event.clone())
}

/// `isEventIncludedInSnapshot()`: whether a replay's snapshot already holds the event's
/// message. The source compares object identity (`event.message === snapshot`); the caller
/// that parsed both JSON values says so with `message_is_snapshot`.
pub fn is_event_included_in_snapshot(
    event: &JsonValue,
    snapshot_present: bool,
    message_is_snapshot: bool,
) -> bool {
    snapshot_present
        && matches!(
            json_text(event, "type"),
            Some("message_start") | Some("message_update")
        )
        && message_is_snapshot
}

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

    fn event(pairs: Vec<(&str, JsonValue)>) -> JsonValue {
        object(pairs)
    }

    #[test]
    fn a_nested_call_is_one_with_a_parent() {
        let nested = event(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("p/1")),
            ("parentToolCallId", text("p")),
        ]);
        assert!(is_nested_tool_execution_event(&nested));
        // An empty parent is no parent, and only tool executions carry one.
        let empty = event(vec![
            ("type", text("tool_execution_end")),
            ("parentToolCallId", text("")),
        ]);
        assert!(!is_nested_tool_execution_event(&empty));
        let other = event(vec![
            ("type", text("message_end")),
            ("parentToolCallId", text("p")),
        ]);
        assert!(!is_nested_tool_execution_event(&other));
    }

    #[test]
    fn a_codemode_snapshot_keeps_its_newest_calls() {
        let calls: Vec<JsonValue> = (0..250)
            .map(|index| object(vec![("index", JsonValue::Number(index as f64))]))
            .collect();
        let snapshot = object(vec![
            ("content", JsonValue::Array(vec![])),
            (
                "details",
                object(vec![("calls", JsonValue::Array(calls.clone())), ("script", text("s"))]),
            ),
        ]);
        let truncated = truncate_codemode_snapshot(&snapshot);
        let details = json_field(&truncated, "details").unwrap();
        let JsonValue::Array(kept) = json_field(details, "calls").unwrap() else {
            panic!("expected calls");
        };
        assert_eq!(kept.len(), CODEMODE_SNAPSHOT_CALL_LIMIT);
        // The newest are the ones kept.
        assert_eq!(json_field(&kept[0], "index"), Some(&JsonValue::Number(50.0)));
        assert_eq!(
            json_field(details, "omittedCalls"),
            Some(&JsonValue::Number(50.0))
        );
        // The script and the content stay.
        assert_eq!(json_text(details, "script"), Some("s"));
        assert!(has_field(&truncated, "content"));
        // A snapshot under the limit, or one without calls, is left alone.
        let small = object(vec![
            (
                "details",
                object(vec![("calls", JsonValue::Array(calls[..3].to_vec()))]),
            ),
        ]);
        assert_eq!(truncate_codemode_snapshot(&small), small);
        assert_eq!(truncate_codemode_snapshot(&object(vec![("content", JsonValue::Null)])), object(vec![("content", JsonValue::Null)]));
    }

    #[test]
    fn a_parallel_batch_names_its_calls() {
        let content = JsonValue::Array(vec![
            object(vec![
                ("type", text("toolCall")),
                ("id", text("a")),
                ("name", text("read")),
            ]),
            object(vec![
                ("type", text("toolCall")),
                ("id", text("b")),
                ("name", text("bash")),
            ]),
            // Not a call.
            object(vec![("type", text("text")), ("text", text("hi"))]),
        ]);
        let tools = vec![
            ("read".to_string(), None),
            ("bash".to_string(), Some("parallel".to_string())),
        ];
        assert_eq!(
            parallel_tool_call_ids("parallel", &content, &tools, None),
            vec!["a".to_string(), "b".to_string()]
        );
        // One sequential tool makes the whole batch sequential.
        let sequential = vec![
            ("read".to_string(), None),
            ("bash".to_string(), Some("sequential".to_string())),
        ];
        assert!(parallel_tool_call_ids("parallel", &content, &sequential, None).is_empty());
        // A cut-off or failed reply is no batch, and neither is a serial agent.
        for stop_reason in ["length", "error", "aborted"] {
            assert!(parallel_tool_call_ids("parallel", &content, &tools, Some(stop_reason)).is_empty());
        }
        assert!(parallel_tool_call_ids("sequential", &content, &tools, None).is_empty());
        assert!(parallel_tool_call_ids("parallel", &JsonValue::Null, &tools, None).is_empty());
    }

    #[test]
    fn a_live_completion_loses_its_result() {
        let completion = event(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("c1")),
            ("result", object(vec![("content", JsonValue::Array(vec![]))])),
        ]);
        let live = live_tool_execution_event(&completion, false);
        assert!(!has_field(&live, "result"));
        assert_eq!(json_text(&live, "toolCallId"), Some("c1"));
        // A caller that takes an early result keeps it, and so does a nested call.
        assert_eq!(live_tool_execution_event(&completion, true), completion);
        let nested = object(vec![
            ("type", text("tool_execution_end")),
            ("parentToolCallId", text("p")),
            ("result", object(vec![])),
        ]);
        assert_eq!(live_tool_execution_event(&nested, false), nested);
        // Not a completion.
        let update = event(vec![("type", text("tool_execution_update"))]);
        assert_eq!(live_tool_execution_event(&update, false), update);
    }

    #[test]
    fn a_completion_becomes_a_tool_result_message() {
        let completion = event(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("c1")),
            ("toolName", text("bash")),
            ("isError", JsonValue::Bool(false)),
            ("durationMs", JsonValue::Number(120.0)),
            (
                "result",
                object(vec![
                    (
                        "content",
                        JsonValue::Array(vec![object(vec![("type", text("text")), ("text", text("hi"))])]),
                    ),
                    ("details", object(vec![("exitCode", JsonValue::Number(0.0))])),
                ]),
            ),
        ]);
        let message = tool_result_from_execution_end(&completion).unwrap();
        assert_eq!(json_text(&message, "role"), Some("toolResult"));
        assert_eq!(json_text(&message, "toolCallId"), Some("c1"));
        assert_eq!(json_text(&message, "toolName"), Some("bash"));
        assert_eq!(json_field(&message, "isError"), Some(&JsonValue::Bool(false)));
        assert_eq!(json_field(&message, "durationMs"), Some(&JsonValue::Number(120.0)));
        assert!(has_field(&message, "details"));
        // A nested call has no result message of its own, and neither has one without content.
        let nested = object(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("c1")),
            ("parentToolCallId", text("p")),
            ("result", object(vec![("content", JsonValue::Array(vec![]))])),
        ]);
        assert_eq!(tool_result_from_execution_end(&nested), None);
        let empty = object(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("c1")),
            ("result", object(vec![])),
        ]);
        assert_eq!(tool_result_from_execution_end(&empty), None);
    }

    #[test]
    fn the_omitted_and_system_events_never_go_out() {
        for event_type in ["turn_start", "turn_end", "entry_appended", "bash_execution_update"] {
            assert_eq!(to_client_agent_event(&event(vec![("type", text(event_type))])), None);
        }
        let system = event(vec![
            ("type", text("message_end")),
            ("message", object(vec![("role", text("system"))])),
        ]);
        assert!(is_system_message_event(&system));
        assert_eq!(to_client_agent_event(&system), None);
        // A user message's start keeps only its role.
        let start = event(vec![
            ("type", text("message_start")),
            (
                "message",
                object(vec![("role", text("user")), ("content", text("a big body"))]),
            ),
        ]);
        let wire = to_client_agent_event(&start).unwrap();
        assert_eq!(json_text(&wire, "type"), Some("message_start"));
        assert_eq!(
            json_field(&wire, "message"),
            Some(&object(vec![("role", text("user"))]))
        );
        // An assistant start keeps its message.
        let reply = event(vec![
            ("type", text("message_start")),
            (
                "message",
                object(vec![("role", text("assistant")), ("content", JsonValue::Array(vec![]))]),
            ),
        ]);
        assert_eq!(to_client_agent_event(&reply), Some(reply.clone()));
        // A plain event is passed on.
        let queue = event(vec![("type", text("queue_update"))]);
        assert_eq!(to_client_agent_event(&queue), Some(queue.clone()));
        assert_eq!(
            to_client_agent_event(&event(vec![("type", text("agent_end")), ("extra", JsonValue::Null)])),
            Some(event(vec![("type", text("agent_end"))]))
        );
    }

    #[test]
    fn a_streamed_tool_call_drops_its_snapshot() {
        let update = event(vec![
            ("type", text("message_update")),
            (
                "assistantMessageEvent",
                object(vec![
                    ("type", text("toolcall_delta")),
                    ("contentIndex", JsonValue::Number(0.0)),
                    (
                        "partial",
                        object(vec![(
                            "content",
                            JsonValue::Array(vec![object(vec![
                                ("type", text("toolCall")),
                                ("id", text("c1")),
                                ("name", text("bash")),
                            ])]),
                        )]),
                    ),
                    ("delta", text("{")),
                ]),
            ),
        ]);
        let wire = to_client_agent_event(&update).unwrap();
        let assistant_message_event = json_field(&wire, "assistantMessageEvent").unwrap();
        assert!(!has_field(assistant_message_event, "partial"));
        // The tool call's id and name travel with the step.
        assert_eq!(json_text(assistant_message_event, "id"), Some("c1"));
        assert_eq!(json_text(assistant_message_event, "toolName"), Some("bash"));
        assert_eq!(json_text(assistant_message_event, "delta"), Some("{"));

        // A step with no partial is passed on as it is.
        let plain = event(vec![
            ("type", text("message_update")),
            (
                "assistantMessageEvent",
                object(vec![("type", text("text_delta")), ("delta", text("hi"))]),
            ),
        ]);
        let wire = to_client_agent_event(&plain).unwrap();
        assert_eq!(
            json_field(&wire, "assistantMessageEvent"),
            json_field(&plain, "assistantMessageEvent")
        );
        // A tool call's block loses its provider signature.
        let signed = event(vec![
            ("type", text("message_update")),
            (
                "assistantMessageEvent",
                object(vec![
                    ("type", text("toolcall_end")),
                    (
                        "toolCall",
                        object(vec![
                            ("type", text("toolCall")),
                            ("id", text("c1")),
                            ("thoughtSignature", text("sig")),
                        ]),
                    ),
                ]),
            ),
        ]);
        let wire = to_client_agent_event(&signed).unwrap();
        let tool_call = json_field(json_field(&wire, "assistantMessageEvent").unwrap(), "toolCall").unwrap();
        assert!(!has_field(tool_call, "thoughtSignature"));
        // Anything else is passed on as it came (the source's `return event`).
        assert_eq!(to_client_agent_event(&JsonValue::Null), Some(JsonValue::Null));
    }

    #[test]
    fn a_nested_call_travels_slim() {
        let start = event(vec![
            ("type", text("tool_execution_start")),
            ("toolCallId", text("p/1")),
            ("toolName", text("read")),
            ("parentToolCallId", text("p")),
            ("args", object(vec![("path", text("a"))])),
        ]);
        let wire = to_client_agent_event(&start).unwrap();
        assert_eq!(json_text(&wire, "parentToolCallId"), Some("p"));
        assert!(!has_field(&wire, "args"));
        // A nested update is not sent at all.
        let update = event(vec![
            ("type", text("tool_execution_update")),
            ("toolCallId", text("p/1")),
            ("toolName", text("read")),
            ("parentToolCallId", text("p")),
        ]);
        assert_eq!(to_client_agent_event(&update), None);
        // A nested end keeps its id and parent, never its result.
        let end = event(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("p/1")),
            ("toolName", text("read")),
            ("parentToolCallId", text("p")),
            ("result", object(vec![("content", JsonValue::Array(vec![]))])),
        ]);
        let wire = to_client_agent_event(&end).unwrap();
        assert!(!has_field(&wire, "result"));
        assert_eq!(json_text(&wire, "parentToolCallId"), Some("p"));
        // A top-level end keeps its result, minus what its text repeats.
        let kept = "out";
        let top = event(vec![
            ("type", text("tool_execution_end")),
            ("toolCallId", text("c1")),
            ("toolName", text("bash")),
            ("durationMs", JsonValue::Number(9.0)),
            (
                "result",
                object(vec![
                    (
                        "content",
                        JsonValue::Array(vec![object(vec![("type", text("text")), ("text", text(kept))])]),
                    ),
                    (
                        "details",
                        object(vec![(
                            "truncation",
                            object(vec![("content", text(kept)), ("lines", JsonValue::Number(1.0))]),
                        )]),
                    ),
                ]),
            ),
        ]);
        let wire = to_client_agent_event(&top).unwrap();
        let result = json_field(&wire, "result").unwrap();
        assert!(has_field(result, "content"));
        let truncation = json_field(json_field(result, "details").unwrap(), "truncation").unwrap();
        assert!(!has_field(truncation, "content"));
        assert_eq!(json_field(&wire, "durationMs"), Some(&JsonValue::Number(9.0)));
    }

    #[test]
    fn a_replay_snapshot_holds_the_message_it_carries() {
        let start = event(vec![("type", text("message_start"))]);
        assert!(is_event_included_in_snapshot(&start, true, true));
        assert!(!is_event_included_in_snapshot(&start, true, false));
        assert!(!is_event_included_in_snapshot(&start, false, true));
        let end = event(vec![("type", text("message_end"))]);
        assert!(!is_event_included_in_snapshot(&end, true, true));
        assert_eq!(AGENT_EVENT_HEARTBEAT_MS, 30_000);
    }
}
