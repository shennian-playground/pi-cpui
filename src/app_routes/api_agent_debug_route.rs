//! Translated from pi-web app/api/agent/debug/route.ts (route core).
//!
//! GET /api/agent/debug?session=<id> — the debug panel's server view: the
//! global layer and the selected session's detail in one request, since
//! over HTTP/1.1 each request competes for the browser's six connections.
//! Reads only (lib/debug-snapshot.ts): never starts a wrapper, opens a
//! stream or moves an idle timer.

/// `ROUTE` mirrors the file's source path; the Rust module path is
/// app_routes/api_agent_debug_route.rs.
pub const ROUTE: &str = "app/api/agent/debug/route.ts";

/// `MAX_SESSION_ID_LENGTH` — a session id longer than this is dropped to null.
pub const MAX_SESSION_ID_LENGTH: usize = 512;
/// `export const dynamic = "force-dynamic"`.
pub const AGENT_DEBUG_DYNAMIC: &str = "force-dynamic";
/// `export const runtime = "nodejs"` — the registries it reads live in this
/// Node process.
pub const AGENT_DEBUG_RUNTIME: &str = "nodejs";
/// `Cache-Control: no-store` answer header.
pub const AGENT_DEBUG_CACHE_CONTROL: &str = "no-store";

/// Query-parameter names the route reads.
pub const DEBUG_QUERY_PARAMS: [&str; 1] = ["session"];

/// The `session` query parameter's value, or null. The source keeps a
/// value only when it is truthy and short enough:
/// `requested && requested.length <= MAX_SESSION_ID_LENGTH ? requested : null`
/// — an empty string is falsy in JS, so it becomes null here too.
pub fn debug_session_id(requested: Option<&str>) -> Option<&str> {
    requested.filter(|value| !value.is_empty() && value.chars().count() <= MAX_SESSION_ID_LENGTH)
}

/// The answer body: `buildDebugSnapshot(sessionId)` with
/// `Cache-Control: no-store`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DebugResponse {
    pub session_id: Option<String>,
}

pub fn debug_response(session_id: Option<&str>) -> DebugResponse {
    DebugResponse { session_id: session_id.map(|value| value.to_string()) }
}

/// The `id` the debug panel passes; null becomes "".
pub fn debug_session_id_or_empty(requested: Option<&str>) -> String {
    debug_session_id(requested).unwrap_or_default().to_string()
}

// TODO(untranslated): the snapshot itself is lib/debug-snapshot.ts's job
// (another line's file) and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn session_id_length_capped() {
        assert_eq!(debug_session_id(Some("abc")), Some("abc"));
        assert_eq!(debug_session_id(Some("")), None);
        let long = "x".repeat(513);
        assert_eq!(debug_session_id(Some(&long)), None);
        assert_eq!(debug_session_id(Some(&"x".repeat(512))), Some("x".repeat(512).as_str()));
    }
    #[test]
    fn source_constants() {
        assert_eq!(AGENT_DEBUG_DYNAMIC, "force-dynamic");
        assert_eq!(AGENT_DEBUG_RUNTIME, "nodejs");
        assert_eq!(AGENT_DEBUG_CACHE_CONTROL, "no-store");
        assert_eq!(DEBUG_QUERY_PARAMS.len(), 1);
    }
}
