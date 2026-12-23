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
