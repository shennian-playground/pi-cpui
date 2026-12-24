//! Translated from pi-web
//! app/api/sessions/delete/route.ts
//! (route core).
//!
//! A project group's "Delete all
//! sessions": the ids the
//! sidebar showed in its
//! confirmation, each with the
//! subagent sessions below it,
//! in one pass over the
//! catalogue (lib/session-delete
//! .ts). A session that started
//! running since is kept and
//! reported, never stopped; an
//! id already gone is reported
//! too.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/delete/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const SESSIONS_DELETE_DYNAMIC: &str = "force-dynamic";

/// `keepRunning: true` — the
/// delete never stops a session
/// that started running since
/// the confirmation.
pub const SESSIONS_DELETE_KEEP_RUNNING: bool = true;

/// The answer's `stats`-like
/// key of the result:
/// `SessionDeleteResult`.
pub const SESSIONS_DELETE_RESULT_KEY: &str = "result";

/// The 500 catch branch.
pub const SESSIONS_DELETE_ERROR_STATUS: u16 = 500;

/// `Cache-Control: no-store`,
/// from `NO_STORE`.
pub const SESSIONS_DELETE_CACHE_CONTROL: &str = "no-store";

/// `readSessionIdsRequest(req,
/// MAX_SESSION_DELETE_IDS)`:
/// the id limit. The value is
/// MAX_SESSION_DELETE_IDS in
/// lib/session-delete.ts.
pub const SESSIONS_DELETE_MAX_IDS: usize = 500;

/// The POST flow, in source
/// order: IdsRefused, Deleted,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionsDeleteDecision {
    IdsRefused,
    Deleted,
    Failed,
}

pub fn sessions_delete_decision(
    ids_refused: bool,
    ok: bool,
) -> SessionsDeleteDecision {
    if ids_refused {
        return SessionsDeleteDecision::IdsRefused;
    }
    if ok {
        SessionsDeleteDecision::Deleted
    } else {
        SessionsDeleteDecision::Failed
    }
}

// TODO(untranslated): readSessionIdsRequest/
// NO_STORE/noStoreRefusal (lib/session-ids-request.ts),
// deleteSessions (lib/session-delete.ts),
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_and_constants() {
        assert_eq!(sessions_delete_decision(true, true), SessionsDeleteDecision::IdsRefused);
        assert_eq!(sessions_delete_decision(false, true), SessionsDeleteDecision::Deleted);
        assert_eq!(sessions_delete_decision(false, false), SessionsDeleteDecision::Failed);
        assert!(SESSIONS_DELETE_KEEP_RUNNING);
        assert_eq!(SESSIONS_DELETE_CACHE_CONTROL, "no-store");
        assert_eq!(SESSIONS_DELETE_ERROR_STATUS, 500);
        assert_eq!(SESSIONS_DELETE_DYNAMIC, "force-dynamic");
    }
}
