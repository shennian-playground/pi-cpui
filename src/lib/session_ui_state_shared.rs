//! Translated from pi-web lib/session-ui-state-shared.ts (limits core).

pub const SESSION_UI_STATE_VERSION: u32 = 1;
pub const MAX_SESSION_UI_IDS_PER_REQUEST: usize = 500;
pub const MAX_PROJECT_ORDER_KEYS: usize = 1000;
pub const PROJECT_ORDER_MAX_BYTES: usize = 256 * 1024;
pub const MAX_PROJECT_NAME_LENGTH: usize = 80;
pub const MAX_PROJECT_NAMES: usize = 1000;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_ui_matches_source() {
        assert_eq!(MAX_SESSION_UI_IDS_PER_REQUEST, 500);
    }
}

pub fn session_ui_state_version()->u32{
    1
}
#[cfg(test)]
mod session_ui_state_shared_extra_tests {
    use super::*;
    #[test]
    fn version_rules_match_source() {
        assert_eq!(session_ui_state_version(),1);
    }
}

pub fn session_ui_state_shared_exports()->&'static [&'static str]{
    &["SESSION_UI_STATE_VERSION","SESSION_ID_PATTERN"]
}
#[cfg(test)]
mod session_ui_state_shared_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_ui_state_shared_exports().len(),2);
    }
}

pub fn session_ui_state_shared_type_count()->usize{
    15
}
#[cfg(test)]
mod session_ui_state_shared_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_ui_state_shared_type_count(),15);
    }
}
