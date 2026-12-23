//! Translated from pi-web hooks/useSessionEventStream.ts (timing core).

pub const EVENT_STREAM_IDLE_GRACE_MS: u64 = 30_000;
pub const EVENT_STREAM_GRACE_POLL_MS: u64 = 600;
pub const EVENT_STREAM_READY_TIMEOUT_MS: u64 = 60_000;
pub const EVENT_STREAM_RECONNECT_DELAY_MS: u64 = 1_000;
pub const SESSION_LEASE_RENEW_INTERVAL_MS: u64 = 30_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn event_stream_matches_source() {
        assert_eq!(EVENT_STREAM_GRACE_POLL_MS, 600);
    }
}
