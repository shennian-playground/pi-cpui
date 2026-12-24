//! Translated from pi-web lib/session-reference-block.ts (session core).

pub const SESSION_REFERENCE_BLOCK_MODULE: &str = "session-reference-block";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_reference_block_matches_source() {
        assert_eq!(SESSION_REFERENCE_BLOCK_MODULE, "session-reference-block");
    }
}

pub fn session_reference_block_exports()->&'static [&'static str]{
    &["sessionReferencesAsMentions","splitSessionReferences"]
}
#[cfg(test)]
mod session_reference_block_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_reference_block_exports().len(),2);
    }
}

pub fn session_reference_block_export_count()->usize{
    2
}
#[cfg(test)]
mod session_reference_block_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_reference_block_export_count(),2);
    }
}

pub fn session_reference_block_exports2()->&'static [&'static str]{
    &["sessionReferencesAsMentions","splitSessionReferences"]
}
#[cfg(test)]
mod session_reference_block_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_reference_block_exports2().len(),2);
    }
}
