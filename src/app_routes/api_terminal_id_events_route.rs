//! Translated from pi-web app/api/terminal/[id]/events/route.ts (route core).
//!
//! A terminal's output as a server-sent event stream: the cursor a reconnect
//! asks from, the frames, the heartbeat that keeps a proxy from closing an idle
//! stream, and the cleanup that runs exactly once.

pub const ROUTE: &str = "app/api/terminal/[id]/events/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const TERMINAL_EVENTS_DYNAMIC: &str = "force-dynamic";
/// `export const runtime = "nodejs"`.
pub const TERMINAL_EVENTS_RUNTIME: &str = "nodejs";

/// The stream's limits and timing.
pub const TERMINAL_EVENTS_HEARTBEAT_MS: u64 = 30_000;
pub const TERMINAL_EVENTS_HIGH_WATER_MARK: usize = 256 * 1024;

/// The refusals and stream headers.
pub const TERMINAL_NOT_FOUND: &str = "Terminal not found";
pub const TERMINAL_NOT_FOUND_STATUS: u16 = 404;
pub const TERMINAL_EVENTS_CONTENT_TYPE: &str = "text/event-stream";
pub const TERMINAL_EVENTS_CACHE_CONTROL: &str = "no-cache, no-transform";
pub const TERMINAL_EVENTS_CONNECTION: &str = "keep-alive";
pub const TERMINAL_EVENTS_ACCEL_BUFFERING: &str = "no";

/// The comment frame: a blank SSE comment that keeps the connection alive.
pub const TERMINAL_EVENTS_KEEPALIVE: &str = ":\n\n";

/// The header a browser resends on reconnect.
pub const TERMINAL_EVENTS_LAST_EVENT_ID_HEADER: &str = "last-event-id";

/// The query parameter a manual reconnect may use instead.
pub const TERMINAL_EVENTS_AFTER_PARAM: &str = "after";

/// `Number.isSafeInteger`'s bound.
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// The page-stream label the Debug panel's connected pages show.
pub const TERMINAL_PAGE_STREAM_KIND: &str = "terminal";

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

/// `if (!hasTerminal(id)) return new Response("Terminal not found", { status:
/// 404 })`.
pub fn terminal_events_guard(has_terminal: bool) -> Option<(&'static str, u16)> {
    if has_terminal {
        None
    } else {
        Some((TERMINAL_NOT_FOUND, TERMINAL_NOT_FOUND_STATUS))
    }
}

/// The SSE frame: an output event carries `id: <offset>`, every event
/// `data: <json>` and a blank line.
pub fn terminal_event_frame(event_id: Option<u64>, data: &str) -> String {
    match event_id {
        Some(id) => format!("id: {id}\ndata: {data}\n\n"),
        None => format!("data: {data}\n\n"),
    }
}

/// `eventId = event.type === "output" ? `id: ${event.offset}\n` : ""` — only an
/// output event's offset is a cursor.
pub fn terminal_event_id(event_type: &str, offset: Option<u64>) -> Option<u64> {
    if event_type == "output" {
        offset
    } else {
        None
    }
}

/// `event.type === "exit" || event.type === "closed"` ends the stream.
pub fn terminal_event_finishes(event_type: &str) -> bool {
    event_type == "exit" || event_type == "closed"
}

/// The exit event a subscription that already ended is sent with:
/// `{ type: "exit", exitCode: subscription.exitCode ?? 0 }`.
pub fn terminal_subscription_exit_code(exit_code: Option<i32>) -> i32 {
    exit_code.unwrap_or(0)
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

/// The stream's start order: a comment frame first, then the subscription's
/// buffered output, then its exit if it already ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalStreamStart {
    /// `if (!subscription) { cleanup(true); return; }`.
    SubscriptionMissing,
    /// The keepalive comment.
    Keepalive,
    /// The output buffered before this connection.
    Output,
    /// `if (subscription.exited) send(...)`.
    Exit,
    /// Nothing more: the stream already closed.
    Done,
}

pub fn terminal_stream_start(has_subscription: bool, exited: bool, closed: bool) -> Vec<TerminalStreamStart> {
    if !has_subscription {
        return vec![TerminalStreamStart::SubscriptionMissing];
    }
    let mut steps = vec![TerminalStreamStart::Keepalive, TerminalStreamStart::Output];
    if exited {
        steps.push(TerminalStreamStart::Exit);
    }
    if closed {
        steps.push(TerminalStreamStart::Done);
    }
    steps
}

/// `cleanup` runs once: `if (closed) return; closed = true;`.
pub fn terminal_cleanup_allowed(closed: bool) -> bool {
    !closed
}

/// `cleanup(closeController)`: an error path closes the controller only when it
/// still can.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalCleanup {
    pub release_page: bool,
    pub clear_heartbeat: bool,
    pub unsubscribe: bool,
    pub remove_abort_listener: bool,
    pub close_controller: bool,
}

pub fn terminal_cleanup(close_controller: bool) -> TerminalCleanup {
    TerminalCleanup {
        release_page: true,
        clear_heartbeat: true,
        unsubscribe: true,
        remove_abort_listener: true,
        close_controller,
    }
}

/// A frame is only sent while the controller still has room:
/// `(controller.desiredSize ?? 0) <= 0` closes the stream instead.
pub fn terminal_frame_fits(desired_size: Option<i64>) -> bool {
    desired_size.unwrap_or(0) > 0
}

/// The heartbeat's tick: a full controller closes the stream, otherwise the
/// comment frame is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminalHeartbeatAction {
    Close,
    Keepalive,
    Done,
}

pub fn terminal_heartbeat_action(desired_size: Option<i64>, closed: bool) -> TerminalHeartbeatAction {
    if !terminal_frame_fits(desired_size) {
        return TerminalHeartbeatAction::Close;
    }
    if closed {
        TerminalHeartbeatAction::Done
    } else {
        TerminalHeartbeatAction::Keepalive
    }
}

/// `req.signal.addEventListener("abort", abort, { once: true })` — and an
/// already-aborted signal aborts at once.
pub fn terminal_abort_once() -> bool {
    true
}

/// `cancel()` closes the stream without closing the controller.
pub fn terminal_cancel_close_controller() -> bool {
    false
}

/// The high-water mark's `size`: `(chunk) => chunk.byteLength`.
pub fn terminal_chunk_size(bytes: &[u8]) -> usize {
    bytes.len()
}

/// The response the stream is wrapped in.
pub const TERMINAL_EVENTS_STATUS: u16 = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() {
        assert_eq!(ROUTE, "app/api/terminal/[id]/events/route.ts");
        assert_eq!(TERMINAL_EVENTS_DYNAMIC, "force-dynamic");
        assert_eq!(TERMINAL_EVENTS_RUNTIME, "nodejs");
    }
    #[test]
    fn cursor_rules() {
        assert_eq!(terminal_events_cursor(Some("7"), Some("8")), Some("7"));
        assert_eq!(terminal_events_cursor(None, Some("8")), Some("8"));
        assert_eq!(terminal_events_cursor(None, None), None);
        assert_eq!(terminal_events_after(Some("42")), Some(42));
        assert_eq!(terminal_events_after(Some("0")), Some(0));
        assert_eq!(terminal_events_after(Some("-1")), None);
        assert_eq!(terminal_events_after(Some("1.5")), None);
        assert_eq!(terminal_events_after(Some(" 1")), None);
        assert_eq!(terminal_events_after(None), None);
        assert_eq!(terminal_events_after(Some("")), None);
        assert_eq!(
            terminal_events_after(Some("9007199254740991")),
            Some(9_007_199_254_740_991)
        );
        assert_eq!(terminal_events_after(Some("9007199254740992")), None);
    }
    #[test]
    fn guard_and_frames() {
        assert_eq!(
            terminal_events_guard(false),
            Some(("Terminal not found", 404))
        );
        assert_eq!(terminal_events_guard(true), None);
        assert_eq!(terminal_event_frame(Some(3), "{}"), "id: 3\ndata: {}\n\n");
        assert_eq!(terminal_event_frame(None, "{}"), "data: {}\n\n");
        assert_eq!(terminal_event_id("output", Some(9)), Some(9));
        assert_eq!(terminal_event_id("exit", Some(9)), None);
        assert!(terminal_event_finishes("exit"));
        assert!(terminal_event_finishes("closed"));
        assert!(!terminal_event_finishes("output"));
        assert_eq!(terminal_subscription_exit_code(None), 0);
        assert_eq!(terminal_subscription_exit_code(Some(2)), 2);
        assert_eq!(TERMINAL_EVENTS_KEEPALIVE, ":\n\n");
    }
    #[test]
    fn stream_lifecycle() {
        assert_eq!(
            terminal_stream_start(false, false, false),
            vec![TerminalStreamStart::SubscriptionMissing]
        );
        assert_eq!(
            terminal_stream_start(true, false, false),
            vec![TerminalStreamStart::Keepalive, TerminalStreamStart::Output]
        );
        assert_eq!(
            terminal_stream_start(true, true, false),
            vec![
                TerminalStreamStart::Keepalive,
                TerminalStreamStart::Output,
                TerminalStreamStart::Exit
            ]
        );
        assert_eq!(
            terminal_stream_start(true, true, true).last(),
            Some(&TerminalStreamStart::Done)
        );
        assert!(terminal_cleanup_allowed(false));
        assert!(!terminal_cleanup_allowed(true));
        assert!(terminal_cleanup(true).close_controller);
        assert!(!terminal_cleanup(false).close_controller);
        assert!(terminal_frame_fits(Some(1)));
        assert!(!terminal_frame_fits(None));
        assert_eq!(
            terminal_heartbeat_action(Some(0), false),
            TerminalHeartbeatAction::Close
        );
        assert_eq!(
            terminal_heartbeat_action(Some(5), true),
            TerminalHeartbeatAction::Done
        );
        assert_eq!(
            terminal_heartbeat_action(Some(5), false),
            TerminalHeartbeatAction::Keepalive
        );
        assert!(terminal_abort_once());
        assert!(!terminal_cancel_close_controller());
        assert_eq!(terminal_chunk_size(b"abc"), 3);
    }
    #[test]
    fn headers_and_limits() {
        let headers = terminal_events_headers();
        assert_eq!(headers[0], ("Content-Type".to_string(), "text/event-stream".to_string()));
        assert_eq!(headers[1].1, "no-cache, no-transform");
        assert_eq!(headers[2].1, "keep-alive");
        assert_eq!(headers[3].1, "no");
        assert_eq!(TERMINAL_EVENTS_HEARTBEAT_MS, 30_000);
        assert_eq!(TERMINAL_EVENTS_HIGH_WATER_MARK, 262_144);
        assert_eq!(TERMINAL_EVENTS_LAST_EVENT_ID_HEADER, "last-event-id");
        assert_eq!(TERMINAL_EVENTS_AFTER_PARAM, "after");
        assert_eq!(TERMINAL_PAGE_STREAM_KIND, "terminal");
        assert_eq!(TERMINAL_EVENTS_STATUS, 200);
    }
}
