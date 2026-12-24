//! Translated from pi-web app/api/auth/api-key/[provider]/route.ts (route core).
//!
//! POST /api/auth/api-key/[provider] — store an API key for a
//! provider. llama.cpp takes the router URL and an optional
//! key through its own login.
//! DELETE /api/auth/api-key/[provider] — removes a stored
//! API key.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/auth/api-key/[provider]/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AUTH_API_KEY_DYNAMIC: &str = "force-dynamic";

/// `LLAMA_CPP_PROVIDER_ID` from lib/provider-listing.ts.
/// TODO(untranslated): confirm the value from that file
/// (another line's file).
pub const LLAMA_CPP_PROVIDER_ID: &str = "llama-cpp";

/// The 400 error for a missing or blank key:
/// `apiKey is required`.
pub const API_KEY_REQUIRED_ERROR: &str = "apiKey is required";

/// The 400 error for a llama.cpp router URL that is not
/// http(s): `Enter an http or https llama.cpp router URL`.
pub const LLAMA_ROUTER_URL_ERROR: &str = "Enter an http or https llama.cpp router URL";

/// `${provider} does not support API key login` — thrown
/// when the runtime's provider lacks an API-key login.
pub fn provider_no_api_key_login(provider: &str) -> String {
    format!("{} does not support API key login", provider)
}

/// `${provider} requires interactive authentication setup` —
/// thrown when a select prompt has no api-key/bearer-token
/// option.
pub fn provider_requires_interactive_setup(provider: &str) -> String {
    format!("{} requires interactive authentication setup", provider)
}

/// `${provider} requires additional authentication settings` —
/// thrown for any prompt the stored key cannot answer.
pub fn provider_requires_more_settings(provider: &str) -> String {
    format!("{} requires additional authentication settings", provider)
}

/// `${provider} is authenticated with OAuth, not an API key`
/// — the 409 answer of DELETE on a type mismatch.
pub fn oauth_not_api_key_error(provider: &str) -> String {
    format!("{} is authenticated with OAuth, not an API key", provider)
}

/// The credential type this route stores and removes:
/// `removeStoredCredentialIfType(provider, "api_key")`.
pub const CREDENTIAL_TYPE: &str = "api_key";

/// The llama.cpp router URL's accepted protocols:
/// `["http:", "https:"]`.
pub const LLAMA_ROUTER_PROTOCOLS: [&str; 2] = ["http:", "https:"];

/// `typeof apiKey === "string" && (llama || apiKey.trim() !== "")`
/// — llama.cpp accepts an empty key (its own login may ask).
pub fn api_key_valid(api_key: Option<&str>, llama: bool) -> bool {
    api_key.map(|key| llama || !key.trim().is_empty()).unwrap_or(false)
}

/// `llama && typeof serverUrl === "string" ? URL.parse(serverUrl) : null`
/// — the parsed router URL, else null.
/// TODO(untranslated): URL.parse itself (WHATWG URL).
pub fn llama_router_url(llama: bool, server_url: Option<&str>) -> Option<&str> {
    if llama { server_url } else { None }
}

/// `llama && (!routerUrl || !["http:", "https:"].includes(routerUrl.protocol))`
pub fn llama_router_url_invalid(llama: bool, protocol: Option<&str>) -> bool {
    llama && !LLAMA_ROUTER_PROTOCOLS.contains(&protocol.unwrap_or(""))
}

/// The answer of the `prompt` callback in source order:
/// RouterUrl (a text prompt answered with the router URL),
/// KeyOption (a select prompt answered with the api-key or
/// bearer-token option), SecretOnce (the first secret prompt
/// answered with the trimmed key), MoreSettings (anything
/// else, refused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyPromptDecision {
    RouterUrl,
    KeyOption,
    SecretOnce,
    MoreSettings,
}

pub fn api_key_prompt_decision(
    llama: bool,
    prompt_type: &str,
    has_key_option: bool,
    key_submitted: bool,
) -> ApiKeyPromptDecision {
    if llama && prompt_type == "text" {
        return ApiKeyPromptDecision::RouterUrl;
    }
    if prompt_type == "select" && has_key_option {
        return ApiKeyPromptDecision::KeyOption;
    }
    if prompt_type == "secret" && !key_submitted {
        return ApiKeyPromptDecision::SecretOnce;
    }
    ApiKeyPromptDecision::MoreSettings
}

/// The select prompt's chosen option id: the api-key or
/// bearer-token option, whichever comes first.
pub fn key_option_id<'a>(options: &[&'a str]) -> Option<&'a str> {
    options
        .iter()
        .find(|option| **option == "api-key" || **option == "bearer-token")
        .copied()
}

/// The answer of the prompt: the router URL, the option id,
/// or the trimmed key.
pub fn api_key_prompt_answer(
    decision: ApiKeyPromptDecision,
    router_url: Option<&str>,
    option_id: Option<&str>,
    api_key: &str,
) -> Option<String> {
    match decision {
        ApiKeyPromptDecision::RouterUrl => router_url.map(|url| url.to_string()),
        ApiKeyPromptDecision::KeyOption => option_id.map(|id| id.to_string()),
        ApiKeyPromptDecision::SecretOnce => Some(api_key.trim().to_string()),
        ApiKeyPromptDecision::MoreSettings => None,
    }
}

/// The POST success body: `{ success: true, catalog? }` for
/// llama.cpp, `{ success: true, defaultModel? }` otherwise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiKeySuccessResponse {
    pub success: bool,
    pub catalog: Option<String>,
    pub default_model: Option<String>,
}

/// `provider === LLAMA_CPP_PROVIDER_ID`.
pub fn is_llama_provider(provider: &str) -> bool {
    provider == LLAMA_CPP_PROVIDER_ID
}

/// The DELETE answer's success body.
pub fn api_key_delete_success() -> ApiKeySuccessResponse {
    ApiKeySuccessResponse { success: true, catalog: None, default_model: None }
}

/// The DELETE decision tree: TypeMismatch (409
/// `${provider} is authenticated with OAuth, not an API key`)
/// or Removed (`{ success: true }`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiKeyDeleteDecision {
    TypeMismatch,
    Removed,
}

pub fn api_key_delete_decision(removal_status: Option<&str>) -> ApiKeyDeleteDecision {
    match removal_status {
        Some("type_mismatch") => ApiKeyDeleteDecision::TypeMismatch,
        _ => ApiKeyDeleteDecision::Removed,
    }
}

// TODO(untranslated): `getModelRuntimeWithExtensions` (lib/model-runtime.ts),
// `storeProviderCredential`/`removeStoredCredentialIfType`
// (lib/provider-credential-store.ts), `refreshModelCatalogs`
// (lib/model-catalog-refresh.ts), `hasAvailableModel`/
// `saveProviderDefaultAfterAuth` (lib/provider-default-model.ts),
// `invalidateModelsCache` (lib/models-cache.ts), and
// NextResponse.json's serialization. The catch branch answers
// `{ error: String(error) }` with status 500.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn key_rules_match_source() {
        assert!(api_key_valid(Some("sk-1"), false));
        assert!(api_key_valid(Some("  "), true));
        assert!(!api_key_valid(Some("  "), false));
        assert!(!api_key_valid(None, false));
        assert!(is_llama_provider("llama-cpp"));
    }
    #[test]
    fn llama_url_rules() {
        assert_eq!(llama_router_url(true, Some("http://r")), Some("http://r"));
        assert_eq!(llama_router_url(false, Some("http://r")), None);
        assert!(llama_router_url_invalid(true, None));
        assert!(!llama_router_url_invalid(true, Some("https:")));
        assert!(!llama_router_url_invalid(false, Some("ftp:")));
    }
    #[test]
    fn prompt_decisions_in_source_order() {
        assert_eq!(api_key_prompt_decision(true, "text", false, false), ApiKeyPromptDecision::RouterUrl);
        assert_eq!(api_key_prompt_decision(false, "text", false, false), ApiKeyPromptDecision::MoreSettings);
        assert_eq!(api_key_prompt_decision(false, "select", true, false), ApiKeyPromptDecision::KeyOption);
        assert_eq!(api_key_prompt_decision(false, "select", false, false), ApiKeyPromptDecision::MoreSettings);
        assert_eq!(api_key_prompt_decision(false, "secret", false, false), ApiKeyPromptDecision::SecretOnce);
        assert_eq!(api_key_prompt_decision(false, "secret", false, true), ApiKeyPromptDecision::MoreSettings);
    }
    #[test]
    fn prompt_answers_and_option_pick() {
        assert_eq!(api_key_prompt_answer(ApiKeyPromptDecision::RouterUrl, Some("http://r"), None, "k"), Some("http://r".to_string()));
        assert_eq!(api_key_prompt_answer(ApiKeyPromptDecision::KeyOption, None, Some("bearer-token"), "k"), Some("bearer-token".to_string()));
        assert_eq!(api_key_prompt_answer(ApiKeyPromptDecision::SecretOnce, None, None, "  k  "), Some("k".to_string()));
        assert_eq!(api_key_prompt_answer(ApiKeyPromptDecision::MoreSettings, None, None, "k"), None);
        assert_eq!(key_option_id(&["other", "bearer-token", "api-key"]), Some("bearer-token"));
        assert_eq!(key_option_id(&["other"]), None);
    }
    #[test]
    fn delete_and_errors() {
        assert_eq!(api_key_delete_decision(Some("type_mismatch")), ApiKeyDeleteDecision::TypeMismatch);
        assert_eq!(api_key_delete_decision(None), ApiKeyDeleteDecision::Removed);
        assert_eq!(api_key_delete_success().success, true);
        assert_eq!(provider_no_api_key_login("x"), "x does not support API key login");
        assert_eq!(provider_requires_interactive_setup("x"), "x requires interactive authentication setup");
        assert_eq!(provider_requires_more_settings("x"), "x requires additional authentication settings");
        assert_eq!(oauth_not_api_key_error("x"), "x is authenticated with OAuth, not an API key");
        assert_eq!(API_KEY_REQUIRED_ERROR, "apiKey is required");
        assert_eq!(CREDENTIAL_TYPE, "api_key");
        assert_eq!(LLAMA_ROUTER_PROTOCOLS, ["http:", "https:"]);
        assert_eq!(AUTH_API_KEY_DYNAMIC, "force-dynamic");
    }
}
