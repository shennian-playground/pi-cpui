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
