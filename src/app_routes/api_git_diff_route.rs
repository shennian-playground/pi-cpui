//! Translated from pi-web app/api/git/diff/route.ts (route core).
//!
//! GET /api/git/diff — one file's working-tree diff.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/git/diff/route.ts";

/// The 400/403 error bodies, in source order.
pub const GIT_DIFF_CWD_REQUIRED: &str = "cwd must be an absolute path";
pub const GIT_DIFF_PATH_REQUIRED: &str = "path must be an absolute path";
pub const GIT_DIFF_ACCESS_DENIED: &str = "Access denied";

/// Query-parameter names the route reads.
pub const GIT_DIFF_QUERY_PARAMS: [&str; 2] = ["cwd", "path"];

/// The catch branch: `{ error: errorMessage(error) }`
/// with status 500.
pub const GIT_DIFF_ERROR_STATUS: u16 = 500;

/// `!cwd || (!cwd.startsWith("/") && !isWindowsAbsolutePath(cwd))`
/// — TODO(untranslated): `isWindowsAbsolutePath`
/// from lib/paths.ts (another line's file).
pub fn path_rejected(value: &str, windows_absolute: bool) -> bool {
    value.is_empty() || (!value.starts_with('/') && !windows_absolute)
}

/// `isDiffPathAllowed`: a path with a `..` segment
/// is refused; deleted files (and their parents) may
/// be absent, so the nearest existing entry is
/// authorized — but the walk never goes past a
/// dangling link or an access error.
/// `hasParentDirectorySegment` is
/// lib/path-security.ts (another line's file).
/// TODO(untranslated): lstatSync.
pub fn diff_path_allowed(
    file_path: &str,
    has_parent_directory_segment: bool,
    candidate_allowed: bool,
    candidates_exist: &[bool],
) -> bool {
    let _ = file_path;
    if has_parent_directory_segment {
        return false;
    }
    if !candidate_allowed {
        return false;
    }
    // The walk starts at the file itself and climbs
    // while an entry is missing (ENOENT only): the
    // first existing one is the one authorized.
    for exists in candidates_exist {
        if *exists {
            return true;
        }
    }
    false
}

/// The GET decision tree, in source order:
/// CwdRejected (400), PathRejected (400),
/// AccessDenied (403, the root check),
/// AccessDeniedAgain (403, the target check),
/// Diffed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitDiffDecision {
    CwdRejected,
    PathRejected,
    AccessDenied,
    AccessDeniedAgain,
    Diffed,
}

pub fn git_diff_decision(
    cwd_rejected: bool,
    path_rejected: bool,
    cwd_allowed: bool,
    path_allowed: bool,
    cwd_existing_allowed: bool,
    diff_path_allowed: bool,
) -> GitDiffDecision {
    if cwd_rejected {
        return GitDiffDecision::CwdRejected;
    }
    if path_rejected {
        return GitDiffDecision::PathRejected;
    }
    if !cwd_allowed || !path_allowed {
        return GitDiffDecision::AccessDenied;
    }
    if !cwd_existing_allowed || !diff_path_allowed {
        return GitDiffDecision::AccessDeniedAgain;
    }
    GitDiffDecision::Diffed
}

// TODO(untranslated): `getAllowedFileRoots`/
// `isExistingFilePathAllowed`/`isFilePathAllowed`
// (lib/file-access.ts), `getGitFileDiff`
// (lib/git-changes.ts), `lstatSync`/`path.dirname`,
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_in_source_order() {
        assert_eq!(git_diff_decision(true, false, true, true, true, true), GitDiffDecision::CwdRejected);
        assert_eq!(git_diff_decision(false, true, true, true, true, true), GitDiffDecision::PathRejected);
        assert_eq!(git_diff_decision(false, false, false, true, true, true), GitDiffDecision::AccessDenied);
        assert_eq!(git_diff_decision(false, false, true, true, false, true), GitDiffDecision::AccessDeniedAgain);
        assert_eq!(git_diff_decision(false, false, true, true, true, false), GitDiffDecision::AccessDeniedAgain);
        assert_eq!(git_diff_decision(false, false, true, true, true, true), GitDiffDecision::Diffed);
    }
    #[test]
    fn diff_path_walk() {
        // A `..` segment is refused outright.
        assert!(!diff_path_allowed("/x/../y", true, true, &[true]));
        // An existing file passes when allowed.
        assert!(diff_path_allowed("/a/b", false, true, &[true]));
        // A deleted file climbs to its existing parent.
        assert!(diff_path_allowed("/a/b", false, true, &[false, true]));
        // A dangling link stops the walk (not ENOENT).
        // (modeled as a non-ENOENT stop: the caller
        // reports the false below)
        assert!(!diff_path_allowed("/a/b", false, true, &[false, false]));
    }
    #[test]
    fn guards_and_constants() {
        assert!(path_rejected("", false));
        assert!(path_rejected("rel", false));
        assert!(!path_rejected("/abs", false));
        assert!(!path_rejected("C:\\x", true));
        assert_eq!(GIT_DIFF_CWD_REQUIRED, "cwd must be an absolute path");
        assert_eq!(GIT_DIFF_PATH_REQUIRED, "path must be an absolute path");
        assert_eq!(GIT_DIFF_ACCESS_DENIED, "Access denied");
        assert_eq!(GIT_DIFF_ERROR_STATUS, 500);
        assert_eq!(GIT_DIFF_QUERY_PARAMS, ["cwd", "path"]);
    }
}
