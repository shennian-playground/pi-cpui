//! Translated from pi-web `lib/provider-listing-runtime.ts`: the adapter between `ModelRuntime` and
//! the pure listing helpers in `lib/provider-listing.ts`.

use crate::lib::provider_listing::{
    ProviderAuthStatus, ProviderCredentialType, ProviderListingInput,
};

pub const MODULE: &str = "lib/provider-listing-runtime.ts";

/// One model as `ModelRuntime.getModels()` describes it; only its provider is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderRuntimeModel {
    pub provider: String,
}

/// `provider.auth`: which login methods the provider declares.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProviderRuntimeAuth {
    /// `Boolean(provider.auth.apiKey?.login)`.
    pub api_key_login: bool,
    /// `Boolean(provider.auth.oauth)`.
    pub oauth: bool,
    /// `provider.auth.oauth?.name`.
    pub oauth_name: Option<String>,
}

/// One provider as `ModelRuntime.getProviders()` describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderRuntimeProvider {
    pub id: String,
    pub name: String,
    pub auth: ProviderRuntimeAuth,
}

/// One entry of `ModelRuntime.listCredentials()`; only `providerId` and `type` are read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredCredential {
    pub provider_id: String,
    /// `credential.type`, as pi writes it (`api_key`, `oauth`, …).
    pub kind: String,
}

/// The `ModelRuntime` surface `collectProviderListingInputs()` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderRuntimeSnapshot {
    pub models: Vec<ProviderRuntimeModel>,
    /// `listCredentials()`: `Err` when auth.json cannot be read.
    pub credentials: Result<Vec<StoredCredential>, String>,
    pub providers: Vec<ProviderRuntimeProvider>,
}

impl Default for ProviderRuntimeSnapshot {
    fn default() -> Self {
        Self {
            models: Vec::new(),
            credentials: Ok(Vec::new()),
            providers: Vec::new(),
        }
    }
}

/// The credential type stored for each provider, skipping kinds pi does not store.
pub fn credential_types(
    credentials: &[StoredCredential],
) -> Vec<(String, ProviderCredentialType)> {
    let mut types: Vec<(String, ProviderCredentialType)> = Vec::new();
    for credential in credentials {
        let Some(kind) = ProviderCredentialType::from_str(&credential.kind) else {
            continue;
        };
        // A Map: the last entry of a provider wins.
        match types.iter_mut().find(|(id, _)| *id == credential.provider_id) {
            Some(slot) => slot.1 = kind,
            None => types.push((credential.provider_id.clone(), kind)),
        }
    }
    types
}

/// `collectProviderListingInputs()`: one input per provider, in the runtime's order.
///
/// `auth_status` is `modelRuntime.getProviderAuthStatus()`, called per provider.
pub fn collect_provider_listing_inputs(
    snapshot: &ProviderRuntimeSnapshot,
    auth_status: &dyn Fn(&str) -> ProviderAuthStatus,
) -> Vec<ProviderListingInput> {
    let types = match &snapshot.credentials {
        Ok(credentials) => credential_types(credentials),
        // A damaged auth.json must not empty the provider list; fall back to the per-provider auth
        // status only.
        Err(_) => Vec::new(),
    };
    snapshot
        .providers
        .iter()
        .map(|provider| ProviderListingInput {
            id: provider.id.clone(),
            name: provider.name.clone(),
            has_api_key_login: provider.auth.api_key_login,
            has_oauth: provider.auth.oauth,
            oauth_name: provider.auth.oauth_name.clone(),
            status: auth_status(&provider.id),
            credential_type: types
                .iter()
                .find(|(id, _)| *id == provider.id)
                .map(|(_, kind)| *kind),
            model_count: snapshot
                .models
                .iter()
                .filter(|model| model.provider == provider.id)
                .count(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn provider(id: &str, api_key_login: bool, oauth: bool) -> ProviderRuntimeProvider {
        ProviderRuntimeProvider {
            id: id.to_string(),
            name: format!("{id} name"),
            auth: ProviderRuntimeAuth {
                api_key_login,
                oauth,
                oauth_name: oauth.then(|| format!("{id} OAuth")),
            },
        }
    }

    fn models(providers: &[&str]) -> Vec<ProviderRuntimeModel> {
        providers
            .iter()
            .map(|provider| ProviderRuntimeModel {
                provider: (*provider).to_string(),
            })
            .collect()
    }

    fn no_auth(_id: &str) -> ProviderAuthStatus {
        ProviderAuthStatus::default()
    }

    #[test]
    fn each_provider_becomes_an_input() {
        let snapshot = ProviderRuntimeSnapshot {
            models: models(&["acme", "acme", "other"]),
            credentials: Ok(vec![StoredCredential {
                provider_id: "acme".to_string(),
                kind: "oauth".to_string(),
            }]),
            providers: vec![provider("acme", true, true), provider("other", false, false)],
        };
        let inputs = collect_provider_listing_inputs(&snapshot, &no_auth);
        assert_eq!(inputs.len(), 2);
        assert_eq!(inputs[0].id, "acme");
        assert_eq!(inputs[0].name, "acme name");
        assert!(inputs[0].has_api_key_login);
        assert!(inputs[0].has_oauth);
        assert_eq!(inputs[0].oauth_name.as_deref(), Some("acme OAuth"));
        assert_eq!(inputs[0].credential_type, Some(ProviderCredentialType::OAuth));
        assert_eq!(inputs[0].model_count, 2);
        assert_eq!(inputs[1].model_count, 1);
        assert_eq!(inputs[1].oauth_name, None);
        assert_eq!(inputs[1].credential_type, None);
        assert_eq!(inputs[1].status, ProviderAuthStatus::default());
    }

    #[test]
    fn a_damaged_auth_json_only_loses_the_credential_types() {
        let snapshot = ProviderRuntimeSnapshot {
            models: models(&["acme"]),
            credentials: Err("auth.json is not valid JSON".to_string()),
            providers: vec![provider("acme", true, false)],
        };
        let inputs = collect_provider_listing_inputs(&snapshot, &|id| ProviderAuthStatus {
            configured: true,
            source: Some(format!("{id}-source")),
        });
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].credential_type, None);
        assert_eq!(inputs[0].status.source.as_deref(), Some("acme-source"));
        assert_eq!(inputs[0].model_count, 1);
    }

    #[test]
    fn a_credential_type_pi_does_not_store_is_ignored() {
        let credentials = vec![
            StoredCredential {
                provider_id: "acme".to_string(),
                kind: "api_key".to_string(),
            },
            StoredCredential {
                provider_id: "acme".to_string(),
                kind: "oauth".to_string(),
            },
            StoredCredential {
                provider_id: "other".to_string(),
                kind: "token".to_string(),
            },
        ];
        let types = credential_types(&credentials);
        assert_eq!(types.len(), 1, "the unknown kind adds nothing");
        assert_eq!(types[0].0, "acme");
        assert_eq!(types[0].1, ProviderCredentialType::OAuth, "the last wins");
    }
}
