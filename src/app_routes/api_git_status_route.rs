//! Translated from pi-web app/api/git/status/route.ts (route core).
//!
//! GET /api/git/status — the working tree's change list.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/git/status/route.ts";

/// The 400/403/404 error bodies, in source order.
pub const GIT_STATUS_CWD_REQUIRED: &str = "cwd must be an absolute path";
pub const GIT_STATUS_ACCESS_DENIED: &str = "Access denied";
pub const GIT_STATUS_NOT_FOUND: &str = "Directory not found";
pub const GIT_STATUS_NOT_DIRECTORY: &str = "Not a directory";

/// Query-parameter names the route reads.
pub const GIT_STATUS_QUERY_PARAMS: [&str; 1] = ["cwd"];

/// The catch branch: `{ error: errorMessage(error) }` with
/// status 500.
pub const GIT_STATUS_ERROR_STATUS: u16 = 500;

/// `!cwd || (!cwd.startsWith("/") && !isWindowsAbsolutePath(cwd))`
/// — TODO(untranslated): `isWindowsAbsolutePath` from
/// lib/paths.ts (another line's file).
pub fn cwd_rejected(cwd: &str, windows_absolute: bool) -> bool {
    cwd.is_empty() || (!cwd.starts_with('/') && !windows_absolute)
}

/// The GET decision tree, in source order:
/// CwdRejected (400), AccessDenied (403),
/// DirectoryNotFound (404), NotDirectory (400),
/// AccessDeniedAgain (403, the existing-path
/// check), Scanned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitStatusDecision {
    CwdRejected,
    AccessDenied,
    DirectoryNotFound,
    NotDirectory,
    AccessDeniedAgain,
    Scanned,
}

pub fn git_status_decision(
    cwd_rejected: bool,
    allowed_by_root: bool,
    stat_found: bool,
    is_directory: bool,
    existing_allowed: bool,
) -> GitStatusDecision {
    if cwd_rejected {
        return GitStatusDecision::CwdRejected;
    }
    if !allowed_by_root {
        return GitStatusDecision::AccessDenied;
    }
    if !stat_found {
        return GitStatusDecision::DirectoryNotFound;
    }
    if !is_directory {
        return GitStatusDecision::NotDirectory;
    }
    if !existing_allowed {
        return GitStatusDecision::AccessDeniedAgain;
    }
    GitStatusDecision::Scanned
}

/// A closed request (a newer refresh replaced it)
/// stops its scan — `request.signal`.
/// TODO(untranslated): the AbortSignal itself.
pub fn scan_cancelled(aborted: bool) -> bool {
    aborted
}

// TODO(untranslated): `getAllowedFileRoots`/
// `isExistingFilePathAllowed`/`isFilePathAllowed`
// (lib/file-access.ts), `getGitStatus`
// (lib/git-changes.ts), `fs.statSync`, and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_in_source_order() {
        assert_eq!(git_status_decision(true, true, true, true, true), GitStatusDecision::CwdRejected);
        assert_eq!(git_status_decision(false, false, true, true, true), GitStatusDecision::AccessDenied);
        assert_eq!(git_status_decision(false, true, false, true, true), GitStatusDecision::DirectoryNotFound);
        assert_eq!(git_status_decision(false, true, true, false, true), GitStatusDecision::NotDirectory);
        assert_eq!(git_status_decision(false, true, true, true, false), GitStatusDecision::AccessDeniedAgain);
        assert_eq!(git_status_decision(false, true, true, true, true), GitStatusDecision::Scanned);
    }
    #[test]
    fn guards_and_constants() {
        assert!(cwd_rejected("", false));
        assert!(cwd_rejected("rel", false));
        assert!(!cwd_rejected("/abs", false));
        assert!(!cwd_rejected("C:\\x", true));
        assert!(scan_cancelled(true));
        assert!(!scan_cancelled(false));
        assert_eq!(GIT_STATUS_CWD_REQUIRED, "cwd must be an absolute path");
        assert_eq!(GIT_STATUS_ACCESS_DENIED, "Access denied");
        assert_eq!(GIT_STATUS_NOT_FOUND, "Directory not found");
        assert_eq!(GIT_STATUS_NOT_DIRECTORY, "Not a directory");
        assert_eq!(GIT_STATUS_ERROR_STATUS, 500);
        assert_eq!(GIT_STATUS_QUERY_PARAMS, ["cwd"]);
    }
}
