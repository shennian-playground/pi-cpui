//! Translated from pi-web app/api/http-proxy/route.ts (route core).
//!
//! GET /api/http-proxy — the saved proxy URL.
//! PUT /api/http-proxy — enable/disable and save it.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/http-proxy/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const HTTP_PROXY_DYNAMIC: &str = "force-dynamic";

/// The 400/403/415 error bodies, in source order.
pub const PROXY_UNTRUSTED: &str = "Untrusted API request";
pub const PROXY_CONTENT_TYPE: &str = "Content-Type must be application/json";
pub const PROXY_INVALID_JSON_BODY: &str = "Invalid JSON body";
pub const PROXY_ENABLED_TYPE: &str = "enabled must be a boolean";
pub const PROXY_REQUIRED: &str = "A proxy URL is required";
pub const PROXY_INVALID: &str = "Invalid proxy URL";

/// The missing/invalid reasons.
pub const PROXY_REQUIRED_REASON: &str = "proxy-required";
pub const PROXY_INVALID_REASON: &str = "invalid-proxy";

/// The catch branch's body: `Invalid JSON in global settings.json`
/// for a SyntaxError, the message for an Error, `String(error)`
/// otherwise, with status 500.
pub const PROXY_SETTINGS_JSON_ERROR: &str = "Invalid JSON in global settings.json";
pub const PROXY_ERROR_STATUS: u16 = 500;

/// `Cache-Control: no-store` on the answer.
pub const PROXY_CACHE_CONTROL: &str = "no-store";

/// `enabled = body.enabled === true` — a
/// non-boolean is refused before it.
pub fn proxy_enabled(body_enabled: Option<bool>) -> Option<bool> {
    body_enabled
}

/// `body.enabled ? parseHttpProxy(body.httpProxy) : undefined`.
/// TODO(untranslated): parseHttpProxy (lib/http-dispatcher.ts,
/// another line's file) — URL parsing and validation.
pub fn proxy_url(enabled: bool, http_proxy: Option<&str>) -> Option<&str> {
    if enabled { http_proxy } else { None }
}

/// `body.enabled && !proxyUrl` → the 400 decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxySaveDecision {
    /// `missing` — a required URL that is absent or blank.
    ProxyRequired,
    /// `invalid` — a URL that does not parse.
    InvalidProxy,
    Ok,
}

pub fn proxy_save_decision(enabled: bool, has_url: bool, url_valid: bool) -> ProxySaveDecision {
    if !enabled {
        return ProxySaveDecision::Ok;
    }
    if !has_url {
        return ProxySaveDecision::ProxyRequired;
    }
    if !url_valid {
        return ProxySaveDecision::InvalidProxy;
    }
    ProxySaveDecision::Ok
}

/// `missing = body.httpProxy == null || (typeof body.httpProxy === "string" && !body.httpProxy.trim())`.
pub fn proxy_missing(http_proxy: Option<&str>) -> bool {
    http_proxy.map(|value| value.trim().is_empty()).unwrap_or(true)
}

/// The answer body: `enabled`, `displayAddress`
/// (display only — the saved URL may include
/// proxy credentials), `sources`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyResponse {
    pub enabled: bool,
    pub display_address: Option<String>,
}

/// `url ? `${url.protocol}//${url.host}` : null` —
/// the display address, credentials dropped.
/// TODO(untranslated): the URL parse itself.
pub fn proxy_display_address(protocol: Option<&str>, host: Option<&str>) -> Option<String> {
    match (protocol, host) {
        (Some(protocol), Some(host)) => Some(format!("{}//{}", protocol, host)),
        _ => None,
    }
}

pub fn proxy_response(enabled: bool, display_address: Option<String>) -> ProxyResponse {
    ProxyResponse { enabled, display_address }
}

/// Whether the URL is stored: `proxyUrl || existsSync(settingsPath)`.
pub fn proxy_store_written(proxy_url: bool, settings_exist: bool) -> bool {
    proxy_url || settings_exist
}

/// `if (proxyUrl) settings.httpProxy = proxyUrl; else delete settings.httpProxy;`
/// — the settings update.
pub fn proxy_settings_value(proxy_url: Option<&str>) -> Option<&str> {
    proxy_url
}

// TODO(untranslated): `getGlobalSettingsPath`/
// `readGlobalSettings`/`updateGlobalSettings`
// (lib/global-settings-file.ts), `resolveHttpProxies`/
// `setHttpProxy` (lib/http-dispatcher.ts), `hasJsonContentType`/
// `isApiRequestAllowed` (lib/request-security.ts), `existsSync`,
// and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn save_decision_in_source_order() {
        assert_eq!(proxy_save_decision(false, false, false), ProxySaveDecision::Ok);
        assert_eq!(proxy_save_decision(true, false, false), ProxySaveDecision::ProxyRequired);
        assert_eq!(proxy_save_decision(true, true, false), ProxySaveDecision::InvalidProxy);
        assert_eq!(proxy_save_decision(true, true, true), ProxySaveDecision::Ok);
    }
    #[test]
    fn missing_detection() {
        assert!(proxy_missing(None));
        assert!(proxy_missing(Some("   ")));
        assert!(!proxy_missing(Some("http://p")));
    }
    #[test]
    fn response_shape() {
        assert_eq!(proxy_display_address(Some("https:"), Some("x.com")), Some("https://x.com".to_string()));
        assert_eq!(proxy_display_address(None, Some("x.com")), None);
        let response = proxy_response(true, None);
        assert!(response.enabled && response.display_address.is_none());
        assert!(proxy_store_written(true, false));
        assert!(proxy_store_written(false, true));
        assert!(!proxy_store_written(false, false));
        assert_eq!(proxy_settings_value(None), None);
        assert_eq!(proxy_url(true, Some("u")), Some("u"));
        assert_eq!(proxy_url(false, Some("u")), None);
    }
    #[test]
    fn constants_from_source() {
        assert_eq!(PROXY_REQUIRED_REASON, "proxy-required");
        assert_eq!(PROXY_INVALID_REASON, "invalid-proxy");
        assert_eq!(PROXY_UNTRUSTED, "Untrusted API request");
        assert_eq!(PROXY_CONTENT_TYPE, "Content-Type must be application/json");
        assert_eq!(PROXY_INVALID_JSON_BODY, "Invalid JSON body");
        assert_eq!(PROXY_ENABLED_TYPE, "enabled must be a boolean");
        assert_eq!(PROXY_REQUIRED, "A proxy URL is required");
        assert_eq!(PROXY_INVALID, "Invalid proxy URL");
        assert_eq!(PROXY_SETTINGS_JSON_ERROR, "Invalid JSON in global settings.json");
        assert_eq!(PROXY_ERROR_STATUS, 500);
        assert_eq!(PROXY_CACHE_CONTROL, "no-store");
        assert_eq!(HTTP_PROXY_DYNAMIC, "force-dynamic");
    }
}
