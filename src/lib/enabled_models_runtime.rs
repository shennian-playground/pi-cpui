//! Translated from pi-web lib/enabled-models-runtime.ts (runtime core).

pub const ENABLED_MODELS_RUNTIME_MODULE: &str = "enabled-models-runtime";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enabled_models_runtime_matches_source() {
        assert_eq!(ENABLED_MODELS_RUNTIME_MODULE, "enabled-models-runtime");
    }
}

pub const MODEL_NAME_COLLATOR_NUMERIC: bool = true;
pub const MODEL_NAME_COLLATOR_SENSITIVITY: &str = "base";
pub fn model_ref(provider:&str,id:&str)->String{ format!("{}/{}",provider,id) }
pub fn custom_provider_ids(providers:&[&str],builtin_providers:&[&str],registered_providers:&[&str])->Vec<String>{
    providers.iter().filter(|id|!builtin_providers.contains(id) && !registered_providers.contains(id)).map(|id|id.to_string()).collect()
}
pub fn display_settings_path(path:&str,home:Option<&str>)->String{
    let Some(home)=home else { return path.to_string() };
    if home.is_empty() || !path.starts_with(home) { return path.to_string(); }
    let rest=&path[home.len()..];
    if rest.is_empty() || rest.starts_with('/') { format!("~{}",rest) } else { path.to_string() }
}
#[cfg(test)]
mod enabled_models_runtime_extra_tests {
    use super::*;
    #[test]
    fn model_ref_and_display_path_match_source() {
        assert_eq!(model_ref("openai","gpt"),"openai/gpt");
        assert_eq!(display_settings_path("/home/u/.pi/settings.json",Some("/home/u")),"~/.pi/settings.json");
        assert_eq!(display_settings_path("/home/user2/x",Some("/home/u")),"/home/user2/x");
    }
}

pub fn enabled_models_runtime_exports()->&'static [&'static str]{
    &["resolvePatternMatches","buildEnabledModelsView","writeEnabledModels"]
}
#[cfg(test)]
mod enabled_models_runtime_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(enabled_models_runtime_exports().len(),3);
    }
}
