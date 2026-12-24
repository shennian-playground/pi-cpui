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

pub const EVENT_STREAM_STALE_MS: u64 = 75_000;
pub fn wants_event_stream(mounted:bool,ended:bool,is_current:bool,agent_running:bool,grace_active:bool,is_selected:bool,released:bool)->bool{
    mounted && !ended && is_current && (agent_running || grace_active || (is_selected && !released))
}
#[cfg(test)]
mod use_session_event_stream_extra_tests {
    use super::*;
    #[test]
    fn stream_rules_match_source() {
        assert_eq!(EVENT_STREAM_STALE_MS,75000);
        assert!(wants_event_stream(true,false,true,false,false,true,false));
        assert!(!wants_event_stream(true,false,true,false,false,true,true));
        assert!(wants_event_stream(true,false,true,true,false,false,true));
        assert!(!wants_event_stream(true,true,true,true,false,true,false));
    }
}
