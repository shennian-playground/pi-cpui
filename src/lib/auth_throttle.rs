//! Translated from pi-web lib/auth-throttle.ts (throttle core).

pub const AUTH_THROTTLE_BASE_DELAY_MS: u64 = 1_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auth_throttle_matches_source() {
        assert_eq!(AUTH_THROTTLE_BASE_DELAY_MS, 1_000);
    }
}
