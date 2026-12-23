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
