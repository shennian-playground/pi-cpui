//! Translated from pi-web app/api/file-index/browse/route.ts (route core).
//!
//! GET /api/file-index/browse?cwd=/abs/path&path=../other/src
//! The project index holds only the cwd's files; this lists one
//! directory outside it, for the @ menu: file and folder names
//! under the typed prefix, capped at PATH_LISTING_LIMIT
//! (`truncated`). Reading one still goes through /api/files
//! and its allow-list. Like the cwd picker's /api/cwd/browse it
//! lists any readable directory, with no allow-list — the user
//! names the path, the menu never wanders on its own — and,
//! unlike it, names files too.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/file-index/browse/route.ts";

/// `const MAX_PATH_LENGTH = 500` — a path longer than this is
/// refused rather than cut: a cut path lists another directory
/// than typed.
pub const MAX_PATH_LENGTH: usize = 500;

/// `const UNLISTABLE_CODE` — codes that mean "no entries", not
/// an error: a mid-typing prefix names no directory yet.
pub const UNLISTABLE_CODES: [&str; 6] = [
    "ENOENT",
    "ENOTDIR",
    "EACCES",
    "EPERM",
    "ELOOP",
    "ENAMETOOLONG",
];

/// The 400 errors, in source order.
pub const BROWSE_CWD_REQUIRED: &str = "cwd must be an absolute path";
pub const BROWSE_PATH_REQUIRED: &str = "path is required";
pub const BROWSE_PATH_TOO_LONG: &str = "path is too long";

/// Query-parameter names the route reads.
pub const BROWSE_QUERY_PARAMS: [&str; 2] = ["cwd", "path"];

/// The empty-listing body answered for an unlistable code:
/// `{ entries: [], truncated: false }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyListing {
    pub entries: Vec<String>,
    pub truncated: bool,
}

pub fn empty_listing() -> EmptyListing {
    EmptyListing { entries: Vec::new(), truncated: false }
}

/// The GET decision tree, in source order:
/// CwdNotAbsolute (400 `cwd must be an absolute path`),
/// PathMissing (400 `path is required`),
/// PathTooLong (400 `path is too long`),
/// Unlistable (empty listing), Listed (`listAtPath`'s
/// answer), Internal (500).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileIndexBrowseDecision {
    CwdNotAbsolute,
    PathMissing,
    PathTooLong,
    Unlistable,
    Listed,
    Internal,
}

pub fn file_index_browse_decision(
    _cwd: &str,
    cwd_absolute: bool,
    path_present: bool,
    path_too_long: bool,
    code: Option<&str>,
) -> FileIndexBrowseDecision {
    if !cwd_absolute {
        return FileIndexBrowseDecision::CwdNotAbsolute;
    }
    if !path_present {
        return FileIndexBrowseDecision::PathMissing;
    }
    if path_too_long {
        return FileIndexBrowseDecision::PathTooLong;
    }
    match code {
        Some(code) if UNLISTABLE_CODES.contains(&code) => FileIndexBrowseDecision::Unlistable,
        Some(_) => FileIndexBrowseDecision::Internal,
        None => FileIndexBrowseDecision::Listed,
    }
}

/// `raw.length > MAX_PATH_LENGTH` — refused rather than cut.
pub fn path_too_long(raw: &str) -> bool {
    raw.chars().count() > MAX_PATH_LENGTH
}

/// `cwd.startsWith("/") || isWindowsAbsolutePath(cwd)` —
/// TODO(untranslated): `isWindowsAbsolutePath` from
/// lib/paths.ts (another line's file).
pub fn cwd_is_absolute(cwd: &str, windows_absolute: bool) -> bool {
    cwd.starts_with('/') || windows_absolute
}

/// The catch branch: `{ error: String(error) }` with
/// status 500.
pub const BROWSE_ERROR_STATUS: u16 = 500;

// TODO(untranslated): `listAtPath` (lib/path-listing.ts) and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn decision_in_source_order() {
        assert_eq!(file_index_browse_decision("rel", false, true, false, None), FileIndexBrowseDecision::CwdNotAbsolute);
        assert_eq!(file_index_browse_decision("/x", true, false, false, None), FileIndexBrowseDecision::PathMissing);
        assert_eq!(file_index_browse_decision("/x", true, true, true, None), FileIndexBrowseDecision::PathTooLong);
        assert_eq!(file_index_browse_decision("/x", true, true, false, Some("ENOENT")), FileIndexBrowseDecision::Unlistable);
        assert_eq!(file_index_browse_decision("/x", true, true, false, Some("EIO")), FileIndexBrowseDecision::Internal);
        assert_eq!(file_index_browse_decision("/x", true, true, false, None), FileIndexBrowseDecision::Listed);
    }
    #[test]
    fn length_and_absolute() {
        assert!(!path_too_long(&"x".repeat(500)));
        assert!(path_too_long(&"x".repeat(501)));
        assert!(cwd_is_absolute("/abs", false));
        assert!(cwd_is_absolute("C:\\x", true));
        assert!(!cwd_is_absolute("rel", false));
        assert_eq!(MAX_PATH_LENGTH, 500);
    }
    #[test]
    fn empty_listing_shape() {
        let listing = empty_listing();
        assert!(listing.entries.is_empty() && !listing.truncated);
        assert_eq!(UNLISTABLE_CODES.len(), 6);
        assert_eq!(BROWSE_ERROR_STATUS, 500);
        assert_eq!(BROWSE_QUERY_PARAMS, ["cwd", "path"]);
    }
}
