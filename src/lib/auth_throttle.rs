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

pub const AUTH_THROTTLE_MAX_DELAY_MS: u64 = 60_000;
pub const AUTH_THROTTLE_RESET_AFTER_MS: u64 = 5 * 60_000;
pub fn backoff_delay_ms(failures:u32)->u64{ if failures==0{0}else{(AUTH_THROTTLE_BASE_DELAY_MS<< (failures-1).min(16)).min(AUTH_THROTTLE_MAX_DELAY_MS)} }
