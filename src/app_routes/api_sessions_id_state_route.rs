//! Translated from pi-web
//! app/api/sessions/[id]
//! /state/route.ts
//! (route core).
//!
//! GET /api/sessions/[id]
//! /state — a live session's
//! runtime state, or that
//! the session is not
//! running.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/[id]/state/route.ts";

/// The 404 body.
pub const STATE_NOT_FOUND: &str = "Session not found";

/// The answer keys.
pub const STATE_RUNNING_KEY: &str = "running";
pub const STATE_STATE_KEY: &str = "state";

/// The live answer:
/// `{ running: true, state }`
/// from
/// `rpc.send({ type:
/// "get_state" })`.
pub const STATE_RPC_TYPE: &str = "get_state";

/// The not-running answer:
/// `{ running: false }`.
pub fn state_answer_running(running: bool) -> bool {
    running
}

/// The flow, in source
/// order: Running, NotFound,
/// NotRunning, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStateDecision {
    Running,
    NotFound,
    NotRunning,
    Failed,
}

pub fn session_state_decision(
    live_alive: bool,
    path_resolved: bool,
    ok: bool,
) -> SessionStateDecision {
    if live_alive {
        return SessionStateDecision::Running;
    }
    if !path_resolved {
        return SessionStateDecision::NotFound;
    }
    if ok {
        SessionStateDecision::NotRunning
    } else {
        SessionStateDecision::Failed
    }
}

// TODO(untranslated): getRpcSession
// (lib/rpc-manager.ts),
// resolveSessionPath
// (lib/session-reader.ts),
// and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_order() {
        assert_eq!(session_state_decision(true, false, true), SessionStateDecision::Running);
        assert_eq!(session_state_decision(false, false, true), SessionStateDecision::NotFound);
        assert_eq!(session_state_decision(false, true, true), SessionStateDecision::NotRunning);
        assert_eq!(session_state_decision(false, true, false), SessionStateDecision::Failed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(STATE_NOT_FOUND, "Session not found");
        assert_eq!(STATE_RUNNING_KEY, "running");
        assert_eq!(STATE_STATE_KEY, "state");
        assert_eq!(STATE_RPC_TYPE, "get_state");
        assert!(state_answer_running(true));
        assert!(!state_answer_running(false));
    }
}
