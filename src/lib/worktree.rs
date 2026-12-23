//! Translated from pi-web lib/worktree.ts (limits core).

pub const PROJECT_CACHE_TTL_MS: u64 = 60_000;
pub const DEFAULT_WORKTREE_BASE_SUFFIX: &str = "-worktrees";
pub const WORKTREE_TIMEOUT_MS: u64 = 5 * 60_000;

pub fn is_transient_spawn_code(code: &str) -> bool {
    matches!(code, "EMFILE" | "ENFILE" | "EAGAIN" | "ENOMEM")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn worktree_matches_source() {
        assert!(is_transient_spawn_code("EMFILE"));
        assert!(!is_transient_spawn_code("ENOENT"));
    }
}
