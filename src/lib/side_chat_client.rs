//! Translated from pi-web lib/side-chat-client.ts, function by function.
//!
//! The client calls that fork a session into a side chat and delete a family
//! member. `fetch()` is the host's (see the TODOs); what is translated is the
//! request body, the refusal codes and the decision over the response.

use crate::lib::agent_client::encode_uri_component;
use crate::lib::session_revision::json_escape;

/// `SIDE_REFUSAL_MESSAGES`: the fork route's refusals of a side chat, as
/// translated notice keys.
pub const SIDE_REFUSAL_NOT_FOUND: &str = "sideChat.error.notFound";
pub const SIDE_REFUSAL_UNSAVED: &str = "sideChat.error.unsaved";
pub const SIDE_REFUSAL_EMPTY: &str = "sideChat.error.empty";
pub const SIDE_REFUSAL_SUBAGENT: &str = "sideChat.error.subagent";
pub const SIDE_REFUSAL_SIDE: &str = "sideChat.error.side";

/// `SIDE_REFUSAL_MESSAGES[code]`, the five codes the fork route answers.
pub fn side_refusal_key(code: &str) -> Option<&'static str> {
    match code {
        "not_found" => Some(SIDE_REFUSAL_NOT_FOUND),
        "unsaved" => Some(SIDE_REFUSAL_UNSAVED),
        "empty" => Some(SIDE_REFUSAL_EMPTY),
        "subagent" => Some(SIDE_REFUSAL_SUBAGENT),
        "side" => Some(SIDE_REFUSAL_SIDE),
        _ => None,
    }
}

/// The fork route's URL: `POST /api/sessions/[id]/fork`.
pub fn side_chat_fork_url(source_session_id: &str) -> String {
    format!(
        "/api/sessions/{}/fork",
        encode_uri_component(source_session_id)
    )
}

/// The delete route's URL: `DELETE /api/sessions/[id]`.
pub fn delete_family_member_url(session_id: &str) -> String {
    format!("/api/sessions/{}", encode_uri_component(session_id))
}

/// `JSON.stringify({ side: true, ...(name ? { name } : {}) })`.
pub fn side_chat_body(name: Option<&str>) -> String {
    match name {
        Some(name) if !name.is_empty() => {
            format!("{{\"side\":true,\"name\":\"{}\"}}", json_escape(name))
        }
        _ => "{\"side\":true}".to_string(),
    }
}

/// `createSideChat()`'s answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SideChatOutcome {
    /// `{ session }`.
    Session,
    /// `{ error }`, already translated.
    Error(String),
}

/// `createSideChat()`'s decision over the response: the session, or the failure to
/// show.
///
/// `has_session` is `res.ok && data?.sessionId && data.session`; `code` and
/// `error` are the body's fields (`None` when the body did not parse).
pub fn side_chat_outcome(
    status: u16,
    has_session: bool,
    code: Option<&str>,
    error: Option<&str>,
    translate: &dyn Fn(&str) -> String,
) -> SideChatOutcome {
    if has_session {
        return SideChatOutcome::Session;
    }
    if let Some(key) = code.and_then(side_refusal_key) {
        return SideChatOutcome::Error(translate(key));
    }
    SideChatOutcome::Error(
        error
            .map(str::to_string)
            .unwrap_or_else(|| format!("HTTP {}", status)),
    )
}

/// `deleteFamilyMember()`'s decision: the failure to show, or `None`.
pub fn delete_family_member_outcome(ok: bool, status: u16, error: Option<&str>) -> Option<String> {
    if ok {
        return None;
    }
    Some(
        error
            .map(str::to_string)
            .unwrap_or_else(|| format!("HTTP {}", status)),
    )
}

// TODO(untranslated): createSideChat / deleteFamilyMember — `fetch()` with its
// method, `Content-Type`, `cache: "no-store"` and the `res.json().catch(() => null)`
// fallback are browser/network APIs. The host sends `side_chat_body()` to
// `side_chat_fork_url()` and reports `res.ok`/the parsed body, which
// `side_chat_outcome()` decides over.

#[cfg(test)]
mod tests {
    use super::*;

    fn translate(key: &str) -> String {
        format!("translated:{}", key)
    }

    #[test]
    fn urls_and_body_match_the_source() {
        assert_eq!(side_chat_fork_url("a/b"), "/api/sessions/a%2Fb/fork");
        assert_eq!(delete_family_member_url("a b"), "/api/sessions/a%20b");
        assert_eq!(side_chat_body(None), "{\"side\":true}");
        assert_eq!(side_chat_body(Some("Fix \"it\"")), "{\"side\":true,\"name\":\"Fix \\\"it\\\"\"}");
        assert_eq!(side_chat_body(Some("")), "{\"side\":true}");
    }

    #[test]
    fn a_created_session_is_success() {
        assert_eq!(
            side_chat_outcome(200, true, None, None, &translate),
            SideChatOutcome::Session
        );
        // An error body with ok status but no session is still a failure.
        assert_eq!(
            side_chat_outcome(200, false, None, Some("no session"), &translate),
            SideChatOutcome::Error("no session".to_string())
        );
    }

    #[test]
    fn a_refusal_code_is_translated_and_an_unknown_one_falls_back() {
        assert_eq!(
            side_chat_outcome(404, false, Some("not_found"), None, &translate),
            SideChatOutcome::Error("translated:sideChat.error.notFound".to_string())
        );
        assert_eq!(
            side_chat_outcome(400, false, Some("weird"), None, &translate),
            SideChatOutcome::Error("HTTP 400".to_string())
        );
        assert_eq!(
            side_chat_outcome(500, false, Some("weird"), Some("boom"), &translate),
            SideChatOutcome::Error("boom".to_string())
        );
    }

    #[test]
    fn all_five_refusal_codes_are_known() {
        assert_eq!(side_refusal_key("unsaved"), Some(SIDE_REFUSAL_UNSAVED));
        assert_eq!(side_refusal_key("empty"), Some(SIDE_REFUSAL_EMPTY));
        assert_eq!(side_refusal_key("subagent"), Some(SIDE_REFUSAL_SUBAGENT));
        assert_eq!(side_refusal_key("side"), Some(SIDE_REFUSAL_SIDE));
        assert_eq!(side_refusal_key("other"), None);
    }

    #[test]
    fn deleting_answers_the_failure_only() {
        assert_eq!(delete_family_member_outcome(true, 204, None), None);
        assert_eq!(
            delete_family_member_outcome(false, 404, None).as_deref(),
            Some("HTTP 404")
        );
        assert_eq!(
            delete_family_member_outcome(false, 500, Some("nope")).as_deref(),
            Some("nope")
        );
    }
}
