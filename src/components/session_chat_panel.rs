//! Translated from pi-web components/SessionChatPanel.tsx (panel core).
//!
//! A subagent's or side chat's right-panel tab: the chat, scoped to that
//! session. It is never the page's main chat: no URL, no sidebar row, and the
//! page's global shortcuts stay with the main chat. Info is fetched here because
//! a tab opens by id, and again while a run just started has no session to read.

/// The component's name.
pub const SESSION_CHAT_PANEL_COMPONENT: &str = "SessionChatPanel";

/// `const RETRY_MS = 1000` — how long a tab whose run just started waits before
/// asking again for a session that is not written yet.
pub const RETRY_MS: u64 = 1_000;

/// The panel's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionChatState {
    Loading,
    Missing,
    Error,
}

/// The i18n keys the placeholder shows.
pub const SESSION_CHAT_KEY_LOADING: &str = "sessionPanel.loading";
pub const SESSION_CHAT_KEY_MISSING: &str = "sessionPanel.missing";
pub const SESSION_CHAT_KEY_ERROR: &str = "sessionPanel.error";

/// `fetch(`/api/sessions/${encodeURIComponent(sessionId)}`,
/// { cache: "no-store" })`.
pub fn session_chat_url(session_id: &str) -> String {
    format!("/api/sessions/{}", encode_uri_component(session_id))
}

/// `encodeURIComponent`: alphanumerics and `-_.!~*'()` stay.
fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// `res.status === 404 → setState("missing")`, and while `running` the load is
/// scheduled again after `RETRY_MS`: a run that just started has no session
/// file to read yet.
pub fn session_chat_missing_retry(running: bool) -> Option<u64> {
    if running {
        Some(RETRY_MS)
    } else {
        None
    }
}

/// `data.info ? setInfo(data.info) : setState("error")`.
pub fn session_chat_after_response(has_info: bool) -> Option<SessionChatState> {
    if has_info {
        None
    } else {
        Some(SessionChatState::Error)
    }
}

/// The catch branch: an `AbortError` from the controller is the effect cleaning
/// up, not a failure.
pub fn session_chat_after_failure(is_abort_error: bool) -> Option<SessionChatState> {
    if is_abort_error {
        None
    } else {
        Some(SessionChatState::Error)
    }
}

/// The placeholder's text key:
/// `state === "loading" || running ? loading
/// : state === "missing" ? missing : error`.
pub fn session_chat_message_key(state: SessionChatState, running: bool) -> &'static str {
    if state == SessionChatState::Loading || running {
        return SESSION_CHAT_KEY_LOADING;
    }
    if state == SessionChatState::Missing {
        return SESSION_CHAT_KEY_MISSING;
    }
    SESSION_CHAT_KEY_ERROR
}

/// `role={state === "error" ? "alert" : undefined}`.
pub fn session_chat_role(state: SessionChatState) -> Option<&'static str> {
    if state == SessionChatState::Error {
        Some("alert")
    } else {
        None
    }
}

/// The placeholder's style values.
pub const SESSION_CHAT_PLACEHOLDER_PADDING: &str = "24px 16px";
pub const SESSION_CHAT_PLACEHOLDER_COLOR: &str = "var(--text-dim)";
pub const SESSION_CHAT_PLACEHOLDER_FONT_SIZE: u32 = 12;
pub const SESSION_CHAT_PLACEHOLDER_ALIGN: &str = "center";

// TODO(untranslated): the JSX tree, `useEffect`/`AbortController` and
// `<ChatWindow>` — React rendering is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_chat_panel_matches_source() {
        assert_eq!(SESSION_CHAT_PANEL_COMPONENT, "SessionChatPanel");
    }
    #[test]
    fn url_encoding() {
        assert_eq!(session_chat_url("abc"), "/api/sessions/abc");
        assert_eq!(session_chat_url("a b/c"), "/api/sessions/a%20b%2Fc");
        assert_eq!(session_chat_url("a!b"), "/api/sessions/a!b");
        assert_eq!(RETRY_MS, 1_000);
    }
    #[test]
    fn loading_rules() {
        assert_eq!(session_chat_missing_retry(true), Some(RETRY_MS));
        assert_eq!(session_chat_missing_retry(false), None);
        assert_eq!(session_chat_after_response(true), None);
        assert_eq!(session_chat_after_response(false), Some(SessionChatState::Error));
        assert_eq!(session_chat_after_failure(true), None);
        assert_eq!(session_chat_after_failure(false), Some(SessionChatState::Error));
    }
    #[test]
    fn placeholder_text_and_role() {
        assert_eq!(session_chat_message_key(SessionChatState::Loading, false), "sessionPanel.loading");
        // A running session reads as loading whatever the state says.
        assert_eq!(session_chat_message_key(SessionChatState::Missing, true), "sessionPanel.loading");
        assert_eq!(session_chat_message_key(SessionChatState::Missing, false), "sessionPanel.missing");
        assert_eq!(session_chat_message_key(SessionChatState::Error, false), "sessionPanel.error");
        assert_eq!(session_chat_role(SessionChatState::Error), Some("alert"));
        assert_eq!(session_chat_role(SessionChatState::Missing), None);
        assert_eq!(SESSION_CHAT_PLACEHOLDER_PADDING, "24px 16px");
        assert_eq!(SESSION_CHAT_PLACEHOLDER_FONT_SIZE, 12);
        assert_eq!(SESSION_CHAT_PLACEHOLDER_ALIGN, "center");
    }
}
