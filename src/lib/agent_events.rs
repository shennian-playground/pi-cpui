//! Translated from pi-web lib/agent-events.ts.
//!
//! A session's events on both sides of its stream (`GET /api/agent/[id]/events`), as
//! discriminated unions. The source is types only, so this module is the unions as constants
//! and predicates plus the documented shapes: the events themselves are JSON on the wire
//! (`agent_event_wire.rs` builds the browser's side, `agent_event_stream.rs` the server's).
//!
//! - `ServerAgentEvent`: what the session's wrapper hands the server's listeners — pi's own
//!   session events (a few with a field pi-web adds) and pi-web's events.
//! - `AgentWireEvent`: what the browser parses, which is what `to_client_agent_event()` makes
//!   of a `ServerAgentEvent`.

/// pi's events that never reach the browser: `OmittedSdkEventType`.
pub const OMITTED_SDK_EVENT_TYPES: [&str; 4] = [
    "turn_start",
    "turn_end",
    // Carries the whole appended entry (an extension's custom entry, such as a codemode
    // `store()` write, can be 1 MiB), and nothing in the browser reads it.
    "entry_appended",
    // A `!` command's output per chunk: the wrapper sends `bash_output` snapshots instead.
    "bash_execution_update",
];

/// `OmittedSdkEventType` as a predicate.
pub fn is_omitted_sdk_event_type(event_type: &str) -> bool {
    OMITTED_SDK_EVENT_TYPES.contains(&event_type)
}

/// pi's events that `toClientAgentEvent()` passes on unchanged (`PassedSdkEvent`): every SDK
/// event but the ones rewritten below and the omitted ones.
pub const REWRITTEN_SDK_EVENT_TYPES: [&str; 8] = [
    "message_start",
    "message_update",
    "message_end",
    "agent_end",
    "agent_settled",
    "tool_execution_start",
    "tool_execution_update",
    "tool_execution_end",
];

/// Whether `to_client_agent_event()` passes an event on as it is (neither rewritten nor
/// dropped).
pub fn is_passed_sdk_event_type(event_type: &str) -> bool {
    !REWRITTEN_SDK_EVENT_TYPES.contains(&event_type) && !is_omitted_sdk_event_type(event_type)
}

/// `PiWebAgentEvent`: the events pi-web's server adds to pi's own. Each name is the event's
/// `type`; the fields are noted beside it.
pub const PI_WEB_EVENT_TYPES: [&str; 18] = [
    // The stream's first event; the server then replays what the session still holds:
    // sessionId, isStreaming, pendingExtensionUiIds.
    "connected",
    "heartbeat",
    // The session could not start: the stream's last event, and the page stops reconnecting.
    // errorMessage.
    "startup_error",
    // The session's runtime is gone: its owner shut it down, deleted it or the server stops.
    // sessionId.
    "session_ended",
    // An extension command's `ctx.newSession()` opened `newSessionId` for this session: the
    // page goes there, as after a fork. sessionId, newSessionId.
    "session_replaced",
    "session_shutdown",
    // A prompt sent through the wrapper settled; `subagentsActive` while a subagent may still
    // run here. aborted?, subagentsActive?
    "prompt_done",
    // errorMessage.
    "prompt_error",
    // extensionPath, event, error.
    "extension_error",
    // The entry pi appended for the user message just delivered: entryId, timestamp.
    "user_message_entry",
    // The output tail of a running `!` command: command, output.
    "bash_output",
    // text.
    "editor_paste",
    // The lines of an extension's `ctx.ui.setFooter()` component; null once it is gone: lines.
    "extension_footer",
    // The lines of an extension's `ctx.ui.setHeader()` component; null once it is gone: lines.
    "extension_header",
    // id.
    "extension_ui_closed",
    // ExtensionUiRequest's own kinds: the select/input/confirm/editor/custom request and its
    // update/close.
    "extension_ui_request",
    "extension_ui_update",
    "extension_ui_close",
];

/// `PiWebAgentEvent["type"]`.
pub fn is_pi_web_event_type(event_type: &str) -> bool {
    PI_WEB_EVENT_TYPES.contains(&event_type)
}

/// `ClientAssistantMessageEvent`: one step of a streaming reply, without pi's cumulative
/// `partial` snapshot — `message_start` gives the first message, the deltas build it and
/// `message_end` is authoritative. A tool call's start and deltas carry its id and name once
/// the partial has them (the wire adds `id`/`toolName` as `toolcall_start`/`toolcall_delta`
/// drop `partial`).
pub const ASSISTANT_MESSAGE_EVENT_TYPES: [&str; 5] = [
    "start",
    "text_start",
    "text_delta",
    "text_end",
    "thinking_start",
];

/// The message-update steps whose `partial` is dropped and whose tool call is named on the
/// wire: `toolcall_start` and `toolcall_delta`.
pub const TOOLCALL_EVENT_TYPES: [&str; 2] = ["toolcall_start", "toolcall_delta"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_omitted_events_never_reach_the_browser() {
        assert_eq!(
            OMITTED_SDK_EVENT_TYPES,
            ["turn_start", "turn_end", "entry_appended", "bash_execution_update"]
        );
        for event_type in OMITTED_SDK_EVENT_TYPES {
            assert!(is_omitted_sdk_event_type(event_type));
            assert!(!is_passed_sdk_event_type(event_type));
        }
        assert!(!is_omitted_sdk_event_type("message_start"));
    }

    #[test]
    fn the_rewritten_events_are_the_ones_the_wire_changes() {
        for event_type in REWRITTEN_SDK_EVENT_TYPES {
            assert!(!is_passed_sdk_event_type(event_type));
        }
        // Everything else pi emits is passed on.
        assert!(is_passed_sdk_event_type("queue_update"));
        assert!(is_passed_sdk_event_type("compaction_start"));
    }

    #[test]
    fn the_pi_web_events_are_named() {
        assert!(is_pi_web_event_type("connected"));
        assert!(is_pi_web_event_type("bash_output"));
        assert!(is_pi_web_event_type("extension_header"));
        assert!(!is_pi_web_event_type("message_end"));
        assert_eq!(PI_WEB_EVENT_TYPES.len(), 18);
        assert_eq!(TOOLCALL_EVENT_TYPES, ["toolcall_start", "toolcall_delta"]);
        assert_eq!(ASSISTANT_MESSAGE_EVENT_TYPES.len(), 5);
    }
}
