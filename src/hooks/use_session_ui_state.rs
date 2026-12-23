//! Translated from pi-web hooks/useSessionUiState.ts (naming core).

pub const SESSION_UI_STATE_CHANNEL: &str = "pi-web:session-ui-state";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_ui_state_hook_matches_source() {
        assert_eq!(SESSION_UI_STATE_CHANNEL, "pi-web:session-ui-state");
    }
}
