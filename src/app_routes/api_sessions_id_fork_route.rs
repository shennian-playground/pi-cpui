//! Translated from pi-web
//! app/api/sessions/[id]
//! /fork/route.ts
//! (route core).
//!
//! The sidebar's Fork:
//! copies the session's
//! current branch into a
//! new session file named
//! after the source plus a
//! short random suffix
//! (lib/session-fork.ts).
//! File-level work, like
//! rename and delete: it
//! never starts, prompts
//! or shuts down an
//! AgentSession, so a
//! running source keeps
//! its run and an idle one
//! stays closed.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/sessions/[id]/fork/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const FORK_DYNAMIC: &str = "force-dynamic";

/// `const NO_STORE`.
pub const FORK_CACHE_CONTROL: &str = "no-store";

/// The refusal bodies, in
/// source order.
pub const FORK_UNTRUSTED: &str = "Untrusted API request";
pub const FORK_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const FORK_CWD_ABSOLUTE: &str = "cwd must be an absolute path";
pub const FORK_NOT_FOUND: &str = "Session not found";
pub const FORK_UNREADABLE: &str = "The forked session could not be read";

/// The refusal reasons.
pub const FORK_REASON_DENIED: &str = "request-denied";
pub const FORK_REASON_CWD: &str = "cwd-invalid";
pub const FORK_REASON_NOT_FOUND: &str = "not_found";
pub const FORK_REASON_FAILED: &str = "failed";

/// The fork statuses, in
/// the catch branch's
/// order: 404 for a
/// not_found code, 400 for
/// a cwd-invalid code, 409
/// for any other
/// SessionForkError.
pub const FORK_STATUSES: [u16; 3] = [404, 400, 409];

/// The answer's keys.
pub const FORK_SESSION_ID_KEY: &str = "sessionId";
pub const FORK_SESSION_KEY: &str = "session";

/// `body?.side === true`.
pub fn fork_side(body_side: Option<bool>) -> bool {
    body_side == Some(true)
}

/// `body !== null &&
/// typeof body === "object"
/// && Object.hasOwn(body, "cwd")`.
pub fn fork_has_cwd(body_present: bool, is_object: bool, has_own_cwd: bool) -> bool {
    body_present && is_object && has_own_cwd
}

/// `typeof body?.cwd ===
/// "string" ? body.cwd.trim()
/// : undefined`.
pub fn fork_target_cwd(raw: Option<&str>) -> Option<String> {
    raw.map(|value| value.trim().to_string())
}

/// `hasTargetCwd && (side
/// || !targetCwd ||
/// !isAbsolute(targetCwd))`
/// → 400 cwd-invalid.
pub fn fork_cwd_invalid(has_target_cwd: bool, side: bool, target_cwd: Option<&str>, absolute: bool) -> bool {
    has_target_cwd && (side || target_cwd.map(|cwd| cwd.is_empty() || !absolute).unwrap_or(true))
}

/// `sideChatNameFromText(body.name)
/// ?? undefined`.
/// TODO(untranslated): sideChatNameFromText
/// from lib/session-family.ts
/// (another line's file).
pub fn fork_side_name(raw: Option<&str>) -> Option<String> {
    raw.map(|name| name.to_string())
}

/// `sourcePath =
/// (opened?.isAlive()
/// ? opened.sessionFile : "")
/// || await resolveSessionPath(id)`.
pub fn fork_source_path(opened_file: &str, resolved_path: Option<&str>) -> Option<String> {
    if !opened_file.is_empty() {
        return Some(opened_file.to_string());
    }
    resolved_path.map(|value| value.to_string())
}

/// `liveLeafId =
/// wrapper?.isAlive()
/// ? wrapper.inner
/// .sessionManager.getLeafId()
/// : undefined`, then
/// `wrapper && liveLeafId
/// !== undefined &&
/// !wrapper.isRunning()`:
/// `diskLatest =
/// readLatestSessionEntryId(
/// wrapper.sessionFile)`;
/// `diskLatest &&
/// !wrapper.inner
/// .sessionManager.getEntry(
/// diskLatest)` → undefined.
pub fn fork_live_leaf_id(
    wrapper_alive: bool,
    wrapper_running: bool,
    live_leaf_id: Option<&str>,
    disk_latest: Option<&str>,
    disk_entry_known: bool,
) -> Option<String> {
    let mut leaf = if wrapper_alive {
        live_leaf_id.map(|value| value.to_string())
    } else {
        None
    };
    if wrapper_alive
        && leaf.is_some()
        && !wrapper_running
        && disk_latest.is_some()
        && !disk_entry_known
    {
        leaf = None;
    }
    leaf
}

/// `relation: side
/// ? { kind: "side",
/// parentSessionId: id }
/// : { kind: "fork",
/// originSessionId: id }`.
pub const FORK_RELATION_SIDE: &str = "side";
pub const FORK_RELATION_FORK: &str = "fork";

/// The fork's relation,
/// from `side`.
pub fn fork_relation(side: bool) -> (&'static str, &'static str) {
    if side {
        (FORK_RELATION_SIDE, "parentSessionId")
    } else {
        (FORK_RELATION_FORK, "originSessionId")
    }
}

/// The fork flow, in source
/// order: Untrusted,
/// ContentType, CwdInvalid,
/// NotFound, Answered,
/// Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForkDecision {
    Untrusted,
    ContentType,
    CwdInvalid,
    NotFound,
    Answered,
    Failed,
}

pub fn fork_decision(
    allowed: bool,
    json_content_type: bool,
    cwd_invalid: bool,
    source_resolved: bool,
    ok: bool,
) -> ForkDecision {
    if !allowed {
        return ForkDecision::Untrusted;
    }
    if !json_content_type {
        return ForkDecision::ContentType;
    }
    if cwd_invalid {
        return ForkDecision::CwdInvalid;
    }
    if !source_resolved {
        return ForkDecision::NotFound;
    }
    if ok {
        ForkDecision::Answered
    } else {
        ForkDecision::Failed
    }
}

/// `session = { ...info,
/// parentSessionId: id,
/// relation }` — the new
/// session's catalogue row,
/// as GET /api/sessions will
/// list it.
pub fn fork_session_row(info: &str, parent_id: &str, relation: &str) -> (String, String, String) {
    (info.to_string(), parent_id.to_string(), relation.to_string())
}

// TODO(untranslated): createSideSession/
// forkSessionBranch/
// forkSessionIntoCwd/
// readForkSourceTitle/
// SessionForkError
// (lib/session-fork.ts),
// cacheSessionPath/
// invalidateSessionListCache/
// invalidateSessionPathCache/
// readLatestSessionEntryId/
// readSessionInfo/
// resolveSessionPath
// (lib/session-reader.ts),
// getRpcSession
// (lib/rpc-manager.ts),
// allowFileRoot
// (lib/file-access.ts),
// hasJsonContentType/
// isApiRequestAllowed
// (lib/request-security.ts),
// errorMessage
// (lib/errors.ts), and
// NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn body_rules() {
        assert!(fork_side(Some(true)));
        assert!(!fork_side(Some(false)));
        assert!(!fork_side(None));
        assert!(fork_has_cwd(true, true, true));
        assert!(!fork_has_cwd(true, true, false));
        assert!(!fork_has_cwd(false, true, true));
        assert_eq!(fork_target_cwd(Some("  /p  ")), Some("/p".to_string()));
        assert_eq!(fork_target_cwd(None), None);
    }
    #[test]
    fn cwd_check() {
        assert!(!fork_cwd_invalid(true, false, Some("/p"), true));
        assert!(fork_cwd_invalid(true, false, Some("rel"), false));
        assert!(fork_cwd_invalid(true, true, Some("/p"), true));
        assert!(!fork_cwd_invalid(false, true, Some("rel"), false));
    }
    #[test]
    fn source_and_leaf() {
        assert_eq!(fork_source_path("/open", Some("/disk")), Some("/open".to_string()));
        assert_eq!(fork_source_path("", Some("/disk")), Some("/disk".to_string()));
        assert_eq!(fork_source_path("", None), None);
        assert_eq!(fork_live_leaf_id(true, false, Some("l"), Some("d"), false), None);
        assert_eq!(fork_live_leaf_id(true, false, Some("l"), Some("d"), true), Some("l".to_string()));
        assert_eq!(fork_live_leaf_id(true, true, Some("l"), Some("d"), false), Some("l".to_string()));
        assert_eq!(fork_live_leaf_id(false, false, Some("l"), Some("d"), false), None);
    }
    #[test]
    fn relation_and_decision() {
        assert_eq!(fork_relation(true), (FORK_RELATION_SIDE, "parentSessionId"));
        assert_eq!(fork_relation(false), (FORK_RELATION_FORK, "originSessionId"));
        assert_eq!(fork_decision(false, true, false, true, true), ForkDecision::Untrusted);
        assert_eq!(fork_decision(true, false, false, true, true), ForkDecision::ContentType);
        assert_eq!(fork_decision(true, true, true, true, true), ForkDecision::CwdInvalid);
        assert_eq!(fork_decision(true, true, false, false, true), ForkDecision::NotFound);
        assert_eq!(fork_decision(true, true, false, true, true), ForkDecision::Answered);
        assert_eq!(fork_decision(true, true, false, true, false), ForkDecision::Failed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(FORK_UNTRUSTED, "Untrusted API request");
        assert_eq!(FORK_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(FORK_CWD_ABSOLUTE, "cwd must be an absolute path");
        assert_eq!(FORK_NOT_FOUND, "Session not found");
        assert_eq!(FORK_UNREADABLE, "The forked session could not be read");
        assert_eq!(FORK_REASON_DENIED, "request-denied");
        assert_eq!(FORK_REASON_CWD, "cwd-invalid");
        assert_eq!(FORK_REASON_NOT_FOUND, "not_found");
        assert_eq!(FORK_REASON_FAILED, "failed");
        assert_eq!(FORK_STATUSES, [404, 400, 409]);
        assert_eq!(FORK_CACHE_CONTROL, "no-store");
        assert_eq!(FORK_SESSION_ID_KEY, "sessionId");
        assert_eq!(FORK_SESSION_KEY, "session");
        assert_eq!(FORK_DYNAMIC, "force-dynamic");
    }
}
