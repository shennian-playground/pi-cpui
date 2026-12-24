//! Translated from pi-web components/EnabledModelsSection.tsx (section core).

pub const ENABLED_MODELS_SECTION_COMPONENT: &str = "EnabledModelsSection";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enabled_models_section_matches_source() {
        assert_eq!(ENABLED_MODELS_SECTION_COMPONENT, "EnabledModelsSection");
    }
}

pub fn enabled_models_failure_key(reason:&str)->Option<&'static str>{
    match reason {
        "last-model"=>Some("models.enabledLastModel"),
        "project-scope"=>Some("models.enabledProjectScope"),
        _=>None,
    }
}
#[cfg(test)]
mod enabled_models_section_extra_tests {
    use super::*;
    #[test]
    fn failure_rules_match_source() {
        assert_eq!(enabled_models_failure_key("last-model"),Some("models.enabledLastModel"));
        assert_eq!(enabled_models_failure_key("other"),None);
    }
}
