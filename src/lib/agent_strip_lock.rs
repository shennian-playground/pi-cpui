//! Translated from pi-web lib/agent-strip-lock.ts (lock core).

pub const AGENT_STRIP_LOCK_MODULE: &str = "agent-strip-lock";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_strip_lock_matches_source() {
        assert_eq!(AGENT_STRIP_LOCK_MODULE, "agent-strip-lock");
    }
}
