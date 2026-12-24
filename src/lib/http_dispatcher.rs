//! Translated from pi-web lib/http-dispatcher.ts (http core).

pub const DEFAULT_HTTP_IDLE_TIMEOUT_MS: u64 = 300_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn http_dispatcher_matches_source() {
        assert_eq!(DEFAULT_HTTP_IDLE_TIMEOUT_MS, 300_000);
    }
}

pub fn default_http_idle_timeout_ms()->u64{
    300_000
}
#[cfg(test)]
mod http_dispatcher_extra_tests {
    use super::*;
    #[test]
    fn timeout_rules_match_source() {
        assert_eq!(default_http_idle_timeout_ms(),300_000);
    }
}
