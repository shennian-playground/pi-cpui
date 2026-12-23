//! Translated from pi-web hooks/useTurnNavigation.ts (timing core).

pub const NAVIGATION_ACTIVE_LOCK_MS: u64 = 1600;
pub const MEASURE_THROTTLE_MS: u64 = 150;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turn_nav_matches_source() {
        assert_eq!(NAVIGATION_ACTIVE_LOCK_MS, 1600);
    }
}
