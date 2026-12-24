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

pub const SESSION_UI_STATE_URL: &str = "/api/sessions/ui-state";
pub fn session_ui_revision_advanced(next_revision:i64,current_revision:i64)->bool{
    next_revision>current_revision
}
pub fn session_ui_response_error(status:u16,error:Option<&str>)->String{
    match error {
        Some(message)=>message.to_string(),
        None=>format!("HTTP {status}"),
    }
}
#[cfg(test)]
mod use_session_ui_state_extra_tests {
    use super::*;
    #[test]
    fn session_ui_rules_match_source() {
        assert!(session_ui_revision_advanced(2,1));
        assert!(!session_ui_revision_advanced(1,1));
        assert_eq!(session_ui_response_error(500,Some("boom")),"boom");
        assert_eq!(session_ui_response_error(404,None),"HTTP 404");
    }
}
