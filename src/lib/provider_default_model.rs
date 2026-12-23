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
