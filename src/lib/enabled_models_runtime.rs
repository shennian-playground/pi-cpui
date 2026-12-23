//! Translated from pi-web lib/enabled-models-runtime.ts (runtime core).

pub const ENABLED_MODELS_RUNTIME_MODULE: &str = "enabled-models-runtime";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enabled_models_runtime_matches_source() {
        assert_eq!(ENABLED_MODELS_RUNTIME_MODULE, "enabled-models-runtime");
    }
}
