//! Translated from pi-web lib/model-onboarding.ts (model core).

pub const MODEL_ONBOARDING_MODULE: &str = "model-onboarding";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_onboarding_matches_source() {
        assert_eq!(MODEL_ONBOARDING_MODULE, "model-onboarding");
    }
}

pub const ONBOARDING_PROVIDER_IDS: [&str;7] = ["openrouter","openai","google","opencode-go","deepseek","kimi-coding","zai-coding-cn"];
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct OnboardingProvider {
    pub id: String,
    pub name: String,
    pub oauth: bool,
    pub api_key: bool,
}
pub fn onboarding_providers(oauth_ids:&[&str],api_key_ids:&[&str],provider_names:&[(&str,&str)])->Vec<OnboardingProvider>{
    ONBOARDING_PROVIDER_IDS.iter().filter_map(|id|{
        let oauth=oauth_ids.contains(id);
        let api_key=api_key_ids.contains(id);
        if !oauth && !api_key { return None; }
        let name=provider_names.iter().find(|(key,_)|key==id).map(|(_,name)|*name).filter(|name|!name.is_empty()).unwrap_or(id);
        Some(OnboardingProvider{id:id.to_string(),name:name.to_string(),oauth,api_key})
    }).collect()
}
pub fn shows_model_onboarding(models_listed:bool,model_count:usize,model_error:bool,missing_cwd:bool,expects_none:bool)->bool{
    if model_error || missing_cwd { return false; }
    if !models_listed { return expects_none; }
    model_count==0
}
pub fn shows_project_placeholder(initial_restored:bool,show_chat:bool,catalog_loaded:bool,has_active_cwd:bool,requested_cwd_is_null:bool,has_recent_projects:bool)->bool{
    if !initial_restored || show_chat || !catalog_loaded { return false; }
    if !has_active_cwd && requested_cwd_is_null && has_recent_projects { return false; }
    true
}
#[cfg(test)]
mod model_onboarding_extra_tests {
    use super::*;
    #[test]
    fn onboarding_rules_match_source() {
        let providers=onboarding_providers(&["openai"],&["deepseek","openai"],&[("openai","OpenAI")]);
        assert_eq!(providers.len(),2);
        assert_eq!(providers[0].id,"openai");
        assert!(providers[0].oauth && providers[0].api_key);
        assert!(!shows_model_onboarding(true,0,true,false,true));
        assert!(shows_model_onboarding(false,5,false,false,true));
        assert!(!shows_project_placeholder(true,false,true,false,true,true));
        assert!(shows_project_placeholder(true,false,true,false,false,false));
    }
}
