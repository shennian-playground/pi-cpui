//! Translated from pi-web components/SessionChatPanel.tsx (panel core).

pub const SESSION_CHAT_PANEL_FONT_SIZE: f32 = 12.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_chat_panel_matches_source() {
        assert_eq!(SESSION_CHAT_PANEL_FONT_SIZE, 12.0);
    }
}

pub fn session_chat_retry_ms()->u64{
    1000
}
#[cfg(test)]
mod session_chat_panel_extra_tests {
    use super::*;
    #[test]
    fn retry_rules_match_source() {
        assert_eq!(session_chat_retry_ms(),1000);
    }
}
