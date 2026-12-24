//! Translated from pi-web `lib/model-provider-check.ts`: the client/server check of the models.json
//! provider entries Settings › Models saves. pi composes every provider when it loads models.json; an
//! entry that breaks one of its rules loses that provider and shows in every chat's model error
//! banner, while the others keep working (#1353). Only the rules an entry breaks on its own are
//! mirrored (the top of `applyModelsJson()` in pi-coding-agent's provider-composer.js); what depends
//! on pi's catalog, such as a custom model's inherited Base URL, is left to pi's own report.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/model-provider-check.ts";

/// `ProviderEntryProblem`: which rule the entry breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderEntryProblem {
    /// No Base URL and no model.
    Empty,
    /// An `oauth` entry without a Base URL.
    BaseUrl,
}

impl ProviderEntryProblem {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::BaseUrl => "baseUrl",
        }
    }

    /// `PROBLEM_MESSAGES[problem](provider)`.
    pub fn message(self, provider: &str) -> String {
        match self {
            Self::Empty => {
                format!("Provider {provider} needs a Base URL or at least one model")
            }
            Self::BaseUrl => format!("Provider {provider} needs a Base URL"),
        }
    }
}

/// `ProviderEntryError`: `provider` is the entry's id, so a refused save can select it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderEntryError {
    pub provider: String,
    pub problem: ProviderEntryProblem,
}

impl ProviderEntryError {
    pub fn new(provider: &str, problem: ProviderEntryProblem) -> Self {
        Self {
            provider: provider.to_string(),
            problem,
        }
    }

    pub fn message(&self) -> String {
        self.problem.message(&self.provider)
    }
}

/// `OVERRIDE_FIELDS`: the maps of built-in model overrides an entry may hold.
pub const OVERRIDE_FIELDS: [&str; 3] = [
    "modelOverrides",
    "imageModelOverrides",
    "classifierModelOverrides",
];

/// Whether the entry overrides any built-in model; an empty map overrides nothing.
pub fn has_model_overrides(entry: &ConfigValue) -> bool {
    OVERRIDE_FIELDS.iter().any(|field| {
        entry
            .get(field)
            .and_then(|overrides| overrides.as_object().map(|entries| !entries.is_empty()))
            .unwrap_or(false)
    })
}

/// Whether the entry holds model overrides and nothing else: it belongs to its managed provider. An
/// empty override map overrides nothing and pi refuses it, so that entry stays a listed custom
/// provider Save can select to be deleted (#1353).
pub fn is_overrides_only(entry: &ConfigValue) -> bool {
    has_model_overrides(entry)
        && entry
            .as_object()
            .map(|entries| {
                entries
                    .iter()
                    .all(|(key, _)| OVERRIDE_FIELDS.contains(&key.as_str()))
            })
            .unwrap_or(false)
}

/// The store drops models with a blank id before writing, so pi never sees them.
pub fn is_written_model(model: &ConfigValue) -> bool {
    if model.as_object().is_none() {
        return true;
    }
    match model.get("id") {
        Some(ConfigValue::String(id)) => !id.trim().is_empty(),
        _ => true,
    }
}

fn truthy(entry: &ConfigValue, key: &str) -> bool {
    match entry.get(key) {
        None | Some(ConfigValue::Undefined) | Some(ConfigValue::Null) => false,
        Some(ConfigValue::Bool(value)) => *value,
        Some(ConfigValue::Number(number)) => *number != 0.0 && !number.is_nan(),
        Some(ConfigValue::String(text)) => !text.is_empty(),
        Some(ConfigValue::Array(_)) | Some(ConfigValue::Object(_)) => true,
    }
}

/// Throws a `ProviderEntryError` for the first provider entry pi would refuse to load.
pub fn check_provider_entries(config: &ConfigValue) -> Result<(), ProviderEntryError> {
    let Some(ConfigValue::Object(providers)) = config.get("providers") else {
        return Ok(());
    };
    for (provider_id, entry) in providers {
        // Anything else fails pi's schema, which models.json readers report on their own.
        if entry.as_object().is_none() {
            continue;
        }
        if truthy(entry, "oauth") && !truthy(entry, "baseUrl") {
            return Err(ProviderEntryError::new(provider_id, ProviderEntryProblem::BaseUrl));
        }
        let has_models = match entry.get("models") {
            Some(ConfigValue::Array(models)) => models.iter().any(is_written_model),
            _ => false,
        };
        if !has_models
            && !truthy(entry, "baseUrl")
            && !truthy(entry, "headers")
            && !truthy(entry, "compat")
            && !has_model_overrides(entry)
            && !truthy(entry, "apiKey")
            && !truthy(entry, "oauth")
            && entry.get("authHeader").is_none()
        {
            return Err(ProviderEntryError::new(provider_id, ProviderEntryProblem::Empty));
        }
    }
    Ok(())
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

    fn config(entry: ConfigValue) -> ConfigValue {
        object(vec![("providers", object(vec![("acme", entry)]))])
    }

    #[test]
    fn an_oauth_entry_needs_a_base_url() {
        let error = check_provider_entries(&config(object(vec![(
            "oauth",
            object(vec![("name", s("acme"))]),
        )])))
        .unwrap_err();
        assert_eq!(error.provider, "acme");
        assert_eq!(error.problem, ProviderEntryProblem::BaseUrl);
        assert_eq!(error.message(), "Provider acme needs a Base URL");
        // With one, the entry is fine.
        assert!(check_provider_entries(&config(object(vec![
            ("oauth", object(vec![("name", s("acme"))])),
            ("baseUrl", s("https://acme.invalid/v1")),
        ])))
        .is_ok());
    }

    #[test]
    fn an_empty_entry_is_refused() {
        let error = check_provider_entries(&config(object(vec![("name", s("Acme"))]))).unwrap_err();
        assert_eq!(error.problem, ProviderEntryProblem::Empty);
        assert_eq!(
            error.message(),
            "Provider acme needs a Base URL or at least one model"
        );
        assert_eq!(ProviderEntryProblem::Empty.as_str(), "empty");
    }

    #[test]
    fn any_of_the_entrys_own_fields_makes_it_loadable() {
        for entry in [
            object(vec![("baseUrl", s("https://acme.invalid/v1"))]),
            object(vec![("headers", object(vec![("X-Key", s("v"))]))]),
            object(vec![("compat", object(vec![]))]),
            object(vec![("apiKey", s("k"))]),
            object(vec![("authHeader", ConfigValue::Bool(true))]),
            object(vec![("authHeader", ConfigValue::Bool(false))]),
            object(vec![(
                "models",
                ConfigValue::Array(vec![object(vec![("id", s("fast"))])]),
            )]),
            object(vec![(
                "modelOverrides",
                object(vec![("fast", object(vec![]))]),
            )]),
        ] {
            assert!(
                check_provider_entries(&config(entry.clone())).is_ok(),
                "{entry:?}"
            );
        }
    }

    #[test]
    fn a_model_with_a_blank_id_is_not_a_model() {
        assert!(is_written_model(&object(vec![("id", s("fast"))])));
        assert!(!is_written_model(&object(vec![("id", s("  "))])));
        assert!(!is_written_model(&object(vec![("id", s(""))])));
        // No id, or an id that is not a string: the store keeps it.
        assert!(is_written_model(&object(vec![])));
        assert!(is_written_model(&object(vec![("id", ConfigValue::Number(1.0))])));
        assert!(is_written_model(&s("not a model")));
        let error = check_provider_entries(&config(object(vec![(
            "models",
            ConfigValue::Array(vec![object(vec![("id", s(""))])]),
        )])))
        .unwrap_err();
        assert_eq!(error.problem, ProviderEntryProblem::Empty);
    }

    #[test]
    fn overrides_alone_belong_to_their_managed_provider() {
        let entry = object(vec![(
            "modelOverrides",
            object(vec![("fast", object(vec![]))]),
        )]);
        assert!(has_model_overrides(&entry));
        assert!(is_overrides_only(&entry));
        // Another key makes it a custom provider again.
        let entry = object(vec![
            ("modelOverrides", object(vec![("fast", object(vec![]))])),
            ("name", s("Acme")),
        ]);
        assert!(has_model_overrides(&entry));
        assert!(!is_overrides_only(&entry));
        // An empty map overrides nothing.
        let entry = object(vec![("modelOverrides", object(vec![]))]);
        assert!(!has_model_overrides(&entry));
        assert!(!is_overrides_only(&entry));
        assert_eq!(OVERRIDE_FIELDS.len(), 3);
    }

    #[test]
    fn a_config_that_is_not_a_record_is_left_to_pi() {
        assert!(check_provider_entries(&s("nope")).is_ok());
        assert!(check_provider_entries(&object(vec![])).is_ok());
        // An entry that is not an object fails pi's schema, which readers report themselves.
        assert!(check_provider_entries(&object(vec![(
            "providers",
            object(vec![("acme", s("nope"))]),
        )]))
        .is_ok());
    }
}
