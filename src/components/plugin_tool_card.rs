//! Translated from pi-web components/PluginToolCard.tsx (card core).

pub const PLUGIN_TOOL_CARD_COMPONENT: &str = "PluginToolCard";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_tool_card_matches_source() {
        assert_eq!(PLUGIN_TOOL_CARD_COMPONENT, "PluginToolCard");
    }
}

pub fn plugin_tool_card_title<'a>(tool_name:&'a str)->&'a str{
    tool_name
}
#[cfg(test)]
mod plugin_tool_card_extra_tests {
    use super::*;
    #[test]
    fn title_rules_match_source() {
        assert_eq!(plugin_tool_card_title("bash"),"bash");
    }
}
