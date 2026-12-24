//! Translated from pi-web app/api/agent/running/route.ts (route core).
//!
//! GET /api/agent/running — lightweight snapshot for
//! visible-tab polling. `sessionUiStateRevision` (null when
//! unreadable) tells the sidebar its pins and archive changed
//! elsewhere; it costs one stat while the file is unchanged.
//! `subagentsActiveSessionIds`: sessions whose subagents can
//! still start a run there, so the sidebar announces their
//! completion only after the last one. `serverNow`: this
//! server's clock, which stamps reads (`readAt`); a browser
//! dates its unread markers on it (lib/unread-markers.ts),
//! never on its own.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/agent/running/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AGENT_RUNNING_DYNAMIC: &str = "force-dynamic";

/// `Cache-Control: no-store` answer header.
pub const AGENT_RUNNING_CACHE_CONTROL: &str = "no-store";

/// The answer body keys, in source order.
pub const RUNNING_RESPONSE_KEYS: [&str; 7] = [
    "sessionListVersion",
    "runningSessionIds",
    "awaitingInputSessionIds",
    "completionNotificationSuppressedSessionIds",
    "subagentsActiveSessionIds",
    "sessionUiStateRevision",
    "serverNow",
];

pub fn agent_running_response_keys() -> &'static [&'static str] {
    &RUNNING_RESPONSE_KEYS
}

/// The body shape: `{ sessionListVersion, runningSessionIds,
/// awaitingInputSessionIds, completionNotificationSuppressedSessionIds,
/// subagentsActiveSessionIds, sessionUiStateRevision, serverNow }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRunningResponse {
    pub session_list_version: Option<u64>,
    pub running_session_ids: Vec<String>,
    pub awaiting_input_session_ids: Vec<String>,
    pub completion_notification_suppressed_session_ids: Vec<String>,
    pub subagents_active_session_ids: Vec<String>,
    pub session_ui_state_revision: Option<u64>,
    pub server_now: u64,
}

/// The `sessionUiStateRevision` field: null when unreadable.
pub fn agent_running_revision(revision: Option<u64>) -> Option<u64> {
    revision
}

/// The `serverNow` field: this server's clock (`Date.now()`).
pub fn agent_running_server_now(now_ms: u64) -> u64 {
    now_ms
}

// TODO(untranslated): the five lib readers —
// getSessionListVersion/getSessionUiStateRevision
// (lib/session-reader.ts, lib/session-ui-state.ts),
// getRunningRpcSessionIds/getAwaitingInputRpcSessionIds/
// getCompletionNotificationSuppressedRpcSessionIds
// (lib/rpc-manager.ts), getSessionIdsWithUnsettledSubagentRuns
// (lib/subagent-runtime.ts) — and NextResponse.json.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn key_rules_match_source() {
        assert_eq!(agent_running_response_keys().len(), 7);
        assert_eq!(agent_running_response_keys()[0], "sessionListVersion");
        assert_eq!(agent_running_response_keys()[6], "serverNow");
        assert_eq!(RUNNING_RESPONSE_KEYS.len(), 7);
    }
    #[test]
    fn revision_and_clock() {
        assert_eq!(agent_running_revision(Some(3)), Some(3));
        assert_eq!(agent_running_revision(None), None);
        assert_eq!(agent_running_server_now(1234), 1234);
    }
    #[test]
    fn body_shape_defaults() {
        let response = AgentRunningResponse {
            session_list_version: None,
            running_session_ids: vec![],
            awaiting_input_session_ids: vec![],
            completion_notification_suppressed_session_ids: vec![],
            subagents_active_session_ids: vec![],
            session_ui_state_revision: None,
            server_now: 0,
        };
        assert_eq!(response.server_now, 0);
    }
    #[test]
    fn dynamic_header() {
        assert_eq!(AGENT_RUNNING_DYNAMIC, "force-dynamic");
        assert_eq!(AGENT_RUNNING_CACHE_CONTROL, "no-store");
    }
}
