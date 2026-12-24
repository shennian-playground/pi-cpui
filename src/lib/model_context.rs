//! Translated from pi-web `lib/model-context.ts`: client/server helpers for the model directory's
//! context-window overrides.

use crate::lib::mcp_config_values::ConfigValue;

pub const MODULE: &str = "lib/model-context.ts";

/// A models.json-shaped config, as far as the context-window overrides read it:
/// `{ providers?: Record<string, { modelOverrides?: Record<string, unknown> }> }`.
pub type ModelContextConfig = ConfigValue;

/// `Model override must be an object`.
pub const MODEL_OVERRIDE_NOT_OBJECT: &str = "Model override must be an object";

fn is_object(value: &ConfigValue) -> bool {
    value.as_object().is_some()
}

/// An object's entries, else none (`{ ...value }` of anything that is not a record).
fn entries(value: &ConfigValue) -> Vec<(String, ConfigValue)> {
    match value {
        ConfigValue::Object(entries) => entries.clone(),
        _ => Vec::new(),
    }
}

fn get<'a>(entries: &'a [(String, ConfigValue)], key: &str) -> Option<&'a ConfigValue> {
    entries.iter().find(|(name, _)| name == key).map(|(_, value)| value)
}

/// `{ ...record, [key]: value }`, or the record without `key` when `value` is `None`.
fn with_entry(
    entries: Vec<(String, ConfigValue)>,
    key: &str,
    value: Option<ConfigValue>,
) -> Vec<(String, ConfigValue)> {
    let mut entries = entries;
    match value {
        Some(value) => match entries.iter_mut().find(|(name, _)| name == key) {
            Some(slot) => slot.1 = value,
            None => entries.push((key.to_string(), value)),
        },
        None => entries.retain(|(name, _)| name != key),
    }
    entries
}

/// The overrides of one provider (`provider.modelOverrides`), which `withEntry()` writes back.
fn provider_entries(providers: &[(String, ConfigValue)], provider_id: &str) -> Vec<(String, ConfigValue)> {
    entries(get(providers, provider_id).unwrap_or(&ConfigValue::Undefined))
}

/// `withContextWindowOverride()`: the config with one model's `contextWindow` set (or, with `None`,
/// removed), removing every record the change empties.
pub fn with_context_window_override(
    config: &ModelContextConfig,
    provider_id: &str,
    model_id: &str,
    value: Option<ConfigValue>,
) -> Result<ModelContextConfig, String> {
    let providers = entries(config.get("providers").unwrap_or(&ConfigValue::Undefined));
    let provider = provider_entries(&providers, provider_id);
    let mut model_overrides = entries(get(&provider, "modelOverrides").unwrap_or(&ConfigValue::Undefined));
    let previous = get(&model_overrides, model_id).cloned();
    if let Some(previous) = &previous {
        if !is_object(previous) {
            return Err(MODEL_OVERRIDE_NOT_OBJECT.to_string());
        }
    }
    let mut overrides = entries(previous.as_ref().unwrap_or(&ConfigValue::Undefined));
    overrides = with_entry(overrides, "contextWindow", value);
    model_overrides = if overrides.is_empty() {
        with_entry(model_overrides, model_id, None)
    } else {
        with_entry(model_overrides, model_id, Some(ConfigValue::Object(overrides)))
    };
    let provider = if model_overrides.is_empty() {
        with_entry(provider, "modelOverrides", None)
    } else {
        with_entry(
            provider,
            "modelOverrides",
            Some(ConfigValue::Object(model_overrides)),
        )
    };
    let providers = if provider.is_empty() {
        with_entry(providers, provider_id, None)
    } else {
        with_entry(providers, provider_id, Some(ConfigValue::Object(provider)))
    };
    Ok(ConfigValue::Object(with_entry(
        entries(config),
        "providers",
        Some(ConfigValue::Object(providers)),
    )))
}

/// `ContextWindowError`: the model whose context window was refused, so a save can name the field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextWindowError {
    /// The override's `provider/modelId`.
    pub model: String,
}

impl ContextWindowError {
    pub fn new(model: &str) -> Self {
        Self {
            model: model.to_string(),
        }
    }

    /// `Context window of ${model} must be a positive number of tokens`.
    pub fn message(&self) -> String {
        format!(
            "Context window of {} must be a positive number of tokens",
            self.model
        )
    }
}


/// Text-field draft: whole positive token count only.
pub fn parse_context_window_text(value: &str) -> Option<u64> {
    let trimmed = value.trim();
    if trimmed.is_empty() || !trimmed.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    trimmed.parse::<u64>().ok().filter(|parsed| *parsed > 0)
}

/// `parseContextWindow()`: the field's draft is text and must be a whole token count; a value
/// already in models.json only has to pass pi's own check, any positive number (400000.5 loads).
/// `None` when the value is neither.
pub fn parse_context_window(value: &ConfigValue) -> Option<f64> {
    match value {
        ConfigValue::String(text) => {
            let trimmed = text.trim();
            let digits =
                !trimmed.is_empty() && trimmed.chars().all(|character| character.is_ascii_digit());
            let parsed = if digits {
                trimmed.parse::<f64>().unwrap_or(0.0)
            } else {
                0.0
            };
            // `Number.isSafeInteger(parsed) && parsed > 0`.
            if parsed > 0.0 && parsed.fract() == 0.0 && parsed <= 9_007_199_254_740_991.0 {
                Some(parsed)
            } else {
                None
            }
        }
        ConfigValue::Number(number) => {
            if number.is_finite() && *number > 0.0 {
                Some(*number)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// `normalizeContextWindowOverrides()`: every override's `contextWindow` as a number, or the first
/// model whose value is neither a whole token count (text) nor a positive number.
pub fn normalize_context_window_overrides(
    config: &ModelContextConfig,
) -> Result<ModelContextConfig, ContextWindowError> {
    let mut result = config.clone();
    if !is_object(&result) {
        return Ok(result);
    }
    let Some(providers_value) = get(&entries(&result), "providers").cloned() else {
        return Ok(result);
    };
    if !is_object(&providers_value) {
        return Ok(result);
    }
    let mut providers = entries(&providers_value);
    for index in 0..providers.len() {
        let (provider_id, provider) = providers[index].clone();
        if !is_object(&provider) {
            continue;
        }
        let Some(overrides_value) = get(&entries(&provider), "modelOverrides").cloned() else {
            continue;
        };
        if !is_object(&overrides_value) {
            continue;
        }
        let mut overrides = entries(&overrides_value);
        let mut changed = false;
        for (model_id, override_value) in overrides.iter_mut() {
            if !is_object(override_value) {
                continue;
            }
            let mut inner = entries(override_value);
            let Some(slot) = inner.iter().position(|(key, _)| key == "contextWindow") else {
                continue;
            };
            match parse_context_window(&inner[slot].1) {
                Some(parsed) => {
                    inner[slot].1 = ConfigValue::Number(parsed);
                    *override_value = ConfigValue::Object(inner);
                    changed = true;
                }
                None => return Err(ContextWindowError::new(&format!("{provider_id}/{model_id}"))),
            }
        }
        if changed {
            let provider = with_entry(
                entries(&provider),
                "modelOverrides",
                Some(ConfigValue::Object(overrides)),
            );
            providers[index] = (provider_id, ConfigValue::Object(provider));
        }
    }
    result = ConfigValue::Object(with_entry(
        entries(&result),
        "providers",
        Some(ConfigValue::Object(providers)),
    ));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(value: &str) -> ConfigValue {
        ConfigValue::String(value.to_string())
    }

    fn n(value: f64) -> ConfigValue {
        ConfigValue::Number(value)
    }

    fn object(entries: Vec<(&str, ConfigValue)>) -> ConfigValue {
        ConfigValue::object(entries)
    }

    fn overrides(config: &ConfigValue) -> Option<&ConfigValue> {
        config
            .get("providers")
            .and_then(|providers| providers.get("acme"))
            .and_then(|provider| provider.get("modelOverrides"))
    }

    #[test]
    fn a_context_window_is_set_on_a_model_override() {
        let config = object(vec![]);
        let next = with_context_window_override(&config, "acme", "fast", Some(n(200_000.0))).unwrap();
        assert_eq!(
            overrides(&next),
            Some(&object(vec![("fast", object(vec![("contextWindow", n(200_000.0))]))]))
        );
        // Other keys of the override stay.
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "modelOverrides",
                    object(vec![(
                        "fast",
                        object(vec![("reasoning", s("high"))]),
                    )]),
                )]),
            )]),
        )]);
        let next = with_context_window_override(&config, "acme", "fast", Some(n(1.0))).unwrap();
        assert_eq!(
            overrides(&next),
            Some(&object(vec![(
                "fast",
                object(vec![("reasoning", s("high")), ("contextWindow", n(1.0))])
            )]))
        );
    }

    #[test]
    fn a_cleared_context_window_leaves_nothing_behind() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "modelOverrides",
                    object(vec![("fast", object(vec![("contextWindow", n(1.0))]))]),
                )]),
            )]),
        )]);
        let next = with_context_window_override(&config, "acme", "fast", None).unwrap();
        // The override had nothing else, so the whole record goes.
        assert_eq!(overrides(&next), None);
        assert_eq!(
            next,
            object(vec![("providers", object(vec![]))]),
            "the providers key stays, empty"
        );
    }

    #[test]
    fn an_override_that_is_not_an_object_is_refused() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![("modelOverrides", object(vec![("fast", s("x"))]))]),
            )]),
        )]);
        assert_eq!(
            with_context_window_override(&config, "acme", "fast", Some(n(1.0))).unwrap_err(),
            "Model override must be an object"
        );
    }

    #[test]
    fn a_context_window_is_a_whole_count_of_tokens() {
        assert_eq!(parse_context_window(&s("200000")), Some(200_000.0));
        assert_eq!(parse_context_window(&s(" 200000 ")), Some(200_000.0));
        assert_eq!(parse_context_window(&s("200000.5")), None);
        assert_eq!(parse_context_window(&s("0")), None);
        assert_eq!(parse_context_window(&s("-1")), None);
        assert_eq!(parse_context_window(&s("")), None);
        assert_eq!(parse_context_window(&s("1e5")), None);
        // A value already in models.json may be fractional: pi loads it.
        assert_eq!(parse_context_window(&n(400_000.5)), Some(400_000.5));
        assert_eq!(parse_context_window(&n(0.0)), None);
        assert_eq!(parse_context_window(&n(-1.0)), None);
        assert_eq!(parse_context_window(&ConfigValue::Bool(true)), None);
    }

    #[test]
    fn the_overrides_are_normalized_to_numbers() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![
                    (
                        "modelOverrides",
                        object(vec![
                            ("fast", object(vec![("contextWindow", s("128000"))])),
                            ("slow", object(vec![("reasoning", s("high"))])),
                        ]),
                    ),
                    ("baseUrl", s("https://acme.invalid/v1")),
                ]),
            )]),
        )]);
        let next = normalize_context_window_overrides(&config).unwrap();
        assert_eq!(
            overrides(&next)
                .and_then(|overrides| overrides.get("fast"))
                .and_then(|fast| fast.get("contextWindow")),
            Some(&n(128_000.0))
        );
        assert_eq!(
            next.get("providers")
                .and_then(|providers| providers.get("acme"))
                .and_then(|provider| provider.get("baseUrl")),
            Some(&s("https://acme.invalid/v1")),
            "everything else is kept"
        );
        // The input is not changed: the source clones it.
        assert_eq!(
            overrides(&config)
                .and_then(|overrides| overrides.get("fast"))
                .and_then(|fast| fast.get("contextWindow")),
            Some(&s("128000"))
        );
    }

    #[test]
    fn an_unusable_context_window_names_its_model() {
        let config = object(vec![(
            "providers",
            object(vec![(
                "acme",
                object(vec![(
                    "modelOverrides",
                    object(vec![("fast", object(vec![("contextWindow", s("lots"))]))]),
                )]),
            )]),
        )]);
        let error = normalize_context_window_overrides(&config).unwrap_err();
        assert_eq!(error.model, "acme/fast");
        assert_eq!(
            error.message(),
            "Context window of acme/fast must be a positive number of tokens"
        );
    }

    #[test]
    fn a_config_without_providers_is_left_alone() {
        let config = object(vec![("theme", s("dark"))]);
        assert_eq!(normalize_context_window_overrides(&config).unwrap(), config);
        let config = s("not an object");
        assert_eq!(normalize_context_window_overrides(&config).unwrap(), config);
    }
}
