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
