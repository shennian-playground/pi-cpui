//! Translated from pi-web components/AgentSessionPanel.tsx (numeric layout).

pub const AGENT_PANEL_ICON_BOX: f32 = 28.0;
pub const AGENT_PANEL_TITLE_SIZE: f32 = 12.0;
pub const AGENT_PANEL_META_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_panel_matches_source() {
        assert_eq!(AGENT_PANEL_ICON_BOX, 28.0);
    }
}

pub fn agent_session_title(name:Option<&str>,first_message:Option<&str>,id:&str)->String{
    if let Some(name)=name.filter(|value|!value.is_empty()) {return name.to_string();}
    if let Some(message)=first_message.filter(|value|!value.is_empty()) {return message.to_string();}
    id.chars().take(12).collect()
}
#[cfg(test)]
mod agent_session_panel_extra_tests {
    use super::*;
    #[test]
    fn title_rules_match_source() {
        assert_eq!(agent_session_title(Some("named"),Some("first"),"1234567890123"),"named");
        assert_eq!(agent_session_title(None,Some("first"),"1234567890123"),"first");
        assert_eq!(agent_session_title(None,None,"1234567890123"),"123456789012");
    }
}
