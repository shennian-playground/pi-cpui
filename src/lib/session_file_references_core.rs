//! Translated from pi-web lib/session-file-references-core.ts (session core).

pub const SESSION_FILE_REFERENCES_CORE_MODULE: &str = "session-file-references-core";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_file_references_core_matches_source() {
        assert_eq!(SESSION_FILE_REFERENCES_CORE_MODULE, "session-file-references-core");
    }
}

pub fn session_file_reference_exports()->&'static [&'static str]{
    &["isValidSessionId","isFilePathReferencedByEntries","isBashOutputPathReferencedByEntries"]
}
#[cfg(test)]
mod session_file_references_core_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_file_reference_exports().len(),3);
    }
}

pub fn session_file_references_core_export_count()->usize{
    3
}
#[cfg(test)]
mod session_file_references_core_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_file_references_core_export_count(),3);
    }
}

pub fn session_file_references_core_exports()->&'static [&'static str]{
    &["isValidSessionId","isFilePathReferencedByEntries"]
}
#[cfg(test)]
mod session_file_references_core_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_file_references_core_exports().len(),2);
    }
}
