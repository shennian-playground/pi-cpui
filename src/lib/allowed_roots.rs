//! Translated from pi-web lib/allowed-roots.ts.
//!
//! The TypeScript module stores two things on `globalThis` so Next.js hot
//! reloads keep them: the extra roots set and an optional roots cache object.
//! Rust has no hot-reload, so the equivalent is process-wide state behind a
//! mutex. The set semantics (slash-normalized keys, empty strings ignored on
//! insert) are preserved exactly.

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

/// The cache key used by the TypeScript module's `Symbol.for(...)`. Kept for
/// parity/documentation; Rust state does not need a global symbol.
pub const ALLOWED_ROOTS_CACHE_SYMBOL: &str = "__piAllowedRootsCache";
pub const ADDITIONAL_ALLOWED_ROOTS_SYMBOL: &str = "__piAdditionalAllowedRoots";

/// `toSlashPath` from lib/paths.ts: replace every backslash with a slash.
/// Allowed roots are internal bookkeeping keys that are never displayed, so
/// they are stored slash-normalized for consistent Set membership.
pub fn normalize_slashes(file_path: &str) -> String {
    file_path.replace('\\', "/")
}

/// Process-wide state mirroring the two `globalThis` slots in the source.
#[derive(Debug, Default)]
pub struct AllowedRootsState {
    roots: HashSet<String>,
    /// Mirrors `globalThis.__piAllowedRootsCache`; `None` when the cache has
    /// not been created. Only its `roots` set is observable here.
    cache_roots: Option<HashSet<String>>,
}

impl AllowedRootsState {
    pub fn new() -> Self {
        Self::default()
    }

    /// `getAdditionalAllowedRoots()`: lazily create and return the set.
    pub fn get_additional_allowed_roots(&mut self) -> &mut HashSet<String> {
        &mut self.roots
    }

    /// Read-only view used by callers that only need the current roots.
    pub fn additional_allowed_roots(&self) -> &HashSet<String> {
        &self.roots
    }

    /// Install/replace the roots cache, mirroring a caller that created
    /// `globalThis.__piAllowedRootsCache`. Returns the cache roots set.
    pub fn get_allowed_roots_cache_roots(&mut self) -> &mut HashSet<String> {
        self.cache_roots.get_or_insert_with(HashSet::new)
    }

    pub fn allowed_roots_cache_roots(&self) -> Option<&HashSet<String>> {
        self.cache_roots.as_ref()
    }

    /// `allowFileRoot(root)`: empty roots are ignored; otherwise the
    /// slash-normalized root is added to the extra roots and, if a cache
    /// exists, to the cache's roots as well.
    pub fn allow_file_root(&mut self, root: &str) {
        if root.is_empty() {
            return;
        }
        let normalized_root = normalize_slashes(root);
        self.roots.insert(normalized_root.clone());
        if let Some(cache) = self.cache_roots.as_mut() {
            cache.insert(normalized_root);
        }
    }
}

fn global_state() -> &'static Mutex<AllowedRootsState> {
    static STATE: OnceLock<Mutex<AllowedRootsState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(AllowedRootsState::new()))
}

/// Global `getAdditionalAllowedRoots()`: returns a snapshot of the extra roots.
pub fn get_additional_allowed_roots() -> HashSet<String> {
    global_state()
        .lock()
        .expect("allowed roots state poisoned")
        .additional_allowed_roots()
        .clone()
}

/// Global `allowFileRoot()`.
pub fn allow_file_root(root: &str) {
    global_state()
        .lock()
        .expect("allowed roots state poisoned")
        .allow_file_root(root);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_slashes_matches_to_slash_path() {
        assert_eq!(normalize_slashes("C:\\repo\\sub"), "C:/repo/sub");
        assert_eq!(normalize_slashes("/already/slashed"), "/already/slashed");
        assert_eq!(normalize_slashes(""), "");
        assert_eq!(normalize_slashes("\\\\host\\share"), "//host/share");
    }

    #[test]
    fn allow_file_root_ignores_empty_root() {
        let mut state = AllowedRootsState::new();
        state.allow_file_root("");
        assert!(state.additional_allowed_roots().is_empty());
    }

    #[test]
    fn allow_file_root_normalizes_and_deduplicates() {
        let mut state = AllowedRootsState::new();
        state.allow_file_root("C:\\Work\\Repo");
        state.allow_file_root("C:/Work/Repo");
        assert_eq!(state.additional_allowed_roots().len(), 1);
        assert!(state.additional_allowed_roots().contains("C:/Work/Repo"));
    }

    #[test]
    fn allow_file_root_updates_existing_cache() {
        let mut state = AllowedRootsState::new();
        state.get_allowed_roots_cache_roots();
        state.allow_file_root("D:\\data");
        assert_eq!(
            state.allowed_roots_cache_roots().unwrap().get("D:/data"),
            Some(&"D:/data".to_string())
        );
    }

    #[test]
    fn allow_file_root_without_cache_does_not_create_one() {
        let mut state = AllowedRootsState::new();
        state.allow_file_root("/srv/pi");
        assert!(state.allowed_roots_cache_roots().is_none());
    }
}
