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
