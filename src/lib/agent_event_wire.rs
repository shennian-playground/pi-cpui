//! Translated from pi-web lib/agent-event-wire.ts (wire core).

pub const AGENT_EVENT_HEARTBEAT_MS: u64 = 30_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_event_wire_matches_source() {
        assert_eq!(AGENT_EVENT_HEARTBEAT_MS, 30_000);
    }
}
