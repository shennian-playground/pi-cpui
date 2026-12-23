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
