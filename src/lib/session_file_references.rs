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
