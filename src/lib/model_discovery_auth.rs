//! Translated from pi-web `lib/model-discovery-auth.ts`: the auth one provider's model discovery
//! talks upstream with.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/model-discovery-auth.ts";

/// The id of the stand-in model written into the temporary models.json, so the runtime resolves the
/// provider without a real model of its own.
pub const DISCOVERY_MODEL_ID: &str = "__pi_web_model_discovery__";

/// `ModelDiscoveryAuth`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ModelDiscoveryAuth {
    pub api_key: Option<String>,
    pub headers: Vec<(String, String)>,
    /// Effective upstream base URL: the models.json value when present, otherwise pi's own provider
    /// catalog. This is what lets discovery work for a provider entry that only lists models and
    /// relies on the built-in endpoint, and for providers that pi ships without a models.json entry
    /// at all.
    pub base_url: Option<String>,
    /// Effective API protocol, needed to build the protocol-correct model list URL.
    pub api: Option<String>,
}

/// `stringRecord()`: the string values of a record, dropping every other type.
pub fn string_record(value: &ConfigValue) -> Vec<(String, String)> {
    let Some(entries) = value.as_object() else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|(key, value)| match value {
            ConfigValue::String(text) => Some((key.clone(), text.clone())),
            _ => None,
        })
        .collect()
}

/// `model.baseUrl?.trim() || undefined`, with JS `||` (an empty result falls through).
fn trimmed(value: Option<&str>) -> Option<String> {
    let text = value?.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

/// The parts of a loaded `ModelRuntime` the resolution reads, composed as pi composes the provider.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryRuntime {
    /// `model.baseUrl`.
    pub model_base_url: Option<String>,
    /// `model.api`.
    pub model_api: Option<String>,
    /// `modelRuntime.getProvider(providerName)?.baseUrl`.
    pub provider_base_url: Option<String>,
    /// `modelRuntime.getModels(providerName)[0]?.api`.
    pub first_model_api: Option<String>,
    /// `await modelRuntime.getAuth(model)`: the resolved credentials, when there are any.
    pub auth: Option<DiscoveryCredentials>,
    /// `modelRuntime.getCompatibilityRequestConfig(model).headers`.
    pub compatibility_headers: ConfigValue,
}

/// `resolved.auth`.
#[derive(Clone, Debug, PartialEq)]
pub struct DiscoveryCredentials {
    pub api_key: Option<String>,
    pub headers: ConfigValue,
}

impl Default for DiscoveryRuntime {
    fn default() -> Self {
        Self {
            model_base_url: None,
            model_api: None,
            provider_base_url: None,
            first_model_api: None,
            auth: None,
            compatibility_headers: ConfigValue::Undefined,
        }
    }
}

impl Default for DiscoveryCredentials {
    fn default() -> Self {
        Self {
            api_key: None,
            headers: ConfigValue::Undefined,
        }
    }
}

/// `resolveModelDiscoveryAuth()`'s second half: the auth for the provider, composed the way pi does.
///
/// `runtime` is what the source builds by writing a temporary models.json holding `provider` plus one
/// model (`DISCOVERY_MODEL_ID`) and creating a `ModelRuntime` from it.
pub fn compose_discovery_auth(runtime: &DiscoveryRuntime) -> ModelDiscoveryAuth {
    // Compose the provider the same way pi does: an entry without a baseUrl or api (built-in
    // provider, or a models-only override) still resolves to the endpoint and protocol pi ships for
    // that provider.
    let base_url = trimmed(runtime.model_base_url.as_deref())
        .or_else(|| trimmed(runtime.provider_base_url.as_deref()));
    let api = runtime
        .model_api
        .clone()
        .or_else(|| runtime.first_model_api.clone());
    match &runtime.auth {
        Some(credentials) => ModelDiscoveryAuth {
            api_key: credentials.api_key.clone(),
            headers: string_record(&credentials.headers),
            base_url,
            api,
        },
        None => ModelDiscoveryAuth {
            api_key: None,
            headers: string_record(&runtime.compatibility_headers),
            base_url,
            api,
        },
    }
}

/// The models.json document the source writes before creating the runtime: the provider entry with
/// its own models replaced by the stand-in model.
pub fn discovery_models_json(provider_name: &str, provider: &ConfigValue) -> ConfigValue {
    let mut entry = provider.entries();
    let models = ConfigValue::Array(vec![ConfigValue::Object(vec![(
        "id".to_string(),
        ConfigValue::String(DISCOVERY_MODEL_ID.to_string()),
    )])]);
    match entry.iter_mut().find(|(key, _)| key == "models") {
        Some(slot) => slot.1 = models,
        None => entry.push(("models".to_string(), models)),
    }
    ConfigValue::Object(vec![(
        "providers".to_string(),
        ConfigValue::Object(vec![(provider_name.to_string(), ConfigValue::Object(entry))]),
    )])
}

/// `resolveModelDiscoveryAuth()`: writes the temporary models.json, loads it with pi's runtime and
/// returns the provider's auth.
///
/// `load` stands in for `mkdtempSync` + `writeFileSync` + `ModelRuntime.create` +
/// `rmSync` (in a `finally`): it receives the document `discovery_models_json()` builds and returns
/// the runtime parts, or pi's load error.
///
/// TODO(untranslated): the temporary directory, `ModelRuntime.create()` and its `getError()`,
/// `getModel()`, `getAuth()` and `getCompatibilityRequestConfig()` are pi's SDK; the crate has no
/// file-system or async support. `load` owns that half.
pub fn resolve_model_discovery_auth(
    provider_name: &str,
    provider: &ConfigValue,
    load: &dyn Fn(&ConfigValue) -> Result<DiscoveryRuntime, String>,
) -> Result<ModelDiscoveryAuth, String> {
    let runtime = load(&discovery_models_json(provider_name, provider))?;
    // `if (!model) throw new Error(...)`: a runtime that found no model has no parts either.
    if runtime.model_base_url.is_none()
        && runtime.model_api.is_none()
        && runtime.provider_base_url.is_none()
        && runtime.first_model_api.is_none()
        && runtime.auth.is_none()
    {
        return Err(format!("Unable to load provider \"{provider_name}\""));
    }
    Ok(compose_discovery_auth(&runtime))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    #[test]
    fn the_string_values_of_a_record_are_kept() {
        let record = object(vec![
            ("Authorization", s("Bearer token")),
            ("X-Retries", ConfigValue::Number(3.0)),
            ("X-Empty", s("")),
        ]);
        assert_eq!(
            string_record(&record),
            vec![
                ("Authorization".to_string(), "Bearer token".to_string()),
                ("X-Empty".to_string(), String::new()),
            ]
        );
        assert!(string_record(&s("nope")).is_empty());
    }

    #[test]
    fn a_resolved_credential_wins_over_the_compatibility_headers() {
        let runtime = DiscoveryRuntime {
            model_base_url: Some("https://acme.invalid/v1".to_string()),
            model_api: Some("openai-completions".to_string()),
            provider_base_url: Some("https://catalog.invalid".to_string()),
            first_model_api: Some("openai-responses".to_string()),
            auth: Some(DiscoveryCredentials {
                api_key: Some("sk-1".to_string()),
                headers: object(vec![("X-Team", s("a"))]),
            }),
            compatibility_headers: object(vec![("X-Compat", s("b"))]),
        };
        let auth = compose_discovery_auth(&runtime);
        assert_eq!(auth.api_key.as_deref(), Some("sk-1"));
        assert_eq!(auth.headers, vec![("X-Team".to_string(), "a".to_string())]);
        assert_eq!(auth.base_url.as_deref(), Some("https://acme.invalid/v1"));
        assert_eq!(auth.api.as_deref(), Some("openai-completions"));
    }

    #[test]
    fn without_a_resolved_credential_the_compatibility_headers_are_used() {
        let runtime = DiscoveryRuntime {
            model_base_url: Some("   ".to_string()),
            model_api: None,
            provider_base_url: Some(" https://catalog.invalid ".to_string()),
            first_model_api: Some("openai-responses".to_string()),
            auth: None,
            compatibility_headers: object(vec![("X-Compat", s("b"))]),
        };
        let auth = compose_discovery_auth(&runtime);
        assert_eq!(auth.api_key, None);
        assert_eq!(auth.headers, vec![("X-Compat".to_string(), "b".to_string())]);
        // A blank model Base URL falls through to pi's catalog, trimmed.
        assert_eq!(auth.base_url.as_deref(), Some("https://catalog.invalid"));
        // The model's api is preferred, else the provider's first model's.
        assert_eq!(auth.api.as_deref(), Some("openai-responses"));
    }

    #[test]
    fn a_provider_without_any_endpoint_has_none() {
        let auth = compose_discovery_auth(&DiscoveryRuntime {
            model_base_url: Some(" ".to_string()),
            provider_base_url: Some(String::new()),
            ..DiscoveryRuntime::default()
        });
        assert_eq!(auth.base_url, None);
        assert_eq!(auth.api, None);
    }

    #[test]
    fn the_temporary_document_replaces_the_providers_models() {
        let document = discovery_models_json(
            "acme",
            &object(vec![
                ("baseUrl", s("https://acme.invalid/v1")),
                (
                    "models",
                    ConfigValue::Array(vec![object(vec![("id", s("fast"))])]),
                ),
            ]),
        );
        assert_eq!(
            document,
            object(vec![(
                "providers",
                object(vec![(
                    "acme",
                    object(vec![
                        ("baseUrl", s("https://acme.invalid/v1")),
                        (
                            "models",
                            ConfigValue::Array(vec![object(vec![("id", s(DISCOVERY_MODEL_ID))])]),
                        ),
                    ])
                )])
            )])
        );
    }

    #[test]
    fn a_provider_the_runtime_cannot_load_is_an_error() {
        let error = resolve_model_discovery_auth("acme", &object(vec![]), &|_| {
            Ok(DiscoveryRuntime::default())
        })
        .unwrap_err();
        assert_eq!(error, "Unable to load provider \"acme\"");
        // pi's own load error is passed through.
        let error = resolve_model_discovery_auth("acme", &object(vec![]), &|_| {
            Err("providers.acme.apiKey: unknown key".to_string())
        })
        .unwrap_err();
        assert_eq!(error, "providers.acme.apiKey: unknown key");
        let auth = resolve_model_discovery_auth("acme", &object(vec![]), &|document| {
            assert_eq!(
                document,
                &object(vec![(
                    "providers",
                    object(vec![("acme", object(vec![(
                        "models",
                        ConfigValue::Array(vec![object(vec![("id", s(DISCOVERY_MODEL_ID))])]),
                    )]))]),
                )])
            );
            Ok(DiscoveryRuntime {
                model_base_url: Some("https://acme.invalid".to_string()),
                ..DiscoveryRuntime::default()
            })
        })
        .unwrap();
        assert_eq!(auth.base_url.as_deref(), Some("https://acme.invalid"));
    }
}
