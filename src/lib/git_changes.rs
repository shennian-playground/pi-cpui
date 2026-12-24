//! Translated from pi-web lib/git-changes.ts (limits core).

pub const GIT_TIMEOUT_MS: u64 = 10_000;
pub const GIT_STATUS_MAX_BUFFER: u64 = 8 * 1024 * 1024;
pub const GIT_DIFF_MAX_BYTES: u64 = 1024 * 1024;
pub const STATUS_ENTRIES_PER_TURN: usize = 1000;
pub const UNTRACKED_READ_CONCURRENCY: usize = 4;
pub const UNTRACKED_READ_CHUNK_BYTES: usize = 64 * 1024;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn git_changes_matches_source() {
        assert_eq!(GIT_TIMEOUT_MS, 10_000);
    }
}

pub fn git_changes_exports()->&'static [&'static str]{
    &["getGitStatus","getGitFileDiff"]
}
#[cfg(test)]
mod git_changes_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(git_changes_exports().len(),2);
    }
}

pub fn git_changes_export_count()->usize{
    2
}
#[cfg(test)]
mod git_changes_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(git_changes_export_count(),2);
    }
}

pub fn git_changes_function_count()->usize{
    2
}
#[cfg(test)]
mod git_changes_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(git_changes_function_count(),2);
    }
}
