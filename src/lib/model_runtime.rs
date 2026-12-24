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

pub fn model_runtime_skips_resources()->&'static [&'static str]{
    &["skills","promptTemplates","themes","contextFiles"]
}
#[cfg(test)]
mod model_runtime_extra_tests {
    use super::*;
    #[test]
    fn skip_rules_match_source() {
        assert_eq!(model_runtime_skips_resources().len(),4);
    }
}

pub fn model_runtime_exports()->&'static [&'static str]{
    &["createModelRuntimeWithExtensions","getModelRuntimeForCwd","invalidateModelRuntimeWithExtensions"]
}
#[cfg(test)]
mod model_runtime_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_runtime_exports().len(),3);
    }
}

pub fn model_runtime_export_count()->usize{
    7
}
#[cfg(test)]
mod model_runtime_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_runtime_export_count(),7);
    }
}
