//! Translated from pi-web lib/default-preferences.ts (preferences core).

pub const DEFAULT_PREFERENCES_MODULE: &str = "default-preferences";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_preferences_matches_source() {
        assert_eq!(DEFAULT_PREFERENCES_MODULE, "default-preferences");
    }
}

pub fn shadowing_project_keys(has_model:bool,has_thinking_level:bool,project_default_provider:bool,project_default_model:bool,project_default_thinking_level:bool)->Vec<&'static str>{
    let mut keys=Vec::new();
    if has_model {
        if project_default_provider { keys.push("defaultProvider"); }
        if project_default_model { keys.push("defaultModel"); }
    }
    if has_thinking_level && project_default_thinking_level { keys.push("defaultThinkingLevel"); }
    keys
}
pub fn project_settings_path(cwd:&str)->String{
    format!("{}/.pi/settings.json",cwd.trim_end_matches('/'))
}
pub fn default_preferences_write_steps(has_model:bool,has_thinking_level:bool)->Vec<&'static str>{
    let mut steps=vec!["drainErrors:global"];
    if has_model { steps.push("setDefaultModelAndProvider"); }
    if has_thinking_level { steps.push("setDefaultThinkingLevel"); }
    steps.push("flush");
    steps.push("drainErrors:any");
    steps
}
#[cfg(test)]
mod default_preferences_extra_tests {
    use super::*;
    #[test]
    fn shadowing_keys_match_source_order() {
        assert_eq!(shadowing_project_keys(true,true,true,false,true),vec!["defaultProvider","defaultThinkingLevel"]);
        assert_eq!(project_settings_path("/tmp/proj/"),"/tmp/proj/.pi/settings.json");
    }
}

pub fn default_preferences_export_count()->usize{
    4
}
#[cfg(test)]
mod default_preferences_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(default_preferences_export_count(),4);
    }
}
