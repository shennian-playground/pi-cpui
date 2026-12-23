//! Translated from pi-web lib/session-ui-state.ts (session core).

pub const SESSION_UI_STATE_MODULE: &str = "session-ui-state";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_ui_state_matches_source() {
        assert_eq!(SESSION_UI_STATE_MODULE, "session-ui-state");
    }
}
