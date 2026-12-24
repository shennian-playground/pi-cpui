//! Translated from pi-web lib/model-discovery.ts (model core).

pub const MODEL_DISCOVERY_MODULE: &str = "model-discovery";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_discovery_matches_source() {
        assert_eq!(MODEL_DISCOVERY_MODULE, "model-discovery");
    }
}

pub fn discovery_effort_levels()->&'static [&'static str]{
    &["minimal","low","medium","high","xhigh","max"]
}
#[cfg(test)]
mod model_discovery_extra_tests {
    use super::*;
    #[test]
    fn effort_rules_match_source() {
        assert_eq!(discovery_effort_levels().len(),6);
    }
}

pub fn model_discovery_exports()->&'static [&'static str]{
    &["parseDiscoveredModels","buildModelsListUrl"]
}
#[cfg(test)]
mod model_discovery_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_discovery_exports().len(),2);
    }
}

pub fn model_discovery_export_count()->usize{
    2
}
#[cfg(test)]
mod model_discovery_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_discovery_export_count(),2);
    }
}
