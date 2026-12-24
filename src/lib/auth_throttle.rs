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

#[derive(Debug,Clone,Copy,Default,PartialEq)]
pub struct AuthThrottleState {
    pub failures: u32,
    pub last_failure_at: f64,
    pub blocked_until: f64,
}
impl AuthThrottleState {
    fn expire_if_stale(&mut self,now:f64){
        if self.failures>0 && now-self.last_failure_at>=300000.0 {
            *self=Self::default();
        }
    }
    pub fn retry_after_ms(&mut self,now:f64)->f64{
        self.expire_if_stale(now);
        (self.blocked_until-now).max(0.0)
    }
    pub fn record_failure(&mut self,now:f64)->f64{
        self.expire_if_stale(now);
        self.failures+=1;
        self.last_failure_at=now;
        let exponent=(self.failures-1).min(31);
        let delay=(1000.0*(2f64).powi(exponent as i32)).min(60000.0);
        self.blocked_until=now+delay;
        delay
    }
    pub fn record_success(&mut self){ *self=Self::default(); }
}
pub fn retry_after_seconds(retry_after_ms:f64)->u64{
    ((retry_after_ms/1000.0).ceil() as i64).max(1) as u64
}
#[cfg(test)]
mod auth_throttle_extra_tests {
    use super::*;
    #[test]
    fn throttle_state_matches_source() {
        let mut state=AuthThrottleState::default();
        assert_eq!(state.record_failure(1000.0),1000.0);
        assert_eq!(state.retry_after_ms(1500.0),500.0);
        assert_eq!(state.record_failure(2000.0),2000.0);
        state.record_success();
        assert_eq!(state.failures,0);
        assert_eq!(retry_after_seconds(1.0),1);
        assert_eq!(retry_after_seconds(1500.0),2);
    }
}
