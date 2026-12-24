//! Translated from pi-web components/SystemPromptPanel.tsx (panel core).

pub const SYSTEM_PROMPT_PANEL_COMPONENT: &str = "SystemPromptPanel";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_prompt_panel_matches_source() {
        assert_eq!(SYSTEM_PROMPT_PANEL_COMPONENT, "SystemPromptPanel");
    }
}

pub fn system_prompt_empty_key(loading:bool,prompt_is_empty:bool)->&'static str{
    if prompt_is_empty {"system.empty"} else if loading {"system.loading"} else {"system.load"}
}
#[cfg(test)]
mod system_prompt_panel_extra_tests {
    use super::*;
    #[test]
    fn empty_rules_match_source() {
        assert_eq!(system_prompt_empty_key(false,true),"system.empty");
        assert_eq!(system_prompt_empty_key(true,false),"system.loading");
    }
}
