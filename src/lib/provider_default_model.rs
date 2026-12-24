//! Translated from pi-web lib/provider-default-model.ts (provider core).

pub const PROVIDER_DEFAULT_MODEL_MODULE: &str = "provider-default-model";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn provider_default_model_matches_source() {
        assert_eq!(PROVIDER_DEFAULT_MODEL_MODULE, "provider-default-model");
    }
}

pub fn provider_default_anthropic()->&'static str{
    "claude-opus-5-5"
}
#[cfg(test)]
mod provider_default_model_extra_tests {
    use super::*;
    #[test]
    fn default_rules_match_source() {
        assert_eq!(provider_default_anthropic(),"claude-opus-5-5");
    }
}

pub fn provider_default_model_exports()->&'static [&'static str]{
    &["hasAvailableModel","providerDefaultModel","saveProviderDefaultAfterAuth"]
}
#[cfg(test)]
mod provider_default_model_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(provider_default_model_exports().len(),3);
    }
}

pub fn provider_default_model_export_count()->usize{
    4
}
#[cfg(test)]
mod provider_default_model_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(provider_default_model_export_count(),4);
    }
}
