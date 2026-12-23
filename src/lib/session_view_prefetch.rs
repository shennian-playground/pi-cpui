//! Translated from pi-web lib/session-view-prefetch.ts (session core).

pub const SELECT_WAIT_MS: u64 = 200;
pub const HOVER_PREFETCH_MS: u64 = 100;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_view_prefetch_matches_source() {
        assert_eq!(SELECT_WAIT_MS, 200);
        assert_eq!(HOVER_PREFETCH_MS, 100);
    }
}
