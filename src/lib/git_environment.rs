//! Translated from pi-web lib/git-environment.ts (git core).

pub const GIT_ENVIRONMENT_MODULE: &str = "git-environment";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn git_environment_matches_source() {
        assert_eq!(GIT_ENVIRONMENT_MODULE, "git-environment");
    }
}
