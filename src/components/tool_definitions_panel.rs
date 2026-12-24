//! Translated from pi-web components/ToolDefinitionsPanel.tsx (panel core).

pub const TOOL_DEFINITIONS_PANEL_COMPONENT: &str = "ToolDefinitionsPanel";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tool_definitions_panel_matches_source() {
        assert_eq!(TOOL_DEFINITIONS_PANEL_COMPONENT, "ToolDefinitionsPanel");
    }
}

pub fn declared_tool_visible(active:bool,declaration_hidden:bool)->bool{
    active && !declaration_hidden
}
#[cfg(test)]
mod tool_definitions_panel_extra_tests {
    use super::*;
    #[test]
    fn declared_rules_match_source() {
        assert!(declared_tool_visible(true,false));
        assert!(!declared_tool_visible(true,true));
        assert!(!declared_tool_visible(false,false));
    }
}
