//! Translated from pi-web app/api/file-index/route.ts (route core).
//!
//! GET /api/file-index?cwd=/abs/path[&q=query]
//! Without q: { files: string[] (relative to cwd, capped at
//! MAX_FILES), truncated: boolean } — the client-side index
//! for local filtering. With q: { matches: { path, isDir }[] }
//! — ranked against the FULL listing so repos larger than
//! MAX_FILES still find deep files (cap applied after
//! matching, like the TUI passing the query to fd).
//! Guarded by the same allow-list as /api/files.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/file-index/route.ts";

/// Cap on the plain (no-query) response used as the
/// client-side index.
pub const MAX_FILES: usize = 5_000;
/// Hard caps on the full in-memory listing that ?q=
/// searches against.
pub const GIT_HARD_CAP: usize = 200_000;
pub const WALK_HARD_CAP: usize = 50_000;
/// `const MAX_WALK_DEPTH = 8` — BFS depth limit.
pub const MAX_WALK_DEPTH: usize = 8;
/// `const MAX_QUERY_LENGTH = 500` — `q` is sliced to this.
pub const MAX_QUERY_LENGTH: usize = 500;
/// `const CACHE_TTL_MS = 10_000` — per-cwd listing cache.
pub const CACHE_TTL_MS: u64 = 10_000;
/// `const CACHE_MAX_ENTRIES = 20` — the cache clears
/// itself when it grows past this.
pub const CACHE_MAX_ENTRIES: usize = 20;

/// `git -C <cwd> ls-files --cached --others
/// --exclude-standard -z` with a 10s timeout and a
/// 64MB buffer.
pub const GIT_TIMEOUT_MS: u64 = 10_000;
pub const GIT_MAX_BUFFER_BYTES: usize = 64 * 1024 * 1024;
pub const GIT_LS_FILES_ARGS: [&str; 5] = [
    "ls-files",
    "--cached",
    "--others",
    "--exclude-standard",
    "-z",
];

/// The 400/403/404/500 error bodies, in source order.
pub const FILE_INDEX_CWD_REQUIRED: &str = "cwd must be an absolute path";
pub const FILE_INDEX_ACCESS_DENIED: &str = "Access denied";
pub const FILE_INDEX_NOT_FOUND: &str = "Directory not found";
pub const FILE_INDEX_NOT_DIRECTORY: &str = "Not a directory";

/// Query-parameter names the route reads.
pub const FILE_INDEX_QUERY_PARAMS: [&str; 2] = ["cwd", "q"];

/// The listing: full files up to the hard cap (not the
/// client cap), plus whether even the hard cap was
/// exceeded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FileListing {
    pub files: Vec<String>,
    pub hard_truncated: bool,
}

/// A cache entry: the listing and, derived lazily on the
/// first ?q= search against it, its entries.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CacheEntry {
    pub listing: FileListing,
    pub entries: Option<Vec<String>>,
    pub expires_at: u64,
}

/// `!cwd || (!cwd.startsWith("/") && !isWindowsAbsolutePath(cwd))`
/// — TODO(untranslated): `isWindowsAbsolutePath` from
/// lib/paths.ts (another line's file).
pub fn cwd_rejected(cwd: &str, windows_absolute: bool) -> bool {
    cwd.is_empty() || (!cwd.starts_with('/') && !windows_absolute)
}

/// `query.slice(0, MAX_QUERY_LENGTH)` — a long query is
/// cut, not refused.
pub fn trimmed_query(query: Option<&str>) -> String {
    let query = query.unwrap_or_default();
    query.chars().take(MAX_QUERY_LENGTH).collect()
}

/// A git listing's dedup + cap: `--cached` lists a path
/// once per index stage, so a file in a merge conflict
/// would show two or three times.
pub fn git_listing(paths: Vec<String>) -> FileListing {
    let mut seen: Vec<String> = Vec::new();
    for path in paths {
        if !seen.contains(&path) {
            seen.push(path);
        }
    }
    if seen.len() > GIT_HARD_CAP {
        FileListing {
            files: seen.into_iter().take(GIT_HARD_CAP).collect(),
            hard_truncated: true,
        }
    } else {
        FileListing { files: seen, hard_truncated: false }
    }
}

/// Whether a walk hit its hard cap: the BFS returns
/// `{ files, hardTruncated: true }` as soon as a file
/// cannot be added.
pub fn walk_truncated(count: usize) -> bool {
    count >= WALK_HARD_CAP
}

/// Whether a child directory still fits under
/// `MAX_WALK_DEPTH`: `depth + 1 <= MAX_WALK_DEPTH`.
pub fn walk_descends(depth: usize) -> bool {
    depth + 1 <= MAX_WALK_DEPTH
}

/// `listWithGit` failing means "not a git repo (or git
/// unavailable)" — the caller falls back to the walk.
pub fn git_failed(use_git: bool) -> bool {
    !use_git
}

/// The cache decision: reuse an entry only when it has
/// not expired; `expiresAt <= now` is stale.
pub fn cache_fresh(expires_at: u64, now: u64) -> bool {
    expires_at > now
}

/// The cache's self-prune: expired entries are dropped,
/// and a full cache is cleared wholesale
/// (`cache.size >= CACHE_MAX_ENTRIES → cache.clear()`).
pub fn cache_cleared(size: usize) -> bool {
    size >= CACHE_MAX_ENTRIES
}

/// The GET decision tree, in source order:
/// CwdRejected (400), AccessDenied (403),
/// DirectoryNotFound (404), NotDirectory (400),
/// AccessDeniedAgain (403, the existing-path check),
/// Queried (matches), Listed (files).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileIndexDecision {
    CwdRejected,
    AccessDenied,
    DirectoryNotFound,
    NotDirectory,
    AccessDeniedAgain,
    Queried,
    Listed,
}

pub fn file_index_decision(
    cwd_rejected: bool,
    allowed_by_root: bool,
    stat_found: bool,
    is_directory: bool,
    existing_allowed: bool,
    query_present: bool,
) -> FileIndexDecision {
    if cwd_rejected {
        return FileIndexDecision::CwdRejected;
    }
    if !allowed_by_root {
        return FileIndexDecision::AccessDenied;
    }
    if !stat_found {
        return FileIndexDecision::DirectoryNotFound;
    }
    if !is_directory {
        return FileIndexDecision::NotDirectory;
    }
    if !existing_allowed {
        return FileIndexDecision::AccessDeniedAgain;
    }
    if query_present {
        return FileIndexDecision::Queried;
    }
    FileIndexDecision::Listed
}

/// The no-query answer: `{ files, truncated }`, where
/// `truncated` is the hard truncation or the client cap.
pub fn listed_files(files: Vec<String>) -> (Vec<String>, bool) {
    let hard_truncated = files.len() > MAX_FILES;
    (
        files.into_iter().take(MAX_FILES).collect(),
        hard_truncated,
    )
}

/// The catch branch: `{ error: String(error) }` with
/// status 500.
pub const FILE_INDEX_ERROR_STATUS: u16 = 500;

// TODO(untranslated): `execFile` (child_process),
// `fs.readdirSync`/`fs.statSync`, the per-cwd
// `__piFileIndexCache` on globalThis, and
// NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn git_listing_dedups_and_caps() {
        let listing = git_listing(vec!["a".into(), "a".into(), "b".into()]);
        assert_eq!(listing.files, vec!["a", "b"]);
        assert!(!listing.hard_truncated);
        let big: Vec<String> = (0..GIT_HARD_CAP + 1).map(|i| i.to_string()).collect();
        let listing = git_listing(big);
        assert_eq!(listing.files.len(), GIT_HARD_CAP);
        assert!(listing.hard_truncated);
    }
    #[test]
    fn walk_rules() {
        assert!(!walk_truncated(0));
        assert!(walk_truncated(WALK_HARD_CAP));
        assert!(walk_descends(0));
        assert!(walk_descends(MAX_WALK_DEPTH - 1));
        assert!(!walk_descends(MAX_WALK_DEPTH));
    }
    #[test]
    fn cache_rules() {
        assert!(cache_fresh(11, 10));
        assert!(!cache_fresh(10, 10));
        assert!(!cache_fresh(9, 10));
        assert!(!cache_cleared(19));
        assert!(cache_cleared(20));
    }
    #[test]
    fn decision_in_source_order() {
        assert_eq!(file_index_decision(true, true, true, true, true, false), FileIndexDecision::CwdRejected);
        assert_eq!(file_index_decision(false, false, true, true, true, false), FileIndexDecision::AccessDenied);
        assert_eq!(file_index_decision(false, true, false, true, true, false), FileIndexDecision::DirectoryNotFound);
        assert_eq!(file_index_decision(false, true, true, false, true, false), FileIndexDecision::NotDirectory);
        assert_eq!(file_index_decision(false, true, true, true, false, false), FileIndexDecision::AccessDeniedAgain);
        assert_eq!(file_index_decision(false, true, true, true, true, true), FileIndexDecision::Queried);
        assert_eq!(file_index_decision(false, true, true, true, true, false), FileIndexDecision::Listed);
    }
    #[test]
    fn constants_and_answers() {
        assert_eq!(MAX_FILES, 5_000);
        assert_eq!(GIT_HARD_CAP, 200_000);
        assert_eq!(WALK_HARD_CAP, 50_000);
        assert_eq!(MAX_WALK_DEPTH, 8);
        assert_eq!(MAX_QUERY_LENGTH, 500);
        assert_eq!(CACHE_TTL_MS, 10_000);
        assert_eq!(CACHE_MAX_ENTRIES, 20);
        assert_eq!(trimmed_query(Some(&"x".repeat(600))).chars().count(), 500);
        assert_eq!(trimmed_query(None), "");
        assert!(cwd_rejected("", false));
        assert!(cwd_rejected("rel", false));
        assert!(!cwd_rejected("/abs", false));
        assert!(!cwd_rejected("C:\\x", true));
        let (files, truncated) = listed_files(vec!["a".to_string(); MAX_FILES + 1]);
        assert_eq!(files.len(), MAX_FILES);
        assert!(truncated);
    }
}
