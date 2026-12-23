//! Translated from pi-web lib/subagent-runtime.ts (limits core).

pub const SUBAGENT_CONTEXT_LIMIT: usize = 50_000;
pub const PARENT_IDLE_POLL_MS: u64 = 200;
pub const PARENT_NOTIFICATION_TYPE: &str = "pi-web:subagent-notification";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subagent_runtime_matches_source() {
        assert_eq!(SUBAGENT_CONTEXT_LIMIT, 50_000);
    }
}
