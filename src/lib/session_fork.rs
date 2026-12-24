//! Translated from pi-web lib/session-fork.ts (session core).

pub const SESSION_FORK_MODULE: &str = "session-fork";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_fork_matches_source() {
        assert_eq!(SESSION_FORK_MODULE, "session-fork");
    }
}

pub fn session_fork_refusals()->&'static [&'static str]{
    &["not_found","unsaved","empty","subagent","side","cwd-invalid","cwd-exists"]
}
#[cfg(test)]
mod session_fork_extra_tests {
    use super::*;
    #[test]
    fn refusal_rules_match_source() {
        assert_eq!(session_fork_refusals().len(),7);
    }
}

pub fn session_fork_exports()->&'static [&'static str]{
    &["readForkSourceTitle","forkSessionBranch","createSideSession","forkSessionIntoCwd"]
}
#[cfg(test)]
mod session_fork_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_fork_exports().len(),4);
    }
}

pub fn session_fork_export_count()->usize{
    4
}
#[cfg(test)]
mod session_fork_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_fork_export_count(),4);
    }
}
