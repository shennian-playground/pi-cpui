//! Translated from pi-web hooks/useSessionCatalog.ts (timing core).

pub const RUNNING_SESSIONS_POLL_MS: u64 = 2500;
pub const SESSION_DETAILS_HYDRATION_DELAY_MS: u64 = 750;
pub const INITIAL_SUMMARY_WAIT_MS: u64 = 15_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_catalog_matches_source() {
        assert_eq!(RUNNING_SESSIONS_POLL_MS, 2500);
    }
}
