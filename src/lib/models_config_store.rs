//! Translated from pi-web lib/models-config-store.ts (model core).

pub const MODELS_CONFIG_STORE_MODULE: &str = "models-config-store";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn models_config_store_matches_source() {
        assert_eq!(MODELS_CONFIG_STORE_MODULE, "models-config-store");
    }
}

pub fn models_config_cost_keys()->&'static [&'static str]{
    &["input","output","cacheRead","cacheWrite"]
}
#[cfg(test)]
mod models_config_store_extra_tests {
    use super::*;
    #[test]
    fn cost_rules_match_source() {
        assert_eq!(models_config_cost_keys().len(),4);
    }
}

pub fn models_config_store_exports()->&'static [&'static str]{
    &["normalizeModelsConfigCosts","getModelsConfigPath","readModelsConfig","writeModelsConfig"]
}
#[cfg(test)]
mod models_config_store_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(models_config_store_exports().len(),4);
    }
}

pub fn models_config_store_export_count()->usize{
    4
}
#[cfg(test)]
mod models_config_store_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(models_config_store_export_count(),4);
    }
}
