//! Translated from pi-web
//! app/api/sessions/search/route.ts
//! (route core).
//!
//! GET /api/sessions/search
//! — full-text search over the
//! session catalogue.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/search/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SESSIONS_SEARCH_DYNAMIC: &str = "force-dynamic";

/// The query cap:
/// `query.length > 200`.
pub const SESSIONS_SEARCH_QUERY_MAX: usize = 200;

/// The 400 body.
pub const SESSIONS_SEARCH_TOO_LONG: &str =
    "Search query exceeds 200 characters";

/// The 500 branch:
/// `{ error: String(error) }`.
pub const SESSIONS_SEARCH_ERROR_STATUS: u16 = 500;

/// `Cache-Control: no-store`.
pub const SESSIONS_SEARCH_CACHE_CONTROL: &str = "no-store";

/// `(new URL(request.url)
/// .searchParams.get("q") ??
/// "").trim()`.
pub fn search_query(raw: Option<&str>) -> String {
    raw.unwrap_or("").trim().to_string()
}

/// `query.length > 200` —
/// JS `.length`, so UTF-16 code
/// units, not chars.
pub fn search_query_too_long(query: &str) -> bool {
    query.encode_utf16().count() > SESSIONS_SEARCH_QUERY_MAX
}

/// `query &&
/// !request.signal.aborted`
/// — the catalog is read only
/// with a query and a live
/// request.
pub fn search_reads_catalog(query: &str, aborted: bool) -> bool {
    !query.is_empty() && !aborted
}

/// `listAllSessions({
/// allowStale: true })` — the
/// stale read keeps the request
/// off the catalogue rebuild
/// path: agent activity
/// invalidates the scan
/// constantly, and rebuilding
/// it costs hundreds of
/// milliseconds because
/// loadAllSessions() re-reads
/// every forked and subagent
/// session. The trade-off is
/// that a session created in
/// the last couple of seconds
/// is not searched yet; the
/// stale read schedules the
/// rebuild, so the next search
/// sees it.
pub const SESSIONS_SEARCH_ALLOW_STALE: bool = true;

/// Side chats stay in the
/// search: lib/session-search
/// .ts only reads what follows
/// their boundary message, so
/// inherited history is not
/// duplicated from the parent.
pub const SESSIONS_SEARCH_SIDE_OWN_ENTRIES: bool = false;

/// The GET flow, in source
/// order: QueryTooLong, Searched,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionsSearchDecision {
    QueryTooLong,
    Searched,
    Failed,
}

pub fn sessions_search_decision(
    too_long: bool,
    ok: bool,
) -> SessionsSearchDecision {
    if too_long {
        return SessionsSearchDecision::QueryTooLong;
    }
    if ok {
        SessionsSearchDecision::Searched
    } else {
        SessionsSearchDecision::Failed
    }
}

// TODO(untranslated): listAllSessions
// (lib/session-reader.ts),
// searchSessionContents
// (lib/session-search.ts),
// request.signal, and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn query_rules() {
        assert_eq!(search_query(Some("  x  ")), "x");
        assert_eq!(search_query(None), "");
        assert!(search_query_too_long(&"q".repeat(201)));
        assert!(!search_query_too_long(&"q".repeat(200)));
        assert!(search_reads_catalog("q", false));
        assert!(!search_reads_catalog("", false));
        assert!(!search_reads_catalog("q", true));
    }
    #[test]
    fn decision_and_constants() {
        assert_eq!(sessions_search_decision(true, true), SessionsSearchDecision::QueryTooLong);
        assert_eq!(sessions_search_decision(false, true), SessionsSearchDecision::Searched);
        assert_eq!(sessions_search_decision(false, false), SessionsSearchDecision::Failed);
        assert_eq!(SESSIONS_SEARCH_QUERY_MAX, 200);
        assert_eq!(SESSIONS_SEARCH_TOO_LONG, "Search query exceeds 200 characters");
        assert_eq!(SESSIONS_SEARCH_ERROR_STATUS, 500);
        assert_eq!(SESSIONS_SEARCH_CACHE_CONTROL, "no-store");
        assert!(SESSIONS_SEARCH_ALLOW_STALE);
        assert!(!SESSIONS_SEARCH_SIDE_OWN_ENTRIES);
        assert_eq!(SESSIONS_SEARCH_DYNAMIC, "force-dynamic");
    }
}
