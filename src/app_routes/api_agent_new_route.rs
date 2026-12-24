//! Translated from pi-web app/api/agent/new/route.ts (route core).
//!
//! POST /api/agent/new  body: { cwd: string; type: string; message?: string; ... }
//! Spawns a brand-new pi session. Most calls immediately send
//! the first command; type:"ensure_session" only creates the
//! runtime so clients can query commands. Returns pi's real
//! session id plus the model/thinking state selected at startup.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/new/route.ts";

/// `cwd is required` — the 400 answer when `cwd` is missing or
/// not a string.
pub const AGENT_NEW_CWD_REQUIRED: &str = "cwd is required";
/// `provider and modelId must be provided together` — the 400
/// refusal for a half-specified model.
pub const AGENT_NEW_PROVIDER_MODEL: &str = "provider and modelId must be provided together";
/// `Invalid thinking level: ${String(value)}` — the 400 refusal
/// for an unknown thinking level.
pub const AGENT_NEW_THINKING_LEVEL_PREFIX: &str = "Invalid thinking level: ";
/// `Request body must be JSON` — the 400 refusal for a body
/// that is not JSON.
pub const AGENT_NEW_JSON_BODY: &str = "Request body must be JSON";

/// The one-time session key prefix: `__new__${randomUUID()}` —
/// unique per request so startRpcSession's lock does not merge
/// two new sessions (Date.now() would collide within a
/// millisecond).
pub const AGENT_NEW_TEMP_KEY_PREFIX: &str = "__new__";

/// The command types this route treats specially.
pub const AGENT_NEW_COMMAND_TYPES: [&str; 2] = ["ensure_session", "prompt"];

/// The body's command type, when it is a string:
/// `typeof command.type === "string" ? command.type : undefined`.
pub fn agent_new_command_type(body_type: Option<&str>) -> Option<&str> {
    body_type
}

/// `if (!cwd || typeof cwd !== "string")` — a missing, null,
/// non-string or empty cwd is refused with 400.
pub fn agent_new_cwd_valid(cwd: Option<&str>) -> bool {
    cwd.map(|value| !value.is_empty()).unwrap_or(false)
}

/// `parseThinkingLevel`: undefined → undefined; a known level
/// passes; anything else throws refusal 400.
/// TODO(untranslated): the throw itself — this returns the
/// decision instead.
pub fn parse_thinking_level<'a>(value: Option<&'a str>, known: &[&str]) -> Result<Option<&'a str>, String> {
    match value {
        None => Ok(None),
        Some(level) if known.contains(&level) => Ok(Some(level)),
        Some(level) => Err(format!("{}{}", AGENT_NEW_THINKING_LEVEL_PREFIX, level)),
    }
}

/// `(provider && !modelId) || (!provider && modelId)` — the
/// half-specified model the source refuses with 400.
pub fn provider_model_mismatch(provider: Option<&str>, model_id: Option<&str>) -> bool {
    provider.map(|value| !value.is_empty()).unwrap_or(false) != model_id.map(|value| !value.is_empty()).unwrap_or(false)
}

/// `promptAccepted = promptCommand.type === "prompt"`.
pub fn agent_new_prompt_accepted(command_type: Option<&str>) -> bool {
    command_type == Some("prompt")
}

/// `commandType === "prompt" && !promptAccepted` — the
/// `{ code: "prompt_rejected", accepted: false }` answer fields.
pub fn agent_new_prompt_rejected(command_type: Option<&str>, accepted: bool) -> bool {
    agent_new_prompt_accepted(command_type) && !accepted
}

/// Whether the answer is the `ensure_session` short form
/// (`data: null`, no `message` send).
pub fn agent_new_is_ensure_session(command_type: Option<&str>) -> bool {
    command_type == Some("ensure_session")
}

/// The success answer shape: `{ success, sessionId, data, model,
/// thinkingLevel }`, where `model` is
/// `{ provider, modelId }` from the started session's state or null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentNewResponse {
    pub success: bool,
    pub session_id: String,
    pub data: Option<String>,
    pub model: Option<AgentNewModel>,
    pub thinking_level: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentNewModel {
    pub provider: String,
    pub model_id: String,
}

/// `state.model ? { provider: state.model.provider, modelId: state.model.id } : null`.
pub fn agent_new_model(provider: Option<&str>, model_id: Option<&str>) -> Option<AgentNewModel> {
    match (provider, model_id) {
        (Some(provider), Some(model_id)) => Some(AgentNewModel {
            provider: provider.to_string(),
            model_id: model_id.to_string(),
        }),
        _ => None,
    }
}

/// The answer's `data` field: the send result for a prompt, null
/// for `ensure_session`.
pub fn agent_new_data(ensure_session: bool) -> Option<String> {
    if ensure_session { None } else { Some(String::new()) }
}

// TODO(untranslated): `existsSync` (fs), `randomUUID` (crypto),
// `startRpcSession` (lib/rpc-manager.ts), `allowFileRoot`
// (lib/file-access.ts), `invalidateSessionListCache`
// (lib/session-reader.ts), and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn guard_rules_match_source() {
        assert!(!agent_new_cwd_valid(None));
        assert!(!agent_new_cwd_valid(Some("")));
        assert!(agent_new_cwd_valid(Some("/tmp")));
        assert!(provider_model_mismatch(Some("p"), None));
        assert!(provider_model_mismatch(None, Some("m")));
        assert!(!provider_model_mismatch(Some("p"), Some("m")));
        assert!(!provider_model_mismatch(None, None));
    }
    #[test]
    fn thinking_level_parse() {
        let known = ["off", "minimal", "low", "medium", "high", "xhigh", "max"];
        assert_eq!(parse_thinking_level(None, &known), Ok(None));
        assert_eq!(parse_thinking_level(Some("high"), &known), Ok(Some("high")));
        assert_eq!(
            parse_thinking_level(Some("loud"), &known),
            Err("Invalid thinking level: loud".to_string())
        );
    }
    #[test]
    fn answer_shape() {
        assert_eq!(agent_new_command_type(Some("prompt")), Some("prompt"));
        assert_eq!(agent_new_command_type(None), None);
        assert!(agent_new_prompt_accepted(Some("prompt")));
        assert!(!agent_new_prompt_accepted(Some("ensure_session")));
        assert!(agent_new_prompt_rejected(Some("prompt"), false));
        assert!(!agent_new_prompt_rejected(Some("prompt"), true));
        assert!(!agent_new_prompt_rejected(Some("ensure_session"), false));
        assert!(agent_new_is_ensure_session(Some("ensure_session")));
        assert!(!agent_new_is_ensure_session(Some("prompt")));
        assert_eq!(agent_new_model(Some("p"), Some("m")).unwrap().model_id, "m");
        assert!(agent_new_model(Some("p"), None).is_none());
        assert_eq!(agent_new_data(true), None);
        assert!(agent_new_data(false).is_some());
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(AGENT_NEW_TEMP_KEY_PREFIX, "__new__");
        assert_eq!(AGENT_NEW_CWD_REQUIRED, "cwd is required");
        assert_eq!(AGENT_NEW_PROVIDER_MODEL, "provider and modelId must be provided together");
        assert_eq!(AGENT_NEW_JSON_BODY, "Request body must be JSON");
        assert_eq!(AGENT_NEW_COMMAND_TYPES, ["ensure_session", "prompt"]);
    }
}
