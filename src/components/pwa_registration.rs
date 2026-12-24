//! Translated from pi-web components/PwaRegistration.tsx (registration core).
//!
//! Registers the service worker that makes the page installable: in production
//! only, once the page has loaded, with the app version as the script's query so
//! a new build is picked up.

/// The component's name.
pub const PWA_REGISTRATION_COMPONENT: &str = "PwaRegistration";

/// `NEXT_PUBLIC_APP_VERSION ?? "dev"`.
pub const PWA_APP_VERSION_FALLBACK: &str = "dev";

/// `scope: "/"`.
pub const PWA_SERVICE_WORKER_SCOPE: &str = "/";

/// `updateViaCache: "none"`.
pub const PWA_UPDATE_VIA_CACHE: &str = "none";

/// The worker's script path.
pub const PWA_SERVICE_WORKER_PATH: &str = "/sw.js";

/// The failure log line.
pub const PWA_REGISTER_FAILED: &str = "Failed to register the Pi Web service worker:";

/// The effect returns early outside production or without `serviceWorker` in
/// `navigator`.
pub fn pwa_should_register(is_production: bool, has_service_worker: bool) -> bool {
    is_production && has_service_worker
}

/// `process.env.NEXT_PUBLIC_APP_VERSION ?? "dev"` — an unset variable falls back.
pub fn pwa_app_version(version: Option<&str>) -> &str {
    version.unwrap_or(PWA_APP_VERSION_FALLBACK)
}

/// `/sw.js?v=${encodeURIComponent(appVersion)}`.
pub fn pwa_script_url(app_version: &str) -> String {
    format!("{}?v={}", PWA_SERVICE_WORKER_PATH, encode_uri_component(app_version))
}

/// `encodeURIComponent`: alphanumerics and `-_.!~*'()` stay.
fn encode_uri_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(byte, b'-' | b'_' | b'.' | b'!' | b'~' | b'*' | b'\'' | b'(' | b')')
        {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// What the effect does with the document's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PwaRegisterTiming {
    /// `document.readyState === "complete"`: register now.
    Now,
    /// Otherwise wait for the `load` event, once.
    OnLoad,
}

pub fn pwa_register_timing(ready_state: &str) -> PwaRegisterTiming {
    if ready_state == "complete" {
        PwaRegisterTiming::Now
    } else {
        PwaRegisterTiming::OnLoad
    }
}

/// The listener options: `{ once: true }`.
pub fn pwa_load_listener_once() -> bool {
    true
}

/// The registration options, as the worker is registered with them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PwaRegisterOptions {
    pub scope: &'static str,
    pub update_via_cache: &'static str,
}

pub fn pwa_register_options() -> PwaRegisterOptions {
    PwaRegisterOptions {
        scope: PWA_SERVICE_WORKER_SCOPE,
        update_via_cache: PWA_UPDATE_VIA_CACHE,
    }
}

/// The component renders nothing.
pub fn pwa_registration_renders() -> Option<()> {
    None
}

// TODO(untranslated): the `useEffect`, `navigator.serviceWorker.register` and
// `window.addEventListener("load", …)` — service workers and React effects are
// not translated here.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pwa_registration_matches_source() {
        assert_eq!(PWA_REGISTRATION_COMPONENT, "PwaRegistration");
        assert_eq!(PWA_SERVICE_WORKER_PATH, "/sw.js");
        assert_eq!(PWA_SERVICE_WORKER_SCOPE, "/");
        assert_eq!(PWA_UPDATE_VIA_CACHE, "none");
        assert_eq!(PWA_APP_VERSION_FALLBACK, "dev");
    }
    #[test]
    fn registration_rules() {
        assert!(pwa_should_register(true, true));
        assert!(!pwa_should_register(false, true));
        assert!(!pwa_should_register(true, false));
        assert_eq!(pwa_app_version(Some("1.2.3")), "1.2.3");
        assert_eq!(pwa_app_version(None), "dev");
        assert_eq!(pwa_script_url("1.2.3"), "/sw.js?v=1.2.3");
        assert_eq!(pwa_script_url("a b"), "/sw.js?v=a%20b");
        assert_eq!(pwa_script_url("a+b/c"), "/sw.js?v=a%2Bb%2Fc");
        assert_eq!(pwa_register_timing("complete"), PwaRegisterTiming::Now);
        assert_eq!(pwa_register_timing("loading"), PwaRegisterTiming::OnLoad);
        assert_eq!(pwa_register_timing("interactive"), PwaRegisterTiming::OnLoad);
        assert!(pwa_load_listener_once());
        assert_eq!(
            pwa_register_options(),
            PwaRegisterOptions {
                scope: "/",
                update_via_cache: "none"
            }
        );
        assert_eq!(pwa_registration_renders(), None);
        assert_eq!(PWA_REGISTER_FAILED, "Failed to register the Pi Web service worker:");
    }
}
