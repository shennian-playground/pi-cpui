//! Translated from pi-web components/AgentMiniStrip.tsx (numeric layout).

pub const AGENT_MINI_STRIP_HEIGHT: f32 = 34.0;
pub const AGENT_MINI_STRIP_GAP: f32 = 6.0;
pub const AGENT_MINI_STRIP_PADDING_X: f32 = 8.0;
pub const AGENT_MINI_CHIP_HEIGHT: f32 = 24.0;
pub const AGENT_MINI_CHIP_RADIUS: f32 = 12.0;
pub const AGENT_MINI_CHIP_FONT_SIZE: f32 = 11.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn agent_mini_matches_source() {
        assert_eq!(AGENT_MINI_STRIP_HEIGHT, 34.0);
    }
}

pub fn agent_mini_strip_tab_stop(focused:Option<&str>,root_id:&str,member_ids:&[&str],selected_id:&str)->String{
    match focused {
        Some(id) if id==root_id || id=="\0lock" || member_ids.contains(&id)=>id.to_string(),
        _=>selected_id.to_string(),
    }
}
#[cfg(test)]
mod agent_mini_strip_extra_tests {
    use super::*;
    #[test]
    fn tab_stop_rules_match_source() {
        assert_eq!(agent_mini_strip_tab_stop(Some("child"),"root",&["child"],"root"),"child");
        assert_eq!(agent_mini_strip_tab_stop(Some("gone"),"root",&["child"],"root"),"root");
        assert_eq!(agent_mini_strip_tab_stop(Some("\0lock"),"root",&[],"root"),"\0lock");
    }
}
