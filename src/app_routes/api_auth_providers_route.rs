//! Translated from pi-web app/api/auth/providers/route.ts (route core).
//!
//! GET /api/auth/providers — every provider, with the
//! OAuth and API-key login lists.

/// `ROUTE` mirrors the file's source path.
pub const ROUTE: &str = "app/api/auth/providers/route.ts";

/// `export const dynamic = "force-dynamic"`.
pub const AUTH_PROVIDERS_DYNAMIC: &str = "force-dynamic";

/// The answer body keys, in source order:
/// `{ providers, oauthProviders, apiKeyProviders, providerNames }`.
pub const AUTH_PROVIDERS_RESPONSE_KEYS: [&str; 4] = [
    "providers",
    "oauthProviders",
    "apiKeyProviders",
    "providerNames",
];

/// The answer body: `providers` is the OAuth list, and
/// `providerNames` maps every runtime provider id to its
/// name — not only those with a chat model (the Models
/// sidebar also labels a configured provider with no
/// models, e.g. a classifier-only built-in such as
/// TypeSafe).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AuthProvidersResponse {
    pub providers: Vec<String>,
    pub oauth_providers: Vec<String>,
    pub api_key_providers: Vec<String>,
    pub provider_names: Vec<(String, String)>,
}

/// `Object.fromEntries(inputs.map((provider) => [provider.id, provider.name]))`.
pub fn provider_names(ids: &[&str], names: &[&str]) -> Vec<(String, String)> {
    ids.iter()
        .zip(names.iter())
        .map(|(id, name)| (id.to_string(), name.to_string()))
        .collect()
}

/// `providers` and `oauthProviders` are the same list.
pub fn providers_equal_oauth(response: &AuthProvidersResponse) -> bool {
    response.providers == response.oauth_providers
}

// TODO(untranslated): `buildApiKeyProviderList`/`buildOAuthProviderList`
// (lib/provider-listing.ts), `collectProviderListingInputs`
// (lib/provider-listing-runtime.ts), `getModelRuntimeWithExtensions`
// (lib/model-runtime.ts), and Response.json's serialization.

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn route_matches_source() { assert!(ROUTE.starts_with("app/")); }
    #[test]
    fn body_keys_and_shape() {
        assert_eq!(AUTH_PROVIDERS_RESPONSE_KEYS, ["providers", "oauthProviders", "apiKeyProviders", "providerNames"]);
        let response = AuthProvidersResponse {
            providers: vec!["a".to_string()],
            oauth_providers: vec!["a".to_string()],
            api_key_providers: vec!["b".to_string()],
            provider_names: provider_names(&["a"], &["A"]),
        };
        assert!(providers_equal_oauth(&response));
        assert_eq!(response.provider_names, vec![("a".to_string(), "A".to_string())]);
    }
}
