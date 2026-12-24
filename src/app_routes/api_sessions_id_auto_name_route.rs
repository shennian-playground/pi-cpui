//! Translated from pi-web
//! app/api/sessions/[id]/auto-name
//! /route.ts (route core).
//!
//! POST /api/sessions/[id]
//! /auto-name — generate the
//! session's title.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/[id]/auto-name/route.ts";

/// The 404 body.
pub const AUTO_NAME_NOT_FOUND: &str = "Session not found";

/// The 409 body.
pub const AUTO_NAME_CLOSED: &str =
    "The session was closed while its title was being generated. Please try again.";

/// The answer's keys.
pub const AUTO_NAME_TITLE_KEY: &str = "title";
pub const AUTO_NAME_USAGE_KEY: &str = "usage";

/// `usage: result.usage ??
/// null`.
pub fn auto_name_usage(usage: Option<&str>) -> Option<String> {
    usage.map(|usage| usage.to_string())
}

/// The flow, in source order:
/// NotFound, Generated,
/// Closed, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutoNameDecision {
    NotFound,
    Generated,
    Closed,
    Failed,
}

pub fn auto_name_decision(
    path_resolved: bool,
    alive_after: bool,
    ok: bool,
) -> AutoNameDecision {
    if !path_resolved {
        return AutoNameDecision::NotFound;
    }
    if !alive_after {
        return AutoNameDecision::Closed;
    }
    if ok {
        AutoNameDecision::Generated
    } else {
        AutoNameDecision::Failed
    }
}

/// `getRpcSession(id)` alive
/// → reuse it, else
/// `startRpcSession(id,
/// filePath, undefined)`.
pub fn auto_name_session(existing_alive: bool) -> bool {
    existing_alive
}

// TODO(untranslated): generateSessionTitle
// (lib/session-title.ts),
// getRpcSession/startRpcSession
// (lib/rpc-manager.ts),
// resolveSessionPath/
// invalidateSessionListCache
// (lib/session-reader.ts),
// errorMessage/httpErrorStatus
// (lib/errors.ts), and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_order() {
        assert_eq!(auto_name_decision(false, true, true), AutoNameDecision::NotFound);
        assert_eq!(auto_name_decision(true, false, true), AutoNameDecision::Closed);
        assert_eq!(auto_name_decision(true, true, true), AutoNameDecision::Generated);
        assert_eq!(auto_name_decision(true, true, false), AutoNameDecision::Failed);
    }
    #[test]
    fn usage_and_texts() {
        assert_eq!(auto_name_usage(Some("u")), Some("u".to_string()));
        assert_eq!(auto_name_usage(None), None);
        assert_eq!(AUTO_NAME_NOT_FOUND, "Session not found");
        assert_eq!(AUTO_NAME_CLOSED, "The session was closed while its title was being generated. Please try again.");
        assert_eq!(AUTO_NAME_TITLE_KEY, "title");
        assert_eq!(AUTO_NAME_USAGE_KEY, "usage");
    }
}
