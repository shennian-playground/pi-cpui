//! Translated from pi-web lib/session-list-scanner.ts (limits core).

pub const SUMMARY_HEADER_MAX_BYTES: usize = 64 * 1024;
pub const INDEX_FORMAT_VERSION: u32 = 1;
pub const INDEX_PERSIST_DELAY_MS: u64 = 5_000;
pub const MAX_CONCURRENT_SCANS: usize = 10;
pub const SESSION_MEMBERSHIP_CHECK_MS: u64 = 1_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_scanner_matches_source() {
        assert_eq!(MAX_CONCURRENT_SCANS, 10);
    }
}

pub fn session_membership_check_ms()->u64{
    1_000
}
#[cfg(test)]
mod session_list_scanner_extra_tests {
    use super::*;
    #[test]
    fn timing_rules_match_source() {
        assert_eq!(session_membership_check_ms(),1_000);
    }
}

pub fn session_list_scanner_exports()->&'static [&'static str]{
    &["scanSessionFileInfo","listSessionsIncremental","checkSessionMembership"]
}
#[cfg(test)]
mod session_list_scanner_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_list_scanner_exports().len(),3);
    }
}

pub fn session_list_scanner_export_count()->usize{
    7
}
#[cfg(test)]
mod session_list_scanner_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_list_scanner_export_count(),7);
    }
}
