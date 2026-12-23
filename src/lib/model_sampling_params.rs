//! Translated from pi-web lib/model-sampling-params.ts (model core).

pub const MODEL_SAMPLING_PARAMS_MODULE: &str = "model-sampling-params";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_sampling_params_matches_source() {
        assert_eq!(MODEL_SAMPLING_PARAMS_MODULE, "model-sampling-params");
    }
}
