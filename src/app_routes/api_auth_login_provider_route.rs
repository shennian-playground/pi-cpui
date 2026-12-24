//! Translated from pi-web app/api/auth/login/[provider]/route.ts (route core).
//!
//! POST /api/auth/login/[provider] — the frontend sends
//! the redirect URL or the auth code.
//! GET /api/auth/login/[provider] — the SSE stream of the
//! OAuth flow.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/auth/login/[provider]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AUTH_LOGIN_DYNAMIC: &str = "force-dynamic";

/// The SSE answer headers: Content-Type, Cache-Control,
/// Connection.
pub const AUTH_LOGIN_HEADERS: [(&str, &str); 3] = [
    ("Content-Type", "text/event-stream"),
    ("Cache-Control", "no-cache"),
    ("Connection", "keep-alive"),
];

/// One SSE frame: `data: ${JSON.stringify(data)}\n\n`.
pub const SSE_FRAME_PREFIX: &str = "data: ";
pub const SSE_FRAME_SUFFIX: &str = "\n\n";

/// The login-token format: `<provider>-<uuid>`.
pub const LOGIN_TOKEN_SEPARATOR: &str = "-";

/// `Login cancelled` — the rejection a cleanup sends;
/// reported to the stream as `cancelled`, not `error`.
pub const LOGIN_CANCELLED_MESSAGE: &str = "Login cancelled";

/// The 400 error when the POST body lacks token or code.
pub const LOGIN_POST_MISSING_ERROR: &str = "token and code required";
/// The 404 error for an unknown pending token.
pub const LOGIN_POST_NO_PENDING_ERROR: &str = "No pending login for token";
/// The 400 error when the token does not belong to the
/// provider.
pub const LOGIN_POST_PROVIDER_MISMATCH_ERROR: &str = "Token does not match provider";

/// `Unknown provider: ${provider}` — the SSE error event
/// for a provider without an oauth login.
pub fn unknown_provider_error(provider: &str) -> String {
    format!("Unknown provider: {}", provider)
}

/// The token format check:
/// `token.startsWith(`${provider}-`)`.
pub fn token_matches_provider(token: &str, provider: &str) -> bool {
    token.starts_with(&format!("{}{}", provider, LOGIN_TOKEN_SEPARATOR))
}

/// The manual-code handshake token:
/// `${provider}-${randomUUID()}` — crypto randomness so a
/// pending OAuth manual flow cannot be hijacked by
/// predicting Math.random().
/// TODO(untranslated): randomUUID itself (node:crypto).
pub fn login_token(provider: &str, uuid: &str) -> String {
    format!("{}{}{}", provider, LOGIN_TOKEN_SEPARATOR, uuid)
}

/// POST's decision tree, in source order:
/// Missing (400 `token and code required`),
/// NoPending (404 `No pending login for token`),
/// ProviderMismatch (400 `Token does not match provider`),
/// Resolved (`{ ok: true, provider }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginPostDecision {
    Missing,
    NoPending,
    ProviderMismatch,
    Resolved,
}

pub fn login_post_decision(token_present: bool, code_present: bool, pending: bool, matches_provider: bool) -> LoginPostDecision {
    if !token_present || !code_present {
        return LoginPostDecision::Missing;
    }
    if !pending {
        return LoginPostDecision::NoPending;
    }
    if !matches_provider {
        return LoginPostDecision::ProviderMismatch;
    }
    LoginPostDecision::Resolved
}

/// The SSE event types the stream sends.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginStreamEventType {
    Error,
    SelectRequest,
    PromptRequest,
    Auth,
    DeviceCode,
    Info,
    Progress,
    Success,
    Cancelled,
}

/// The event `type` field for each stream event.
pub fn login_stream_event_type(event: LoginStreamEventType) -> &'static str {
    match event {
        LoginStreamEventType::Error => "error",
        LoginStreamEventType::SelectRequest => "select_request",
        LoginStreamEventType::PromptRequest => "prompt_request",
        LoginStreamEventType::Auth => "auth",
        LoginStreamEventType::DeviceCode => "device_code",
        LoginStreamEventType::Info => "info",
        LoginStreamEventType::Progress => "progress",
        LoginStreamEventType::Success => "success",
        LoginStreamEventType::Cancelled => "cancelled",
    }
}

/// The notify() event mapping, in source order:
/// auth_url → auth, device_code → device_code, info → info,
/// anything else → progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthEventKind {
    AuthUrl,
    DeviceCode,
    Info,
    Progress,
}

pub fn auth_event_kind(event_type: &str) -> AuthEventKind {
    match event_type {
        "auth_url" => AuthEventKind::AuthUrl,
        "device_code" => AuthEventKind::DeviceCode,
        "info" => AuthEventKind::Info,
        _ => AuthEventKind::Progress,
    }
}

/// The prompt mapping: a `manual_code` prompt reuses the
/// pending manual request; anything else opens a new
/// client-input request. A `select` prompt is answered
/// with a select_request event; anything else with
/// prompt_request.
pub fn prompt_uses_pending(prompt_type: &str) -> bool {
    prompt_type == "manual_code"
}

pub fn prompt_event_kind(prompt_type: &str) -> LoginStreamEventType {
    if prompt_type == "select" {
        LoginStreamEventType::SelectRequest
    } else {
        LoginStreamEventType::PromptRequest
    }
}

/// `prompt.placeholder ?? null` — the prompt_request's
/// placeholder field.
pub fn prompt_placeholder(placeholder: Option<&str>) -> Option<&str> {
    placeholder
}

/// `event.instructions ?? null` — the auth event's
/// instructions field.
pub fn auth_instructions(instructions: Option<&str>) -> Option<&str> {
    instructions
}

/// `event.links ?? []` mapped to `{ url, label ?? null }`.
pub fn auth_links(links: &[(&str, Option<&str>)]) -> Vec<(String, Option<String>)> {
    links
        .iter()
        .map(|(url, label)| (url.to_string(), label.map(|label| label.to_string())))
        .collect()
}

/// The catch branch: a `Login cancelled` error is reported
/// as `cancelled`; anything else as `error` with its message.
pub fn login_error_event(message: &str) -> LoginStreamEventType {
    if message == LOGIN_CANCELLED_MESSAGE {
        LoginStreamEventType::Cancelled
    } else {
        LoginStreamEventType::Error
    }
}

/// The success event's optional defaultModel field:
/// `...(defaultModel ? { defaultModel } : {})`.
pub fn success_carries_model(default_model: Option<&str>) -> bool {
    default_model.is_some()
}

/// The `send` guard: a frame is enqueued only while the
/// stream is open; `controller.enqueue` throwing outside
/// any await marks the stream closed.
pub fn send_allowed(closed: bool) -> bool {
    !closed
}

// TODO(untranslated): the ReadableStream/SSE plumbing,
// AbortController wiring (`req.signal` → abort), the
// in-memory `__piLoginCallbacks` registry (the
// manualCodeInput promise), createModelRuntimeWithExtensions/
// createLoginOptions (lib/model-runtime.ts), ModelRuntime.login(),
// hasAvailableModel/saveProviderDefaultAfterAuth,
// invalidateModelsCache (lib/models-cache.ts), and the
// promise settle/cleanup scheduling.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn post_decision_in_source_order() {
        assert_eq!(login_post_decision(false, true, true, true), LoginPostDecision::Missing);
        assert_eq!(login_post_decision(true, false, true, true), LoginPostDecision::Missing);
        assert_eq!(login_post_decision(true, true, false, true), LoginPostDecision::NoPending);
        assert_eq!(login_post_decision(true, true, true, false), LoginPostDecision::ProviderMismatch);
        assert_eq!(login_post_decision(true, true, true, true), LoginPostDecision::Resolved);
    }
    #[test]
    fn token_format() {
        assert!(token_matches_provider("github-abc", "github"));
        assert!(!token_matches_provider("github-abc", "gitlab"));
        assert_eq!(login_token("github", "uuid"), "github-uuid");
    }
    #[test]
    fn stream_events_match_source() {
        assert_eq!(login_stream_event_type(LoginStreamEventType::SelectRequest), "select_request");
        assert_eq!(login_stream_event_type(LoginStreamEventType::PromptRequest), "prompt_request");
        assert_eq!(login_stream_event_type(LoginStreamEventType::Auth), "auth");
        assert_eq!(login_stream_event_type(LoginStreamEventType::DeviceCode), "device_code");
        assert_eq!(login_stream_event_type(LoginStreamEventType::Info), "info");
        assert_eq!(login_stream_event_type(LoginStreamEventType::Progress), "progress");
        assert_eq!(login_stream_event_type(LoginStreamEventType::Success), "success");
        assert_eq!(login_stream_event_type(LoginStreamEventType::Cancelled), "cancelled");
        assert_eq!(auth_event_kind("auth_url"), AuthEventKind::AuthUrl);
        assert_eq!(auth_event_kind("device_code"), AuthEventKind::DeviceCode);
        assert_eq!(auth_event_kind("info"), AuthEventKind::Info);
        assert_eq!(auth_event_kind("anything"), AuthEventKind::Progress);
        assert!(prompt_uses_pending("manual_code"));
        assert!(!prompt_uses_pending("text"));
        assert_eq!(prompt_event_kind("select"), LoginStreamEventType::SelectRequest);
        assert_eq!(prompt_event_kind("secret"), LoginStreamEventType::PromptRequest);
    }
    #[test]
    fn fields_and_errors() {
        assert_eq!(unknown_provider_error("x"), "Unknown provider: x");
        assert_eq!(prompt_placeholder(Some("hint")), Some("hint"));
        assert_eq!(prompt_placeholder(None), None);
        assert_eq!(auth_instructions(None), None);
        assert_eq!(auth_links(&[("u", None)]), vec![("u".to_string(), None)]);
        assert_eq!(login_error_event(LOGIN_CANCELLED_MESSAGE), LoginStreamEventType::Cancelled);
        assert_eq!(login_error_event("boom"), LoginStreamEventType::Error);
        assert!(!success_carries_model(None));
        assert!(success_carries_model(Some("m")));
        assert!(send_allowed(false));
        assert!(!send_allowed(true));
        assert_eq!(LOGIN_POST_MISSING_ERROR, "token and code required");
        assert_eq!(LOGIN_POST_NO_PENDING_ERROR, "No pending login for token");
        assert_eq!(LOGIN_POST_PROVIDER_MISMATCH_ERROR, "Token does not match provider");
    }
    #[test]
    fn headers_and_constants() {
        assert_eq!(AUTH_LOGIN_HEADERS[0], ("Content-Type", "text/event-stream"));
        assert_eq!(AUTH_LOGIN_HEADERS[2], ("Connection", "keep-alive"));
        assert_eq!(SSE_FRAME_PREFIX, "data: ");
        assert_eq!(SSE_FRAME_SUFFIX, "\n\n");
        assert_eq!(LOGIN_TOKEN_SEPARATOR, "-");
        assert_eq!(AUTH_LOGIN_DYNAMIC, "force-dynamic");
    }
}
