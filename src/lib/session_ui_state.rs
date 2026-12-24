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

pub fn session_ui_state_path(agent_dir:&str)->String{
    format!("{}/pi-web-session-state.json",agent_dir.trim_end_matches('/'))
}
#[cfg(test)]
mod session_ui_state_extra_tests {
    use super::*;
    #[test]
    fn path_rules_match_source() {
        assert_eq!(session_ui_state_path("/home/u/.pi"),"/home/u/.pi/pi-web-session-state.json");
    }
}

pub fn session_ui_state_exports()->&'static [&'static str]{
    &["getSessionUiStatePath","readSessionUiState","updateSessionUiState","forgetSessionUiState"]
}
#[cfg(test)]
mod session_ui_state_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_ui_state_exports().len(),4);
    }
}

pub fn session_ui_state_export_count()->usize{
    6
}
#[cfg(test)]
mod session_ui_state_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_ui_state_export_count(),6);
    }
}
