//! Translated from pi-web lib/model-scope.ts (model core).

pub const MODEL_SCOPE_MODULE: &str = "model-scope";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_scope_matches_source() {
        assert_eq!(MODEL_SCOPE_MODULE, "model-scope");
    }
}
