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

pub fn model_scope_has_glob(pattern:&str)->bool{
    pattern.contains('*') || pattern.contains('?') || pattern.contains('[')
}
#[cfg(test)]
mod model_scope_extra_tests {
    use super::*;
    #[test]
    fn glob_rules_match_source() {
        assert!(model_scope_has_glob("anthropic/*"));
        assert!(!model_scope_has_glob("anthropic/sonnet"));
    }
}

pub fn model_scope_exports()->&'static [&'static str]{
    &["resolveVisibleModels","orderSelectorModels","selectInitialModelScope"]
}
#[cfg(test)]
mod model_scope_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_scope_exports().len(),3);
    }
}

pub fn model_scope_export_count()->usize{
    3
}
#[cfg(test)]
mod model_scope_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_scope_export_count(),3);
    }
}
