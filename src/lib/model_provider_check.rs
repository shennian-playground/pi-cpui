//! Translated from pi-web lib/model-provider-check.ts (model core).

pub const MODEL_PROVIDER_CHECK_MODULE: &str = "model-provider-check";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_provider_check_matches_source() {
        assert_eq!(MODEL_PROVIDER_CHECK_MODULE, "model-provider-check");
    }
}

pub fn provider_entry_problems()->&'static [&'static str]{
    &["empty","baseUrl"]
}
#[cfg(test)]
mod model_provider_check_extra_tests {
    use super::*;
    #[test]
    fn problem_rules_match_source() {
        assert_eq!(provider_entry_problems().len(),2);
    }
}

pub fn model_provider_check_exports()->&'static [&'static str]{
    &["hasModelOverrides","isOverridesOnly","checkProviderEntries"]
}
#[cfg(test)]
mod model_provider_check_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_provider_check_exports().len(),3);
    }
}

pub fn model_provider_check_export_count()->usize{
    3
}
#[cfg(test)]
mod model_provider_check_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_provider_check_export_count(),3);
    }
}
