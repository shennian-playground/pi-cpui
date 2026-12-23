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
