//! Translated from pi-web app/api/worktrees/route.ts (route core).

pub const ROUTE: &str = "app/api/worktrees/route.ts";

/// The refusals, in source order.
pub const WORKTREES_CWD_REQUIRED: &str = "cwd is required";
pub const WORKTREES_BRANCH_REQUIRED: &str = "branch is required";
pub const WORKTREES_PATH_REQUIRED: &str = "path is required";
pub const WORKTREES_ACCESS_DENIED: &str = "Access denied";
pub const WORKTREES_ROOT_REQUIRED: &str =
    "Worktrees can only be managed from a repository or worktree root";
pub const WORKTREES_DIR_MISSING_PREFIX: &str = "Directory does not exist: ";

/// The statuses.
pub const WORKTREES_BAD_REQUEST: u16 = 400;
pub const WORKTREES_FORBIDDEN: u16 = 403;
pub const WORKTREES_CONFLICT: u16 = 409;
pub const WORKTREES_ERROR_STATUS: u16 = 500;

/// The conflict codes.
pub const WORKTREES_BRANCH_IN_USE: &str = "branch_in_use";
pub const WORKTREES_BRANCH_MISSING: &str = "branch_worktree_missing";

/// The GET answer's keys.
pub const WORKTREES_PROJECT_ROOT_KEY: &str = "projectRoot";
pub const WORKTREES_PROJECT_KEY: &str = "projectKey";
pub const WORKTREES_IS_GIT_KEY: &str = "isGit";
pub const WORKTREES_IS_TOP_LEVEL_KEY: &str = "isTopLevel";
pub const WORKTREES_CURRENT_KEY: &str = "currentWorktreePath";
pub const WORKTREES_LIST_KEY: &str = "worktrees";
pub const WORKTREES_REMOVED_KEY: &str = "removedWorktree";

/// A GET body's fixed fields (the lists stay opaque here).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreesBody {
    pub project_root: String,
    pub project_key: String,
    pub is_git: bool,
    pub is_top_level: bool,
    pub current_worktree_path: Option<String>,
    pub removed_worktree: bool,
}

pub fn worktrees_body(
    project_root: &str,
    project_key: &str,
    is_git: bool,
    is_top_level: bool,
    current_worktree_path: Option<&str>,
    removed_worktree: bool,
) -> WorktreesBody {
    WorktreesBody {
        project_root: project_root.to_string(),
        project_key: project_key.to_string(),
        is_git,
        is_top_level,
        current_worktree_path: current_worktree_path.map(|value| value.to_string()),
        removed_worktree,
    }
}

/// A subdirectory keeps its own root and file boundary: the list is emptied
/// and the current path cleared, while `isGit` stays for the sidebar guide.
pub fn worktrees_top_level_view(
    is_top_level: bool,
    current_worktree_path: Option<&str>,
) -> (Option<String>, bool) {
    if is_top_level && current_worktree_path.is_some() {
        (current_worktree_path.map(|value| value.to_string()), true)
    } else {
        (None, false)
    }
}

/// A folder that does not exist but is allowed by name gets the typed
/// missing-cwd refusal, not a 403 from the existing-path check.
pub fn worktrees_missing_folder(cwd_exists: bool, cwd_allowed_by_name: bool) -> bool {
    !cwd_exists && cwd_allowed_by_name
}

/// The DELETE guard.
pub fn worktrees_delete_guard(
    has_cwd: bool,
    has_path: bool,
    cwd_allowed: bool,
    is_root: bool,
) -> &'static str {
    if !has_cwd {
        return "cwd-required";
    }
    if !has_path {
        return "path-required";
    }
    if !cwd_allowed {
        return "access-denied";
    }
    if !is_root {
        return "root-required";
    }
    "ok"
}

/// `WorktreeBranchInUseError`: the code depends on whether the branch's
/// worktree folder disappeared.
pub fn worktree_branch_code(missing: bool) -> &'static str {
    if missing {
        WORKTREES_BRANCH_MISSING
    } else {
        WORKTREES_BRANCH_IN_USE
    }
}

/// The DELETE status: git's "use --force" refusal is the 409 the UI confirms;
/// every other failure is 400.
pub fn worktree_removal_status(dirty: bool) -> u16 {
    if dirty {
        WORKTREES_CONFLICT
    } else {
        WORKTREES_BAD_REQUEST
    }
}

/// The directory-missing message.
pub fn worktree_directory_missing(cwd: &str) -> String {
    format!("{WORKTREES_DIR_MISSING_PREFIX}{cwd}")
}

/// `{ success: true }`.
pub fn worktrees_success_body() -> Vec<(String, bool)> {
    vec![("success".to_string(), true)]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
}

pub fn worktrees_post_guard(has_cwd:bool,has_branch:bool,cwd_allowed:bool,cwd_exists:bool,is_root:bool)->&'static str{
    if !has_cwd {return "cwd-required";}
    if !has_branch {return "branch-required";}
    if !cwd_allowed {return "access-denied";}
    if !cwd_exists {return "cwd-missing";}
    if !is_root {return "root-required";}
    "ok"
}
#[cfg(test)]
mod api_worktrees_extra_tests {
    use super::*;
    #[test]
    fn guard_rules_match_source() {
        assert_eq!(worktrees_post_guard(true,false,true,true,true),"branch-required");
        assert_eq!(worktrees_post_guard(true,true,true,true,false),"root-required");
        assert_eq!(worktrees_post_guard(true,true,true,true,true),"ok");
        assert_eq!(worktrees_delete_guard(true,false,true,true), "path-required");
        assert_eq!(worktrees_delete_guard(true,true,false,true), "access-denied");
        assert_eq!(worktrees_delete_guard(true,true,true,false), "root-required");
        assert_eq!(worktrees_delete_guard(true,true,true,true), "ok");
        assert!(worktrees_missing_folder(false, true));
        assert!(!worktrees_missing_folder(true, true));
        assert_eq!(worktrees_top_level_view(true, Some("/w")), (Some("/w".to_string()), true));
        assert_eq!(worktrees_top_level_view(false, Some("/w")), (None, false));
        assert_eq!(worktrees_top_level_view(true, None), (None, false));
        assert_eq!(worktree_branch_code(false), "branch_in_use");
        assert_eq!(worktree_branch_code(true), "branch_worktree_missing");
        assert_eq!(worktree_removal_status(true), 409);
        assert_eq!(worktree_removal_status(false), 400);
        assert_eq!(worktree_directory_missing("/gone"), "Directory does not exist: /gone");
        assert_eq!(worktrees_success_body(), vec![("success".to_string(), true)]);
        assert_eq!(WORKTREES_ROOT_REQUIRED, "Worktrees can only be managed from a repository or worktree root");
    }
}
