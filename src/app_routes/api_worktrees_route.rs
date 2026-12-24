//! Translated from pi-web app/api/worktrees/route.ts (route core).
//!
//! GET /api/worktrees?cwd=  →  `{ projectRoot, projectKey, isGit, isTopLevel,
//! currentWorktreePath, worktrees, removedWorktree? }`
//! POST — `{ cwd, branch }` adds a worktree; a branch another worktree holds
//! answers 409 with `code`/`branch`/`worktreePath`.
//! DELETE — `{ cwd, path, force? }` removes one.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/worktrees/route.ts";

/// The error bodies, in source order.
pub const WORKTREES_CWD_REQUIRED: &str = "cwd is required";
pub const WORKTREES_BRANCH_REQUIRED: &str = "branch is required";
pub const WORKTREES_PATH_REQUIRED: &str = "path is required";
pub const WORKTREES_ACCESS_DENIED: &str = "Access denied";
pub const WORKTREES_ROOT_ONLY: &str =
    "Worktrees can only be managed from a repository or worktree root";
pub const WORKTREES_CWD_MISSING_PREFIX: &str = "Directory does not exist: ";

/// `cwdMissingBody(cwd)`'s reason, from lib/missing-cwd.ts.
pub const WORKTREES_CWD_MISSING_REASON: &str = "cwd-missing";

/// The branch-in-use codes.
pub const WORKTREES_BRANCH_IN_USE: &str = "branch_in_use";
pub const WORKTREES_BRANCH_MISSING: &str = "branch_worktree_missing";

/// The GET answer's keys, in source order.
pub const WORKTREES_RESPONSE_KEYS: [&str; 7] = [
    "projectRoot",
    "projectKey",
    "isGit",
    "isTopLevel",
    "currentWorktreePath",
    "worktrees",
    "removedWorktree",
];

/// The POST answer's keys.
pub const WORKTREES_POST_KEYS: [&str; 2] = ["path", "branch"];

/// `cwdMissingBody(cwd)`: the error text, the reason, the folder.
pub fn worktrees_cwd_missing_body(cwd: &str) -> Vec<(String, String)> {
    vec![
        ("error".to_string(), format!("{}{}", WORKTREES_CWD_MISSING_PREFIX, cwd)),
        ("reason".to_string(), WORKTREES_CWD_MISSING_REASON.to_string()),
        ("cwd".to_string(), cwd.to_string()),
    ]
}

/// `!isFilePathAllowed(cwd, roots) || !isExistingFilePathAllowed(cwd, roots)`
/// — the same gate as /api/files.
pub fn cwd_allowed(path_allowed: bool, existing_allowed: bool) -> bool {
    path_allowed && existing_allowed
}

/// `await isWorktreeRoot(cwd) === false` — a subdirectory inside a repository
/// may not create or delete worktrees of the repository that encloses it.
pub fn worktree_root_allowed(is_worktree_root: bool) -> bool {
    is_worktree_root
}

/// `findCurrentWorktreePath(await listWorktrees(repoRoot), cwd) === null`
/// wrapped in try/catch: a failing list answers false.
pub fn removed_from(current_path: Option<&str>, list_ok: bool) -> bool {
    list_ok && current_path.is_none()
}

/// `project.isTopLevel && currentWorktreePath !== null` — otherwise the
/// subdirectory's worktrees are cleared and its own boundary kept.
pub fn expose_worktrees(is_top_level: bool, current_worktree_path: Option<&str>) -> bool {
    is_top_level && current_worktree_path.is_some()
}

/// The GET flow, in source order: CwdRequired (400), CwdMissing (400, the
/// typed body), AccessDenied (403), Answered, Failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreesGetDecision {
    CwdRequired,
    CwdMissing,
    AccessDenied,
    Answered,
    Failed,
}

pub fn worktrees_get_decision(
    cwd_present: bool,
    cwd_exists: bool,
    path_allowed_by_name: bool,
    existing_allowed: bool,
    ok: bool,
) -> WorktreesGetDecision {
    if !cwd_present {
        return WorktreesGetDecision::CwdRequired;
    }
    if !cwd_exists && path_allowed_by_name {
        return WorktreesGetDecision::CwdMissing;
    }
    if !existing_allowed {
        return WorktreesGetDecision::AccessDenied;
    }
    if ok {
        WorktreesGetDecision::Answered
    } else {
        WorktreesGetDecision::Failed
    }
}

/// The POST flow, in source order: CwdRequired (400), BranchRequired (400),
/// AccessDenied (403), CwdMissing (400, plain text), RootOnly (403),
/// Added (200), BranchInUse (409), BadRequest (400).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreesPostDecision {
    CwdRequired,
    BranchRequired,
    AccessDenied,
    CwdMissing,
    RootOnly,
    Added,
    BranchInUse,
    BadRequest,
}

pub fn worktrees_post_decision(
    cwd_present: bool,
    branch_present: bool,
    path_allowed: bool,
    cwd_exists: bool,
    is_worktree_root: bool,
    added: bool,
    branch_in_use: bool,
) -> WorktreesPostDecision {
    if !cwd_present {
        return WorktreesPostDecision::CwdRequired;
    }
    if !branch_present {
        return WorktreesPostDecision::BranchRequired;
    }
    if !path_allowed {
        return WorktreesPostDecision::AccessDenied;
    }
    if !cwd_exists {
        return WorktreesPostDecision::CwdMissing;
    }
    if !is_worktree_root {
        return WorktreesPostDecision::RootOnly;
    }
    if added {
        return WorktreesPostDecision::Added;
    }
    if branch_in_use {
        WorktreesPostDecision::BranchInUse
    } else {
        WorktreesPostDecision::BadRequest
    }
}

/// The DELETE flow, in source order: CwdRequired, PathRequired, AccessDenied,
/// RootOnly, Removed (200), Dirty (409), BadRequest (400).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreesDeleteDecision {
    CwdRequired,
    PathRequired,
    AccessDenied,
    RootOnly,
    Removed,
    Dirty,
    BadRequest,
}

pub fn worktrees_delete_decision(
    cwd_present: bool,
    path_present: bool,
    path_allowed: bool,
    is_worktree_root: bool,
    removed: bool,
    requires_force: bool,
) -> WorktreesDeleteDecision {
    if !cwd_present {
        return WorktreesDeleteDecision::CwdRequired;
    }
    if !path_present {
        return WorktreesDeleteDecision::PathRequired;
    }
    if !path_allowed {
        return WorktreesDeleteDecision::AccessDenied;
    }
    if !is_worktree_root {
        return WorktreesDeleteDecision::RootOnly;
    }
    if removed {
        return WorktreesDeleteDecision::Removed;
    }
    if requires_force {
        WorktreesDeleteDecision::Dirty
    } else {
        WorktreesDeleteDecision::BadRequest
    }
}

/// The 409 branch-in-use body:
/// `{ error, code: missing ? "branch_worktree_missing" : "branch_in_use",
/// branch, worktreePath }`.
pub fn branch_in_use_body(
    message: &str,
    missing: bool,
    branch: &str,
    worktree_path: &str,
) -> Vec<(String, String)> {
    vec![
        ("error".to_string(), message.to_string()),
        (
            "code".to_string(),
            if missing { WORKTREES_BRANCH_MISSING } else { WORKTREES_BRANCH_IN_USE }.to_string(),
        ),
        ("branch".to_string(), branch.to_string()),
        ("worktreePath".to_string(), worktree_path.to_string()),
    ]
}

/// `removeWorktree(cwd, path, body.force === true)`.
pub fn worktree_force(force: Option<bool>) -> bool {
    force == Some(true)
}

/// The DELETE failure body: `{ error, dirty }` with `dirty ?
/// worktreeRemovalRequiresForce(message) : false`.
pub fn delete_failure_body(message: &str, dirty: bool) -> Vec<(String, String)> {
    vec![
        ("error".to_string(), message.to_string()),
        ("dirty".to_string(), dirty.to_string()),
    ]
}

// TODO(untranslated): addWorktree/findCurrentWorktreePath/isWorktreeRoot/
// listWorktrees/removeWorktree/resolveProject/WorktreeBranchInUseError/
// worktreeRemovalRequiresForce (lib/worktree.ts), allowFileRoot/
// getAllowedFileRoots/isExistingFilePathAllowed/isFilePathAllowed
// (lib/file-access.ts), projectIdentityKey (lib/project-identity.ts),
// existsSync, errorMessage (lib/errors.ts), and NextResponse.json's
// serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn gates() {
        assert!(cwd_allowed(true, true));
        assert!(!cwd_allowed(true, false));
        assert!(!cwd_allowed(false, true));
        assert!(worktree_root_allowed(true));
        assert!(!worktree_root_allowed(false));
        assert!(expose_worktrees(true, Some("/w")));
        assert!(!expose_worktrees(true, None));
        assert!(!expose_worktrees(false, Some("/w")));
        assert!(removed_from(None, true));
        assert!(!removed_from(Some("/w"), true));
        assert!(!removed_from(None, false));
    }
    #[test]
    fn get_decision_order() {
        assert_eq!(worktrees_get_decision(false, true, true, true, true), WorktreesGetDecision::CwdRequired);
        assert_eq!(worktrees_get_decision(true, false, true, false, true), WorktreesGetDecision::CwdMissing);
        assert_eq!(worktrees_get_decision(true, true, true, false, true), WorktreesGetDecision::AccessDenied);
        assert_eq!(worktrees_get_decision(true, true, true, true, true), WorktreesGetDecision::Answered);
        assert_eq!(worktrees_get_decision(true, true, true, true, false), WorktreesGetDecision::Failed);
    }
    #[test]
    fn post_decision_order() {
        assert_eq!(worktrees_post_decision(false, true, true, true, true, true, false), WorktreesPostDecision::CwdRequired);
        assert_eq!(worktrees_post_decision(true, false, true, true, true, true, false), WorktreesPostDecision::BranchRequired);
        assert_eq!(worktrees_post_decision(true, true, false, true, true, true, false), WorktreesPostDecision::AccessDenied);
        assert_eq!(worktrees_post_decision(true, true, true, false, true, true, false), WorktreesPostDecision::CwdMissing);
        assert_eq!(worktrees_post_decision(true, true, true, true, false, true, false), WorktreesPostDecision::RootOnly);
        assert_eq!(worktrees_post_decision(true, true, true, true, true, true, false), WorktreesPostDecision::Added);
        assert_eq!(worktrees_post_decision(true, true, true, true, true, false, true), WorktreesPostDecision::BranchInUse);
        assert_eq!(worktrees_post_decision(true, true, true, true, true, false, false), WorktreesPostDecision::BadRequest);
    }
    #[test]
    fn delete_decision_order() {
        assert_eq!(worktrees_delete_decision(false, true, true, true, true, false), WorktreesDeleteDecision::CwdRequired);
        assert_eq!(worktrees_delete_decision(true, false, true, true, true, false), WorktreesDeleteDecision::PathRequired);
        assert_eq!(worktrees_delete_decision(true, true, false, true, true, false), WorktreesDeleteDecision::AccessDenied);
        assert_eq!(worktrees_delete_decision(true, true, true, false, true, false), WorktreesDeleteDecision::RootOnly);
        assert_eq!(worktrees_delete_decision(true, true, true, true, true, false), WorktreesDeleteDecision::Removed);
        assert_eq!(worktrees_delete_decision(true, true, true, true, false, true), WorktreesDeleteDecision::Dirty);
        assert_eq!(worktrees_delete_decision(true, true, true, true, false, false), WorktreesDeleteDecision::BadRequest);
    }
    #[test]
    fn bodies_and_constants() {
        assert_eq!(
            worktrees_cwd_missing_body("/gone")[0].1,
            "Directory does not exist: /gone"
        );
        assert_eq!(worktrees_cwd_missing_body("/gone")[1].1, WORKTREES_CWD_MISSING_REASON);
        assert_eq!(branch_in_use_body("m", false, "b", "/w")[1].1, WORKTREES_BRANCH_IN_USE);
        assert_eq!(branch_in_use_body("m", true, "b", "/w")[1].1, WORKTREES_BRANCH_MISSING);
        assert_eq!(delete_failure_body("m", true)[1].1, "true");
        assert!(worktree_force(Some(true)));
        assert!(!worktree_force(Some(false)));
        assert!(!worktree_force(None));
        assert_eq!(WORKTREES_CWD_REQUIRED, "cwd is required");
        assert_eq!(WORKTREES_BRANCH_REQUIRED, "branch is required");
        assert_eq!(WORKTREES_PATH_REQUIRED, "path is required");
        assert_eq!(WORKTREES_ACCESS_DENIED, "Access denied");
        assert_eq!(WORKTREES_ROOT_ONLY, "Worktrees can only be managed from a repository or worktree root");
        assert_eq!(WORKTREES_RESPONSE_KEYS.len(), 7);
        assert_eq!(WORKTREES_POST_KEYS, ["path", "branch"]);
    }
}
