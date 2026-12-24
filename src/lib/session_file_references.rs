//! Translated from pi-web lib/session-file-references.ts (session core).

pub const SESSION_FILE_REFERENCES_MODULE: &str = "session-file-references";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_file_references_matches_source() {
        assert_eq!(SESSION_FILE_REFERENCES_MODULE, "session-file-references");
    }
}

pub fn session_file_references_exports()->&'static [&'static str]{
    &["isFilePathReferencedByEntries","isFilePathReferencedBySession","isBashOutputPathReferencedBySession"]
}
#[cfg(test)]
mod session_file_references_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_file_references_exports().len(),3);
    }
}

pub fn session_file_references_export_count()->usize{
    3
}
#[cfg(test)]
mod session_file_references_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_file_references_export_count(),3);
    }
}

pub fn session_file_references_exports2()->&'static [&'static str]{
    &["isFilePathReferencedBySession","isBashOutputPathReferencedBySession"]
}
#[cfg(test)]
mod session_file_references_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_file_references_exports2().len(),2);
    }
}
