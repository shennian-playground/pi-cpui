//! Translated from pi-web lib/new-session-context.ts (session core).

pub const NEW_SESSION_CONTEXT_MODULE: &str = "new-session-context";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_session_context_matches_source() {
        assert_eq!(NEW_SESSION_CONTEXT_MODULE, "new-session-context");
    }
}
