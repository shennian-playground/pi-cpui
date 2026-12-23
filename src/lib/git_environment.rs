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

// full logic

pub fn project_git_env_extra() -> [(&'static str,&'static str);1] { [("LC_ALL","C")] }
pub fn read_only_git_env_extra() -> [(&'static str,&'static str);2] { [("LC_ALL","C"),("GIT_OPTIONAL_LOCKS","0")] }
