//! Translated from pi-web lib/agent-client.ts, plus the parts of
//! lib/missing-cwd.ts it uses, function by function.
//!
//! Every `/api/agent/[id]` route answers one of:
//!   `{ success: true, data: <result> }`
//!   `{ error: string }`              (non-2xx)
//!
//! What is translated here: the error object, the two URLs, the client-side
//! `encodeURIComponent()` and the decision over a parsed response body. The
//! `fetch()` itself and the AbortSignal are browser/DOM work and are not
//! translated (see the TODO at the bottom).

use std::fmt;

/// `EXTENSION_REPORTED_CODE`: a command refused for an extension's error that
/// pi's runner already reported as an `extension_error` event (a `user_bash`
/// handler that threw). The page shows that event's notice, so the refusal adds
/// none.
pub const EXTENSION_REPORTED_CODE: &str = "extension_reported";

/// The `code` of a prompt the runner rejected (`isPromptRejectedError`).
pub const PROMPT_REJECTED_CODE: &str = "prompt_rejected";

/// `CWD_MISSING_REASON` (lib/missing-cwd.ts): the session's folder is gone.
pub const CWD_MISSING_REASON: &str = "cwd-missing";

/// A refused `/api/agent/[id]` command, as `AgentCommandError` carries it.
#[derive(Clone, Debug, PartialEq)]
pub struct AgentCommandError {
    pub message: String,
    pub status: u16,
    pub code: Option<String>,
    pub accepted: Option<bool>,
    /// The session's folder, when the refusal is that it no longer exists (#1422).
    pub missing_cwd: Option<String>,
}

impl AgentCommandError {
    pub fn new(message: impl Into<String>, status: u16) -> Self {
        Self {
            message: message.into(),
            status,
            code: None,
            accepted: None,
            missing_cwd: None,
        }
    }

    /// `this.name = "AgentCommandError"`.
    pub fn name(&self) -> &'static str {
        "AgentCommandError"
    }
}

impl fmt::Display for AgentCommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AgentCommandError {}

/// `isPromptRejectedError()`: the runner refused the prompt and said so, which
/// the page shows as a notice rather than as a failure.
pub fn is_prompt_rejected_error(error: &AgentCommandError) -> bool {
    error.code.as_deref() == Some(PROMPT_REJECTED_CODE) && error.accepted == Some(false)
}

/// JavaScript's `encodeURIComponent()`: everything outside its unreserved set is
/// percent-encoded from UTF-8, uppercase hex.
pub fn encode_uri_component(value: &str) -> String {
    const UNRESERVED: &[u8] = b"-_.!~*'()";
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric() || UNRESERVED.contains(&byte);
        if keep {
            out.push(byte as char);
        } else {
            out.push('%');
            out.push_str(&format!("{:02X}", byte));
        }
    }
    out
}

/// `agentStatusUrl()`: GET /api/agent/[id] without the system prompt, for status
/// reads (the usage read after each reply, on every stream connect, the settle
/// and reconcile polls). None of them shows the prompt, and it is nearly all of
/// the reply (#1302).
pub fn agent_status_url(session_id: &str) -> String {
    format!(
        "/api/agent/{}?systemPrompt=0",
        encode_uri_component(session_id)
    )
}

/// The POST URL `sendAgentCommand()` fetches.
pub fn agent_command_url(session_id: &str) -> String {
    format!("/api/agent/{}", encode_uri_component(session_id))
}

/// `cwdMissingMessage()`: the English `error` text routes answer with; the page
/// shows a translated one.
pub fn cwd_missing_message(cwd: &str) -> String {
    format!("Directory does not exist: {}", cwd)
}

/// `missingCwdFromBody()`: the missing folder an error body (or a thrown
/// `cwdMissingError()`) names, else `None`.
pub fn missing_cwd_from_body(reason: Option<&str>, cwd: Option<&str>) -> Option<String> {
    match (reason, cwd) {
        (Some(reason), Some(cwd)) if reason == CWD_MISSING_REASON && !cwd.is_empty() => {
            Some(cwd.to_string())
        }
        _ => None,
    }
}

/// The parsed body `sendAgentCommand()` reads (`body.json().catch(() => ({}))`
/// becomes the default value of this struct).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AgentCommandBody<T> {
    pub success: Option<bool>,
    pub data: Option<T>,
    pub error: Option<String>,
    pub code: Option<String>,
    pub accepted: Option<bool>,
    /// From `cwdMissingBody()`: `reason: "cwd-missing"` and the folder.
    pub reason: Option<String>,
    pub cwd: Option<String>,
}

/// The decision `sendAgentCommand()` makes over a parsed body: the data, or the
/// `AgentCommandError` it throws.
///
/// Source: `if (!res.ok || body.error) throw new AgentCommandError(body.error ??
/// \`HTTP ${res.status}\`, res.status, body.code, body.accepted,
/// missingCwdFromBody(body) ?? undefined)`.
pub fn resolve_agent_command<T>(
    status: u16,
    body: AgentCommandBody<T>,
) -> Result<T, AgentCommandError> {
    let ok = (200..300).contains(&status);
    if !ok || body.error.is_some() {
        let message = body
            .error
            .clone()
            .unwrap_or_else(|| format!("HTTP {}", status));
        return Err(AgentCommandError {
            message,
            status,
            code: body.code.clone(),
            accepted: body.accepted,
            missing_cwd: missing_cwd_from_body(body.reason.as_deref(), body.cwd.as_deref()),
        });
    }
    match body.data {
        Some(data) => Ok(data),
        // The route promised `{ success: true, data }`; a missing payload reads
        // as `undefined` in the source, which Rust cannot carry as `T`.
        None => Err(AgentCommandError {
            message: format!("HTTP {}", status),
            status,
            code: body.code.clone(),
            accepted: body.accepted,
            missing_cwd: missing_cwd_from_body(body.reason.as_deref(), body.cwd.as_deref()),
        }),
    }
}

// TODO(untranslated): sendAgentCommand — the `fetch()` POST, its
// `Content-Type: application/json` header, the `AbortSignal` and the
// `res.json().catch(() => ({}))` fallback are browser/network APIs. Everything
// it decides is `resolve_agent_command()` above; the host supplies the status
// and the parsed body.

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encode_uri_component_matches_javascript() {
        assert_eq!(encode_uri_component("abc-_.!~*'()"), "abc-_.!~*'()");
        assert_eq!(encode_uri_component("a b/c"), "a%20b%2Fc");
        assert_eq!(encode_uri_component("2024-01-02T03:04:05Z"), "2024-01-02T03%3A04%3A05Z");
        assert_eq!(encode_uri_component("é"), "%C3%A9");
    }

    #[test]
    fn status_url_omits_the_system_prompt() {
        assert_eq!(agent_status_url("s1"), "/api/agent/s1?systemPrompt=0");
        assert_eq!(agent_status_url("a/b"), "/api/agent/a%2Fb?systemPrompt=0");
        assert_eq!(agent_command_url("a/b"), "/api/agent/a%2Fb");
    }

    #[test]
    fn prompt_rejected_needs_code_and_accepted_false() {
        let mut error = AgentCommandError::new("no", 409);
        error.code = Some(PROMPT_REJECTED_CODE.into());
        error.accepted = Some(false);
        assert!(is_prompt_rejected_error(&error));

        error.accepted = Some(true);
        assert!(!is_prompt_rejected_error(&error));
        error.accepted = None;
        assert!(!is_prompt_rejected_error(&error));
        assert_eq!(AgentCommandError::new("x", 500).name(), "AgentCommandError");
    }

    #[test]
    fn ok_body_returns_data() {
        let body = AgentCommandBody {
            success: Some(true),
            data: Some(42i32),
            ..Default::default()
        };
        assert_eq!(resolve_agent_command(200, body), Ok(42));
    }

    #[test]
    fn error_body_wins_over_the_status() {
        let body = AgentCommandBody::<i32> {
            error: Some("nope".into()),
            code: Some(EXTENSION_REPORTED_CODE.into()),
            accepted: Some(false),
            ..Default::default()
        };
        let error = resolve_agent_command(200, body).unwrap_err();
        assert_eq!(error.message, "nope");
        assert_eq!(error.status, 200);
        assert_eq!(error.code.as_deref(), Some("extension_reported"));
        assert_eq!(error.accepted, Some(false));
    }

    #[test]
    fn no_error_body_falls_back_to_the_http_status() {
        let error = resolve_agent_command::<i32>(502, AgentCommandBody::default()).unwrap_err();
        assert_eq!(error.message, "HTTP 502");
        assert_eq!(error.status, 502);
    }

    #[test]
    fn missing_cwd_is_read_from_the_body() {
        assert_eq!(missing_cwd_from_body(Some("cwd-missing"), Some("/gone")), Some("/gone".into()));
        assert_eq!(missing_cwd_from_body(Some("other"), Some("/gone")), None);
        assert_eq!(missing_cwd_from_body(Some("cwd-missing"), Some("")), None);
        assert_eq!(missing_cwd_from_body(Some("cwd-missing"), None), None);
        assert_eq!(cwd_missing_message("/gone"), "Directory does not exist: /gone");

        let body = AgentCommandBody::<i32> {
            error: Some(cwd_missing_message("/gone")),
            reason: Some(CWD_MISSING_REASON.into()),
            cwd: Some("/gone".into()),
            ..Default::default()
        };
        let error = resolve_agent_command(409, body).unwrap_err();
        assert_eq!(error.missing_cwd.as_deref(), Some("/gone"));
    }
}

#[cfg(test)]
mod agent_client_depth_tests {
    use super::*;

    #[test]
    fn encode_uri_component_keeps_only_the_ecmascript_unreserved_set() {
        // `encodeURIComponent` leaves A-Z a-z 0-9 - _ . ! ~ * ' ( ) alone.
        let keep = "AZaz09-_.!~*'()";
        assert_eq!(encode_uri_component(keep), keep);
        for (input, encoded) in [
            ("~!*'()", "~!*'()"),
            ("+", "%2B"),
            ("&=", "%26%3D"),
            ("#?[]", "%23%3F%5B%5D"),
            ("\n", "%0A"),
            ("中", "%E4%B8%AD"),
            ("😀", "%F0%9F%98%80"),
        ] {
            assert_eq!(encode_uri_component(input), encoded, "input {input:?}");
        }
    }

    #[test]
    fn a_two_hundred_status_can_still_be_an_error() {
        let body = AgentCommandBody {
            success: Some(false),
            error: Some("refused".into()),
            accepted: Some(true),
            ..Default::default()
        };
        let error = resolve_agent_command::<u8>(200, body).unwrap_err();
        assert_eq!(error.status, 200);
        assert_eq!(error.message, "refused");
        // `isPromptRejectedError` requires `accepted === false`.
        assert_ne!(error.code.as_deref(), Some(PROMPT_REJECTED_CODE));
        assert!(!is_prompt_rejected_error(&error));
    }

    #[test]
    fn extension_reported_is_a_code_not_a_rejection_rule() {
        let mut error = AgentCommandError::new("ext", 400);
        error.code = Some(EXTENSION_REPORTED_CODE.into());
        error.accepted = Some(false);
        // `isPromptRejectedError` looks only at `prompt_rejected`.
        assert!(!is_prompt_rejected_error(&error));
        assert_eq!(error.name(), "AgentCommandError");
        assert_eq!(error.to_string(), "ext");
    }

    #[test]
    fn missing_cwd_and_message_are_independent_fields() {
        let body = AgentCommandBody::<i32> {
            error: Some("Directory does not exist: /x".into()),
            reason: Some("cwd-missing".into()),
            cwd: Some("/x".into()),
            accepted: Some(false),
            code: Some(PROMPT_REJECTED_CODE.into()),
            ..Default::default()
        };
        let error = resolve_agent_command(404, body).unwrap_err();
        assert_eq!(error.missing_cwd.as_deref(), Some("/x"));
        assert_eq!(error.code.as_deref(), Some("prompt_rejected"));
        assert!(is_prompt_rejected_error(&error));
        assert_eq!(error.message, "Directory does not exist: /x");
    }
}
