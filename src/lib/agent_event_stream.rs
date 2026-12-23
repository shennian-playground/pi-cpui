//! Translated from pi-web lib/agent-event-stream.ts (limits core).

pub const TOOL_UPDATE_COALESCE_MS: u64 = 150;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_event_stream_matches_source() {
        assert_eq!(TOOL_UPDATE_COALESCE_MS, 150);
    }
}
