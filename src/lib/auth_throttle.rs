//! Translated from pi-web lib/auth-throttle.ts.
//!
//! Global exponential backoff for password authentication failures. Pi Web is
//! a single-operator app bound to 127.0.0.1, so every failure feeds one shared
//! counter and briefly blocks all password attempts. A bounded delay caps
//! brute force at roughly one guess per minute.

use std::sync::{Mutex, OnceLock};

pub const AUTH_THROTTLE_BASE_DELAY_MS: u64 = 1_000;
pub const AUTH_THROTTLE_MAX_DELAY_MS: u64 = 60_000;
/// Idle time after the last failure before the counter is forgotten. It is
/// longer than the maximum delay so waiting out one block cannot restart the
/// backoff from the base delay.
pub const AUTH_THROTTLE_RESET_AFTER_MS: u64 = 5 * 60_000;
/// `Symbol.for("pi-web:auth-throttle")` used for the `globalThis` slot.
pub const AUTH_THROTTLE_STATE_KEY: &str = "pi-web:auth-throttle";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AuthThrottleState {
    pub failures: u32,
    pub last_failure_at: u64,
    pub blocked_until: u64,
}

/// `freshState()`.
pub fn create_auth_throttle_state() -> AuthThrottleState {
    AuthThrottleState::default()
}

/// `expireIfStale`: reset the counter once the last failure is old enough.
fn expire_if_stale(state: &mut AuthThrottleState, now: u64) {
    if state.failures > 0
        && now.saturating_sub(state.last_failure_at) >= AUTH_THROTTLE_RESET_AFTER_MS
    {
        *state = create_auth_throttle_state();
    }
}

/// `backoffDelayMs(failures)`: base * 2^(failures-1), capped, with the
/// exponent clamped to 31 as in the source.
pub fn backoff_delay_ms(failures: u32) -> u64 {
    if failures == 0 {
        return 0;
    }
    let exponent = (failures - 1).min(31);
    AUTH_THROTTLE_BASE_DELAY_MS
        .saturating_mul(1u64 << exponent)
        .min(AUTH_THROTTLE_MAX_DELAY_MS)
}

/// `getAuthRetryAfterMs(now, state)`: milliseconds still to wait, or 0.
pub fn get_auth_retry_after_ms_with_state(state: &mut AuthThrottleState, now: u64) -> u64 {
    expire_if_stale(state, now);
    state.blocked_until.saturating_sub(now)
}

/// `recordAuthFailure(now, state)`: records a failure, returns the delay now
/// imposed on the next attempt.
pub fn record_auth_failure_with_state(state: &mut AuthThrottleState, now: u64) -> u64 {
    expire_if_stale(state, now);
    state.failures += 1;
    state.last_failure_at = now;
    let delay = backoff_delay_ms(state.failures);
    state.blocked_until = now.saturating_add(delay);
    delay
}

/// `recordAuthSuccess(state)`.
pub fn record_auth_success_with_state(state: &mut AuthThrottleState) {
    *state = create_auth_throttle_state();
}

/// `retryAfterSeconds(retryAfterMs)`: whole seconds, never less than 1.
pub fn retry_after_seconds(retry_after_ms: u64) -> u64 {
    retry_after_ms.div_ceil(1000).max(1)
}

fn global_state() -> &'static Mutex<AuthThrottleState> {
    static STATE: OnceLock<Mutex<AuthThrottleState>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(create_auth_throttle_state()))
}

/// Global `getAuthRetryAfterMs(now)`.
pub fn get_auth_retry_after_ms(now: u64) -> u64 {
    let mut state = global_state().lock().expect("auth throttle state poisoned");
    get_auth_retry_after_ms_with_state(&mut state, now)
}

/// Global `recordAuthFailure(now)`.
pub fn record_auth_failure(now: u64) -> u64 {
    let mut state = global_state().lock().expect("auth throttle state poisoned");
    record_auth_failure_with_state(&mut state, now)
}

/// Global `recordAuthSuccess()`.
pub fn record_auth_success() {
    let mut state = global_state().lock().expect("auth throttle state poisoned");
    record_auth_success_with_state(&mut state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_starts_at_base_and_doubles() {
        assert_eq!(backoff_delay_ms(0), 0);
        assert_eq!(backoff_delay_ms(1), 1_000);
        assert_eq!(backoff_delay_ms(2), 2_000);
        assert_eq!(backoff_delay_ms(3), 4_000);
        assert_eq!(backoff_delay_ms(6), 32_000);
    }

    #[test]
    fn backoff_caps_at_max_delay() {
        assert_eq!(backoff_delay_ms(7), 60_000);
        assert_eq!(backoff_delay_ms(32), 60_000);
        assert_eq!(backoff_delay_ms(u32::MAX), 60_000);
    }

    #[test]
    fn failures_accumulate_and_block() {
        let mut state = create_auth_throttle_state();
        assert_eq!(record_auth_failure_with_state(&mut state, 1_000), 1_000);
        assert_eq!(state.failures, 1);
        assert_eq!(state.last_failure_at, 1_000);
        assert_eq!(state.blocked_until, 2_000);
        assert_eq!(get_auth_retry_after_ms_with_state(&mut state, 1_400), 600);
        assert_eq!(record_auth_failure_with_state(&mut state, 1_500), 2_000);
        assert_eq!(get_auth_retry_after_ms_with_state(&mut state, 3_000), 500);
        assert_eq!(get_auth_retry_after_ms_with_state(&mut state, 4_000), 0);
    }

    #[test]
    fn success_resets_the_counter() {
        let mut state = create_auth_throttle_state();
        record_auth_failure_with_state(&mut state, 10);
        record_auth_success_with_state(&mut state);
        assert_eq!(state, create_auth_throttle_state());
        assert_eq!(get_auth_retry_after_ms_with_state(&mut state, 10), 0);
    }

    #[test]
    fn stale_counter_expires_after_reset_window() {
        let mut state = create_auth_throttle_state();
        record_auth_failure_with_state(&mut state, 1_000);
        // Exactly the reset window later the failure is forgotten.
        assert_eq!(
            get_auth_retry_after_ms_with_state(&mut state, 1_000 + AUTH_THROTTLE_RESET_AFTER_MS),
            0
        );
        assert_eq!(state, create_auth_throttle_state());
    }

    #[test]
    fn fresh_counter_is_not_expired_before_any_failure() {
        let mut state = create_auth_throttle_state();
        assert_eq!(get_auth_retry_after_ms_with_state(&mut state, 10_000_000), 0);
        assert_eq!(state, create_auth_throttle_state());
    }

    #[test]
    fn retry_after_seconds_rounds_up_and_floors_at_one() {
        assert_eq!(retry_after_seconds(0), 1);
        assert_eq!(retry_after_seconds(1), 1);
        assert_eq!(retry_after_seconds(1_000), 1);
        assert_eq!(retry_after_seconds(1_001), 2);
        assert_eq!(retry_after_seconds(60_000), 60);
    }
}
