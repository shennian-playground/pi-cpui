//! Translated from pi-web `lib/provider-listing.ts`: provider listing for the Models panel.
//!
//! Providers are listed by the auth methods they actually declare, not by a hardcoded id list.
//! Anthropic and GitHub Copilot (and kimi-coding, openrouter, radius, xai) declare both an API key
//! and OAuth; hardcoding them as "OAuth only" hid them from the API-key endpoint, while the OAuth
//! endpoint separately excluded Anthropic, so a configured Anthropic account appeared in neither list
//! (#309). Which providers are dual-auth is a property of the SDK's provider definitions and changes
//! between releases — read it from `auth`, never assume it from an id.

pub const MODULE: &str = "lib/provider-listing.ts";

/// `LLAMA_CPP_PROVIDER_ID`.
pub const LLAMA_CPP_PROVIDER_ID: &str = "llama.cpp";

/// `ProviderCredentialType`: credential kinds pi stores in `auth.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderCredentialType {
    ApiKey,
    OAuth,
}

impl ProviderCredentialType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ApiKey => "api_key",
            Self::OAuth => "oauth",
        }
    }

    pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "api_key" => Some(Self::ApiKey),
            "oauth" => Some(Self::OAuth),
            _ => None,
        }
    }
}

/// `CUSTOM_PROVIDER_SOURCES`: auth status sources that mean "this key comes from models.json".
pub const CUSTOM_PROVIDER_SOURCES: [&str; 2] = ["models_json_key", "models_json_command"];

/// `OAUTH_DISPLAY_NAMES`: friendlier names for OAuth entries whose provider name is not
/// self-explanatory. pi names openai-codex "OpenAI Codex (legacy)": Sign in with ChatGPT on the
/// `openai` provider supersedes it, and both sign in with a ChatGPT account.
pub const OAUTH_DISPLAY_NAMES: [(&str, &str); 2] = [
    ("openai-codex", "ChatGPT Plus/Pro (legacy)"),
    ("github-copilot", "GitHub Copilot"),
];

/// The result of `ModelRuntime.getProviderAuthStatus()`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProviderAuthStatus {
    pub configured: bool,
    pub source: Option<String>,
}

/// `ProviderListingInput`: one provider as the runtime describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderListingInput {
    pub id: String,
    /// Provider display name (`provider.name`).
    pub name: String,
    /// True when the provider declares an API-key login method.
    pub has_api_key_login: bool,
    /// True when the provider declares an OAuth login method.
    pub has_oauth: bool,
    /// Label of the OAuth method, e.g. "Anthropic (Claude Pro/Max)".
    pub oauth_name: Option<String>,
    /// Result of `ModelRuntime.getProviderAuthStatus()`.
    pub status: ProviderAuthStatus,
    /// Type of the credential stored for this provider, when there is one.
    pub credential_type: Option<ProviderCredentialType>,
    pub model_count: usize,
}

/// `ApiKeyProviderListing`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApiKeyProviderListing {
    pub id: String,
    pub display_name: String,
    pub configured: bool,
    pub source: Option<String>,
    /// True when auth.json holds an API key for this provider that does not resolve, e.g. a failing
    /// `!command` key: pi reports it as not configured, yet it owns the provider until removed (pi's
    /// `/login` shows "stored key did not resolve").
    pub unresolved: bool,
    pub model_count: usize,
    /// True when the same provider can also be authenticated with OAuth.
    pub supports_oauth: bool,
}

/// `OAuthProviderListing`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OAuthProviderListing {
    pub id: String,
    pub name: String,
    pub uses_callback_server: bool,
    pub logged_in: bool,
    /// True when the same provider can also be authenticated with an API key.
    pub supports_api_key: bool,
}

/// `dedupeById()`: the first entry of each id.
pub fn dedupe_by_id(providers: &[ProviderListingInput]) -> Vec<ProviderListingInput> {
    let mut seen: Vec<String> = Vec::new();
    let mut result = Vec::new();
    for provider in providers {
        if seen.contains(&provider.id) {
            continue;
        }
        seen.push(provider.id.clone());
        result.push(provider.clone());
    }
    result
}

/// Providers that can be authenticated with an API key.
///
/// Custom `models.json` providers are excluded because the Models panel already renders them from
/// `models.json` itself. A provider currently authenticated with an OAuth credential is reported as
/// not configured here, so it is listed once — in the OAuth list — instead of twice.
pub fn build_api_key_provider_list(
    providers: &[ProviderListingInput],
) -> Vec<ApiKeyProviderListing> {
    let mut result = Vec::new();
    for provider in dedupe_by_id(providers) {
        if !provider.has_api_key_login {
            continue;
        }
        if let Some(source) = &provider.status.source {
            if CUSTOM_PROVIDER_SOURCES.contains(&source.as_str()) {
                continue;
            }
        }
        let configured =
            provider.status.configured && provider.credential_type != Some(ProviderCredentialType::OAuth);
        // pi reports a stored credential that does not resolve as
        // `{ configured: false, source: "stored" }` (pi #12164).
        let unresolved = !provider.status.configured
            && provider.status.source.as_deref() == Some("stored")
            && provider.credential_type == Some(ProviderCredentialType::ApiKey);
        result.push(ApiKeyProviderListing {
            id: provider.id.clone(),
            display_name: provider.name.clone(),
            configured,
            source: if configured {
                provider.status.source.clone()
            } else {
                None
            },
            unresolved,
            model_count: provider.model_count,
            supports_oauth: provider.has_oauth,
        });
    }
    result
}

/// Providers that can be authenticated with OAuth.
pub fn build_oauth_provider_list(providers: &[ProviderListingInput]) -> Vec<OAuthProviderListing> {
    let mut result = Vec::new();
    for provider in dedupe_by_id(providers) {
        if !provider.has_oauth {
            continue;
        }
        let display = OAUTH_DISPLAY_NAMES
            .iter()
            .find(|(id, _)| *id == provider.id)
            .map(|(_, name)| (*name).to_string())
            .or_else(|| provider.oauth_name.clone())
            .unwrap_or_else(|| provider.name.clone());
        result.push(OAuthProviderListing {
            id: provider.id.clone(),
            name: display,
            uses_callback_server: false,
            logged_in: provider.credential_type == Some(ProviderCredentialType::OAuth),
            supports_api_key: provider.has_api_key_login,
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(id: &str) -> ProviderListingInput {
        ProviderListingInput {
            id: id.to_string(),
            name: format!("{id} name"),
            has_api_key_login: true,
            has_oauth: false,
            oauth_name: None,
            status: ProviderAuthStatus::default(),
            credential_type: None,
            model_count: 0,
        }
    }

    fn status(configured: bool, source: Option<&str>) -> ProviderAuthStatus {
        ProviderAuthStatus {
            configured,
            source: source.map(|source| source.to_string()),
        }
    }

    #[test]
    fn a_configured_api_key_provider_carries_its_source() {
        let mut entry = provider("acme");
        entry.status = status(true, Some("auth_json"));
        entry.model_count = 3;
        let list = build_api_key_provider_list(&[entry]);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "acme");
        assert_eq!(list[0].display_name, "acme name");
        assert!(list[0].configured);
        assert_eq!(list[0].source.as_deref(), Some("auth_json"));
        assert!(!list[0].unresolved);
        assert_eq!(list[0].model_count, 3);
        assert!(!list[0].supports_oauth);
    }

    #[test]
    fn a_models_json_provider_is_not_listed_here() {
        for source in ["models_json_key", "models_json_command"] {
            let mut entry = provider("acme");
            entry.status = status(true, Some(source));
            assert!(build_api_key_provider_list(&[entry]).is_empty(), "{source}");
        }
        // Any other source is listed.
        let mut entry = provider("acme");
        entry.status = status(true, Some("stored"));
        assert_eq!(build_api_key_provider_list(&[entry]).len(), 1);
    }

    #[test]
    fn a_provider_authenticated_with_oauth_is_not_configured_here() {
        let mut entry = provider("anthropic");
        entry.has_oauth = true;
        entry.oauth_name = Some("Anthropic (Claude Pro/Max)".to_string());
        entry.status = status(true, Some("auth_json"));
        entry.credential_type = Some(ProviderCredentialType::OAuth);
        let api_keys = build_api_key_provider_list(&[entry.clone()]);
        assert_eq!(api_keys.len(), 1);
        assert!(!api_keys[0].configured);
        assert_eq!(api_keys[0].source, None, "the source goes with `configured`");
        assert!(api_keys[0].supports_oauth);
        let oauth = build_oauth_provider_list(&[entry]);
        assert_eq!(oauth.len(), 1);
        assert!(oauth[0].logged_in);
        assert!(oauth[0].supports_api_key);
    }

    #[test]
    fn a_stored_api_key_that_does_not_resolve_is_flagged() {
        let mut entry = provider("acme");
        entry.status = status(false, Some("stored"));
        entry.credential_type = Some(ProviderCredentialType::ApiKey);
        let list = build_api_key_provider_list(&[entry]);
        assert!(list[0].unresolved);
        assert!(!list[0].configured);
        // The flag needs all three parts of the signature.
        for entry in [
            {
                let mut entry = provider("acme");
                entry.status = status(false, Some("stored"));
                entry
            },
            {
                let mut entry = provider("acme");
                entry.status = status(false, Some("env"));
                entry.credential_type = Some(ProviderCredentialType::ApiKey);
                entry
            },
            {
                let mut entry = provider("acme");
                entry.status = status(true, Some("stored"));
                entry.credential_type = Some(ProviderCredentialType::ApiKey);
                entry
            },
        ] {
            assert!(!build_api_key_provider_list(&[entry])[0].unresolved);
        }
    }

    #[test]
    fn oauth_entries_get_their_friendlier_names() {
        let mut codex = provider("openai-codex");
        codex.has_oauth = true;
        codex.oauth_name = Some("OpenAI Codex (legacy)".to_string());
        let mut copilot = provider("github-copilot");
        copilot.has_oauth = true;
        let mut acme = provider("acme");
        acme.has_oauth = true;
        acme.oauth_name = Some("Acme OAuth".to_string());
        let mut plain = provider("plain");
        plain.has_oauth = true;
        let list = build_oauth_provider_list(&[codex, copilot, acme, plain]);
        let names: Vec<&str> = list.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "ChatGPT Plus/Pro (legacy)",
                "GitHub Copilot",
                "Acme OAuth",
                "plain name"
            ]
        );
        assert!(list.iter().all(|entry| !entry.uses_callback_server));
        assert!(list.iter().all(|entry| !entry.logged_in));
    }

    #[test]
    fn a_provider_that_declares_neither_method_is_listed_in_neither() {
        let mut entry = provider("acme");
        entry.has_api_key_login = false;
        assert!(build_api_key_provider_list(&[entry.clone()]).is_empty());
        assert!(build_oauth_provider_list(&[entry]).is_empty());
    }

    #[test]
    fn a_provider_is_listed_once() {
        let mut first = provider("acme");
        first.status = status(true, Some("auth_json"));
        let mut second = provider("acme");
        second.status = status(false, None);
        let list = build_api_key_provider_list(&[first, second]);
        assert_eq!(list.len(), 1);
        assert!(list[0].configured, "the first entry wins");
        assert_eq!(dedupe_by_id(&[]).len(), 0);
    }

    #[test]
    fn the_constants_are_the_sources() {
        assert_eq!(LLAMA_CPP_PROVIDER_ID, "llama.cpp");
        assert_eq!(ProviderCredentialType::ApiKey.as_str(), "api_key");
        assert_eq!(ProviderCredentialType::OAuth.as_str(), "oauth");
        assert_eq!(
            ProviderCredentialType::from_str("oauth"),
            Some(ProviderCredentialType::OAuth)
        );
        assert_eq!(ProviderCredentialType::from_str("token"), None);
        assert_eq!(OAUTH_DISPLAY_NAMES.len(), 2);
        assert_eq!(CUSTOM_PROVIDER_SOURCES.len(), 2);
    }
}

