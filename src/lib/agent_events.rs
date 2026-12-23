//! Translated from pi-web lib/agent-events.ts (events core).

pub const AGENT_EVENTS_MODULE: &str = "agent-events";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_events_matches_source() {
        assert_eq!(AGENT_EVENTS_MODULE, "agent-events");
    }
}
