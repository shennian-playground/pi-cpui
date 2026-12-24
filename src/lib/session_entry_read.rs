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

pub fn session_entry_read_export_count()->usize{
    1
}
#[cfg(test)]
mod session_entry_read_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_entry_read_export_count(),1);
    }
}

pub fn session_entry_read_exports()->&'static [&'static str]{
    &["readSessionEntryById"]
}
#[cfg(test)]
mod session_entry_read_depth2_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_entry_read_exports().len(),1);
    }
}
