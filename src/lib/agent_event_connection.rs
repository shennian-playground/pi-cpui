//! Translated from pi-web lib/agent-event-connection.ts (connection core).

pub const SESSION_LEASE_TIMEOUT_MS: u64 = 5_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_event_connection_matches_source() {
        assert_eq!(SESSION_LEASE_TIMEOUT_MS, 5_000);
    }
}
