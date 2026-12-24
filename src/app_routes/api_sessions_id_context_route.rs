//! Translated from pi-web
//! app/api/sessions/[id]
//! /context/route.ts
//! (route core).
//!
//! GET /api/sessions/[id]
//! /context — the session's
//! transcript context,
//! paged upward with
//! `before` and capped with
//! `tail`.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/[id]/context/route.ts";

/// The query parameters the
/// route reads.
pub const CONTEXT_QUERY_PARAMS: [&str; 6] = [
    "leafId",
    "deferThinking",
    "deferMedia",
    "tail",
    "before",
    "deferUploads",
];

/// `leafId =
/// url.searchParams.get("leafId")
/// ?? undefined`.
pub fn context_leaf_id(raw: Option<&str>) -> Option<String> {
    raw.map(|value| value.to_string())
}

/// `const rawTail =
/// Number(url.searchParams
/// .get("tail"));
/// Number.isFinite(rawTail)
/// && rawTail > 0 ?
/// Math.min(rawTail, 1000) : 50`.
pub const CONTEXT_TAIL_DEFAULT: f64 = 50.0;
pub const CONTEXT_TAIL_MAX: f64 = 1000.0;

pub fn context_tail(raw: Option<&str>) -> f64 {
    let raw_tail = match raw.and_then(|value| value.parse::<f64>().ok()) {
        Some(value) => value,
        None => return CONTEXT_TAIL_DEFAULT,
    };
    if raw_tail > 0.0 {
        raw_tail.min(CONTEXT_TAIL_MAX)
    } else {
        CONTEXT_TAIL_DEFAULT
    }
}

/// `deferUploads =
/// url.searchParams.get("deferUploads") === "1"`.
pub fn context_defer_uploads(raw: Option<&str>) -> bool {
    raw == Some("1")
}

/// `excludeLeaf:
/// Boolean(before)` —
/// `before` is the oldest
/// entry already on the
/// client; fetch its
/// ancestors only, so
/// prepending the page does
/// not duplicate `before`.
pub fn context_exclude_leaf(before: Option<&str>) -> bool {
    before.is_some()
}

/// The answer's keys.
pub const CONTEXT_RESPONSE_KEYS: [&str; 4] = [
    "context",
    "tail",
    "before",
    "leafId",
];

/// `before: before ??
/// null`.
pub fn context_before(before: Option<&str>) -> Option<String> {
    before.map(|value| value.to_string())
}

/// `branchLeafId =
/// leafId ?? sm.getLeafId()`.
pub fn context_branch_leaf_id(leaf_id: Option<&str>, manager_leaf_id: Option<&str>) -> Option<String> {
    leaf_id.or(manager_leaf_id).map(|value| value.to_string())
}

/// The flow, in source
/// order: NotFound, Answered,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextDecision {
    NotFound,
    Answered,
    Failed,
}

pub fn context_decision(live: bool, path_resolved: bool, ok: bool) -> ContextDecision {
    if !live && !path_resolved {
        return ContextDecision::NotFound;
    }
    if ok {
        ContextDecision::Answered
    } else {
        ContextDecision::Failed
    }
}

// TODO(untranslated): resolveSessionPath/
// openSessionManager/
// buildSessionContext (lib/session-reader.ts),
// getLiveRpcSession (lib/rpc-manager.ts),
// attachTranscriptNotices/
// readSessionTranscriptNotices
// (lib/transcript-notices-server.ts),
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn leaf_and_tail() {
        assert_eq!(context_leaf_id(Some("leaf")), Some("leaf".to_string()));
        assert_eq!(context_leaf_id(None), None);
        assert_eq!(context_tail(None), CONTEXT_TAIL_DEFAULT);
        assert_eq!(context_tail(Some("abc")), CONTEXT_TAIL_DEFAULT);
        assert_eq!(context_tail(Some("0")), CONTEXT_TAIL_DEFAULT);
        assert_eq!(context_tail(Some("10")), 10.0);
        assert_eq!(context_tail(Some("5000")), CONTEXT_TAIL_MAX);
    }
    #[test]
    fn defer_and_exclude() {
        assert!(context_defer_uploads(Some("1")));
        assert!(!context_defer_uploads(Some("0")));
        assert!(!context_defer_uploads(None));
        assert!(context_exclude_leaf(Some("x")));
        assert!(!context_exclude_leaf(None));
    }
    #[test]
    fn branch_leaf_and_before() {
        assert_eq!(
            context_branch_leaf_id(Some("leaf"), Some("manager")),
            Some("leaf".to_string())
        );
        assert_eq!(
            context_branch_leaf_id(None, Some("manager")),
            Some("manager".to_string())
        );
        assert_eq!(context_branch_leaf_id(None, None), None);
        assert_eq!(context_before(Some("x")), Some("x".to_string()));
        assert_eq!(context_before(None), None);
    }
    #[test]
    fn decision_and_constants() {
        assert_eq!(context_decision(false, false, true), ContextDecision::NotFound);
        assert_eq!(context_decision(true, false, true), ContextDecision::Answered);
        assert_eq!(context_decision(true, true, false), ContextDecision::Failed);
        assert_eq!(CONTEXT_QUERY_PARAMS.len(), 6);
        assert_eq!(CONTEXT_RESPONSE_KEYS, ["context", "tail", "before", "leafId"]);
    }
}
