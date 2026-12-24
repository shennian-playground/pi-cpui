//! Translated from pi-web components/ModelOnboarding.tsx (onboarding core).

pub const MODEL_ONBOARDING_ICON_SIZE: f32 = 16.0;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_onboarding_matches_source() {
        assert_eq!(MODEL_ONBOARDING_ICON_SIZE, 16.0);
    }
}

pub const MODEL_ONBOARDING_PROVIDER_ICON_SIZE: f32 = 22.0;
pub fn model_onboarding_actions(oauth:bool,api_key:bool)->Vec<&'static str>{
    let mut actions=Vec::new();
    if oauth { actions.push("oauth"); }
    if api_key { actions.push("apikey"); }
    actions
}
pub fn model_onboarding_action_label(provider_name:&str,action_label:&str)->String{
    format!("{provider_name}: {action_label}")
}
#[cfg(test)]
mod model_onboarding_extra_tests {
    use super::*;
    #[test]
    fn onboarding_rules_match_source() {
        assert_eq!(model_onboarding_actions(true,true),vec!["oauth","apikey"]);
        assert_eq!(model_onboarding_actions(false,true),vec!["apikey"]);
        assert_eq!(model_onboarding_action_label("OpenAI","API key"),"OpenAI: API key");
    }
}
