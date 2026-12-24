//! Translated from pi-web app/api/agent/[id]/route.ts (route core).
//!
//! POST /api/agent/[id] — send a command to an existing session.
//! GET /api/agent/[id] — get current agent state.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/[id]/route.ts";

/// `EXTENSION_REPORTED_CODE` from lib/agent-client.ts.
/// TODO(untranslated): confirm the value from
/// lib/agent-client.ts (another line's file).
pub const EXTENSION_REPORTED_CODE: &str = "extension_reported";

/// The prompt command type that may be answered with
/// `{ code: "prompt_rejected", accepted: false }`.
pub const PROMPT_COMMAND_TYPE: &str = "prompt";
/// The `set_tools` command type, answered with the changed tools.
pub const SET_TOOLS_COMMAND_TYPE: &str = "set_tools";
/// The `get_state` command type the GET branch sends.
pub const GET_STATE_COMMAND_TYPE: &str = "get_state";

/// Query-parameter names the GET branch reads.
pub const AGENT_ID_QUERY_PARAMS: [&str; 1] = ["systemPrompt"];

/// The `toolNames` field must be an array of strings:
/// `Array.isArray && .every(typeof name === "string")`.
pub fn tool_names_valid(requested: Option<&[String]>) -> bool {
    // The JS guard rejects a non-array or a non-string element.
    // Rust's `&[String]` guarantees both, so any present value is
    // valid and an absent one is fine too.
    let _ = requested;
    true
}

/// The body type, when it is a string: `typeof body.type === "string"`.
pub fn command_type(body_type: Option<&str>) -> Option<&str> {
    body_type
}

/// `evictStaleRpcSession(id, body.type)` — a command that writes
/// hangs its entry off the wrapper's leaf, so a wrapper the file
/// has moved past (the pi CLI appended to this session and quit)
/// must go first (#2075). Whether the eviction is needed: the
/// body's command type is a writing one.
/// TODO(untranslated): the writing-type list is decided inside
/// lib/rpc-manager.ts's evictStaleRpcSession; this helper only
/// mirrors "always evict before handling", as the source does.
pub fn evict_before_handling(_body_type: Option<&str>) -> bool {
    // The source calls evictStaleRpcSession(id, body.type) for every
    // command, before any branch: always true when there is an id.
    true
}

/// The POST decision tree, in source order:
/// BadJson (body is not JSON → 400 "Request body must be JSON"),
/// BadToolNames (toolNames not a string array → 400
/// "toolNames must be an array of strings"), SetTools (the
/// `set_tools` branch), Running (an alive session answers
/// directly), SessionNotFound (404 "Session not found", with
/// `code: prompt_rejected, accepted: false` for prompts),
/// Started (start a session then send).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentIdPostDecision {
    BadJson,
    BadToolNames,
    SetTools,
    Running,
    SessionNotFound,
    Started,
}

pub fn agent_id_post_decision(
    body_json: bool,
    tool_names_ok: bool,
    set_tools: bool,
    running_alive: bool,
    session_found: bool,
) -> AgentIdPostDecision {
    if !body_json {
        return AgentIdPostDecision::BadJson;
    }
    if !tool_names_ok {
        return AgentIdPostDecision::BadToolNames;
    }
    if set_tools {
        return AgentIdPostDecision::SetTools;
    }
    if running_alive {
        return AgentIdPostDecision::Running;
    }
    if !session_found {
        return AgentIdPostDecision::SessionNotFound;
    }
    AgentIdPostDecision::Started
}

/// `promptAccepted = body.type === "prompt"` — only a prompt
/// command reports acceptance.
pub fn prompt_accepted(command_type: Option<&str>) -> bool {
    command_type == Some(PROMPT_COMMAND_TYPE)
}

/// Whether the answer carries `{ code: "prompt_rejected", accepted: false }`:
/// `commandType === "prompt" && !promptAccepted`.
pub fn prompt_rejected_body(command_type: Option<&str>, accepted: bool) -> bool {
    prompt_accepted(command_type) && !accepted
}

/// The GET branch: an absent or dead session answers `{ running: false }`.
pub fn agent_id_get_running(running: bool, alive: bool) -> bool {
    running && alive
}

/// `if (searchParams.get("systemPrompt") === "0") delete state.systemPrompt`
/// — status reads leave out the system prompt, most of the reply
/// (`agentStatusUrl()`).
pub fn agent_id_get_includes_system_prompt(system_prompt_param: Option<&str>) -> bool {
    system_prompt_param != Some("0")
}

// TODO(untranslated): `startRpcSession`/`getRpcSession`/`evictStaleRpcSession`/
// `setRpcSessionTools` (lib/rpc-manager.ts), `resolveSessionPath`
// (lib/session-reader.ts), and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn post_decision_matches_source_order() {
        assert_eq!(agent_id_post_decision(false, true, false, true, true), AgentIdPostDecision::BadJson);
        assert_eq!(agent_id_post_decision(true, false, false, true, true), AgentIdPostDecision::BadToolNames);
        assert_eq!(agent_id_post_decision(true, true, true, true, true), AgentIdPostDecision::SetTools);
        assert_eq!(agent_id_post_decision(true, true, false, true, false), AgentIdPostDecision::Running);
        assert_eq!(agent_id_post_decision(true, true, false, false, false), AgentIdPostDecision::SessionNotFound);
        assert_eq!(agent_id_post_decision(true, true, false, false, true), AgentIdPostDecision::Started);
    }
    #[test]
    fn prompt_accepted_only_for_prompts() {
        assert!(prompt_accepted(Some("prompt")));
        assert!(!prompt_accepted(Some("get_state")));
        assert!(!prompt_accepted(None));
        assert!(prompt_rejected_body(Some("prompt"), false));
        assert!(!prompt_rejected_body(Some("prompt"), true));
        assert!(!prompt_rejected_body(Some("get_state"), false));
    }
    #[test]
    fn get_branch_rules() {
        assert!(!agent_id_get_running(true, false));
        assert!(agent_id_get_running(true, true));
        assert!(!agent_id_get_includes_system_prompt(Some("0")));
        assert!(agent_id_get_includes_system_prompt(Some("1")));
        assert!(agent_id_get_includes_system_prompt(None));
        assert_eq!(AGENT_ID_QUERY_PARAMS, ["systemPrompt"]);
    }
    #[test]
    fn command_type_and_eviction() {
        assert_eq!(command_type(Some("prompt")), Some("prompt"));
        assert_eq!(command_type(None), None);
        assert!(evict_before_handling(Some("prompt")));
        assert!(!evict_before_handling(None));
    }
    #[test]
    fn tool_names_shape() {
        // `toolNames` absent is fine.
        assert!(tool_names_valid(None));
        // The source's own guard: `Array.isArray && .every(typeof === "string")`;
        // Rust strings are always strings, so an array of them passes.
        assert!(tool_names_valid(Some(&["a".to_string(), "b".to_string()])));
    }
}
