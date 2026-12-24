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

/// `NEXT_PUBLIC_APP_VERSION ?? "dev"`.
pub const PWA_APP_VERSION_FALLBACK: &str = "dev";
/// `updateViaCache: "none"`.
pub const PWA_UPDATE_VIA_CACHE: &str = "none";
/// The failure log line.
pub const PWA_REGISTER_FAILED: &str = "Failed to register the Pi Web service worker:";

/// The effect returns early outside production or without
/// `serviceWorker` in `navigator`.
pub fn pwa_should_register(is_production: bool, has_service_worker: bool) -> bool {
    is_production && has_service_worker
}

/// `/sw.js?v=${encodeURIComponent(appVersion)}`.
pub fn pwa_script_url(app_version: Option<&str>) -> String {
    let version = app_version.unwrap_or(PWA_APP_VERSION_FALLBACK);
    format!("/sw.js?v={}", encode_uri_component(version))
}

/// `encodeURIComponent`: alphanumerics and `-_.!~*'()` stay.
fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// `document.readyState === "complete"`: register now, else on `load`.
pub fn pwa_register_when_ready(ready_state: &str) -> PwaRegisterTiming {
    if ready_state == "complete" {
        PwaRegisterTiming::Now
    } else {
        PwaRegisterTiming::OnLoad
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PwaRegisterTiming {
    Now,
    OnLoad,
}
#[cfg(test)]
mod pwa_registration_extra_tests {
    use super::*;
    #[test]
    fn scope_rules_match_source() {
        assert_eq!(pwa_service_worker_scope(),"/");
        assert!(pwa_should_register(true, true));
        assert!(!pwa_should_register(false, true));
        assert!(!pwa_should_register(true, false));
        assert_eq!(pwa_script_url(None), "/sw.js?v=dev");
        assert_eq!(pwa_script_url(Some("1.0 beta")), "/sw.js?v=1.0%20beta");
        assert_eq!(pwa_script_url(Some("a!b")), "/sw.js?v=a!b");
        assert_eq!(pwa_register_when_ready("complete"), PwaRegisterTiming::Now);
        assert_eq!(pwa_register_when_ready("loading"), PwaRegisterTiming::OnLoad);
        assert_eq!(PWA_UPDATE_VIA_CACHE, "none");
    }
}
