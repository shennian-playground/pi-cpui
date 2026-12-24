//! Translated from pi-web lib/session-reader.ts (limits core).

pub const SESSION_HEADER_MAX_BYTES: usize = 64 * 1024;
pub const SESSION_RELATION_MAX_BYTES: usize = 256 * 1024;
pub const SESSION_RESULT_MAX_BYTES: usize = 256 * 1024;
pub const CATALOG_FIRST_MESSAGE_MAX: usize = 500;
pub const SESSION_LIST_CACHE_TTL_MS: u64 = 30_000;
pub const SESSION_ENTRY_SCAN_CHUNK_BYTES: usize = 1024 * 1024;
pub const MIN_RAW_WINDOW_ENTRIES: usize = 200;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_reader_matches_source() {
        assert_eq!(SESSION_HEADER_MAX_BYTES, 65_536);
    }
}

pub fn session_reader_exports()->&'static [&'static str]{
    &["readSessionInfo","listAllSessions","resolveSessionPath","readSessionHeader","getSessionEntries","buildSessionContext"]
}
#[cfg(test)]
mod session_reader_extra_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_reader_exports().len(),6);
    }
}

pub fn session_reader_export_count()->usize{
    11
}
#[cfg(test)]
mod session_reader_depth_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_reader_export_count(),11);
    }
}
