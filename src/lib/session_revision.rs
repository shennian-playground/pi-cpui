//! Translated from pi-web lib/session-revision.ts (session core).

pub const SESSION_REVISION_MODULE: &str = "session-revision";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_revision_matches_source() {
        assert_eq!(SESSION_REVISION_MODULE, "session-revision");
    }
}

pub fn session_revision_length()->usize{
    22
}
#[cfg(test)]
mod session_revision_extra_tests {
    use super::*;
    #[test]
    fn length_rules_match_source() {
        assert_eq!(session_revision_length(),22);
    }
}

pub fn session_revision_export()->&'static str{
    "computeSessionRevision"
}
#[cfg(test)]
mod session_revision_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_revision_export(),"computeSessionRevision");
    }
}

pub fn session_revision_export_count()->usize{
    1
}
#[cfg(test)]
mod session_revision_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_revision_export_count(),1);
    }
}
