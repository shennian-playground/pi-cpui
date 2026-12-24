//! Translated from pi-web lib/session-entry-read.ts (session core).

pub const SESSION_ENTRY_READ_MODULE: &str = "session-entry-read";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_entry_read_matches_source() {
        assert_eq!(SESSION_ENTRY_READ_MODULE, "session-entry-read");
    }
}

pub fn session_entry_read_export()->&'static str{
    "readSessionEntryById"
}
#[cfg(test)]
mod session_entry_read_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_entry_read_export(),"readSessionEntryById");
    }
}
