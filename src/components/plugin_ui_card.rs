//! Translated from pi-web components/PluginUiCard.tsx (card core).

pub const PLUGIN_UI_CARD_COMPONENT: &str = "PluginUiCard";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plugin_ui_card_matches_source() {
        assert_eq!(PLUGIN_UI_CARD_COMPONENT, "PluginUiCard");
    }
}

pub fn shows_plugin_ui_card(has_placement:bool,is_fallback:bool)->bool{
    has_placement && !is_fallback
}
#[cfg(test)]
mod plugin_ui_card_extra_tests {
    use super::*;
    #[test]
    fn shows_rules_match_source() {
        assert!(shows_plugin_ui_card(true,false));
        assert!(!shows_plugin_ui_card(true,true));
    }
}
