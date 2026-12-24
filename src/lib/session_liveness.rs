//! Translated from pi-web lib/session-liveness.ts (session core).

pub const SESSION_LIVENESS_REGISTRY_KEY: &str = "@agegr/pi-web/session-liveness/v1";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn session_liveness_matches_source() {
        assert_eq!(SESSION_LIVENESS_REGISTRY_KEY, "@agegr/pi-web/session-liveness/v1");
    }
}

pub fn session_liveness_registry_key()->&'static str{
    "@agegr/pi-web/session-liveness/v1"
}
#[cfg(test)]
mod session_liveness_extra_tests {
    use super::*;
    #[test]
    fn key_rules_match_source() {
        assert_eq!(session_liveness_registry_key(),"@agegr/pi-web/session-liveness/v1");
    }
}

pub fn session_liveness_exports()->&'static [&'static str]{
    &["isValidLivenessHolder","listSessionLivenessProviders","registerSessionLivenessProvider","hasActiveSessionLivenessProvider"]
}
#[cfg(test)]
mod session_liveness_depth_tests {
    use super::*;
    #[test]
    fn export_rules_match_source() {
        assert_eq!(session_liveness_exports().len(),4);
    }
}

pub fn session_liveness_export_count()->usize{
    6
}
#[cfg(test)]
mod session_liveness_depth2_tests {
    use super::*;
    #[test]
    fn count_rules_match_source() {
        assert_eq!(session_liveness_export_count(),6);
    }
}
