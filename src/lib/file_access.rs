//! Translated from pi-web lib/file-access.ts.
//!
//! The allowed-roots set is cached for a short TTL: without it every file
//! list/read request re-scans every pi session on disk just to check access.
//! 5 s is short enough that newly-created cwds appear promptly.

use std::collections::{HashSet, VecDeque};
use std::sync::{Mutex, OnceLock};

pub use crate::lib::allowed_roots::{allow_file_root, normalize_slashes};

pub const ALLOWED_ROOTS_TTL_MS: i64 = 5_000;

/// `listAllSessions()`'s fields this module reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionRoots {
    pub cwd: Option<String>,
    pub project_root: Option<String>,
}

#[derive(Default)]
struct RootsCache {
    roots: HashSet<String>,
    expires_at: i64,
}

fn cache() -> &'static Mutex<Option<RootsCache>> {
    static CACHE: OnceLock<Mutex<Option<RootsCache>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(None))
}

/// The pure computation of `getAllowedFileRoots` after listing sessions.
pub fn collect_allowed_file_roots(sessions: &[SessionRoots], additional_roots: &HashSet<String>) -> HashSet<String> {
    let mut roots = HashSet::new();
    for session in sessions {
        if let Some(cwd) = &session.cwd {
            if !cwd.is_empty() {
                roots.insert(normalize_slashes(cwd));
            }
        }
        // The project root (main repo shared by all worktrees) is browsable too.
        if let Some(project_root) = &session.project_root {
            if !project_root.is_empty() {
                roots.insert(normalize_slashes(project_root));
            }
        }
    }
    for root in additional_roots {
        roots.insert(root.clone());
    }
    roots
}

/// `getAllowedFileRoots(now, sessions, additionalRoots)` with the 5 s cache.
pub fn get_allowed_file_roots(
    now: i64,
    sessions: impl FnOnce() -> Vec<SessionRoots>,
    additional_roots: &HashSet<String>,
) -> HashSet<String> {
    let mut guard = cache().lock().expect("allowed roots cache poisoned");
    if let Some(cached) = guard.as_ref() {
        if cached.expires_at >= now {
            return cached.roots.clone();
        }
    }
    let roots = collect_allowed_file_roots(&sessions(), additional_roots);
    *guard = Some(RootsCache { roots: roots.clone(), expires_at: now + ALLOWED_ROOTS_TTL_MS });
    roots
}

/// Clear the process-wide roots cache (tests and a manual refresh).
pub fn clear_allowed_roots_cache() {
    *cache().lock().expect("allowed roots cache poisoned") = None;
}

fn roots_as_slices(roots: &HashSet<String>) -> Vec<&str> {
    roots.iter().map(String::as_str).collect()
}

/// `isFilePathAllowed`: lexical containment, without touching the filesystem.
pub fn is_file_path_allowed(target: &str, allowed_roots: &HashSet<String>) -> bool {
    let roots = roots_as_slices(allowed_roots);
    crate::lib::path_security::is_path_within_roots(target, &roots)
}

/// `isExistingFilePathAllowed`: resolve symbolic links, then check containment.
pub fn is_existing_file_path_allowed(target: &str, allowed_roots: &HashSet<String>) -> bool {
    let Ok(real) = std::fs::canonicalize(target) else {
        return false;
    };
    is_file_path_allowed(&real.to_string_lossy(), allowed_roots)
}

/// The refusal for a request's project folder: 400 without one, 403 when it is
/// outside the allowed folders; None when allowed.
pub fn cwd_access_refusal(cwd: Option<&str>, is_allowed: bool) -> Option<(u16, &'static str)> {
    if cwd.map(str::is_empty).unwrap_or(true) {
        return Some((400, "cwd required"));
    }
    if !is_allowed {
        return Some((403, "Access denied"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(values: &[&str]) -> HashSet<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn collect_normalizes_and_deduplicates() {
        let sessions = vec![
            SessionRoots { cwd: Some("C:\\Work".into()), project_root: Some("C:\\Repo".into()) },
            SessionRoots { cwd: Some("C:/Work".into()), project_root: None },
            SessionRoots { cwd: Some(String::new()), project_root: Some(String::new()) },
        ];
        let collected = collect_allowed_file_roots(&sessions, &roots(&["/extra"]));
        assert_eq!(collected.len(), 3);
        assert!(collected.contains("C:/Work"));
        assert!(collected.contains("C:/Repo"));
        assert!(collected.contains("/extra"));
    }

    #[test]
    fn cache_serves_within_the_ttl_and_rescans_after() {
        clear_allowed_roots_cache();
        let first = get_allowed_file_roots(1_000, || vec![SessionRoots { cwd: Some("/a".into()), project_root: None }], &roots(&[]));
        assert!(first.contains("/a"));
        // Inside the TTL the source is not called again.
        let cached = get_allowed_file_roots(1_000 + ALLOWED_ROOTS_TTL_MS, || panic!("must be cached"), &roots(&[]));
        assert!(cached.contains("/a"));
        // Exactly the expiry is stale (`expiresAt > now`).
        let refreshed = get_allowed_file_roots(1_000 + ALLOWED_ROOTS_TTL_MS + 1, || {
            vec![SessionRoots { cwd: Some("/b".into()), project_root: None }]
        }, &roots(&[]));
        assert!(!refreshed.contains("/a"));
        assert!(refreshed.contains("/b"));
        clear_allowed_roots_cache();
    }

    #[test]
    fn lexical_containment_requires_a_whole_folder() {
        let allowed = roots(&["/repo", "C:/Work"]);
        assert!(is_file_path_allowed("/repo/src/a.rs", &allowed));
        assert!(is_file_path_allowed("/repo", &allowed));
        assert!(!is_file_path_allowed("/repo-other/a", &allowed));
        assert!(is_file_path_allowed("C:\\work\\src", &allowed));
        assert!(!is_file_path_allowed("/tmp/x", &allowed));
    }

    #[test]
    fn existing_paths_resolve_symlinks() {
        let dir = std::env::temp_dir().join(format!("pi-cpui-access-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root")).unwrap();
        std::fs::create_dir_all(dir.join("outside")).unwrap();
        let root = std::fs::canonicalize(dir.join("root")).unwrap();
        let root_text = root.to_string_lossy().into_owned();
        let allowed = roots(&[root_text.as_str()]);
        let inside = std::fs::canonicalize(dir.join("root")).unwrap().join("file");
        std::fs::write(&inside, "x").unwrap();
        assert!(is_existing_file_path_allowed(&inside.to_string_lossy(), &allowed));
        let link = dir.join("escape");
        std::os::unix::fs::symlink(dir.join("outside"), &link).unwrap();
        assert!(!is_existing_file_path_allowed(&link.to_string_lossy(), &allowed));
        assert!(!is_existing_file_path_allowed("/definitely/missing", &allowed));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cwd_refusal_matches_statuses() {
        assert_eq!(cwd_access_refusal(None, false), Some((400, "cwd required")));
        assert_eq!(cwd_access_refusal(Some(""), false), Some((400, "cwd required")));
        assert_eq!(cwd_access_refusal(Some("/x"), false), Some((403, "Access denied")));
        assert_eq!(cwd_access_refusal(Some("/x"), true), None);
    }
}
