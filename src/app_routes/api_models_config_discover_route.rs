//! Translated from pi-web app/api/models-config/discover/route.ts (route core).
//!
//! POST — ask a provider's own `/models` endpoint what it serves, for the
//! models.json editor's discovery button.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/models-config/discover/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const DISCOVER_DYNAMIC: &str = "force-dynamic";

/// `const DISCOVERY_TIMEOUT_MS = 20_000`.
pub const DISCOVERY_TIMEOUT_MS: u64 = 20_000;

/// `responseText.slice(0, 500)`.
pub const DISCOVERY_ERROR_TEXT_MAX: usize = 500;

/// The error bodies, in source order.
pub const DISCOVER_PROVIDER_NAME: &str = "providerName is required";
pub const DISCOVER_PROVIDER: &str = "provider is required";
pub const DISCOVER_BASE_URL_REQUIRED: &str = "Base URL is required";
pub const DISCOVER_BASE_URL_INVALID: &str = "Base URL is invalid";
pub const DISCOVER_NOT_JSON: &str = "Upstream model list was not valid JSON";
pub const DISCOVER_NO_MODELS: &str = "No models found in the upstream response";

/// `No API key found for "${providerName}"`.
pub fn no_api_key_error(provider_name: &str) -> String {
    format!("No API key found for \"{}\"", provider_name)
}

/// `Upstream returned HTTP ${response.status}` — used when the body is empty.
pub fn upstream_http_error(status: u16) -> String {
    format!("Upstream returned HTTP {}", status)
}

/// The statuses.
pub const DISCOVER_BAD_REQUEST: u16 = 400;
pub const DISCOVER_BAD_GATEWAY: u16 = 502;
pub const DISCOVER_TIMEOUT: u16 = 504;
pub const DISCOVER_ERROR: u16 = 500;

/// The API families the header builder names.
pub const ANTHROPIC_MESSAGES: &str = "anthropic-messages";
pub const GOOGLE_GENERATIVE_AI: &str = "google-generative-ai";
pub const OPENAI_COMPLETIONS: &str = "openai-completions";

/// `typeof body.providerName === "string" ? body.providerName.trim() : ""`.
pub fn discover_provider_name(raw: Option<&str>) -> String {
    raw.map(|name| name.trim().to_string()).unwrap_or_default()
}

/// `typeof body.provider.baseUrl === "string" ? body.provider.baseUrl.trim() : ""`.
pub fn discover_base_url(raw: Option<&str>) -> String {
    raw.map(|url| url.trim().to_string()).unwrap_or_default()
}

/// `typeof body.provider.api === "string" && body.provider.api ? body.provider.api : ""`.
pub fn discover_api(raw: Option<&str>) -> String {
    raw.filter(|api| !api.is_empty()).unwrap_or("").to_string()
}

/// `baseUrl = configuredBaseUrl || auth.baseUrl || ""`.
pub fn discover_effective_base_url(configured: &str, auth: Option<&str>) -> String {
    if !configured.is_empty() {
        return configured.to_string();
    }
    auth.unwrap_or("").to_string()
}

/// `api = configuredApi || auth.api || "openai-completions"`.
pub fn discover_effective_api(configured: &str, auth: Option<&str>) -> String {
    if !configured.is_empty() {
        return configured.to_string();
    }
    match auth {
        Some(api) if !api.is_empty() => api.to_string(),
        _ => OPENAI_COMPLETIONS.to_string(),
    }
}

/// One header the request sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveryHeader {
    pub name: String,
    pub value: String,
}

/// `buildHeaders(api, apiKey, configured)`: the configured headers first, then
/// `Accept: application/json` when no `accept` is present, then the key — the
/// api family decides which header carries it, and a configured header of the
/// same name wins (`Headers` is case-insensitive).
pub fn build_headers(
    api: &str,
    api_key: Option<&str>,
    configured: &[DiscoveryHeader],
) -> Vec<DiscoveryHeader> {
    let has = |headers: &Vec<DiscoveryHeader>, name: &str| {
        headers
            .iter()
            .any(|header| header.name.eq_ignore_ascii_case(name))
    };
    let mut headers: Vec<DiscoveryHeader> = Vec::new();
    if !has(&configured.to_vec(), "accept") {
        headers.push(DiscoveryHeader { name: "Accept".to_string(), value: "application/json".to_string() });
    }
    headers.extend(configured.iter().cloned());
    let api_key = match api_key {
        Some(key) if !key.is_empty() => key,
        _ => return headers,
    };
    if api == ANTHROPIC_MESSAGES {
        if !has(&headers, "x-api-key") {
            headers.push(DiscoveryHeader { name: "x-api-key".to_string(), value: api_key.to_string() });
        }
        if !has(&headers, "anthropic-version") {
            headers.push(DiscoveryHeader {
                name: "anthropic-version".to_string(),
                value: "2023-06-01".to_string(),
            });
        }
    } else if api == GOOGLE_GENERATIVE_AI {
        if !has(&headers, "x-goog-api-key") {
            headers.push(DiscoveryHeader { name: "x-goog-api-key".to_string(), value: api_key.to_string() });
        }
    } else if !has(&headers, "authorization") {
        headers.push(DiscoveryHeader {
            name: "Authorization".to_string(),
            value: format!("Bearer {}", api_key),
        });
    }
    headers
}

/// The POST flow, in source order: ProviderNameRequired (400), ProviderRequired
/// (400), BaseUrlRequired (400, a failing auth resolution without a configured
/// base URL), NoApiKey (400), BaseUrlRequired again, BaseUrlInvalid (400),
/// UpstreamFailure (502), NotJson (502), NoModels (502), Discovered (200),
/// Timeout (504), Failed (500).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscoverDecision {
    ProviderNameRequired,
    ProviderRequired,
    BaseUrlRequired,
    NoApiKey,
    BaseUrlInvalid,
    UpstreamFailure,
    NotJson,
    NoModels,
    Discovered,
    Timeout,
    Failed,
}

pub fn discover_decision(
    provider_name_present: bool,
    provider_is_record: bool,
    auth_resolved: bool,
    configured_base_url_present: bool,
    configured_api_key_present: bool,
    auth_api_key_present: bool,
    base_url_present: bool,
    endpoint_valid: bool,
    response_ok: bool,
    payload_is_json: bool,
    model_count: usize,
    timed_out: bool,
    ok: bool,
) -> DiscoverDecision {
    if !provider_name_present {
        return DiscoverDecision::ProviderNameRequired;
    }
    if !provider_is_record {
        return DiscoverDecision::ProviderRequired;
    }
    // Without a configured Base URL, pi's catalog was the only other source of
    // one; for a custom provider it fails with an error about the placeholder
    // model.
    if !auth_resolved && !configured_base_url_present {
        return DiscoverDecision::BaseUrlRequired;
    }
    if configured_api_key_present && !auth_api_key_present {
        return DiscoverDecision::NoApiKey;
    }
    if !base_url_present {
        return DiscoverDecision::BaseUrlRequired;
    }
    if !endpoint_valid {
        return DiscoverDecision::BaseUrlInvalid;
    }
    if !response_ok {
        return DiscoverDecision::UpstreamFailure;
    }
    if !payload_is_json {
        return DiscoverDecision::NotJson;
    }
    if model_count == 0 {
        return DiscoverDecision::NoModels;
    }
    if timed_out {
        return DiscoverDecision::Timeout;
    }
    if ok {
        DiscoverDecision::Discovered
    } else {
        DiscoverDecision::Failed
    }
}

/// The upstream failure body: `responseText.slice(0, 500) ||
/// "Upstream returned HTTP ${status}"`.
pub fn upstream_failure_error(response_text: &str, status: u16) -> String {
    let head: String = response_text.chars().take(DISCOVERY_ERROR_TEXT_MAX).collect();
    if head.is_empty() {
        upstream_http_error(status)
    } else {
        head
    }
}

/// The answer body: `{ models, endpoint: endpoint.toString() }`.
pub fn discover_body(models: Vec<String>, endpoint: &str) -> (Vec<String>, String) {
    (models, endpoint.to_string())
}

// TODO(untranslated): resolveModelDiscoveryAuth (lib/model-discovery-auth.ts),
// buildModelsListUrl/parseDiscoveredModels (lib/model-discovery.ts),
// fetch/AbortSignal.timeout, isRecord (lib/is-record.ts), errorMessage
// (lib/errors.ts), and NextResponse.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn body_fields() {
        assert_eq!(discover_provider_name(Some(" p ")), "p");
        assert_eq!(discover_provider_name(None), "");
        assert_eq!(discover_base_url(Some(" https://x ")), "https://x");
        assert_eq!(discover_api(Some("")), "");
        assert_eq!(discover_api(Some("anthropic-messages")), "anthropic-messages");
        assert_eq!(discover_effective_base_url("", Some("https://a")), "https://a");
        assert_eq!(discover_effective_base_url("https://c", Some("https://a")), "https://c");
        assert_eq!(discover_effective_base_url("", None), "");
        assert_eq!(discover_effective_api("", None), "openai-completions");
        assert_eq!(discover_effective_api("", Some("anthropic-messages")), "anthropic-messages");
        assert_eq!(discover_effective_api("google-generative-ai", Some("anthropic-messages")), "google-generative-ai");
    }
    #[test]
    fn header_rules() {
        let headers = build_headers(OPENAI_COMPLETIONS, Some("k"), &[]);
        assert_eq!(headers[0].name, "Accept");
        assert_eq!(headers[1], DiscoveryHeader { name: "Authorization".into(), value: "Bearer k".into() });
        // A configured Authorization wins over the bearer token.
        let configured = vec![DiscoveryHeader { name: "authorization".into(), value: "custom".into() }];
        let headers = build_headers(OPENAI_COMPLETIONS, Some("k"), &configured);
        assert_eq!(headers.len(), 2);
        assert_eq!(headers[1].value, "custom");
        let headers = build_headers(ANTHROPIC_MESSAGES, Some("k"), &[]);
        assert_eq!(headers[1], DiscoveryHeader { name: "x-api-key".into(), value: "k".into() });
        assert_eq!(headers[2], DiscoveryHeader { name: "anthropic-version".into(), value: "2023-06-01".into() });
        let headers = build_headers(GOOGLE_GENERATIVE_AI, Some("k"), &[]);
        assert_eq!(headers[1].name, "x-goog-api-key");
        // No key: only the Accept header.
        let headers = build_headers(OPENAI_COMPLETIONS, None, &[]);
        assert_eq!(headers.len(), 1);
        // A configured Accept is kept.
        let configured = vec![DiscoveryHeader { name: "ACCEPT".into(), value: "text/plain".into() }];
        let headers = build_headers(OPENAI_COMPLETIONS, None, &configured);
        assert_eq!(headers.len(), 1);
        assert_eq!(headers[0].value, "text/plain");
    }
    #[test]
    fn decision_order() {
        let d = discover_decision;
        assert_eq!(d(false, true, true, true, false, true, true, true, true, true, 1, false, true), DiscoverDecision::ProviderNameRequired);
        assert_eq!(d(true, false, true, true, false, true, true, true, true, true, 1, false, true), DiscoverDecision::ProviderRequired);
        assert_eq!(d(true, true, false, false, false, true, true, true, true, true, 1, false, true), DiscoverDecision::BaseUrlRequired);
        assert_eq!(d(true, true, false, true, true, false, true, true, true, true, 1, false, true), DiscoverDecision::NoApiKey);
        assert_eq!(d(true, true, true, true, false, true, false, true, true, true, 1, false, true), DiscoverDecision::BaseUrlRequired);
        assert_eq!(d(true, true, true, true, false, true, true, false, true, true, 1, false, true), DiscoverDecision::BaseUrlInvalid);
        assert_eq!(d(true, true, true, true, false, true, true, true, false, true, 1, false, true), DiscoverDecision::UpstreamFailure);
        assert_eq!(d(true, true, true, true, false, true, true, true, true, false, 1, false, true), DiscoverDecision::NotJson);
        assert_eq!(d(true, true, true, true, false, true, true, true, true, true, 0, false, true), DiscoverDecision::NoModels);
        assert_eq!(d(true, true, true, true, false, true, true, true, true, true, 1, false, true), DiscoverDecision::Discovered);
        assert_eq!(d(true, true, true, true, false, true, true, true, true, true, 1, true, true), DiscoverDecision::Timeout);
        assert_eq!(d(true, true, true, true, false, true, true, true, true, true, 1, false, false), DiscoverDecision::Failed);
    }
    #[test]
    fn texts_and_constants() {
        assert_eq!(no_api_key_error("p"), "No API key found for \"p\"");
        assert_eq!(upstream_http_error(500), "Upstream returned HTTP 500");
        assert_eq!(upstream_failure_error("", 500), "Upstream returned HTTP 500");
        assert_eq!(upstream_failure_error(&"x".repeat(600), 500).chars().count(), 500);
        assert_eq!(discover_body(vec!["m".into()], "https://x/models"), (vec!["m".to_string()], "https://x/models".to_string()));
        assert_eq!(DISCOVERY_TIMEOUT_MS, 20_000);
        assert_eq!(DISCOVER_PROVIDER_NAME, "providerName is required");
        assert_eq!(DISCOVER_PROVIDER, "provider is required");
        assert_eq!(DISCOVER_BASE_URL_REQUIRED, "Base URL is required");
        assert_eq!(DISCOVER_BASE_URL_INVALID, "Base URL is invalid");
        assert_eq!(DISCOVER_NOT_JSON, "Upstream model list was not valid JSON");
        assert_eq!(DISCOVER_NO_MODELS, "No models found in the upstream response");
        assert_eq!(DISCOVER_BAD_GATEWAY, 502);
        assert_eq!(DISCOVER_TIMEOUT, 504);
        assert_eq!(DISCOVER_DYNAMIC, "force-dynamic");
    }
}
