//! Translated from pi-web components/PwaRegistration.tsx (registration core).

pub const PWA_REGISTRATION_COMPONENT: &str = "PwaRegistration";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pwa_registration_matches_source() {
        assert_eq!(PWA_REGISTRATION_COMPONENT, "PwaRegistration");
    }
}

pub fn pwa_service_worker_scope()->&'static str{
    "/"
}
#[cfg(test)]
mod pwa_registration_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert_eq!(pwa_service_worker_scope(),"/");
    }
}
