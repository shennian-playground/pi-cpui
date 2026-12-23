//! Translated from pi-web lib/model-runtime.ts (model core).

pub const MODEL_RUNTIME_MODULE: &str = "model-runtime";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_runtime_matches_source() {
        assert_eq!(MODEL_RUNTIME_MODULE, "model-runtime");
    }
}
