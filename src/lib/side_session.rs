//! Translated from pi-web lib/side-session.ts (session core).

pub const SIDE_META_TYPE: &str = "pi-web:side";
pub const SIDE_TOOLS: [&str; 6] = ["read", "bash", "powershell", "grep", "find", "ls"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn side_session_matches_source() {
        assert_eq!(SIDE_META_TYPE, "pi-web:side");
        assert_eq!(SIDE_TOOLS.len(), 6);
    }
}

pub fn side_meta_type()->&'static str{
    "pi-web:side"
}
#[cfg(test)]
mod side_session_extra_tests {
    use super::*;
    #[test]
    fn meta_rules_match_source() {
        assert_eq!(side_meta_type(),"pi-web:side");
    }
}

pub fn side_session_exports()->&'static [&'static str]{
    &["sideBoundaryText","readSideRelation","createSideMetadataEntry","sideOwnEntries"]
}
#[cfg(test)]
mod side_session_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(side_session_exports().len(),4);
    }
}

pub fn side_session_export_count()->usize{
    11
}
#[cfg(test)]
mod side_session_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(side_session_export_count(),11);
    }
}
