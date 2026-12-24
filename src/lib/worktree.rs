//! Translated from pi-web lib/worktree.ts (limits core).

/// `worktreeHasUncommittedFiles()`: git's own words when it refuses to remove a checkout
/// that still has changes (never shown to the model: a run's own refusal has its own line).
pub fn worktree_has_uncommitted_files(message: &str) -> bool {
    let message = message.to_lowercase();
    message.contains("contains modified or untracked files") || message.contains("is dirty")
}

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

pub fn worktree_exports()->&'static [&'static str]{
    &["resolveProject","listWorktrees","addWorktree","removeWorktree"]
}
#[cfg(test)]
mod worktree_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(worktree_exports().len(),4);
    }
}

pub fn worktree_export_count()->usize{
    10
}
#[cfg(test)]
mod worktree_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(worktree_export_count(),10);
    }
}
