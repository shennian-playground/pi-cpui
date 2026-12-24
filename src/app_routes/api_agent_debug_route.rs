//! Translated from pi-web app/api/agent/debug/route.ts (route core).
//!
//! GET /api/agent/debug?session=<id> — the debug panel's server view: the global
//! layer and the selected session's detail in one request, since over HTTP/1.1
//! each request competes for the browser's six connections. Reads only
//! (lib/debug-snapshot.ts): never starts a wrapper, opens a stream or moves an
//! idle timer.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/debug/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AGENT_DEBUG_DYNAMIC: &str = "force-dynamic";

/// `export const runtime = "nodejs"` — the registries it reads live in this Node
/// process.
pub const AGENT_DEBUG_RUNTIME: &str = "nodejs";

/// `const MAX_SESSION_ID_LENGTH = 512`.
pub const MAX_SESSION_ID_LENGTH: usize = 512;

/// The query parameter that names the session.
pub const AGENT_DEBUG_SESSION_PARAM: &str = "session";

/// The response's only header: `{ "Cache-Control": "no-store" }`.
pub const AGENT_DEBUG_CACHE_CONTROL_HEADER: &str = "Cache-Control";
pub const AGENT_DEBUG_CACHE_CONTROL: &str = "no-store";

/// `requested && requested.length <= MAX_SESSION_ID_LENGTH ? requested : null` —
/// an empty id is falsy in the source, and `.length` counts UTF-16 code units,
/// not code points.
pub fn debug_session_id(requested: Option<&str>) -> Option<&str> {
    let value = requested?;
    if value.is_empty() {
        return None;
    }
    if utf16_len(value) > MAX_SESSION_ID_LENGTH {
        return None;
    }
    Some(value)
}

/// `string.length`: the number of UTF-16 code units.
fn utf16_len(value: &str) -> usize {
    value.encode_utf16().count()
}

/// The answer's headers, in source order.
pub fn debug_headers() -> Vec<(String, String)> {
    vec![(
        AGENT_DEBUG_CACHE_CONTROL_HEADER.to_string(),
        AGENT_DEBUG_CACHE_CONTROL.to_string(),
    )]
}

// TODO(untranslated): buildDebugSnapshot (lib/debug-snapshot.ts) — the snapshot
// it builds reads this process's registries and is not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() {
        assert_eq!(ROUTE, "app/api/agent/debug/route.ts");
        assert_eq!(AGENT_DEBUG_DYNAMIC, "force-dynamic");
        assert_eq!(AGENT_DEBUG_RUNTIME, "nodejs");
        assert_eq!(MAX_SESSION_ID_LENGTH, 512);
    }
    #[test]
    fn session_id_rules() {
        assert_eq!(debug_session_id(Some("abc")), Some("abc"));
        // An empty id is falsy in the source.
        assert_eq!(debug_session_id(Some("")), None);
        assert_eq!(debug_session_id(None), None);
        let exact = "x".repeat(512);
        assert_eq!(debug_session_id(Some(&exact)), Some(exact.as_str()));
        let long = "x".repeat(513);
        assert_eq!(debug_session_id(Some(&long)), None);
        // `.length` counts UTF-16 code units: an emoji is two of them.
        let emoji = "😀".repeat(257);
        assert_eq!(utf16_len(&emoji), 514);
        assert_eq!(debug_session_id(Some(&emoji)), None);
        let fitting = "😀".repeat(256);
        assert_eq!(debug_session_id(Some(&fitting)), Some(fitting.as_str()));
    }
    #[test]
    fn headers() {
        assert_eq!(
            debug_headers(),
            vec![("Cache-Control".to_string(), "no-store".to_string())]
        );
        assert_eq!(AGENT_DEBUG_SESSION_PARAM, "session");
    }
}
