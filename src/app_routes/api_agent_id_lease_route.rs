//! Translated from pi-web app/api/agent/[id]/lease/route.ts (route core).
//!
//! POST /api/agent/[id]/lease — a page renews the session it has
//! selected, whether or not it holds the event stream: the session's
//! idle countdown starts over (`renewIdleTimer()`), so it is reaped
//! one idle timeout after the last page let go. The reply says what
//! is under way: a hidden page lets go of an idle stream and opens it
//! again when this reports activity (#1283). Never starts a wrapper.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/[id]/lease/route.ts";

/// `Cache-Control: no-store` answer header.
pub const LEASE_CACHE_CONTROL: &str = "no-store";

/// The answer body: `{ success, running, awaitingInput, subagentsActive }`.
/// `running` is a run, a queued prompt, a `!` command or a compaction
/// (`isRunning()`); `awaitingInput` is an extension dialog waiting for
/// an answer; `subagentsActive` is a subagent under this session, at
/// any depth, whose end starts a turn here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeaseResponse {
    pub success: bool,
    pub running: bool,
    pub awaiting_input: bool,
    pub subagents_active: bool,
}

pub fn lease_response(alive: bool, is_running: bool, is_awaiting_input: bool, subagents_active: bool) -> LeaseResponse {
    LeaseResponse {
        success: true,
        running: alive && is_running,
        awaiting_input: alive && is_awaiting_input,
        subagents_active,
    }
}

/// A wrapper built before a hot reload lacks `renewIdleTimer`; its own
/// timer still runs. Whether the renewal call is made:
/// `alive && typeof session.renewIdleTimer === "function"`.
pub fn lease_renews_timer(alive: bool, has_renew_method: bool) -> bool {
    alive && has_renew_method
}

/// The three state probes the body reports, in source order.
pub const LEASE_STATE_PROBES: [&str; 3] = ["isRunning", "isAwaitingInput", "hasUnsettledSubagentRun"];

// TODO(untranslated): `getRpcSession`/`renewIdleTimer` (lib/rpc-manager.ts)
// and `hasUnsettledSubagentRun` (lib/subagent-runtime.ts) are server
// runtime; NextResponse.json's serialization likewise.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn dead_session_reports_idle() {
        let response = lease_response(false, true, true, true);
        assert!(response.success && !response.running && !response.awaiting_input && response.subagents_active);
    }
    #[test]
    fn live_session_reports_state() {
        let response = lease_response(true, true, false, false);
        assert!(response.running && !response.awaiting_input);
        assert_eq!(lease_response(true, false, true, false).awaiting_input, true);
    }
    #[test]
    fn timer_renewal_requires_method() {
        assert!(!lease_renews_timer(false, true));
        assert!(!lease_renews_timer(true, false));
        assert!(lease_renews_timer(true, true));
        assert_eq!(LEASE_CACHE_CONTROL, "no-store");
        assert_eq!(LEASE_STATE_PROBES.len(), 3);
    }
}
