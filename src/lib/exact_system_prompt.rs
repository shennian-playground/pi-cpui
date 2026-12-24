//! Translated from pi-web lib/exact-system-prompt.ts (prompt core).

pub const EXACT_SYSTEM_PROMPT_EXTENSION_NAME: &str = "pi-web-exact-system-prompt";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_system_prompt_matches_source() {
        assert_eq!(EXACT_SYSTEM_PROMPT_EXTENSION_NAME, "pi-web-exact-system-prompt");
    }
}

pub const EXACT_SYSTEM_PROMPT_EVENT: &str = "before_agent_start";
pub const EXACT_SYSTEM_PROMPT_HIDDEN: bool = true;
pub fn exact_system_prompt_extension()->(&'static str,bool,&'static str){
    (EXACT_SYSTEM_PROMPT_EXTENSION_NAME,EXACT_SYSTEM_PROMPT_HIDDEN,EXACT_SYSTEM_PROMPT_EVENT)
}
pub fn exact_system_prompt_result(prompt:Option<&str>)->Option<&str>{ prompt }

pub fn exact_system_prompt_extension_name()->&'static str{
    "pi-web-exact-system-prompt"
}
#[cfg(test)]
mod exact_system_prompt_extra_tests {
    use super::*;
    #[test]
    fn name_rules_match_source() {
        assert_eq!(exact_system_prompt_extension_name(),"pi-web-exact-system-prompt");
    }
}

pub fn exact_system_prompt_export()->&'static str{
    "createExactSystemPromptExtension"
}
#[cfg(test)]
mod exact_system_prompt_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(exact_system_prompt_export(),"createExactSystemPromptExtension");
    }
}
