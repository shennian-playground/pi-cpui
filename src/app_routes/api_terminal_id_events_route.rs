//! Translated from pi-web app/api/terminal/[id]/events/route.ts (route core).

pub const ROUTE: &str = "app/api/terminal/[id]/events/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const TERMINAL_EVENTS_DYNAMIC: &str = "force-dynamic";
/// `export const runtime = "nodejs"`.
pub const TERMINAL_EVENTS_RUNTIME: &str = "nodejs";

/// The stream limits.
pub const TERMINAL_EVENTS_HEARTBEAT_MS: u64 = 30_000;
pub const TERMINAL_EVENTS_HIGH_WATER_MARK: usize = 256 * 1024;

/// The refusals and stream headers.
pub const TERMINAL_NOT_FOUND: &str = "Terminal not found";
pub const TERMINAL_NOT_FOUND_STATUS: u16 = 404;
pub const TERMINAL_EVENTS_CONTENT_TYPE: &str = "text/event-stream";
pub const TERMINAL_EVENTS_CACHE_CONTROL: &str = "no-cache, no-transform";
pub const TERMINAL_EVENTS_CONNECTION: &str = "keep-alive";
pub const TERMINAL_EVENTS_ACCEL_BUFFERING: &str = "no";

const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// `const cursor = req.headers.get("last-event-id") ?? searchParams.get("after")`
/// — the header wins, then `after`.
pub fn terminal_events_cursor<'a>(
    last_event_id: Option<&'a str>,
    after: Option<&'a str>,
) -> Option<&'a str> {
    last_event_id.or(after)
}

/// `cursor !== null && /^\d+$/.test(cursor) &&
/// Number.isSafeInteger(Number(cursor)) ? Number(cursor) : undefined`.
pub fn terminal_events_after(cursor: Option<&str>) -> Option<u64> {
    let value = cursor?;
    if value.is_empty() || !value.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    value
        .parse::<u64>()
        .ok()
        .filter(|value| *value <= MAX_SAFE_INTEGER)
}

/// The SSE frame: an output event carries `id: <offset>`, every event
/// `data: <json>` and a blank line.
pub fn terminal_event_frame(event_id: Option<u64>, data: &str) -> String {
    match event_id {
        Some(id) => format!("id: {id}\ndata: {data}\n\n"),
        None => format!("data: {data}\n\n"),
    }
}

/// `event.type === "exit" || event.type === "closed"` ends the stream.
pub fn terminal_event_finishes(event_type: &str) -> bool {
    event_type == "exit" || event_type == "closed"
}

/// The SSE headers, in source order.
pub fn terminal_events_headers() -> Vec<(String, String)> {
    vec![
        ("Content-Type".to_string(), TERMINAL_EVENTS_CONTENT_TYPE.to_string()),
        ("Cache-Control".to_string(), TERMINAL_EVENTS_CACHE_CONTROL.to_string()),
        ("Connection".to_string(), TERMINAL_EVENTS_CONNECTION.to_string()),
        ("X-Accel-Buffering".to_string(), TERMINAL_EVENTS_ACCEL_BUFFERING.to_string()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

#[cfg(test)]
mod api_terminal_id_events_extra_tests {
    use super::*;
    #[test]
    fn cursor_rules_match_source() {
        assert_eq!(terminal_events_after(Some("42")),Some(42));
        assert_eq!(terminal_events_after(Some("-1")),None);
        assert_eq!(terminal_events_after(Some("1.5")),None);
        assert_eq!(terminal_events_after(None),None);
        assert_eq!(terminal_events_after(Some("")),None);
        assert_eq!(terminal_events_after(Some("9007199254740992")),None);
        assert_eq!(terminal_events_cursor(Some("7"), Some("8")), Some("7"));
        assert_eq!(terminal_events_cursor(None, Some("8")), Some("8"));
        assert_eq!(terminal_event_frame(Some(3), "{}"), "id: 3\ndata: {}\n\n");
        assert_eq!(terminal_event_frame(None, "{}"), "data: {}\n\n");
        assert!(terminal_event_finishes("exit"));
        assert!(terminal_event_finishes("closed"));
        assert!(!terminal_event_finishes("output"));
        assert_eq!(terminal_events_headers()[0].1, "text/event-stream");
        assert_eq!(TERMINAL_EVENTS_HEARTBEAT_MS, 30_000);
        assert_eq!(TERMINAL_EVENTS_HIGH_WATER_MARK, 262_144);
        assert_eq!(TERMINAL_EVENTS_RUNTIME, "nodejs");
    }
}
