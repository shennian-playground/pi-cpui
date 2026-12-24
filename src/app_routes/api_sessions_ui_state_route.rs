//! Translated from pi-web
//! app/api/sessions/ui-state/
//! route.ts (route core).
//!
//! The sidebar's pins,
//! archive, project order,
//! project names and read
//! times (lib/session-ui-state
//! .ts). Ids and projectKeys
//! are not checked against
//! the session list: an entry
//! for a session that is gone
//! is harmless, and deleting
//! a session removes its
//! entry; a project no longer
//! shown keeps its place in
//! the order and its name.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/ui-state/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const UI_STATE_DYNAMIC: &str = "force-dynamic";

/// The local `NO_STORE`.
pub const UI_STATE_CACHE_CONTROL: &str = "no-store";

/// The error bodies, in
/// source order.
pub const UI_STATE_UNTRUSTED: &str = "Untrusted API request";
pub const UI_STATE_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const UI_STATE_INVALID_JSON: &str = "Invalid JSON body";
pub const UI_STATE_EXPECTED_OBJECT: &str = "Expected a JSON object";

/// The refusal statuses.
pub const UI_STATE_REFUSAL_STATUSES: [u16; 4] = [403, 415, 400, 409];

/// The refusal reasons.
pub const UI_STATE_REASONS: [&str; 5] = [
    "request-denied",
    "content-type",
    "invalid-request",
    "full",
    "locked",
];

/// The 500 branch's reason.
pub const UI_STATE_INTERNAL_REASON: &str = "internal";

/// The nothing-left body, from
/// lib/session-ui-state-shared
/// .ts:
/// `No room for another project
/// name (at most ${MAX_PROJECT_NAMES},
/// ${PROJECT_NAMES_MAX_BYTES /
/// 1024} KiB in all)`.
pub const UI_STATE_NO_ROOM: &str = "No room for another project name (at most ";
pub const UI_STATE_NO_ROOM_KIB: &str = " KiB in all)";

pub fn ui_state_full_body(max_names: usize, max_bytes: usize) -> String {
    format!(
        "{}{}, {}{}",
        UI_STATE_NO_ROOM,
        max_names,
        max_bytes / 1024,
        UI_STATE_NO_ROOM_KIB
    )
}

/// `readSessionUiState`'s
/// answer: `{ state }`.
pub const UI_STATE_STATE_KEY: &str = "state";

/// The PUT body's action
/// key.
pub const UI_STATE_ACTION_KEY: &str = "action";
pub const UI_STATE_RENAME_PROJECT: &str = "rename-project";
pub const UI_STATE_NAME_KEY: &str = "name";
pub const UI_STATE_PROJECT_KEY: &str = "projectKey";

/// The GET flow:
/// `readSessionUiState()`, no
/// guard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiStateGetDecision {
    Answered,
    Failed,
}

pub fn ui_state_get_decision(ok: bool) -> UiStateGetDecision {
    if ok {
        UiStateGetDecision::Answered
    } else {
        UiStateGetDecision::Failed
    }
}

/// The PUT guard order:
/// untrusted → 403, non-JSON
/// content type → 415,
/// unparsable body → 400, a
/// non-object → 400, a bad
/// parse → 400, Locked → 409,
/// Full → 409, internal →
/// 500.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiStatePutDecision {
    Untrusted,
    ContentType,
    InvalidJson,
    NotObject,
    BadParse,
    Locked,
    Full,
    Internal,
    Saved,
}

pub fn ui_state_put_decision(
    allowed: bool,
    json_content_type: bool,
    json_valid: bool,
    is_object: bool,
    parse_ok: bool,
    locked: bool,
    full: bool,
    internal: bool,
) -> UiStatePutDecision {
    if !allowed {
        return UiStatePutDecision::Untrusted;
    }
    if !json_content_type {
        return UiStatePutDecision::ContentType;
    }
    if !json_valid {
        return UiStatePutDecision::InvalidJson;
    }
    if !is_object {
        return UiStatePutDecision::NotObject;
    }
    if !parse_ok {
        return UiStatePutDecision::BadParse;
    }
    if locked {
        return UiStatePutDecision::Locked;
    }
    if full {
        return UiStatePutDecision::Full;
    }
    if internal {
        return UiStatePutDecision::Internal;
    }
    UiStatePutDecision::Saved
}

/// The full check:
/// `action === "rename-project"
/// && name !== null &&
/// storedProjectName(state,
/// projectKey) !== name` —
/// a name with no room left
/// was not stored (nothing
/// was written): say so,
/// rather than answer with a
/// state that quietly lacks
/// it.
pub fn ui_state_full(
    action: &str,
    name: Option<&str>,
    stored: Option<&str>,
) -> bool {
    action == UI_STATE_RENAME_PROJECT
        && name.is_some()
        && stored != name
}

// TODO(untranslated): readSessionUiState/
// updateSessionUiState/
// SessionUiStateLockedError
// (lib/session-ui-state.ts),
// parseSessionUiStateRequest/
// storedProjectName/
// MAX_PROJECT_NAMES/
// PROJECT_NAMES_MAX_BYTES
// (lib/session-ui-state-shared.ts),
// hasJsonContentType/
// isApiRequestAllowed
// (lib/request-security.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn put_guard_order() {
        assert_eq!(ui_state_put_decision(false, true, true, true, true, false, false, false), UiStatePutDecision::Untrusted);
        assert_eq!(ui_state_put_decision(true, false, true, true, true, false, false, false), UiStatePutDecision::ContentType);
        assert_eq!(ui_state_put_decision(true, true, false, true, true, false, false, false), UiStatePutDecision::InvalidJson);
        assert_eq!(ui_state_put_decision(true, true, true, false, true, false, false, false), UiStatePutDecision::NotObject);
        assert_eq!(ui_state_put_decision(true, true, true, true, false, false, false, false), UiStatePutDecision::BadParse);
        assert_eq!(ui_state_put_decision(true, true, true, true, true, true, false, false), UiStatePutDecision::Locked);
        assert_eq!(ui_state_put_decision(true, true, true, true, true, false, true, false), UiStatePutDecision::Full);
        assert_eq!(ui_state_put_decision(true, true, true, true, true, false, false, true), UiStatePutDecision::Internal);
        assert_eq!(ui_state_put_decision(true, true, true, true, true, false, false, false), UiStatePutDecision::Saved);
    }
    #[test]
    fn full_check() {
        assert!(ui_state_full("rename-project", Some("x"), Some("y")));
        assert!(!ui_state_full("rename-project", Some("x"), Some("x")));
        assert!(!ui_state_full("rename-project", None, Some("x")));
        assert!(!ui_state_full("pin", Some("x"), Some("y")));
    }
    #[test]
    fn get_and_constants() {
        assert_eq!(ui_state_get_decision(true), UiStateGetDecision::Answered);
        assert_eq!(ui_state_get_decision(false), UiStateGetDecision::Failed);
        assert_eq!(UI_STATE_REASONS.len(), 5);
        assert_eq!(UI_STATE_REFUSAL_STATUSES, [403, 415, 400, 409]);
        assert_eq!(UI_STATE_UNTRUSTED, "Untrusted API request");
        assert_eq!(UI_STATE_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(UI_STATE_INVALID_JSON, "Invalid JSON body");
        assert_eq!(UI_STATE_EXPECTED_OBJECT, "Expected a JSON object");
        assert_eq!(UI_STATE_INTERNAL_REASON, "internal");
        assert_eq!(UI_STATE_CACHE_CONTROL, "no-store");
        assert_eq!(UI_STATE_DYNAMIC, "force-dynamic");
        assert_eq!(UI_STATE_STATE_KEY, "state");
        assert_eq!(UI_STATE_ACTION_KEY, "action");
        assert_eq!(UI_STATE_RENAME_PROJECT, "rename-project");
        assert_eq!(UI_STATE_NAME_KEY, "name");
        assert_eq!(UI_STATE_PROJECT_KEY, "projectKey");
    }
}
