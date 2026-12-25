//! Translated from pi-web lib/refreshing-cache.ts, function by function:
//! `createRefreshingCache(key, ttlMs, load)` — the state lives on `globalThis`
//! under `Symbol.for(key)` so a dev server's hot reload keeps it (`{ value?,
//! expiresAt, inFlight? }`, created with `expiresAt: 0`). The returned function:
//! a value that is present (`!== undefined`) and unexpired (`expiresAt >
//! Date.now()`) is returned at once; otherwise `inFlight ??= load().then(value
//! => { cache.value = value; cache.expiresAt = Date.now() + ttlMs; return
//! value; }).finally(() => { cache.inFlight = undefined; })` — callers that
//! ask while a fetch is on its way share it, and the in-flight slot is cleared
//! whether it settled or rejected. Awaiting that promise: a rejection answers
//! with the last value when there is one, else rethrows.
//!
//! TODO(untranslated): `globalThis`, `Symbol.for`, `Date.now()` and the
//! promise chain — the platform and timers; the TTL rule, the sharing, the
//! clearing on settle and the fallback-to-last-value policy are below.

pub const MODULE: &str = "lib/refreshing-cache.ts";

/// The cache slot's field meanings: the value is `None` until the first
/// successful load, and `expires_at` is 0 until then too.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RefreshingCacheState<T> {
    pub value: Option<T>,
    pub expires_at: u64,
    /// Whether a load is in flight.
    pub in_flight: bool,
}

impl<T: Clone> RefreshingCacheState<T> {
    /// Whether a call can answer from the cache: a value is present and
    /// `expiresAt > now` (a strictly-after comparison, so exactly at the
    /// expiry the cache refetches).
    pub fn is_fresh(&self, now: u64) -> bool {
        self.value.is_some() && self.expires_at > now
    }

    /// A call: returns the cached value when fresh; otherwise starts a load
    /// only when none is in flight (a call arriving during one shares it).
    /// Returns `Some(cached)` when it answered without loading, and `None`
    /// when the caller has to await the load (and `started` says whether this
    /// call began it).
    pub fn call(&mut self, now: u64) -> CallOutcome<T> {
        if self.is_fresh(now) {
            return CallOutcome::Cached(self.value.clone().expect("fresh means a value"));
        }
        if self.in_flight {
            return CallOutcome::Awaited { started: false };
        }
        self.in_flight = true;
        CallOutcome::Awaited { started: true }
    }

    /// The `load()` success: the value stored, `expiresAt = now + ttlMs`, the
    /// in-flight slot cleared.
    pub fn finish_success(&mut self, value: T, now: u64, ttl_ms: u64) -> T {
        self.value = Some(value.clone());
        self.expires_at = now.saturating_add(ttl_ms);
        self.in_flight = false;
        value
    }

    /// A failed load keeps the old value and its old expiry untouched: the
    /// next call sees the value as expired (or fresh if its TTL had not run
    /// out) exactly as the source leaves `cache.value`/`cache.expiresAt`.
    pub fn has_stale_value_after_failure(&self) -> bool {
        self.value.is_some() && !self.in_flight && self.expires_at == 0
    }

    /// The `load()` failure: the in-flight slot is cleared by the `finally`
    /// and the await answers with the last value when there is one; otherwise
    /// the error propagates.
    pub fn finish_failure(&mut self) -> FailureOutcome<T> {
        self.in_flight = false;
        match self.value.clone() {
            Some(last) => FailureOutcome::LastValue(last),
            None => FailureOutcome::Propagate,
        }
    }
}

/// What a cache call does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallOutcome<T> {
    /// The cache answered without a load.
    Cached(T),
    /// The caller awaits a load; `started` is false when it joined one that
    /// was already in flight.
    Awaited { started: bool },
}

/// What a failed load answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FailureOutcome<T> {
    LastValue(T),
    Propagate,
}

/// The default TTL of the slot before the first load: `expiresAt: 0`.
pub const INITIAL_EXPIRES_AT: u64 = 0;

/// A fresh cache's state: no value, expired, nothing in flight.
pub fn initial_state<T>() -> RefreshingCacheState<T> {
    RefreshingCacheState {
        value: None,
        expires_at: INITIAL_EXPIRES_AT,
        in_flight: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_initial_state_matches_source() {
        let state: RefreshingCacheState<String> = initial_state();
        assert_eq!(state.value, None);
        assert_eq!(state.expires_at, 0);
        assert!(!state.in_flight);
        assert_eq!(INITIAL_EXPIRES_AT, 0);
    }

    #[test]
    fn a_fresh_value_answers_without_loading() {
        let mut state: RefreshingCacheState<String> = initial_state();
        // Nothing loaded yet: the first call loads.
        assert_eq!(state.call(1000), CallOutcome::Awaited { started: true });
        state.finish_success("v1".into(), 1000, 5000);
        // Inside the TTL: the cached value.
        assert_eq!(
            state.call(5999),
            CallOutcome::Cached("v1".to_string())
        );
        // Exactly at the expiry: it refetches.
        assert_eq!(state.call(6000), CallOutcome::Awaited { started: true });
    }

    #[test]
    fn callers_during_a_load_share_it() {
        let mut state: RefreshingCacheState<String> = initial_state();
        assert_eq!(state.call(1000), CallOutcome::Awaited { started: true });
        // A second caller while the first is in flight joins it.
        assert_eq!(state.call(1001), CallOutcome::Awaited { started: false });
        state.finish_success("v1".into(), 1002, 5000);
        assert_eq!(
            state.call(1003),
            CallOutcome::Cached("v1".to_string())
        );
    }

    #[test]
    fn a_failed_load_falls_back_to_the_last_value() {
        // With no value at all, the error propagates.
        let mut state: RefreshingCacheState<String> = initial_state();
        state.call(1000);
        assert_eq!(state.finish_failure(), FailureOutcome::Propagate);
        assert!(!state.in_flight);

        // With a value, the failure answers with it.
        state.call(2000);
        state.finish_success("v1".into(), 2000, 100);
        state.call(3000);
        assert!(state.in_flight);
        assert_eq!(
            state.finish_failure(),
            FailureOutcome::LastValue("v1".to_string())
        );
        assert!(!state.in_flight);
        // The old value's expiry is unchanged: the next call loads again.
        assert_eq!(state.call(3001), CallOutcome::Awaited { started: true });
    }
}

#[cfg(test)]
mod refreshing_cache_depth_tests {
    use super::*;

    #[test]
    fn zero_ttl_never_serves_a_fresh_value() {
        let mut state: RefreshingCacheState<u32> = initial_state();
        state.call(100);
        state.finish_success(7, 100, 0);
        // expires_at = 100; fresh requires expires_at > now strictly.
        assert!(!state.is_fresh(100));
        assert_eq!(state.call(100), CallOutcome::Awaited { started: true });
    }

    #[test]
    fn a_failure_after_expiry_still_returns_the_last_value_and_keeps_expiry() {
        let mut state: RefreshingCacheState<String> = initial_state();
        state.call(100);
        state.finish_success("old".into(), 100, 50);
        assert!(state.is_fresh(149));
        assert!(!state.is_fresh(150));
        assert_eq!(state.call(150), CallOutcome::Awaited { started: true });
        assert_eq!(
            state.finish_failure(),
            FailureOutcome::LastValue("old".to_string())
        );
        // The old expiry is not extended by a failure.
        assert_eq!(state.expires_at, 150);
        assert_eq!(state.call(151), CallOutcome::Awaited { started: true });
    }

    #[test]
    fn concurrent_calls_share_only_one_in_flight_slot() {
        let mut state: RefreshingCacheState<u32> = initial_state();
        assert_eq!(state.call(1), CallOutcome::Awaited { started: true });
        assert_eq!(state.call(2), CallOutcome::Awaited { started: false });
        assert_eq!(state.call(3), CallOutcome::Awaited { started: false });
        state.finish_success(9, 4, 10);
        assert_eq!(state.call(13), CallOutcome::Cached(9));
        // expires_at is 14 and exactly 14 is expired.
        assert_eq!(state.call(14), CallOutcome::Awaited { started: true });
        assert_eq!(state.call(15), CallOutcome::Awaited { started: false });
    }

    #[test]
    fn expiry_saturation_does_not_wrap() {
        let mut state: RefreshingCacheState<u32> = initial_state();
        state.call(0);
        state.finish_success(1, u64::MAX - 5, 100);
        assert_eq!(state.expires_at, u64::MAX);
        assert!(state.is_fresh(u64::MAX - 1));
        assert!(!state.is_fresh(u64::MAX));
    }
}
