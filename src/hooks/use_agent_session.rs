//! Translated from pi-web hooks/useAgentSession.ts (timing core).

pub const PROMPT_SETTLE_INITIAL_DELAY_MS: u64 = 800;
pub const PROMPT_SETTLE_POLL_MS: u64 = 600;
pub const PROMPT_SETTLE_MAX_MS: u64 = 20_000;
pub const AGENT_STATE_RECONCILE_MS: u64 = 15_000;
pub const BASH_STATE_RECONCILE_MS: u64 = 1_000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_session_matches_source() {
        assert_eq!(PROMPT_SETTLE_POLL_MS, 600);
    }
}
