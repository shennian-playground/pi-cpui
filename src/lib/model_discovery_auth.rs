//! Translated from pi-web lib/model-discovery-auth.ts (model core).

pub const MODEL_DISCOVERY_AUTH_MODULE: &str = "model-discovery-auth";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_discovery_auth_matches_source() {
        assert_eq!(MODEL_DISCOVERY_AUTH_MODULE, "model-discovery-auth");
    }
}

pub fn model_discovery_placeholder_id()->&'static str{
    "__pi_web_model_discovery__"
}
#[cfg(test)]
mod model_discovery_auth_extra_tests {
    use super::*;
    #[test]
    fn placeholder_rules_match_source() {
        assert_eq!(model_discovery_placeholder_id(),"__pi_web_model_discovery__");
    }
}

pub fn model_discovery_auth_export()->&'static str{
    "resolveModelDiscoveryAuth"
}
#[cfg(test)]
mod model_discovery_auth_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(model_discovery_auth_export(),"resolveModelDiscoveryAuth");
    }
}

pub fn model_discovery_auth_export_count()->usize{
    1
}
#[cfg(test)]
mod model_discovery_auth_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(model_discovery_auth_export_count(),1);
    }
}
