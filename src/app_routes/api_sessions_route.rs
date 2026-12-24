//! Translated from pi-web
//! app/api/sessions/route.ts
//! (route core).
//!
//! GET /api/sessions — the
//! session list: persisted
//! sessions merged with the
//! runtime's, each carrying
//! its subagent display
//! status, plus the list
//! version and the live
//! session ids.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SESSIONS_DYNAMIC: &str = "force-dynamic";

/// `Cache-Control: no-store`.
pub const SESSIONS_CACHE_CONTROL: &str = "no-store";

/// The 500 branch:
/// `{ error: String(error) }`.
pub const SESSIONS_ERROR_STATUS: u16 = 500;

/// The query parameters the
/// route reads.
pub const SESSIONS_QUERY_PARAMS: [&str; 2] = ["force", "summary"];

/// `force = searchParams.get("force") === "1"`.
pub fn force_query(raw: Option<&str>) -> bool {
    raw == Some("1")
}

/// `summary = searchParams.get("summary") === "1"`
/// — serves header/stat metadata so
/// the sidebar can paint without
/// waiting for every session
/// transcript to be parsed.
pub fn summary_query(raw: Option<&str>) -> bool {
    raw == Some("1")
}

/// The answer's keys, in
/// source order.
pub const SESSIONS_RESPONSE_KEYS: [&str; 5] = [
    "sessions",
    "sessionListVersion",
    "runningSessionIds",
    "awaitingInputSessionIds",
    "completionNotificationSuppressedSessionIds",
];

/// The GET flow, in source
/// order: Scanned, Merged,
/// Answered, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionsDecision {
    Scanned,
    Merged,
    Answered,
    Failed,
}

pub fn sessions_decision(scanned: bool, merged: bool) -> SessionsDecision {
    if !scanned {
        return SessionsDecision::Scanned;
    }
    if merged {
        SessionsDecision::Merged
    } else {
        SessionsDecision::Failed
    }
}

/// `summary ? listSessionSummaries()
/// : listAllSessions({ force })`.
pub fn summary_mode(summary: bool) -> bool {
    summary
}

// TODO(untranslated): listAllSessions/
// listSessionSummaries/
// getSessionListVersion/
// mergeSessionLists/
// attachSessionProjectInfo
// (lib/session-reader.ts),
// getRpcSessionInfos/
// withSubagentDisplayStatus/
// getRunningRpcSessionIds/
// getAwaitingInputRpcSessionIds/
// getCompletionNotificationSuppressedRpcSessionIds
// (lib/rpc-manager.ts),
// startServerPerf (lib/perf.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn queries() {
        assert!(force_query(Some("1")));
        assert!(!force_query(Some("0")));
        assert!(!force_query(None));
        assert!(summary_query(Some("1")));
        assert!(!summary_query(Some("0")));
        assert!(!summary_query(None));
    }
    #[test]
    fn decision_and_keys() {
        assert_eq!(sessions_decision(true, true), SessionsDecision::Merged);
        assert_eq!(sessions_decision(true, false), SessionsDecision::Failed);
        assert_eq!(sessions_decision(false, true), SessionsDecision::Scanned);
        assert_eq!(
            SESSIONS_RESPONSE_KEYS,
            [
                "sessions",
                "sessionListVersion",
                "runningSessionIds",
                "awaitingInputSessionIds",
                "completionNotificationSuppressedSessionIds"
            ]
        );
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(SESSIONS_DYNAMIC, "force-dynamic");
        assert_eq!(SESSIONS_CACHE_CONTROL, "no-store");
        assert_eq!(SESSIONS_ERROR_STATUS, 500);
        assert_eq!(SESSIONS_QUERY_PARAMS, ["force", "summary"]);
    }
}
