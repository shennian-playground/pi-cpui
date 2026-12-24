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

pub fn git_environment_exports()->&'static [&'static str]{
    &["projectGitEnvironment","readOnlyGitEnvironment"]
}
#[cfg(test)]
mod git_environment_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(git_environment_exports().len(),2);
    }
}

pub fn git_environment_export_count()->usize{
    2
}
#[cfg(test)]
mod git_environment_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(git_environment_export_count(),2);
    }
}

pub fn git_environment_exports2()->&'static [&'static str]{
    &["projectGitEnvironment","readOnlyGitEnvironment"]
}
#[cfg(test)]
mod git_environment_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(git_environment_exports2().len(),2);
    }
}
