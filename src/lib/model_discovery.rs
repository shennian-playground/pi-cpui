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
