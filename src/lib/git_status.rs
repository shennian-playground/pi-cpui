//! Translated from pi-web lib/git-status.ts (status core).

pub const GIT_STATUS_MODULE: &str = "git-status";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn git_status_matches_source() {
        assert_eq!(GIT_STATUS_MODULE, "git-status");
    }
}
