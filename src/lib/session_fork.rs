//! Translated from pi-web lib/session-fork.ts (session core).

pub const SESSION_FORK_MODULE: &str = "session-fork";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_fork_matches_source() {
        assert_eq!(SESSION_FORK_MODULE, "session-fork");
    }
}
