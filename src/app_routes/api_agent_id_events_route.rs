//! Translated from pi-web app/api/agent/[id]/events/route.ts (route core).
//!
//! GET /api/agent/[id]/events?holder=<page id> — SSE stream of agent
//! events. The holder, the request's reported address and its browser
//! label only label the stream for the debug panel: the page's lease
//! renewals keep the session alive, never the stream (#1283).
//! `&outputDeltas=1`: a running tool's output comes as its changes
//! (lib/tool-output-delta.ts).

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/[id]/events/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AGENT_EVENTS_DYNAMIC: &str = "force-dynamic";

/// The SSE answer headers: Content-Type, Cache-Control, Connection,
/// X-Accel-Buffering.
pub const AGENT_EVENTS_HEADERS: [(&str, &str); 4] = [
    ("Content-Type", "text/event-stream"),
    ("Cache-Control", "no-cache, no-transform"),
    ("Connection", "keep-alive"),
    ("X-Accel-Buffering", "no"),
];

/// Query-parameter names the route reads.
pub const AGENT_EVENTS_QUERY_PARAMS: [&str; 2] = ["holder", "outputDeltas"];

/// `outputDeltas === "1"`.
pub fn output_deltas_enabled(param: Option<&str>) -> bool {
    param == Some("1")
}

/// The route's control flow, in source order:
/// Aborted (before anything: `req.signal.aborted` → 204),
/// UseRunning (an already-running, alive session),
/// SessionNotFound (`resolveSessionPath` found nothing → 404
/// "Session not found"), AbortedAfter (signal aborted while
/// resolving → 204), StartSession (start an RPC session).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentEventsDecision {
    Aborted,
    UseRunning,
    SessionNotFound,
    AbortedAfter,
    StartSession,
}

pub fn agent_events_decision(
    aborted_before: bool,
    running_alive: bool,
    path_found: bool,
    aborted_after: bool,
) -> AgentEventsDecision {
    if aborted_before {
        return AgentEventsDecision::Aborted;
    }
    if running_alive {
        return AgentEventsDecision::UseRunning;
    }
    if !path_found {
        return AgentEventsDecision::SessionNotFound;
    }
    if aborted_after {
        return AgentEventsDecision::AbortedAfter;
    }
    AgentEventsDecision::StartSession
}

/// `isValidLivenessHolder(holderParam) ? holderParam : null` — the
/// holder only labels the stream for the debug panel.
/// TODO(untranslated): `isValidLivenessHolder` lives in
/// lib/session-liveness.ts (another line's file); pass it through.
pub fn agent_events_holder(holder_param: Option<&str>, valid: bool) -> Option<&str> {
    if valid { holder_param } else { None }
}

/// The `describeStreamClient(req.headers)` label merged into the
/// stream options alongside `holder`.
/// TODO(untranslated): lib/stream-client.ts's describeStreamClient —
/// browser-only headers (`sec-ch-ua`, address reporting).
pub fn agent_events_stream_options(holder: Option<&str>) -> AgentEventsOptions {
    AgentEventsOptions { holder: holder.map(str::to_string) }
}

/// `{ holder, ...describeStreamClient(req.headers) }` plus
/// `{ outputDeltas }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentEventsOptions {
    pub holder: Option<String>,
}

// TODO(untranslated): `createAgentEventStream` (lib/agent-event-stream.ts)
// and the SSE `Response(stream, ...)` body are server/EventSource
// runtime; this file carries the state machine, headers and decisions.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_matches_source_order() {
        assert_eq!(agent_events_decision(true, true, true, false), AgentEventsDecision::Aborted);
        assert_eq!(agent_events_decision(false, true, false, false), AgentEventsDecision::UseRunning);
        assert_eq!(agent_events_decision(false, false, false, false), AgentEventsDecision::SessionNotFound);
        assert_eq!(agent_events_decision(false, false, true, true), AgentEventsDecision::AbortedAfter);
        assert_eq!(agent_events_decision(false, false, true, false), AgentEventsDecision::StartSession);
    }
    #[test]
    fn deltas_and_headers() {
        assert!(output_deltas_enabled(Some("1")));
        assert!(!output_deltas_enabled(Some("0")));
        assert!(!output_deltas_enabled(None));
        assert_eq!(AGENT_EVENTS_HEADERS[0], ("Content-Type", "text/event-stream"));
        assert_eq!(AGENT_EVENTS_HEADERS[3], ("X-Accel-Buffering", "no"));
        assert_eq!(AGENT_EVENTS_DYNAMIC, "force-dynamic");
    }
    #[test]
    fn holder_passes_when_valid() {
        assert_eq!(agent_events_holder(Some("page-1"), true), Some("page-1"));
        assert_eq!(agent_events_holder(Some("page-1"), false), None);
        assert_eq!(agent_events_holder(None, true), None);
        assert_eq!(agent_events_stream_options(Some("page-1")).holder, Some("page-1".to_string()));
    }
}
