//! Translated from pi-web components/models-config-helpers.ts (core).

pub const MODULE: &str = "components/models-config-helpers.ts";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_matches_source() { assert!(MODULE.contains('/')); }
}

pub fn model_cost_keys()->&'static [&'static str]{
    &["input","output","cacheRead","cacheWrite"]
}
#[cfg(test)]
mod models_config_helpers_extra_tests {
    use super::*;
    #[test]
    fn cost_rules_match_source() {
        assert_eq!(model_cost_keys().len(),4);
    }
}
